//! Which calls can change what a test found out.
//!
//! After `if isinstance(self.state, int):`, a call can put text there. So a call ends what is
//! known about the types of all shared variables and attributes that it can set. This only goes
//! by names, since functions that come later have no types yet. If a method runs unnoticed,
//! compiled code still finds the wrong type and stops.

use crate::narrow::{Fact, Step};
use crate::walk::Checker;
use crate::{Ty, Use};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use typhon_base::{Diagnostic, QuickMap, QuickSet};
use typhon_syntax::{Builtin, CompareOp, Expr, ExprId, MethodKind, Side, StmtId, StmtKind, Sym, Tree, UnaryOp};

/// Stands for the items of everything.
const ITEMS: Step = Step::Place(0);

/// Whether a method with this name can put something else in the place of an item.
pub(crate) fn changes_items(method: &str) -> bool {
    matches!(method, "update" | "pop" | "popitem" | "clear" | "insert" | "remove" | "sort" | "reverse")
}

/// Who calls whom, by their names. That doesn't depend on any type.
pub(crate) struct Calls {
    /// For each function, those that can call it. The last entry stands for the call of a value.
    callers: Vec<Vec<u32>>,
    methods: QuickMap<Sym, Vec<u32>>,
    /// The names of all attributes.
    attributes: QuickSet<Sym>,
    generators: Vec<u32>,
    /// The functions that set each of these on their own. All items count as one.
    setters: HashMap<Step, Vec<u32>>,
    /// The names of the methods that an expression can run together, each of them once.
    groups: Vec<Vec<Sym>>,
    /// The groups that each function is in.
    groups_of: Vec<Vec<u32>>,
    hidden: Vec<Hidden>,
}

/// A function that runs the methods of a group without a call, if one of these values is an object.
struct Hidden {
    caller: u32,
    group: u32,
    values: Vec<ExprId>,
}

/// Who can change what, with everything that is known about the types at some point.
pub(crate) struct Changes {
    pub calls: Rc<Calls>,
    /// For each group of methods, the functions that run them without a call.
    hidden_callers: Vec<Vec<u32>>,
    /// The functions that can set each of these, once somebody asked.
    found: HashMap<Step, Vec<bool>>,
}

impl Calls {
    fn new(checker: &Checker) -> Calls {
        let tree = checker.tree;
        let count = tree.functions.len();
        let mut calls = Calls {
            callers: vec![vec![]; count + 1],
            methods: QuickMap::default(),
            generators: (0..count as u32).filter(|&function| tree.functions[function as usize].yields).collect(),
            setters: HashMap::new(),
            attributes: QuickSet::default(),
            groups: vec![],
            groups_of: vec![vec![]; count + 1],
            hidden: vec![],
        };
        // The functions that somebody can have as a value, so that any call of one can mean them.
        let mut are_values = vec![false; count + 1];
        let mut found = vec![];
        let known = &checker.out.known;
        let inits: HashSet<u32> = known.classes.iter().filter_map(|class| class.init).collect();
        calls.attributes.extend(known.classes.iter().flat_map(|class| &class.fields).map(|field| field.name.sym));
        for class in &known.classes {
            for &(name, function) in &class.methods {
                let all: &mut Vec<u32> = calls.methods.entry(name).or_default();
                // Most classes have it from the one above.
                if !all.contains(&function) {
                    all.push(function);
                }
            }
        }
        for (number, code) in tree.functions.iter().enumerate() {
            let number = number as u32;
            let first_hidden = calls.hidden.len();
            for id in (code.exprs.0 as usize..code.exprs.1 as usize).map(ExprId::new) {
                let is_call = matches!(tree[id], Expr::Call { .. } | Expr::Method { .. } | Expr::Apply(_));
                if matches!(tree[id], Expr::Method { name, .. } if changes_items(tree.symbols.name(name))) {
                    calls.setters.entry(ITEMS).or_default().push(number);
                }
                calls.properties(tree, id, &mut found);
                found.drain(..).for_each(|callee| calls.note_caller(callee, number));
                calls.note_hidden(tree, id, first_hidden, number);
                calls.callees(checker, id, &mut found);
                for callee in found.drain(..) {
                    calls.note_caller(callee, number);
                    // As a value, it can also be called from anywhere else.
                    are_values[callee as usize] |= !is_call;
                }
            }
            let body = &tree.stmts[code.body.0.0 as usize..code.body.1.0 as usize];
            let is_new = inits.contains(&number);
            let itself = tree.params(code).first().filter(|_| is_new).map(|param| param.name.sym);
            for stmt in body {
                let place = match stmt.kind {
                    StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } => place,
                    StmtKind::PutTyped { place, .. } | StmtKind::Change { place, .. } => place,
                    StmtKind::Delete(place) => place,
                    StmtKind::Global(name) | StmtKind::Nonlocal(name) => {
                        calls.setters.entry(Step::Variable(name.sym)).or_default().push(number);
                        continue;
                    }
                    _ => continue,
                };
                let Expr::Attribute { object, name } = tree[place] else {
                    calls.setters.entry(ITEMS).or_default().push(number);
                    continue;
                };
                // Nobody else has a new object yet.
                if itself.is_none() || !matches!(tree[object], Expr::Name(name) if Some(name) == itself) {
                    calls.setters.entry(Step::Attribute(name)).or_default().push(number);
                }
            }
        }
        // What the module only names can be called from anywhere too.
        let mut inside: Vec<_> =
            tree.functions.iter().map(|code| code.exprs.0 as usize..code.exprs.1 as usize).collect();
        inside.sort_unstable_by_key(|exprs| exprs.start);
        // The first expression is only a placeholder.
        let mut at = 1;
        let end = tree.exprs.len();
        for exprs in inside.into_iter().chain(std::iter::once(end..end)) {
            for id in (at..exprs.start).map(ExprId::new) {
                if !matches!(tree[id], Expr::Call { .. } | Expr::Method { .. } | Expr::Apply(_)) {
                    calls.callees(checker, id, &mut found);
                    found.drain(..).for_each(|callee| are_values[callee as usize] = true);
                }
            }
            at = at.max(exprs.end);
        }
        for (callee, _) in are_values.iter().enumerate().filter(|(_, is_value)| **is_value) {
            calls.note_caller(callee as u32, count as u32);
        }
        for (group, names) in calls.groups.iter().enumerate() {
            found.extend(calls.with_names(names));
            found.drain(..).for_each(|function| calls.groups_of[function as usize].push(group as u32));
        }
        calls
    }

    /// Notes that a function can call another one. Code mostly says so more than once.
    fn note_caller(&mut self, callee: u32, caller: u32) {
        let callers = &mut self.callers[callee as usize];
        if callers.last() != Some(&caller) {
            callers.push(caller);
        }
    }

    /// Notes what an expression can run although it doesn't call anything. `first` is where the
    /// notes for this function start.
    fn note_hidden(&mut self, tree: &Tree, id: ExprId, first: usize, caller: u32) {
        run_by(tree, id, |names, values| {
            let has_some = names.iter().any(|&name| !self.named(name).is_empty());
            let mut values = values.iter().copied().filter(|&value| !is_plain(tree, value)).peekable();
            if values.peek().is_none() || !has_some && !(names.contains(&Sym::NEXT) && !self.generators.is_empty()) {
                return;
            }
            let known = self.groups.iter().position(|group| group == names);
            let group = known.unwrap_or(self.groups.len()) as u32;
            if known.is_none() {
                self.groups.push(names.to_vec());
            }
            match self.hidden[first..].iter_mut().find(|hidden| hidden.group == group) {
                Some(hidden) => hidden.values.extend(values),
                None => self.hidden.push(Hidden { caller, group, values: values.collect() }),
            }
        });
    }

    /// The methods with a name.
    fn named(&self, name: Sym) -> &[u32] {
        self.methods.get(&name).map_or(&[], |all| all)
    }

    /// Adds the functions that an expression can call, or gives to somebody who can.
    pub(crate) fn callees(&self, checker: &Checker, id: ExprId, all: &mut Vec<u32>) {
        let (tree, classes) = (checker.tree, &checker.out.known.classes);
        let any = tree.functions.len() as u32;
        if let Expr::Call { callee, .. } = tree[id] {
            all.extend(checker.runs_while_waiting(callee));
        }
        match tree[id] {
            Expr::Call { callee, .. } => match checker.out.scope.get(callee) {
                Use::Function(function) => all.push(function),
                Use::Class(class) => {
                    let class = &classes[class as usize];
                    all.extend(class.init.into_iter().chain(class.method(Sym::POST_INIT)));
                }
                Use::Builtin(_) => {}
                _ => all.push(any),
            },
            // While this code waits, any other can run.
            Expr::Apply(_) | Expr::Pause { .. } => all.push(any),
            Expr::Method { name, .. } => {
                let named = self.named(name);
                let is_field = self.attributes.contains(&name);
                let is_property = named.iter().any(|&f| tree.functions[f as usize].kind == MethodKind::Property);
                all.extend(named);
                all.extend((is_field || is_property).then_some(any));
            }
            Expr::Attribute { name, .. } => all.extend(self.named(name)),
            Expr::Name(name) if let Use::Function(function) = checker.out.scope.get(name) => all.push(function),
            Expr::Closure { function, .. } => all.push(function),
            _ => {}
        }
    }

    /// Adds the functions that a call can run, on its own or through what it gets.
    fn called(&self, checker: &Checker, call: ExprId, all: &mut Vec<u32>) {
        let tree = checker.tree;
        let (Expr::Call { args, .. } | Expr::Method { args, .. } | Expr::Apply(args)) = tree[call] else {
            return;
        };
        self.callees(checker, call, all);
        for arg in &tree.args[args.range()] {
            if !matches!(tree[arg.value], Expr::Call { .. } | Expr::Method { .. } | Expr::Apply(_)) {
                self.callees(checker, arg.value, all);
            }
        }
    }

    /// Adds the properties that an expression can mean.
    fn properties(&self, tree: &Tree, id: ExprId, all: &mut Vec<u32>) {
        if let Expr::Attribute { name, .. } = tree[id] {
            let is_property = |&&f: &&u32| tree.functions[f as usize].kind == MethodKind::Property;
            all.extend(self.named(name).iter().filter(is_property));
        }
    }

    /// Adds the functions that an expression can run although it doesn't call anything. Where the
    /// types are known, only objects have some.
    fn hidden(&self, checker: &Checker, id: ExprId, all: &mut Vec<u32>) {
        self.properties(checker.tree, id, all);
        run_by(checker.tree, id, |names, values| {
            if values.iter().any(|&value| checker.can_be_object(value)) {
                all.extend(self.with_names(names));
            }
        });
    }

    /// The methods with these names, and all that they can go on with.
    fn with_names(&self, names: &[Sym]) -> impl Iterator<Item = u32> {
        // Whatever asks for the next item can go on with a generator too.
        let more: &[u32] = if names.contains(&Sym::NEXT) { &self.generators } else { &[] };
        names.iter().flat_map(|&name| self.named(name)).chain(more).copied()
    }
}

/// The methods that an expression can run although it doesn't call anything, by their names, and the
/// values that can have them.
fn run_by(tree: &Tree, id: ExprId, mut runs: impl FnMut(&[Sym], &[ExprId])) {
    match tree[id] {
        Expr::Call { callee, args } if let Some(builtin) = callee.builtin() => {
            let args: Vec<ExprId> = tree.args[args.range()].iter().map(|arg| arg.value).collect();
            match builtin {
                Builtin::Len => runs(&[Sym::LEN], &args),
                Builtin::Bool => runs(&[Sym::BOOL, Sym::LEN], &args),
                Builtin::Hash => runs(&[Sym::HASH], &args),
                Builtin::Str | Builtin::Repr | Builtin::Print => runs(&[Sym::STR, Sym::REPR], &args),
                Builtin::Int | Builtin::Float | Builtin::Abs => runs(&[Sym::INT, Sym::FLOAT, Sym::ABS], &args),
                Builtin::All | Builtin::Any | Builtin::Max | Builtin::Min | Builtin::Sorted | Builtin::Sum => {
                    runs(&[Sym::ITER, Sym::NEXT, Sym::BOOL, Sym::LEN, Sym::LT, Sym::GT], &args);
                }
                Builtin::Dict | Builtin::Set => runs(&[Sym::ITER, Sym::NEXT, Sym::HASH, Sym::EQ], &args),
                Builtin::Enumerate | Builtin::Iter | Builtin::List | Builtin::Next | Builtin::Reversed => {
                    runs(&[Sym::ITER, Sym::NEXT], &args);
                }
                Builtin::Begin | Builtin::Tuple | Builtin::Zip => runs(&[Sym::ITER, Sym::NEXT], &args),
                _ => {}
            }
        }
        Expr::Each { items, .. } | Expr::Spread(items) => runs(&[Sym::ITER, Sym::NEXT], &[items]),
        Expr::Show { value, .. } => runs(&[Sym::STR, Sym::REPR], &[value]),
        Expr::Item { object, .. } => runs(&[Sym::GET_ITEM], &[object]),
        Expr::And(items) | Expr::Or(items) => runs(&[Sym::BOOL, Sym::LEN], &tree.items[items.range()]),
        Expr::IfElse { test, .. } => runs(&[Sym::BOOL, Sym::LEN], &[test]),
        Expr::Compare(CompareOp::In | CompareOp::NotIn, item, items) => runs(&[Sym::CONTAINS, Sym::EQ], &[item, items]),
        Expr::Compare(CompareOp::Is | CompareOp::IsNot, ..) => {}
        Expr::Compare(op, left, right) => runs(&[Sym::comparison(op)], &[left, right]),
        Expr::Binary(op, left, right) => {
            runs(&[Side::Left, Side::Right].map(|side| Sym::binary(op, side)), &[left, right]);
        }
        _ => {}
    }
}

/// Whether a value says itself that it is no object, without a type.
fn is_plain(tree: &Tree, value: ExprId) -> bool {
    let is_written = matches!(
        tree[value],
        Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::Str(_) | Expr::NoneValue | Expr::Join(_)
    );
    is_written || matches!(tree[value], Expr::Compare(..) | Expr::Chain(_) | Expr::Unary(UnaryOp::Not, _))
}

impl Changes {
    pub(crate) fn new(checker: &Checker, calls: Rc<Calls>) -> Changes {
        let mut hidden_callers = vec![vec![]; calls.groups.len()];
        for hidden in &calls.hidden {
            if hidden.values.iter().any(|&value| checker.can_be_object(value)) {
                hidden_callers[hidden.group as usize].push(hidden.caller);
            }
        }
        Changes { calls, hidden_callers, found: HashMap::new() }
    }

    /// Whether one of these functions can set one of these places.
    fn can_set(&mut self, functions: &[u32], places: &[Step]) -> bool {
        places.iter().any(|&place| {
            let can_set = self.who_sets(place);
            functions.iter().any(|&function| can_set[function as usize])
        })
    }

    /// The functions that can set something, on their own or through others.
    fn who_sets(&mut self, shared: Step) -> &[bool] {
        let shared = if shared.is_item() { ITEMS } else { shared };
        if !self.found.contains_key(&shared) {
            let setters = self.calls.setters.get(&shared).cloned().unwrap_or_default();
            self.found.insert(shared, self.reaching(setters));
        }
        &self.found[&shared]
    }

    /// The functions that can call this one, also through others, and the function itself.
    pub(crate) fn who_reaches(&self, function: u32) -> Vec<bool> {
        self.reaching(vec![function])
    }

    fn reaching(&self, mut open: Vec<u32>) -> Vec<bool> {
        let mut found = vec![false; self.calls.callers.len()];
        let mut found_groups = vec![false; self.hidden_callers.len()];
        while let Some(function) = open.pop() {
            if std::mem::replace(&mut found[function as usize], true) {
                continue;
            }
            open.extend(&self.calls.callers[function as usize]);
            for &group in &self.calls.groups_of[function as usize] {
                if !std::mem::replace(&mut found_groups[group as usize], true) {
                    open.extend(&self.hidden_callers[group as usize]);
                }
            }
        }
        found
    }
}

impl Checker<'_, '_> {
    /// Forgets what tests said about shared variables and attributes, if this call can change them.
    #[cold]
    pub(crate) fn forget_called(&mut self, call: ExprId) {
        self.forget_if(|checker, changes, names| {
            let mut callees = vec![];
            changes.calls.called(checker, call, &mut callees);
            changes.can_set(&callees, names).then_some(call)
        });
    }

    /// The same for all of these expressions, which may have no types yet.
    #[cold]
    pub(crate) fn forget_called_in(&mut self, exprs: std::ops::Range<usize>) {
        self.forget_if(|checker, changes, names| {
            let mut callees = vec![];
            exprs.clone().map(ExprId::new).find(|&id| {
                callees.clear();
                changes.calls.called(checker, id, &mut callees);
                changes.calls.hidden(checker, id, &mut callees);
                changes.can_set(&callees, names)
            })
        });
    }

    /// The same for a comprehension that starts here. All of it runs before its next round.
    #[cold]
    pub(crate) fn forget_in_rounds(&mut self, start: ExprId) {
        let tree = self.tree;
        let is_end = |at: &usize| matches!(tree.exprs[*at], Expr::Comprehension { each, .. } if each == start);
        let Some(end) = (start.index()..tree.exprs.len()).find(is_end) else { return };
        for set in tree.named_in(start.index(), end) {
            self.forget_variable(tree.named_by(set).0.sym);
        }
        self.forget_called_in(start.index() + 1..end);
    }

    /// The same for what the code before this point called without saying so, like the function
    /// of a property.
    #[cold]
    pub(crate) fn forget_hidden(&mut self) {
        let hidden = std::mem::take(&mut self.flow.hidden);
        self.forget_if(|_, changes, names| {
            let mut can_change = |function: Option<u32>| match function {
                Some(function) => changes.can_set(&[function], names),
                None => changes.can_set(&changes.calls.generators.clone(), names),
            };
            hidden.iter().find(|call| can_change(call.1)).map(|call| call.0)
        });
    }

    /// Notes that code goes on with a generator, which can be any of them.
    pub(crate) fn note_step(&mut self, id: ExprId) {
        if !self.flow.facts.is_empty() {
            self.flow.hidden.push((id, None));
        }
    }

    /// Notes that the code around this point stops here, while anything else can run.
    pub(crate) fn note_pause(&mut self, id: ExprId) {
        if !self.flow.facts.is_empty() {
            self.flow.hidden.push((id, Some(self.tree.functions.len() as u32)));
        }
    }

    /// Who calls whom in this program.
    pub(crate) fn who_calls(&self) -> Rc<Calls> {
        let Some(clues) = &self.clues else { return Rc::new(Calls::new(self)) };
        let calls = clues.calls.get_or_init(|| Rc::new(Calls::new(self)));
        debug_assert_eq!(calls.callers.len(), self.tree.functions.len() + 1, "the program changed");
        calls.clone()
    }

    /// Forgets what tests said about everything that an expression can change, if there is one that can.
    fn forget_if(&mut self, mut who: impl FnMut(&Self, &mut Changes, &[Step]) -> Option<ExprId>) {
        let is_it = |fact: &Fact| fact.what.ends_with_calls();
        let mut paths: Vec<u32> = vec![];
        let ending_in =
            |facts: &[Fact]| facts.iter().filter(|fact| is_it(fact)).map(|fact| fact.path).collect::<Vec<_>>();
        self.facts_around().for_each(|facts| paths.extend(ending_in(facts)));
        paths.extend(ending_in(&self.flow.facts));
        paths.sort_unstable();
        paths.dedup();
        for path in paths {
            let names: Vec<Step> = self.paths.steps(path).filter(|&step| self.is_shared(step)).collect();
            if names.is_empty() {
                continue;
            }
            let mut changes = self.changes.take().unwrap_or_else(|| Changes::new(self, self.who_calls()));
            let call = who(self, &mut changes, &names);
            self.changes = Some(changes);
            if let Some(call) = call {
                let stays = |fact: &Fact| fact.path != path || !is_it(fact);
                self.facts_around().for_each(|facts| facts.retain(stays));
                self.flow.facts.retain(stays);
                self.flow.ended.push((path, call));
            }
        }
    }

    /// Whether a value can be an object with methods of its own or have one inside, or a generator.
    fn can_be_object(&self, value: ExprId) -> bool {
        if is_plain(self.tree, value) {
            return false;
        }
        let ty = self.out.types[value.index()];
        matches!(self.out.known.sure(ty), Ty::Unknown | Ty::Each(_)) || self.out.known.has_class(ty)
    }

    /// What will be known again after the expressions around this point.
    pub(crate) fn facts_around(&mut self) -> impl Iterator<Item = &mut Vec<Fact>> {
        let guards = self.guards.iter_mut().map(|guard| &mut guard.1);
        guards.chain(self.shadows.iter_mut().filter_map(|shadow| shadow.1.as_mut()).map(|around| &mut around.facts))
    }

    /// The same for all calls between here and the end of a block, like those of a loop, which come
    /// before its next round.
    #[cold]
    pub(crate) fn forget_called_until(&mut self, end: StmtId) {
        if !self.flow.facts.iter().any(|fact| fact.what.ends_with_calls()) {
            return;
        }
        let last = StmtId(end.0 - 1);
        let hi = self.tree.stmt_span(last).hi;
        let rest = self.next..self.tree.exprs.len();
        let count = rest.clone().take_while(|&id| self.tree.span(ExprId::new(id)).lo < hi).count();
        self.forget_called_in(rest.start..rest.start + count);
    }

    /// Points at the call that ended what was known about the type of a value.
    #[cold]
    pub(crate) fn since_the_test(&mut self, value: ExprId, problem: Diagnostic) -> Diagnostic {
        let path = self.path(value);
        match self.flow.ended.iter().rev().find(|ended| Some(ended.0) == path) {
            Some(&(_, call)) => problem.also(self.tree.span(call), "this can change it"),
            None => problem,
        }
    }

    /// Whether other code can set something too.
    pub(crate) fn is_shared(&self, step: Step) -> bool {
        let Step::Variable(name) = step else { return true };
        match self.locals.resolve(&self.out.scope, name) {
            // One without an entry has no value yet.
            Use::Local(number) => self.variables.get(number as usize).is_some_and(|own| own.cell.is_some()),
            _ => true,
        }
    }
}

//! Functions inside of other code, and `lambda`.
//!
//! Such a function can use the variables around it, even after the function that they belong to
//! has returned. So where it is defined, it becomes an object of a class of its own, which has
//! everything that the function takes along. Most variables never change after that, and a copy
//! is as good. The others move into a cell: an object that all functions have in common.
//!
//! What it takes along is only known at the end of everything, because Python looks at a whole
//! function to decide which variables are its own.

use super::*;
use std::collections::HashMap;
use typhon_base::{Kept, Part};

/// Where parameters stand.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Of {
    Function,
    /// A function inside of other code. Its first parameter is the object that it is.
    Inner,
    Lambda,
    /// A function with `@overload`, whose defaults are only there for people.
    Overload,
}

/// What the parser knew about the code around a function.
pub(super) struct Outer {
    pub function: Option<u32>,
    around: Option<u32>,
    class: Option<u32>,
    in_function: bool,
    in_inner: bool,
    in_loop: bool,
    yields: bool,
    waits: waiting::Waits,
    no_return: bool,
    no_break: bool,
    told: Option<Told>,
    hidden: usize,
    sees_scope: bool,
    own_object: Option<nested::OwnObject>,
    caller: Option<warned::Caller>,
}

/// What most hidden classes have in common.
pub(crate) const NO_CLASS: Class = Class {
    name: Name { sym: Sym::NAME, at: 0 },
    file: 0,
    base: None,
    base_types: None,
    generic: None,
    data: None,
    members: 0,
    is_flag: false,
    is_open: false,
    like: Like::Nothing,
    names: List { start: 0, len: 0 },
    fields: List { start: 0, len: 0 },
    shared: List { start: 0, len: 0 },
    is_final: false,
    methods: (0, 0),
    start: 0,
    end: 0,
    copy_of: None,
    kind: ClassKind::Written,
    protocol: Protocol::No,
};

const NO_NAME: Name = Name { sym: Sym(0), at: 0 };
pub(crate) const NO_FUNCTION: Function = Function {
    name: NO_NAME,
    params: List { start: 0, len: 0 },
    returns: None,
    file: 0,
    header: Span { lo: 0, hi: 0 },
    body: (StmtId(0), StmtId(0)),
    exprs: (0, 0),
    class: None,
    yields: false,
    kind: MethodKind::Object,
    remarks: Remarks {
        is_abstract: false,
        has_code: false,
        is_final: false,
        is_override: false,
        is_native: false,
        is_hidden: false,
        is_unhashed: false,
        operator: None,
        is_refused: false,
        is_set_up: false,
        is_version: false,
        is_again: false,
        is_overload: false,
        never_ends: false,
        renamed: [None; 4],
        forwards: None,
        sees_call: false,
        is_manager: false,
        is_async_manager: false,
        is_async: false,
        talks: false,
        is_split: false,
    },
    defaults: List { start: 0, len: 0 },
    object: None,
    inner: None,
    generic: None,
    cells: List { start: 0, len: 0 },
};

/// The object that a function is, as its first parameter.
pub(super) fn itself(name: Name) -> Param {
    Param { name, ty: None, default: None, given: Given::ByPlace }
}

/// Where a function sets one of its variables.
#[derive(Clone, Copy)]
struct Sets {
    count: u32,
    /// The last statement that does it. For a parameter, that is before the first one.
    last: StmtId,
}

/// What a function does with names.
#[derive(Default)]
struct Names {
    own: HashMap<Sym, Sets>,
    /// The ones that it declares with `nonlocal`, and with `global`.
    outer: Vec<Name>,
    global: Vec<Sym>,
    /// All statements that run their body more than once.
    loops: Vec<(StmtId, StmtId)>,
    taken: Vec<Name>,
}

/// Where each variable of a comprehension is there: from its place in the tree up to the end of
/// the comprehension, and whether all rounds share it.
type Rounds = HashMap<Sym, Vec<(u32, u32, bool)>>;

/// The comprehension around these expressions, but inside of `outer`, that has the variable, and
/// whether its rounds share it.
fn round_with(rounds: &Rounds, sym: Sym, (from, to): (u32, u32), outer: (u32, u32)) -> Option<(u32, bool)> {
    let all = rounds.get(&sym)?;
    let found = all.iter().filter(|round| round.0 < from && to <= round.1 && outer.0 <= round.0 && round.1 < outer.1);
    found.max_by_key(|round| round.0).map(|round| (round.1, round.2))
}

/// The variable that a statement sets.
fn set_by(kind: StmtKind) -> Option<Name> {
    match kind {
        StmtKind::Assign { target, .. }
        | StmtKind::AssignSame { target, .. }
        | StmtKind::Declare { target, value: Some(_), .. }
        | StmtKind::Update { target, .. }
        | StmtKind::Named { target, .. }
        | StmtKind::For { target, .. }
        | StmtKind::Leave { error: target, .. }
        | StmtKind::Forget(target)
        | StmtKind::Except { name: Some(target), .. } => Some(target),
        _ => None,
    }
}

impl<'a> Parser<'a> {
    /// Makes room for a function. An outer one has a lower number than those inside of it.
    pub(super) fn new_function(&mut self) -> u32 {
        self.tree.functions.push(NO_FUNCTION);
        self.tree.functions.len() as u32 - 1
    }

    /// Gets ready for the parameters and the body of the function that was just added.
    pub(super) fn enter_function(&mut self) -> Outer {
        let number = Some(self.tree.functions.len() as u32 - 1);
        let told = self.told;
        self.told = told.map(Told::for_inner);
        Outer {
            around: std::mem::replace(&mut self.around, self.function),
            function: std::mem::replace(&mut self.function, number),
            class: self.class.take_if(|_| self.in_function),
            in_inner: std::mem::replace(&mut self.in_inner, self.in_function),
            in_function: std::mem::replace(&mut self.in_function, true),
            in_loop: std::mem::take(&mut self.in_loop),
            yields: std::mem::take(&mut self.yields),
            waits: std::mem::take(&mut self.waits),
            no_return: std::mem::take(&mut self.no_return),
            no_break: std::mem::take(&mut self.no_break),
            told,
            hidden: self.here().hidden.len(),
            sees_scope: self.sees_scope,
            own_object: self.own_object,
            caller: self.caller.take(),
        }
    }

    pub(super) fn leave_function(&mut self, outer: Outer) {
        self.forget_partials();
        (self.function, self.around) = (outer.function, outer.around);
        self.class = outer.class.or(self.class);
        (self.in_function, self.in_inner) = (outer.in_function, outer.in_inner);
        (self.in_loop, self.yields, self.waits) = (outer.in_loop, outer.yields, outer.waits);
        (self.no_return, self.no_break, self.told) = (outer.no_return, outer.no_break, outer.told);
        self.here().hidden.truncate(outer.hidden);
        (self.sees_scope, self.own_object, self.caller) = (outer.sees_scope, outer.own_object, outer.caller);
        self.join_known();
    }

    /// An expression next to the parameters of a function that belongs to the code around it.
    pub(super) fn outside(&mut self) -> Result<ExprId> {
        let function = std::mem::replace(&mut self.function, self.around);
        let value = self.expression()?;
        self.function = function;
        Ok(value)
    }

    /// What is after the `=` of a parameter or an attribute.
    pub(super) fn default_value(&mut self, is_outside: bool) -> Result<ExprId> {
        let named = self.tree.named.len();
        let value = if is_outside { self.outside()? } else { self.expression()? };
        match self.tree.named.get(named) {
            // Everything else would look for the variable inside of the function or the class.
            Some(&set) => {
                let problem = Diagnostic::unsupported("`:=` in a default is", self.tree.span(set));
                Err(Box::new(problem.help("set it in a line before")))
            }
            None => Ok(value),
        }
    }

    /// The default of a parameter of an inner function. Python computes it where the function is
    /// defined, so if it isn't constant, the function takes it along.
    pub(super) fn default_of_inner(&mut self, name: Name) -> Result<ExprId> {
        let from = ExprId::new(self.tree.exprs.len());
        let value = self.default_value(true)?;
        if self.is_plain(value) {
            return Ok(value);
        }
        self.defaults.extend([from, value]);
        let sym = self.tree.symbols.fresh(self.tree.name(name));
        Ok(self.add(Expr::Name(sym), self.tree.span(value).lo))
    }

    /// The object of a function, whose code starts at `start` and ends here.
    pub(super) fn closure(&mut self, start: ExprId, function: u32, defaults: usize) -> ExprId {
        let defaults = finish(defaults, &mut self.defaults, &mut self.tree.items);
        let closure = self.add(Expr::Closure { function, defaults }, self.tree.span(start).lo);
        self.tree.exprs[start.index()] = Expr::Skip(closure);
        closure
    }

    /// What a `lambda` gives. A variable that this sets would be its own.
    pub(super) fn lambda_value(&mut self) -> Result<ExprId> {
        let (named, sees) = (self.tree.named.len(), std::mem::take(&mut self.sees_scope));
        let value = self.expression()?;
        self.sees_scope = sees;
        match self.tree.named.get(named) {
            Some(&set) => unsupported("`:=` in a `lambda` is", self.tree.span(set)),
            None => Ok(value),
        }
    }

    /// `lambda a, b: value`
    pub(super) fn lambda(&mut self) -> Result<ExprId> {
        let params = |this: &mut Self, params: &mut Vec<Param>| {
            this.advance();
            this.parameters(params, Kind::Colon, Of::Lambda)?;
            this.expect(Kind::Colon)?;
            Ok(())
        };
        self.small_function(params, |this, _| this.expression())
    }

    /// A function that only gives a value.
    pub(super) fn small_function(
        &mut self,
        read_params: impl FnOnce(&mut Self, &mut Vec<Param>) -> Result<()>,
        read_value: impl FnOnce(&mut Self, &[Param]) -> Result<ExprId>,
    ) -> Result<ExprId> {
        self.function_of(read_params, |_, _| Ok(()), read_value)
    }

    /// The same with statements of its own before the value.
    pub(super) fn function_of(
        &mut self,
        read_params: impl FnOnce(&mut Self, &mut Vec<Param>) -> Result<()>,
        before: impl FnOnce(&mut Self, &[Param]) -> Result<()>,
        read_value: impl FnOnce(&mut Self, &[Param]) -> Result<ExprId>,
    ) -> Result<ExprId> {
        let (lo, id, number) = (self.tok.lo, self.open(), self.new_function());
        let (start, defaults) = (self.add(Expr::Skip(ExprId::PLACEHOLDER), lo), self.defaults.len());
        let outer = self.enter_function();
        let name = Name { sym: self.tree.symbols.fresh("<lambda>"), at: lo };
        let mut params = vec![itself(name)];
        read_params(self, &mut params)?;
        self.sees_scope = false;
        let (first, exprs, named) = (self.next_stmt(), self.tree.exprs.len() as u32, self.tree.named.len());
        before(self, &params)?;
        let body = self.open();
        let value = read_value(self, &params)?;
        if let Some(&set) = self.tree.named.get(named) {
            return unsupported("`:=` in a `lambda` is", self.tree.span(set));
        }
        self.close(body, StmtKind::Return(Some(value)));
        self.tree.functions[number as usize] = Function {
            name,
            params: self.keep_params(&params),
            file: self.file as u32,
            header: Span::new(lo, self.last),
            body: (first, self.next_stmt()),
            exprs: (exprs, self.tree.exprs.len() as u32),
            inner: Some(Inner { outer: outer.function, taken: List::default(), is_lambda: true, is_alone: true }),
            ..NO_FUNCTION
        };
        self.leave_function(outer);
        self.close(id, StmtKind::Def(number));
        Ok(self.closure(start, number, defaults))
    }

    /// Finds out what each inner function takes along, and gives it a class.
    pub(super) fn closures(&mut self) -> Result<()> {
        let count = self.tree.functions.len() as u32;
        let inner: Vec<u32> = (0..count).filter(|&f| self.tree.functions[f as usize].inner.is_some()).collect();
        self.functions_as_values();
        if inner.is_empty() {
            return Ok(());
        }
        let mut names: HashMap<u32, Names> = HashMap::new();
        for &function in &inner {
            for function in [Some(function), self.outer(function)] {
                // The code of a module isn't a function, but it has names too.
                let function = function.unwrap_or(count);
                names.entry(function).or_insert_with(|| self.names_of(function));
            }
        }
        for &function in &inner {
            for name in names[&function].outer.clone() {
                let around = std::iter::successors(self.outer(function), |&f| self.outer(f));
                let owner = around.into_iter().find(|f| names[f].own.contains_key(&name.sym));
                if let Some(owner) = owner {
                    names.get_mut(&owner).and_then(|n| n.own.get_mut(&name.sym)).expect("just found").count += 1;
                }
            }
        }
        for &function in &inner {
            self.name_itself(function, &mut names);
        }
        let mut cells: Vec<(u32, Name)> = vec![];
        let rounds = self.rounds();
        for &function in &inner {
            for (name, is_set) in self.used(function, &names, &rounds) {
                self.take_along(function, name, is_set, &mut names, &mut cells, &rounds)?;
            }
        }
        let mut classes: HashMap<(u32, Sym), u32> = HashMap::new();
        for (owner, name) in cells {
            if let std::collections::hash_map::Entry::Vacant(class) = classes.entry((owner, name.sym)) {
                let field = Param { name, ty: None, default: None, given: Given::ByPlace };
                class.insert(self.hidden_class(name, &[field], ClassKind::Cell, (0, 0)));
            }
        }
        let mut owners: Vec<(u32, Name, u32)> = vec![];
        for (&(owner, sym), &class) in &classes {
            owners.push((owner, self.tree.params[self.tree.classes[class as usize].fields.start as usize].name, class));
            debug_assert_eq!(owners.last().map(|o| o.1.sym), Some(sym));
        }
        owners.sort_unstable_by_key(|owner| (owner.0, owner.2));
        for part in owners.chunk_by(|a, b| a.0 == b.0) {
            let start = self.tree.taken.len() as u32;
            self.tree.taken.extend(part.iter().map(|&(_, name, class)| Taken { name, cell: Some(class) }));
            self.tree.functions[part[0].0 as usize].cells = List { start, len: part.len() as u32 };
        }
        for function in inner {
            self.class_of_inner(function, &names, &classes);
        }
        Ok(())
    }

    /// Gives a class to each function of a module that is used as a value.
    fn functions_as_values(&mut self) {
        // The checker puts it in the place of `print`.
        let print = self.of_library(Source::FUNCTIONS, "_print");
        let mut known = vec![u32::MAX; self.tree.symbols.len()];
        for (index, function) in self.tree.functions.iter().enumerate() {
            if function.class.is_none() && function.inner.is_none() && !function.remarks.is_native {
                known[function.name.sym.0 as usize] = index as u32;
            }
        }
        for index in 0..self.tree.exprs.len() {
            let sym = match self.tree.exprs[index] {
                Expr::Name(sym) => sym,
                _ if index == 0 => print,
                _ => continue,
            };
            let function = std::mem::replace(&mut known[sym.0 as usize], u32::MAX);
            if function != u32::MAX {
                let name = self.tree.functions[function as usize].name;
                let class = self.hidden_class(name, &[], ClassKind::Function, (function, function + 1));
                self.tree.functions[function as usize].object = Some(class);
            }
        }
    }

    /// Inside of a function, its name stands for the object that it is, unless the name can
    /// mean something else.
    fn name_itself(&mut self, function: u32, names: &mut HashMap<u32, Names>) {
        let code = self.tree.functions[function as usize];
        let (name, outer) = (code.name, code.inner.and_then(|inner| inner.outer));
        let around = &names[&outer.unwrap_or(self.tree.functions.len() as u32)];
        let is_global = || self.tree.stmts.iter().any(|s| matches!(s.kind, StmtKind::Global(n) if n.sym == name.sym));
        let is_alone =
            around.own.get(&name.sym).is_none_or(|sets| sets.count == 1) && (outer.is_some() || !is_global());
        self.tree.functions[function as usize].inner.as_mut().expect("it is an inner one").is_alone = is_alone;
        let own = &mut names.get_mut(&function).expect("all of them are there").own;
        if own.get(&name.sym).is_some_and(|sets| sets.count == 1) && is_alone {
            return;
        }
        let itself = &mut self.tree.params[code.params.start as usize].name;
        if itself.sym == name.sym {
            itself.sym = self.tree.symbols.fresh(self.tree.symbols.name(name.sym));
            match own.get_mut(&name.sym) {
                Some(sets) if sets.count > 1 => sets.count -= 1,
                _ => _ = own.remove(&name.sym),
            }
        }
    }

    fn outer(&self, function: u32) -> Option<u32> {
        self.tree.functions[function as usize].inner.and_then(|inner| inner.outer)
    }

    /// The functions right inside of another one.
    fn inside(&self, function: u32) -> impl Iterator<Item = u32> {
        let after = (function + 1).min(self.tree.functions.len() as u32);
        (after..self.tree.functions.len() as u32).filter(move |&f| self.outer(f) == Some(function))
    }

    fn names_of(&self, function: u32) -> Names {
        let (tree, code) = (&self.tree, self.tree.functions.get(function as usize));
        let (first, end) = code.map_or((StmtId(0), self.next_stmt()), |code| code.body);
        let mut names = Names::default();
        let mut set = |name: Name, at: StmtId| {
            let sets = names.own.entry(name.sym).or_insert(Sets { count: 0, last: at });
            (sets.count, sets.last) = (sets.count + 1, StmtId(sets.last.0.max(at.0)));
        };
        let params = code.map_or(&[][..], |code| tree.params(code));
        params.iter().for_each(|param| set(param.name, first));
        let mut at = first;
        while at < end {
            let Stmt { kind, end: after } = tree[at];
            if let Some(target) = set_by(kind) {
                set(
                    target,
                    match kind {
                        // After it, the variable is gone.
                        StmtKind::Except { .. } | StmtKind::Forget(_) => StmtId(u32::MAX),
                        StmtKind::For { .. } | StmtKind::Leave { .. } => at,
                        _ => self.last_of(after),
                    },
                );
            }
            match kind {
                StmtKind::Nonlocal(name) => names.outer.push(name),
                StmtKind::Global(name) => names.global.push(name.sym),
                _ => {}
            }
            if let StmtKind::For { .. } | StmtKind::While { .. } = kind {
                names.loops.push((at, after));
            }
            at = if let StmtKind::Def(_) | StmtKind::Class(_) = kind { after } else { StmtId(at.0 + 1) };
        }
        names.outer.iter().for_each(|name| _ = names.own.remove(&name.sym));
        names.global.iter().for_each(|name| _ = names.own.remove(name));
        names
    }

    /// The last statement of a simple one that ends at `end`. Each `lambda` in it comes right after
    /// it, and is made before it sets anything.
    fn last_of(&self, mut end: StmtId) -> StmtId {
        let is_lambda =
            |function: u32| self.tree.functions[function as usize].inner.is_some_and(|inner| inner.is_lambda);
        while let Some(&Stmt { kind: StmtKind::Def(function), end: after }) = self.tree.stmts.get(end.0 as usize)
            && is_lambda(function)
        {
            end = after;
        }
        StmtId(end.0 - 1)
    }

    /// In which expressions these names are variables of a function or of a comprehension.
    pub(super) fn locals(&self, is_one: impl Fn(Sym) -> bool) -> Vec<(Sym, u32, u32)> {
        let tree = &self.tree;
        let mut found = vec![];
        let is_param = tree.params.iter().any(|param| is_one(param.name.sym));
        if is_param || tree.stmts.iter().any(|stmt| set_by(stmt.kind).is_some_and(|name| is_one(name.sym))) {
            for (number, code) in tree.functions.iter().enumerate() {
                let own = self.names_of(number as u32).own;
                found.extend(own.into_keys().filter(|&sym| is_one(sym)).map(|sym| (sym, code.exprs.0, code.exprs.1)));
            }
        }
        let is_round =
            |expr: &Expr| matches!(expr, Expr::Each { target, .. } | Expr::Bind { target, .. } if is_one(target.sym));
        if tree.exprs.iter().any(is_round) {
            for (sym, rounds) in self.rounds().into_iter().filter(|round| is_one(round.0)) {
                found.extend(rounds.into_iter().map(|(from, to, _)| (sym, from, to + 1)));
            }
        }
        found
    }

    /// Finds all variables of comprehensions.
    fn rounds(&self) -> Rounds {
        let mut rounds = Rounds::default();
        for (at, expr) in self.tree.exprs.iter().enumerate() {
            let Expr::Comprehension { each, gives, .. } = *expr else { continue };
            let Expr::Each { target, .. } = self.tree[each] else { unreachable!("this is always its first part") };
            // Its parts come right after it. A call of a `lambda` has variables of its own.
            let is_shared = !matches!(gives, Gives::Each(Way::Lambda) | Gives::Parts(Way::Lambda, _));
            let mut add =
                |name: Name| rounds.entry(name.sym).or_default().push((each.index() as u32, at as u32, is_shared));
            add(target);
            for part in &self.tree.exprs[each.index() + 1..at] {
                match *part {
                    Expr::Bind { target, .. } => add(target),
                    Expr::Part { .. } | Expr::PartOfMany { .. } | Expr::OtherParts { .. } => {}
                    _ => break,
                }
            }
        }
        rounds
    }

    /// Calls `each` for the expressions of a function that don't belong to one inside of it.
    fn each_expr(&self, function: u32, mut each: impl FnMut(u32, Expr, Span)) {
        let exprs = self.tree.functions[function as usize].exprs;
        let inside: Vec<(u32, u32)> = self.inside(function).map(|f| self.tree.functions[f as usize].exprs).collect();
        let mut at = exprs.0;
        while at < exprs.1 {
            match inside.iter().find(|range| range.0 == at && range.1 > at) {
                Some(range) => at = range.1,
                None => {
                    each(at, self.tree.exprs[at as usize], self.tree.expr_spans[at as usize]);
                    at += 1;
                }
            }
        }
    }

    /// The names in a function that aren't its own, and whether it sets them.
    fn used(&self, function: u32, names: &HashMap<u32, Names>, rounds: &Rounds) -> Vec<(Name, bool)> {
        let mine = &names[&function];
        let mut used: Vec<(Name, bool)> = mine.outer.iter().map(|&name| (name, true)).collect();
        let inside = self.tree.functions[function as usize].exprs;
        self.each_expr(function, |at, expr, span| {
            if let Expr::Name(sym) | Expr::Call { callee: sym, .. } = expr
                && !mine.own.contains_key(&sym)
                && !mine.global.contains(&sym)
                && round_with(rounds, sym, (at, at), inside).is_none()
                && used.iter().all(|(name, _)| name.sym != sym)
            {
                used.push((Name { sym, at: span.lo }, false));
            }
        });
        used
    }

    /// Notes that a function needs a variable of one around it, if that has it.
    fn take_along(
        &self,
        function: u32,
        name: Name,
        is_set: bool,
        names: &mut HashMap<u32, Names>,
        cells: &mut Vec<(u32, Name)>,
        rounds: &Rounds,
    ) -> Result<()> {
        // All functions between this one and the owner have to take it along too.
        let mut between = vec![function];
        let exprs = |function: u32| self.tree.functions[function as usize].exprs;
        let owner = loop {
            let last = between[between.len() - 1];
            let outer = self.outer(last);
            let around = outer.map_or((0, u32::MAX), exprs);
            match round_with(rounds, name.sym, exprs(last), around) {
                Some((comprehension, true)) => return Err(self.is_of_comprehension(name, comprehension)),
                Some((_, false)) => break None,
                None => {}
            }
            let Some(outer) = outer else {
                if is_set {
                    let title = format!("no function around this one has a variable `{}`", self.tree.name(name));
                    return fail(title, self.tree.name_span(name), "");
                }
                return Ok(());
            };
            names.entry(outer).or_insert_with(|| self.names_of(outer));
            if names[&outer].global.contains(&name.sym) {
                if is_set {
                    let title = format!("no function around this one has a variable `{}`", self.tree.name(name));
                    let around = self.tree.name(self.tree.functions[outer as usize].name);
                    let label = format!("in `{around}`, it is the one of the module");
                    let problem = Diagnostic::new("E0102", title, self.tree.name_span(name), label);
                    return Err(Box::new(problem.help(format!("`global {}` is what sets that", self.tree.name(name)))));
                }
                return Ok(());
            }
            if names[&outer].own.contains_key(&name.sym) {
                break Some(outer);
            }
            between.push(outer);
        };
        if let Some(owner) = owner {
            let (sets, loops) = (names[&owner].own[&name.sym], &names[&owner].loops);
            let made = self.tree.functions[between[between.len() - 1] as usize].body.0;
            let is_around = |range: &(StmtId, StmtId), at: StmtId| (range.0..range.1).contains(&at);
            // What is set before the function exists, however often, is what it has for good.
            let can_change = is_set
                || sets.last >= made
                || loops.iter().any(|range| is_around(range, made) && is_around(range, sets.last));
            if can_change {
                cells.push((owner, name));
            }
        }
        for function in between {
            let taken = &mut names.get_mut(&function).expect("added above").taken;
            if taken.iter().all(|known| known.sym != name.sym) {
                taken.push(name);
            }
        }
        Ok(())
    }

    /// As a function of its own, a comprehension has normal variables that others can take along.
    #[cold]
    fn is_of_comprehension(&self, name: Name, mut comprehension: u32) -> Box<Diagnostic> {
        while let Expr::Comprehension { gives, each, .. } = self.tree[ExprId::new(comprehension as usize)] {
            if gives != Gives::Inner {
                self.source.keep(Kept { at: self.tree.span(each).lo, what: Part::Generator });
                break;
            }
            comprehension += 1;
        }
        let text = self.tree.name(name);
        let title = format!("a function that uses `{text}` of the comprehension around it is");
        let problem = Diagnostic::unsupported(&title, self.tree.name_span(name));
        let problem = problem.note("in Python, it sees the value of the last round when it is called later");
        Box::new(problem.help(format!("a default keeps the value of each round: `lambda {text}={text}: ...`")))
    }

    fn hidden_class(&mut self, name: Name, fields: &[Param], kind: ClassKind, methods: (u32, u32)) -> u32 {
        let name = Name { sym: self.tree.symbols.fresh(self.tree.name(name)), at: name.at };
        let fields = self.keep_params(fields);
        self.tree.classes.push(Class { name, file: self.file as u32, fields, methods, kind, ..NO_CLASS });
        self.tree.classes.len() as u32 - 1
    }

    fn class_of_inner(&mut self, function: u32, names: &HashMap<u32, Names>, cells: &HashMap<(u32, Sym), u32>) {
        let start = self.tree.taken.len() as u32;
        let around: Vec<u32> = std::iter::successors(self.outer(function), |&f| self.outer(f)).collect();
        for &name in &names[&function].taken {
            let owner = around.iter().find(|f| names.get(f).is_some_and(|n| n.own.contains_key(&name.sym)));
            let cell = owner.and_then(|&owner| cells.get(&(owner, name.sym)).copied());
            self.tree.taken.push(Taken { name, cell });
        }
        let taken = List { start, len: self.tree.taken.len() as u32 - start };
        let field = |name: Name| Param { name, ty: None, default: None, given: Given::ByPlace };
        let mut fields: Vec<Param> = self.tree.taken[taken.range()].iter().map(|taken| field(taken.name)).collect();
        let code = &self.tree.functions[function as usize];
        fields.extend(self.tree.params(code).iter().filter_map(|param| match self.tree[param.default?] {
            Expr::Name(sym) => Some(field(Name { sym, at: param.name.at })),
            _ => None,
        }));
        let name = code.name;
        fields.extend(code.remarks.renamed.into_iter().flatten().map(|sym| field(Name { sym, at: name.at })));
        let class = self.hidden_class(name, &fields, ClassKind::Function, (function, function + 1));
        let code = &mut self.tree.functions[function as usize];
        (code.class, code.object) = (Some(class), Some(class));
        code.inner.as_mut().expect("it is an inner one").taken = taken;
    }
}

//! Generators as arguments: `total(x * x for x in numbers)`.
//!
//! A function that goes over such a parameter once gets its code put in place of the call, and
//! that of the generator into its loop. So each item is made right when the function asks for
//! it, as in Python, and nothing is kept anywhere.

use crate::walk::Checker;
use crate::{Ty, Use};
use std::collections::HashMap;
use typhon_base::Diagnostic;
use typhon_syntax::{Builtin, Expr, ExprId, Function, Gives, Param, StmtId, StmtKind};

/// Why the code of a function can't go over a generator.
enum Trouble {
    Again(ExprId),
    /// Something else happens to it than being gone over from start to end.
    Other(ExprId),
    InLoop(ExprId),
    Never,
}

/// The calls whose function has its code put in their place, in the order of where they are.
type Calls = [(ExprId, u32)];

impl Checker<'_, '_> {
    /// An argument that gives its items one by one, for a function of the program.
    pub(crate) fn single_argument(&mut self, call: ExprId, param: &Param, wanted: Ty, value: ExprId) {
        let tree = self.tree;
        let function = self.taker(param);
        let is_replaced = match tree[call] {
            Expr::Method { name, args } => match self.out.types[tree.args[args.start as usize].value.index()] {
                Ty::Class(class) => self.out.known.implementations(tree, class, name).len() > 1,
                _ => false,
            },
            _ => false,
        };
        let trouble = self.trouble(function, param);
        if trouble.is_none() && !is_replaced {
            self.in_place.push((call, function));
            return self.source_argument(param, wanted, value);
        }
        // It can still be an object that the function gets.
        let ty = self.out.types[value.index()];
        if let Some(object) = self.object_if_kept(value, ty)
            && self.holds_object(param, wanted, object)
        {
            return;
        }
        self.keep_later(value);
        let what = match self.out.types[value.index()] {
            ty @ Ty::Class(_) => format!("passing {} here is", self.a(ty)),
            _ => "passing a generator here is".to_string(),
        };
        let problem = Diagnostic::unsupported(&what, tree.span(value));
        let is_written = matches!(tree[value], Expr::Comprehension { gives: Gives::Each(_), .. });
        let help =
            if is_written { "with `[...]` instead, it is a list" } else { "with `list(...)` around it, it is a list" };
        if is_replaced {
            let label = "other classes have their own";
            let problem = problem.also(tree.name_span(tree.functions[function as usize].name), label);
            return self.report(problem.fix(help, self.listed_items(value)));
        }
        let name = tree.name(param.name);
        let problem = match trouble {
            None => problem,
            Some(Trouble::Again(id)) => problem
                .also(tree.span(id), format!("`{name}` is used again here, but a generator gives its items once")),
            Some(Trouble::Other(id)) => problem.also(tree.span(id), format!("this does something else with `{name}`")),
            Some(Trouble::InLoop(id)) => problem.also(tree.span(id), "this can run several times"),
            Some(Trouble::Never) => problem.also(tree.name_span(param.name), "no loop goes over this"),
        };
        self.report(problem.fix(help, self.listed_items(value)));
    }

    /// The first function that has a parameter.
    fn taker(&self, param: &Param) -> u32 {
        let takers = self.takers.get_or_init(|| {
            let mut takers = HashMap::new();
            for (function, code) in (0..).zip(&self.tree.functions) {
                self.tree.params(code).iter().for_each(|param| _ = takers.entry(param.name).or_insert(function));
            }
            takers
        });
        takers[&param.name]
    }

    /// Whether a function does anything with a parameter but going over it once.
    fn trouble(&self, function: u32, param: &Param) -> Option<Trouble> {
        let (tree, name) = (self.tree, param.name.sym);
        let code = &tree.functions[function as usize];
        let until = self.until(code, name).min(code.exprs.1);
        let mut places = (code.exprs.0..until).map(|id| ExprId::new(id as usize));
        let mut places = places.by_ref().filter(|&id| matches!(tree[id], Expr::Name(other) if other == name));
        let Some(place) = places.next() else { return Some(Trouble::Never) };
        if let Some(again) = places.next() {
            return Some(Trouble::Again(again));
        }
        let size =
            |function: u32| tree.functions[function as usize].exprs.1 - tree.functions[function as usize].exprs.0;
        let is_inner = self.functions_around(place).any(|inner| size(inner) < size(function));
        let statements = || (code.body.0.0..code.body.1.0).map(StmtId);
        let is_set = |at: StmtId| tree[at].kind.sets().is_some_and(|set| set.0.sym == name);
        let is_last = |&at: &StmtId| match tree[at].kind {
            StmtKind::Assign { target, value } => target.sym == name && value.index() as u32 + 1 == until,
            _ => false,
        };
        if is_inner || statements().take_while(|at| !is_last(at)).any(is_set) {
            return Some(Trouble::Other(place));
        }
        // What goes over it, or over its numbered items.
        let mut whole = place;
        let mut around = None;
        for id in (place.index() + 1..until as usize).map(ExprId::new) {
            match tree[id] {
                Expr::Call { callee, args }
                    if let [first, ..] = tree.args[args.range()]
                        && first.value == whole
                        && let Use::Builtin(builtin) = self.out.scope.get(callee) =>
                {
                    if builtin == Builtin::Enumerate {
                        whole = id;
                        continue;
                    }
                    // `max(a, b)` finds the larger one of two lists.
                    let is_one_of_many = tree.args[args.range()].get(1).is_some_and(|arg| arg.name.is_none());
                    let is_best = matches!(builtin, Builtin::Min | Builtin::Max);
                    around = Some((id, takes_items(builtin) && !(is_best && is_one_of_many)));
                    break;
                }
                Expr::Method { name, args }
                    if let [_, items] = tree.args[args.range()]
                        && items.value == whole =>
                {
                    // Nobody may have looked at the function yet, so there are only names.
                    let is_own = |f: &Function| f.class.is_some() && f.name.sym == name;
                    let takes_all = matches!(tree.symbols.name(name), "join" | "extend" | "update" | "union");
                    let own = &tree.functions[tree.prelude.functions as usize..];
                    around = Some((id, takes_all && !own.iter().any(is_own)));
                    break;
                }
                Expr::Each { items, .. } if items == whole => {
                    around = Some((id, true));
                    break;
                }
                _ => {}
            }
        }
        let is_items = |at: StmtId| match tree[at].kind {
            StmtKind::For { items, .. } | StmtKind::Together { value: Some(items) } => items == whole,
            _ => false,
        };
        let is_fine = around.map_or_else(|| statements().any(is_items), |around| around.1);
        if !is_fine {
            return Some(Trouble::Other(around.map_or(place, |around| around.0)));
        }
        // Loops, and the parts of comprehensions that run for each item.
        let at = tree.span(place).lo;
        let in_loop = statements().filter(|&stmt| tree.stmt_span(stmt).lo <= at).any(|stmt| {
            let is_first = match tree[stmt].kind {
                StmtKind::For { items, .. } => self.is_part(items, place),
                StmtKind::While { .. } => false,
                _ => return false,
            };
            let end = tree[stmt].end;
            !is_first && (end >= code.body.1 || tree.stmt_span(end).lo > at)
        });
        let in_comprehension = (place.index() + 1..until as usize).map(ExprId::new).any(|id| match tree[id] {
            Expr::Comprehension { each, .. } => self.is_part(id, place) && !self.is_part(each, place),
            _ => false,
        });
        (in_loop || in_comprehension).then_some(Trouble::InLoop(place))
    }

    fn is_part(&self, whole: ExprId, part: ExprId) -> bool {
        (self.tree.first_of(whole)..=whole.index()).contains(&part.index())
    }

    /// Functions whose code goes in place of their calls can't do that inside of themselves,
    /// and each of those calls makes the program larger.
    pub(crate) fn check_in_place(&mut self) {
        const MOST: u64 = 500;
        let mut calls = std::mem::take(&mut self.in_place);
        calls.sort_unstable();
        let mut known = HashMap::default();
        for &(call, function) in &calls {
            let (copies, span) = (self.copies(function, &calls, &mut known), self.tree.span(call));
            let problem = match copies {
                None => Diagnostic::unsupported("passing a generator to a function that does so with itself is", span),
                Some(copies) if copies > MOST => {
                    Diagnostic::unsupported("passing generators through this many functions is", span)
                }
                _ => continue,
            };
            self.report(problem.help("with a list instead, it is an ordinary call"));
        }
    }

    /// How many functions have their code put into this one, if that ever ends.
    fn copies(&self, function: u32, calls: &Calls, known: &mut HashMap<u32, Option<u64>>) -> Option<u64> {
        if let Some(&copies) = known.get(&function) {
            return copies;
        }
        known.insert(function, None);
        let (first, end) = self.tree.functions[function as usize].exprs;
        let place = |at: u32| calls.partition_point(|call| (call.0.index() as u32) < at);
        let copies = calls[place(first)..place(end)]
            .iter()
            .map(|call| self.copies(call.1, calls, known))
            .try_fold(1, |all: u64, copies| Some(all.saturating_add(copies?)));
        known.insert(function, copies);
        copies
    }
}

/// Built-in functions that go over all of their first argument, or until they know enough.
fn takes_items(builtin: Builtin) -> bool {
    use Builtin::*;
    matches!(builtin, List | Tuple | Set | Dict | Sum | Sorted | Min | Max | Any | All)
}

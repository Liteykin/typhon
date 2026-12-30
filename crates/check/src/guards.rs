//! `-> TypeIs[int]` and `-> TypeGuard[int]`: functions that say what their argument is.
//!
//! Such a function returns a `bool`, and a test of that narrows the argument like `isinstance`
//! does. Nobody checks what the function does to find out. So unless it only is an `isinstance`
//! for that type, the program looks at the value itself and stops if the answer is wrong.

use crate::narrow::{Fact, What};
use crate::walk::Checker;
use crate::{Ty, Use};
use typhon_syntax::{Arg, Builtin, Expr, ExprId, MethodKind, StmtKind, Sym, Tree};

/// What a call of such a function says about its argument.
#[derive(Clone, Copy)]
pub struct Guard {
    pub value: ExprId,
    /// What the argument is if the answer is yes.
    pub ty: Ty,
    /// Whether it is something else if the answer is no.
    pub is_sure: bool,
}

/// The type in `TypeIs[...]` or `TypeGuard[...]`, and whether a no says something too.
pub(crate) fn guarded(tree: &Tree, ty: ExprId) -> Option<(ExprId, bool)> {
    let Expr::Item { object, index } = tree[ty] else { return None };
    match tree[object] {
        Expr::Name(Sym::TYPE_IS) => Some((index, true)),
        Expr::Name(Sym::TYPE_GUARD) => Some((index, false)),
        _ => None,
    }
}

impl Checker<'_, '_> {
    /// Notes that a call asks such a function.
    pub(crate) fn note_guard(&mut self, id: ExprId, function: u32) {
        if self.guard(function).is_some() {
            self.says.insert(id, function);
        }
    }

    /// What a function says about its argument, if it does.
    fn guard(&self, function: u32) -> Option<(ExprId, bool)> {
        guarded(self.tree, self.tree.functions[function as usize].returns?)
    }

    /// The function that a test asks. The test can come after what depends on it, as in
    /// `len(x) if is_text(x) else 0`.
    fn asked_by(&mut self, test: ExprId) -> Option<u32> {
        if test.index() < self.next {
            return self.says.get(&test).copied();
        }
        let tree = self.tree;
        let function = match tree[test] {
            Expr::Call { callee, .. } => match self.out.scope.get(callee) {
                Use::Function(function) => Some(function),
                _ => None,
            },
            Expr::Method { name, args } => match self.type_now(tree.args[args.start as usize].value)? {
                Ty::Class(class) | Ty::Type(class) => self.out.known.classes[class as usize].method(name),
                _ => None,
            },
            _ => None,
        }?;
        (tree.functions[function as usize].generic.is_none() && self.guard(function).is_some()).then_some(function)
    }

    /// Notes what the argument of such a call is, or what it can't be if the answer was no.
    pub(crate) fn assume_guard(&mut self, test: ExprId, holds: bool) {
        let Some(function) = self.asked_by(test) else { return };
        let (wanted, is_sure) = self.guard(function).expect("it was asked for that");
        if !holds && !is_sure {
            return;
        }
        let tree = self.tree;
        let (args, skip) = match tree[test] {
            Expr::Call { args, .. } => (args, 0),
            Expr::Method { args, .. } => (args, 1),
            _ => return,
        };
        let Some(&Arg { value, name: None }) = tree.args[args.range()].get(skip) else { return };
        let (Some(path), Some(now)) = (self.path(value), self.type_now(value)) else { return };
        let ty = self.annotation(wanted, false);
        if [ty, now].contains(&Ty::Unknown) {
            return;
        }
        let anything = self.out.known.anything(now);
        if let Some(name) = anything {
            // Without that, code for a type that never gets there would have nothing to work with.
            for ty in self.out.known.alternatives(ty) {
                self.learn_anything(name, ty);
            }
        }
        let (yes, no) = self.told_apart(now, ty);
        if yes.is_empty() {
            return;
        }
        let learned = self.union_of(&yes);
        if learned != now && !self.only_asks(function, wanted) {
            self.out.guards.insert(test, Guard { value, ty: learned, is_sure });
        }
        // An `Any` can still be anything else.
        if !holds && anything.is_some() {
            return;
        }
        let (nothing, some): (Vec<Ty>, Vec<Ty>) =
            if holds { yes } else { no }.into_iter().partition(|&ty| ty == Ty::None);
        let is_there = nothing.is_empty();
        match some[..] {
            [] if is_there => {}
            [] => self.flow.facts.push(Fact { path, what: What::Nothing }),
            _ => {
                let ty = self.union_of(&some);
                self.flow.facts.push(Fact { path, what: What::Is(ty) });
                self.flow.facts.extend(is_there.then_some(Fact { path, what: What::Something }));
            }
        }
    }

    /// Which of the types that a value can have are a part of another one, and which aren't.
    fn told_apart(&self, now: Ty, wanted: Ty) -> (Vec<Ty>, Vec<Ty>) {
        let known = &self.out.known;
        let all = |ty: Ty| {
            let mut all = known.alternatives(ty);
            all.extend(matches!(ty, Ty::Maybe(_)).then_some(Ty::None));
            all
        };
        let wanted = all(wanted);
        let (mut yes, mut no) = (vec![], vec![]);
        for ty in all(now) {
            if wanted.iter().any(|&wanted| known.fits(ty, wanted)) {
                yes.push(ty);
                continue;
            }
            let is_below = |&&wanted: &&Ty| match (wanted, ty) {
                (Ty::Class(class), Ty::Class(base)) => known.is_below(class, base),
                _ => false,
            };
            yes.extend(wanted.iter().filter(is_below));
            no.push(ty);
        }
        (yes, no)
    }

    /// Whether a function is only `return isinstance(value, T)` for the type that it says.
    fn only_asks(&mut self, function: u32, wanted: ExprId) -> bool {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let mut body = tree.block(code.body.0, code.body.1).map(|stmt| tree[stmt].kind);
        let (Some(StmtKind::Return(Some(value))), None) = (body.next(), body.next()) else { return false };
        let Expr::Call { callee, args } = tree[value] else { return false };
        let ([asked, classes], true) = (&tree.args[args.range()], callee == Sym::of(Builtin::IsInstance)) else {
            return false;
        };
        let skip = (code.class.is_some() && code.kind != MethodKind::Static) as usize;
        let is_same = |class: ExprId, ty: ExprId| match (tree[class], tree[ty]) {
            (Expr::Name(class), Expr::Name(ty)) => {
                class == ty
                    && !matches!(self.out.scope.get(ty), Use::Class(class) if tree.classes[class as usize].generic.is_some())
            }
            _ => false,
        };
        tree.params(code)
            .get(skip)
            .is_some_and(|param| matches!(tree[asked.value], Expr::Name(name) if name == param.name.sym))
            && is_same(classes.value, wanted)
    }
}

//! What a function that is there for several types doesn't need for these ones.
//!
//! The code of a generic function or one with `@overload` is checked for each of its types. A
//! test such as `isinstance(x, int)` is decided then, and what it rules out would only cause
//! errors about code that never runs. So that goes away, and everybody after the checker has less
//! to do.

use crate::walk::Checker;
use crate::{Ty, Types};
use std::collections::HashSet;
use typhon_syntax::{Builtin, Expr, ExprId, LeftOut, Like, List, Protocol, StmtId, StmtKind, Sym, Tree};

/// Takes these out of the tree, and notes the functions that were inside.
pub(crate) fn apply(found: Vec<LeftOut>, gone: &mut HashSet<u32>, tree: &mut Tree<'_>) {
    for what in found {
        let exprs = match what {
            LeftOut::Stmts(first, end) => tree.expressions(tree.first_expression(first), first, end),
            LeftOut::Side(id, _) | LeftOut::Parts(id, _) => tree.first_of(id)..id.index(),
        };
        if let LeftOut::Stmts(first, end) = what {
            // The code of one inside comes after its own statement.
            let is_inside = |body: StmtId| first < body && body < end && !tree.is_of_test(body, exprs.start);
            let inner = tree.functions.iter().enumerate().filter(|(_, f)| f.inner.is_some() && is_inside(f.body.0));
            gone.extend(inner.map(|(number, _)| number as u32));
        }
        // What stands for `abs` as a value isn't written there.
        let is_function = |&at: &usize| matches!(tree.exprs[at], Expr::Closure { .. });
        let functions: Vec<(usize, Expr)> = exprs.filter(is_function).map(|at| (at, tree.exprs[at])).collect();
        tree.leave_out(what);
        for (at, function) in functions {
            if let (Expr::Closure { function, .. }, Expr::NoneValue) = (function, tree.exprs[at]) {
                gone.insert(function);
            }
        }
    }
}

impl Checker<'_, '_> {
    /// Whether this is code of a function that is there for several types.
    pub(crate) fn is_for_types(&self, function: u32) -> bool {
        let code = |function: u32| &self.tree.functions[function as usize];
        let outer = |&function: &u32| code(function).inner.map(|inner| inner.outer).unwrap_or(None);
        self.clues.is_none()
            && (!self.given.is_empty()
                || std::iter::successors(Some(function), outer).any(|function| code(function).remarks.is_overload))
    }

    /// The answer of a test, if the types that this code is for decide it.
    pub(crate) fn decided(&mut self, test: ExprId) -> Option<bool> {
        if !self.for_types {
            return None;
        }
        let answer = [true, false].into_iter().find(|&holds| self.is_certain(test, holds));
        self.is_decided |= answer.is_some();
        answer
    }

    /// Whether the rest of a block is only there for other types.
    pub(crate) fn leaves_rest(&mut self, first: StmtId, end: StmtId) -> bool {
        if !self.is_decided || self.flow.reachable {
            return false;
        }
        let tree = self.tree;
        let exprs = tree.expressions(tree.first_expression(first), first, end);
        self.skip_to(exprs.end.max(self.next));
        let is_left = |id: StmtId| !matches!(tree[id].kind, StmtKind::Pass) && !tree.is_of_test(id, exprs.start);
        if (first.0..end.0).any(|id| is_left(StmtId(id))) {
            self.leave_out(LeftOut::Stmts(first, end));
        }
        true
    }

    pub(crate) fn leave_out(&mut self, what: LeftOut) {
        self.lessons.left_out.push(what);
    }

    /// Code only goes away for good once this look found nothing else. Until then, the program
    /// could still give a parameter other types than those that decided a test.
    pub(crate) fn settle_left_out(&mut self) {
        match self.lessons.is_new {
            true => self.lessons.left_out.clear(),
            false => self.lessons.is_new = !self.lessons.left_out.is_empty(),
        }
    }

    /// The only side of `a if test else b` that these types can want.
    pub(crate) fn only_side(&mut self, id: ExprId) -> Option<ExprId> {
        let Expr::IfElse { test, then, other } = self.tree[id] else { return None };
        let wanted = if self.decided(test)? { then } else { other };
        if self.does_something(self.tree.first_of(test), test) || self.sets_something(id) {
            return None;
        }
        self.leave_out(LeftOut::Side(id, wanted));
        Some(wanted)
    }

    /// The parts of an `and` or `or` up to the one that decides it.
    pub(crate) fn needed_parts(&mut self, id: ExprId, items: List, is_or: bool) -> List {
        if !self.for_types || items.len < 2 {
            return items;
        }
        let all = &self.tree.items[items.range()];
        let Some(last) = all.iter().position(|&item| self.is_certain(item, is_or)) else { return items };
        if last + 1 == all.len() || self.sets_something(id) {
            return items;
        }
        self.leave_out(LeftOut::Parts(id, last as u32 + 1));
        List { len: last as u32 + 1, ..items }
    }

    /// Whether `isinstance` can't be true for a value with this type. Where the types here say
    /// less than Python knows, nobody can tell.
    pub(crate) fn is_never_one_of(&self, ty: Ty, classes: ExprId) -> bool {
        let known = &self.out.known;
        let class_of = |class: u16| &self.tree.classes[class as usize];
        let wanted = self.tested_classes(classes);
        let count = if let Expr::Tuple(all) = self.tree[classes] { all.len as usize } else { 1 };
        let is_plain = |ty: &Ty| match *ty {
            Ty::Int | Ty::Float | Ty::Bool | Ty::Str | Ty::List(_) | Ty::Dict(_) | Ty::Set(_) | Ty::Tuple(_) => true,
            // The object of an `IntEnum` is an `int` too.
            Ty::Class(class) => {
                let is_number = class_of(class).is_enum() && class_of(class).like != Like::Nothing;
                !is_number && !self.is_dict_in_python(*ty)
            }
            _ => false,
        };
        let is_clear = |wanted: &Ty| match *wanted {
            Ty::BuiltIn(builtin) => Types::is_type(builtin),
            Ty::Type(class) => class_of(class).generic.is_none() && class_of(class).protocol == Protocol::No,
            _ => false,
        };
        self.lacks_dictionaries(Some(ty), classes).is_some()
            || wanted.len() == count
                && wanted.iter().all(is_clear)
                && known.alternatives(ty).iter().all(is_plain)
                && known.split(ty, &wanted, true).is_empty()
    }

    fn sets_something(&self, id: ExprId) -> bool {
        self.tree.has_named_in(self.tree.first_of(id), id.index() + 1)
    }

    /// Whether a test does more than to look at something.
    fn does_something(&self, from: usize, test: ExprId) -> bool {
        self.tree.exprs[from..=test.index()].iter().any(|expr| match *expr {
            Expr::Call { callee, .. } => callee != Sym::of(Builtin::IsInstance),
            Expr::Method { .. } | Expr::Apply(_) => true,
            _ => false,
        })
    }
}

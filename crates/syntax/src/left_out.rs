//! Code that never runs for the types that a function was made for.
//!
//! `if isinstance(x, int):` in a function for a `str` decides nothing at run time, and what is
//! below it would make no sense there. The checker finds such places, and here they go away
//! before anybody else sees them.

use crate::tree::{Expr, ExprId, Function, List, Stmt, StmtId, StmtKind, Tree};
use std::ops::Range;

/// Something in a function that is there for other types.
#[derive(Clone, Copy, Debug)]
pub enum LeftOut {
    /// All statements between these two.
    Stmts(StmtId, StmtId),
    /// `a if test else b`, where only this side is ever wanted.
    Side(ExprId, ExprId),
    /// The parts of an `and` or `or`, but for the first ones, of which there are this many.
    Parts(ExprId, u32),
}

impl StmtKind {
    /// The last expression that belongs to a statement itself.
    pub fn last_expression(self) -> Option<usize> {
        let last = |ids: &[Option<ExprId>]| ids.iter().flatten().map(|id| id.index()).max();
        match self {
            StmtKind::Assign { value, .. } | StmtKind::AssignSame { value, .. } | StmtKind::Update { value, .. } => {
                last(&[Some(value)])
            }
            StmtKind::Declare { ty, value, .. } => last(&[Some(ty), value]),
            StmtKind::Put { place, value }
            | StmtKind::PutSame { place, value }
            | StmtKind::Change { place, value, .. } => last(&[Some(place), Some(value)]),
            StmtKind::PutTyped { place, ty, value } => last(&[Some(place), Some(ty), value]),
            StmtKind::If { test, .. } | StmtKind::While { test, .. } => last(&[Some(test)]),
            StmtKind::For { items, .. } => last(&[Some(items)]),
            StmtKind::Return(value) => last(&[value]),
            StmtKind::Yield(value) => last(&[Some(value)]),
            StmtKind::Assert { test, message } => last(&[Some(test), message]),
            StmtKind::Expr(value) | StmtKind::Delete(value) => last(&[Some(value)]),
            StmtKind::Together { value } => last(&[value]),
            StmtKind::Named { value, .. } => last(&[Some(value)]),
            StmtKind::Raise { value, cause } => last(&[value, cause]),
            StmtKind::Leave { left, raised, .. } => last(&[Some(left), Some(raised)]),
            StmtKind::Except { classes, .. } => last(&[classes]),
            StmtKind::Def(_) | StmtKind::Class(_) => None,
            StmtKind::Break | StmtKind::Continue | StmtKind::Pass | StmtKind::Global(_) => None,
            StmtKind::Nonlocal(_) | StmtKind::Forget(_) | StmtKind::Try { .. } => None,
        }
    }
}

impl Tree<'_> {
    /// The first expression that can belong to a statement.
    pub fn first_expression(&self, id: StmtId) -> usize {
        let mut first = 1;
        for at in (0..id.0).rev() {
            let kind = self[StmtId(at)].kind;
            let last = match kind {
                // The function that it is in.
                StmtKind::Def(function) if self[StmtId(at)].end > id => {
                    return first.max(self.functions[function as usize].exprs.0 as usize);
                }
                StmtKind::Def(function) => Some(self.functions[function as usize].exprs.1 as usize - 1),
                _ => kind.last_expression(),
            };
            let Some(last) = last else { continue };
            first = first.max(last + 1);
            // The statement that these are written in goes on after them.
            let is_inside = matches!(kind, StmtKind::Named { .. }) || self.is_of_lambda(StmtId(at), id);
            if !is_inside {
                break;
            }
        }
        first
    }

    /// Whether this is a `lambda` or what one returns, or a part of a generator that something keeps.
    fn is_of_lambda(&self, id: StmtId, next: StmtId) -> bool {
        let is_in = |code: &Function| {
            let is_small = code.yields && code.inner.is_some_and(|inner| inner.is_lambda);
            is_small && (code.body.0..code.body.1).contains(&id) && !(code.body.0..code.body.1).contains(&next)
        };
        if self.has_kept && self.functions.iter().any(is_in) {
            return true;
        }
        let is_lambda = |kind: StmtKind| {
            let StmtKind::Def(function) = kind else { return false };
            self.functions[function as usize].inner.is_some_and(|inner| inner.is_lambda)
        };
        let is_result = matches!(self[id].kind, StmtKind::Return(_)) && id.0 > 0;
        is_lambda(self[id].kind) || is_result && is_lambda(self[StmtId(id.0 - 1)].kind)
    }

    /// The expressions of some statements. `from` is the first one that belongs to them.
    pub fn expressions(&self, from: usize, first: StmtId, end: StmtId) -> Range<usize> {
        let last = (first.0..end.0).filter_map(|at| self[StmtId(at)].kind.last_expression()).max();
        from..last.map_or(from, |last| last + 1).max(from)
    }

    /// Whether a statement of a block whose own expressions begin at `start` belongs to the test
    /// before it, which stays. The variables it sets and the code of its `lambda`s are noted there.
    pub fn is_of_test(&self, id: StmtId, start: usize) -> bool {
        match self[id].kind {
            StmtKind::Def(function) => {
                let function = &self.functions[function as usize];
                function.inner.is_some_and(|inner| inner.is_lambda) && function.exprs.1 as usize <= start
            }
            kind => kind.last_expression().is_some_and(|last| last < start),
        }
    }

    /// Takes something out of the tree. Nothing moves, so all numbers stay what they are.
    pub fn leave_out(&mut self, what: LeftOut) {
        match what {
            LeftOut::Stmts(first, end) => {
                // Other types may need them.
                for generic in &mut self.generics {
                    if (generic.stmts.0..generic.stmts.1).contains(&first.0) && generic.code.is_empty() {
                        generic.code = self.stmts[generic.stmts.0 as usize..generic.stmts.1 as usize].to_vec();
                    }
                }
                let exprs = self.expressions(self.first_expression(first), first, end);
                for index in first.0..end.0 {
                    if !self.is_of_test(StmtId(index), exprs.start) {
                        self.stmts[index as usize] = Stmt { kind: StmtKind::Pass, end: StmtId(index + 1) };
                    }
                }
                self.exprs[exprs].fill(Expr::NoneValue);
            }
            // The code around them can be gone already.
            LeftOut::Side(id, _) | LeftOut::Parts(id, _) if matches!(self.exprs[id.index()], Expr::NoneValue) => {}
            LeftOut::Side(id, wanted) => {
                let Expr::IfElse { test, then, other } = self.exprs[id.index()] else {
                    unreachable!("only this one has sides")
                };
                self.keep_only(id, vec![test, then, other], &[wanted]);
                // An `and` of only one value is that value.
                let start = self.items.len() as u32;
                self.items.push(wanted);
                self.exprs[id.index()] = Expr::And(List { start, len: 1 });
            }
            LeftOut::Parts(id, count) => {
                let (Expr::And(items) | Expr::Or(items)) = &mut self.exprs[id.index()] else {
                    unreachable!("only these have parts")
                };
                let all = items.range();
                items.len = count;
                let all = self.items[all].to_vec();
                let kept = all[..count as usize].to_vec();
                self.keep_only(id, all, &kept);
            }
        }
    }

    /// Only these parts of an expression stay. Each one starts where the one before it ends.
    fn keep_only(&mut self, id: ExprId, mut parts: Vec<ExprId>, wanted: &[ExprId]) {
        parts.sort_unstable_by_key(|part| part.index());
        let mut start = self.first_of(id);
        for part in parts {
            let end = part.index() + 1;
            if !wanted.contains(&part) {
                self.exprs[start..end].fill(Expr::NoneValue);
            }
            start = end;
        }
    }
}

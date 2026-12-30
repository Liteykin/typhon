//! Sums of floats where it doesn't matter that Python's sum of nothing is the int 0.
//!
//! If a program only computes floats with it, compares it or shows its decimals, nobody can tell
//! that from 0.0, so there is no reason to stop.

use crate::walk::Checker;
use crate::{Ty, Use};
use std::ops::Range;
use typhon_base::Source;
use typhon_syntax::{BinaryOp, Builtin, CompareOp, Conversion, Expr, ExprId, StmtKind, Sym};

/// What can be an int while the program runs, although its type is `float`.
#[derive(Default)]
struct Hidden {
    values: Vec<ExprId>,
    /// Variables, and where the code begins that they belong to.
    names: Vec<(Sym, usize)>,
}

/// Expressions and statements that can use a variable or a value.
struct Code {
    exprs: Range<usize>,
    stmts: Range<usize>,
    /// Whether this is the main file and not one of its functions.
    is_module: bool,
}

impl Checker<'_, '_> {
    pub(crate) fn check_sums(&mut self) {
        let mut hidden = Hidden::default();
        for sum in std::mem::take(&mut self.sums) {
            if self.out.types[sum.index()] == Ty::Float && self.hides_zero(sum, &mut hidden) {
                self.out.any_zero.insert(sum);
            }
        }
    }

    fn hides_zero(&self, sum: ExprId, hidden: &mut Hidden) -> bool {
        let Some(code) = self.code_around(sum) else { return false };
        hidden.values.push(sum);
        if self.is_only_a_number(sum, &code, hidden) {
            return true;
        }
        let mut uses = self.tree.stmts[code.stmts.clone()].iter().filter_map(|stmt| match stmt.kind {
            StmtKind::Assign { target, value }
            | StmtKind::AssignSame { target, value }
            | StmtKind::Declare { target, value: Some(value), .. }
            | StmtKind::Update { target, value, .. }
                if value == sum =>
            {
                Some((target.sym, stmt.kind))
            }
            _ => None,
        });
        let is_fine = match (uses.next(), uses.next()) {
            (Some((name, StmtKind::Update { op, .. })), None) => {
                self.is_float_variable(name, &code)
                    && (op == BinaryOp::Div || !hidden.names.contains(&(name, code.exprs.start)))
            }
            (Some((name, _)), None) if self.is_float_variable(name, &code) => {
                let variable = (name, code.exprs.start);
                let is_new = !hidden.names.contains(&variable);
                hidden.names.push(variable);
                let is_fine = !is_new || self.is_only_read_as_number(name, &code, hidden);
                if !is_fine {
                    hidden.names.pop();
                }
                is_fine
            }
            _ => false,
        };
        if !is_fine {
            hidden.values.pop();
        }
        is_fine
    }

    /// The function that computes something, or the main file. Nobody knows who else reads the
    /// variables of other files.
    fn code_around(&self, id: ExprId) -> Option<Code> {
        let at = id.index() as u32;
        let around = self.tree.functions.iter().filter(|f| (f.exprs.0..f.exprs.1).contains(&at));
        if let Some(function) = around.min_by_key(|f| f.exprs.1 - f.exprs.0) {
            let (exprs, body) = (function.exprs, function.body);
            // Functions inside of this one can read and set what they share with it.
            return (function.cells.len == 0 && function.inner.is_none()).then_some(Code {
                exprs: exprs.0 as usize..exprs.1 as usize,
                stmts: body.0.0 as usize..body.1.0 as usize,
                is_module: false,
            });
        }
        let is_main = self.source.file_of(self.tree.span(id).lo) == Source::MAIN;
        is_main.then_some(Code { exprs: 0..self.tree.exprs.len(), stmts: 0..self.tree.stmts.len(), is_module: true })
    }

    /// Whether all that a variable ever gets are floats.
    fn is_float_variable(&self, name: Sym, code: &Code) -> bool {
        let is_float = |id: ExprId| self.out.types[id.index()] == Ty::Float;
        self.tree.stmts[code.stmts.clone()].iter().all(|stmt| match stmt.kind {
            StmtKind::Global(other) | StmtKind::Nonlocal(other) => code.is_module || other.sym != name,
            StmtKind::Declare { target, ty, .. } if target.sym == name && !is_float(ty) => false,
            StmtKind::Update { target, value, .. } => target.sym != name || is_float(value),
            kind => kind.sets().is_none_or(|(target, value)| target.sym != name || value.is_some_and(is_float)),
        }) && self.tree.stmts[code.stmts.clone()].iter().any(|stmt| {
            let first = stmt.kind.sets();
            first.is_some_and(|(target, value)| target.sym == name && value.is_some())
        })
    }

    fn is_only_read_as_number(&self, name: Sym, code: &Code, hidden: &mut Hidden) -> bool {
        let is_read = |&at: &usize| matches!(self.tree.exprs[at], Expr::Name(other) if other == name);
        let reads = code.exprs.clone().filter(is_read).map(ExprId::new);
        let is_changed_by_int = |stmt: StmtKind| match stmt {
            StmtKind::Update { target, value, .. } => target.sym == name && self.can_be_int(value, code, hidden),
            _ => false,
        };
        !self.tree.stmts[code.stmts.clone()].iter().any(|stmt| is_changed_by_int(stmt.kind))
            && reads.collect::<Vec<_>>().into_iter().all(|read| self.is_only_a_number(read, code, hidden))
    }

    fn can_be_int(&self, id: ExprId, code: &Code, hidden: &Hidden) -> bool {
        self.out.types[id.index()] != Ty::Float
            || hidden.values.contains(&id)
            || matches!(self.tree[id], Expr::Name(name) if hidden.names.contains(&(name, code.exprs.start)))
    }

    /// Whether what uses a value does the same with 0 and with 0.0.
    fn is_only_a_number(&self, id: ExprId, code: &Code, hidden: &mut Hidden) -> bool {
        let tree = self.tree;
        let is_number = |id: ExprId| self.out.types[id.index()].is_number();
        let has_same_order = |op: CompareOp| {
            use CompareOp::*;
            matches!(op, Eq | Ne | Lt | Le | Gt | Ge)
        };
        for user in (id.index() + 1..code.exprs.end).map(ExprId::new) {
            match tree[user] {
                Expr::Binary(op, left, right) if left == id || right == id => {
                    let other = if left == id { right } else { left };
                    let is_division = op == BinaryOp::Div && is_number(other);
                    return is_division || !self.can_be_int(other, code, hidden);
                }
                Expr::Compare(op, left, right) if left == id || right == id => {
                    return has_same_order(op) && is_number(left) && is_number(right);
                }
                Expr::Chain(links) if tree.links[links.range()].iter().any(|link| link.1 == id) => {
                    let links = &tree.links[links.range()];
                    return links.iter().all(|link| is_number(link.1))
                        && links[1..].iter().all(|link| has_same_order(link.0));
                }
                Expr::IfElse { then, other, .. } if then == id || other == id => {
                    hidden.values.push(user);
                    return self.is_only_a_number(user, code, hidden);
                }
                Expr::Show { value, how: Conversion::None | Conversion::Number, format: Some(format) }
                    if value == id =>
                {
                    let Expr::Str(text) = tree[format] else { return false };
                    return tree.texts[text as usize].ends_with(['e', 'E', 'f', 'F', 'g', 'G', '%']);
                }
                Expr::Call { callee, args } if tree.args[args.range()].iter().any(|arg| arg.value == id) => {
                    return match self.out.scope.get(callee) {
                        Use::Builtin(builtin) => builtin == Builtin::Float,
                        Use::Function(function) => self.is_in_library(tree.functions[function as usize].name, "math"),
                        _ => false,
                    };
                }
                _ => {}
            }
        }
        false
    }
}

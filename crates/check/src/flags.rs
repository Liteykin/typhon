//! The members of an `IntFlag`. They are numbers, but `|`, `&` and `^` make another member of them.

use crate::walk::Checker;
use crate::*;
use typhon_syntax::{BinaryOp, ExprId, Like};

impl Checker<'_, '_> {
    fn is_int_flag(&self, ty: Ty) -> bool {
        let Ty::Class(class) = ty else { return false };
        let class = &self.tree.classes[class as usize];
        class.is_flag && class.like != Like::Nothing
    }

    /// `left op right`, if Python asks the class of a flag. That is the one on the left side, or
    /// the one on the right side of an `int`. A `bool` or the member of an `IntEnum` on the left
    /// side makes a number.
    pub(crate) fn flag_operation(&mut self, id: ExprId, op: BinaryOp, (l, right, r): (Ty, ExprId, Ty)) -> Option<Ty> {
        if !matches!(op, BinaryOp::Or | BinaryOp::And | BinaryOp::Xor) {
            return None;
        }
        if self.is_int_flag(l) {
            let r = self.flag_operand(right, r);
            return self.special_operation(id, op, l, r);
        }
        (l == Ty::Int && self.is_int_flag(r)).then(|| self.special_operation(id, op, l, r)).flatten()
    }

    /// The number that a flag is combined with.
    pub(crate) fn flag_operand(&mut self, right: ExprId, r: Ty) -> Ty {
        let r = if let Ty::Class(_) = r { self.plain(right) } else { r };
        match r {
            Ty::Bool => {
                self.fit(right, Ty::Int, None);
                Ty::Unknown
            }
            r => r,
        }
    }

    /// `flag |= right`
    pub(crate) fn operand_of_change(&mut self, op: BinaryOp, l: Ty, right: ExprId, r: Ty) -> Ty {
        let is_combined = matches!(op, BinaryOp::Or | BinaryOp::And | BinaryOp::Xor) && self.is_int_flag(l);
        if is_combined { self.flag_operand(right, r) } else { r }
    }
}

//! What an operator gives after each method that Python asked has returned `NotImplemented`. An
//! object that is a number or a text too still has what the built-in type does with it.

use crate::Constant;
use crate::build::Builder;
use typhon_check::Special;
use typhon_ir::*;
use typhon_syntax::{BinaryOp, CompareOp, Side, Sym};

/// What a method stands for.
#[derive(Clone, Copy)]
enum Asked {
    Order(CompareOp),
    Equality(CompareOp),
    Number(BinaryOp),
}

fn asked_by(name: Sym, is_swapped: bool) -> Option<Asked> {
    use CompareOp::*;
    if let Some(op) = [Eq, Ne].into_iter().find(|&op| Sym::comparison(op) == name) {
        return Some(Asked::Equality(op));
    }
    if let Some(op) = [Lt, Le, Gt, Ge].into_iter().find(|&op| Sym::comparison(op) == name) {
        return Some(Asked::Order(if is_swapped { op.turned() } else { op }));
    }
    let is_it = |op: &BinaryOp| [Side::Left, Side::Right].iter().any(|&side| Sym::binary(*op, side) == name);
    BinaryOp::ALL.into_iter().find(is_it).map(Asked::Number)
}

impl Builder<'_, '_, '_> {
    /// Does what the built-in type of one side does. `None` if there is no such type, or if it has
    /// no say in this. `are_both_asked` tells that both sides have a method for the operator.
    pub fn by_built_in(
        &mut self,
        special: Special,
        (left, right): (Val, Val),
        are_both_asked: bool,
        wanted: Type,
    ) -> Option<Val> {
        let asked = asked_by(special.name, special.is_swapped)?;
        let classes = [left, right].map(|side| self.class_behind(side));
        let stands = classes.map(|class| class.is_some_and(|class| self.is_number_or_text(class)));
        if are_both_asked || !stands.contains(&true) || (0..2).any(|side| classes[side].is_some() && !stands[side]) {
            return None;
        }
        let known = &self.program.checked.known;
        let is_same = classes[0].is_some() && classes[0] == classes[1];
        match asked {
            Asked::Order(_) => {}
            // The same method was asked twice.
            _ if is_same && known.family(classes[0]?).count() == 1 => return None,
            _ if is_same => {
                self.not_yet();
                return Some(self.zero(wanted));
            }
            Asked::Equality(_) => {
                let has_own = |class: Option<u16>| {
                    let method = class.and_then(|class| known.classes[class as usize].method(Sym::EQ));
                    method.is_some_and(|method| self.program.is_written(method))
                };
                if classes.into_iter().all(has_own) {
                    return None;
                }
            }
            Asked::Number(_) => {}
        }
        Some(self.when_plain(left, &mut |b, left| {
            b.when_plain(right, &mut |b, right| b.calculate_plain(asked, left, right, wanted))
        }))
    }

    fn class_behind(&self, value: Val) -> Option<u16> {
        match self.f.ty(value) {
            Type::Ref(shape) | Type::Value(shape) => self.program.class_with(shape),
            _ => None,
        }
    }

    fn is_number_or_text(&self, class: u16) -> bool {
        let checked = self.program.checked;
        let plain = checked.known.classes[class as usize].plain();
        let returns = plain.and_then(|method| self.program.whole.signatures[method as usize].returns);
        matches!(returns, Some(Type::Int | Type::Float | Type::Text))
    }

    fn when_plain(&mut self, value: Val, each: &mut dyn FnMut(&mut Self, Val) -> Val) -> Val {
        match self.class_behind(value) {
            Some(_) => self.as_plain(value, None, Constant::Bool(false), each),
            None => each(self, value),
        }
    }

    fn not_yet(&mut self) {
        self.fails(Failure::NotYet, "this operator after a method that returned `NotImplemented` is not supported yet");
    }

    fn calculate_plain(&mut self, asked: Asked, left: Val, right: Val, wanted: Type) -> Val {
        let types = [left, right].map(|side| self.f.ty(side));
        let are_numbers = types.iter().all(|ty| matches!(ty, Type::Int | Type::Float | Type::Bool));
        let are_texts = types == [Type::Text; 2];
        let is_known = types.iter().all(|ty| matches!(*ty, Type::Int | Type::Float | Type::Bool | Type::Text));
        let returns = match asked {
            Asked::Order(op) | Asked::Equality(op) if are_numbers || are_texts => return self.compare(op, left, right),
            Asked::Equality(op) if is_known => return self.constant(Constant::Bool(op == CompareOp::Ne)),
            Asked::Number(op) if are_numbers => result_of(op, types),
            Asked::Number(BinaryOp::Add) if are_texts => Some(Type::Text),
            Asked::Number(BinaryOp::Mul) if is_known && types.contains(&Type::Int) => Some(Type::Text),
            Asked::Number(BinaryOp::Mod) => None,
            _ if is_known => {
                let never = self.constant(Constant::Bool(false));
                self.check(never, Failure::NoOperator);
                return self.zero(wanted);
            }
            _ => None,
        };
        match asked {
            Asked::Number(op) if returns == Some(wanted) && are_numbers => self.arithmetic(op, left, right, false),
            Asked::Number(op) if returns == Some(wanted) => self.text_operator(op, left, right),
            _ => {
                self.not_yet();
                self.zero(wanted)
            }
        }
    }
}

/// The type of what an operator makes of two numbers, if that is always the same.
pub fn result_of(op: BinaryOp, types: [Type; 2]) -> Option<Type> {
    use BinaryOp::*;
    let has_float = types.contains(&Type::Float);
    match op {
        Div => Some(Type::Float),
        Add | Sub | Mul | FloorDiv | Mod => Some(if has_float { Type::Float } else { Type::Int }),
        And | Or | Xor | Shl | Shr if !has_float && types.contains(&Type::Int) => Some(Type::Int),
        _ => None,
    }
}

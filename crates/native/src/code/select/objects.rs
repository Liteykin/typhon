//! Makes objects and takes owners from them without a call, as long as nothing unusual happens.

use super::*;
use typhon_ir::layout::{NOTED, OWNERS, SHAPE};
use typhon_runtime::{Objects, WANTS_SEARCH};

/// What the code for an object depends on.
#[derive(Clone, Copy)]
pub struct Look {
    /// See [`typhon_runtime::Shape::pieces`].
    pieces: Option<usize>,
    in_circle: bool,
}

impl Look {
    pub fn all(objects: &Objects) -> Vec<Look> {
        objects.shapes().iter().map(|shape| Look { pieces: shape.pieces(), in_circle: shape.in_circle }).collect()
    }

    /// Everything about the shapes that decides the code of a function, as numbers.
    pub fn of<'f>(f: &'f Function, looks: &'f [Look]) -> impl Iterator<Item = u64> + 'f {
        let shape = |&op: &Op| {
            let Op::Runtime(routine, args) = op else { return None };
            let first = *f.list(args).first()?;
            match (routine, f.op(first), f.ty(first)) {
                (Routine::New, Op::Int(number), _) => Some(number as usize),
                (Routine::Drop, _, Type::Ref(shape)) => Some(shape.0 as usize),
                _ => None,
            }
        };
        let number = |look: &Look| look.pieces.map_or(0, |pieces| (pieces as u64) << 1 | look.in_circle as u64);
        f.ops.iter().filter_map(shape).filter_map(|shape| looks.get(shape)).map(number)
    }
}

impl<M: Machine> Selector<'_, M> {
    /// Makes an object in the first free piece of memory. Says whether that is possible.
    pub(super) fn make(&mut self, list: &[Val], args: &[Value], to: Value) -> bool {
        let Some(number) = self.int(list[0]) else { return false };
        let Look { pieces: Some(pieces), in_circle } = self.looks[number as usize] else { return false };
        let mut first = self.new_int();
        self.load_context(first, Size::Word, pieces);
        if in_circle {
            // The runtime looks for circles before it makes another object that can be in one.
            let (wants, none) = (self.new_int(), self.constant(Constant::Int(0)));
            self.load_context(wants, Size::Word, WANTS_SEARCH);
            let (is_free, found) = (self.is_zero(wants), self.new_int());
            self.select(found, is_free, first, none);
            first = found;
        }
        let is_missing = self.is_zero(first);
        self.rare(to, is_missing, first, Routine::Ready, args);
        let next = self.new_int();
        self.emit(Code::Load(Size::Word, 0), next, [to, NONE, NONE, NONE], 0);
        self.store_context(Size::Word, pieces, next);
        let header = self.constant(Constant::Int(number << SHAPE | 1));
        self.emit(Code::Store(Size::Word, 0), NONE, [to, NONE, header, NONE], 0);
        true
    }

    /// Takes an owner from an object that often has more of them. Says whether that is possible.
    pub(super) fn lose(&mut self, object: Val, args: &[Value]) -> bool {
        let Type::Ref(shape) = self.f.ty(object) else { return false };
        let Look { pieces: Some(_), in_circle } = self.looks[shape.0 as usize] else { return false };
        if !self.is_some(object) || self.f.can_be_code(object) {
            return false;
        }
        let header = self.new_int();
        self.emit(Code::Load(Size::Word, 0), header, [args[0], NONE, NONE, NONE], 0);
        let rest = self.new_math(Math::Add, header, Side::Number(-1));
        self.emit(Code::Store(Size::Word, 0), NONE, [args[0], NONE, rest, NONE], 0);
        // One that can be in a circle has to be noted, unless it is already. An object of a class
        // that inherits from this one can be in a circle although others can't.
        let usual = i64::from(shape.0) << SHAPE | if in_circle { NOTED as i64 } else { 0 };
        let owners = self.new_math(Math::Xor, rest, Side::Number(usual));
        // Without any owner, this is a very large number.
        let others = self.new_math(Math::Add, owners, Side::Number(-1));
        let is_unusual = self.compare(Cond::NotBelow, others, Side::Number(OWNERS as i64));
        let call = self.new_call(Callee::Routine(Routine::Dropped), args, NONE);
        self.emit_rare(NONE, is_unusual, NONE, call);
        true
    }
}

//! A fingerprint of everything that decides a function's machine code. Names and places in the
//! source aren't part of it, so moving a function around in its file changes nothing.

use crate::{End, Function, List, Op, Signature, Slot, Target, WIDE};
use std::collections::HashMap;
use typhon_base::Hasher;

impl Function {
    pub fn fingerprint(&self, signatures: &[Signature]) -> Hasher {
        let mut hasher = Hasher::default();
        let mut add = |kind: u64, a: u64, b: u64| {
            hasher.add(kind | a << 40);
            hasher.add(b);
        };
        let list = |list: List| (list.start as u64) << 32 | list.len as u64;
        let mut callees = Numbers::default();
        add(0, self.ops.len() as u64, self.blocks.len() as u64);
        add(self.returns.map_or(u64::MAX, |ty| ty.code()), self.lists.len() as u64, self.texts.len() as u64);
        add(41, 0, self.tables.len() as u64);
        for (op, &ty) in self.ops.iter().zip(&self.types) {
            let number = |n: u64| n << 24 | ty.code() << 8;
            let part = |slot: Slot| (slot.width as u64) << 8 | slot.at as u64;
            match *op {
                Op::Param => add(number(0) | 1, 0, 0),
                Op::Int(value) => add(number(0) | 2, 0, value as u64),
                Op::Float(value) => add(number(0) | 3, 0, value.to_bits()),
                Op::Bool(value) => add(number(0) | 4, 0, value as u64),
                Op::Binary(op, a, b) => add(number(op as u64) | 5, a.0 as u64, b.0 as u64),
                Op::Unary(op, a) => add(number(op as u64) | 6, a.0 as u64, 0),
                Op::Compare(order, a, b) => add(number(order as u64) | 7, a.0 as u64, b.0 as u64),
                Op::CompareMixed(order, a, b) => add(number(order as u64) | 8, a.0 as u64, b.0 as u64),
                Op::Select(test, a, b) => add(number(0) | 9, test.0 as u64, (a.0 as u64) << 32 | b.0 as u64),
                Op::Check(test, failure, _) => add(number(failure as u64) | 10, test.0 as u64, 0),
                Op::Load(global) => add(number(0) | 11, global as u64, 0),
                Op::Store(global, a) => add(number(0) | 12, global as u64, a.0 as u64),
                // The number of the function doesn't matter, only whether it was called before.
                Op::Call(callee, args) => add(number(0) | 13, callees.number(callee) as u64, list(args)),
                Op::Runtime(routine, args) => add(number(routine as u64) | 14, 0, list(args)),
                Op::Print(text) => add(number(0) | 15, text as u64, 0),
                Op::Gone => add(number(0) | 16, 0, 0),
                Op::Huge(text) => add(number(0) | 17, text as u64, 0),
                Op::Text(text) => add(number(0) | 38, text as u64, 0),
                Op::Whole(shape) => add(number(0) | 40, shape.0 as u64, 0),
                Op::Table(table) => add(number(0) | 42, table as u64, 0),
                Op::Taken(index) => add(number(0) | 18, index as u64, 0),
                Op::Wide(callee, args, is_careful) => {
                    add(number(is_careful as u64) | 19, callees.number(callee) as u64, list(args));
                }
                Op::Null => add(number(0) | 26, 0, 0),
                Op::Get(object, offset) => add(number(0) | 27, object.0 as u64, offset as u64),
                Op::Set(object, offset, a) => add(number(0) | 28, object.0 as u64, (offset as u64) << 32 | a.0 as u64),
                Op::Part(part, list) => add(number(part as u64) | 29, list.0 as u64, 0),
                Op::SetLength(list, length) => add(number(0) | 30, list.0 as u64, length.0 as u64),
                Op::At(items, index, slot) => add(number(part(slot)) | 31, items.0 as u64, index.0 as u64),
                Op::Put(items, index, a, slot) => {
                    add(number(part(slot)) | 32, items.0 as u64, (index.0 as u64) << 32 | a.0 as u64);
                }
                Op::Within(index, length) => add(number(0) | 33, index.0 as u64, length.0 as u64),
                Op::Group(args) => add(number(0) | 34, 0, list(args)),
                Op::Field(a, part) => add(number(0) | 35, part as u64, a.0 as u64),
                Op::Give(part, a) => add(number(0) | 36, part as u64, a.0 as u64),
                Op::Extra(part) => add(number(0) | 37, part as u64, 0),
                Op::Failed(a) => add(number(0) | 39, a.0 as u64, 0),
            }
        }
        self.types.iter().filter(|&&ty| self.is_mixed(ty)).for_each(|ty| add(41, ty.code(), 0));
        let target = |to: Target| ((to.block.0 as u64) << 32, list(to.args));
        for block in &self.blocks {
            add(20, block.first as u64, block.params as u64);
            match block.end {
                End::Jump(to) => add(21, 0, target(to).0 ^ target(to).1.rotate_left(17)),
                End::Branch(test, yes, no) => {
                    add(22, test.0 as u64, target(yes).0 | no.block.0 as u64);
                    add(23, yes.args.len as u64, (yes.args.start as u64) << 32 | no.args.start as u64);
                }
                End::Return(value) => add(24, value.map_or(u32::MAX, |v| v.0) as u64, 0),
                End::Never | End::Open => add(25, 0, 0),
            }
        }
        self.lists.iter().for_each(|v| hasher.add(v.0 as u64));
        self.texts.iter().for_each(|text| hasher.add_bytes(text.as_bytes()));
        self.tables.iter().for_each(|table| hasher.add_bytes(table));
        for &callee in &callees.all {
            let signature = &signatures[callee as usize];
            let types = signature.params.iter().chain(&signature.returns);
            hasher.add(signature.params.len() as u64);
            types.for_each(|&ty| hasher.add(ty.code()));
        }
        hasher
    }

    /// The functions that are called, in the order of their first call. A wide call can go to both
    /// versions of a function.
    pub fn callees(&self) -> Numbers {
        let mut callees = Numbers::default();
        for op in &self.ops {
            if let Op::Call(callee, _) | Op::Wide(callee, ..) = *op {
                callees.number(callee);
                if let Op::Wide(..) = op {
                    callees.number(callee | WIDE);
                }
            }
        }
        callees
    }
}

/// Gives new numbers to things that already have one: 0 for the first that comes up, 1 for the
/// second, and so on.
#[derive(Default)]
pub struct Numbers {
    pub all: Vec<u32>,
    numbers: HashMap<u32, u32>,
}

impl Numbers {
    pub fn number(&mut self, thing: u32) -> usize {
        let next = self.all.len() as u32;
        let number = *self.numbers.entry(thing).or_insert(next);
        if number == next {
            self.all.push(thing);
        }
        number as usize
    }
}

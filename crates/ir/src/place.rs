//! Which places in memory can be the same.

use crate::{Function, Op, Part, Shape, Type};

/// A number for the place that an operation reads or writes. Places with different numbers never
/// overlap, so a backend can keep what it read from one when it writes to another.
pub fn place(f: &Function, op: Op) -> u32 {
    match op {
        Op::Part(part, _) => part as u32,
        Op::SetLength(..) => Part::Length as u32,
        Op::Put(_, _, item, _) => items(f.ty(item)),
        Op::Get(object, offset) | Op::Set(object, offset, _) => match f.ty(object) {
            Type::Ref(shape) if shape != Shape::ANY => (shape.0 as u32 + 1) << 16 | offset,
            _ => unreachable!("only objects of a class have attributes"),
        },
        _ => HEADER,
    }
}

/// The place of the items of a list with items of this type. All types of objects share one.
pub fn items(ty: Type) -> u32 {
    let kind = match ty {
        Type::Int => 0,
        Type::Float => 1,
        Type::Bool => 2,
        _ => 3,
    };
    HEADER + 1 + kind
}

/// The [`place`] of the characters of a text.
pub const LETTERS: u32 = 1 << 15;

/// The [`place`] of the size of a text in bytes, and of its capacity.
pub const SIZES: u32 = LETTERS + 1;
/// The marks of a dictionary or set.
pub const MAP_MARKS: u32 = LETTERS + 2;

/// The [`place`] of the number of owners.
pub const HEADER: u32 = 5;

/// The place of a further part of a result, see [`Op::Give`].
pub fn extra(part: u32) -> u32 {
    HEADER + 5 + part
}

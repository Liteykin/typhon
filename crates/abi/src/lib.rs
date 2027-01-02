//! What compiled code and the runtime have to agree on: how values and objects look, which
//! functions there are to call, and how a program can fail.
//!
//! Finished programs contain this crate, so it doesn't use Rust's standard library.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod format;
mod hook;
pub mod layout;
pub mod marks;
pub mod near;
pub mod pattern;
pub mod reading;
mod routines;

use core::fmt::{Display, Formatter, Result};
pub use hook::{HELD, Hook, foreign, kind};
pub use layout::Layout;
pub use routines::{Failure, Raises, Routine};

/// The value that the hash of a tuple starts with.
pub const HASH_START: i64 = 2_870_177_450_012_600_261;

pub const HASH_OF_NONE: i64 = 0xFCA8_6420;

/// The layout of an object, as an index into the program's table of [`Layout`]s.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shape(pub u16);

impl Shape {
    /// Any object, for runtime functions that look up the shape themselves.
    pub const ANY: Shape = Shape(u16::MAX);
    /// The shape of texts, in every program that has any.
    pub const TEXT: Shape = Shape(0);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    /// 64 bits, signed.
    Int,
    Float,
    Bool,
    /// An int below 256 in one byte. Only lists store their items like this; a loaded item is an
    /// [`Type::Int`].
    Byte,
    /// An int of any size in one word: the number itself from -2**62 to 2**62 - 1, otherwise the
    /// address of a larger one plus 2**62. Only wide versions of functions use it.
    Word,
    /// The address of an object that counts its owners, or null for `None`.
    Ref(Shape),
    /// The parts of an object side by side, without anything on the heap. Such a value has no
    /// identity that a program could observe.
    Value(Shape),
    /// The address of the items of a list. It is only valid while the list is in use.
    Address,
    Nothing,
}

impl Type {
    /// Any object, for the runtime functions.
    #[allow(non_upper_case_globals)]
    pub const Object: Type = Type::Ref(Shape::ANY);
    #[allow(non_upper_case_globals)]
    pub const Text: Type = Type::Ref(Shape::TEXT);

    pub fn is_ref(self) -> bool {
        matches!(self, Type::Ref(_))
    }

    /// Whether a value of type `other` can be used where this type is expected.
    pub fn takes(self, other: Type) -> bool {
        match (self, other) {
            (Type::Ref(Shape::ANY), Type::Ref(_)) => true,
            _ => self == other,
        }
    }

    /// A number that no other type has.
    pub fn code(self) -> u64 {
        match self {
            Type::Int => 0,
            Type::Float => 1,
            Type::Bool => 2,
            Type::Word => 3,
            Type::Address => 4,
            Type::Nothing => 5,
            Type::Byte => 6,
            Type::Ref(shape) => 8 + 2 * shape.0 as u64,
            Type::Value(shape) => 9 + 2 * shape.0 as u64,
        }
    }
}

impl Display for Type {
    fn fmt(&self, out: &mut Formatter) -> Result {
        match *self {
            Type::Int => out.write_str("int"),
            Type::Float => out.write_str("float"),
            Type::Bool => out.write_str("bool"),
            Type::Byte => out.write_str("byte"),
            Type::Word => out.write_str("word"),
            Type::Address => out.write_str("address"),
            Type::Nothing => out.write_str("nothing"),
            Type::Ref(Shape::ANY) => out.write_str("object"),
            Type::Ref(shape) => write!(out, "object {}", shape.0),
            Type::Value(shape) => write!(out, "value {}", shape.0),
        }
    }
}

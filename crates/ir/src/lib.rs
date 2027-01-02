//! The compiler's intermediate representation, and what it can prove about a program in it.
//!
//! A function is one list of operations, cut into blocks. Every operation is a value that never
//! changes. Where paths meet, a block takes parameters, so the parameters of a loop show what
//! changes from one round to the next.

#![forbid(unsafe_code)]

pub mod facts;
mod floats;
mod hash;
mod live;
mod own;
mod pause;
pub mod place;
mod print;
mod ranges;
mod rebuild;
mod refs;
mod regions;
mod split;
mod tables;
mod vanish;
mod verify;
mod wide;

pub use floats::float_given;
pub use hash::Numbers;
pub use live::{Exit, Exits, exits, live};
pub use pause::{FINISHED, RUNNING, cut};
pub use ranges::{Fact, Range, Ranges, choose_loops, endless_ranges, ranges, ranges_given};
pub use refs::{ANY_PLACE, FIRST_PLACE, Loss, Shapes, VARIABLES, own_objects};
pub use split::{first_parts, split, split_types};
pub use tables::write_out;
pub use typhon_abi::{
    Failure, HASH_OF_NONE, HASH_START, HELD, Hook, Layout, Raises, Routine, Shape, Type, foreign, format, kind, layout,
    reading,
};
pub use vanish::vanish;
pub use verify::verify;
pub use wide::{Growth, Outlook, RESULT, START, WIDE, outlook, widen};

use std::sync::Arc;
use typhon_base::{Set, Span};

/// The result of an operation, as its index in [`Function::ops`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Val(pub u32);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Hash, Debug)]
pub struct Block(pub u32);

/// Something that a list, a dictionary or a set stores about itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Part {
    /// The address of the items.
    Items,
    Length,
    /// How many items there is room for.
    Room,
    /// How many entries a dictionary or a set has. Its length also counts those that were removed.
    Used,
    /// A number that changes whenever a key is added or removed.
    Version,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Binary {
    // On ints, these wrap around, so they are only used where the result is known to fit. They also
    // work on floats.
    Add,
    Sub,
    Mul,
    /// On ints, this rounds toward zero. It is used where that gives the same result as rounding
    /// down.
    Div,
    /// The remainder that belongs to `Div`.
    Rem,
    And,
    Or,
    Xor,
    /// The distance must be from 0 to 63.
    Shl,
    Shr,
    // When the result needs more than 64 bits, the function goes on in its wide version. The ones
    // that can fail may also leave to the wide version when they fail.
    CheckedAdd,
    CheckedSub,
    CheckedMul,
    // The distance can be any number. These fail if it is negative.
    CheckedShl,
    CheckedShr,
    CheckedFloorDiv,
    // Python's division, which rounds down. These fail if the divisor is zero.
    /// The result must fit, so this can't be the lowest number divided by -1.
    FloorDiv,
    Mod,
    /// One int divided by another, as a float that is rounded only once.
    Ratio,
    /// The same for ints of at most 2**53, which are exact as floats.
    Quotient,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Unary {
    IntToFloat,
    BoolToInt,
    /// Flips a bool.
    Not,
    /// Negates a float.
    Negate,
    /// For an int, the lowest number must be ruled out before.
    Absolute,
    /// The same for any int.
    CheckedAbsolute,
    /// How many binary digits an int has, without its sign.
    BitLength,
    /// How many of the binary digits are ones.
    BitCount,
    /// A float as an int, rounded toward zero. Fails for NaN and infinity.
    CheckedTruncate,
    /// The same for a float that is known to fit.
    Truncate,
    /// The closest float without a fraction. A tie goes to the even one.
    Nearest,
    /// The largest float without a fraction that isn't above the operand.
    Floor,
    /// An int that is small enough to be its own word.
    IntToWord,
    /// The opposite, for a word that is known to be small.
    WordToInt,
    /// Whether a word is the number itself, not an address.
    IsSmall,
    /// The square root of a float that isn't negative.
    Root,
    /// An object that was just taken out of a list or an attribute. The operation takes over the
    /// owner that the list or attribute had.
    Moved,
    /// The same object with a more exact type, or with a more general one where the exact type
    /// doesn't matter.
    Known,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Order {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Order {
    /// The order that holds exactly when this one doesn't. Floats don't follow this, because of
    /// NaN.
    pub fn opposite(self) -> Order {
        [Order::Ne, Order::Eq, Order::Ge, Order::Gt, Order::Le, Order::Lt][self as usize]
    }

    pub fn holds(self, a: f64, b: f64) -> bool {
        match self {
            Order::Eq => a == b,
            Order::Ne => a != b,
            Order::Lt => a < b,
            Order::Le => a <= b,
            Order::Gt => a > b,
            Order::Ge => a >= b,
        }
    }

    /// The same comparison with its sides swapped.
    pub fn flipped(self) -> Order {
        [Order::Eq, Order::Ne, Order::Gt, Order::Ge, Order::Lt, Order::Le][self as usize]
    }
}

/// A run of values in [`Function::lists`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct List {
    pub start: u32,
    pub len: u32,
}

impl List {
    pub fn range(self) -> std::ops::Range<usize> {
        self.start as usize..(self.start + self.len) as usize
    }
}

/// The part of an item that an operation is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Slot {
    /// How many parts each item has.
    pub width: u8,
    pub at: u8,
}

impl Slot {
    pub const WHOLE: Slot = Slot { width: 1, at: 0 };
    /// An int that takes only one byte in memory. A value that is stored there must be below 256.
    pub const BYTE: Slot = Slot { width: 0, at: 0 };
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    /// A value from outside of the block. The parameters of a block are its first operations.
    Param,
    Int(i64),
    Float(f64),
    Bool(bool),
    /// A text that is written out in the code, one of [`Function::texts`]. It always exists, and
    /// its owners aren't counted.
    Text(u32),
    /// The only object of a class without any attributes. It always exists, too.
    Whole(Shape),
    /// An int that needs more than 64 bits, written out in [`Function::texts`].
    Huge(u32),
    /// The address of the items of a list that is written out in the code, one of
    /// [`Function::tables`].
    Table(u32),
    Binary(Binary, Val, Val),
    Unary(Unary, Val),
    /// Compares two ints, two floats or two bools.
    Compare(Order, Val, Val),
    /// Compares an int with a float, without rounding the int.
    CompareMixed(Order, Val, Val),
    Select(Val, Val, Val),
    /// Fails unless the value is true. An `assert` can have a message in [`Function::texts`].
    Check(Val, Failure, Option<u32>),
    /// Reads a module variable.
    Load(u32),
    Store(u32, Val),
    Call(u32, List),
    /// Calls the wide version of a function from its start, and takes over the words. The flag says
    /// whether the fast version can't run while objects have large numbers.
    Wide(u32, List, bool),
    /// One of the values that a wide version was called with.
    Taken(u32),
    Runtime(Routine, List),
    /// `None` as an object.
    Null,
    /// An attribute, by its offset in the object.
    Get(Val, u32),
    /// Sets an attribute. It takes over an object that is stored, and doesn't release the one that
    /// was there before.
    Set(Val, u32, Val),
    Part(Part, Val),
    SetLength(Val, Val),
    /// An item, from the address of the items and its index.
    At(Val, Val, Slot),
    /// Sets an item, with the same rules as [`Op::Set`].
    Put(Val, Val, Val, Slot),
    /// Whether an index is at least 0 and below a length.
    Within(Val, Val),
    /// Prints one of [`Function::texts`].
    Print(u32),
    /// Makes one value of several parts. Only code before [`split`] has `Group` and `Field`.
    Group(List),
    /// The parts of such a value from this index on.
    Field(Val, u32),
    /// A further part of the result, right before the function returns.
    Give(u32, Val),
    /// A further part of the result of the call before.
    Extra(u32),
    /// Whether an exception is pending, right after an operation that can raise one. That operation
    /// doesn't stop the program by itself then.
    Failed(Val),
    /// An operation that isn't needed.
    Gone,
}

/// The block where the program goes on, and the values for its parameters.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Target {
    pub block: Block,
    pub args: List,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End {
    Jump(Target),
    Branch(Val, Target, Target),
    Return(Option<Val>),
    /// The program never gets here.
    Never,
    /// Not finished yet. The verifier rejects it.
    Open,
}

impl End {
    pub fn targets(self) -> impl Iterator<Item = Target> {
        let (a, b) = match self {
            End::Jump(to) => (Some(to), None),
            End::Branch(_, yes, no) => (Some(yes), Some(no)),
            _ => (None, None),
        };
        a.into_iter().chain(b)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BlockData {
    /// The operations of the block go from here to the start of the next block.
    pub first: u32,
    pub params: u32,
    pub end: End,
    /// Where the source decides how to go on.
    pub place: Place,
    /// The closest block that every path to this one goes through.
    pub parent: Block,
}

/// A loop. Its header is the first block of its body.
#[derive(Clone, Copy, Debug)]
pub struct Loop {
    pub header: Block,
    /// The first block after the loop.
    pub end: Block,
    pub outer: Option<u32>,
    pub counter: Option<Counter>,
    /// Whether every round really runs, and so takes time. A backend that may replace a loop by a
    /// formula can't promise that.
    pub runs: bool,
}

/// The number that a `for` loop over a range counts with: from `low`, by `step`, before `high`.
#[derive(Clone, Copy, Debug)]
pub struct Counter {
    pub param: Val,
    pub low: Val,
    pub high: Val,
    pub step: Val,
}

/// The place in the source that an operation comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Place {
    pub span: Span,
    /// An index into [`Function::frames`].
    pub frame: u32,
}

/// A function whose code is here: the function itself, or one that was inlined. Tracebacks show
/// both.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// The number of the function, or one of the constants below.
    pub function: u32,
    pub called: Option<Place>,
    /// The place of the call if a traceback leaves it out, because the calling function is where
    /// the exception ends for now.
    pub untold: Option<Place>,
}

#[derive(Clone, Default)]
pub struct Function {
    pub name: String,
    pub returns: Option<Type>,
    pub ops: Vec<Op>,
    pub types: Vec<Type>,
    pub places: Vec<Place>,
    pub blocks: Vec<BlockData>,
    pub lists: Vec<Val>,
    pub loops: Vec<Loop>,
    pub frames: Vec<Frame>,
    pub texts: Vec<String>,
    /// The memory of lists that consist of numbers, see [`write_out`].
    pub tables: Vec<Vec<u8>>,
    /// Whether routines can call methods of the program, see [`Routine::asks`].
    pub asks: bool,
    /// Whether some of its code needs an object that the program never makes, such as one of an
    /// abstract class. What is proven about such code says nothing about the function.
    pub is_unused: bool,
    /// The shapes of lists that this function makes longer or shorter.
    pub resized: Set,
    /// The mixed types: shapes whose objects really have another one, see [`Shapes::kinds`]. Like
    /// texts, those objects can be a part of the code.
    pub mixed: Arc<Set>,
    /// The shapes of objects that do something before they go away. As in Python, a function owns
    /// such an argument, so it can let go of it before it returns.
    pub ending: Arc<Set>,
    /// What can be the end of such an object.
    pub ends: Arc<Ends>,
    /// Whether the runtime calls it, and keeps all arguments.
    pub is_hook: bool,
    /// Where a function stops until it is called again: the block that returns, and the block where
    /// it goes on later. The first pair is the end of the code that runs at every call, and the
    /// start of all other code. [`cut`] removes the pauses.
    pub pauses: Vec<(Block, Block)>,
}

/// Stands for the code of a hook, which isn't in the source.
pub const HOOK: u32 = u32::MAX;
/// These stand for code without a `def` that is a function in Python too.
pub const GENERATOR: u32 = u32::MAX - 1;
pub const LAMBDA: u32 = u32::MAX - 2;

/// The ways in which an object with a `__del__` or a weak reference to it can go away.
#[derive(Default)]
pub struct Ends {
    /// The shapes whose objects can take such an object along. An exception can have anything that a
    /// variable had, so all of them belong to it.
    pub shapes: Set,
    /// Whether such an object can belong to a circle. Then it goes away in a search for circles,
    /// which any new object can start.
    pub in_circles: bool,
}

/// What a caller needs to know about a function.
pub struct Signature {
    pub params: Vec<Type>,
    pub returns: Option<Type>,
}

impl Function {
    /// Whether a function owns its arguments of this type. Otherwise the caller keeps them.
    pub(crate) fn is_handed_over(&self, ty: Type) -> bool {
        matches!(ty, Type::Ref(shape) if self.ending.has(shape.0.into()))
    }

    /// Whether an operation can run the code that belongs to the end of an object.
    pub fn can_end(&self, v: Val) -> bool {
        let Op::Runtime(routine, args) = self.op(v) else { return false };
        if self.ends.shapes == Set::default() || routine.only_computes() || routine.only_reads() {
            return false;
        }
        let args = self.list(args);
        let has_one = |a: &Val| matches!(self.ty(*a), Type::Ref(shape) if self.ends.shapes.has(shape.0.into()));
        match routine {
            Routine::Keep | Routine::KeepOpen | Routine::KeepObject => false,
            Routine::Drop => has_one(&args[0]),
            Routine::Forget => true,
            _ => self.ends.in_circles && routine.finds_circles() || args.iter().any(has_one),
        }
    }

    /// Whether an operation can call the function that answers this question.
    pub(crate) fn can_ask(&self, v: Val, hook: Hook) -> bool {
        match self.op(v) {
            Op::Runtime(..) if hook.is_end() => self.can_end(v),
            Op::Runtime(routine, _) => self.asks && routine.asks(),
            _ => false,
        }
    }

    /// Whether an object can be a text, which can be a part of the code, where its owners aren't counted.
    pub fn can_be_code(&self, object: Val) -> bool {
        matches!(self.ty(object), Type::Text | Type::Object) || self.is_mixed(self.ty(object))
    }

    /// Whether an object comes from a place in memory. Then it often has more than one owner.
    pub fn is_placed(&self, object: Val) -> bool {
        let op = self.op(self.owner(object));
        matches!(op, Op::Get(..) | Op::At(..) | Op::Load(_) | Op::Select(..) | Op::Unary(Unary::Moved, _))
    }

    /// Whether the objects of a type really have another shape.
    pub fn is_mixed(&self, ty: Type) -> bool {
        matches!(ty, Type::Ref(shape) if self.mixed.has(shape.0.into()))
    }

    /// The value that the owner of an object belongs to. [`Unary::Known`] doesn't add an owner.
    pub(crate) fn owner(&self, mut v: Val) -> Val {
        while let Op::Unary(Unary::Known, from) = self.op(v) {
            v = from;
        }
        v
    }

    pub fn op(&self, v: Val) -> Op {
        self.ops[v.0 as usize]
    }

    pub fn ty(&self, v: Val) -> Type {
        self.types[v.0 as usize]
    }

    pub fn list(&self, list: List) -> &[Val] {
        &self.lists[list.range()]
    }

    pub fn block(&self, block: Block) -> &BlockData {
        &self.blocks[block.0 as usize]
    }

    /// The operations of a block, without its parameters.
    pub fn body(&self, block: Block) -> impl Iterator<Item = Val> + use<> {
        let data = self.block(block);
        let end = self.blocks.get(block.0 as usize + 1).map_or(self.ops.len() as u32, |next| next.first);
        (data.first + data.params..end).map(Val)
    }

    pub fn params(&self, block: Block) -> impl Iterator<Item = Val> + use<> {
        let data = self.block(block);
        (data.first..data.first + data.params).map(Val)
    }

    pub fn all_blocks(&self) -> impl Iterator<Item = Block> + use<> {
        (0..self.blocks.len() as u32).map(Block)
    }

    /// The block that an operation is in.
    pub fn home(&self, v: Val) -> Block {
        Block(self.blocks.partition_point(|b| b.first <= v.0) as u32 - 1)
    }

    pub fn depth(&self, block: Block) -> u32 {
        self.loops.iter().filter(|l| l.header <= block && block < l.end).count() as u32
    }

    /// The places that a failure at `v` passes through, from the inside out, up to the call of this
    /// function. Hooks are left out, because their code isn't in the source.
    pub fn trace(&self, v: Val) -> impl Iterator<Item = (u32, Span)> {
        self.trace_from(self.places[v.0 as usize])
    }

    pub fn trace_from(&self, first: Place) -> impl Iterator<Item = (u32, Span)> {
        let places = std::iter::successors(Some(first), |place| self.frames[place.frame as usize].called);
        let all = places.map(|place| (self.frames[place.frame as usize].function, place.span));
        all.filter(|&(function, _)| function != HOOK)
    }

    /// The failure that a block turns into an exception, if it is there for that, and the operation
    /// that does it.
    pub fn fails(&self, block: Block) -> Option<(Val, Failure)> {
        let found = self.body(block).find_map(|v| match self.op(v) {
            Op::Runtime(Routine::Fail, args) => match self.op(self.list(args)[0]) {
                Op::Int(failure) => Some((v, Failure::ALL[failure as usize])),
                _ => None,
            },
            Op::Runtime(Routine::NotAsMany, _) => Some((v, Failure::TooFewParts)),
            Op::Runtime(Routine::WrongCount, _) => Some((v, Failure::OtherCount)),
            _ => None,
        });
        // Objects that aren't needed are released first.
        let next = || match self.block(block).end {
            End::Jump(to) if self.body(block).all(|v| matches!(self.op(v), Op::Runtime(Routine::Drop, _))) => {
                self.fails(to.block)
            }
            _ => None,
        };
        found.or_else(next)
    }

    /// Whether an exception can be pending after an operation, as long as all ints fit.
    pub fn can_raise(&self, v: Val) -> bool {
        match self.op(v) {
            Op::Call(..) | Op::Wide(..) => true,
            Op::Runtime(routine, _) => routine.fails() || routine.grows() || self.asks && routine.asks(),
            _ => false,
        }
    }

    /// The operations that don't stop the program by themselves if they fail, because an
    /// [`Op::Failed`] tests for that.
    pub fn tested(&self, live: &[bool]) -> Vec<bool> {
        let mut tested = vec![false; self.ops.len()];
        for (op, _) in self.ops.iter().zip(live).filter(|(_, live)| **live) {
            if let Op::Failed(v) = *op {
                tested[v.0 as usize] = true;
            }
        }
        tested
    }

    /// Calls `each` with every value that an operation uses.
    pub fn uses(&self, op: Op, mut each: impl FnMut(Val)) {
        match op {
            Op::Param | Op::Int(_) | Op::Float(_) | Op::Bool(_) | Op::Huge(_) | Op::Text(_) | Op::Whole(_) => {}
            Op::Table(_) => {}
            Op::Load(_) | Op::Taken(_) | Op::Print(_) | Op::Null | Op::Gone | Op::Extra(_) => {}
            Op::Unary(_, a) | Op::Check(a, ..) | Op::Store(_, a) | Op::Get(a, _) | Op::Part(_, a) => each(a),
            Op::Field(a, _) | Op::Give(_, a) | Op::Failed(a) => each(a),
            Op::Binary(_, a, b) | Op::Compare(_, a, b) | Op::CompareMixed(_, a, b) => [a, b].into_iter().for_each(each),
            Op::Set(a, _, b) | Op::SetLength(a, b) | Op::At(a, b, _) | Op::Within(a, b) => {
                [a, b].into_iter().for_each(each);
            }
            Op::Select(a, b, c) | Op::Put(a, b, c, _) => [a, b, c].into_iter().for_each(each),
            Op::Call(_, args) | Op::Wide(_, args, _) | Op::Runtime(_, args) | Op::Group(args) => {
                self.list(args).iter().copied().for_each(each);
            }
        }
    }
}

impl Op {
    /// The same operation on other values. Lists stay as they are.
    pub fn with(self, new: impl Fn(Val) -> Val) -> Op {
        match self {
            Op::Binary(op, a, b) => Op::Binary(op, new(a), new(b)),
            Op::Unary(op, a) => Op::Unary(op, new(a)),
            Op::Compare(order, a, b) => Op::Compare(order, new(a), new(b)),
            Op::CompareMixed(order, a, b) => Op::CompareMixed(order, new(a), new(b)),
            Op::Select(test, a, b) => Op::Select(new(test), new(a), new(b)),
            Op::Check(test, failure, message) => Op::Check(new(test), failure, message),
            Op::Store(global, a) => Op::Store(global, new(a)),
            Op::Get(object, offset) => Op::Get(new(object), offset),
            Op::Set(object, offset, a) => Op::Set(new(object), offset, new(a)),
            Op::Part(part, list) => Op::Part(part, new(list)),
            Op::SetLength(list, length) => Op::SetLength(new(list), new(length)),
            Op::At(items, index, slot) => Op::At(new(items), new(index), slot),
            Op::Put(items, index, a, slot) => Op::Put(new(items), new(index), new(a), slot),
            Op::Field(a, part) => Op::Field(new(a), part),
            Op::Give(part, a) => Op::Give(part, new(a)),
            Op::Within(index, length) => Op::Within(new(index), new(length)),
            Op::Failed(a) => Op::Failed(new(a)),
            op => op,
        }
    }

    /// Whether this is an int, a float, a bool or `None` that is written out in the code.
    pub fn is_constant(self) -> bool {
        matches!(self, Op::Int(_) | Op::Float(_) | Op::Bool(_) | Op::Null)
    }

    pub fn is_square_of(self, v: Val) -> bool {
        matches!(self, Op::Binary(Binary::Mul | Binary::CheckedMul, a, b) if a == v && b == v)
    }

    /// Whether the operation must run even if its result isn't used. That includes every operation
    /// whose result may not fit, because the code after it relies on the check.
    pub fn has_effect(self) -> bool {
        match self {
            Op::Check(..) | Op::Store(..) | Op::Call(..) | Op::Wide(..) | Op::Print(_) => true,
            Op::Set(..) | Op::SetLength(..) | Op::Put(..) | Op::Give(..) | Op::Extra(_) => true,
            Op::Binary(op, ..) => {
                use Binary::*;
                matches!(op, CheckedAdd | CheckedSub | CheckedMul | CheckedShl)
                    || matches!(op, CheckedShr | CheckedFloorDiv | FloorDiv | Mod)
            }
            Op::Huge(_) => true,
            // The callee has to release it, even without using it.
            Op::Taken(_) => true,
            // The object has to be released afterwards.
            Op::Unary(op, _) => matches!(op, Unary::CheckedAbsolute | Unary::CheckedTruncate | Unary::Moved),
            Op::Runtime(routine, _) => !routine.pure(),
            _ => false,
        }
    }
}

// Functions have many of both, so their sizes matter for the speed of the compiler.
const _: () = assert!(size_of::<Op>() == 16 && size_of::<Place>() == 12);

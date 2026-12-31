//! From the IR to the machine code of one function.
//!
//! Three steps: [`select`] picks instructions, [`registers`] finds a place for each value, and
//! [`write`] turns both into bytes. All of them know a processor only by its [`Machine`].

#[cfg(any(test, target_arch = "aarch64"))]
mod arm;
mod buffer;
mod check;
mod flow;
#[cfg(test)]
mod forms;
#[cfg(any(test, target_arch = "x86_64"))]
mod intel;
mod moves;
mod order;
mod registers;
mod repeats;
mod select;
mod write;

use buffer::{Buffer, Label};
use typhon_ir::{Failure, Routine};
use typhon_runtime::STACK_RESERVE;

#[cfg(target_arch = "aarch64")]
pub type Native = arm::Arm;
#[cfg(target_arch = "x86_64")]
pub type Native = intel::Intel;

pub use select::{Look, Version};
pub use write::compile;

/// The machine code of a function, before it has an address.
#[derive(Default)]
pub struct Written {
    /// The code, and after it the texts and other constants.
    pub code: Vec<u8>,
    /// Where it calls other functions, and which ones, by their position in `callees`.
    pub calls: Vec<[u32; 2]>,
    pub callees: Vec<u32>,
    /// The instructions that stop the program, and why they do: a [`Failure`] or
    /// [`ROUTINE_FAILED`].
    pub traps: Vec<[u32; 2]>,
    /// Where a call returns to, and where it does when the result needs more than 64 bits.
    pub handlers: Vec<[u32; 2]>,
    /// Which operation a stretch of code comes from: its start, its end, and the operation.
    pub origins: Vec<[u32; 3]>,
}

/// The routine that was called just before has noted what went wrong.
pub const ROUTINE_FAILED: u8 = 250;

const _: () = assert!(Failure::ALL.len() < ROUTINE_FAILED as usize);

/// Something that wants a register: the result of an operation by its number, or a further one
/// that only instructions know. Once registers are chosen, instructions have those instead.
pub type Value = u32;
/// No value. In an address it stands for the context, and where [`Machine::ZERO`] allows it, for
/// zero.
pub const NONE: Value = u32::MAX;

/// Whole numbers and addresses have the numbers from 0 on, floats those from 32 on.
pub type Register = u8;
/// Several registers, one bit for each.
pub type Set = u64;

pub const FLOATS: Set = 0xFFFF_FFFF << 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Int,
    Float,
}

impl Class {
    pub fn registers(self) -> Set {
        if self == Class::Int { !FLOATS } else { FLOATS }
    }
}

/// What can be made again at any time, so it never takes memory on the stack.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Constant {
    Int(i64),
    /// The bits of a float.
    Float(u64),
    /// The address of something that comes right after the code.
    Data(Data),
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Data {
    /// A text as an object, one of [`Function::texts`](typhon_ir::Function::texts).
    Text(u32),
    /// Only its characters.
    Bytes(u32),
    /// One of [`Function::tables`](typhon_ir::Function::tables).
    Table(u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Math {
    Add,
    Sub,
    And,
    Or,
    Xor,
    Mul,
    /// The distance must be from 0 to 63.
    Shl,
    Shr,
    /// Fills with the sign.
    Sar,
    /// The upper half of the product.
    MulHigh,
    /// The same without signs.
    MulHighPlain,
    /// These three round toward zero. The divisor must not be zero, and the result must fit.
    Div,
    Rem,
    DivPlain,
    AddFloat,
    SubFloat,
    MulFloat,
    DivFloat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    Negate,
    Not,
    Absolute,
    /// How many zeros there are before the first one.
    LeadingZeros,
    BitCount,
    NegateFloat,
    AbsoluteFloat,
    Root,
    Nearest,
    Floor,
    IntToFloat,
    /// Rounded toward zero. It must fit.
    FloatToInt,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    /// These two fill up with zeros.
    Byte,
    Half,
    Word,
    Float,
}

/// How two numbers relate. Each one and its opposite are next to each other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Cond {
    Equal,
    NotEqual,
    Less,
    NotLess,
    Greater,
    NotGreater,
    /// Without signs.
    Below,
    NotBelow,
    Above,
    NotAbove,
    // For floats, a comparison doesn't hold if one side isn't a number.
    EqualFloats,
    NotEqualFloats,
    LessFloats,
    NotLessFloats,
    LessEqualFloats,
    NotLessEqualFloats,
    /// The result of the instruction before didn't fit. After a comparison, that goes for the
    /// difference.
    Overflow,
    NotOverflow,
    /// The same after a multiplication.
    ProductOverflow,
    NotProductOverflow,
}

impl Cond {
    const ALL: [Cond; 20] = {
        use Cond::*;
        let floats = [EqualFloats, NotEqualFloats, LessFloats, NotLessFloats, LessEqualFloats, NotLessEqualFloats];
        let [a, b, c, d, e, f] = floats;
        [
            Equal,
            NotEqual,
            Less,
            NotLess,
            Greater,
            NotGreater,
            Below,
            NotBelow,
            Above,
            NotAbove,
            a,
            b,
            c,
            d,
            e,
            f,
            Overflow,
            NotOverflow,
            ProductOverflow,
            NotProductOverflow,
        ]
    };

    /// The one that holds exactly when this one doesn't.
    pub fn opposite(self) -> Cond {
        Cond::ALL[self as usize ^ 1]
    }

    /// The same question with the sides swapped, for whole numbers.
    pub fn flipped(self) -> Cond {
        use Cond::*;
        match self {
            Less => Greater,
            NotLess => NotGreater,
            Greater => Less,
            NotGreater => NotLess,
            Below => Above,
            NotBelow => NotAbove,
            Above => Below,
            NotAbove => NotBelow,
            other => other,
        }
    }
}

/// What a test compares.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sides {
    /// The first two arguments.
    Both,
    /// The first argument and the number.
    Number,
    /// The first argument, and the second one shifted right by the number with its sign.
    Shifted,
    /// The bits that both have, and zero.
    Bits,
    /// The bits that the first argument and the number have, and zero.
    BitsNumber,
    /// Nothing, because the instruction before did.
    Flags,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Test {
    pub cond: Cond,
    pub sides: Sides,
}

impl Test {
    pub fn opposite(self) -> Test {
        Test { cond: self.cond.opposite(), ..self }
    }
}

/// What an instruction does with its arguments, its number and its result. Some of them are
/// several instructions for the processor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Code {
    Move,
    Constant(Constant),
    /// Reads or writes a place on the stack. They count down from the saved registers.
    Reload(i32),
    Spill(i32),
    Math(Math),
    /// The second side is the number.
    MathNumber(Math),
    /// The second side is shifted by the number: to the left, or if that is below zero, to the
    /// right with its sign.
    MathShifted(Math),
    /// The same as [`Code::Math`], and the next instruction can test for an overflow.
    Checked(Math),
    CheckedNumber(Math),
    /// The third argument plus or minus the product of the others.
    MulAdd,
    MulSub,
    Change(Change),
    /// The address is the first argument, plus the second one shifted to the left by this much,
    /// plus the number.
    Load(Size, u8),
    /// The same address. What is written is the third argument.
    Store(Size, u8),
    /// Whether a test holds, as 0 or 1.
    Set(Test),
    /// The third argument if a test holds, and the fourth if not.
    Select(Test),
    /// Stops the program if the test holds.
    Trap(Test, u8),
    /// Goes on in the wide version if the test holds, see [`Exit`].
    Leave(Test, u32),
    /// The third argument, or if the test holds, the result of a [`Call`]. That leaves all
    /// registers alone, because it almost never happens.
    Rare(Test, u32),
    /// Adds an owner to an object. The result only is a place to work with.
    Keep {
        can_be_none: bool,
        can_be_code: bool,
    },
    Call(u32),
    /// Writes an argument that has no register, and reads one of the function itself.
    Push(u32),
    Pushed(u32),
    /// The end of a block. If the test holds, it goes to the first target, and otherwise to the
    /// second.
    Branch(Test),
    Jump,
    Return,
    /// Control never gets here.
    Never,
}

#[derive(Clone, Copy, Debug)]
pub struct Inst {
    pub code: Code,
    pub to: Value,
    pub args: [Value; 4],
    pub number: i64,
    /// The operation that this belongs to.
    pub from: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Callee {
    /// By its position in [`Selected::callees`].
    Function(u32),
    Routine(Routine),
}

#[derive(Clone, Copy, Debug)]
pub struct Call {
    pub callee: Callee,
    /// The arguments are in [`Selected::values`]. The context isn't one of them.
    pub first: u32,
    pub count: u32,
    pub result: Value,
    /// Only calls if the first argument isn't zero.
    pub skips_none: bool,
    /// The wide version of the same function, for when the last argument is below zero. That one
    /// isn't passed on.
    pub wide: Option<u32>,
    /// The program stops if the routine says that it failed.
    pub stops: bool,
    /// Where it returns to if the function has to go on in its wide version.
    pub lands: Option<u32>,
    /// For rare calls: what the result really is, a comparison of it with a number.
    pub means: Option<(Cond, i64)>,
    /// For rare calls: the registers that must stay as they are.
    pub keeps: Set,
}

impl Call {
    /// Where its arguments are in [`Selected::values`].
    pub fn args(&self) -> (u32, u32) {
        (self.first, self.first + self.count)
    }
}

/// A way into the wide version of the function.
#[derive(Clone, Copy, Debug)]
pub struct Exit {
    /// What the wide version needs, in [`Selected::values`]. `None` if that is too much.
    pub needs: Option<(u32, u32)>,
    /// Whether the last one of them is the result of the operation.
    pub has_result: bool,
    pub point: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Register(Register),
    Stack(i32),
    Constant(Constant),
    /// Among the arguments of a call that have no register.
    Pushed(u32),
}

/// A jump to another block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Way {
    /// The block, or [`NONE`].
    pub to: u32,
    /// The parameters that get values, in [`Selected::moves`].
    pub moves: (u32, u32),
}

/// A block of the IR. One that nobody can get to has no instructions.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub start: u32,
    pub end: u32,
    /// Its parameters, in [`Selected::params`].
    pub params: (u32, u32),
    pub ways: [Way; 2],
}

impl Default for Block {
    fn default() -> Block {
        Block { start: 0, end: 0, params: (0, 0), ways: [Way { to: NONE, moves: (0, 0) }; 2] }
    }
}

/// The instructions of a function.
#[derive(Default)]
pub struct Selected {
    pub insts: Vec<Inst>,
    pub blocks: Vec<Block>,
    pub params: Vec<Value>,
    /// Which parameter gets which value.
    pub moves: Vec<(Value, Value)>,
    pub classes: Vec<Class>,
    /// The number of each value that is one of `constants`, or [`NONE`].
    pub constant: Vec<u32>,
    pub constants: Vec<Constant>,
    pub calls: Vec<Call>,
    pub exits: Vec<Exit>,
    /// The values that calls and exits need.
    pub values: Vec<Value>,
    /// The functions that are called.
    pub callees: Vec<u32>,
    /// Whether it calls routines outside of rare cases, so that there must be enough stack.
    pub needs_stack: bool,
}

/// What an instruction asks of the registers.
#[derive(Clone, Copy, Default)]
pub struct Wants {
    /// Whatever is in these is gone afterwards.
    pub loses: Set,
    /// The arguments that are still needed when the result is written, one bit for each.
    pub late: u8,
    /// Those that can't be in one of the registers that are lost.
    pub apart: u8,
    /// Where the result is by itself.
    pub result: Option<Register>,
}

/// The part of the stack that belongs to a call of the function.
#[derive(Clone, Copy, Default, Debug)]
pub struct Frame {
    /// A function that calls nothing and has enough registers needs no frame.
    #[cfg_attr(not(any(test, target_arch = "aarch64")), expect(dead_code, reason = "only ARM64 asks"))]
    pub exists: bool,
    pub saved: Set,
    /// The bytes for values and arguments, below the saved registers.
    pub size: u32,
}

/// What the rest has to know about a processor.
pub trait Machine {
    /// The registers for values.
    const FREE: Set;
    /// Those that a function leaves as they were.
    const SAVED: Set;
    const INT_ARGS: &'static [Register];
    const FLOAT_ARGS: &'static [Register];
    const INT_RESULT: Register;
    const FLOAT_RESULT: Register;
    /// Where the context always is.
    const CONTEXT: Register;
    /// No argument, for the last argument of a call with two versions.
    const TEST: Register;
    /// For moving values around, one for each class. Nothing else is ever in there.
    const SPARE: [Register; 2];
    /// Whether [`Code::Select`] takes [`NONE`] as a zero.
    const ZERO: bool;
    /// Whether there are [`Sides::Shifted`], [`Code::MulAdd`] and [`Code::MulSub`].
    const SHIFTS: bool;

    /// Whether an instruction has room for a number as its second side.
    fn fits(math: Math, number: i64) -> bool;
    /// Whether the second side of a calculation can be shifted, see [`Code::MathShifted`].
    fn takes_shift(math: Math, by: i64) -> bool;
    fn wants(inst: &Inst) -> Wants;
    /// How much time it takes to make a constant, about.
    fn price(constant: Constant) -> u32;

    // The rest writes instructions. Their registers are chosen.

    /// How many words of the stack it takes to save these registers.
    fn saved_words(saved: Set) -> u32;
    /// The first instructions of a function, which has to leave so many bytes of the stack `free`,
    /// and the last ones.
    fn start(out: &mut Buffer, frame: &Frame, free: u32);
    /// Looks if there is enough stack for the rest of the frame and those bytes. This comes before
    /// the end of the stack moves, because some systems need a part of it to report a fault.
    fn check_stack(out: &mut Buffer, frame: &Frame, free: u32) {
        /// Half of the memory below the stack that may not be touched.
        const STEP: u32 = 512 << 10;
        let needed = 8 * Self::saved_words(frame.saved) + frame.size + free;
        // Whoever called a function that calls nothing has left some room for it.
        if free > 0 || needed > STACK_RESERVE as u32 / 2 {
            (STEP..needed).step_by(STEP as usize).for_each(|distance| Self::probe(out, distance));
            Self::probe(out, needed);
        }
    }
    fn end(out: &mut Buffer, frame: &Frame);
    /// Everything that isn't written by one of the others.
    fn write(out: &mut Buffer, inst: &Inst, frame: &Frame);
    fn jump(out: &mut Buffer, to: Label);
    /// Jumps if a test holds, with its arguments and its number.
    fn jump_if(out: &mut Buffer, test: Test, args: [u32; 4], number: i64, to: Label);
    /// Calls a function that nobody knows the place of yet. Returns where to fill it in.
    fn call(out: &mut Buffer) -> u32;
    /// Calls the function whose address is in the context, or in a register.
    fn call_context(out: &mut Buffer, offset: usize);
    fn call_register(out: &mut Buffer, register: Register);
    /// An instruction that the processor refuses.
    fn stop(out: &mut Buffer);
    /// Reads the stack so far below its end, to see if it goes on up to there.
    fn probe(out: &mut Buffer, distance: u32);
    /// Fills in how far something is from an instruction. Says if that worked.
    fn fill_in(bytes: &mut [u8], at: usize, kind: u8, distance: i64) -> bool;
}

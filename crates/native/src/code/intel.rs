//! x86-64 processors from 2011 on, which have SSE 4.2 and `popcnt`.
//!
//! Most instructions write their result over their first argument, so there is often a move
//! before them.

use super::buffer::{Buffer, Label};
use super::registers::each;
use super::{Change, Code, Cond, Constant, Frame, Inst, Machine, Math, NONE, Register, Set, Sides, Size, Test};
use super::{Wants, moves::class_of};
use typhon_ir::layout::FOREVER;

pub struct Intel;

const AX: u32 = 0;
const CX: u32 = 1;
const DX: u32 = 2;
const STACK: u32 = 4;
const FRAME: u32 = 5;
/// For moving things around.
const SPARE: u32 = 11;
const SPARE_FLOAT: u32 = 15;
const CONTEXT: u32 = 15;

// The kinds of places where a distance is filled in: how many bytes it has.
const SHORT: u8 = 1;
const LONG: u8 = 4;

// What jumps, moves and bytes can depend on.
const OVERFLOW: u32 = 0;
const EQUAL: u32 = 4;
const NOT_EQUAL: u32 = 5;
const SIGN: u32 = 8;
/// After comparing floats, that one of them isn't a number.
const PARITY: u32 = 10;
const NO_PARITY: u32 = 11;

impl Machine for Intel {
    /// All but the end of the stack, the frame, the context, and the spare one.
    const FREE: Set = 0x77CF | 0x7FFF << 32;
    const SAVED: Set = 0x7008;
    const INT_ARGS: &'static [Register] = &[7, 6, 2, 1, 8, 9];
    const FLOAT_ARGS: &'static [Register] = &[32, 33, 34, 35, 36, 37, 38, 39];
    const INT_RESULT: Register = AX as Register;
    const FLOAT_RESULT: Register = 32;
    const CONTEXT: Register = CONTEXT as Register;
    const TEST: Register = AX as Register;
    const SPARE: [Register; 2] = [SPARE as Register, 32 + SPARE_FLOAT as Register];
    const ZERO: bool = false;
    const SHIFTS: bool = false;

    fn fits(math: Math, number: i64) -> bool {
        match math {
            Math::Add | Math::Sub | Math::And | Math::Or | Math::Xor | Math::Mul => i32::try_from(number).is_ok(),
            Math::Shl | Math::Shr | Math::Sar => (0..64).contains(&number),
            _ => false,
        }
    }

    fn takes_shift(math: Math, by: i64) -> bool {
        math == Math::Add && (1..=3).contains(&by)
    }

    fn wants(inst: &Inst) -> Wants {
        let high = 1 << AX | 1 << DX;
        let result = |register: u32| Wants { loses: high, apart: 0b10, result: Some(register as Register), late: 0 };
        match inst.code {
            // The distance must be in this register.
            Code::Math(Math::Shl | Math::Shr | Math::Sar) => Wants { loses: 1 << CX, apart: 1, ..Wants::default() },
            Code::Math(Math::Div | Math::DivPlain) => result(AX),
            Code::Math(Math::Rem | Math::MulHigh | Math::MulHighPlain) => result(DX),
            Code::Math(Math::Sub | Math::SubFloat | Math::DivFloat) | Code::Checked(Math::Sub) => {
                Wants { late: 0b10, ..Wants::default() }
            }
            Code::Change(Change::Absolute) | Code::Keep { .. } => Wants { late: 1, ..Wants::default() },
            Code::Select(test) => {
                Wants { late: if test.cond == Cond::EqualFloats { 0b1000 } else { 0b100 }, ..Wants::default() }
            }
            _ => Wants::default(),
        }
    }

    fn price(constant: Constant) -> u32 {
        match constant {
            Constant::Int(value) if i32::try_from(value).is_ok() => 1,
            Constant::Float(0) | Constant::Data(_) => 1,
            _ => 2,
        }
    }

    fn saved_words(saved: Set) -> u32 {
        saved.count_ones()
    }

    fn start(out: &mut Buffer, frame: &Frame) {
        // Every function has a frame, see `trace.rs`.
        out.bytes.push(0x55);
        two(out, 0x89, STACK, FRAME);
        each(frame.saved).for_each(|register| short(out, 0x50, register as u32));
        let mut left = frame.size;
        // No step is larger than half of the memory below the stack that may not be touched.
        while left > 512 << 10 {
            with_number(out, 5, STACK, 512 << 10);
            at(out, &[0x85], false, AX, (STACK, None, 0));
            left -= 512 << 10;
        }
        if left > 0 {
            with_number(out, 5, STACK, left as i64);
        }
    }

    fn end(out: &mut Buffer, frame: &Frame) {
        if frame.size > 0 {
            with_number(out, 0, STACK, frame.size as i64);
        }
        let saved: Vec<Register> = each(frame.saved).collect();
        saved.iter().rev().for_each(|&register| short(out, 0x58, register as u32));
        out.bytes.push(0x5D);
        out.bytes.push(0xC3);
    }

    fn write(out: &mut Buffer, inst: &Inst, frame: &Frame) {
        let (to, [a, b, c, d]) = (inst.to & 31, inst.args.map(|arg| arg & 31));
        match inst.code {
            Code::Move => copy(out, inst.to, inst.args[0]),
            Code::Constant(constant) => make(out, to, constant),
            Code::Reload(slot) | Code::Spill(slot) => {
                let place = (FRAME, None, -8 * (frame.saved.count_ones() as i32 + slot + 1));
                let (is_load, register) = if inst.to == NONE { (false, inst.args[0]) } else { (true, inst.to) };
                match (is_load, register < 32) {
                    (true, true) => at(out, &[0x8B], true, register, place),
                    (false, true) => at(out, &[0x89], true, register, place),
                    (true, false) => at_float(out, 0x10, register & 31, place),
                    (false, false) => at_float(out, 0x11, register & 31, place),
                }
            }
            Code::Math(math) => write_math(out, math, to, a, b),
            Code::Checked(Math::Add) => over(out, 0x01, true, to, a, b),
            Code::Checked(math) => write_math(out, math, to, a, b),
            Code::MathNumber(math) | Code::CheckedNumber(math) => {
                let is_checked = matches!(inst.code, Code::CheckedNumber(_));
                write_number(out, math, to, a, inst.number, is_checked);
            }
            Code::MathShifted(_) => at(out, &[0x8D], true, to, (a, Some((b, inst.number as u8)), 0)),
            Code::Change(change) => write_change(out, change, to, a),
            Code::Load(size, shift) => {
                let place = place(inst, shift);
                match size {
                    Size::Byte => at(out, &[0x0F, 0xB6], false, to, place),
                    Size::Half => at(out, &[0x8B], false, to, place),
                    Size::Word => at(out, &[0x8B], true, to, place),
                    Size::Float => at_float(out, 0x10, to, place),
                }
            }
            Code::Store(size, shift) => {
                let place = place(inst, shift);
                match size {
                    Size::Byte if inst.args[2] == NONE => {
                        at(out, &[0xC6], false, 0, place);
                        out.bytes.push(0);
                    }
                    _ if inst.args[2] == NONE => {
                        at(out, &[0xC7], size != Size::Half, 0, place);
                        out.word(0);
                    }
                    Size::Byte => at_byte(out, 0x88, c, place),
                    Size::Half => at(out, &[0x89], false, c, place),
                    Size::Word => at(out, &[0x89], true, c, place),
                    Size::Float => at_float(out, 0x11, c, place),
                }
            }
            Code::Set(test) => {
                let cond = compare(out, test, a, b, inst.number);
                set(out, cond, to);
                if matches!(test.cond, Cond::EqualFloats | Cond::NotEqualFloats) {
                    let is_equal = test.cond == Cond::EqualFloats;
                    set(out, if is_equal { NO_PARITY } else { PARITY }, SPARE);
                    encode(out, 0, true, &[if is_equal { 0x21 } else { 0x09 }], SPARE, to);
                }
                encode(out, 0x100, false, &[0x0F, 0xB6], to, to);
            }
            Code::Select(test) if inst.to < 32 => {
                let cond = compare(out, test, a, b, inst.number);
                // With two conditions, it must be the first value unless one of them holds.
                let (cond, first, other) =
                    if test.cond == Cond::EqualFloats { (NOT_EQUAL, c, d) } else { (cond, d, c) };
                copy(out, to, first);
                two_bytes(out, 0x40 + cond, true, to, other);
                if matches!(test.cond, Cond::EqualFloats | Cond::NotEqualFloats) {
                    two_bytes(out, 0x40 + PARITY, true, to, other);
                }
            }
            Code::Select(test) => {
                let (other, after) = (out.new_label(), out.new_label());
                Intel::jump_if(out, test.opposite(), inst.args, inst.number, other);
                copy(out, inst.to, inst.args[2]);
                Intel::jump(out, after);
                out.place(other);
                copy(out, inst.to, inst.args[3]);
                out.place(after);
            }
            Code::Keep { can_be_none, can_be_code } => {
                let after = out.new_label();
                if can_be_none {
                    two(out, 0x85, a, a);
                    jump_short(out, EQUAL, after);
                }
                if can_be_code {
                    at(out, &[0x8B], true, to, (a, None, 0));
                    encode(out, 0, true, &[0x0F, 0xBA], 4, to);
                    out.bytes.push(FOREVER.trailing_zeros() as u8);
                    jump_short(out, 2, after);
                }
                at(out, &[0x83], true, 0, (a, None, 0));
                out.bytes.push(1);
                out.place(after);
            }
            other => unreachable!("{other:?} is written elsewhere"),
        }
    }

    fn jump(out: &mut Buffer, to: Label) {
        if is_short(out, to) {
            out.bytes.push(0xEB);
            out.refer(to, SHORT);
            return out.bytes.push(0);
        }
        out.bytes.push(0xE9);
        out.refer(to, LONG);
        out.word(0);
    }

    fn jump_if(out: &mut Buffer, test: Test, args: [u32; 4], number: i64, to: Label) {
        let [a, b, ..] = args.map(|arg| arg & 31);
        let cond = compare(out, test, a, b, number);
        match test.cond {
            Cond::EqualFloats => {
                let after = out.new_label();
                jump_short(out, PARITY, after);
                jump_on(out, cond, to);
                out.place(after);
            }
            Cond::NotEqualFloats => {
                jump_on(out, PARITY, to);
                jump_on(out, cond, to);
            }
            _ => jump_on(out, cond, to),
        }
    }

    fn call(out: &mut Buffer) -> u32 {
        out.bytes.push(0xE8);
        out.word(0);
        out.here() - 4
    }

    fn call_context(out: &mut Buffer, offset: usize) {
        at(out, &[0xFF], false, 2, (CONTEXT, None, offset as i32));
    }

    fn call_register(out: &mut Buffer, register: Register) {
        encode(out, 0, false, &[0xFF], 2, register as u32);
    }

    fn stop(out: &mut Buffer) {
        out.bytes.extend([0x0F, 0x0B]);
    }

    fn probe(out: &mut Buffer, distance: u32) {
        at(out, &[0x85], false, AX, (STACK, None, -(distance as i32)));
    }

    fn fill_in(bytes: &mut [u8], at: usize, kind: u8, distance: i64) -> bool {
        // It counts from the end of the instruction.
        let distance = distance - kind as i64;
        if kind == SHORT {
            bytes[at] = distance as u8;
            return i8::try_from(distance).is_ok();
        }
        bytes[at..at + 4].copy_from_slice(&(distance as u32).to_le_bytes());
        i32::try_from(distance).is_ok()
    }
}

/// A place in memory: at a register, plus one that is shifted to the left, plus a distance.
type Address = (u32, Option<(u32, u8)>, i32);

fn place(inst: &Inst, shift: u8) -> Address {
    let base = if inst.args[0] == NONE { CONTEXT } else { inst.args[0] };
    (base, (inst.args[1] != NONE).then_some((inst.args[1], shift)), inst.number as i32)
}

/// An instruction with two registers. `prefix` is the byte that comes first, or 0, and 0x100 more
/// if one of the registers is only a byte. `reg` and `other` are what the manuals call `reg` and
/// `r/m`.
fn encode(out: &mut Buffer, prefix: u32, is_wide: bool, code: &[u8], reg: u32, other: u32) {
    start_code(out, prefix, is_wide, (reg, 0, other), code);
    out.bytes.push((0xC0 | (reg & 7) << 3 | other & 7) as u8);
}

fn start_code(out: &mut Buffer, prefix: u32, is_wide: bool, (reg, index, base): (u32, u32, u32), code: &[u8]) {
    if prefix & 0xFF != 0 {
        out.bytes.push(prefix as u8);
    }
    let extra = (is_wide as u32) << 3 | (reg >> 3 & 1) << 2 | (index >> 3 & 1) << 1 | base >> 3 & 1;
    // Without this byte, the names of four registers mean something else.
    if extra != 0 || prefix & 0x100 != 0 && reg.max(base) > 3 {
        out.bytes.push(0x40 | extra as u8);
    }
    out.bytes.extend(code);
}

/// The same with a place in memory.
fn encode_at(out: &mut Buffer, prefix: u32, is_wide: bool, code: &[u8], reg: u32, (base, index, distance): Address) {
    start_code(out, prefix, is_wide, (reg, index.map_or(0, |index| index.0), base), code);
    // With this register as the base, there is always a distance.
    let size = match distance {
        0 if base & 7 != FRAME => 0,
        -128..=127 => 1,
        _ => 2,
    };
    let reg = size << 6 | (reg & 7) << 3;
    match index {
        Some((index, shift)) => {
            out.bytes.push((reg | 4) as u8);
            out.bytes.push(((shift as u32) << 6 | (index & 7) << 3 | base & 7) as u8);
        }
        None if base & 7 == STACK => {
            out.bytes.push((reg | 4) as u8);
            out.bytes.push(0x24);
        }
        None => out.bytes.push((reg | base & 7) as u8),
    }
    match size {
        0 => {}
        1 => out.bytes.push(distance as u8),
        _ => out.word(distance as u32),
    }
}

fn at(out: &mut Buffer, code: &[u8], is_wide: bool, reg: u32, address: Address) {
    encode_at(out, 0, is_wide, code, reg, address);
}

fn at_byte(out: &mut Buffer, code: u8, reg: u32, address: Address) {
    encode_at(out, 0x100, false, &[code], reg, address);
}

fn at_float(out: &mut Buffer, code: u8, reg: u32, address: Address) {
    encode_at(out, 0xF2, false, &[0x0F, code], reg, address);
}

/// `other = other op reg` for most codes.
fn two(out: &mut Buffer, code: u8, reg: u32, other: u32) {
    encode(out, 0, true, &[code], reg, other);
}

/// The same for codes that start with 0x0F. There, the result is in `reg`.
fn two_bytes(out: &mut Buffer, code: u32, is_wide: bool, reg: u32, other: u32) {
    encode(out, 0, is_wide, &[0x0F, code as u8], reg, other);
}

fn float(out: &mut Buffer, prefix: u32, code: u8, reg: u32, other: u32) {
    encode(out, prefix, false, &[0x0F, code], reg, other);
}

/// An instruction that has its register in its only byte.
fn short(out: &mut Buffer, code: u32, register: u32) {
    if register > 7 {
        out.bytes.push(0x41);
    }
    out.bytes.push((code | register & 7) as u8);
}

/// `to = to op number` for a number of 32 bits. The operation is one of eight.
fn with_number(out: &mut Buffer, op: u32, to: u32, number: i64) {
    match i8::try_from(number) {
        Ok(number) => {
            two(out, 0x83, op, to);
            out.bytes.push(number as u8);
        }
        Err(_) => {
            two(out, 0x81, op, to);
            out.word(number as u32);
        }
    }
}

/// Copies a value between any two registers.
fn copy(out: &mut Buffer, to: u32, from: u32) {
    use super::Class::{Float, Int};
    if to == from {
        return;
    }
    match (class_of(to as Register), class_of(from as Register)) {
        (Int, Int) => two(out, 0x89, from, to),
        (Float, Float) => float(out, 0, 0x28, to & 31, from & 31),
        (Int, Float) => encode(out, 0x66, true, &[0x0F, 0x7E], from & 31, to),
        (Float, Int) => encode(out, 0x66, true, &[0x0F, 0x6E], to & 31, from),
    }
}

/// `to = a op b`, for an instruction that writes over its first argument.
fn over(out: &mut Buffer, code: u8, can_swap: bool, to: u32, a: u32, b: u32) {
    if to == b && can_swap {
        return two(out, code, a, to);
    }
    copy(out, to, a);
    two(out, code, b, to);
}

fn over_float(out: &mut Buffer, code: u8, can_swap: bool, to: u32, a: u32, b: u32) {
    if to == b && can_swap {
        return float(out, 0xF2, code, to, a);
    }
    copy(out, 32 | to, 32 | a);
    float(out, 0xF2, code, to, b);
}

fn write_math(out: &mut Buffer, math: Math, to: u32, a: u32, b: u32) {
    match math {
        Math::Add if to != a && to != b => at(out, &[0x8D], true, to, (a, Some((b, 0)), 0)),
        Math::Add => over(out, 0x01, true, to, a, b),
        Math::Sub => over(out, 0x29, false, to, a, b),
        Math::And => over(out, 0x21, true, to, a, b),
        Math::Or => over(out, 0x09, true, to, a, b),
        Math::Xor => over(out, 0x31, true, to, a, b),
        Math::Mul => {
            let other = if to == b { a } else { b };
            if to != b {
                copy(out, to, a);
            }
            two_bytes(out, 0xAF, true, to, other);
        }
        Math::Shl | Math::Shr | Math::Sar => {
            copy(out, CX, b);
            copy(out, to, a);
            two(out, 0xD3, shift(math), to);
        }
        Math::MulHigh | Math::MulHighPlain => {
            copy(out, AX, a);
            two(out, 0xF7, if math == Math::MulHigh { 5 } else { 4 }, b);
        }
        Math::Div | Math::Rem => {
            copy(out, AX, a);
            // Fills the upper half with the sign.
            out.bytes.extend([0x48, 0x99]);
            two(out, 0xF7, 7, b);
        }
        Math::DivPlain => {
            copy(out, AX, a);
            encode(out, 0, false, &[0x31], DX, DX);
            two(out, 0xF7, 6, b);
        }
        Math::AddFloat => over_float(out, 0x58, true, to, a, b),
        Math::MulFloat => over_float(out, 0x59, true, to, a, b),
        Math::SubFloat => over_float(out, 0x5C, false, to, a, b),
        Math::DivFloat => over_float(out, 0x5E, false, to, a, b),
    }
}

fn shift(math: Math) -> u32 {
    match math {
        Math::Shl => 4,
        Math::Shr => 5,
        _ => 7,
    }
}

/// A calculation with a number that [`Machine::fits`].
fn write_number(out: &mut Buffer, math: Math, to: u32, a: u32, number: i64, is_checked: bool) {
    let op = match math {
        Math::Add if to != a && !is_checked => return at(out, &[0x8D], true, to, (a, None, number as i32)),
        Math::Mul => {
            let is_short = i8::try_from(number).is_ok();
            two(out, if is_short { 0x6B } else { 0x69 }, to, a);
            return if is_short { out.bytes.push(number as u8) } else { out.word(number as u32) };
        }
        Math::Shl | Math::Shr | Math::Sar => {
            copy(out, to, a);
            two(out, 0xC1, shift(math), to);
            return out.bytes.push(number as u8);
        }
        Math::Add => 0,
        Math::Or => 1,
        Math::And => 4,
        Math::Sub => 5,
        Math::Xor => 6,
        _ => unreachable!("{math:?} never has a number"),
    };
    copy(out, to, a);
    with_number(out, op, to, number);
}

fn write_change(out: &mut Buffer, change: Change, to: u32, a: u32) {
    match change {
        Change::Negate | Change::Not => {
            copy(out, to, a);
            two(out, 0xF7, if change == Change::Not { 2 } else { 3 }, to);
        }
        Change::Absolute => {
            // If the opposite is negative, it was the right one before.
            copy(out, to, a);
            two(out, 0xF7, 3, to);
            two_bytes(out, 0x40 + SIGN, true, to, a);
        }
        Change::LeadingZeros => {
            // This finds the place of the first one, or nothing for zero.
            make(out, SPARE, Constant::Int(-1));
            two_bytes(out, 0xBD, true, to, a);
            two_bytes(out, 0x40 + EQUAL, true, to, SPARE);
            two(out, 0xF7, 3, to);
            with_number(out, 0, to, 63);
        }
        Change::BitCount => encode(out, 0xF3, true, &[0x0F, 0xB8], to, a),
        Change::NegateFloat | Change::AbsoluteFloat => {
            // Changes only the sign, which is the highest bit.
            copy(out, SPARE, 32 | a);
            encode(out, 0, true, &[0x0F, 0xBA], if change == Change::NegateFloat { 7 } else { 6 }, SPARE);
            out.bytes.push(63);
            copy(out, 32 | to, SPARE);
        }
        // These only write one half of their register. The move makes sure that they don't wait
        // for what was in the other one.
        Change::Root => {
            copy(out, 32 | to, 32 | a);
            float(out, 0xF2, 0x51, to, to);
        }
        Change::Nearest | Change::Floor => {
            copy(out, 32 | to, 32 | a);
            encode(out, 0x66, false, &[0x0F, 0x3A, 0x0B], to, to);
            out.bytes.push(if change == Change::Nearest { 8 } else { 9 });
        }
        Change::IntToFloat => {
            float(out, 0, 0x57, to, to);
            encode(out, 0xF2, true, &[0x0F, 0x2A], to, a);
        }
        Change::FloatToInt => encode(out, 0xF2, true, &[0x0F, 0x2C], to, a),
    }
}

/// Compares, and returns the condition to ask for. For equal floats, somebody also has to look at
/// [`PARITY`].
fn compare(out: &mut Buffer, test: Test, a: u32, b: u32, number: i64) -> u32 {
    use Cond::*;
    match (test.sides, test.cond) {
        (Sides::Both, EqualFloats | NotEqualFloats) => float(out, 0x66, 0x2E, a, b),
        // Turned around, so that it doesn't hold if one side isn't a number.
        (Sides::Both, LessFloats | NotLessFloats | LessEqualFloats | NotLessEqualFloats) => {
            float(out, 0x66, 0x2E, b, a);
        }
        (Sides::Both, _) => two(out, 0x39, b, a),
        (Sides::Number, _) if number == 0 => two(out, 0x85, a, a),
        (Sides::Number, _) => with_number(out, 7, a, number),
        (Sides::Bits, _) => two(out, 0x85, b, a),
        (Sides::BitsNumber, _) => {
            encode(out, 0, number < 0, &[0xF7], 0, a);
            out.word(number as u32);
        }
        (Sides::Shifted, _) => unreachable!("this processor can't shift on the way"),
        (Sides::Flags, _) => {}
    }
    match test.cond {
        Overflow | ProductOverflow => OVERFLOW,
        NotOverflow | NotProductOverflow => OVERFLOW + 1,
        Below => 2,
        NotBelow | LessEqualFloats => 3,
        Equal | EqualFloats => EQUAL,
        NotEqual | NotEqualFloats => NOT_EQUAL,
        NotAbove | NotLessFloats => 6,
        Above | LessFloats => 7,
        NotLessEqualFloats => 2,
        Less => 12,
        NotLess => 13,
        NotGreater => 14,
        Greater => 15,
    }
}

/// Writes 0 or 1 into the lowest byte.
fn set(out: &mut Buffer, cond: u32, to: u32) {
    encode(out, 0x100, false, &[0x0F, 0x90 + cond as u8], 0, to);
}

fn is_short(out: &Buffer, to: Label) -> bool {
    // Two bytes more are for the jump itself.
    out.find(to).is_some_and(|to| out.here() + 2 - to <= 128)
}

fn jump_on(out: &mut Buffer, cond: u32, to: Label) {
    if is_short(out, to) {
        return jump_short(out, cond, to);
    }
    out.bytes.extend([0x0F, 0x80 + cond as u8]);
    out.refer(to, LONG);
    out.word(0);
}

/// Jumps over a few instructions.
fn jump_short(out: &mut Buffer, cond: u32, to: Label) {
    out.bytes.push(0x70 + cond as u8);
    out.refer(to, SHORT);
    out.bytes.push(0);
}

fn make(out: &mut Buffer, to: u32, constant: Constant) {
    match constant {
        Constant::Int(0) => encode(out, 0, false, &[0x31], to, to),
        Constant::Int(value) => {
            if let Ok(value) = u32::try_from(value) {
                short(out, 0xB8, to);
                out.word(value);
            } else if let Ok(value) = i32::try_from(value) {
                two(out, 0xC7, 0, to);
                out.word(value as u32);
            } else {
                out.bytes.push(0x48 | (to >> 3) as u8);
                out.bytes.push((0xB8 | to & 7) as u8);
                out.bytes.extend(value.to_le_bytes());
            }
        }
        Constant::Float(0) => float(out, 0, 0x57, to, to),
        Constant::Float(_) | Constant::Data(_) => {
            let is_float = matches!(constant, Constant::Float(_));
            let (prefix, code): (u32, &[u8]) = if is_float { (0xF2, &[0x0F, 0x10]) } else { (0, &[0x8D]) };
            // This way to write a place counts from the next instruction.
            start_code(out, prefix, !is_float, (to, 0, 0), code);
            out.bytes.push(((to & 7) << 3 | FRAME) as u8);
            out.refer_data(constant, LONG);
            out.word(0);
        }
    }
}

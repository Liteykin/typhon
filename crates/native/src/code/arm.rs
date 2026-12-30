//! The 64-bit processors of ARM.

use super::buffer::{Buffer, Label, Reach};
use super::registers::{bit, each};
use super::{
    Change, Class, Code, Cond, Constant, FLOATS, Frame, Inst, Machine, Math, NONE, Register, Set, Sides, Size,
};
use super::{Test, Wants};
use typhon_ir::layout::FOREVER;

pub struct Arm;

/// The register that is always zero, or in an address, the end of the stack.
const ZERO: u32 = 31;
const STACK: u32 = 31;
const FRAME: u32 = 29;
const LINK: u32 = 30;
const CONTEXT: u32 = 21;
/// Distances that are too large for an instruction go here. Nothing else does.
const FAR: u32 = 16;
const SPARE_FLOAT: u32 = 31;

// The kinds of places where a distance is filled in. The numbers are their size in bits.
const JUMP: u8 = 26;
const TEST: u8 = 19;
const TEST_BIT: u8 = 14;
const ADDRESS: u8 = 21;
/// The distance is in two instructions, from the one before them.
const FAR_ADDRESS: u8 = 32;

impl Machine for Arm {
    /// The system may use register 18 for itself. 16 and 17 are for moving things around, and 21
    /// has the context.
    const FREE: Set = 0x1FD8_FFFF | 0x7FFF_FFFF << 32;
    const SAVED: Set = 0x1FD8_0000 | 0xFF00 << 32;
    const INT_ARGS: &'static [Register] = &[0, 1, 2, 3, 4, 5, 6, 7];
    const FLOAT_ARGS: &'static [Register] = &[32, 33, 34, 35, 36, 37, 38, 39];
    const INT_RESULT: Register = 0;
    const FLOAT_RESULT: Register = 32;
    const CONTEXT: Register = CONTEXT as Register;
    const TEST: Register = 9;
    const SPARE: [Register; 2] = [17, 32 + SPARE_FLOAT as Register];
    const ZERO: bool = true;
    const SHIFTS: bool = true;

    fn fits(math: Math, number: i64) -> bool {
        match math {
            Math::Add | Math::Sub => {
                let size = number.unsigned_abs();
                size < 1 << 12 || size < 1 << 24 && size.trailing_zeros() >= 12
            }
            Math::And | Math::Or | Math::Xor => bits(number as u64).is_some(),
            Math::Shl | Math::Shr | Math::Sar => (0..64).contains(&number),
            _ => false,
        }
    }

    fn takes_shift(math: Math, _: i64) -> bool {
        matches!(math, Math::Add | Math::Sub | Math::And | Math::Or | Math::Xor)
    }

    fn wants(inst: &Inst) -> Wants {
        Wants { late: matches!(inst.code, Code::Keep { .. }) as u8, ..Wants::default() }
    }

    fn price(constant: Constant) -> u32 {
        match constant {
            Constant::Int(value) => int_price(value),
            Constant::Float(0) => 1,
            Constant::Float(bits) if short_float(bits).is_some() => 1,
            Constant::Float(_) => 3,
            Constant::Data(_) => 1,
        }
    }

    fn saved_words(saved: Set) -> u32 {
        (saved & !FLOATS).count_ones().next_multiple_of(2) + (saved & FLOATS).count_ones().next_multiple_of(2)
    }

    fn start(out: &mut Buffer, frame: &Frame) {
        if !frame.exists {
            return;
        }
        // Whoever looks for the way back finds it by these two, see `trace.rs`.
        out.word(0xA9BF_0000 | LINK << 10 | STACK << 5 | FRAME);
        out.word(0x9100_0000 | STACK << 5 | FRAME);
        for pair in pairs(frame.saved) {
            match pair {
                (a, Some(b)) if a < 32 => out.word(0xA9BF_0000 | b << 10 | STACK << 5 | a),
                (a, None) if a < 32 => out.word(0xF81F_0C00 | STACK << 5 | a),
                (a, Some(b)) => out.word(0x6DBF_0000 | (b & 31) << 10 | STACK << 5 | a & 31),
                (a, None) => out.word(0xFC1F_0C00 | STACK << 5 | a & 31),
            }
        }
        let mut left = frame.size;
        // No step is larger than half of the memory below the stack that may not be touched.
        while left > 512 << 10 {
            move_stack(out, 0xD100_0000, 512 << 10);
            out.word(0xF900_0000 | STACK << 5 | ZERO);
            left -= 512 << 10;
        }
        move_stack(out, 0xD100_0000, left);
    }

    fn end(out: &mut Buffer, frame: &Frame) {
        if frame.exists {
            let mut left = frame.size;
            while left > 512 << 10 {
                move_stack(out, 0x9100_0000, 512 << 10);
                left -= 512 << 10;
            }
            move_stack(out, 0x9100_0000, left);
            for pair in pairs(frame.saved).into_iter().rev() {
                match pair {
                    (a, Some(b)) if a < 32 => out.word(0xA8C1_0000 | b << 10 | STACK << 5 | a),
                    (a, None) if a < 32 => out.word(0xF841_0400 | STACK << 5 | a),
                    (a, Some(b)) => out.word(0x6CC1_0000 | (b & 31) << 10 | STACK << 5 | a & 31),
                    (a, None) => out.word(0xFC41_0400 | STACK << 5 | a & 31),
                }
            }
            out.word(0xA8C1_0000 | LINK << 10 | STACK << 5 | FRAME);
        }
        out.word(0xD65F_03C0);
    }

    fn write(out: &mut Buffer, inst: &Inst, frame: &Frame) {
        let (to, [a, b, c, d]) = (inst.to & 31, inst.args.map(|arg| if arg == NONE { ZERO } else { arg & 31 }));
        match inst.code {
            Code::Move => out.word(match (inst.args[0] < 32, inst.to < 32) {
                (true, true) => 0xAA00_03E0 | a << 16 | to,
                (false, false) => 0x1E60_4000 | a << 5 | to,
                (true, false) => 0x9E67_0000 | a << 5 | to,
                (false, true) => 0x9E66_0000 | a << 5 | to,
            }),
            Code::Constant(constant) => make(out, to, constant),
            Code::Reload(slot) | Code::Spill(slot) => {
                let at = frame.size as i64 - 8 * (slot as i64 + 1);
                let (is_load, register) = if inst.to == NONE { (false, inst.args[0]) } else { (true, inst.to) };
                let size = if register < 32 { Size::Word } else { Size::Float };
                memory(out, size, is_load, register & 31, (STACK, None, 0), at);
            }
            Code::Math(math) => out.word(math_code(math) | b << 16 | a << 5 | to),
            Code::MathNumber(math) => with_number(out, math, to, a, inst.number, 0),
            Code::MathShifted(math) => {
                let (kind, by) = if inst.number < 0 { (2, -inst.number) } else { (0, inst.number) };
                out.word(math_code(math) | kind << 22 | b << 16 | (by as u32) << 10 | a << 5 | to);
            }
            Code::Checked(Math::Mul) => {
                // It fits if the upper half is nothing but copies of the sign.
                out.word(0x9B40_7C00 | b << 16 | a << 5 | FAR);
                out.word(math_code(Math::Mul) | b << 16 | a << 5 | to);
                out.word(0xEB80_0000 | to << 16 | 63 << 10 | FAR << 5 | ZERO);
            }
            Code::Checked(math) => out.word(math_code(math) | FLAGS | b << 16 | a << 5 | to),
            Code::CheckedNumber(math) => with_number(out, math, to, a, inst.number, FLAGS),
            Code::MulAdd => out.word(0x9B00_0000 | b << 16 | c << 10 | a << 5 | to),
            Code::MulSub => out.word(0x9B00_8000 | b << 16 | c << 10 | a << 5 | to),
            Code::Change(change) => write_change(out, change, to, a),
            Code::Load(size, shift) => {
                let index = (inst.args[1] != NONE).then_some(b);
                let base = if inst.args[0] == NONE { CONTEXT } else { a };
                memory(out, size, true, to, (base, index, shift), inst.number);
            }
            Code::Store(size, shift) => {
                let index = (inst.args[1] != NONE).then_some(b);
                let base = if inst.args[0] == NONE { CONTEXT } else { a };
                let size = if inst.args[2] == NONE && size == Size::Float { Size::Word } else { size };
                memory(out, size, false, c, (base, index, shift), inst.number);
            }
            Code::Set(test) => {
                let cond = compare(out, test, a, b, inst.number);
                out.word(0x9A9F_07E0 | (cond ^ 1) << 12 | to);
            }
            Code::Select(test) => {
                let cond = compare(out, test, a, b, inst.number);
                let code = if inst.to < 32 { 0x9A80_0000 } else { 0x1E60_0C00 };
                out.word(code | d << 16 | cond << 12 | c << 5 | to);
            }
            Code::Keep { can_be_none, can_be_code } => {
                let skipped = 3 + can_be_code as u32;
                if can_be_none {
                    out.word(0xB400_0000 | (skipped + 1) << 5 | a);
                }
                out.word(0xF940_0000 | a << 5 | to);
                if can_be_code {
                    let place = FOREVER.trailing_zeros();
                    out.word(0x3700_0000 | (place >> 5) << 31 | (place & 31) << 19 | 3 << 5 | to);
                }
                out.word(0x9100_0400 | to << 5 | to);
                out.word(0xF900_0000 | a << 5 | to);
            }
            other => unreachable!("{other:?} is written elsewhere"),
        }
    }

    fn jump(out: &mut Buffer, to: Label) {
        out.refer(to, JUMP);
        out.word(0x1400_0000);
    }

    fn jump_if(out: &mut Buffer, test: Test, args: [u32; 4], number: i64, to: Label) {
        let [a, b, ..] = args.map(|arg| arg & 31);
        let is_equality = matches!(test.cond, Cond::Equal | Cond::NotEqual);
        let is_opposite = test.cond as u32 & 1;
        let one_bit = match test.sides {
            Sides::Number if number == 0 && matches!(test.cond, Cond::Less | Cond::NotLess) => {
                Some((63, is_opposite ^ 1))
            }
            Sides::BitsNumber if is_equality && number.count_ones() == 1 => {
                Some((number.trailing_zeros(), is_opposite))
            }
            _ => None,
        };
        // The lowest bit of the first two says to jump in the other case, and so does the one of
        // the condition.
        let (code, flip, kind) = if test.sides == Sides::Number && number == 0 && is_equality {
            (0xB400_0000 | is_opposite << 24 | a, 1 << 24, TEST)
        } else if let Some((place, is_set)) = one_bit.filter(|_| out.reach == Reach::Near) {
            (0x3600_0000 | is_set << 24 | (place >> 5) << 31 | (place & 31) << 19 | a, 1 << 24, TEST_BIT)
        } else {
            (0x5400_0000 | compare(out, test, a, b, number), 1, TEST)
        };
        if out.reach == Reach::Far {
            out.word(code ^ flip | 2 << 5);
            return Arm::jump(out, to);
        }
        out.refer(to, kind);
        out.word(code);
    }

    fn call(out: &mut Buffer) -> u32 {
        out.word(0x9400_0000);
        out.here() - 4
    }

    fn call_context(out: &mut Buffer, offset: usize) {
        memory(out, Size::Word, true, FAR, (CONTEXT, None, 0), offset as i64);
        Arm::call_register(out, FAR as Register);
    }

    fn call_register(out: &mut Buffer, register: Register) {
        out.word(0xD63F_0000 | (register as u32) << 5);
    }

    fn stop(out: &mut Buffer) {
        out.word(0xC11F);
    }

    fn probe(out: &mut Buffer, distance: u32) {
        out.word(0xD140_0000 | (distance >> 12) << 10 | STACK << 5 | FAR);
        out.word(0x3940_0000 | FAR << 5 | ZERO);
    }

    fn fill_in(bytes: &mut [u8], at: usize, kind: u8, distance: i64) -> bool {
        let mut change = |at: usize, bits: u32| {
            let place: &mut [u8; 4] = bytes[at..].first_chunk_mut().expect("it is inside of the code");
            *place = (u32::from_le_bytes(*place) | bits).to_le_bytes();
        };
        let fits = |bits: u32| (-(1 << (bits - 1))..1 << (bits - 1)).contains(&distance);
        match kind {
            ADDRESS => change(at, (distance as u32 & 3) << 29 | (distance as u32 >> 2 & 0x7_FFFF) << 5),
            FAR_ADDRESS => {
                change(at + 4, (distance as u32 & 0xFFFF) << 5);
                change(at + 8, (distance as u32 >> 16) << 5);
            }
            JUMP => change(at, (distance >> 2) as u32 & 0x3FF_FFFF),
            _ => change(at, ((distance >> 2) as u32 & ((1 << kind) - 1)) << 5),
        }
        fits(if matches!(kind, ADDRESS | FAR_ADDRESS) { kind as u32 } else { kind as u32 + 2 })
    }
}

/// For additions and subtractions: they also say something about their result.
const FLAGS: u32 = 1 << 29;

fn math_code(math: Math) -> u32 {
    match math {
        Math::Add => 0x8B00_0000,
        Math::Sub => 0xCB00_0000,
        Math::And => 0x8A00_0000,
        Math::Or => 0xAA00_0000,
        Math::Xor => 0xCA00_0000,
        Math::Mul => 0x9B00_7C00,
        Math::Shl => 0x9AC0_2000,
        Math::Shr => 0x9AC0_2400,
        Math::Sar => 0x9AC0_2800,
        Math::MulHigh => 0x9B40_7C00,
        Math::MulHighPlain => 0x9BC0_7C00,
        Math::Div => 0x9AC0_0C00,
        Math::DivPlain => 0x9AC0_0800,
        Math::AddFloat => 0x1E60_2800,
        Math::SubFloat => 0x1E60_3800,
        Math::MulFloat => 0x1E60_0800,
        Math::DivFloat => 0x1E60_1800,
        Math::Rem => unreachable!("this processor doesn't give the remainder"),
    }
}

/// A calculation with a number that [`Machine::fits`].
fn with_number(out: &mut Buffer, math: Math, to: u32, a: u32, number: i64, flags: u32) {
    let ends = a << 5 | to;
    match math {
        Math::Add | Math::Sub => {
            let is_sub = (math == Math::Sub) != (number < 0);
            let size = number.unsigned_abs() as u32;
            let part = if size < 1 << 12 { size << 10 } else { 1 << 22 | (size >> 12) << 10 };
            out.word(if is_sub { 0xD100_0000 } else { 0x9100_0000 } | flags | part | ends);
        }
        Math::And | Math::Or | Math::Xor => {
            let code = math_code(math) & 0x6000_0000 | 0x9200_0000;
            out.word(code | bits(number as u64).expect("it fits") | ends);
        }
        Math::Shl => {
            out.word(0xD340_0000 | (number.wrapping_neg() as u32 & 63) << 16 | (63 - number as u32) << 10 | ends);
        }
        Math::Shr => out.word(0xD340_FC00 | (number as u32) << 16 | ends),
        Math::Sar => out.word(0x9340_FC00 | (number as u32) << 16 | ends),
        _ => unreachable!("{math:?} never has a number"),
    }
}

fn write_change(out: &mut Buffer, change: Change, to: u32, a: u32) {
    let ends = a << 5 | to;
    let code = match change {
        Change::Negate => 0xCB00_03E0 | a << 16 | to,
        Change::Not => 0xAA20_03E0 | a << 16 | to,
        Change::Absolute => {
            out.word(0xF100_001F | a << 5);
            // The opposite, unless it was positive or zero.
            0xDA80_5400 | a << 16 | ends
        }
        Change::LeadingZeros => 0xDAC0_1000 | ends,
        Change::BitCount => {
            // Only the unit for floats can count them: in each byte, and then all together.
            let spare = SPARE_FLOAT << 5 | SPARE_FLOAT;
            out.word(0x9E67_0000 | a << 5 | SPARE_FLOAT);
            out.word(0x0E20_5800 | spare);
            out.word(0x0E31_B800 | spare);
            0x1E26_0000 | SPARE_FLOAT << 5 | to
        }
        Change::NegateFloat => 0x1E61_4000 | ends,
        Change::AbsoluteFloat => 0x1E60_C000 | ends,
        Change::Root => 0x1E61_C000 | ends,
        Change::Nearest => 0x1E64_4000 | ends,
        Change::Floor => 0x1E65_4000 | ends,
        Change::IntToFloat => 0x9E62_0000 | ends,
        Change::FloatToInt => 0x9E78_0000 | ends,
    };
    out.word(code);
}

/// Compares, and returns the condition to ask for.
fn compare(out: &mut Buffer, test: Test, a: u32, b: u32, number: i64) -> u32 {
    use Cond::*;
    let is_float = (EqualFloats as u8..=NotLessEqualFloats as u8).contains(&(test.cond as u8));
    match test.sides {
        Sides::Both if is_float => out.word(0x1E60_2000 | b << 16 | a << 5),
        Sides::Both => out.word(0xEB00_0000 | b << 16 | a << 5 | ZERO),
        Sides::Number => with_number(out, Math::Sub, ZERO, a, number, FLAGS),
        Sides::Shifted => out.word(0xEB80_0000 | b << 16 | (number as u32) << 10 | a << 5 | ZERO),
        Sides::Bits => out.word(0xEA00_0000 | b << 16 | a << 5 | ZERO),
        Sides::BitsNumber => out.word(0xF200_0000 | bits(number as u64).expect("it fits") | a << 5 | ZERO),
        Sides::Flags => {}
    }
    match test.cond {
        Equal | EqualFloats | NotProductOverflow => 0,
        NotEqual | NotEqualFloats | ProductOverflow => 1,
        NotBelow => 2,
        Below => 3,
        LessFloats => 4,
        NotLessFloats => 5,
        Overflow => 6,
        NotOverflow => 7,
        Above | NotLessEqualFloats => 8,
        NotAbove | LessEqualFloats => 9,
        NotLess => 10,
        Less => 11,
        Greater => 12,
        NotGreater => 13,
    }
}

/// Reads or writes memory: at a register, plus an index that is shifted to the left, plus a
/// distance.
fn memory(out: &mut Buffer, size: Size, is_load: bool, value: u32, at: (u32, Option<u32>, u8), offset: i64) {
    let (base, index, shift) = at;
    let (code, scale) = match size {
        Size::Byte => (0x3800_0000, 0),
        Size::Half => (0xB800_0000, 2),
        Size::Word => (0xF800_0000, 3),
        Size::Float => (0xFC00_0000, 3),
    };
    let code = code | (is_load as u32) << 22 | value;
    if let Some(index) = index {
        debug_assert!(offset == 0, "there is no room for both");
        if shift == 0 || shift == scale {
            out.word(code | 0x0020_6800 | index << 16 | ((shift > 0) as u32) << 12 | base << 5);
        } else {
            out.word(0x8B00_0000 | index << 16 | (shift as u32) << 10 | base << 5 | FAR);
            out.word(code | 1 << 24 | FAR << 5);
        }
        return;
    }
    if offset >= 0 && offset >> scale < 1 << 12 && offset.trailing_zeros() >= scale as u32 {
        out.word(code | 1 << 24 | ((offset >> scale) as u32) << 10 | base << 5);
    } else if (-256..256).contains(&offset) {
        out.word(code | (offset as u32 & 0x1FF) << 12 | base << 5);
    } else {
        make_int(out, FAR, offset);
        out.word(code | 0x0020_6800 | FAR << 16 | base << 5);
    }
}

/// Moves the end of the stack by less than 16 megabytes.
fn move_stack(out: &mut Buffer, code: u32, distance: u32) {
    let ends = STACK << 5 | STACK;
    if distance >> 12 != 0 {
        out.word(code | 1 << 22 | (distance >> 12) << 10 | ends);
    }
    if distance & 0xFFF != 0 {
        out.word(code | (distance & 0xFFF) << 10 | ends);
    }
}

/// Saved registers go to the stack in pairs of the same kind.
fn pairs(saved: Set) -> Vec<(u32, Option<u32>)> {
    let mut result = vec![];
    for class in [Class::Int, Class::Float] {
        let all: Vec<u32> = each(saved & class.registers()).map(|register| register as u32).collect();
        result.extend(all.chunks(2).map(|pair| (pair[0], pair.get(1).copied())));
    }
    debug_assert!(saved & !<Arm as Machine>::SAVED == 0 && saved & bit(CONTEXT as Register) == 0);
    result
}

fn make(out: &mut Buffer, to: u32, constant: Constant) {
    match constant {
        Constant::Int(value) => make_int(out, to, value),
        Constant::Float(0) => out.word(0x2F00_E400 | to),
        Constant::Float(value) => match short_float(value) {
            Some(short) => out.word(0x1E60_1000 | short << 13 | to),
            None if out.reach == Reach::Far => {
                make_int(out, FAR, value as i64);
                out.word(0x9E67_0000 | FAR << 5 | to);
            }
            None => {
                out.refer_data(constant, TEST);
                out.word(0x5C00_0000 | to);
            }
        },
        Constant::Data(_) if out.reach == Reach::Far => {
            out.refer_data(constant, FAR_ADDRESS);
            out.word(0x1000_0000 | to);
            out.word(0xD280_0000 | FAR);
            out.word(0xF2A0_0000 | FAR);
            out.word(0x8B00_0000 | FAR << 16 | to << 5 | to);
        }
        Constant::Data(_) => {
            out.refer_data(constant, ADDRESS);
            out.word(0x1000_0000 | to);
        }
    }
}

fn parts(value: i64) -> [u32; 4] {
    [0, 16, 32, 48].map(|by| (value >> by) as u32 & 0xFFFF)
}

fn int_price(value: i64) -> u32 {
    let count = |empty: u32| parts(value).iter().filter(|&&part| part != empty).count().max(1) as u32;
    let price = count(0).min(count(0xFFFF));
    if price > 1 && bits(value as u64).is_some() { 1 } else { price }
}

fn make_int(out: &mut Buffer, to: u32, value: i64) {
    let parts = parts(value);
    let count = |empty: u32| parts.iter().filter(|&&part| part != empty).count();
    let is_negative = count(0xFFFF) < count(0);
    if count(0).min(count(0xFFFF)) > 1
        && let Some(bits) = bits(value as u64)
    {
        return out.word(0xB200_0000 | bits | ZERO << 5 | to);
    }
    let empty = if is_negative { 0xFFFF } else { 0 };
    let mut others = (0..).zip(parts).filter(|(_, part)| *part != empty);
    // The first one also fills all others.
    let (place, part) = others.next().unwrap_or((0, empty));
    let (code, part) = if is_negative { (0x9280_0000, part ^ 0xFFFF) } else { (0xD280_0000, part) };
    out.word(code | place << 21 | part << 5 | to);
    others.for_each(|(place, part)| out.word(0xF280_0000 | place << 21 | part << 5 | to));
}

/// A float whose digits and exponent fit into 8 bits.
fn short_float(value: u64) -> Option<u32> {
    let (sign, exponent, digits) = (value >> 63, (value >> 52 & 0x7FF) as i64 - 1023, value >> 48 & 15);
    let fits = value << 16 == 0 && (-3..=4).contains(&exponent);
    fits.then_some((sign as u32) << 7 | ((exponent + 3) as u32 ^ 4) << 4 | digits as u32)
}

/// How instructions write a number that repeats a pattern with one run of ones, turned around.
/// Everything else doesn't fit into them.
fn bits(value: u64) -> Option<u32> {
    if value == 0 || value == u64::MAX {
        return None;
    }
    let mut size = 64;
    while size > 2 {
        let half = size / 2;
        let mask = (1u64 << half) - 1;
        if value & mask != value >> half & mask {
            break;
        }
        size = half;
    }
    let mask = u64::MAX >> (64 - size);
    let pattern = value & mask;
    // Turned back, so that the ones start at the lowest place.
    let turned = |by: u32| if by == 0 { pattern } else { (pattern >> by | pattern << (size - by)) & mask };
    let start = if pattern & 1 == 0 {
        pattern.trailing_zeros()
    } else {
        // It goes around the end: the zeros end where the run starts.
        size - (pattern << (64 - size)).leading_ones()
    };
    let start = start % size;
    let run = turned(start);
    let ones = run.trailing_ones();
    if run != u64::MAX >> (64 - ones) {
        return None;
    }
    let turns = (size - start) % size;
    // The size is written as ones before the count.
    let count = !(2 * size - 1) & 63 | (ones - 1);
    Some(((size == 64) as u32) << 22 | turns << 16 | count << 10)
}

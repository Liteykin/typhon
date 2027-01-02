//! Whole numbers of any size, in one word each.
//!
//! A number from -2**62 to 2**62 - 1 is its own word. Any other is on the heap, and its word is the
//! address plus 2**62, which isn't a small number. So small numbers cost nothing extra, and one
//! comparison tells the two apart.
//!
//! Big numbers never change, and each one counts its owners. Every routine here borrows its
//! arguments, and its caller owns the result.

use crate::limbs::{self, trim};
use crate::{Context, exports, numbers};
use alloc::{string::String, vec, vec::Vec};
use core::cell::Cell;
use core::cmp::Ordering;
use typhon_abi::Failure;

/// The first number that isn't small.
const BIG: i64 = 1 << 62;
/// More limbs than this are a gigabyte, which can only be a mistake.
const MOST_LIMBS: usize = 1 << 27;
/// Python refuses to print more digits, because that takes too long.
pub const MOST_DIGITS: usize = 4300;

/// A number of any size.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Word(i64);

/// An int as it is in an object: the number itself, or a large one that belongs to the object.
#[derive(Clone, Copy)]
pub enum Whole {
    Plain(i64),
    Large(Word),
}

/// The start of a number on the heap. Its limbs come right after.
#[repr(C)]
struct Big {
    owners: Cell<usize>,
    /// The number of limbs, negative for a negative number.
    size: i32,
    /// The number of limbs that there is room for.
    room: u32,
}

const HEADER: usize = size_of::<Big>();

/// The sign and the size of a number, small or big.
struct Parts<'w> {
    negative: bool,
    limbs: &'w [u64],
}

impl Word {
    /// The number, if it is small.
    #[inline]
    pub fn small(self) -> Option<i64> {
        (-BIG..BIG).contains(&self.0).then_some(self.0)
    }

    /// The number on the heap, if it isn't small.
    #[inline(always)]
    fn big<'w>(self) -> Option<&'w Big> {
        // SAFETY: a word that isn't small belongs to a number that still has an owner.
        self.small().is_none().then(|| unsafe { &*((self.0 - BIG) as *const Big) })
    }

    /// `one` is where the limb of a small number is stored.
    fn parts<'w>(&'w self, one: &'w mut u64) -> Parts<'w> {
        let Some(big) = self.big() else {
            *one = self.0.unsigned_abs();
            return Parts { negative: self.0 < 0, limbs: trim(core::slice::from_ref(one)) };
        };
        // SAFETY: the limbs come after the start.
        let limbs = unsafe {
            core::slice::from_raw_parts((self.0 - BIG + HEADER as i64) as *const u64, big.size.unsigned_abs() as usize)
        };
        Parts { negative: big.size < 0, limbs }
    }

    /// The number at this address, in the form that objects have. See `large.rs`.
    ///
    /// # Safety
    /// There must be a big number with an owner.
    pub unsafe fn at_address(address: i64) -> Word {
        Word((address & !(u64::MAX << 48) as i64) + BIG)
    }

    /// The inverse, for a number that isn't small.
    pub fn address(self) -> i64 {
        i64::MIN | (self.0 - BIG)
    }

    /// Adds an owner.
    pub fn keep(self) -> Word {
        if let Some(big) = self.big() {
            big.owners.update(|owners| owners + 1);
        }
        self
    }

    /// Removes an owner. Without another one, the number is freed.
    fn drop(self, cx: &mut Context) {
        let Some(big) = self.big() else { return };
        big.owners.update(|owners| owners - 1);
        if big.owners.get() == 0 {
            let size = HEADER + 8 * big.room as usize;
            // SAFETY: `Draft::new` got this much memory, and it isn't used any more.
            unsafe { cx.heap.give_back((self.0 - BIG) as *mut u8, size) };
        }
    }

    fn new(cx: &mut Context, value: i128) -> Word {
        if (-(BIG as i128)..BIG as i128).contains(&value) {
            return Word(value as i64);
        }
        let mut draft = Draft::new(cx, 2);
        let size = value.unsigned_abs();
        draft.limbs().copy_from_slice(&[size as u64, (size >> 64) as u64]);
        draft.finish(cx, value < 0)
    }
}

/// A number on the heap that isn't complete yet.
struct Draft(*mut Big);

impl Draft {
    fn new(cx: &mut Context, room: usize) -> Draft {
        let big = cx.heap.get(HEADER + 8 * room).cast::<Big>();
        // SAFETY: there is room for the header and the limbs.
        unsafe {
            big.write(Big { owners: Cell::new(1), size: 0, room: room as u32 });
            // Pieces of memory are multiples of 16 bytes, and most numbers are short.
            let limbs = big.add(1).cast::<[u64; 2]>();
            match room {
                // The memory after the header isn't a part of this piece.
                0 => {}
                1..=2 => limbs.write([0; 2]),
                3..=4 => limbs.cast::<[u64; 4]>().write([0; 4]),
                _ => limbs.cast::<u64>().write_bytes(0, room),
            }
        }
        Draft(big)
    }

    fn limbs(&mut self) -> &mut [u64] {
        // SAFETY: the limbs were cleared in `new`, and only this draft refers to them.
        unsafe { core::slice::from_raw_parts_mut(self.0.add(1).cast(), (*self.0).room as usize) }
    }

    fn finish(mut self, cx: &mut Context, negative: bool) -> Word {
        let limbs = trim(self.limbs());
        let small = match limbs {
            [] => Some(0),
            [one] if *one < BIG as u64 => Some(if negative { -(*one as i64) } else { *one as i64 }),
            [one] if *one == BIG as u64 && negative => Some(-BIG),
            _ => None,
        };
        let size = limbs.len() as i32;
        // SAFETY: only this draft refers to the number. Its address is far below 2**62.
        unsafe { (*self.0).size = if negative { -size } else { size } };
        let word = Word(self.0 as i64 + BIG);
        let Some(small) = small else { return word };
        word.drop(cx);
        Word(small)
    }
}

fn sum(cx: &mut Context, a: Word, b: Word, minus: bool) -> Word {
    if let (Some(a), Some(b)) = (a.small(), b.small()) {
        return Word::new(cx, if minus { a as i128 - b as i128 } else { a as i128 + b as i128 });
    }
    let (mut one, mut other) = (0, 0);
    let (a, b) = (a.parts(&mut one), b.parts(&mut other));
    let b_negative = b.negative != minus;
    let mut out = Draft::new(cx, a.limbs.len().max(b.limbs.len()) + 1);
    if a.negative == b_negative {
        let size = a.limbs.len().max(b.limbs.len()) + 1;
        limbs::add(&mut out.limbs()[..size], a.limbs, b.limbs);
        return out.finish(cx, a.negative);
    }
    let (from, by, negative) = match limbs::compare(a.limbs, b.limbs) {
        Ordering::Less => (b.limbs, a.limbs, b_negative),
        _ => (a.limbs, b.limbs, a.negative),
    };
    limbs::subtract(&mut out.limbs()[..from.len()], from, by);
    out.finish(cx, negative)
}

pub fn add(cx: &mut Context, a: Word, b: Word) -> Word {
    sum(cx, a, b, false)
}

pub fn subtract(cx: &mut Context, a: Word, b: Word) -> Word {
    sum(cx, a, b, true)
}

pub fn multiply(cx: &mut Context, a: Word, b: Word) -> Word {
    if let (Some(a), Some(b)) = (a.small(), b.small()) {
        return Word::new(cx, a as i128 * b as i128);
    }
    let (mut one, mut other) = (0, 0);
    let (a, b) = (a.parts(&mut one), b.parts(&mut other));
    let mut out = Draft::new(cx, a.limbs.len() + b.limbs.len());
    limbs::multiply(out.limbs(), a.limbs, b.limbs);
    out.finish(cx, a.negative != b.negative)
}

/// The quotient, rounded down, or the remainder that goes with it.
fn divide(cx: &mut Context, a: Word, b: Word, wants_rest: bool) -> Word {
    if b == Word(0) {
        return Word(cx.fail(Failure::DivideByZero));
    }
    if let (Some(a), Some(b)) = (a.small(), b.small()) {
        let (quotient, rest) = (a / b, a % b);
        let down = rest != 0 && (rest < 0) != (b < 0);
        let value = if wants_rest { rest + if down { b } else { 0 } } else { quotient - down as i64 };
        return Word::new(cx, value as i128);
    }
    let (mut one, mut other) = (0, 0);
    let (a, b) = (a.parts(&mut one), b.parts(&mut other));
    let mut rest = vec![];
    let mut quotient = Draft::new(cx, (a.limbs.len() + 1).saturating_sub(b.limbs.len()) + 1);
    let size = quotient.limbs().len() - 1;
    limbs::divide(&mut quotient.limbs()[..size], &mut rest, a.limbs, b.limbs);
    let down = !rest.is_empty() && a.negative != b.negative;
    if !wants_rest {
        if down {
            limbs::increase(quotient.limbs());
        }
        return quotient.finish(cx, a.negative != b.negative);
    }
    quotient.finish(cx, false).drop(cx);
    let mut out = Draft::new(cx, b.limbs.len());
    match down {
        true => limbs::subtract(out.limbs(), b.limbs, &rest),
        false => out.limbs()[..rest.len()].copy_from_slice(&rest),
    }
    out.finish(cx, b.negative)
}

pub fn floor_divide(cx: &mut Context, a: Word, b: Word) -> Word {
    divide(cx, a, b, false)
}

pub fn remainder(cx: &mut Context, a: Word, b: Word) -> Word {
    divide(cx, a, b, true)
}

pub fn absolute(cx: &mut Context, a: Word) -> Word {
    if compare(cx, a, Word(0)) < 0 { sum(cx, Word(0), a, true) } else { a.keep() }
}

/// The number of binary digits, without the sign.
pub fn bit_length(_: &mut Context, a: Word) -> i64 {
    let mut one = 0;
    let limbs = a.parts(&mut one).limbs;
    limbs.last().map_or(0, |last| limbs.len() as i64 * 64 - i64::from(last.leading_zeros()))
}

pub fn bit_count(_: &mut Context, a: Word) -> i64 {
    a.parts(&mut 0).limbs.iter().map(|limb| i64::from(limb.count_ones())).sum()
}

/// A number as an endless row of bits, as Python defines `&`, `|` and `^`. For a negative number,
/// all bits are flipped and then one is added.
struct Bits<'w> {
    parts: Parts<'w>,
    carry: bool,
}

impl Bits<'_> {
    fn limb(&mut self, index: usize) -> u64 {
        let limb = self.parts.limbs.get(index).copied().unwrap_or(0);
        if !self.parts.negative {
            return limb;
        }
        let (limb, carry) = (!limb).overflowing_add(self.carry as u64);
        self.carry = carry;
        limb
    }
}

#[inline]
fn bitwise(cx: &mut Context, a: Word, b: Word, op: impl Fn(u64, u64) -> u64) -> Word {
    if let (Some(a), Some(b)) = (a.small(), b.small()) {
        return Word(op(a as u64, b as u64) as i64);
    }
    let (mut one, mut other) = (0, 0);
    let mut a = Bits { parts: a.parts(&mut one), carry: true };
    let mut b = Bits { parts: b.parts(&mut other), carry: true };
    let mut out = Draft::new(cx, a.parts.limbs.len().max(b.parts.limbs.len()) + 1);
    let negative = op(a.parts.negative as u64, b.parts.negative as u64) == 1;
    let mut carry = true;
    for (index, limb) in out.limbs().iter_mut().enumerate() {
        *limb = op(a.limb(index), b.limb(index));
        if negative {
            (*limb, carry) = (!*limb).overflowing_add(carry as u64);
        }
    }
    out.finish(cx, negative)
}

pub fn and(cx: &mut Context, a: Word, b: Word) -> Word {
    bitwise(cx, a, b, |a, b| a & b)
}

pub fn or(cx: &mut Context, a: Word, b: Word) -> Word {
    bitwise(cx, a, b, |a, b| a | b)
}

pub fn xor(cx: &mut Context, a: Word, b: Word) -> Word {
    bitwise(cx, a, b, |a, b| a ^ b)
}

fn is_negative(word: Word) -> bool {
    word.parts(&mut 0).negative
}

pub fn shift_left(cx: &mut Context, a: Word, places: Word) -> Word {
    if is_negative(places) {
        return Word(cx.fail(Failure::NegativeShift));
    }
    if a == Word(0) {
        return a;
    }
    let mut one = 0;
    let a = a.parts(&mut one);
    let places = places.small().map_or(usize::MAX, |places| places as usize);
    let size = a.limbs.len() + places / 64 + 1;
    if size > MOST_LIMBS {
        return Word(cx.fail(Failure::TooLarge));
    }
    let mut out = Draft::new(cx, size);
    limbs::shift_left(out.limbs(), a.limbs, places);
    out.finish(cx, a.negative)
}

pub fn shift_right(cx: &mut Context, a: Word, places: Word) -> Word {
    if is_negative(places) {
        return Word(cx.fail(Failure::NegativeShift));
    }
    let places = places.small().unwrap_or(i64::MAX);
    if let Some(a) = a.small() {
        return Word(a >> places.min(63));
    }
    let mut one = 0;
    let a = a.parts(&mut one);
    let size = a.limbs.len().saturating_sub(places as usize / 64);
    let mut out = Draft::new(cx, size + 1);
    limbs::shift_right(&mut out.limbs()[..size], a.limbs, places as usize);
    if a.negative && limbs::has_bits_below(a.limbs, places as usize) {
        // The result is rounded down, so further away from zero.
        limbs::increase(out.limbs());
    }
    out.finish(cx, a.negative)
}

pub fn power(cx: &mut Context, base: Word, exponent: Word) -> Word {
    if is_negative(exponent) {
        let failure = if base == Word(0) { Failure::ZeroToNegativePower } else { Failure::FractionResult };
        return Word(cx.fail(failure));
    }
    let is_odd = exports::WordAnd(cx, exponent, Word(1)) == Word(1);
    // The powers of these numbers never grow, so the exponent can be anything.
    match base.small() {
        _ if exponent == Word(0) => return Word(1),
        Some(0 | 1) => return base,
        Some(-1) => return Word(if is_odd { -1 } else { 1 }),
        _ => {}
    }
    let times = exponent.small().unwrap_or(i64::MAX) as usize;
    let mut one = 0;
    let parts = base.parts(&mut one);
    let bits = limbs::bits(parts.limbs);
    if (bits - 1).saturating_mul(times) / 64 > MOST_LIMBS {
        return Word(cx.fail(Failure::TooLarge));
    }
    if !limbs::has_bits_below(parts.limbs, bits - 1) {
        // A power of two only moves its single bit.
        let size = exports::WordShl(cx, Word(1), Word(((bits - 1) * times) as i64));
        return if parts.negative && is_odd { negated(cx, size) } else { size };
    }
    let mut result = Word(1);
    for bit in (0..=times.ilog2()).rev() {
        let square = exports::WordMul(cx, result, result);
        result.drop(cx);
        result = square;
        if times >> bit & 1 == 1 {
            let product = exports::WordMul(cx, result, base);
            result.drop(cx);
            result = product;
        }
    }
    result
}

/// `-a`. This takes over `a`.
fn negated(cx: &mut Context, a: Word) -> Word {
    let result = sum(cx, Word(0), a, true);
    a.drop(cx);
    result
}

fn order(a: &Parts, b: &Parts) -> Ordering {
    match (a.negative, b.negative) {
        (false, true) => Ordering::Greater,
        (true, false) => Ordering::Less,
        (false, false) => limbs::compare(a.limbs, b.limbs),
        (true, true) => limbs::compare(b.limbs, a.limbs),
    }
}

/// Negative, zero or positive, just like `a - b`.
pub fn compare(_: &mut Context, a: Word, b: Word) -> i64 {
    order(&a.parts(&mut 0), &b.parts(&mut 0)) as i64
}

/// -1, 0 or 1, or 2 if `b` is NaN.
pub fn compare_float(cx: &mut Context, a: Word, b: f64) -> i64 {
    if let Some(a) = a.small() {
        return numbers::compare_mixed(cx, a, b);
    }
    if !b.is_finite() {
        return if b.is_nan() { 2 } else { -b.signum() as i64 };
    }
    // A float that is as far from zero as a big number is always whole.
    let limbs = whole_limbs(b);
    order(&a.parts(&mut 0), &Parts { negative: b < 0.0, limbs: trim(&limbs) }) as i64
}

/// The absolute value of a finite float, rounded toward zero.
fn whole_limbs(value: f64) -> Vec<u64> {
    let (exponent, fraction) = (value.to_bits() >> 52 & 0x7FF, value.to_bits() << 12 >> 12);
    let places = exponent as i32 - 1075;
    if places <= 0 {
        return vec![value.abs() as u64];
    }
    let mut limbs = vec![0; places as usize / 64 + 2];
    limbs::shift_left(&mut limbs, &[fraction | 1 << 52], places as usize);
    limbs
}

impl Whole {
    fn parts<'w>(&'w self, one: &'w mut u64) -> Parts<'w> {
        match self {
            Whole::Plain(value) => {
                *one = value.unsigned_abs();
                Parts { negative: *value < 0, limbs: trim(core::slice::from_ref(one)) }
            }
            Whole::Large(word) => word.parts(one),
        }
    }

    pub fn order(self, other: Whole) -> Ordering {
        if let (Whole::Plain(a), Whole::Plain(b)) = (self, other) {
            return a.cmp(&b);
        }
        order(&self.parts(&mut 0), &other.parts(&mut 0))
    }

    /// Returns `None` if the other one is NaN.
    pub fn order_of_float(self, cx: &mut Context, other: f64) -> Option<Ordering> {
        let order = match self {
            Whole::Plain(value) => numbers::compare_whole(value, other),
            Whole::Large(word) => exports::WordCompareFloat(cx, word, other),
        };
        (order != 2).then(|| order.cmp(&0))
    }

    /// The nearest float, which can be infinite.
    pub fn nearest(self) -> f64 {
        self.parts(&mut 0).nearest()
    }

    /// See [`hash`].
    pub fn hash(self, small: impl Fn(i64) -> i64) -> i64 {
        match self {
            Whole::Plain(value) => small(value),
            Whole::Large(word) => hash(word, small),
        }
    }

    /// Its digits, or `None` if there are more than Python writes.
    pub fn digits(self, most: usize) -> Option<String> {
        self.parts(&mut 0).digits(most)
    }
}

impl Parts<'_> {
    fn nearest(&self) -> f64 {
        let size = match self.limbs {
            [] => 0.0,
            [one] => *one as f64,
            limbs => {
                let (top, more, below) = highest(limbs);
                rounded(top, more, below as i64)
            }
        };
        if self.negative { -size } else { size }
    }

    fn digits(&self, most: usize) -> Option<String> {
        // Every digit takes more than three bits.
        let can_fit = self.limbs.len() * 64 < most.saturating_mul(4);
        let digits = if can_fit { limbs::decimal(self.limbs) } else { String::new() };
        let is_short = !digits.is_empty() && digits.len() <= most;
        is_short.then(|| if self.negative { String::from("-") + &digits } else { digits })
    }
}

/// `top * 2**exponent`, rounded once. The highest bit of `top` is set, and `more` says
/// that the exact number lies a little above.
fn rounded(top: u64, more: bool, exponent: i64) -> f64 {
    // Very small floats have fewer than 53 digits.
    let digits = (exponent + 63 + 1022 + 53).clamp(0, 53) as u32;
    let dropped = 64 - digits;
    let kept = top.checked_shr(dropped).unwrap_or(0);
    let (half, below) = (1 << (dropped - 1), top & ((1 << (dropped - 1)) - 1));
    let up = top & half != 0 && (below != 0 || more || kept & 1 == 1);
    let power = exponent + dropped as i64;
    let scale = match power {
        972.. => f64::INFINITY,
        -1022.. => f64::from_bits((power + 1023) as u64 * (1 << 52)),
        -1074.. => f64::from_bits(1 << (power + 1074)),
        _ => 0.0,
    };
    (kept + up as u64) as f64 * scale
}

/// The highest 64 bits of a number that has as many, and whether there are more below.
fn highest(limbs: &[u64]) -> (u64, bool, usize) {
    let below = limbs::bits(limbs) - 64;
    let mut top = [0];
    limbs::shift_right(&mut top, limbs, below);
    (top[0], limbs::has_bits_below(limbs, below), below)
}

pub fn to_float(cx: &mut Context, a: Word) -> f64 {
    if let Some(a) = a.small() {
        return a as f64;
    }
    let value = a.parts(&mut 0).nearest();
    if value.is_infinite() { cx.fail(Failure::TooLargeForFloat) } else { value }
}

/// `a / b`, rounded once from the exact result. `b` isn't 0.
pub fn ratio(cx: &mut Context, a: Word, b: Word) -> f64 {
    if let (Some(a), Some(b)) = (a.small(), b.small()) {
        return numbers::ratio(cx, a, b);
    }
    let (mut one, mut other) = (0, 0);
    let (a, b) = (a.parts(&mut one), b.parts(&mut other));
    let negative = a.negative != b.negative;
    if a.limbs.is_empty() {
        return if negative || b.negative { -0.0 } else { 0.0 };
    }
    // Moves one side, so that the quotient has 65 or 66 bits.
    let places = 65 + limbs::bits(b.limbs) as i64 - limbs::bits(a.limbs) as i64;
    let moved = |limbs: &[u64], places: i64| {
        let places = places.max(0) as usize;
        let mut out = vec![0; limbs.len() + places / 64 + 1];
        limbs::shift_left(&mut out, limbs, places);
        out
    };
    let (top, bottom) = (moved(a.limbs, places), moved(b.limbs, -places));
    let (top, bottom) = (trim(&top), trim(&bottom));
    let (mut quotient, mut rest) = (vec![0; top.len() + 1 - bottom.len()], vec![]);
    limbs::divide(&mut quotient, &mut rest, top, bottom);
    let (top, more, below) = highest(trim(&quotient));
    let size = rounded(top, more || !rest.is_empty(), below as i64 - places);
    if size.is_infinite() {
        return cx.fail(Failure::RatioTooLarge);
    }
    if negative { -size } else { size }
}

/// `int(x)`
pub fn truncate(cx: &mut Context, value: f64) -> Word {
    if !value.is_finite() {
        return Word(cx.fail(if value.is_nan() { Failure::NanToInt } else { Failure::InfinityToInt }));
    }
    if value.abs() < BIG as f64 {
        return Word(value as i64);
    }
    let limbs = whole_limbs(value);
    let mut out = Draft::new(cx, limbs.len());
    out.limbs().copy_from_slice(&limbs);
    out.finish(cx, value < 0.0)
}

/// How many times `range(low, high, step)` runs.
pub fn range_length(cx: &mut Context, low: Word, high: Word, step: Word) -> Word {
    let (from, to) = if is_negative(step) { (high, low) } else { (low, high) };
    if compare(cx, from, to) >= 0 {
        return Word(0);
    }
    // Rounding up is rounding down with both signs flipped.
    let distance = subtract(cx, from, to);
    let size = absolute(cx, step);
    let rounds = floor_divide(cx, distance, size);
    distance.drop(cx);
    size.drop(cx);
    negated(cx, rounds)
}

pub fn print(cx: &mut Context, value: Word, tail: u64) {
    if let Some(value) = value.small() {
        return exports::PrintInt(cx, value, tail);
    }
    let Some(digits) = value.parts(&mut 0).digits(cx.most_digits()) else { return cx.fail_digits() };
    cx.print_bytes(digits.as_bytes());
    cx.print_bytes(&tail.to_le_bytes()[..(tail >> 56) as usize]);
}

/// A number that is written out in the code.
pub fn parse(cx: &mut Context, text: &[u8]) -> Word {
    let (digits, base) = match text {
        [b'0', b'x' | b'X', digits @ ..] => (digits, 16),
        [b'0', b'o' | b'O', digits @ ..] => (digits, 8),
        [b'0', b'b' | b'B', digits @ ..] => (digits, 2),
        digits => (digits, 10),
    };
    from_limbs(cx, &limbs::parse(digits, base), false)
}

pub fn from_limbs(cx: &mut Context, limbs: &[u64], negative: bool) -> Word {
    let mut out = Draft::new(cx, limbs.len());
    out.limbs().copy_from_slice(limbs);
    out.finish(cx, negative)
}

/// The size of a number, and whether it is below zero.
pub fn parts<'w>(value: &'w Word, one: &'w mut u64) -> (&'w [u64], bool) {
    let parts = value.parts(one);
    (parts.limbs, parts.negative)
}

pub fn pair(cx: &mut Context, high: i64, low: i64) -> Word {
    Word::new(cx, (high as i128) << 64 | low as u64 as i128)
}

pub fn new(cx: &mut Context, value: i64) -> Word {
    Word::new(cx, value as i128)
}

/// The plain number, which is known to fit. The word is gone.
pub fn into(cx: &mut Context, value: Word) -> i64 {
    fits(value).inspect(|_| value.drop(cx)).expect("the compiler proved that it fits")
}

/// The number itself, if it fits in 64 bits.
pub fn fits(value: Word) -> Option<i64> {
    if value.small().is_some() {
        return Some(value.0);
    }
    let mut one = 0;
    let parts = value.parts(&mut one);
    let [size] = *parts.limbs else { return None };
    if parts.negative { 0i64.checked_sub_unsigned(size) } else { i64::try_from(size).ok() }
}

pub fn keep(_: &mut Context, value: Word) {
    value.keep();
}

pub fn drop(cx: &mut Context, value: Word) {
    value.drop(cx);
}

/// Python's hash of a number. `small` is what those have that fit in 64 bits.
pub fn hash(value: Word, small: impl Fn(i64) -> i64) -> i64 {
    if let Some(number) = fits(value) {
        return small(number);
    }
    const PRIME: u128 = (1 << 61) - 1;
    let mut one = 0;
    let Parts { negative, limbs } = value.parts(&mut one);
    let rest = limbs.iter().rev().fold(0, |rest, &limb| ((rest << 64) + limb as u128) % PRIME) as i64;
    match (negative, rest) {
        (true, 1) => -2,
        (true, rest) => -rest,
        (false, rest) => rest,
    }
}

pub fn bits(_: &mut Context, value: i64) -> i64 {
    64 - value.unsigned_abs().leading_zeros() as i64
}

pub fn bits_of_word(_: &mut Context, value: Word) -> i64 {
    limbs::bits(value.parts(&mut 0).limbs) as i64
}

/// What a function returned. The lowest number means that the real result is in the
/// context, unless there is nothing.
pub fn answer(cx: &mut Context, value: i64) -> Word {
    if value == i64::MIN && core::mem::take(&mut cx.has_result) { cx.result } else { new(cx, value) }
}

/// The number itself, for a place that only has 64 bits. Otherwise the program stops with
/// the failure of this number.
pub fn fit(cx: &mut Context, value: Word, failure: usize) -> i64 {
    match fits(value) {
        Some(value) => value,
        None => cx.fail(Failure::ALL[failure]),
    }
}

pub fn clamp(_: &mut Context, value: Word) -> i64 {
    let (mut own, end) = (0, i64::MAX);
    fits(value).unwrap_or_else(|| if parts(&value, &mut own).1 { -end } else { end })
}

/// The other side of [`answer`]. The word is gone. While objects have large numbers, the caller
/// has to go on in its wide version, so then the result is always in the context.
pub fn give(cx: &mut Context, value: Word) -> i64 {
    match fits(value) {
        Some(plain) if plain > i64::MIN && cx.large == 0 => {
            value.drop(cx);
            plain
        }
        _ => {
            (cx.result, cx.has_result) = (value, true);
            i64::MIN
        }
    }
}

/// The value of a module variable. The lowest number means that the real one is in the
/// context.
pub fn load(cx: &mut Context, index: usize, value: i64) -> Word {
    if value == i64::MIN { cx.larges().globals[index].keep() } else { new(cx, value) }
}

/// What to write into a module variable. If that is the lowest number, the real one is
/// in the context.
pub fn store(cx: &mut Context, index: usize, value: Word) -> i64 {
    if let Some(plain) = fits(value).filter(|&plain| plain > i64::MIN) {
        if let Some(old) = cx.larges.as_mut().and_then(|larges| larges.globals.get_mut(index)) {
            core::mem::replace(old, Word::ZERO).drop(cx);
        }
        return plain;
    }
    let globals = &mut cx.larges().globals;
    globals.resize(globals.len().max(index + 1), Word::ZERO);
    core::mem::replace(&mut globals[index], value.keep()).drop(cx);
    i64::MIN
}

impl Word {
    pub const ZERO: Word = Word(0);
}

#[cfg(test)]
mod tests {
    use super::{Context, Word, load, store};

    #[test]
    fn overwriting_a_module_variable_releases_its_large_number() {
        let cx = &mut Context::new();
        let large = Word::new(cx, 1 << 90);
        let value = store(cx, 3, large);
        large.drop(cx);
        let saved = load(cx, 3, value);
        assert_eq!(store(cx, 3, Word::ZERO), 0);
        assert_eq!(saved.big().unwrap().owners.get(), 1);
        saved.drop(cx);
        assert_eq!(cx.heap.used(), 0);
    }
}

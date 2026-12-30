//! Arithmetic on whole numbers of any size, without a sign.
//!
//! A number is a list of 64-bit limbs, the lowest first. The highest one isn't zero, so zero is the
//! empty list.

use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::cmp::Ordering;

/// From this many limbs on, three smaller multiplications are faster than four.
const KARATSUBA: usize = 32;
/// The largest power of ten in a limb.
const TEN: u64 = 10u64.pow(TEN_DIGITS as u32);
const TEN_DIGITS: usize = 19;

/// Removes the zeros at the high end.
pub fn trim(number: &[u64]) -> &[u64] {
    &number[..number.iter().rposition(|&limb| limb != 0).map_or(0, |last| last + 1)]
}

pub fn compare(a: &[u64], b: &[u64]) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
}

pub fn bits(a: &[u64]) -> usize {
    a.last().map_or(0, |last| 64 * a.len() - last.leading_zeros() as usize)
}

/// One step of a sum or a difference: two limbs and the carry give a limb and a carry.
type Step = fn(u64, u64, bool) -> (u64, bool);

/// Eight steps, so that the carry can stay in the processor's flag in between.
#[inline(always)]
fn eight(out: &mut [u64; 8], a: [u64; 8], b: &[u64; 8], mut carry: bool, step: Step) -> bool {
    (out[0], carry) = step(a[0], b[0], carry);
    (out[1], carry) = step(a[1], b[1], carry);
    (out[2], carry) = step(a[2], b[2], carry);
    (out[3], carry) = step(a[3], b[3], carry);
    (out[4], carry) = step(a[4], b[4], carry);
    (out[5], carry) = step(a[5], b[5], carry);
    (out[6], carry) = step(a[6], b[6], carry);
    (out[7], carry) = step(a[7], b[7], carry);
    carry
}

/// Applies `step` to each limb of `a` and `b`, which must not be longer than `a`.
#[inline(always)]
fn chain(out: &mut [u64], a: &[u64], b: &[u64], step: Step) -> bool {
    let (a, a_high) = a.split_at(b.len());
    let (out, out_high) = out.split_at_mut(b.len());
    let ((out, out_rest), (a, a_rest), (b, b_rest)) = (out.as_chunks_mut(), a.as_chunks(), b.as_chunks());
    let mut carry = false;
    for ((out, a), b) in out.iter_mut().zip(a).zip(b) {
        carry = eight(out, *a, b, carry, step);
    }
    for ((out, &a), &b) in out_rest.iter_mut().zip(a_rest).zip(b_rest) {
        (*out, carry) = step(a, b, carry);
    }
    for (out, &a) in out_high.iter_mut().zip(a_high) {
        (*out, carry) = step(a, 0, carry);
    }
    carry
}

/// The same for `out` and `b`, which must not be longer than `out`.
#[inline(always)]
fn chain_to(out: &mut [u64], b: &[u64], step: Step) -> bool {
    let (low, high) = out.split_at_mut(b.len());
    let ((low, rest), (b, b_rest)) = (low.as_chunks_mut(), b.as_chunks());
    let mut carry = false;
    for (out, b) in low.iter_mut().zip(b) {
        carry = eight(out, *out, b, carry, step);
    }
    for (out, &b) in rest.iter_mut().zip(b_rest) {
        (*out, carry) = step(*out, b, carry);
    }
    for out in high {
        if !carry {
            break;
        }
        (*out, carry) = step(*out, 0, carry);
    }
    carry
}

/// `out += b`. Returns the carry that is left.
fn add_to(out: &mut [u64], b: &[u64]) -> bool {
    chain_to(out, b, u64::carrying_add)
}

/// `out -= b`, where `b` must not be larger.
fn subtract_from(out: &mut [u64], b: &[u64]) -> bool {
    chain_to(out, b, u64::borrowing_sub)
}

/// `a + b`. `out` has room for one limb more than the longer one.
pub fn add(out: &mut [u64], a: &[u64], b: &[u64]) {
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let (sum, last) = out.split_at_mut(a.len());
    last[0] = chain(sum, a, b, u64::carrying_add) as u64;
}

/// `out += 1`, which must fit.
pub fn increase(out: &mut [u64]) {
    let carry = add_to(out, &[1]);
    debug_assert!(!carry);
}

/// `a - b`, where `a` is at least `b`. `out` is as long as `a`.
pub fn subtract(out: &mut [u64], a: &[u64], b: &[u64]) {
    let borrow = chain(out, a, b, u64::borrowing_sub);
    debug_assert!(!borrow);
}

/// `a * b`. `out` is exactly as long as both together.
pub fn multiply(out: &mut [u64], a: &[u64], b: &[u64]) {
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    out.fill(0);
    if b.len() < KARATSUBA {
        return add_product(out, a, b);
    }
    if a.len() == b.len() {
        let mut scratch = vec![0; 4 * a.len() + 64 * 8];
        return karatsuba(out, a, b, &mut scratch);
    }
    // Cuts the longer one into pieces of the length of the shorter one.
    let mut part = vec![0; 2 * b.len()];
    for (index, piece) in a.chunks(b.len()).enumerate() {
        let part = &mut part[..piece.len() + b.len()];
        multiply(part, piece, b);
        add_to(&mut out[index * b.len()..], trim(part));
    }
}

/// `out += a * b`, one limb of `b` after the other.
fn add_product(out: &mut [u64], a: &[u64], b: &[u64]) {
    for (index, &by) in b.iter().enumerate() {
        let (low, high) = out[index..].split_at_mut(a.len());
        let ((low, low_rest), (a, a_rest)) = (low.as_chunks_mut::<8>(), a.as_chunks::<8>());
        // Two chains next to each other: one makes the product from the halves that belong
        // together, and the other one adds it.
        let (mut above, mut carry) = (0, false);
        for (out, a) in low.iter_mut().zip(a) {
            let (mut lows, mut highs) = ([0; 8], [above; 8]);
            for i in 0..7 {
                (lows[i], highs[i + 1]) = a[i].carrying_mul(by, 0);
            }
            (lows[7], above) = a[7].carrying_mul(by, 0);
            let mut product = [0; 8];
            above += eight(&mut product, lows, &highs, false, u64::carrying_add) as u64;
            carry = eight(out, *out, &product, carry, u64::carrying_add);
        }
        // Even the largest product leaves room for this.
        above += carry as u64;
        for (out, &a) in low_rest.iter_mut().zip(a_rest) {
            (*out, above) = a.carrying_mul_add(by, *out, above);
        }
        add_to(high, &[above]);
    }
}

/// Karatsuba, 1962: with `a = a1 * X + a0` and the same for `b`, the middle of the product is `a1 *
/// b1 + a0 * b0 - (a1 - a0) * (b1 - b0)`, and the first two products are needed anyway.
fn karatsuba(out: &mut [u64], a: &[u64], b: &[u64], scratch: &mut [u64]) {
    let size = a.len();
    if size < KARATSUBA {
        out.fill(0);
        return add_product(out, a, b);
    }
    let low = size.div_ceil(2);
    let ((a0, a1), (b0, b1)) = (a.split_at(low), b.split_at(low));
    let (middle, scratch) = scratch.split_at_mut(2 * low + 1);
    let a_flipped = distance(&mut out[..low], a0, a1);
    let b_flipped = distance(&mut out[low..2 * low], b0, b1);
    let (product, rest) = middle.split_at_mut(2 * low);
    karatsuba(product, &out[..low], &out[low..2 * low], scratch);
    rest[0] = 0;
    let (out0, out1) = out.split_at_mut(2 * low);
    karatsuba(out0, a0, b0, scratch);
    karatsuba(out1, a1, b1, scratch);
    // The sum of both products, minus or plus the product of the differences.
    let sum = &mut scratch[..2 * low + 1];
    sum[..2 * low].copy_from_slice(out0);
    sum[2 * low] = 0;
    add_to(sum, out1);
    if a_flipped == b_flipped {
        subtract_from(sum, trim(middle));
    } else {
        add_to(sum, trim(middle));
    }
    add_to(&mut out[low..], trim(sum));
}

/// `|low - high|`, and whether `high` was larger. `high` can be a limb shorter.
fn distance(out: &mut [u64], low: &[u64], high: &[u64]) -> bool {
    let flipped = compare(trim(low), trim(high)) == Ordering::Less;
    let (from, by) = if flipped { (trim(high), trim(low)) } else { (trim(low), trim(high)) };
    out.fill(0);
    out[..from.len()].copy_from_slice(from);
    subtract_from(out, by);
    flipped
}

/// Divides by the same limb many times without a division instruction (Möller and Granlund, 2011).
/// The highest bit of the divisor must be set.
#[derive(Clone, Copy)]
struct Divisor {
    by: u64,
    inverse: u64,
}

impl Divisor {
    fn new(by: u64) -> Divisor {
        debug_assert!(by >> 63 == 1);
        Divisor { by, inverse: (u128::MAX / by as u128) as u64 }
    }

    /// `(high * 2**64 + low) / by`, and the remainder. `high` must be below `by`.
    #[inline]
    fn divide(self, high: u64, low: u64) -> (u64, u64) {
        let guess = self.inverse as u128 * high as u128 + ((high as u128) << 64 | low as u128);
        let (mut quotient, check) = (((guess >> 64) as u64).wrapping_add(1), guess as u64);
        let mut rest = low.wrapping_sub(quotient.wrapping_mul(self.by));
        if rest > check {
            quotient = quotient.wrapping_sub(1);
            rest = rest.wrapping_add(self.by);
        }
        if rest >= self.by {
            return (quotient.wrapping_add(1), rest - self.by);
        }
        (quotient, rest)
    }
}

/// Divides `number` by a limb in place, and returns the remainder.
fn divide_by_limb(number: &mut [u64], by: u64) -> u64 {
    let shift = by.leading_zeros();
    let divisor = Divisor::new(by << shift);
    // Both sides are shifted, so that the highest bit of the divisor is set.
    let mut rest = 0;
    if shift > 0 {
        rest = number.last().map_or(0, |last| last >> (64 - shift));
    }
    for index in (0..number.len()).rev() {
        let below = if index > 0 && shift > 0 { number[index - 1] >> (64 - shift) } else { 0 };
        (number[index], rest) = divisor.divide(rest, number[index] << shift | below);
    }
    rest >> shift
}

/// Divides `a` by `b`, which isn't zero. `quotient` has one limb more than `a` has above `b`, or
/// none if `a` is shorter. `rest` starts out empty, and gets the remainder. (Knuth, volume 2,
/// algorithm D.)
pub fn divide(quotient: &mut [u64], rest: &mut Vec<u64>, a: &[u64], b: &[u64]) {
    if compare(a, b) == Ordering::Less {
        quotient.fill(0);
        return rest.extend(a);
    }
    if let [by] = *b {
        quotient.copy_from_slice(a);
        let last = divide_by_limb(quotient, by);
        return rest.extend((last > 0).then_some(last));
    }
    let shift = b[b.len() - 1].leading_zeros() as usize;
    let mut by = vec![0; b.len() + 1];
    shift_left(&mut by, b, shift);
    by.pop();
    rest.resize(a.len() + 1, 0);
    shift_left(rest, a, shift);
    let size = by.len();
    let (first, second) = (Divisor::new(by[size - 1]), by[size - 2]);
    for index in (0..quotient.len()).rev() {
        let part = &mut rest[index..index + size + 1];
        let top = (part[size], part[size - 1], part[size - 2]);
        // The first two limbs give a quotient that is at most two too large.
        let (mut guess, mut left) = match top.0 < first.by {
            true => {
                let (guess, left) = first.divide(top.0, top.1);
                (guess, left as u128)
            }
            false => (u64::MAX, top.1 as u128 + first.by as u128),
        };
        while left >> 64 == 0 && guess as u128 * second as u128 > (left << 64 | top.2 as u128) {
            guess -= 1;
            left += first.by as u128;
        }
        let (mut carry, mut borrow) = (0, false);
        for (out, &by) in part.iter_mut().zip(by.iter().chain(&[0])) {
            let product;
            (product, carry) = guess.carrying_mul(by, carry);
            (*out, borrow) = out.borrowing_sub(product, borrow);
        }
        if borrow {
            guess -= 1;
            // The carry of this addition cancels out the borrow from before.
            add_to(part, &by);
        }
        quotient[index] = guess;
    }
    let size = trim(rest).len();
    rest.truncate(size);
    let left = core::mem::take(rest);
    rest.resize(left.len(), 0);
    shift_right(rest, &left, shift);
    rest.truncate(trim(rest).len());
}

/// `a << places`. `out` has room for a limb more than the result can need.
pub fn shift_left(out: &mut [u64], a: &[u64], places: usize) {
    let (limbs, bits) = (places / 64, places % 64);
    out.fill(0);
    for (index, &limb) in a.iter().enumerate() {
        out[limbs + index] |= limb << bits;
        if bits > 0 {
            out[limbs + index + 1] |= limb >> (64 - bits);
        }
    }
}

/// `a >> places`, rounded toward zero. `out` is as long as what is left of `a`.
pub fn shift_right(out: &mut [u64], a: &[u64], places: usize) {
    let (limbs, bits) = (places / 64, places % 64);
    for (index, out) in out.iter_mut().enumerate() {
        let limb = |index: usize| a.get(index).copied().unwrap_or(0);
        *out = limb(limbs + index) >> bits;
        if bits > 0 {
            *out |= limb(limbs + index + 1) << (64 - bits);
        }
    }
}

/// Whether any of the lowest `places` bits is set.
pub fn has_bits_below(a: &[u64], places: usize) -> bool {
    let (limbs, bits) = (places / 64, places % 64);
    a.iter().take(limbs).any(|&limb| limb != 0) || a.get(limbs).is_some_and(|limb| limb & ((1 << bits) - 1) != 0)
}

/// The number in decimal.
pub fn decimal(a: &[u64]) -> String {
    let (mut number, mut parts) = (a.to_vec(), vec![]);
    while !number.is_empty() {
        parts.push(divide_by_limb(&mut number, TEN));
        number.truncate(trim(&number).len());
    }
    let mut out = parts.pop().unwrap_or(0).to_string();
    parts.iter().rev().for_each(|part| out += &format!("{part:0TEN_DIGITS$}"));
    out
}

/// Reads digits in any base up to 36.
pub fn parse(digits: &[u8], base: u32) -> Vec<u64> {
    let mut number: Vec<u64> = vec![];
    // As many digits at a time as always fit in a limb.
    let count = u64::MAX.ilog(base as u64) as usize;
    for part in digits.chunks(count) {
        let digit = |all: u64, &d: &u8| all * base as u64 + (d as char).to_digit(base).unwrap_or(0) as u64;
        let mut carry = part.iter().fold(0, digit);
        let scale = (base as u64).pow(part.len() as u32);
        for limb in &mut number {
            (*limb, carry) = limb.carrying_mul(scale, carry);
        }
        number.extend((carry > 0).then_some(carry));
    }
    number
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers of many sizes, with long runs of ones and zeros, which test the carries.
    fn numbers(count: usize, longest: usize) -> impl Iterator<Item = Vec<u64>> {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        (0..count).map(move |_| {
            let size = next() as usize % (longest + 1);
            let limb = |_| match next() % 4 {
                0 => 0,
                1 => u64::MAX,
                2 => u64::MAX << (next() % 64),
                _ => next(),
            };
            trim(&(0..size).map(limb).collect::<Vec<_>>()).to_vec()
        })
    }

    fn product(a: &[u64], b: &[u64]) -> Vec<u64> {
        let mut out = vec![0; a.len() + b.len()];
        multiply(&mut out, a, b);
        trim(&out).to_vec()
    }

    fn sum(a: &[u64], b: &[u64]) -> Vec<u64> {
        let mut out = vec![0; a.len().max(b.len()) + 1];
        let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
        add(&mut out, a, b);
        trim(&out).to_vec()
    }

    #[test]
    fn long_products_match_short_ones() {
        let all: Vec<_> = numbers(120, 5 * KARATSUBA).collect();
        for pair in all.windows(2) {
            let (a, b) = if pair[0].len() >= pair[1].len() { (&pair[0], &pair[1]) } else { (&pair[1], &pair[0]) };
            let mut simple = vec![0; a.len() + b.len()];
            add_product(&mut simple, a, b);
            assert_eq!(product(a, b), trim(&simple), "{a:x?} * {b:x?}");
        }
    }

    #[test]
    fn division_undoes_multiplication() {
        let all: Vec<_> = numbers(4000, 12).collect();
        for pair in all.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if b.is_empty() {
                continue;
            }
            let (mut quotient, mut rest) = (vec![0; (a.len() + 1).saturating_sub(b.len())], vec![]);
            divide(&mut quotient, &mut rest, a, b);
            assert_eq!(compare(trim(&rest), b), Ordering::Less, "{a:x?} / {b:x?}");
            assert_eq!(sum(&product(trim(&quotient), b), trim(&rest)), *a, "{a:x?} / {b:x?}");
        }
    }

    #[test]
    fn shifts_are_products_with_powers_of_two() {
        for (places, a) in numbers(500, 6).enumerate() {
            let mut power = vec![0; places / 64 + 1];
            power[places / 64] = 1 << (places % 64);
            let mut left = vec![0; a.len() + places / 64 + 1];
            shift_left(&mut left, &a, places);
            assert_eq!(trim(&left), product(&a, &power));
            let mut back = vec![0; left.len() - places / 64];
            shift_right(&mut back, trim(&left), places);
            assert_eq!(trim(&back), a);
            assert!(!has_bits_below(trim(&left), places));
        }
    }

    #[test]
    fn digits_say_the_same_number() {
        for a in numbers(300, 40) {
            let digits = decimal(&a);
            assert_eq!(parse(digits.as_bytes(), 10), a, "{digits}");
        }
        assert_eq!(decimal(&[0, 0, 1]), "340282366920938463463374607431768211456");
        assert_eq!(parse(b"ffffffffffffffffF", 16), [u64::MAX, 15]);
    }
}

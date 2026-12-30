//! Writes floats the way Python's `repr` does: with the shortest digits that read back as the same
//! number, and among those the closest ones.
//!
//! This is the Schubfach algorithm by Raffaello Giulietti. It needs three multiplications and no
//! loop.

use crate::Context;
use crate::digits::write_whole;

pub fn print_float(cx: &mut Context, value: f64, tail: u64) {
    cx.print(tail, |out| write_float(out, value));
}

/// Writes at most 24 characters, and returns their number.
pub fn write_float(out: &mut [u8; 40], value: f64) -> usize {
    let mut size = 0;
    if value.is_sign_negative() && !value.is_nan() {
        out[0] = b'-';
        size = 1;
    }
    if !value.is_finite() {
        out[size..size + 3].copy_from_slice(if value.is_nan() { b"nan" } else { b"inf" });
        return size + 3;
    }
    if value == 0.0 {
        out[size..size + 3].copy_from_slice(b"0.0");
        return size + 3;
    }
    let (digits, shift) = shortest(value.abs());
    let mut text = [b'0'; 24];
    let mut count = write_whole(&mut text, digits);
    while count > 1 && text[count - 1] == b'0' {
        count -= 1;
    }
    // The position of the point, counted from the first digit. `shift` counts from the last digit,
    // zeros included.
    let point = digits.ilog10() as i32 + 1 + shift;
    let out = &mut out[size..];
    size + match point {
        // 1.25e-07 or 1e+16
        ..=-4 | 17.. => {
            out[0] = text[0];
            let mut at = 1;
            if count > 1 {
                out[1] = b'.';
                out[2..1 + count].copy_from_slice(&text[1..count]);
                at = count + 1;
            }
            let power = point - 1;
            out[at] = b'e';
            out[at + 1] = if power < 0 { b'-' } else { b'+' };
            let power = power.unsigned_abs();
            at += 2;
            if power >= 100 {
                out[at] = b'0' + (power / 100) as u8;
                at += 1;
            }
            out[at] = b'0' + (power / 10 % 10) as u8;
            out[at + 1] = b'0' + (power % 10) as u8;
            at + 2
        }
        // 0.00125
        ..=0 => {
            let zeros = -point as usize;
            out[..5].copy_from_slice(b"0.000");
            out[2 + zeros..2 + zeros + count].copy_from_slice(&text[..count]);
            2 + zeros + count
        }
        // 1250.0 or 12.5
        _ => {
            let point = point as usize;
            // Zeros between the last digit and the point.
            text[count..].fill(b'0');
            out[..point].copy_from_slice(&text[..point]);
            out[point] = b'.';
            let fraction = count.saturating_sub(point).max(1);
            out[point + 1..point + 1 + fraction].copy_from_slice(&text[point..point + fraction]);
            point + 1 + fraction
        }
    }
}

/// The shortest `digits` and the `shift` for which `digits * 10**shift` reads back as `value`,
/// which must be above zero.
fn shortest(value: f64) -> (u64, i32) {
    const HIDDEN: u64 = 1 << 52;
    let bits = value.to_bits();
    let (fraction, exponent) = (bits & (HIDDEN - 1), (bits >> 52) as i32);
    let (c, q) = if exponent == 0 { (fraction, -1074) } else { (fraction | HIDDEN, exponent - 1075) };
    // Whole numbers below 2**53 are their own shortest digits.
    if (-52..=0).contains(&q) && c.trailing_zeros() as i32 >= -q {
        return (c >> -q, 0);
    }
    // At a power of two, the number below is only half as far away.
    let uneven = fraction == 0 && exponent > 1;
    let k = (q * 1_262_611 - if uneven { 524_031 } else { 0 }) >> 22;
    let h = q + ((-k * 1_741_647) >> 19) + 1;
    let power = POWERS[(-k - LOWEST) as usize];
    // Four times the number, and four times the ends of the interval that reads back as it.
    let (low, middle, high) = (4 * c - 2 + uneven as u64, 4 * c, 4 * c + 2);
    let [low, middle, high] = [low, middle, high].map(|v| multiply(power, v << h));
    // The ends themselves only count for even numbers.
    let odd = c & 1;
    let (low, high) = (low + odd, high - odd);

    let s = middle / 4;
    if s >= 10 {
        let short = s / 10;
        let (below, above) = (low <= 40 * short, 40 * short + 40 <= high);
        if below != above {
            return (short + above as u64, k + 1);
        }
    }
    let (below, above) = (low <= 4 * s, 4 * s + 4 <= high);
    if below != above {
        return (s + above as u64, k);
    }
    // Both fit, so the closer one wins, and the even one if both are equally close.
    let half = 4 * s + 2;
    (s + (middle > half || middle == half && s & 1 == 1) as u64, k)
}

/// The high part of the product. Its last bit is 1 if anything was cut off.
#[inline(always)]
fn multiply(power: u128, value: u64) -> u64 {
    let low = (power as u64 as u128 * value as u128) >> 64;
    let product = (power >> 64) * value as u128 + low;
    (product >> 64) as u64 | (product as u64 > 1) as u64
}

const LOWEST: i32 = -292;
const HIGHEST: i32 = 324;

/// The first 128 bits of each power of ten, rounded up.
static POWERS: [u128; (HIGHEST - LOWEST + 1) as usize] = powers();

const fn powers() -> [u128; (HIGHEST - LOWEST + 1) as usize] {
    let mut all = [0; (HIGHEST - LOWEST + 1) as usize];
    // 10**k is exact in 1088 bits. The negative powers come from dividing a large power of two
    // again and again: rounding down many times is the same as rounding down once.
    let mut number = [0u64; 18];
    number[0] = 1;
    let mut k = 0;
    while k <= HIGHEST {
        all[(k - LOWEST) as usize] = first_bits(&number);
        let (mut i, mut carry) = (0, 0u128);
        while i < number.len() {
            let product = number[i] as u128 * 10 + carry;
            number[i] = product as u64;
            carry = product >> 64;
            i += 1;
        }
        k += 1;
    }
    number = [0; 18];
    number[17] = 1 << 63;
    k = -1;
    while k >= LOWEST {
        let (mut i, mut rest) = (number.len(), 0u128);
        while i > 0 {
            i -= 1;
            let part = rest << 64 | number[i] as u128;
            number[i] = (part / 10) as u64;
            rest = part % 10;
        }
        // The division always leaves a remainder, so this always rounds up.
        number[0] |= 1;
        all[(k - LOWEST) as usize] = first_bits(&number);
        k -= 1;
    }
    all
}

/// The highest 128 bits of a number, plus one if any lower bit is set.
const fn first_bits(number: &[u64; 18]) -> u128 {
    let mut top = number.len() - 1;
    while number[top] == 0 {
        top -= 1;
    }
    let shift = number[top].leading_zeros();
    let (mut bits, mut i, mut inexact) = (0u128, 0, false);
    while i < 3 {
        if top >= i {
            let value = number[top - i] as u128;
            match i {
                0 => bits |= value << 64 << shift,
                1 => bits |= value << shift,
                _ => {
                    bits |= value << shift >> 64;
                    inexact |= (value << shift) as u64 != 0;
                }
            }
        }
        i += 1;
    }
    while i <= top {
        inexact |= number[top - i] != 0;
        i += 1;
    }
    bits + inexact as u128
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::{format, string::String};
    use std::string::ToString;

    fn shown(value: f64) -> String {
        let mut out = [0; 40];
        let size = write_float(&mut out, value);
        String::from_utf8(out[..size].to_vec()).unwrap()
    }

    #[test]
    #[allow(clippy::excessive_precision)]
    fn floats_look_like_python() {
        let cases = [
            (1e16, "1e+16"),
            (1e15, "1000000000000000.0"),
            (9007199254740993.0, "9007199254740992.0"),
            (1.5e-7, "1.5e-07"),
            (0.0001, "0.0001"),
            (0.00001, "1e-05"),
            (0.5, "0.5"),
            (100.0, "100.0"),
            (1234.5, "1234.5"),
            (123456789012345680.0, "1.2345678901234568e+17"),
            (-0.0, "-0.0"),
            (0.1 + 0.2, "0.30000000000000004"),
            (5e-324, "5e-324"),
            (2.2250738585072014e-308, "2.2250738585072014e-308"),
            (f64::MAX, "1.7976931348623157e+308"),
            (f64::NEG_INFINITY, "-inf"),
            (f64::NAN, "nan"),
            // Exactly halfway between two equally short results.
            (145220.537353515625, "145220.53735351562"),
            (769230769230769.25, "769230769230769.2"),
            (769230769230769.75, "769230769230769.8"),
        ];
        for (value, text) in cases {
            assert_eq!(shown(value), text);
        }
    }

    #[test]
    fn floats_read_back_and_are_shortest() {
        let mut state = 1u64;
        for _ in 0..300_000 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let value = f64::from_bits(state);
            if value.is_finite() {
                let (digits, shift) = shortest(value.abs());
                assert_eq!(format!("{digits}e{shift}").parse(), Ok(value.abs()));
                let count = |text: String| text.bytes().take_while(|b| *b != b'e').filter(u8::is_ascii_digit).count();
                let ours = digits.to_string().trim_end_matches('0').len();
                assert_eq!(ours, count(format!("{:e}", value.abs())), "{value:e}");
            }
        }
    }
}

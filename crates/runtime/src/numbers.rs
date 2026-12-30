//! Python's arithmetic where it differs from the processor's. The routines for floats follow
//! CPython's `floatobject.c` step by step, because their rounding is visible.

use crate::Context;
use crate::clib;
use crate::digits::write_whole;
use core::cmp::Ordering;
use typhon_abi::Failure;

pub fn print_int(cx: &mut Context, value: i64, tail: u64) {
    cx.print(tail, |out| {
        let negative = value < 0;
        // This is always written, and the first digit overwrites it if there is no sign.
        out[0] = b'-';
        let rest = out[negative as usize..].first_chunk_mut().expect("it is large enough");
        negative as usize + write_whole(rest, value.unsigned_abs())
    });
}

pub fn print_bool(cx: &mut Context, value: i64, tail: u64) {
    cx.print(tail, |out| {
        out[..8].copy_from_slice(if value != 0 { b"True    " } else { b"False   " });
        if value != 0 { 4 } else { 5 }
    });
}

/// `a / b`, rounded once from the exact result. `b` isn't 0.
pub fn ratio(_: &mut Context, a: i64, b: i64) -> f64 {
    /// Whole numbers up to here are exact as floats.
    const EXACT: u64 = 1 << 53;
    let (top, bottom) = (a.unsigned_abs(), b.unsigned_abs());
    if top <= EXACT && bottom <= EXACT {
        return a as f64 / b as f64;
    }
    if top == 0 {
        // Python keeps the sign of the divisor, as floats do.
        return if b < 0 { -0.0 } else { 0.0 };
    }
    // The quotient has at least 63 bits, and its last bit says whether there was a remainder.
    // Rounding to 53 bits then gives the exact result, rounded once.
    let shift = 64 + top.leading_zeros();
    let scaled = (top as u128) << shift;
    let quotient = (scaled / bottom as u128) | !scaled.is_multiple_of(bottom as u128) as u128;
    let size = quotient as f64 * f64::from_bits((1023 - shift as u64) << 52);
    if (a < 0) != (b < 0) { -size } else { size }
}

pub fn power_ints(_: &mut Context, base: i64, exponent: i64) -> i64 {
    // These never grow, so the exponent can be anything.
    match base {
        _ if exponent < 0 => return i64::MIN,
        0 | 1 => return if exponent == 0 { 1 } else { base },
        -1 => return if exponent % 2 == 0 { 1 } else { -1 },
        _ => {}
    }
    u32::try_from(exponent).ok().and_then(|e| base.checked_pow(e)).unwrap_or(i64::MIN)
}

/// `a // b` for floats. `b` isn't 0.
pub fn floor_divide(_: &mut Context, a: f64, b: f64) -> f64 {
    let rest = a % b;
    let mut quotient = (a - rest) / b;
    if rest != 0.0 && (b < 0.0) != (rest < 0.0) {
        quotient -= 1.0;
    }
    if quotient == 0.0 {
        return 0.0f64.copysign(a / b);
    }
    let floor = clib::floor(quotient);
    if quotient - floor > 0.5 { floor + 1.0 } else { floor }
}

/// `a % b` for floats. `b` isn't 0.
pub fn remainder(_: &mut Context, a: f64, b: f64) -> f64 {
    let rest = a % b;
    if rest == 0.0 {
        0.0f64.copysign(b)
    } else if (b < 0.0) != (rest < 0.0) {
        rest + b
    } else {
        rest
    }
}

pub fn power_floats(cx: &mut Context, base: f64, exponent: f64) -> f64 {
    // Almost every call ends here: C's `pow` and Python agree on ordinary numbers.
    if base > 0.0 && base.is_finite() && exponent.is_finite() {
        let result = clib::pow(base, exponent);
        return if result.is_infinite() { cx.fail(Failure::PowerTooLarge) } else { result };
    }
    if exponent == 0.0 || base == 1.0 {
        return 1.0;
    }
    if base.is_nan() || exponent.is_nan() {
        return if base.is_nan() { base } else { exponent };
    }
    if exponent.is_infinite() {
        let size = base.abs();
        return match (exponent > 0.0) == (size > 1.0) {
            _ if size == 1.0 => 1.0,
            true => f64::INFINITY,
            false => 0.0,
        };
    }
    let odd = (exponent.abs() % 2.0) == 1.0;
    if base.is_infinite() {
        return match (exponent > 0.0, odd) {
            (true, true) => base,
            (true, false) => f64::INFINITY,
            (false, true) => 0.0f64.copysign(base),
            (false, false) => 0.0,
        };
    }
    if base == 0.0 {
        return match exponent < 0.0 {
            true => cx.fail(Failure::ZeroToNegativePower),
            false if odd => base,
            false => 0.0,
        };
    }
    if exponent != clib::floor(exponent) {
        return cx.fail(Failure::ComplexResult);
    }
    let size = clib::pow(base.abs(), exponent);
    if size.is_infinite() {
        return cx.fail(Failure::PowerTooLarge);
    }
    if odd { -size } else { size }
}

pub fn power_plain(_: &mut Context, base: f64, exponent: f64) -> f64 {
    clib::pow(base, exponent)
}

/// Compares exactly: -1, 0 or 1, or 2 if `b` is NaN.
pub fn compare_mixed(_: &mut Context, a: i64, b: f64) -> i64 {
    compare_whole(a, b)
}

pub fn compare_whole(a: i64, b: f64) -> i64 {
    if b.is_nan() {
        return 2;
    }
    if b >= 9223372036854775808.0 {
        return -1;
    }
    if b < -9223372036854775808.0 {
        return 1;
    }
    let whole = clib::trunc(b);
    match a.cmp(&(whole as i64)) {
        Ordering::Equal if b > whole => -1,
        Ordering::Equal if b < whole => 1,
        order => order as i64,
    }
}

/// The number of rounds of `range(low, high, step)`, as an unsigned number. A step of zero is
/// refused before this.
pub fn range_length(_: &mut Context, low: i64, high: i64, step: i64) -> i64 {
    let distance = match step {
        0 => return 0,
        1.. if low < high => high.wrapping_sub(low) as u64,
        ..0 if low > high => low.wrapping_sub(high) as u64,
        _ => return 0,
    };
    ((distance - 1) / step.unsigned_abs() + 1) as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Machine;

    #[test]
    fn large_ints_divide_exactly() {
        let mut machine = Machine::new(0, &[]);
        let mut ratio = |a, b| ratio(machine.context(), a, b);
        assert_eq!(ratio((1 << 53) + 1, 3), 3002399751580331.0);
        assert_eq!(ratio(i64::MIN, -1), 9223372036854775808.0);
        assert_eq!(ratio(1, i64::MIN), -1.0842021724855044e-19);
        assert_eq!(ratio(i64::MAX, i64::MAX), 1.0);
        assert!(ratio(0, i64::MIN).is_sign_negative());
    }

    #[test]
    fn mixed_comparison_is_exact() {
        let mut machine = Machine::new(0, &[]);
        let mut compare = |a, b| compare_mixed(machine.context(), a, b);
        assert_eq!(compare((1 << 53) + 1, 9007199254740992.0), 1);
        assert_eq!(compare(i64::MAX, 9223372036854775808.0), -1);
        assert_eq!(compare(i64::MIN, -9223372036854775808.0), 0);
        assert_eq!(compare(-1, -0.5), -1);
        assert_eq!(compare(0, f64::NAN), 2);
    }

    #[test]
    fn ranges_can_span_everything() {
        let mut machine = Machine::new(0, &[]);
        let mut length = |a, b, step| range_length(machine.context(), a, b, step);
        assert_eq!(length(i64::MIN, i64::MAX, 1) as u64, u64::MAX);
        assert_eq!(length(0, 10, 3), 4);
        assert_eq!(length(10, 0, -5), 2);
        assert_eq!(length(5, 5, 1), 0);
        assert_eq!(machine.context().failure(), None);
    }
}

//! The functions behind the module `math`. Most of them are in the C library, which CPython calls
//! too. The rest are algorithms of CPython, followed step by step because their rounding is
//! visible.

use crate::Context;
use crate::clib;
use crate::floats::write_float;
use crate::text::Text;
use alloc::{format, string::String};
use typhon_abi::Failure;

/// Functions of the C library.
macro_rules! from_c {
    ($($function:ident($($value:ident),*);)*) => {$(
        pub fn $function(_: &mut Context, $($value: f64),*) -> f64 {
            clib::$function($($value),*)
        }
    )*};
}

from_c! {
    acos(x);
    acosh(x);
    asin(x);
    asinh(x);
    atan(x);
    atan2(y, x);
    atanh(x);
    cos(x);
    cosh(x);
    erf(x);
    erfc(x);
    exp(x);
    exp2(x);
    expm1(x);
    fma(x, y, z);
    fmod(x, y);
    hypot(x, y);
    log(x);
    log10(x);
    log1p(x);
    log2(x);
    pow(x, y);
    remainder(x, y);
    sin(x);
    sinh(x);
    tan(x);
    tanh(x);
    cube_root(x);
}

/// The sine, where the program also needs the cosine of the same number.
pub fn sin_with_cos(_: &mut Context, x: f64) -> f64 {
    clib::sine_and_cosine(x).0
}

pub fn cos_with_sin(_: &mut Context, x: f64) -> f64 {
    clib::sine_and_cosine(x).1
}

/// Reports a number that a function isn't defined for.
pub fn domain(cx: &mut Context, value: f64, wanted: Text) {
    let mut text = [0; 40];
    let size = write_float(&mut text, value);
    let value = String::from_utf8_lossy(&text[..size]);
    cx.fail_with(Failure::OutsideDomain, format!("{}, got {value}", wanted.str()));
}

/// The first number with the sign of the second one.
pub fn copy_sign(_: &mut Context, size: f64, sign: f64) -> f64 {
    size.copysign(sign)
}

/// A number as `m * 2**e`, with `m` from 0.5 up to 1.
fn split(x: f64) -> (f64, i64) {
    const EXPONENT: u64 = 0x7ff << 52;
    if x == 0.0 || !x.is_finite() {
        return (x, 0);
    }
    // A subnormal number is scaled first, so that it has all digits.
    let (x, moved) = if x.abs() < f64::MIN_POSITIVE { (x * (1u64 << 54) as f64, 54) } else { (x, 0) };
    let (bits, half) = (x.to_bits(), 1022);
    (f64::from_bits(bits & !EXPONENT | half << 52), ((bits & EXPONENT) >> 52) as i64 - half as i64 - moved)
}

pub fn mantissa(_: &mut Context, x: f64) -> f64 {
    split(x).0
}

pub fn exponent(_: &mut Context, x: f64) -> i64 {
    split(x).1
}

/// `x * 2**power`, rounded once.
pub fn scale(_: &mut Context, x: f64, power: i64) -> f64 {
    // Far less is enough to get from any number to 0 or to infinity.
    clib::ldexp(x, power.clamp(-10_000, 10_000) as i32)
}

/// The number that is this many steps away from `x` in the direction of `y`, but not beyond it.
pub fn next(_: &mut Context, x: f64, y: f64, steps: i64) -> f64 {
    const SIGN: u64 = 1 << 63;
    if steps == 0 || x.is_nan() || y.is_nan() {
        return if x.is_nan() || steps == 0 { x } else { y };
    }
    let (from, to, steps) = (x.to_bits(), y.to_bits(), steps as u64);
    let (size, target) = (from & !SIGN, to & !SIGN);
    let bits = if (from ^ to) & SIGN != 0 {
        match size {
            _ if size + target <= steps => to,
            _ if size < steps => to & SIGN | (steps - size),
            _ => from - steps,
        }
    } else if size > target {
        if size - target >= steps { from - steps } else { to }
    } else if target - size >= steps {
        from + steps
    } else {
        to
    };
    f64::from_bits(bits)
}

/// `sin(pi * x)` for a finite `x`. The result is exact where it is a whole number.
fn sin_pi(x: f64) -> f64 {
    use core::f64::consts::PI;
    let y = clib::fmod(x.abs(), 2.0);
    let sin = match clib::round(2.0 * y) as i64 {
        0 => clib::sin(PI * y),
        1 => clib::cos(PI * (y - 0.5)),
        2 => clib::sin(PI * (1.0 - y)),
        3 => -clib::cos(PI * (y - 1.5)),
        _ => clib::sin(PI * (y - 2.0)),
    };
    1f64.copysign(x) * sin
}

/// The parameter of the Lanczos approximation.
const G: f64 = 6.02468004077673;

/// The sum in the Lanczos approximation, for a number above 0.
fn lanczos(x: f64) -> f64 {
    const TOP: [f64; 13] = [
        23531376880.41076,
        42919803642.6491,
        35711959237.35567,
        17921034426.03721,
        6039542586.352028,
        1439720407.3117216,
        248874557.86205417,
        31426415.585400194,
        2876370.6289353725,
        186056.26539522348,
        8071.672002365816,
        210.82427775157936,
        2.5066282746310002,
    ];
    const BOTTOM: [f64; 13] = [
        0.0,
        39916800.0,
        120543840.0,
        150917976.0,
        105258076.0,
        45995730.0,
        13339535.0,
        2637558.0,
        357423.0,
        32670.0,
        1925.0,
        66.0,
        1.0,
    ];
    let both = TOP.iter().zip(&BOTTOM);
    let (top, bottom) = match x < 5.0 {
        true => both.rev().fold((0.0, 0.0), |sums, parts| (add(sums.0, x, parts.0), add(sums.1, x, parts.1))),
        false => both.fold((0.0, 0.0), |sums, parts| (sums.0 / x + parts.0, sums.1 / x + parts.1)),
    };
    top / bottom
}

/// `a * b + c`, rounded as in CPython: once on an ARM Mac, and twice in the usual build for Linux.
/// C leaves that to the compiler.
fn add(a: f64, b: f64, c: &f64) -> f64 {
    if cfg!(all(target_arch = "aarch64", target_os = "macos")) { clib::fma(a, b, *c) } else { a * b + c }
}

pub fn mul_add(_: &mut Context, a: f64, b: f64, c: f64) -> f64 {
    add(a, b, &c)
}

/// NaN where the function isn't defined, and infinity where the result is too large.
pub fn gamma(_: &mut Context, x: f64) -> f64 {
    use core::f64::consts::PI;
    let size = x.abs();
    if x.is_nan() || x == f64::INFINITY {
        return x;
    }
    let is_whole = clib::fmod(size, 1.0) == 0.0;
    if x <= 0.0 && (is_whole || size == f64::INFINITY) {
        return f64::NAN;
    }
    if is_whole && x <= 23.0 {
        return (1..x as u64).fold(1.0, |all, factor| all * factor as f64);
    }
    if size < 1e-20 {
        return 1.0 / x;
    }
    if size > 200.0 {
        return if x < 0.0 { 0.0 / sin_pi(x) } else { f64::INFINITY };
    }
    // The rounding error of this sum is corrected below.
    let y = size + (G - 0.5);
    let lost = if size > G - 0.5 { (y - size) - (G - 0.5) } else { (y - (G - 0.5)) - size };
    let lost = lost * G / y;
    // A power that is too large is split in two.
    let power = |r: f64, apply: fn(f64, f64) -> f64| match size < 140.0 {
        true => apply(r, clib::pow(y, size - 0.5)),
        false => {
            let half = clib::pow(y, size / 2.0 - 0.25);
            apply(apply(r, half), half)
        }
    };
    if x < 0.0 {
        let r = -PI / sin_pi(size) / size * clib::exp(y) / lanczos(size);
        power(add(-lost, r, &r), |r, by| r / by)
    } else {
        let r = lanczos(size) / clib::exp(y);
        power(add(lost, r, &r), |r, by| r * by)
    }
}

/// The logarithm of the absolute value of `gamma`, which is infinite where that isn't defined.
pub fn log_gamma(_: &mut Context, x: f64) -> f64 {
    let size = x.abs();
    if !x.is_finite() {
        return size;
    }
    if x <= 2.0 && clib::fmod(size, 1.0) == 0.0 {
        return if x <= 0.0 { f64::INFINITY } else { 0.0 };
    }
    if size < 1e-20 {
        return -clib::log(size);
    }
    let r = clib::log(lanczos(size)) - G;
    let r = add(size - 0.5, clib::log(size + G - 0.5) - 1.0, &r);
    const LOG_PI: f64 = 1.1447298858494002;
    if x < 0.0 { LOG_PI - clib::log(sin_pi(size).abs()) - clib::log(size) - r } else { r }
}

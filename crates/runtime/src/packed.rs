//! Numbers as bytes, for the module `struct`.

use crate::Context;
use crate::lists::List;

/// The number of bits in the fraction of an `f64`, and its largest exponent.
const FRACTION: u32 = 52;
const TOP: u64 = 0x7ff;

/// The bytes of a number in a `bytes` or `bytearray`. The library has checked that there are
/// enough.
fn part<'d>(cx: &mut Context, data: List, at: i64, size: i64) -> &'d [u8] {
    &data.bytes(cx)[at as usize..(at + size) as usize]
}

/// The same, to change them.
fn part_mut(cx: &mut Context, data: List, at: i64, size: i64) -> &mut [u8] {
    &mut data.bytes_mut(cx)[at as usize..(at + size) as usize]
}

/// The int in some bytes. A size of 8 is only allowed with a sign.
pub fn read(cx: &mut Context, data: List, at: i64, size: i64, is_signed: i64, is_little: i64) -> i64 {
    let bits = bits_of(part(cx, data, at, size), is_little != 0) as i64;
    let unused = 64 - 8 * size;
    if is_signed != 0 { bits << unused >> unused } else { bits }
}

/// Writes an int that fits into this size.
pub fn write(cx: &mut Context, to: List, at: i64, size: i64, is_little: i64, value: i64) {
    put(part_mut(cx, to, at, size), is_little != 0, value as u64);
}

/// The `float` in 2, 4 or 8 bytes.
pub fn read_float(cx: &mut Context, data: List, at: i64, size: i64, is_little: i64) -> f64 {
    let is_little = is_little != 0;
    let bits = bits_of(part(cx, data, at, size), is_little);
    match size {
        2 => widened(bits, 10),
        // If the order of the bytes is that of the machine, Python lets it convert the number,
        // which makes every NaN a quiet one.
        4 if is_little && f32::from_bits(bits as u32).is_nan() => widened(bits | 1 << 22, 23),
        4 => widened(bits, 23),
        _ => f64::from_bits(bits),
    }
}

/// Writes a `float` in 2, 4 or 8 bytes. Returns 0 if it is too large.
pub fn write_float(cx: &mut Context, to: List, at: i64, size: i64, is_little: i64, value: f64) -> i64 {
    let bits = match size {
        2 => narrowed(value, 10),
        4 => narrowed(value, 23),
        _ => Some(value.to_bits()),
    };
    if let Some(bits) = bits {
        put(part_mut(cx, to, at, size), is_little != 0, bits);
    }
    bits.is_some() as i64
}

fn bits_of(data: &[u8], is_little: bool) -> u64 {
    match *data {
        [a] => a as u64,
        [a, b] => (if is_little { u16::from_le_bytes } else { u16::from_be_bytes })([a, b]) as u64,
        [a, b, c, d] => (if is_little { u32::from_le_bytes } else { u32::from_be_bytes })([a, b, c, d]) as u64,
        [a, b, c, d, e, f, g, h] => {
            (if is_little { u64::from_le_bytes } else { u64::from_be_bytes })([a, b, c, d, e, f, g, h])
        }
        _ => {
            let join = |bits: u64, byte: &u8| bits << 8 | *byte as u64;
            if is_little { data.iter().rev().fold(0, join) } else { data.iter().fold(0, join) }
        }
    }
}

fn put(data: &mut [u8], is_little: bool, bits: u64) {
    let bytes = if is_little { bits.to_le_bytes() } else { bits.to_be_bytes() };
    let start = if is_little { 0 } else { 8 - data.len() };
    data.copy_from_slice(&bytes[start..start + data.len()]);
}

/// The size of the exponent of a small `float`, for the size of its fraction.
fn exponent_bits(fraction: u32) -> u32 {
    if fraction == 10 { 5 } else { 8 }
}

/// The value of a small `float` whose fraction has this many bits.
fn widened(bits: u64, fraction: u32) -> f64 {
    let size = exponent_bits(fraction);
    let top = (1u64 << size) - 1;
    let sign = (bits >> (fraction + size) & 1) << 63;
    let exponent = bits >> fraction & top;
    let rest = bits & ((1 << fraction) - 1);
    let lift = FRACTION - fraction;
    let value = if exponent == top {
        TOP << FRACTION | rest << lift
    } else if exponent == 0 {
        // Numbers near zero are multiples of the smallest one.
        let smallest = TOP / 2 + 1 - top / 2 - fraction as u64;
        (rest as f64 * f64::from_bits(smallest << FRACTION)).to_bits()
    } else {
        (exponent + TOP / 2 - top / 2) << FRACTION | rest << lift
    };
    f64::from_bits(sign | value)
}

/// The closest small `float`, or the even one of two. Returns `None` if the value is too large.
fn narrowed(value: f64, fraction: u32) -> Option<u64> {
    let size = exponent_bits(fraction);
    let top = (1u64 << size) - 1;
    let bits = value.to_bits();
    let sign = (bits >> 63) << (fraction + size);
    let exponent = (bits >> FRACTION & TOP) as i64;
    let rest = bits & ((1 << FRACTION) - 1);
    let drop = FRACTION - fraction;
    if value.is_nan() {
        // A NaN keeps the upper bits of its fraction, or gets one if all of them are zero.
        let kept = rest >> drop;
        return Some(sign | top << fraction | if kept == 0 { 1 << (fraction - 1) } else { kept });
    }
    if value.is_infinite() {
        return Some(sign | top << fraction);
    }
    // The exponent in the small format. Numbers near zero have fewer bits.
    let new = exponent - (TOP / 2) as i64 + (top / 2) as i64;
    let (whole, drop) = if new > 0 {
        ((new as u64) << FRACTION | rest, drop)
    } else {
        (1 << FRACTION | rest, drop + 1 + new.unsigned_abs() as u32)
    };
    if drop > FRACTION + 1 {
        return Some(sign);
    }
    let (kept, lost, half) = (whole >> drop, whole & ((1 << drop) - 1), 1 << (drop - 1));
    let rounded = kept + (lost > half || lost == half && kept & 1 == 1) as u64;
    (rounded < top << fraction).then_some(sign | rounded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_floats_come_back() {
        for bits in 0..1u64 << 16 {
            assert_eq!(narrowed(widened(bits, 10), 10), Some(bits));
        }
        for bits in (0..1u64 << 32).step_by(65_537) {
            let value = f32::from_bits(bits as u32);
            assert_eq!(narrowed(widened(bits, 23), 23), Some(bits));
            assert!(value.is_nan() || widened(bits, 23) == value as f64);
        }
    }

    #[test]
    fn rounds_like_the_machine() {
        let mut bits = 1u64;
        for _ in 0..200_000 {
            bits = bits.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            // Half of them are close to the smallest numbers of an `f32`.
            let near = (bits >> 3 & 0x01ff_ffff_ffff_ffff) + (0x36 << 56);
            for value in [f64::from_bits(bits), f64::from_bits(near)] {
                let small = value as f32;
                if !value.is_nan() {
                    let fits = small.is_finite() || value.is_infinite();
                    assert_eq!(narrowed(value, 23), fits.then_some(small.to_bits() as u64), "{value:e}");
                }
            }
        }
    }

    #[test]
    fn too_large_or_too_small() {
        assert_eq!(narrowed(65519.99, 10), Some(0x7bff));
        assert_eq!(narrowed(65520.0, 10), None);
        assert_eq!(narrowed(5.960464477539063e-8 / 2.0, 10), Some(0));
        assert_eq!(narrowed(5.960464477539063e-8 / 1.9, 10), Some(1));
        assert_eq!(narrowed(-5e-324, 10), Some(0x8000));
    }
}

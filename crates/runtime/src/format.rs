//! Formats like `{x:>10,.2f}`: numbers and texts with a width, a precision and separators.
//!
//! Digits after the point are rounded from the exact value of the float, half to even, as in
//! CPython. Almost always, 128 bits are enough for that.

use crate::Context;
use crate::clib;
use crate::digits;
use crate::floats::write_float;
use crate::limbs;
use crate::text::Text;
use crate::unicode::{PRINTABLE, steps::passing};
use crate::word::{self, Word};
use alloc::{format, vec, vec::Vec};
use typhon_abi::Failure;
use typhon_abi::format::{ESCAPED, Format, QUOTED_ASCII};

/// The parts of a number to write.
struct Shown<'s> {
    negative: bool,
    /// The digits before the point, which can be split into groups.
    whole: &'s [u8],
    /// The point and everything after it.
    rest: &'s [u8],
    /// The number of digits in a group.
    group: usize,
}

fn write_fill(cx: &mut Context, fill: char, mut count: usize) {
    if count == 0 {
        return;
    }
    if count > u32::MAX as usize {
        return cx.fail(Failure::TextTooLarge);
    }
    if fill.is_ascii() {
        let buf = [fill as u8; 32];
        while count > 0 {
            let chunk = count.min(buf.len());
            cx.print_bytes(&buf[..chunk]);
            count -= chunk;
        }
        return;
    }
    let mut bytes = [0; 4];
    let fill = fill.encode_utf8(&mut bytes).as_bytes();
    (0..count).for_each(|_| cx.print_bytes(fill));
}

/// Writes something with the padding that the width asks for.
fn pad(cx: &mut Context, format: Format, align: u8, missing: usize, body: impl FnOnce(&mut Context)) {
    let before = match align {
        b'<' => 0,
        b'^' => missing / 2,
        _ => missing,
    };
    write_fill(cx, format.fill, before);
    body(cx);
    write_fill(cx, format.fill, missing - before);
}

fn write_number(cx: &mut Context, number: Shown, format: Format, width: i64) {
    let Shown { negative, whole, rest, group } = number;
    let mut prefix = [0; 3];
    let sign = sign_of(format, negative, &mut prefix);
    let around = sign.len() + rest.len();
    let width = usize::try_from(width).unwrap_or(0);
    if width > u32::MAX as usize {
        return cx.fail(Failure::TextTooLarge);
    }
    let align = if format.align == 0 { b'>' } else { format.align };
    let grouped;
    let digits = if format.group == 0 {
        whole
    } else {
        // Zeros in front get separators, too.
        let least = if align == b'=' && format.fill == '0' { width.saturating_sub(around) } else { 0 };
        grouped = grouped_digits(whole, group, format.group, least);
        &grouped
    };
    let missing = width.saturating_sub(around + digits.len());
    if align == b'=' {
        cx.print_bytes(sign);
        write_fill(cx, format.fill, missing);
        cx.print_bytes(digits);
        return cx.print_bytes(rest);
    }
    pad(cx, format, align, missing, |cx| {
        cx.print_bytes(sign);
        cx.print_bytes(digits);
        cx.print_bytes(rest);
    });
}

fn grouped_digits(whole: &[u8], group: usize, separator: u8, least: usize) -> Vec<u8> {
    let mut digits = Vec::with_capacity(whole.len() + whole.len() / 3);
    // From the last digit to the first one.
    let mut left = whole.iter().rev();
    let mut count = 0;
    loop {
        let next = left.next();
        if next.is_none() && digits.len() >= least {
            break;
        }
        if count > 0 && count % group == 0 {
            digits.push(separator);
        }
        digits.push(*next.unwrap_or(&b'0'));
        count += 1;
    }
    digits.reverse();
    digits
}

/// The sign and the prefix of a number in another base are at most three ASCII bytes.
fn sign_of(format: Format, negative: bool, out: &mut [u8; 3]) -> &[u8] {
    let mut len = 0;
    if negative || matches!(format.sign, b'+' | b' ') {
        out[0] = if negative { b'-' } else { format.sign };
        len = 1;
    }
    if format.alternate && matches!(format.kind, b'x' | b'X' | b'o' | b'b') {
        out[len..len + 2].copy_from_slice(&[b'0', format.kind]);
        len += 2;
    }
    &out[..len]
}

pub fn format_int(cx: &mut Context, value: i64, how: i64, width: i64, _: i64) {
    write_whole(cx, &[value.unsigned_abs()], value < 0, how, width);
}

pub fn format_word(cx: &mut Context, value: Word, how: i64, width: i64, _: i64) {
    let mut one = 0;
    let (limbs, negative) = word::parts(&value, &mut one);
    if Format::unpack(how).kind == b'c' && word::fits(value).is_none() {
        return cx.fail(Failure::CharacterTooLarge);
    }
    write_whole(cx, limbs, negative, how, width);
}

fn write_whole(cx: &mut Context, limbs: &[u64], negative: bool, how: i64, width: i64) {
    let format = Format::unpack(how);
    let shift = match format.kind {
        b'x' | b'X' => 4,
        b'o' => 3,
        b'b' => 1,
        b'c' => {
            let code = if negative || limbs.len() > 1 { u64::MAX } else { limbs.first().copied().unwrap_or(0) };
            return match (code, char::from_u32(code as u32)) {
                (0..=0x10FFFF, Some(c)) => {
                    let missing = usize::try_from(width).unwrap_or(0).saturating_sub(1);
                    let align = if format.align == 0 { b'<' } else { format.align };
                    pad(cx, format, align, missing, |cx| cx.print_bytes(c.encode_utf8(&mut [0; 4]).as_bytes()))
                }
                (0..=0x10FFFF, None) => cx.fail(Failure::HalfCharacter),
                _ => cx.fail(Failure::CharacterArgument),
            };
        }
        _ => 0,
    };
    let mut decimal = [0; 24];
    let mut digits = [0; 64];
    let large;
    let whole = match limbs {
        [] => &b"0"[..],
        [one] if shift == 0 => {
            let size = digits::write_whole(&mut decimal, *one);
            &decimal[..size]
        }
        [one] => {
            let (mut at, mut left) = (64, *one);
            while left > 0 || at == 64 {
                at -= 1;
                let digit = left & ((1 << shift) - 1);
                digits[at] = digit_of(digit as u8, format.kind);
                left >>= shift;
            }
            &digits[at..]
        }
        _ if shift == 0 => {
            large = limbs::decimal(limbs).into_bytes();
            if large.len() > cx.most_digits() {
                return cx.fail_digits();
            }
            &large[..]
        }
        _ => {
            let bit = |at: usize| (limbs.get(at / 64).copied().unwrap_or(0) >> (at % 64) & 1) as u8;
            let count = limbs::bits(limbs).div_ceil(shift);
            let digit = |index| (0..shift).fold(0, |digit, b| digit | bit(index * shift + b) << b);
            large = (0..count).rev().map(|index| digit_of(digit(index), format.kind)).collect();
            &large[..]
        }
    };
    write_number(cx, Shown { negative, whole, rest: b"", group: if shift == 0 { 3 } else { 4 } }, format, width);
}

fn digit_of(digit: u8, kind: u8) -> u8 {
    match digit {
        0..=9 => b'0' + digit,
        _ if kind == b'X' => b'A' - 10 + digit,
        _ => b'a' - 10 + digit,
    }
}

pub fn format_float(cx: &mut Context, value: f64, how: i64, width: i64, precision: i64) {
    /// CPython's limit for digits after the point.
    const MOST: i64 = i32::MAX as i64;
    if precision > MOST {
        return cx.fail(Failure::PrecisionTooLarge);
    }
    let mut format = Format::unpack(how);
    let negative = value.is_sign_negative() && !value.is_nan();
    let mut value = value.abs();
    let kind = format.kind.to_ascii_lowercase();
    if kind == b'%' {
        value *= 100.0;
    }
    let digits = if precision < 0 { 6 } else { precision as usize };
    let mut text = match kind {
        _ if !value.is_finite() => (if value.is_nan() { "nan" } else { "inf" }).into(),
        b'f' | b'%' => fixed(value, digits, format.alternate),
        b'e' => {
            let (digits, power) = rounded(value, digits + 1);
            scientific(&digits, power, format.alternate)
        }
        b'g' => general(value, digits.max(1), format.alternate, false),
        _ if precision < 0 => {
            let mut out = [0; 40];
            let size = write_float(&mut out, value);
            let mut out = out[..size].to_vec();
            if format.alternate && !out.contains(&b'.') {
                let end = out.iter().position(|&b| b == b'e').unwrap_or(size);
                out.insert(end, b'.');
            }
            out
        }
        _ => general(value, digits.max(1), format.alternate, true),
    };
    if kind == b'%' {
        text.push(b'%');
    }
    if format.kind.is_ascii_uppercase() {
        text.make_ascii_uppercase();
    }
    let is_number = value.is_finite();
    let whole = if is_number { text.iter().take_while(|b| b.is_ascii_digit()).count() } else { 3 };
    if !is_number {
        format.group = 0;
    }
    let (whole, rest) = text.split_at(whole);
    write_number(cx, Shown { negative, whole, rest, group: 3 }, format, width);
}

/// The `m` and `e` of a float above zero, which is exactly `m * 2**e`.
fn split(value: f64) -> (u64, i32) {
    let bits = value.to_bits();
    let (fraction, exponent) = (bits & ((1 << 52) - 1), (bits >> 52) as i32);
    if exponent == 0 { (fraction, -1074) } else { (fraction | 1 << 52, exponent - 1075) }
}

/// Multiplies by `10**power`.
fn scale(number: &mut Vec<u64>, power: usize) {
    for step in 0..power.div_ceil(19) {
        let factor = 10u64.pow((power - 19 * step).min(19) as u32);
        let mut carry = 0;
        for limb in number.iter_mut() {
            let product = *limb as u128 * factor as u128 + carry;
            (*limb, carry) = (product as u64, product >> 64);
        }
        if carry > 0 {
            number.push(carry as u64);
        }
    }
}

/// `number / 2**places`, rounded half to even.
fn halve(number: &[u64], places: usize) -> Vec<u64> {
    if places == 0 {
        return number.to_vec();
    }
    let mut out = vec![0; number.len() + 1];
    limbs::shift_right(&mut out[..number.len()], number, places);
    let half = number.get((places - 1) / 64).is_some_and(|limb| limb >> ((places - 1) % 64) & 1 == 1);
    if half && (out[0] & 1 == 1 || limbs::has_bits_below(number, places - 1)) {
        limbs::increase(&mut out);
    }
    out
}

fn decimal(number: &[u64]) -> Vec<u8> {
    match limbs::trim(number) {
        [] => b"0".to_vec(),
        number => limbs::decimal(number).into_bytes(),
    }
}

/// `value * 10**places` as a whole number, if everything fits in 128 bits.
fn quickly_times_ten_to(value: f64, places: usize) -> Option<u128> {
    let (m, e) = split(value);
    if e >= 0 || e <= -128 || places > 22 {
        return None;
    }
    let exact = m as u128 * 10u128.pow(places as u32);
    let (whole, rest) = (exact >> -e, exact & ((1 << -e) - 1));
    let half = 1 << (-e - 1);
    Some(whole + (rest > half || rest == half && whole & 1 == 1) as u128)
}

/// `value * 10**places` as a whole number.
fn times_ten_to(value: f64, places: usize) -> Vec<u8> {
    let (m, e) = split(value);
    if let Some(mut left) = quickly_times_ten_to(value, places) {
        let mut out = vec![];
        while left > 0 || out.is_empty() {
            out.push(b'0' + (left % 10) as u8);
            left /= 10;
        }
        out.reverse();
        return out;
    }
    let mut number = vec![m];
    if e > 0 {
        number.resize(1 + (e as usize).div_ceil(64), 0);
        limbs::shift_left(&mut number, &[m], e as usize);
    }
    scale(&mut number, places);
    decimal(&halve(&number, (-e).max(0) as usize))
}

pub fn round_to(cx: &mut Context, value: f64, places: i64) -> f64 {
    let rounded = round(value, places);
    if rounded.is_infinite() && value.is_finite() {
        return cx.fail(Failure::RoundedTooLarge);
    }
    rounded
}

pub fn round_plain(_: &mut Context, value: f64, places: i64) -> f64 {
    round(value, places)
}

/// The float that is closest to `value` rounded to this many digits after the point.
fn round(value: f64, places: i64) -> f64 {
    // No float has more digits than this that matter after the point, or before it.
    const LAST: i64 = 323;
    const FIRST: i64 = -308;
    if !value.is_finite() || places > LAST {
        return value;
    }
    if places < FIRST {
        return 0.0f64.copysign(value);
    }
    let size = value.abs();
    let quick = usize::try_from(places).ok().and_then(|places| quickly_times_ten_to(size, places));
    let rounded = match quick {
        // Both of these are exact, so there is only one rounding.
        Some(whole) if whole < 1 << 53 => whole as f64 / 10u128.pow(places as u32) as f64,
        _ => {
            let digits =
                if places < 0 { over_ten_to(size, -places as i32) } else { times_ten_to(size, places as usize) };
            let text = format!("{}e{}", core::str::from_utf8(&digits).unwrap_or("0"), -places);
            text.parse().unwrap_or(size)
        }
    };
    rounded.copysign(value)
}

/// With this many digits after the point.
fn fixed(value: f64, places: usize, always_point: bool) -> Vec<u8> {
    // Every float has less than 1100 digits after the point.
    let exact = places.min(1100);
    let mut digits = times_ten_to(value, exact);
    if digits.len() <= exact {
        digits.splice(..0, core::iter::repeat_n(b'0', exact + 1 - digits.len()));
    }
    if places > 0 || always_point {
        digits.insert(digits.len() - exact, b'.');
    }
    digits.resize(digits.len() + places - exact, b'0');
    digits
}

/// The first digits, and the power of ten of the first one.
fn rounded(value: f64, count: usize) -> (Vec<u8>, i32) {
    if value == 0.0 {
        return (vec![b'0'; count], 0);
    }
    // No float has more digits than this.
    let exact = count.min(1100);
    let mut power = clib::floor(clib::log10(value)) as i32;
    loop {
        // The logarithm can be off by one, and rounding can add a digit.
        let places = exact as i32 - 1 - power;
        let mut digits = if places >= 0 { times_ten_to(value, places as usize) } else { over_ten_to(value, -places) };
        match digits.len() {
            size if size < exact => power -= 1,
            size if size > exact => {
                if digits[1..].iter().all(|&b| b == b'0') && digits[0] == b'1' {
                    digits.pop();
                    digits.resize(count, b'0');
                    return (digits, power + 1);
                }
                power += 1;
            }
            _ => {
                digits.resize(count, b'0');
                return (digits, power);
            }
        }
    }
}

/// `value / 10**power` as a whole number, rounded half to even.
fn over_ten_to(value: f64, power: i32) -> Vec<u8> {
    let (m, e) = split(value);
    let mut top = vec![0; 2 + e.max(0) as usize / 64];
    limbs::shift_left(&mut top, &[m], e.max(0) as usize);
    let mut bottom = vec![1];
    scale(&mut bottom, power as usize);
    if e < 0 {
        let bits = -e as usize;
        let mut larger = vec![0; bottom.len() + bits / 64 + 1];
        limbs::shift_left(&mut larger, &bottom, bits);
        bottom = larger;
    }
    let (top, bottom) = (limbs::trim(&top), limbs::trim(&bottom));
    let (mut quotient, mut rest) = (vec![0; (top.len() + 1).saturating_sub(bottom.len())], vec![]);
    limbs::divide(&mut quotient, &mut rest, top, bottom);
    quotient.push(0);
    let mut double = vec![0; rest.len() + 1];
    limbs::shift_left(&mut double, &rest, 1);
    let half = limbs::compare(limbs::trim(&double), bottom);
    if half.is_gt() || half.is_eq() && quotient[0] & 1 == 1 {
        limbs::increase(&mut quotient);
    }
    decimal(&quotient)
}

fn scientific(digits: &[u8], power: i32, always_point: bool) -> Vec<u8> {
    let mut out = vec![digits[0]];
    if digits.len() > 1 || always_point {
        out.push(b'.');
    }
    out.extend(&digits[1..]);
    out.extend(format!("e{}{:02}", if power < 0 { '-' } else { '+' }, power.unsigned_abs()).into_bytes());
    out
}

/// The shorter one of both notations. With `as_float`, the result can't be mistaken for an `int`.
fn general(value: f64, count: usize, keep_zeros: bool, as_float: bool) -> Vec<u8> {
    let (mut digits, power) = rounded(value, count);
    if !keep_zeros {
        let used = digits.iter().rposition(|&b| b != b'0').map_or(1, |last| last + 1);
        digits.truncate(used);
    }
    let most = count as i32 - as_float as i32;
    if power < -4 || power >= most {
        return scientific(&digits, power, keep_zeros);
    }
    let mut out = vec![];
    if power < 0 {
        out.extend(b"0.");
        out.resize((1 - power) as usize, b'0');
        out.extend(&digits);
        return out;
    }
    let point = power as usize + 1;
    if digits.len() <= point {
        digits.resize(point, b'0');
        out.extend(&digits);
        match (keep_zeros, as_float) {
            (_, true) => out.extend(b".0"),
            (true, _) => out.push(b'.'),
            _ => {}
        }
        return out;
    }
    out.extend(&digits[..point]);
    out.push(b'.');
    out.extend(&digits[point..]);
    out
}

pub fn format_text(cx: &mut Context, value: Text, how: i64, width: i64, precision: i64) {
    let format = Format::unpack(how);
    let length = usize::try_from(precision).map_or(value.length(), |most| most.min(value.length()));
    let shown = value.between(cx, 0, length);
    let missing = usize::try_from(width).unwrap_or(0).saturating_sub(length);
    let align = if format.align == 0 { b'<' } else { format.align };
    pad(cx, format, align, missing, |cx| cx.print_bytes(shown.as_bytes()));
}

/// Writes a text as a literal, like `repr` or `ascii`.
pub fn write_quoted(cx: &mut Context, value: &str, only_ascii: bool) {
    let quote = if value.contains('\'') && !value.contains('"') { b'"' } else { b'\'' };
    cx.print_bytes(&[quote]);
    // Characters that need no escape are written together.
    let (bytes, mut from) = (value.as_bytes(), 0);
    let mut at = 0;
    let is_plain = |byte: u8| matches!(byte, b' '..=b'~') && byte != quote && byte != b'\\';
    while at < bytes.len() {
        let byte = bytes[at];
        if is_plain(byte) {
            at += 1;
            continue;
        }
        if !byte.is_ascii() && !only_ascii {
            let printable = passing(&bytes[at..], is_plain, |code| PRINTABLE.has(code));
            if printable > 0 {
                at += printable;
                continue;
            }
        }
        let letter = value[at..].chars().next().unwrap_or_default();
        cx.print_bytes(&bytes[from..at]);
        escape(cx, letter);
        at += letter.len_utf8();
        from = at;
    }
    cx.print_bytes(&bytes[from..]);
    cx.print_bytes(&[quote]);
}

/// Writes the escape sequence of a character.
pub fn escape(cx: &mut Context, letter: char) {
    match letter {
        '\n' => cx.print_bytes(b"\\n"),
        '\r' => cx.print_bytes(b"\\r"),
        '\t' => cx.print_bytes(b"\\t"),
        '\\' | '\'' | '"' => cx.print_bytes(&[b'\\', letter as u8]),
        _ => write_code(cx, letter),
    }
}

/// Writes the escape sequence with the character's code point.
fn write_code(cx: &mut Context, letter: char) {
    let code = letter as u32;
    let (kind, digits) = match code {
        0..=0xFF => (b'x', 2),
        0x100..=0xFFFF => (b'u', 4),
        _ => (b'U', 8),
    };
    cx.print_bytes(&[b'\\', kind]);
    (0..digits).rev().for_each(|d| cx.print_bytes(&[digit_of((code >> (4 * d) & 15) as u8, 0)]));
}

pub fn print_quoted(cx: &mut Context, value: Text, how: i64) {
    if value.object().is_none() {
        return cx.print_bytes(b"None");
    }
    if how != ESCAPED {
        return write_quoted(cx, value.str(), how == QUOTED_ASCII);
    }
    for letter in value.str().chars() {
        if letter.is_ascii() { cx.print_bytes(&[letter as u8]) } else { write_code(cx, letter) }
    }
}

pub fn print_string(cx: &mut Context, value: Text, tail: u64) {
    cx.print_bytes(if value.object().is_none() { b"None" } else { value.str().as_bytes() });
    cx.print_bytes(&tail.to_le_bytes()[..(tail >> 56) as usize]);
}

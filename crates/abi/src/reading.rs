//! What Python accepts as a number, a file mode or an encoding. The runtime reads such texts while
//! a program runs, and the compiler as soon as it knows them.

use alloc::{format, string::String, vec::Vec};

/// Whether Python strips this character around a number and splits a text at it.
#[inline]
pub fn is_space(letter: char) -> bool {
    letter.is_whitespace() || matches!(letter, '\x1c'..='\x1f')
}

/// The sign (`true` for a minus), the digits without separators, and the base of a number, or
/// `None` if the text isn't one. Digits of other scripts have to be converted to ASCII before.
pub fn digits(text: &str, base: i64) -> Option<(bool, Vec<u8>, u32)> {
    // Most texts that aren't numbers are words.
    if base == 10 && text.bytes().any(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let text = text.trim_matches(is_space).as_bytes();
    let (negative, mut text) = match text {
        [b'-', rest @ ..] => (true, rest),
        [b'+', rest @ ..] => (false, rest),
        _ => (false, text),
    };
    let prefix = match text {
        [b'0', b'x' | b'X', ..] => 16,
        [b'0', b'o' | b'O', ..] => 8,
        [b'0', b'b' | b'B', ..] => 2,
        _ => 0,
    };
    let mut base = base;
    if prefix != 0 && (base == 0 || base == prefix) {
        (base, text) = (prefix, &text[2..]);
        text = text.strip_prefix(b"_").unwrap_or(text);
    } else if base == 0 {
        base = 10;
        // `012` is ambiguous, because it could be meant as an octal number.
        if text.first() == Some(&b'0') && text.iter().any(|b| !matches!(b, b'0' | b'_')) {
            return None;
        }
    }
    let mut after_digit = false;
    for &byte in text {
        let is_digit = (byte as char).is_digit(base as u32);
        if !is_digit && !(byte == b'_' && after_digit) {
            return None;
        }
        after_digit = is_digit;
    }
    let all = || text.iter().copied().filter(|&b| b != b'_').collect();
    after_digit.then(|| (negative, all(), base as u32))
}

/// Reads a float, or gives `None` if the text isn't one.
pub fn float(text: &str) -> Option<f64> {
    let trimmed = text.trim_matches(is_space);
    let bytes = trimmed.as_bytes();
    // `_` is only allowed between two digits.
    let is_digit = |at: Option<usize>| at.and_then(|at| bytes.get(at)).is_some_and(u8::is_ascii_digit);
    let separates = |(at, _): (usize, &u8)| is_digit(at.checked_sub(1)) && is_digit(Some(at + 1));
    if !bytes.iter().enumerate().filter(|(_, b)| **b == b'_').all(separates) {
        None
    } else if bytes.contains(&b'_') {
        trimmed.replace('_', "").parse().ok()
    } else {
        trimmed.parse().ok()
    }
}

/// The main letter of a file mode (`r`, `w`, `a` or `x`) and whether it has a `+`. Otherwise
/// CPython's error message, or `None` for a mode with bytes.
pub fn mode(mode: &str) -> Result<(char, bool), Option<String>> {
    let is_known = |c: char| "rwaxt+b".contains(c) && mode.matches(c).count() == 1;
    if !mode.chars().all(is_known) {
        return Err(Some(format!("invalid mode: '{mode}'")));
    }
    if mode.contains('b') && mode.contains('t') {
        return Err(Some("can't have text and binary mode at once".into()));
    }
    let mut kinds = mode.chars().filter(|c| "rwax".contains(*c));
    match (kinds.next(), kinds.next()) {
        (Some(_), None) if mode.contains('b') => Err(None),
        (Some(kind), None) => Ok((kind, mode.contains('+'))),
        (Some(_), Some(_)) => Err(Some("must have exactly one of create/read/write/append mode".into())),
        _ => Err(Some("Must have exactly one of create/read/write/append mode and at most one plus".into())),
    }
}

/// Whether a file in this encoding starts with a byte order mark, or `None` for an unknown
/// encoding.
pub fn encoding(name: &str) -> Option<bool> {
    match &*name.to_ascii_lowercase().replace(['-', ' '], "_") {
        "utf_8" | "utf8" | "u8" | "utf" => Some(false),
        "utf_8_sig" => Some(true),
        _ => None,
    }
}

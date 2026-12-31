//! The methods of `str`.
//!
//! What they say about letters and digits is the same as in CPython 3.15.

use crate::Context;
use crate::format::write_quoted;
use crate::lists::{Texts, no_memory};
use crate::marks::marks;
use crate::objects::{Ref, drop};
use crate::text::{
    Draft, Text, can_have, changed, characters, empty, find, find_last, new, part_of, start, text_of_part,
};
use crate::unicode::{
    ALPHA, CASED, Changes, DECIMAL, DIGIT, IN_NAME, LOWER, Letters, NUMERIC, PRINTABLE, STARTS_NAME, TITLE, TO_FOLD,
    TO_LOWER, TO_SWAPPED, TO_TITLE, TO_UPPER, UPPER, steps::all,
};
use crate::word::{self, Word};
use crate::{exports, limbs, text, unicode};
use alloc::{borrow::Cow, format, string::String, vec::Vec};
use core::cell::Cell;
use core::ops::Range;
use typhon_abi::Failure;
use typhon_abi::reading::{self, is_space};

/// The argument of a method, if there is one.
fn given(text: Text) -> Option<Text> {
    (!text.object().is_none()).then_some(text)
}

/// The part of a text between two indexes, and where it starts. A negative index counts from the
/// end. Returns `None` if the start is after the end.
fn window<'t>(cx: &mut Context, text: Text, start: i64, stop: i64) -> Option<(&'t str, usize)> {
    let length = text.length() as i64;
    let [start, stop] = [start, stop].map(|at| if at < 0 { (at + length).max(0) } else { at });
    let stop = stop.min(length);
    (start <= stop).then(|| (text.between(cx, start as usize, stop as usize), start as usize))
}

fn place(found: Option<(&str, usize)>, look: impl Fn(&str) -> Option<usize>) -> i64 {
    let at = found.and_then(|(text, start)| Some(start + characters(&text[..look(text)?])));
    at.map_or(-1, |at| at as i64)
}

pub fn find_part(cx: &mut Context, text: Text, part: Text, start: i64, stop: i64) -> i64 {
    place(window(cx, text, start, stop), |text| find(text, part.str()))
}

pub fn find_last_part(cx: &mut Context, text: Text, part: Text, start: i64, stop: i64) -> i64 {
    place(window(cx, text, start, stop), |text| find_last(text, part.str()))
}

pub fn has(_: &mut Context, text: Text, part: Text) -> i64 {
    find(text.str(), part.str()).is_some() as i64
}

pub fn not_true(cx: &mut Context, message: Text) {
    cx.fail_with(Failure::Assertion, String::from(message.str()))
}

pub fn count(cx: &mut Context, text: Text, part: Text, start: i64, stop: i64) -> i64 {
    let Some((mut text, _)) = window(cx, text, start, stop) else { return 0 };
    if part.size() == 0 {
        return characters(text) as i64 + 1;
    }
    if let &[letter] = part.str().as_bytes() {
        return marks(text.as_bytes(), |byte| byte == letter).count() as i64;
    }
    let mut count = 0;
    while let Some(at) = find(text, part.str()) {
        text = &text[at + part.size()..];
        count += 1;
    }
    count
}

pub fn starts(cx: &mut Context, text: Text, part: Text, start: i64, stop: i64) -> i64 {
    window(cx, text, start, stop).is_some_and(|(text, _)| text.starts_with(part.str())) as i64
}

pub fn ends(cx: &mut Context, text: Text, part: Text, start: i64, stop: i64) -> i64 {
    window(cx, text, start, stop).is_some_and(|(text, _)| text.ends_with(part.str())) as i64
}

pub fn strip(cx: &mut Context, text: Text, letters: Text, sides: i64) -> Ref {
    let letters = given(letters).map(Text::str);
    let goes = |letter: char| letters.map_or_else(|| is_space(letter), |letters| letters.contains(letter));
    let mut left = text.str();
    if sides & 1 != 0 {
        left = left.trim_start_matches(goes);
    }
    if sides & 2 != 0 {
        left = left.trim_end_matches(goes);
    }
    part_of(cx, text, left)
}

pub fn without_start(cx: &mut Context, text: Text, part: Text) -> Ref {
    part_of(cx, text, text.str().strip_prefix(part.str()).unwrap_or(text.str()))
}

pub fn without_end(cx: &mut Context, text: Text, part: Text) -> Ref {
    part_of(cx, text, text.str().strip_suffix(part.str()).unwrap_or(text.str()))
}

/// Collects parts of a text in a list.
struct Parts {
    text: Text,
    list: Texts,
}

impl Parts {
    fn new(cx: &mut Context, text: Text, shape: usize, room: usize) -> Option<Parts> {
        let Some(list) = Texts::new(cx, shape, room) else {
            no_memory(cx);
            return None;
        };
        Some(Parts { text, list })
    }

    #[inline]
    fn add(&mut self, cx: &mut Context, part: &str) {
        let item = text_of_part(cx, self.text, part);
        if !self.list.push(cx, item) {
            no_memory(cx);
        }
    }

    fn object(&self) -> Ref {
        self.list.list().object()
    }

    /// Whether another part can be added. A negative `most` is no limit.
    fn is_open(&self, most: i64) -> bool {
        most < 0 || (self.list.list().length() as i64) < most
    }
}

/// The characters of ASCII that [`is_space`] finds.
fn is_ascii_space(byte: u8) -> bool {
    byte.wrapping_sub(b'\t') <= b'\r' - b'\t' || byte.wrapping_sub(0x1C) <= b' ' - 0x1C
}

pub fn split(cx: &mut Context, text: Text, separator: Text, most: i64, shape: usize) -> Ref {
    let whole = text.str();
    let Some(separator) = given(separator) else {
        return if most < 0 && text.is_ascii() { words(cx, text, shape) } else { split_spaces(cx, text, most, shape) };
    };
    if let ([byte], true) = (separator.str().as_bytes(), most < 0) {
        let mut marks = marks(whole.as_bytes(), |other| other == *byte);
        // Counting them first saves memory, and moving the list to a larger place.
        let Some(mut parts) = Parts::new(cx, text, shape, marks.count_and_keep() + 1) else { return Ref::NONE };
        let mut start = 0;
        for at in marks {
            parts.add(cx, &whole[start..at]);
            start = at + 1;
        }
        parts.add(cx, &whole[start..]);
        return parts.object();
    }
    let Some(mut parts) = Parts::new(cx, text, shape, 0) else { return Ref::NONE };
    let mut left = whole;
    while parts.is_open(most)
        && let Some(at) = find(left, separator.str())
    {
        parts.add(cx, &left[..at]);
        left = &left[at + separator.size()..];
    }
    parts.add(cx, left);
    parts.object()
}

/// All words of a text in ASCII.
fn words(cx: &mut Context, text: Text, shape: usize) -> Ref {
    let whole = text.str();
    let Some(mut parts) = Parts::new(cx, text, shape, 0) else { return Ref::NONE };
    let mut start = 0;
    for at in marks(whole.as_bytes(), is_ascii_space) {
        if at > start {
            parts.add(cx, &whole[start..at]);
        }
        start = at + 1;
    }
    if start < whole.len() {
        parts.add(cx, &whole[start..]);
    }
    parts.object()
}

fn split_spaces(cx: &mut Context, text: Text, most: i64, shape: usize) -> Ref {
    let Some(mut parts) = Parts::new(cx, text, shape, 0) else { return Ref::NONE };
    let mut left = text.str();
    loop {
        left = left.trim_start_matches(is_space);
        if left.is_empty() {
            return parts.object();
        }
        let end = if parts.is_open(most) { left.find(is_space) } else { None };
        let (part, rest) = left.split_at(end.unwrap_or(left.len()));
        parts.add(cx, part);
        left = rest;
    }
}

pub fn split_last(cx: &mut Context, text: Text, separator: Text, most: i64, shape: usize) -> Ref {
    if most < 0 {
        return exports::TextSplit(cx, text, separator, most, shape);
    }
    let Some(mut parts) = Parts::new(cx, text, shape, 0) else { return Ref::NONE };
    let mut left = text.str();
    if let Some(separator) = given(separator) {
        while parts.is_open(most)
            && let Some(at) = find_last(left, separator.str())
        {
            parts.add(cx, &left[at + separator.size()..]);
            left = &left[..at];
        }
        parts.add(cx, left);
    } else {
        loop {
            left = left.trim_end_matches(is_space);
            if left.is_empty() {
                break;
            }
            let last = if parts.is_open(most) { left.rfind(is_space) } else { None };
            let at = last.map_or(0, |at| at + left[at..].chars().next().map_or(0, char::len_utf8));
            parts.add(cx, &left[at..]);
            left = &left[..at];
        }
    }
    exports::ListReverse(cx, parts.list.list());
    parts.object()
}

/// `error.args`, or nothing if one of them isn't a text. `shown` has the `repr` of all of them.
/// Without it, `text` is the only one, except for a `UnicodeError` of the runtime.
pub fn error_arguments(cx: &mut Context, text: Text, shown: Text, shape: usize) -> Ref {
    if shown.object().is_none() && text.str().starts_with('\'') && text.str().contains(" codec can't ") {
        return Ref::NONE;
    }
    let Some(mut parts) = Parts::new(cx, text, shape, 0) else { return Ref::NONE };
    let Some(shown) = given(shown) else {
        parts.add(cx, text.str());
        return parts.object();
    };
    let mut left = shown.str();
    while !left.is_empty() {
        let Some((part, rest)) = unquoted(left) else {
            drop(cx, parts.object());
            return Ref::NONE;
        };
        let item = new(cx, &[&part]);
        if !parts.list.push(cx, Text::of(item)) {
            no_memory(cx);
        }
        left = rest.strip_prefix(", ").unwrap_or(rest);
    }
    parts.object()
}

/// The text whose `repr` is at the start, and what comes after it.
fn unquoted(shown: &str) -> Option<(String, &str)> {
    let quote = shown.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let (mut text, mut left) = (String::new(), &shown[1..]);
    loop {
        let end = left.find([quote, '\\'])?;
        text.push_str(&left[..end]);
        let rest = &left[end + 1..];
        if left[end..].starts_with(quote) {
            return Some((text, rest));
        }
        let escaped = rest.chars().next()?;
        let digits = match escaped {
            'x' => 2,
            'u' => 4,
            'U' => 8,
            _ => 0,
        };
        text.push(match escaped {
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            _ if digits > 0 => char::from_u32(u32::from_str_radix(rest.get(1..1 + digits)?, 16).ok()?)?,
            other => other,
        });
        left = &rest[1 + digits..];
    }
}

pub fn lines(cx: &mut Context, text: Text, keep_ends: i64, shape: usize) -> Ref {
    let ends_line = |c: char| matches!(c, '\n'..='\r' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}');
    let Some(mut parts) = Parts::new(cx, text, shape, 0) else { return Ref::NONE };
    let mut left = text.str();
    if text.is_ascii() {
        let bytes = left.as_bytes();
        let mut start = 0;
        for at in marks(bytes, |byte| byte.wrapping_sub(b'\n') <= 3 || byte.wrapping_sub(0x1C) <= 2) {
            if at < start {
                // This is the second half of `\r\n`.
                continue;
            }
            let next = at + 1 + bytes[at..].starts_with(b"\r\n") as usize;
            parts.add(cx, &left[start..if keep_ends != 0 { next } else { at }]);
            start = next;
        }
        left = &left[start..];
    }
    while !left.is_empty() {
        let end = left.find(ends_line).unwrap_or(left.len());
        let rest = &left[end..];
        let size = if rest.starts_with("\r\n") { 2 } else { rest.chars().next().map_or(0, char::len_utf8) };
        parts.add(cx, &left[..if keep_ends != 0 { end + size } else { end }]);
        left = &rest[size..];
    }
    parts.object()
}

pub fn partition(cx: &mut Context, text: Text, separator: Text, last: i64) -> Ref {
    let whole = text.str();
    let found = if last != 0 { find_last(whole, separator.str()) } else { find(whole, separator.str()) };
    let (first, middle, rest) = match found {
        Some(at) => {
            let first = part_of(cx, text, &whole[..at]);
            (first, separator.object().keep(), part_of(cx, text, &whole[at + separator.size()..]))
        }
        None if last != 0 => (empty(), empty(), text.object().keep()),
        None => (text.object().keep(), empty(), empty()),
    };
    cx.give_more([middle, rest]);
    first
}

pub fn replace(cx: &mut Context, text: Text, old: Text, by: Text, most: i64) -> Ref {
    let (mut left, mut count) = (text.str(), if most < 0 { i64::MAX } else { most });
    let mut parts = Vec::new();
    while count > 0 {
        let at = match find(left, old.str()) {
            // An empty text is found before each character, and at the end.
            Some(_) if old.size() == 0 && !parts.is_empty() => match left.chars().next() {
                Some(letter) => letter.len_utf8(),
                None => break,
            },
            Some(at) => at,
            None => break,
        };
        parts.extend([&left[..at], by.str()]);
        left = &left[at + old.size()..];
        count -= 1;
    }
    if parts.is_empty() {
        return text.object().keep();
    }
    parts.push(left);
    new(cx, &parts)
}

pub fn pad(cx: &mut Context, text: Text, width: i64, fill: Text, sides: i64) -> Ref {
    let missing = usize::try_from(width).unwrap_or(0).saturating_sub(text.length());
    let before = match sides {
        1 => missing,
        2 => 0,
        // CPython puts the extra one on the left only if the width is odd too.
        _ => missing / 2 + (missing & width as usize & 1),
    };
    let fill = fill.str();
    if !can_have(cx, missing.saturating_mul(fill.len()).saturating_add(text.str().len())) {
        return Ref::NONE;
    }
    match missing {
        0 => text.object().keep(),
        _ => new(cx, &[&fill.repeat(before), text.str(), &fill.repeat(missing - before)]),
    }
}

pub fn zeros(cx: &mut Context, text: Text, width: i64) -> Ref {
    let missing = usize::try_from(width).unwrap_or(0).saturating_sub(text.length());
    if missing == 0 {
        return text.object().keep();
    }
    if !can_have(cx, missing.saturating_add(text.str().len())) {
        return Ref::NONE;
    }
    let sign = text.str().starts_with(['+', '-']) as usize;
    let (sign, rest) = text.str().split_at(sign);
    new(cx, &[sign, &"0".repeat(missing), rest])
}

pub fn expand_tabs(cx: &mut Context, text: Text, size: i64) -> Ref {
    if i32::try_from(size).is_err() {
        cx.fail::<()>(Failure::IntTooLarge);
        return Ref::NONE;
    }
    let (mut out, mut column) = (String::new(), 0);
    for letter in text.str().chars() {
        if letter == '\t' {
            let count = if size > 0 { size - column % size } else { 0 };
            (0..count).for_each(|_| out.push(' '));
            column += count;
            continue;
        }
        out.push(letter);
        column = if matches!(letter, '\n' | '\r') { 0 } else { column + 1 };
    }
    new(cx, &[&out])
}

pub fn upper(cx: &mut Context, text: Text) -> Ref {
    if text.is_ascii() {
        return text::mapped(cx, text, |byte| byte.to_ascii_uppercase());
    }
    change_by(cx, text, &TO_UPPER)
}

pub fn lower(cx: &mut Context, text: Text) -> Ref {
    if text.is_ascii() {
        return text::mapped(cx, text, |byte| byte.to_ascii_lowercase());
    }
    change_by(cx, text, &TO_LOWER)
}

/// For comparisons that ignore the case.
pub fn fold(cx: &mut Context, text: Text) -> Ref {
    if text.is_ascii() { lower(cx, text) } else { change_by(cx, text, &TO_FOLD) }
}

pub fn swap_case(cx: &mut Context, text: Text) -> Ref {
    if text.is_ascii() {
        return text::mapped(cx, text, |byte| TO_SWAPPED.of_ascii(byte));
    }
    change_by(cx, text, &TO_SWAPPED)
}

/// Makes the first letter large, and all others small.
pub fn capitalize(cx: &mut Context, text: Text) -> Ref {
    let first = text.str().chars().next().map_or(0, char::len_utf8);
    changed(cx, text, |cx, new| {
        change_part(cx, new, text, 0..first, &TO_TITLE)?;
        change_part(cx, new, text, first..text.size(), &TO_LOWER)
    })
}

fn change_by(cx: &mut Context, text: Text, changes: &Changes) -> Ref {
    changed(cx, text, |cx, new| change_part(cx, new, text, 0..text.size(), changes))
}

/// Adds a part of a text with each letter changed. All of them share this code.
#[inline(never)]
fn change_part(cx: &mut Context, new: &mut Draft, text: Text, part: Range<usize>, changes: &Changes) -> Option<()> {
    let start = part.start;
    let bytes = &text.str().as_bytes()[part];
    new.add_changed(cx, bytes, |byte| changes.of_ascii(byte), |code, at| changes.of(code, text.str(), start + at))
}

/// Makes the first letter of each word large, and all others small.
pub fn title(cx: &mut Context, text: Text) -> Ref {
    // The next letter is large if the one before isn't in a word.
    let in_word = Cell::new(false);
    let ascii = |byte: u8| {
        let is_letter = byte.is_ascii_alphabetic();
        let is_small = in_word.replace(is_letter);
        // Letters only differ from their other form in this bit.
        if is_letter { byte & !b' ' | u8::from(is_small) << 5 } else { byte }
    };
    changed(cx, text, |cx, new| {
        new.add_changed(
            cx,
            text.str().as_bytes(),
            ascii,
            #[inline(always)]
            |code, at| {
                let changes = if in_word.replace(CASED.has(code)) { &TO_LOWER } else { &TO_TITLE };
                changes.of(code, text.str(), at)
            },
        )
    })
}

/// Whether there are letters, and all of them pass a test.
#[inline(always)]
fn has_all(text: Text, ascii: impl Fn(u8) -> bool + Copy, other: impl Fn(u32) -> bool + Copy) -> i64 {
    (text.size() > 0 && all(text.str(), ascii, other)) as i64
}

/// Whether a letter is neither in the other case nor in title case. As a call, because its two looks
/// would otherwise be done in advance for each letter.
#[inline(never)]
fn has_no_case(code: u32, other: &Letters) -> bool {
    !other.has(code) && !TITLE.has(code)
}

/// Whether there are letters of one case, and none of the other one. Nearly all letters of a text
/// that has only one case need a single look at the first table.
#[inline(always)]
fn has_only(text: Text, case: (fn(&u8) -> bool, &Letters), other: (fn(&u8) -> bool, &Letters)) -> i64 {
    let fits = |code| case.1.has(code) || has_no_case(code, other.1);
    let has_other = !all(text.str(), |byte| !other.0(&byte), fits);
    let has_none = || all(text.str(), |byte| !case.0(&byte), |code| !case.1.has(code));
    (!has_other && !has_none()) as i64
}

pub fn is_alnum(_: &mut Context, text: Text) -> i64 {
    has_all(text, |byte| byte.is_ascii_alphanumeric(), |code| ALPHA.has(code) || NUMERIC.has(code))
}

pub fn is_alpha(_: &mut Context, text: Text) -> i64 {
    has_all(text, |byte| byte.is_ascii_alphabetic(), |code| ALPHA.has(code))
}

pub fn is_ascii(_: &mut Context, text: Text) -> i64 {
    text.is_ascii() as i64
}

pub fn is_decimal(_: &mut Context, text: Text) -> i64 {
    has_all(text, |byte| byte.is_ascii_digit(), |code| DECIMAL.has(code))
}

pub fn is_digit(_: &mut Context, text: Text) -> i64 {
    has_all(text, |byte| byte.is_ascii_digit(), |code| DIGIT.has(code))
}

pub fn is_identifier(_: &mut Context, text: Text) -> i64 {
    let starts_name = text.str().chars().next().is_some_and(|first| STARTS_NAME.has(first.into()));
    let in_name = |byte: u8| byte.is_ascii_alphanumeric() | (byte == b'_');
    if starts_name { has_all(text, in_name, |code| IN_NAME.has(code)) } else { 0 }
}

pub fn is_lower(_: &mut Context, text: Text) -> i64 {
    has_only(text, (u8::is_ascii_lowercase, &LOWER), (u8::is_ascii_uppercase, &UPPER))
}

pub fn is_numeric(_: &mut Context, text: Text) -> i64 {
    has_all(text, |byte| byte.is_ascii_digit(), |code| NUMERIC.has(code))
}

pub fn is_printable(_: &mut Context, text: Text) -> i64 {
    all(text.str(), |byte| matches!(byte, b' '..=b'~'), |code| PRINTABLE.has(code)) as i64
}

pub fn is_all_space(_: &mut Context, text: Text) -> i64 {
    (text.size() > 0 && text.str().chars().all(is_space)) as i64
}

/// Whether every word starts with its only uppercase letter.
pub fn is_title(_: &mut Context, text: Text) -> i64 {
    let (mut in_word, mut any) = (false, false);
    let fits = |letter: char| {
        let code = letter.into();
        let is_small = LOWER.has(code);
        let is_large = !is_small && (UPPER.has(code) || TITLE.has(code));
        let is_right = if in_word { !is_large } else { !is_small };
        in_word = is_large || is_small;
        any |= in_word;
        is_right
    };
    (text.str().chars().all(fits) && any) as i64
}

pub fn is_upper(_: &mut Context, text: Text) -> i64 {
    has_only(text, (u8::is_ascii_uppercase, &UPPER), (u8::is_ascii_lowercase, &LOWER))
}

/// Fails because `ord` got a text of another length.
pub fn not_one_letter(cx: &mut Context, length: i64) {
    let message = format!("ord() expected a character, but string of length {length} found");
    cx.fail_with(Failure::NotACharacter, message);
}

/// A text as an error message shows it.
pub fn quoted(cx: &mut Context, text: Text) -> String {
    start(cx);
    write_quoted(cx, text.str(), false);
    let shown = Text::of(exports::TextEnd(cx));
    let message = String::from(shown.str());
    drop(cx, shown.object());
    message
}

/// The same number with ASCII digits, whatever script it was written in.
fn plain_digits(text: &str) -> Cow<'_, str> {
    if text.is_ascii() {
        return text.into();
    }
    let plain = |letter| unicode::decimal(letter).map_or(letter, |digit| char::from(b'0' + digit));
    text.trim_matches(is_space).chars().map(plain).collect()
}

/// The bytes without ASCII whitespace around them.
fn trimmed(mut bytes: &[u8]) -> &[u8] {
    let is_space = |byte: u8| byte.is_ascii() && reading::is_space(byte as char);
    while let [first, rest @ ..] = bytes
        && is_space(*first)
    {
        bytes = rest;
    }
    while let [rest @ .., last] = bytes
        && is_space(*last)
    {
        bytes = rest;
    }
    bytes
}

/// The number for 1 to 8 digits, which are the lowest bytes of a word. Each step combines all
/// neighbors: digits, then numbers up to 99, then numbers up to 9999.
#[inline]
fn short_number(word: u64, size: usize) -> Option<i64> {
    const ZEROS: u64 = 0x3030_3030_3030_3030;
    const HIGH: u64 = 0xF0F0_F0F0_F0F0_F0F0;
    debug_assert!((1..=8).contains(&size));
    // The first digit is the lowest byte, so the shift puts more zeros in front of it.
    let digits = (word ^ ZEROS).wrapping_shl((8 * size as u32).wrapping_neg());
    // At this point, everything but a digit is above 9. Only a byte that is above 15 anyway carries
    // into the next one.
    if (digits | digits.wrapping_add(0x0606_0606_0606_0606)) & HIGH != 0 {
        return None;
    }
    let pairs = (digits.wrapping_mul(10 << 8 | 1) >> 8) & 0x00FF_00FF_00FF_00FF;
    let fours = (pairs.wrapping_mul(100 << 16 | 1) >> 16) & 0x0000_FFFF_0000_FFFF;
    Some((fours.wrapping_mul(10_000 << 32 | 1) >> 32) as i64)
}

pub fn to_int(cx: &mut Context, text: Text, base: i64, is_quiet: i64) -> i64 {
    // Almost all texts are short and decimal, with nothing but digits.
    if base == 10 && (1..=8).contains(&text.size()) {
        let (word, size) = (text.word(), text.size());
        let number = match word as u8 {
            b'0'..=b'9' => short_number(word, size),
            b'-' if size > 1 => short_number(word >> 8, size - 1).map(|number| -number),
            _ => None,
        };
        if let Some(number) = number {
            return number;
        }
        if is_quiet != 0 && is_word(word as u8, (word >> (8 * size - 8)) as u8) {
            cx.fail_quietly(Failure::NotANumber);
            return i64::MIN;
        }
    }
    any_int(cx, text, base, is_quiet != 0)
}

/// Most texts that aren't a number are words. This only looks at the first and the last byte.
fn is_word(first: u8, last: u8) -> bool {
    first.is_ascii_alphabetic() || last.is_ascii_alphabetic()
}

/// The same for all other texts. It isn't inlined, so that short texts don't pay for what it needs.
#[inline(never)]
fn any_int(cx: &mut Context, text: Text, base: i64, is_quiet: bool) -> i64 {
    let not_a_number = |cx: &mut Context| match is_quiet {
        true => cx.fail_quietly(Failure::NotANumber),
        false => cx.fail_about(Failure::NotANumber, no_number, text, base),
    };
    if base == 10 {
        let bytes = text.str().as_bytes();
        if let (Some(&first), Some(&last)) = (bytes.first(), bytes.last())
            && is_word(first, last)
        {
            not_a_number(cx);
            return i64::MIN;
        }
        // Many other texts come from a line, and still have spaces or the line break around them.
        let (sign, rest) = match trimmed(bytes) {
            [b'-', rest @ ..] => (-1, rest),
            rest => (1, rest),
        };
        if (1..=18).contains(&rest.len()) && rest.iter().all(u8::is_ascii_digit) {
            return sign * rest.iter().fold(0, |value, digit| 10 * value + i64::from(digit - b'0'));
        }
    }
    // Without a test for exceptions, the wide version finds out once more why this fails.
    if !matches!(base, 0 | 2..=36) {
        cx.fail::<()>(Failure::WrongBase);
        return i64::MIN;
    }
    let plain = if text.is_ascii() { text.str().into() } else { plain_digits(text.str()) };
    let Some((negative, digits, base)) = reading::digits(&plain, base) else {
        not_a_number(cx);
        return i64::MIN;
    };
    let mut value = 0i64;
    for digit in digits {
        let digit = (digit as char).to_digit(base).unwrap_or(0) as i64;
        let next = value.checked_mul(base as i64).and_then(|v| v.checked_sub(digit));
        let Some(next) = next else { return i64::MIN };
        value = next;
    }
    if negative { value } else { value.checked_neg().unwrap_or(i64::MIN) }
}

fn no_number(cx: &mut Context, text: Text, base: i64) -> String {
    // CPython cuts off long texts.
    let cut = text.between(cx, 0, text.length().min(200));
    let short = Text::of(new(cx, &[cut]));
    let shown = quoted(cx, short);
    drop(cx, short.object());
    let shown = if text.length() > 200 { String::from(&shown[..shown.len().min(200)]) } else { shown };
    format!("invalid literal for int() with base {base}: {shown}")
}

fn no_float(cx: &mut Context, text: Text, _: i64) -> String {
    format!("could not convert string to float: {}", quoted(cx, text))
}

pub fn to_word(cx: &mut Context, text: Text, base: i64) -> Word {
    if !matches!(base, 0 | 2..=36) {
        cx.fail::<()>(Failure::WrongBase);
        return Word::ZERO;
    }
    let Some((negative, digits, used)) = reading::digits(&plain_digits(text.str()), base) else {
        cx.fail_about(Failure::NotANumber, no_number, text, base);
        return Word::ZERO;
    };
    let most = cx.most_digits();
    if !used.is_power_of_two() && digits.len() > most {
        cx.fail_with(
            Failure::TooManyDigits,
            format!(
                "Exceeds the limit ({most} digits) for integer string conversion: value has {} digits; \
                 use sys.set_int_max_str_digits() to increase the limit",
                digits.len()
            ),
        );
        return Word::ZERO;
    }
    word::from_limbs(cx, &limbs::parse(&digits, used), negative)
}

pub fn to_float(cx: &mut Context, text: Text, is_quiet: i64) -> f64 {
    reading::float(&plain_digits(text.str())).unwrap_or_else(|| {
        match is_quiet {
            0 => cx.fail_about(Failure::NotAFloat, no_float, text, 0),
            _ => cx.fail_quietly(Failure::NotAFloat),
        }
        0.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Machine, lists::List};
    use typhon_abi::{Layout, Type};

    #[test]
    fn splitting_a_single_word_keeps_the_original_text() {
        let layouts = Layout::pack(&[Layout::Text, Layout::List(Type::Text)]);
        let mut machine = Machine::new(0, &layouts);
        let cx = machine.context();
        let word = Text::of(new(cx, &["unbroken"]));
        let parts = split(cx, word, Text::of(Ref::NONE), -1, 1);
        let list = List::of(cx, parts).expect("split returns a list");
        assert!(list.texts(cx) == [word]);
        drop(cx, parts);
        drop(cx, word.object());
    }
}

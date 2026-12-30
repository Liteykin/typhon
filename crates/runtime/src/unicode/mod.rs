//! What Python knows about letters outside of ASCII.
//!
//! The tables are small rather than fast: each is a list of numbers that is read from the start,
//! where the ASCII letters are.

pub mod letters;
#[rustfmt::skip]
mod tables;

use alloc::string::String;
pub use tables::*;

/// How some letters become others. A letter that isn't here stays the same, or becomes what another
/// table says.
pub struct Changes {
    ranges: &'static [u8],
    /// Letters that become several. Each one is followed by its result, and then a space.
    several: &'static str,
}

struct Numbers(&'static [u8]);

impl Iterator for Numbers {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let (mut value, mut shift) = (0, 0);
        loop {
            let (&byte, rest) = self.0.split_first()?;
            self.0 = rest;
            value |= u32::from(byte & 127) << shift;
            shift += 7;
            if byte < 128 {
                return Some(value);
            }
        }
    }
}

fn signed(value: u32) -> i32 {
    (value >> 1) as i32 ^ -((value & 1) as i32)
}

/// The index of a letter in its range of letters with a property. Returns `None` if it doesn't have
/// it.
fn place_in(table: &'static [u8], letter: char) -> Option<u32> {
    let (mut left, mut has) = (letter as u32, false);
    for run in Numbers(table) {
        if left < run {
            return has.then_some(left);
        }
        left -= run;
        has = !has;
    }
    has.then_some(left)
}

pub fn has(table: &'static [u8], letter: char) -> bool {
    place_in(table, letter).is_some()
}

/// The value of a decimal digit.
pub fn decimal(letter: char) -> Option<u8> {
    // Decimal digits always come in groups of ten.
    place_in(DECIMAL, letter).map(|place| (place % 10) as u8)
}

impl Changes {
    /// Adds what a letter becomes. Returns whether it is in this table.
    fn add(&self, letter: char, out: &mut String) -> bool {
        let (code, mut end) = (letter as i32, 0);
        let mut numbers = Numbers(self.ranges);
        while let Some(gap) = numbers.next() {
            let start = end + signed(gap);
            let mut next = || numbers.next().unwrap_or(1);
            let (count, step, add) = (next() as i32, next() as i32, signed(next()));
            end = start + (count - 1) * step;
            if (start..=end).contains(&code) && (code - start) % step == 0 {
                out.extend(char::from_u32((code + add) as u32));
                return true;
            }
        }
        let found = self.several.split(' ').find_map(|all| all.strip_prefix(letter));
        out.push_str(found.unwrap_or_default());
        found.is_some()
    }
}

pub fn add_upper(letter: char, out: &mut String) {
    if !TO_UPPER.add(letter, out) {
        out.push(letter);
    }
}

pub fn add_title(letter: char, out: &mut String) {
    if !TO_TITLE.add(letter, out) {
        add_upper(letter, out);
    }
}

pub fn add_fold(letter: char, out: &mut String) {
    if !TO_FOLD.add(letter, out) && !TO_LOWER.add(letter, out) {
        out.push(letter);
    }
}

/// Adds the lowercase form of the letter at a place in a text.
pub fn add_lower(text: &str, at: usize, letter: char, out: &mut String) {
    const SIGMA: char = '\u{3a3}';
    if letter == SIGMA {
        // It has another form at the end of a word.
        let is_cased = |found: Option<char>| found.is_some_and(|c| has(CASED, c));
        let before = text[..at].chars().rev().find(|&c| !has(IGNORED, c));
        let after = text[at + SIGMA.len_utf8()..].chars().find(|&c| !has(IGNORED, c));
        out.push(if is_cased(before) && !is_cased(after) { '\u{3c2}' } else { '\u{3c3}' });
    } else if !TO_LOWER.add(letter, out) {
        out.push(letter);
    }
}

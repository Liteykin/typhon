//! Goes through the bytes of a text in steps that are as large as possible: characters of ASCII in a
//! row, and letters in a row that have the same number of bytes in UTF-8.
//!
//! The functions that say what happens with a letter have to be inlined, because a call for each
//! letter takes longer than the rest.

use super::Change;
use core::array;

/// The ASCII characters at the start, or the first so many of them.
#[inline(always)]
pub fn ascii_in(rest: &[u8], most: usize) -> &[u8] {
    let near = &rest[..rest.len().min(most)];
    let (words, last) = near.as_chunks::<8>();
    for (index, &word) in words.iter().enumerate() {
        // The highest bit of a byte says that it isn't ASCII.
        let others = u64::from_le_bytes(word) & 0x8080_8080_8080_8080;
        if others != 0 {
            return &near[..index * 8 + others.trailing_zeros() as usize / 8];
        }
    }
    let count = last.iter().take_while(|byte| byte.is_ascii()).count();
    &near[..near.len() - last.len() + count]
}

/// The code of a letter. Returns `None` if it has another number of bytes.
#[inline(always)]
fn code_of<const SIZE: usize>(letter: &[u8; SIZE]) -> Option<u32> {
    let (first, others) = letter.split_first()?;
    // The first byte starts with a one for each byte, and then a zero.
    let code = others.iter().fold(u32::from(first & 0x7F >> SIZE), |code, byte| code << 6 | u32::from(byte & 63));
    (first.leading_ones() as usize == SIZE).then_some(code)
}

/// The letter with a code. Returns `None` if it has another number of bytes.
#[inline(always)]
fn letter_of<const SIZE: usize>(code: u32) -> Option<[u8; SIZE]> {
    if char::from_u32(code)?.len_utf8() != SIZE {
        return None;
    }
    let part = |at| (code >> (6 * (SIZE - 1 - at))) as u8;
    Some(array::from_fn(|at| if at == 0 { !(0xFF >> SIZE) | part(at) } else { 0x80 | part(at) & 63 }))
}

/// Whether all characters pass a test: `ascii` for a byte, and `other` for the code of a letter.
#[inline(always)]
pub fn all(text: &str, ascii: impl Fn(u8) -> bool + Copy, other: impl Fn(u32) -> bool + Copy) -> bool {
    let mut rest = text.as_bytes();
    while let Some(first) = rest.first() {
        let size = if first.is_ascii() {
            let bytes = ascii_in(rest, 64);
            // Without a way out in between, this handles many bytes at once.
            let failed = bytes.iter().fold(false, |failed, &byte| failed | !ascii(byte));
            if failed { 0 } else { bytes.len() }
        } else {
            passing(rest, ascii, other)
        };
        if size == 0 {
            return false;
        }
        rest = &rest[size..];
    }
    true
}

/// How many bytes the letters at the start have that pass a test and aren't ASCII, up to the first
/// one with another size. Single characters of ASCII between them, such as spaces, are a part of it
/// if they pass their own test.
#[inline(always)]
pub fn passing(rest: &[u8], ascii: impl Fn(u8) -> bool + Copy, other: impl Fn(u32) -> bool + Copy) -> usize {
    match rest.first() {
        Some(0xF0..) => passing_in::<4>(rest, ascii, other),
        Some(0xE0..) => passing_in::<3>(rest, ascii, other),
        _ => passing_in::<2>(rest, ascii, other),
    }
}

#[inline(always)]
fn passing_in<const SIZE: usize>(
    rest: &[u8],
    ascii: impl Fn(u8) -> bool + Copy,
    other: impl Fn(u32) -> bool + Copy,
) -> usize {
    let mut at = 0;
    loop {
        let passes = |letter: &&[u8; SIZE]| code_of(letter).is_some_and(other);
        at += rest[at..].as_chunks().0.iter().take_while(passes).count() * SIZE;
        match rest[at..] {
            [between, next, ..] if between.is_ascii() && !next.is_ascii() && ascii(between) => at += 1,
            _ => return at,
        }
    }
}

/// Letters that were changed.
pub struct Changed {
    /// Their number of bytes, which is the same before and after.
    pub size: usize,
    pub count: usize,
    /// How many bytes the letter after them has, and what it becomes, if that has another size.
    pub last: Option<(usize, Change)>,
}

/// Changes the letters at the start that have the same size, as long as they fit into the place for
/// them. `new` gets the code of a letter, and where it starts.
#[inline(always)]
pub fn change(rest: &[u8], to: &mut [u8], mut new: impl FnMut(u32, usize) -> Change) -> Changed {
    match rest.first() {
        Some(0xF0..) => change_all::<4>(rest, to, &mut new),
        Some(0xE0..) => change_all::<3>(rest, to, &mut new),
        _ => change_all::<2>(rest, to, new),
    }
}

#[inline(always)]
fn change_all<const SIZE: usize>(rest: &[u8], to: &mut [u8], mut new: impl FnMut(u32, usize) -> Change) -> Changed {
    let (mut count, mut last) = (0, None);
    for (letter, place) in rest.as_chunks::<SIZE>().0.iter().zip(to.as_chunks_mut::<SIZE>().0) {
        let Some(code) = code_of(letter) else { break };
        let change = new(code, count * SIZE);
        match change {
            Change::One(code) if let Some(letter) = letter_of(code) => *place = letter,
            _ => {
                last = Some((SIZE, change));
                break;
            }
        }
        count += 1;
    }
    Changed { size: count * SIZE, count, last }
}

//! Bytes as letters: Base16, Base32, Base64 and Base85, with any alphabet.
//!
//! Only data without surprises is read here, one whole group of letters after the other. The library
//! looks at everything else itself, and it knows the errors.

use crate::Context;
use crate::lists::List;
use crate::objects::Ref;
use crate::room::Room;
use crate::{bytes, text};

/// What a letter has as its place that isn't in the alphabet.
const NOWHERE: u8 = 255;

/// All pairs of letters, in the order of their numbers. Two letters at once are much faster.
fn pairs<const COUNT: usize>(alphabet: &[u8]) -> [[u8; 2]; COUNT] {
    let mut pairs = [[0; 2]; COUNT];
    for (row, &first) in pairs.chunks_exact_mut(alphabet.len()).zip(alphabet) {
        row.iter_mut().zip(alphabet).for_each(|(pair, &second)| *pair = [first, second]);
    }
    pairs
}

/// Writes groups of bytes as groups of letters. What is missing in the last group counts as zeros.
fn write<const BYTES: usize, const LETTERS: usize>(
    data: &[u8],
    out: &mut [u8],
    group: impl Fn([u8; BYTES]) -> [u8; LETTERS],
) {
    let (groups, rest) = data.as_chunks::<BYTES>();
    let (places, last) = out.as_chunks_mut::<LETTERS>();
    for (place, bytes) in places.iter_mut().zip(groups) {
        *place = group(*bytes);
    }
    if !rest.is_empty() {
        let mut bytes = [0; BYTES];
        bytes[..rest.len()].copy_from_slice(rest);
        last.copy_from_slice(&group(bytes)[..last.len()]);
    }
}

fn write_16(data: &[u8], out: &mut [u8], alphabet: &[u8]) {
    let gap = alphabet[10] - b'0' - 10;
    let letter = |part: u8| part + b'0' + if part > 9 { gap } else { 0 };
    write::<1, 2>(data, out, |[byte]| [letter(byte >> 4), letter(byte & 15)]);
}

fn write_32(data: &[u8], out: &mut [u8], alphabet: &[u8]) {
    let pairs = pairs::<1024>(alphabet).map(u16::from_le_bytes);
    write::<5, 8>(data, out, |[a, b, c, d, e]| {
        let all = u64::from_be_bytes([0, 0, 0, a, b, c, d, e]);
        let pair = |shift: u32| u64::from(pairs[(all >> shift) as usize % 1024]);
        (pair(30) | pair(20) << 16 | pair(10) << 32 | pair(0) << 48).to_le_bytes()
    });
}

fn write_64(data: &[u8], out: &mut [u8], alphabet: &[u8]) {
    let pairs = pairs::<4096>(alphabet).map(u16::from_le_bytes);
    write::<6, 8>(data, out, |[a, b, c, d, e, f]| {
        let all = u64::from_be_bytes([0, 0, a, b, c, d, e, f]);
        let pair = |shift: u32| u64::from(pairs[(all >> shift) as usize % 4096]);
        (pair(36) | pair(24) << 16 | pair(12) << 32 | pair(0) << 48).to_le_bytes()
    });
}

/// Four bytes as five letters.
fn group_of_85(pairs: &[[u8; 2]; 7225], bytes: [u8; 4]) -> [u8; 5] {
    let all = u32::from_be_bytes(bytes);
    let [_, a] = pairs[(all / 7225 / 7225) as usize];
    let [[b, c], [d, e]] = [all / 7225, all].map(|number| pairs[(number % 7225) as usize]);
    [a, b, c, d, e]
}

/// Writes a few bytes one letter after the other, because a table with all pairs isn't worth it.
fn write_few(data: &[u8], out: &mut [u8], alphabet: &[u8]) {
    let base = alphabet.len() as u64;
    let letter = |number: u64| alphabet[(number % base) as usize];
    match base {
        32 => write::<5, 8>(data, out, |[a, b, c, d, e]| {
            let all = u64::from_be_bytes([0, 0, 0, a, b, c, d, e]);
            core::array::from_fn(|at| letter(all >> (35 - 5 * at)))
        }),
        64 => write::<3, 4>(data, out, |[a, b, c]| {
            let all = u64::from_be_bytes([0, 0, 0, 0, 0, a, b, c]);
            core::array::from_fn(|at| letter(all >> (18 - 6 * at)))
        }),
        _ => write::<4, 5>(data, out, |bytes| {
            let all = u64::from(u32::from_be_bytes(bytes));
            core::array::from_fn(|at| letter(all / base.pow(4 - at as u32)))
        }),
    }
}

/// Writes bytes with the letters of an alphabet. If it is asked for, there are `=` up to the end
/// of the last group.
pub fn encode(cx: &mut Context, data: List, alphabet: List, is_padded: i64) -> Ref {
    let (data, alphabet) = (data.bytes(cx), alphabet.bytes(cx));
    // The numbers of bytes and letters in a group.
    let (group, letters) = match alphabet.len() {
        16 => (1, 2),
        32 => (5, 8),
        64 => (3, 4),
        _ => (4, 5),
    };
    let size = (letters * data.len()).div_ceil(group);
    let whole = if is_padded != 0 { size.next_multiple_of(letters) } else { size };
    bytes::new(cx, whole, |out| {
        let (out, padding) = out.split_at_mut(size);
        padding.fill(b'=');
        match alphabet.len() {
            16 => write_16(data, out, alphabet),
            _ if data.len() < 2048 => write_few(data, out, alphabet),
            32 => write_32(data, out, alphabet),
            64 => write_64(data, out, alphabet),
            _ => {
                let pairs = pairs(alphabet);
                write(data, out, |bytes| group_of_85(&pairs, bytes));
            }
        }
    })
}

/// Two digits for each byte, as text.
pub fn hex(cx: &mut Context, data: List) -> Ref {
    let data = data.bytes(cx);
    let write = |room: &mut Room| {
        let mut digits = [0; 256];
        for part in data.chunks(128) {
            let digits = &mut digits[..2 * part.len()];
            write_16(part, digits, b"0123456789abcdef");
            room.push(digits);
        }
        true
    };
    text::fill(cx, 2 * data.len(), write, |_| true).expect("digits are text")
}

/// Ascii85, where a `z` stands for four zeros, and a `y` for four spaces if it is asked for.
pub fn encode_ascii85(cx: &mut Context, data: List, alphabet: List, folds: i64) -> Ref {
    let (data, alphabet) = (data.bytes(cx), alphabet.bytes(cx));
    let spaces = if folds != 0 { *b"    " } else { [0; 4] };
    let (groups, rest) = data.as_chunks::<4>();
    let shorter = groups.iter().filter(|&&group| group == [0; 4] || group == spaces).count();
    bytes::new(cx, (5 * data.len()).div_ceil(4) - 4 * shorter, |out| {
        let (out, last) = out.split_at_mut(5 * groups.len() - 4 * shorter);
        if shorter == 0 && data.len() < 2048 {
            write_few(groups.as_flattened(), out, alphabet);
        } else {
            let pairs = pairs(alphabet);
            let mut at = 0;
            for &group in groups {
                if group == [0; 4] || group == spaces {
                    out[at] = if group == [0; 4] { b'z' } else { b'y' };
                    at += 1;
                } else {
                    out[at..][..5].copy_from_slice(&group_of_85(&pairs, group));
                    at += 5;
                }
            }
        }
        write_few(rest, last, alphabet);
    })
}

/// Where each letter is in an alphabet. For long data there are also four tables with what a letter
/// adds to a group of four of them, and with a high bit for all that isn't a letter.
pub fn places(cx: &mut Context, alphabet: List, is_long: i64) -> Ref {
    let alphabet = alphabet.bytes(cx);
    let bits = alphabet.len().ilog2();
    bytes::new(cx, if is_long == 0 { 256 } else { 256 + 4096 }, |out| {
        out[..256].fill(NOWHERE);
        for (place, &letter) in (0..).zip(alphabet) {
            out[letter as usize] = place;
        }
        let (places, tables) = out.split_at_mut(256);
        for (at, table) in tables.as_chunks_mut::<1024>().0.iter_mut().enumerate() {
            for (sum, &place) in table.as_chunks_mut().0.iter_mut().zip(&*places) {
                let place = if place == NOWHERE { 1 << 31 } else { u32::from(place) << (bits * (3 - at as u32)) };
                *sum = place.to_le_bytes();
            }
        }
    })
}

/// Reads groups of letters until one of them has something else in it. Returns their number.
fn read<const LETTERS: usize, const BYTES: usize>(
    data: &[u8],
    out: &mut [u8],
    group: impl Fn([u8; LETTERS]) -> Option<[u8; BYTES]>,
) -> usize {
    let (groups, places) = (data.as_chunks::<LETTERS>().0, out.as_chunks_mut::<BYTES>().0);
    for (number, (letters, place)) in groups.iter().zip(places).enumerate() {
        match group(*letters) {
            Some(bytes) => *place = bytes,
            None => return number * LETTERS,
        }
    }
    groups.len() * LETTERS
}

/// Reads letters that have up to six bits each.
fn read_bits<const LETTERS: usize, const BYTES: usize>(
    data: &[u8],
    out: &mut [u8],
    places: &[u8; 256],
    bits: u32,
) -> usize {
    read::<LETTERS, BYTES>(data, out, |letters| {
        let parts = letters.map(|letter| places[letter as usize]);
        let all = parts.iter().fold(0, |all: u64, &part| all << bits | u64::from(part));
        parts.iter().all(|&part| part != NOWHERE).then(|| last(all))
    })
}

/// The same with the tables for long data. It reads 16 letters at once, because the processor can
/// do much of that at the same time.
fn read_many<const LETTERS: usize, const BYTES: usize, const MANY: usize>(
    data: &[u8],
    out: &mut [u8],
    tables: &[[u8; 1024]; 4],
    bits: u32,
) -> usize {
    let tables = tables.each_ref().map(|table| table.as_chunks::<4>().0);
    let part = |at: usize, letter: u8| u32::from_le_bytes(tables[at][letter as usize]);
    read::<16, MANY>(data, out, |letters| {
        let (mut bytes, mut wrong) = ([0; MANY], 0);
        for (bytes, letters) in bytes.as_chunks_mut::<BYTES>().0.iter_mut().zip(letters.as_chunks::<LETTERS>().0) {
            let mut all = 0;
            for &[a, b, c, d] in letters.as_chunks().0 {
                let four = part(0, a) | part(1, b) | part(2, c) | part(3, d);
                all = all << (4 * bits) | u64::from(four);
                wrong |= four;
            }
            *bytes = last(all);
        }
        (wrong >> 31 == 0).then_some(bytes)
    })
}

/// The last bytes of a number.
fn last<const BYTES: usize>(number: u64) -> [u8; BYTES] {
    let bytes = number.to_be_bytes();
    core::array::from_fn(|at| bytes[8 - BYTES + at])
}

/// Reads as many whole groups of letters as it can, from one place on into another one. Returns
/// how many letters it has read.
pub fn decode(cx: &mut Context, base: i64, data: List, from: i64, places: List, to: List, at: i64) -> i64 {
    let data = &data.bytes(cx)[from as usize..];
    let (places, tables) = places.bytes(cx).split_first_chunk::<256>().expect("there is one for each byte");
    let out = &mut to.bytes_mut(cx)[at as usize..];
    let many = match (base, tables.as_chunks().0.first_chunk()) {
        (32, Some(tables)) => read_many::<8, 5, 10>(data, out, tables, 5),
        (64, Some(tables)) => read_many::<4, 3, 12>(data, out, tables, 6),
        _ => 0,
    };
    let (data, out) = (&data[many..], &mut out[many * base.ilog2() as usize / 8..]);
    let rest = match base {
        32 => read_bits::<8, 5>(data, out, places, 5),
        64 => read_bits::<4, 3>(data, out, places, 6),
        _ => read::<5, 4>(data, out, |letters| {
            let parts = letters.map(|letter| places[letter as usize]);
            let all = parts.iter().fold(0, |all: u64, &part| all * 85 + u64::from(part));
            let number = u32::try_from(all).ok()?;
            parts.iter().all(|&part| part != NOWHERE).then_some(number.to_be_bytes())
        }),
    };
    (many + rest) as i64
}

/// Reads as many pairs of hexadecimal digits as it can. Returns how many digits that were.
pub fn decode_hex(cx: &mut Context, data: List, from: i64, to: List, at: i64) -> i64 {
    fn pairs<const DIGITS: usize, const BYTES: usize>(digits: [u8; DIGITS]) -> Option<[u8; BYTES]> {
        let part = |digit: u8| {
            let (letter, digit) = ((digit | 32).wrapping_sub(b'a'), digit.wrapping_sub(b'0'));
            let letter = if letter < 6 { letter + 10 } else { NOWHERE };
            if digit < 10 { digit } else { letter }
        };
        let (mut bytes, mut all) = ([0; BYTES], 0);
        for (byte, &[high, low]) in bytes.iter_mut().zip(digits.as_chunks().0) {
            let (high, low) = (part(high), part(low));
            all |= high | low;
            *byte = high << 4 | low & 15;
        }
        (all < 16).then_some(bytes)
    }

    let data = &data.bytes(cx)[from as usize..];
    let out = &mut to.bytes_mut(cx)[at as usize..];
    let many = read(data, out, pairs::<64, 32>);
    (many + read(&data[many..], &mut out[many / 2..], pairs::<2, 1>)) as i64
}

/// Puts a letter between the lines of a text, which isn't empty. All of them have the same width,
/// but the first one can be shorter.
pub fn wrap(cx: &mut Context, text: List, first: i64, width: i64, end: i64) -> Ref {
    let (text, first, width) = (text.bytes(cx), first as usize, width as usize);
    bytes::new(cx, text.len() + (text.len() - first).div_ceil(width), |out| {
        let (line, out) = out.split_at_mut(first);
        line.copy_from_slice(&text[..first]);
        let (rest, end) = (&text[first..], end as u8);
        match width {
            2 => wrap_short::<2>(rest, out, end),
            4 => wrap_short::<4>(rest, out, end),
            8 => wrap_short::<8>(rest, out, end),
            _ => wrap_with(rest, out, end, width),
        }
    })
}

#[inline]
fn wrap_with(text: &[u8], out: &mut [u8], end: u8, width: usize) {
    for (line, from) in out.chunks_mut(width + 1).zip(text.chunks(width)) {
        line[0] = end;
        line[1..].copy_from_slice(from);
    }
}

/// The same for lines of a few letters, which the processor moves as a single number.
fn wrap_short<const WIDTH: usize>(text: &[u8], out: &mut [u8], end: u8) {
    let (lines, last) = text.as_chunks::<WIDTH>();
    let (out, out_last) = out.split_at_mut(lines.len() * (WIDTH + 1));
    for (line, from) in out.chunks_exact_mut(WIDTH + 1).zip(lines) {
        line[0] = end;
        line[1..].copy_from_slice(from);
    }
    wrap_with(last, out_last, end, WIDTH);
}

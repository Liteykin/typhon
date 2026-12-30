//! Unpacks a block: its letters, and the sequences that say where they and older data go.

use super::bits::Backward;
use super::states::{Codes, Counts, ReadTable, SYMBOLS};
use super::symbols::Letters;
use crate::bytes::{self, SPARE};

/// The most that a block has, unpacked.
pub const BLOCK: usize = 1 << 17;

/// Why a block can't be read. The numbers are what the library gets.
#[derive(Clone, Copy)]
pub enum Wrong {
    Data = -1,
    TooLong = -2,
    NoTable = -3,
}

/// What blocks keep for those after them.
#[repr(C)]
pub struct State {
    letters: Letters,
    counts: ReadTable,
    distances: ReadTable,
    lengths: ReadTable,
    pub repeats: [u32; 3],
    unpacked: [u8; BLOCK + SPARE],
}

const fn codes<const N: usize>(simple: usize, first: u32, bits: [u8; N]) -> Codes {
    let (mut starts, mut sizes, mut next, mut code) = ([0; SYMBOLS], [0; SYMBOLS], first, 0);
    while code < simple + N {
        starts[code] = next;
        sizes[code] = if code < simple { 0 } else { bits[code - simple] };
        next += 1 << sizes[code];
        code += 1;
    }
    (starts, sizes)
}

/// For how many letters come before a match, and for how long the match is.
pub const COUNTS: Codes = codes(16, 0, [1, 1, 1, 1, 2, 2, 3, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
pub const LENGTHS: Codes = codes(32, 3, [1, 1, 1, 1, 2, 2, 3, 3, 4, 4, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);

/// The code of a distance is how many bits it has behind the first one.
const DISTANCES: Codes = {
    let (mut starts, mut sizes, mut code) = ([0; SYMBOLS], [0; SYMBOLS], 0);
    while code < 32 {
        (starts[code], sizes[code]) = (1 << code, code as u8);
        code += 1;
    }
    (starts, sizes)
};
const CODES: [&Codes; 3] = [&COUNTS, &DISTANCES, &LENGTHS];

/// What is used if a block brings no counts: for the letters, the distances and the lengths.
pub const USUAL: [Counts; 3] = [
    Counts::new(
        [
            4, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 2, 1, 1, 1, 1, 1, -1, -1, -1,
            -1,
        ],
        6,
    ),
    Counts::new([1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1], 5),
    Counts::new(
        [
            1, 4, 3, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            1, 1, 1, 1, 1, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1, -1, -1,
        ],
        6,
    ),
];
/// How many symbols there are for each, and the largest number of bits for a state.
pub const LIMITS: [(usize, u32); 3] = [(36, 9), (32, 8), (53, 9)];

impl State {
    pub fn start(&mut self) {
        self.letters.forget();
        self.tables().into_iter().for_each(|table| table.is_set = 0);
        self.repeats = [1, 4, 8];
    }

    fn tables(&mut self) -> [&mut ReadTable; 3] {
        [&mut self.counts, &mut self.distances, &mut self.lengths]
    }

    /// The tables at the start of a dictionary. Returns how many bytes they took.
    pub fn read_tables(&mut self, data: &[u8]) -> Option<usize> {
        let mut at = self.letters.read(data)?;
        for kind in [1, 2, 0] {
            let (most, bits) = LIMITS[kind];
            let (counts, size) = Counts::read(&data[at..], most, bits)?;
            self.tables()[kind].set(&counts, CODES[kind]);
            at += size;
        }
        for repeat in &mut self.repeats {
            *repeat = u32::from_le_bytes(*data.get(at..)?.first_chunk()?);
            at += 4;
        }
        // They lead into the content behind them.
        let most = data.len() - at;
        self.repeats.iter().all(|&repeat| (1..=most).contains(&(repeat as usize))).then_some(at)
    }

    /// Unpacks a block to `at`, and returns how many bytes it has. That aren't more than `most`, and there
    /// is room for them and a few more. Everything before `at` is known.
    pub fn read(&mut self, data: &[u8], out: &mut [u8], at: usize, most: usize) -> Result<usize, Wrong> {
        let (letters, size) = self.read_letters(data, most)?;
        let data = &data[size..];
        let (&first, rest) = data.split_first().ok_or(Wrong::Data)?;
        let (count, rest) = match (first, rest) {
            (0, []) => (0, rest),
            (0, _) => return Err(Wrong::Data),
            (..128, _) => (usize::from(first), rest),
            (128..255, [low, rest @ ..]) => (usize::from(first - 128) << 8 | usize::from(*low), rest),
            (255, [low, high, rest @ ..]) => ((usize::from(*high) << 8 | usize::from(*low)) + 0x7F00, rest),
            _ => return Err(Wrong::Data),
        };
        if count == 0 {
            out[at..at + letters].copy_from_slice(&self.unpacked[..letters]);
            return Ok(letters);
        }
        let rest = self.set_tables(rest).ok_or(Wrong::Data)?;
        self.copy(rest, count, letters, out, at, most)
    }

    /// Returns how many letters there are, and how many bytes they took.
    fn read_letters(&mut self, data: &[u8], most: usize) -> Result<(usize, usize), Wrong> {
        let first = *data.first().ok_or(Wrong::Data)?;
        let number = |bytes: usize| {
            let bytes = data.get(..bytes)?;
            Some(bytes.iter().rev().fold(0, |all, &byte| all << 8 | usize::from(byte)))
        };
        let (kind, form) = (first & 3, first >> 2 & 3);
        if kind < 2 {
            let (head, shift) = [(1, 3), (2, 4), (1, 3), (3, 4)][usize::from(form)];
            let count = number(head).ok_or(Wrong::Data)? >> shift;
            let size = if kind == 0 { count } else { 1 };
            let given = data.get(head..head + size).filter(|_| count <= most).ok_or(Wrong::Data)?;
            match kind {
                0 => self.unpacked[..count].copy_from_slice(given),
                _ => self.unpacked[..count].fill(given[0]),
            }
            return Ok((count, head + size));
        }
        let (head, bits) = [(3, 10), (3, 10), (4, 14), (5, 18)][usize::from(form)];
        let sizes = number(head).ok_or(Wrong::Data)? >> 4;
        let (count, size) = (sizes % (1 << bits), sizes >> bits);
        let mut given = data.get(head..head + size).ok_or(Wrong::Data)?;
        if count > most || count == 0 {
            return Err(Wrong::Data);
        }
        if kind == 2 {
            let size = self.letters.read(given).ok_or(Wrong::Data)?;
            given = &given[size..];
        } else if !self.letters.is_set() {
            return Err(Wrong::NoTable);
        }
        let out = &mut self.unpacked[..count];
        let is_right = if form == 0 { self.letters.unpack(given, out) } else { self.letters.unpack_four(given, out) };
        is_right.map(|()| (count, head + size)).ok_or(Wrong::Data)
    }

    /// Sets the three tables, and returns the rest of the data.
    fn set_tables<'d>(&mut self, data: &'d [u8]) -> Option<&'d [u8]> {
        let (&modes, mut data) = data.split_first()?;
        if modes & 3 != 0 {
            return None;
        }
        for (kind, table) in self.tables().into_iter().enumerate() {
            let (most, bits) = LIMITS[kind];
            match modes >> (6 - 2 * kind) & 3 {
                0 => table.set(&USUAL[kind], CODES[kind]),
                1 => {
                    let (&symbol, rest) = data.split_first().filter(|(symbol, _)| usize::from(**symbol) < most)?;
                    table.set_single(symbol.into(), CODES[kind]);
                    data = rest;
                }
                2 => {
                    let (counts, size) = Counts::read(data, most, bits)?;
                    table.set(&counts, CODES[kind]);
                    data = &data[size..];
                }
                _ if table.is_set == 0 => return None,
                _ => {}
            }
        }
        Some(data)
    }

    /// Does what the sequences say.
    fn copy(
        &mut self,
        data: &[u8],
        count: usize,
        letters: usize,
        out: &mut [u8],
        at: usize,
        most: usize,
    ) -> Result<usize, Wrong> {
        let mut reader = Backward::new(data).ok_or(Wrong::Data)?;
        let [mut before, mut distance, mut length] =
            [&self.counts, &self.distances, &self.lengths].map(|table| reader.take(table.bits));
        let mut repeats = self.repeats.map(|repeat| repeat as usize);
        let (mut to, mut from, end) = (at, 0, at + most);
        for left in (0..count).rev() {
            let (many, far, long) =
                (self.counts.entry(before), self.distances.entry(distance), self.lengths.entry(length));
            let mut bits = reader.loaded();
            let next = (many, far, long);
            let (value, long) = (far.value(&mut bits), long.value(&mut bits));
            // The states need 26 bits at most, and most values are small.
            if far.more + next.2.more + many.more > 30 {
                reader.used(&bits);
                bits = reader.loaded();
            }
            let many = many.value(&mut bits);
            if left > 0 {
                before = next.0.next(&mut bits);
                length = next.2.next(&mut bits);
                distance = next.1.next(&mut bits);
            }
            reader.used(&bits);
            let far = if value > 3 {
                repeats = [value - 3, repeats[0], repeats[1]];
                value - 3
            } else {
                // Without letters, the last distance would only have made the last match longer.
                let which = value - 1 + usize::from(many == 0);
                let far = if which == 3 { repeats[0].wrapping_sub(1) } else { repeats[which] };
                if which > 0 {
                    repeats = [far, repeats[0], if which == 1 { repeats[2] } else { repeats[1] }];
                }
                far
            };
            if many + long > end - to {
                return Err(Wrong::TooLong);
            }
            if many > letters - from || far == 0 || far > to + many {
                return Err(Wrong::Data);
            }
            copy_letters(out, to, &self.unpacked, from, many);
            to += many;
            from += many;
            bytes::repeat(out, to, far, long);
            to += long;
        }
        if reader.left != 0 {
            return Err(Wrong::Data);
        }
        let rest = letters - from;
        if rest > end - to {
            return Err(Wrong::TooLong);
        }
        out[to..to + rest].copy_from_slice(&self.unpacked[from..letters]);
        self.repeats = repeats.map(|repeat| repeat as u32);
        Ok(to + rest - at)
    }
}

#[inline(always)]
fn copy_letters(out: &mut [u8], to: usize, letters: &[u8; BLOCK + SPARE], from: usize, count: usize) {
    if count <= 16 {
        out[to..to + 16].copy_from_slice(&letters[from..from + 16]);
    } else {
        out[to..to + count].copy_from_slice(&letters[from..from + count]);
    }
}

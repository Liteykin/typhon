//! The inner loops for data in the format `deflate`. The library does the rest.

use crate::Context;
use crate::bytes::{self, SPARE};
use crate::lists::{self, List};

/// How many bits of the data the first part of a table looks at. It leads to other parts for longer codes.
const LETTER_BITS: u32 = 11;
const DISTANCE_BITS: u32 = 8;

/// No match is longer.
const LONGEST: usize = 258;

/// What a code stands for: how many bits it has with those of its value behind it, how many without
/// them, its kind, and the smallest value.
#[derive(Clone, Copy)]
struct Entry(i64);

impl Entry {
    const LETTER: i64 = 0;
    const MATCH: i64 = 1;
    const END: i64 = 2;
    const WRONG: i64 = 3;
    /// Leads to a part of the table for so many bits.
    const PART: i64 = 4;

    fn new(kind: i64, value: usize, size: usize, more: usize) -> Entry {
        Entry((value << 16 | size << 6 | (size + more)) as i64 | kind << 12)
    }

    /// The symbol of an alphabet: of sizes, of letters and lengths, or of distances.
    fn of(alphabet: i64, symbol: usize, size: usize) -> Entry {
        let (kind, value, more) = match (alphabet, symbol) {
            (1, 256) => (Entry::END, 0, 0),
            (1, 285) => (Entry::MATCH, LONGEST, 0),
            (1, 257..285) => {
                let more = (symbol - 257).saturating_sub(4) / 4;
                let within = if more == 0 { symbol - 257 } else { 4 + (symbol - 257) % 4 };
                (Entry::MATCH, 3 + (within << more), more)
            }
            (2, ..30) => {
                let more = symbol.saturating_sub(2) / 2;
                let within = if more == 0 { symbol } else { 2 + symbol % 2 };
                (Entry::MATCH, 1 + (within << more), more)
            }
            (1, 286..) | (2, _) => (Entry::WRONG, 0, 0),
            _ => (Entry::LETTER, symbol, 0),
        };
        Entry::new(kind, value, size, more)
    }

    #[inline(always)]
    fn kind(self) -> i64 {
        self.0 >> 12 & 7
    }

    #[inline(always)]
    fn bits(self) -> u32 {
        (self.0 & 63) as u32
    }

    /// The value, whose lowest bits are in the data.
    #[inline(always)]
    fn value(self, hold: u64) -> usize {
        let size = self.0 as u64 >> 6 & 63;
        (self.0 >> 16) as usize + ((hold & !(u64::MAX << self.bits())) >> size) as usize
    }
}

/// Fills a table for codes of these sizes. Returns -1 if there are too many codes, 0 if all bits stand
/// for something, and otherwise 1 for no code, 2 for a single one of one bit, and 3 for others.
pub fn table(cx: &mut Context, sizes: List, alphabet: i64, first_bits: i64, table: List) -> i64 {
    let sizes = sizes.ints(cx);
    let table = table.numbers_mut(cx);
    let mut count = [0; 16];
    for &size in sizes {
        count[size as usize] += 1;
    }
    count[0] = 0;
    let longest = count.iter().rposition(|&count| count > 0).unwrap_or(0);
    // The first code of each size, and where its symbol is among all that are sorted by size.
    let (mut code, mut place) = ([0_u32; 17], [0; 17]);
    let mut left = 1_i32;
    for size in 1..16 {
        left = 2 * left - count[size];
        if left < 0 {
            return -1;
        }
        code[size + 1] = (code[size] + count[size] as u32) << 1;
        place[size + 1] = place[size] + count[size] as usize;
    }
    let mut sorted = [0_u16; 288];
    let mut next = place;
    for (symbol, &size) in (0..).zip(sizes) {
        if size > 0 {
            sorted[next[size as usize]] = symbol;
            next[size as usize] += 1;
        }
    }
    let first_bits = first_bits as usize;
    let (first, mask) = (1 << first_bits, (1 << first_bits) - 1);
    table.fill(Entry::new(Entry::WRONG, 0, 1, 0).0);
    let (mut free, mut start, mut bits, mut known) = (first, 0, 0, usize::MAX);
    for size in 1..=longest {
        for index in 0..count[size] as usize {
            // The bits of a code come in the opposite order.
            let code = ((code[size] + index as u32).reverse_bits() >> (32 - size)) as usize;
            let entry = Entry::of(alphabet, sorted[place[size] + index].into(), size).0;
            if size <= first_bits {
                table[code..first].iter_mut().step_by(1 << size).for_each(|place| *place = entry);
                continue;
            }
            if code & mask != known {
                // This part gets all codes that begin with the same bits, up to the longest of them.
                known = code & mask;
                bits = size - first_bits;
                let mut room = (1 << bits) - (count[size] - index as i32);
                while room > 0 && first_bits + bits < longest {
                    bits += 1;
                    room = 2 * room - count[first_bits + bits];
                }
                start = free;
                free += 1 << bits;
                table[known] = (start << 16 | bits) as i64 | Entry::PART << 12;
            }
            let part = &mut table[start..start + (1 << bits)];
            part[code >> first_bits..].iter_mut().step_by(1 << (size - first_bits)).for_each(|place| *place = entry);
        }
    }
    match (left, longest) {
        (0, _) => 0,
        (_, 0) => 1,
        (_, 1) => 2,
        _ => 3,
    }
}

/// Why `symbols` stops.
#[derive(Clone, Copy, PartialEq)]
enum Stop {
    /// There isn't enough input or room to go on without looking at each byte.
    Near = 0,
    Block = 1,
    Letter = 2,
    Distance = 3,
    TooFar = 4,
    Room = 5,
}

struct Reader<'r> {
    data: &'r [u8],
    at: usize,
    /// The next bits of the data, and how many of them count.
    hold: u64,
    held: u32,
}

impl Reader<'_> {
    /// After this, there are at least 56 bits.
    #[inline(always)]
    fn load(&mut self) {
        let word = self.data[self.at..].first_chunk().map_or(0, |bytes| u64::from_le_bytes(*bytes));
        self.hold |= word << self.held;
        self.at += (63 - self.held) as usize / 8;
        self.held |= 56;
    }

    #[inline(always)]
    fn entry<const FIRST: usize>(&self, first: &[i64; FIRST]) -> Entry {
        Entry(first[self.hold as usize % FIRST])
    }

    /// Finds what a longer code stands for.
    #[inline(always)]
    fn longer<const FIRST: usize>(&self, entry: Entry, table: &[i64]) -> Entry {
        if entry.kind() != Entry::PART {
            return entry;
        }
        let rest = (self.hold as usize / FIRST) & !(usize::MAX << entry.bits());
        Entry(table[(entry.0 >> 16) as usize + rest])
    }

    #[inline(always)]
    fn take(&mut self, entry: Entry) {
        self.hold >>= entry.bits();
        self.held -= entry.bits();
    }

    /// Reads symbols until there isn't enough of something. Returns where the next byte goes.
    #[inline(always)]
    fn read(&mut self, out: &mut [u8], mut to: usize, end: usize, lowest: usize, tables: [&[i64]; 2]) -> (usize, Stop) {
        let first = tables[0].first_chunk::<{ 1 << LETTER_BITS }>().expect("the library makes this table");
        let near = tables[1].first_chunk::<{ 1 << DISTANCE_BITS }>().expect("the library makes this table");
        let last = self.data.len().saturating_sub(16);
        loop {
            if self.at >= last {
                return (to, Stop::Near);
            }
            if to >= end {
                return (to, Stop::Room);
            }
            self.load();
            let mut entry = self.entry(first);
            if entry.kind() == Entry::LETTER {
                // Most letters come in groups. Two short codes and a whole match need no more than there is.
                for _ in 0..2 {
                    out[to] = (entry.0 >> 16) as u8;
                    to += 1;
                    self.take(entry);
                    entry = self.entry(first);
                    if entry.kind() != Entry::LETTER {
                        break;
                    }
                }
                self.load();
            }
            entry = self.longer::<{ 1 << LETTER_BITS }>(entry, tables[0]);
            match entry.kind() {
                Entry::MATCH => {}
                Entry::LETTER => {
                    out[to] = (entry.0 >> 16) as u8;
                    to += 1;
                    self.take(entry);
                    continue;
                }
                Entry::END => {
                    self.take(entry);
                    return (to, Stop::Block);
                }
                _ => return (to, Stop::Letter),
            }
            let length = entry.value(self.hold);
            self.take(entry);
            let entry = self.longer::<{ 1 << DISTANCE_BITS }>(self.entry(near), tables[1]);
            if entry.kind() != Entry::MATCH {
                return (to, Stop::Distance);
            }
            let distance = entry.value(self.hold);
            self.take(entry);
            if distance > to - lowest {
                return (to, Stop::TooFar);
            }
            bytes::repeat(out, to, distance, length);
            to += length;
        }
    }
}

/// Unpacks symbols as long as there is enough of everything. The numbers are the next bits and how many
/// they are, the place in the data, how long the output can get, and where matches can begin.
pub fn symbols(cx: &mut Context, numbers: List, data: List, out: List, letters: List, distances: List) -> i64 {
    let (data, tables) = (data.bytes(cx), [letters.ints(cx), distances.ints(cx)]);
    let &[hold, held, at, most, lowest] = numbers.ints(cx) else { unreachable!("the library has five numbers") };
    let mut reader = Reader { data, at: at as usize, hold: hold as u64, held: held as u32 };
    let (mut to, mut stop) = (out.length(), Stop::Room);
    while stop == Stop::Room {
        // Three letters and a match at once can go beyond the last place where they begin.
        let guess = (4 * (data.len() - reader.at)).clamp(4 * LONGEST, 1 << 16);
        let room = guess.min((most as usize).saturating_sub(to)).saturating_sub(LONGEST + 3);
        if room == 0 {
            stop = Stop::Near;
            break;
        }
        if !lists::resize(cx, out, to + room + LONGEST + 3 + SPARE) {
            return 0;
        }
        (to, stop) = reader.read(out.bytes_mut(cx), to, to + room, lowest as usize, tables);
        out.cut(cx, to);
    }
    // Whole bytes that nobody used are input again.
    let unused = (reader.held as usize / 8).min(reader.at);
    let held = reader.held - 8 * unused as u32;
    let hold = reader.hold & !(u64::MAX << held);
    numbers.numbers_mut(cx)[..3].copy_from_slice(&[hold as i64, held.into(), (reader.at - unused) as i64]);
    stop as i64
}

/// Looks for a longer match among the places with the same hash, from the last one on. Returns the length
/// of the best one, and where it is if it is longer than `best`. The limits are how many places it looks at, and
/// below that the length that is enough.
pub fn longest(cx: &mut Context, window: List, before: List, start: i64, at: i64, best: i64, limits: i64) -> i64 {
    let (window, before) = (window.bytes(cx), before.ints(cx));
    let mask = before.len() - 1;
    let (start, mut at, mut best) = (start as usize, at as usize, best as usize);
    let (mut looks, enough) = (limits >> 16, limits as usize & 0xFFFF);
    let lowest = (start + LONGEST + 4).saturating_sub(before.len());
    let here = &window[start..start + LONGEST + 8];
    let pair = |bytes: &[u8], at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let (first, mut last) = (pair(here, 0), pair(here, best - 1));
    let mut found = 0;
    loop {
        let there = &window[at..at + LONGEST + 8];
        if pair(there, best - 1) == last && pair(there, 0) == first {
            let length = bytes::same(there, here, 2, LONGEST);
            if length > best {
                (found, best) = (at, length);
                if length >= enough {
                    break;
                }
                last = pair(here, best - 1);
            }
        }
        at = before[at & mask] as usize;
        looks -= 1;
        if at <= lowest || looks == 0 {
            break;
        }
    }
    (found << 16 | best) as i64
}

/// Splits a length or a distance, counted from its smallest value on, into its code and the lowest bits, of
/// which there are so many. A code stands for one of `2^step` parts of the numbers with the same highest bit.
#[inline(always)]
fn split(value: u32, step: u32) -> (usize, u32, u32) {
    let more = (31 - (value | 1 << step).leading_zeros()) - step;
    ((((more << step) + (value >> more)) as usize), value & !(u32::MAX << more), more)
}

/// The codes and the lowest bits for a match.
#[inline(always)]
fn parts(symbol: i64) -> [(usize, u32, u32); 2] {
    let length = (symbol as u32 & 0xFFFF) - 3;
    let (code, low, more) = if length == LONGEST as u32 - 3 { (28, 0, 0) } else { split(length, 2) };
    let (distance, near, extra) = split((symbol >> 16) as u32 - 1, 1);
    [(257 + code, low, more), (DISTANCES + distance, near, extra)]
}

/// Where the codes for distances start, among all codes.
const DISTANCES: usize = 286;

/// Counts how often a block uses each code. A symbol is a letter, or a length with a distance above it.
pub fn uses(cx: &mut Context, symbols: List, uses: List) {
    let mut counts = [0; DISTANCES + 30];
    counts[256] = 1;
    for &symbol in symbols.ints(cx) {
        if symbol >> 16 == 0 {
            counts[symbol as usize] += 1;
        } else {
            parts(symbol).iter().for_each(|&(code, ..)| counts[code] += 1);
        }
    }
    uses.numbers_mut(cx).copy_from_slice(&counts);
}

/// Writes the codes of a block, which have their size in the lowest eight bits. The numbers are the bits that
/// don't fill a byte yet, and how many they are.
pub fn write(cx: &mut Context, numbers: List, symbols: List, codes: List, out: List) {
    let (symbols, codes) = (symbols.ints(cx), codes.ints(cx));
    let &[hold, held] = numbers.ints(cx) else { unreachable!("the library has two numbers") };
    let (mut hold, mut held, mut to) = (hold as u64, held as u32, out.length());
    // A match has 48 bits at most, and whole words are written.
    if !lists::resize(cx, out, to + 6 * symbols.len() + 8) {
        return;
    }
    let bytes = out.bytes_mut(cx);
    for &symbol in symbols {
        let mut add = |value: i64, size: i64| {
            hold |= (value as u64) << held;
            held += size as u32;
        };
        if symbol >> 16 == 0 {
            add(codes[symbol as usize] >> 8, codes[symbol as usize] & 255);
        } else {
            for (code, low, more) in parts(symbol) {
                add(codes[code] >> 8, codes[code] & 255);
                add(low.into(), more.into());
            }
        }
        bytes[to..to + 8].copy_from_slice(&hold.to_le_bytes());
        to += held as usize / 8;
        hold >>= held & !7;
        held &= 7;
    }
    out.cut(cx, to);
    numbers.numbers_mut(cx).copy_from_slice(&[hold as i64, held.into()]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_have_the_values_of_the_format() {
        for (value, code) in
            [(3, 257), (10, 264), (11, 265), (12, 265), (13, 266), (114, 279), (115, 280), (257, 284), (258, 285)]
        {
            assert_eq!(parts(1 << 16 | value)[0].0, code);
        }
        for value in 1..=32768 {
            let [_, (code, low, more)] = parts(value << 16 | 3);
            let entry = Entry::of(2, code - DISTANCES, 0);
            assert_eq!((entry.bits(), entry.value(low.into())), (more, value as usize));
        }
        for value in 3..=258 {
            let [(code, low, more), _] = parts(1 << 16 | value);
            let entry = Entry::of(1, code, 0);
            assert_eq!((entry.bits(), entry.value(low.into())), (more, value as usize));
        }
    }
}

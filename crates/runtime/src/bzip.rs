//! The inner loops for data in the format of `bzip2`. The library does the rest.

use crate::Context;
use crate::checksums;
use crate::lists::{self, List};
use crate::plain::as_plain;
use crate::rotations;

/// How many bits of a code are looked up at once.
const QUICK_BITS: usize = 10;
const QUICK: usize = 1 << QUICK_BITS;
/// The longest code that a block can have.
const LONGEST: usize = 20;
/// The most different symbols: 256 bytes, two digits for runs and the end, without the byte in front.
const SYMBOLS: usize = 258;
/// How many symbols in a row have the same table.
const GROUP: usize = 50;

/// The checksum for more data, with all of its bits in the opposite order.
fn checksum(now: u32, data: &[u8]) -> u32 {
    let mut turned = [0; 1024];
    data.chunks(turned.len()).fold(now, |now, part| {
        for (to, byte) in turned.iter_mut().zip(part) {
            *to = byte.reverse_bits();
        }
        checksums::crc32(now, &turned[..part.len()])
    })
}

/// Moves the byte at an index to the front.
#[inline(always)]
fn to_front(recent: &mut [u8; 256], at: usize) -> u8 {
    let byte = recent[at];
    if let Some(low) = recent.first_chunk_mut::<16>().filter(|_| at < 15) {
        let all = u128::from_le_bytes(*low);
        let kept = u128::MAX << (8 * at + 8);
        *low = (all & kept | all << 8 & !kept | u128::from(byte)).to_le_bytes();
    } else {
        recent.copy_within(..at, 1);
        recent[0] = byte;
    }
    byte
}

/// Adds data to a block until it has `most` bytes, and returns whether it does. Four of the same come with
/// the number of those that follow. The numbers are the place in the data, the last byte, how often it was
/// there, and the checksum of everything before it.
pub fn runs(cx: &mut Context, numbers: List, data: List, block: List, most: i64, is_last: i64) -> i64 {
    let data = data.bytes(cx);
    let &[start, first, carried, sum] = numbers.ints(cx) else { unreachable!("the library has four numbers") };
    let (mut at, mut byte, mut run) = (start as usize, first as u8, carried as usize);
    let (mut to, most) = (block.length(), most as usize);
    let rest = data.len() - at;
    if !lists::resize(cx, block, (to + rest + rest / 4 + 10).min(most.max(to) + 10)) {
        return 0;
    }
    let out = block.bytes_mut(cx);
    let mut end_run = |byte: u8, run: usize| {
        let shown = run.min(4);
        out[to..to + shown].fill(byte);
        to += shown;
        if run >= 4 {
            out[to] = (run - 4) as u8;
            to += 1;
        }
        to >= most
    };
    let mut is_full = false;
    while !is_full && let Some(&next) = data.get(at) {
        at += 1;
        if next == byte && 0 < run && run < 255 {
            run += 1;
        } else {
            is_full = end_run(byte, run);
            (byte, run) = (next, 1);
        }
    }
    if !is_full && is_last != 0 {
        end_run(byte, run);
        run = 0;
    }
    // The last run isn't over, and the first one can be from the data before this.
    let mut sum = sum as u32;
    let done = carried as usize + at - start as usize - run;
    if done > 0 {
        sum = checksum(sum, &[first as u8; 255][..carried as usize]);
        sum = checksum(sum, &data[start as usize..][..done - carried as usize]);
    }
    block.cut(cx, to);
    numbers.numbers_mut(cx).copy_from_slice(&[at as i64, byte.into(), run as i64, sum.into()]);
    is_full.into()
}

/// Sorts all rotations of a block, and changes it to their last bytes. Returns the place of the block itself.
/// `room` has four bytes for each number that sorting needs.
pub fn turn(cx: &mut Context, block: List, room: List) -> i64 {
    let size = block.length();
    if !lists::resize(cx, block, size + rotations::MORE) {
        return 0;
    }
    let bytes = block.bytes_mut(cx);
    (size..bytes.len()).for_each(|at| bytes[at] = bytes[at - size]);
    let data = block.bytes(cx);
    let (order, rest) = as_plain(room.bytes_mut(cx)).split_at_mut(size);
    rotations::sort(data, order, rest);
    let mut first = 0;
    for (at, entry) in order.iter_mut().enumerate() {
        if *entry == 0 {
            first = at;
        }
        *entry = data[(*entry as usize).checked_sub(1).unwrap_or(size - 1)].into();
    }
    block.cut(cx, size);
    let last = room.bytes(cx).as_chunks::<4>().0;
    for (to, entry) in block.bytes_mut(cx).iter_mut().zip(last) {
        *to = u32::from_ne_bytes(*entry) as u8;
    }
    first as i64
}

/// Writes how often the byte was there, as digits with the values 1 and 2.
fn digits(symbols: &mut [i64], to: &mut usize, mut zeros: usize) {
    while zeros > 0 {
        symbols[*to] = i64::from(zeros % 2 == 0);
        *to += 1;
        zeros = (zeros - 1) / 2;
    }
}

/// Says how long ago each byte was there, and ends with a symbol of its own. The uses are first those
/// of the 256 bytes, and then those of the symbols.
pub fn front(cx: &mut Context, block: List, symbols: List, uses: List) {
    let data = block.bytes(cx);
    let mut counts = [0; 256 + SYMBOLS];
    data.iter().for_each(|&byte| counts[usize::from(byte)] += 1);
    let (mut recent, mut end) = ([0; 256], 0);
    for byte in 0..=255 {
        if counts[usize::from(byte)] > 0 {
            recent[end] = byte;
            end += 1;
        }
    }
    let out = symbols.numbers_mut(cx);
    let (mut to, mut zeros) = (0, 0);
    for &byte in data {
        if byte == recent[0] {
            zeros += 1;
            continue;
        }
        digits(out, &mut to, zeros);
        zeros = 0;
        let at = recent.iter().position(|&other| other == byte).expect("each byte has a place");
        to_front(&mut recent, at);
        out[to] = at as i64 + 1;
        to += 1;
    }
    digits(out, &mut to, zeros);
    out[to] = end as i64 + 1;
    out[..=to].iter().for_each(|&symbol| counts[256 + symbol as usize] += 1);
    symbols.cut(cx, to + 1);
    uses.numbers_mut(cx).copy_from_slice(&counts);
}

/// Chooses the best table for each group of symbols, and counts how often each table has each symbol.
pub fn kinds(cx: &mut Context, symbols: List, sizes: List, kinds: List, uses: List) {
    let (symbols, sizes) = (symbols.ints(cx), sizes.ints(cx));
    let count = sizes.len() / SYMBOLS;
    // A group has at most 50 times 17 bits, so the sums for all tables fit into one number.
    let mut together = [0_u64; SYMBOLS];
    for (at, &size) in sizes.iter().enumerate() {
        together[at % SYMBOLS] |= (size as u64) << (10 * (at / SYMBOLS));
    }
    let mut counts = [0; 6 * SYMBOLS];
    for (group, kind) in symbols.chunks(GROUP).zip(kinds.bytes_mut(cx)) {
        let sums: u64 = group.iter().map(|&symbol| together[symbol as usize]).sum();
        let best = (0..count).min_by_key(|table| sums >> (10 * table) & 1023).unwrap_or(0);
        *kind = best as u8;
        let own = &mut counts[best * SYMBOLS..][..SYMBOLS];
        group.iter().for_each(|&symbol| own[symbol as usize] += 1);
    }
    uses.numbers_mut(cx).copy_from_slice(&counts[..count * SYMBOLS]);
}

/// Writes the codes of all symbols. The numbers are the bits that aren't written yet, and how many they are.
/// A code has its size in the lowest eight bits.
pub fn write(cx: &mut Context, numbers: List, symbols: List, kinds: List, codes: List, out: List) {
    let (symbols, kinds, codes) = (symbols.ints(cx), kinds.bytes(cx), codes.ints(cx));
    let &[hold, held] = numbers.ints(cx) else { unreachable!("the library has two numbers") };
    let (mut hold, mut held, mut to) = (hold as u64, held as u32, out.length());
    if !lists::resize(cx, out, to + LONGEST * symbols.len() / 8 + 16) {
        return;
    }
    let bytes = out.bytes_mut(cx);
    for (group, &kind) in symbols.chunks(GROUP).zip(kinds) {
        let own = &codes[usize::from(kind) * SYMBOLS..][..SYMBOLS];
        for &symbol in group {
            if held >= 32 {
                held -= 32;
                bytes[to..to + 4].copy_from_slice(&((hold >> held) as u32).to_be_bytes());
                to += 4;
            }
            let code = own[symbol as usize];
            hold = hold << (code & 255) | (code >> 8) as u64;
            held += (code & 255) as u32;
        }
    }
    // The library writes whole bytes before it adds other bits, so those of the last code stay here.
    let last = symbols.last().zip(kinds.last());
    let kept = last.map_or(0, |(&symbol, &kind)| codes[usize::from(kind) * SYMBOLS + symbol as usize] & 255) as u32;
    while held >= kept + 8 {
        held -= 8;
        bytes[to] = (hold >> held) as u8;
        to += 1;
    }
    out.cut(cx, to);
    numbers.numbers_mut(cx).copy_from_slice(&[(hold & !(u64::MAX << held)) as i64, held.into()]);
}

/// What finds a symbol by the next bits, as the library keeps it: one after the other.
struct Table<'t> {
    /// The symbol and the size of its code in the lowest five bits, or 0 if the code is longer.
    quick: &'t [i64; QUICK],
    /// For each size, the first number that is too large for a code. The first one is the shortest size.
    limits: &'t [i64; LONGEST + 2],
    /// What to add to a code for its place among the symbols.
    places: &'t [i64; LONGEST + 2],
    symbols: &'t [i64],
}

impl<'t> Table<'t> {
    const SIZE: usize = QUICK + 2 * (LONGEST + 2) + SYMBOLS;

    fn of(all: &'t [i64]) -> Option<Table<'t>> {
        let (quick, rest) = all.split_first_chunk()?;
        let (limits, rest) = rest.split_first_chunk()?;
        let (places, symbols) = rest.split_first_chunk()?;
        Some(Table { quick, limits, places, symbols })
    }

    /// Finds a symbol bit by bit. Returns it and how many bits that took. Nothing has no symbol.
    fn find(&self, word: u64) -> (Option<i64>, usize) {
        let code = |size: usize| (word >> (64 - size)) as i64;
        let size = (self.limits[0] as usize..=LONGEST).find(|&size| code(size) < self.limits[size]);
        size.map_or((None, LONGEST + 1), |size| {
            let place = usize::try_from(code(size) + self.places[size]).ok();
            (place.and_then(|place| self.symbols.get(place)).copied().filter(|&symbol| symbol >= 0), size)
        })
    }
}

/// Fills one of the tables. The data can have too few codes, or too many.
pub fn table(cx: &mut Context, sizes: List, tables: List, which: i64) {
    let sizes = sizes.ints(cx);
    let all = &mut tables.numbers_mut(cx)[which as usize * Table::SIZE..][..Table::SIZE];
    let (limits, others) = all[QUICK..].split_at_mut(LONGEST + 2);
    let (places, symbols) = others.split_at_mut(LONGEST + 2);
    symbols.fill(-1);
    limits[0] = sizes.iter().copied().min().unwrap_or(1);
    let (mut code, mut count) = (0, 0);
    for size in 1..=LONGEST {
        let first = count as i64;
        for (symbol, _) in sizes.iter().enumerate().filter(|(_, other)| **other == size as i64) {
            symbols[count] = symbol as i64;
            count += 1;
        }
        places[size] = first - code;
        code += count as i64 - first;
        limits[size] = code;
        code <<= 1;
    }
    let mut quick = [0; QUICK];
    let table = Table::of(all).expect("this is its size");
    for (bits, entry) in quick.iter_mut().enumerate() {
        if let (Some(symbol), size @ ..=QUICK_BITS) = table.find((bits as u64) << (64 - QUICK_BITS)) {
            *entry = symbol << 5 | size as i64;
        }
    }
    all[..QUICK].copy_from_slice(&quick);
}

/// Why `symbols` stops.
#[derive(Clone, Copy, PartialEq)]
enum Stop {
    Broken = -1,
    /// There is no more input.
    Input = 0,
    Block = 1,
    Room = 2,
}

/// What is known about a block whose symbols are read.
struct Reader<'r> {
    input: &'r [u8],
    kinds: &'r [u8],
    tables: &'r [i64],
    /// The next bit of the input, and how many symbols came before it.
    at: usize,
    count: usize,
    /// The number of zeros that the last digits stand for, and the value of the next digit.
    zeros: usize,
    digit: usize,
    most: usize,
    recent: [u8; 256],
    end: i64,
}

impl Reader<'_> {
    /// The next bits, of which at least 57 count if there are so many.
    #[inline(always)]
    fn word(&self) -> u64 {
        let rest = &self.input[self.at / 8..];
        let word = match rest.first_chunk() {
            Some(bytes) => u64::from_be_bytes(*bytes),
            None => (0..8).fold(0, |all, at| all << 8 | u64::from(rest.get(at).copied().unwrap_or(0))),
        };
        word << (self.at % 8)
    }

    /// Reads symbols and writes their bytes, each with three more for later.
    #[inline(always)]
    fn read(&mut self, out: &mut [[u8; 4]], to: &mut usize) -> Stop {
        let bits = 8 * self.input.len();
        loop {
            let table = self
                .kinds
                .get(self.count / GROUP)
                .and_then(|&kind| Table::of(self.tables.get(usize::from(kind) * Table::SIZE..)?.get(..Table::SIZE)?));
            let Some(table) = table else { return Stop::Broken };
            for _ in self.count % GROUP..GROUP {
                let word = self.word();
                let (symbol, size) = match table.quick[(word >> (64 - QUICK_BITS)) as usize] {
                    0 => table.find(word),
                    entry => (Some(entry >> 5), (entry & 31) as usize),
                };
                if self.at + size > bits {
                    return Stop::Input;
                }
                let Some(symbol) = symbol else { return Stop::Broken };
                if symbol <= 1 {
                    if self.digit >= 1 << 21 {
                        return Stop::Broken;
                    }
                    self.zeros += self.digit << symbol;
                    self.digit *= 2;
                } else {
                    if self.zeros > 0 {
                        if *to + self.zeros > self.most {
                            return Stop::Broken;
                        }
                        let Some(places) = out.get_mut(*to..*to + self.zeros) else { return Stop::Room };
                        places.fill([self.recent[0], 0, 0, 0]);
                        *to += self.zeros;
                        (self.zeros, self.digit) = (0, 1);
                    }
                    if symbol == self.end {
                        self.at += size;
                        self.count += 1;
                        return Stop::Block;
                    }
                    if *to >= self.most {
                        return Stop::Broken;
                    }
                    let Some(place) = out.get_mut(*to) else { return Stop::Room };
                    *place = [to_front(&mut self.recent, symbol as usize - 1), 0, 0, 0];
                    *to += 1;
                }
                self.at += size;
                self.count += 1;
            }
        }
    }
}

/// Puts the place of the next byte behind each byte of a block.
fn link(block: &mut [[u8; 4]]) {
    let mut starts = [0; 257];
    block.iter().for_each(|entry| starts[usize::from(entry[0]) + 1] += 1);
    for byte in 1..257 {
        starts[byte] += starts[byte - 1];
    }
    for place in 0..block.len() {
        let start = &mut starts[usize::from(block[place][0])];
        let [low, middle, high, _] = (place as u32).to_le_bytes();
        block[*start][1..].copy_from_slice(&[low, middle, high]);
        *start += 1;
    }
}

/// Reads the symbols of a block as far as they are there. Returns -1 if they are wrong, 0 if there have to
/// be more, and 1 at the end of the block. The numbers are those of `Reader`, and then the first place of
/// the block, which becomes the second one.
pub fn symbols(
    cx: &mut Context,
    numbers: List,
    input: List,
    kinds: List,
    tables: List,
    recent: List,
    block: List,
) -> i64 {
    let &[at, count, zeros, digit, most, first] = numbers.ints(cx) else { unreachable!("the library has six numbers") };
    let used = recent.bytes(cx);
    let mut reader = Reader {
        input: input.bytes(cx),
        kinds: kinds.bytes(cx),
        tables: tables.ints(cx),
        at: at as usize,
        count: count as usize,
        zeros: zeros as usize,
        digit: digit as usize,
        most: most as usize,
        recent: [0; 256],
        end: used.len() as i64 + 1,
    };
    reader.recent[..used.len()].copy_from_slice(used);
    let (mut to, mut stop) = (block.length() / 4, Stop::Room);
    while stop == Stop::Room {
        let room = (2 * to + reader.zeros + 5000).min(reader.most);
        if !lists::resize(cx, block, 4 * room) {
            return 0;
        }
        stop = reader.read(block.bytes_mut(cx).as_chunks_mut().0, &mut to);
        block.cut(cx, 4 * to);
    }
    let mut next = first;
    if stop == Stop::Block {
        let entries = block.bytes_mut(cx).as_chunks_mut().0;
        link(entries);
        match entries.get(first as usize) {
            Some(entry) => next = (u32::from_le_bytes(*entry) >> 8).into(),
            None => stop = Stop::Broken,
        }
    }
    let numbers = numbers.numbers_mut(cx);
    let all = [reader.at, reader.count, reader.zeros, reader.digit, reader.most, next as usize];
    numbers.copy_from_slice(&all.map(|number| number as i64));
    let known = &reader.recent[..used.len()];
    recent.bytes_mut(cx).copy_from_slice(known);
    stop as i64
}

/// Writes what a block stands for, until the output has `most` bytes. The numbers are the next place of the
/// block, how many are left, how often the last byte was there, how often it still has to be written, the
/// checksum, and the last byte.
pub fn output(cx: &mut Context, numbers: List, block: List, out: List, most: i64) {
    let &[next, left, run, repeat, sum, byte] = numbers.ints(cx) else { unreachable!("the library has six numbers") };
    let entries = block.bytes(cx).as_chunks().0;
    let (mut next, mut left, mut run, mut repeat) = (next as usize, left as usize, run, repeat as usize);
    let (mut sum, mut byte, mut to, most) = (sum as u32, byte as u8, out.length(), most as usize);
    loop {
        let start = to;
        let end = most.min(to + repeat + 2 * left);
        if !lists::resize(cx, out, end.max(to)) {
            return;
        }
        let bytes = out.bytes_mut(cx);
        loop {
            let count = repeat.min(end.saturating_sub(to));
            bytes[to..to + count].fill(byte);
            to += count;
            repeat -= count;
            while repeat == 0 && left > 0 && (to < end || run == 4) {
                let entry = u32::from_le_bytes(entries[next]);
                next = (entry >> 8) as usize;
                left -= 1;
                if run == 4 {
                    (run, repeat) = (0, usize::from(entry as u8));
                    break;
                }
                run = if entry as u8 == byte && run > 0 { run + 1 } else { 1 };
                byte = entry as u8;
                bytes[to] = byte;
                to += 1;
            }
            if to >= end && (repeat > 0 || run != 4) || left == 0 && repeat == 0 {
                break;
            }
        }
        sum = checksum(sum, &bytes[start..to]);
        if to >= most || left == 0 && repeat == 0 {
            break;
        }
    }
    out.cut(cx, to);
    let all = [next as i64, left as i64, run, repeat as i64, sum.into(), byte.into()];
    numbers.numbers_mut(cx).copy_from_slice(&all);
}

//! Codes whose symbols take parts of bits, because each one depends on the state after the last.

use super::bits::{Forward, Loaded, Writer};
use alloc::vec::Vec;

/// The largest number of symbols, and the largest table.
pub const SYMBOLS: usize = 53;
pub const LARGEST: usize = 512;

/// How often each symbol is there, of all states in the table. -1 stands for less than one.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Counts {
    pub all: [i32; SYMBOLS],
    pub symbols: u32,
    pub bits: u32,
}

impl Counts {
    pub const fn new<const N: usize>(counts: [i32; N], bits: u32) -> Counts {
        let (mut all, mut at) = ([0; SYMBOLS], 0);
        while at < N {
            all[at] = counts[at];
            at += 1;
        }
        Counts { all, symbols: N as u32, bits }
    }

    fn all(&self) -> &[i32] {
        &self.all[..self.symbols as usize]
    }

    /// Reads them, and returns how many bytes that took.
    pub fn read(data: &[u8], most_symbols: usize, most_bits: u32) -> Option<(Counts, usize)> {
        let mut reader = Forward { data, at: 0 };
        let bits = reader.take(4) as u32 + 5;
        if bits > most_bits {
            return None;
        }
        let (mut all, mut symbols, mut left) = ([0; SYMBOLS], 0, 1i32 << bits);
        while left > 0 {
            // A value is at most `left + 1`. The small ones take one bit less.
            let width = (left + 1).ilog2() as usize + 1;
            let short = (1 << width) - left as usize - 2;
            let mut value = reader.peek(width - 1);
            if value < short {
                reader.at += width - 1;
            } else {
                value = reader.take(width);
                if value >= 1 << (width - 1) {
                    value -= short;
                }
            }
            let count = value as i32 - 1;
            *all[..most_symbols].get_mut(symbols)? = count;
            symbols += 1;
            left -= count.abs();
            // Each two bits say how many more there are without a use, until it isn't three of them.
            let mut more = if count == 0 { 3 } else { 0 };
            while more == 3 {
                more = reader.take(2);
                symbols += more;
            }
        }
        let size = reader.at.div_ceil(8);
        let is_right = left == 0 && symbols <= most_symbols && size <= data.len();
        is_right.then_some((Counts { all, symbols: symbols as u32, bits }, size))
    }

    /// Fits counts into a table. There have to be two symbols at least.
    pub fn fit(uses: &[u32], total: u32, bits: u32) -> Counts {
        let (size, mut all) = (1i32 << bits, [0; SYMBOLS]);
        let mut left = size;
        for (count, &uses) in all.iter_mut().zip(uses).filter(|(_, uses)| **uses > 0) {
            // Rounded to the nearest one, but it has to be there.
            *count = (((u64::from(uses) << (bits + 1)) / u64::from(total)).div_ceil(2) as i32).max(1);
            left -= *count;
        }
        // What is too much or too little goes to those where it matters least.
        while left != 0 {
            let step = left.signum();
            let cost = |at: usize| match all[at] {
                0 => f64::INFINITY,
                1 if step < 0 => f64::INFINITY,
                count => f64::from(uses[at]) * -f64::from(step) / f64::from(count),
            };
            let best = (0..uses.len()).min_by(|&one, &other| cost(one).total_cmp(&cost(other)));
            all[best.expect("there are symbols")] += step;
            left -= step;
        }
        let symbols = uses.iter().rposition(|&uses| uses > 0).map_or(0, |last| last + 1);
        Counts { all, symbols: symbols as u32, bits }
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        let mut writer = Writer::new(out, 2 * SYMBOLS);
        writer.put(u64::from(self.bits) - 5, 4);
        let mut left = 1i32 << self.bits;
        let mut counts = self.all().iter();
        while left > 0 {
            let count = *counts.next().expect("the counts fill the table");
            let width = (left + 1).ilog2() + 1;
            let short = (1 << width) - left - 2;
            let value = count + 1;
            match value {
                value if value < short => writer.put(value as u64, width - 1),
                value if value < 1 << (width - 1) => writer.put(value as u64, width),
                value => writer.put((value + short) as u64, width),
            }
            left -= count.abs();
            if count == 0 {
                let zeros = counts.as_slice().iter().take_while(|count| **count == 0).count();
                counts.by_ref().take(zeros).for_each(drop);
                (0..zeros / 3).for_each(|_| writer.put(3, 2));
                writer.put(zeros as u64 % 3, 2);
            }
        }
        writer.finish();
    }

    /// Which symbol each state has.
    fn spread(&self) -> [u8; LARGEST] {
        let (size, mut states) = (1 << self.bits, [0; LARGEST]);
        let mut high = size;
        for (symbol, _) in self.all().iter().enumerate().filter(|(_, count)| **count < 0) {
            high -= 1;
            states[high] = symbol as u8;
        }
        let mut at = 0;
        for (symbol, &count) in self.all().iter().enumerate() {
            for _ in 0..count.max(0) {
                states[at] = symbol as u8;
                loop {
                    at = (at + (size >> 1) + (size >> 3) + 3) & (size - 1);
                    if at < high {
                        break;
                    }
                }
            }
        }
        states
    }

    /// What the uses cost with these counts in 256ths of a bit, or `None` if a symbol isn't there.
    pub fn price(&self, uses: &[u32]) -> Option<u64> {
        let mut all = 0;
        for (symbol, &uses) in uses.iter().enumerate().filter(|(_, uses)| **uses > 0) {
            let count = self.all().get(symbol).filter(|count| **count != 0)?;
            all += u64::from(uses) * (u64::from(self.bits) * 256 - log(count.unsigned_abs()));
        }
        Some(all)
    }
}

/// The logarithm to the base 2 in 256ths, close enough for comparing.
pub fn log(value: u32) -> u64 {
    let whole = value.ilog2();
    let rest = (u64::from(value) << 8 >> whole) - 256;
    // Between two powers, the logarithm is a bit above the straight line.
    u64::from(whole) * 256 + rest + ((rest * (256 - rest) * 88) >> 16)
}

/// The smallest value for a symbol, and how many bits are added to it.
pub type Codes = ([u32; SYMBOLS], [u8; SYMBOLS]);

/// For a state: the value of its symbol and how many bits are added to that, and the next state without
/// the bits that are read for it.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Entry {
    pub value: u32,
    pub next: u16,
    pub more: u8,
    pub bits: u8,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct ReadTable {
    pub entries: [Entry; LARGEST],
    /// The bits of the first state.
    pub bits: u32,
    /// Whether there is a table. Zero is no.
    pub is_set: u32,
}

impl ReadTable {
    pub const EMPTY: ReadTable =
        ReadTable { entries: [Entry { value: 0, next: 0, more: 0, bits: 0 }; LARGEST], bits: 0, is_set: 0 };

    pub fn set(&mut self, counts: &Counts, codes: &Codes) {
        let states = counts.spread();
        let mut next = counts.all.map(|count| count.unsigned_abs());
        (self.bits, self.is_set) = (counts.bits, 1);
        for (entry, symbol) in self.entries[..1 << counts.bits].iter_mut().zip(states.map(usize::from)) {
            let place = &mut next[symbol];
            let bits = counts.bits - place.ilog2();
            let next = ((*place << bits) - (1 << counts.bits)) as u16;
            *entry = Entry { value: codes.0[symbol], next, more: codes.1[symbol], bits: bits as u8 };
            *place += 1;
        }
    }

    /// A table for a single symbol, which takes no bits.
    pub fn set_single(&mut self, symbol: usize, codes: &Codes) {
        (self.bits, self.is_set) = (0, 1);
        self.entries[0] = Entry { value: codes.0[symbol], next: 0, more: codes.1[symbol], bits: 0 };
    }

    #[inline(always)]
    pub fn entry(&self, state: usize) -> Entry {
        self.entries[state % LARGEST]
    }
}

impl Entry {
    /// The value with its own bits.
    #[inline(always)]
    pub fn value(self, bits: &mut Loaded) -> usize {
        self.value as usize + bits.take(u32::from(self.more) % 32)
    }

    /// The next state.
    #[inline(always)]
    pub fn next(self, bits: &mut Loaded) -> usize {
        usize::from(self.next) + bits.take(u32::from(self.bits) % 32)
    }
}

/// How a symbol changes the state.
#[derive(Clone, Copy)]
struct Change {
    bits: u32,
    first: i32,
}

pub struct WriteTable {
    states: [u16; LARGEST],
    changes: [Change; SYMBOLS],
    pub bits: u32,
}

impl WriteTable {
    pub fn new(counts: &Counts) -> WriteTable {
        let size = 1u32 << counts.bits;
        let mut table = WriteTable { bits: counts.bits, ..WriteTable::single() };
        let (mut first, mut places) = (0, [0; SYMBOLS]);
        for (symbol, count) in counts.all().iter().map(|count| count.unsigned_abs()).enumerate() {
            places[symbol] = first as usize;
            let bits = if count < 2 { counts.bits } else { counts.bits - (count - 1).ilog2() };
            let change = Change { bits: (bits << 16).wrapping_sub(count << bits), first: first - count as i32 };
            table.changes[symbol] = change;
            first += count as i32;
        }
        for (state, symbol) in counts.spread()[..size as usize].iter().enumerate() {
            let place = &mut places[usize::from(*symbol)];
            table.states[*place] = size as u16 + state as u16;
            *place += 1;
        }
        table
    }

    /// For a single symbol, which takes no bits.
    pub fn single() -> WriteTable {
        WriteTable { states: [0; LARGEST], changes: [Change { bits: 0, first: 0 }; SYMBOLS], bits: 0 }
    }

    pub fn first(&self, symbol: u8) -> u32 {
        let change = self.changes[usize::from(symbol)];
        let bits = change.bits.wrapping_add(1 << 15) >> 16;
        let value = (bits << 16).wrapping_sub(change.bits);
        self.states[((value >> bits) as i32 + change.first) as usize].into()
    }

    /// Adds nine bits at most.
    #[inline(always)]
    pub fn put(&self, state: &mut u32, symbol: u8, writer: &mut Writer) {
        let change = self.changes[usize::from(symbol)];
        let bits = state.wrapping_add(change.bits) >> 16;
        writer.add(u64::from(*state), bits % 16);
        *state = self.states[((*state >> bits) as i32 + change.first) as usize].into();
    }
}

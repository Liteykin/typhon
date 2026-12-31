//! Bits in both directions. Most of the data is written forwards and read backwards.

use alloc::vec::Vec;

/// Reads from the last bit to the first.
#[derive(Clone, Copy)]
pub struct Backward<'b> {
    data: &'b [u8],
    /// How many bits are left. Below zero, more were read than there are.
    pub left: isize,
}

impl<'b> Backward<'b> {
    /// The highest bit that is set only marks the end.
    pub fn new(data: &'b [u8]) -> Option<Backward<'b>> {
        let last = data.last()?.checked_ilog2()?;
        Some(Backward { data, left: 8 * data.len() as isize - 8 + last as isize })
    }

    /// The next bits, from the highest one on. At least 56 of them are right, and zeros follow behind
    /// the start.
    #[inline(always)]
    pub fn load(&self) -> u64 {
        let end = (self.left + 7) >> 3;
        let spare = 8 * end - self.left;
        match self.data.get((end - 8) as usize..end as usize) {
            Some(bytes) => u64::from_le_bytes(*bytes.first_chunk().expect("there are eight")) << spare,
            None => self.load_first(end) << spare,
        }
    }

    #[cold]
    fn load_first(&self, end: isize) -> u64 {
        let first = &self.data[..end.max(0) as usize];
        first.iter().rev().fold((0, 56), |(all, at), &byte| (all | u64::from(byte) << at, at - 8)).0
    }

    /// The next bits for several numbers. `used` gives them back.
    #[inline(always)]
    pub fn loaded(&self) -> Loaded {
        Loaded { bits: self.load(), used: 0 }
    }

    #[inline(always)]
    pub fn used(&mut self, loaded: &Loaded) {
        self.left -= loaded.used as isize;
    }

    /// Up to 56 bits as a number.
    #[inline(always)]
    pub fn take(&mut self, count: u32) -> usize {
        let bits = self.load();
        self.left -= count as isize;
        // Shifting in two steps works for no bits too.
        (bits >> 1 >> (63 - count)) as usize
    }
}

/// 56 bits, for numbers that need no more together.
pub struct Loaded {
    bits: u64,
    used: u32,
}

impl Loaded {
    #[inline(always)]
    pub fn take(&mut self, count: u32) -> usize {
        let value = self.bits >> 1 >> (63 - count);
        self.bits <<= count;
        self.used += count;
        value as usize
    }
}

/// Reads from the first bit to the last.
pub struct Forward<'b> {
    pub data: &'b [u8],
    pub at: usize,
}

impl Forward<'_> {
    pub fn peek(&self, count: usize) -> usize {
        let byte = |at| self.data.get(at).map_or(0, |&byte| usize::from(byte));
        let start = self.at / 8;
        let bits = byte(start) | byte(start + 1) << 8 | byte(start + 2) << 16;
        bits >> (self.at % 8) & ((1 << count) - 1)
    }

    pub fn take(&mut self, count: usize) -> usize {
        let bits = self.peek(count);
        self.at += count;
        bits
    }
}

/// Writes from the first bit to the last.
pub struct Writer<'b> {
    out: &'b mut Vec<u8>,
    at: usize,
    bits: u64,
    count: u32,
}

impl<'b> Writer<'b> {
    /// Adds up to so many bytes to the end.
    pub fn new(out: &'b mut Vec<u8>, most: usize) -> Writer<'b> {
        let at = out.len();
        out.resize(at + most + 16, 0);
        Writer { out, at, bits: 0, count: 0 }
    }

    /// Adds some bits of a value, whose higher ones don't matter. There is room for 56 since the last
    /// time that the whole bytes went out.
    #[inline(always)]
    pub fn add(&mut self, value: u64, count: u32) {
        self.bits |= (value & ((1 << count) - 1)) << self.count;
        self.count += count;
    }

    #[inline(always)]
    pub fn flush(&mut self) {
        self.out[self.at..self.at + 8].copy_from_slice(&self.bits.to_le_bytes());
        self.at += self.count as usize / 8;
        self.bits >>= self.count & 56;
        self.count &= 7;
    }

    pub fn put(&mut self, value: u64, count: u32) {
        self.add(value, count);
        self.flush();
    }

    pub fn finish(mut self) {
        self.flush();
        self.out.truncate(self.at + usize::from(self.count > 0));
    }

    /// The same with a mark for reading it backwards.
    pub fn finish_with_mark(mut self) {
        self.put(1, 1);
        self.finish();
    }
}

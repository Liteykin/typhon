//! The range coder: each decision takes less space the likelier it was.

/// How likely a zero is, in parts of 2048. Every decision changes it a bit.
pub type Chance = u16;

pub const EVEN: Chance = 1 << 10;

const BITS: u32 = 11;
const MOVE: u32 = 5;
const TOP: u32 = 1 << 24;

/// Room for a part of LZMA2 with its header.
pub const ROOM: usize = (1 << 16) + 6;

#[repr(C)]
pub struct Writer {
    low: u64,
    /// Bytes that a carry can still change: the first one, and how many there are.
    waiting: u64,
    first: u32,
    range: u32,
    pub size: usize,
    pub bytes: [u8; ROOM],
}

impl Writer {
    pub fn reset(&mut self) {
        (self.low, self.waiting, self.first, self.range) = (0, 1, 0, u32::MAX);
    }

    /// How many bytes there are, with those that are still to come.
    pub fn whole(&self) -> usize {
        self.size + self.waiting as usize + 4
    }

    fn shift(&mut self) {
        if self.low as u32 >= 0xff00_0000 && self.low >> 32 == 0 {
            self.waiting += 1;
        } else {
            let carry = (self.low >> 32) as u8;
            for at in 0..self.waiting {
                let byte = if at == 0 { self.first as u8 } else { 0xff };
                self.bytes[self.size] = byte.wrapping_add(carry);
                self.size += 1;
            }
            self.first = self.low as u32 >> 24;
            self.waiting = 1;
        }
        self.low = (self.low & 0xff_ffff) << 8;
    }

    #[inline(always)]
    fn widen(&mut self) {
        if self.range < TOP {
            self.shift();
            self.range <<= 8;
        }
    }

    #[inline(always)]
    pub fn bit(&mut self, chance: &mut Chance, bit: usize) {
        self.widen();
        let bound = (self.range >> BITS) * u32::from(*chance);
        if bit == 0 {
            self.range = bound;
            *chance += ((1 << BITS) - *chance) >> MOVE;
        } else {
            self.low += u64::from(bound);
            self.range -= bound;
            *chance -= *chance >> MOVE;
        }
    }

    /// A number, whose bits have chances that depend on those above them.
    #[inline(always)]
    pub fn number(&mut self, chances: &mut [Chance], bits: u32, value: usize) {
        let mut node = 1;
        for at in (0..bits).rev() {
            let bit = value >> at & 1;
            self.bit(&mut chances[node], bit);
            node = node << 1 | bit;
        }
    }

    /// The same from the lowest bit on.
    pub fn reversed(&mut self, chances: &mut [Chance], bits: u32, value: usize) {
        let mut node = 1;
        for at in 0..bits {
            let bit = value >> at & 1;
            self.bit(&mut chances[node], bit);
            node = node << 1 | bit;
        }
    }

    /// Bits without chances.
    pub fn plain(&mut self, bits: u32, value: usize) {
        for at in (0..bits).rev() {
            self.widen();
            self.range >>= 1;
            if value >> at & 1 == 1 {
                self.low += u64::from(self.range);
            }
        }
    }

    pub fn finish(&mut self) {
        self.widen();
        for _ in 0..5 {
            self.shift();
        }
        self.reset();
    }
}

/// What a decision costs, in sixteenths of a bit, by the upper bits of its chance.
static PRICES: [u8; 128] = {
    let (mut prices, mut at) = ([0; 128], 0);
    while at < 128 {
        let (mut value, mut bits, mut round) = (at as u32 * 16 + 8, 0, 0);
        while round < 4 {
            value *= value;
            bits <<= 1;
            while value >= 1 << 16 {
                value >>= 1;
                bits += 1;
            }
            round += 1;
        }
        prices[at] = ((BITS << 4) - 15 - bits) as u8;
        at += 1;
    }
    prices
};

#[inline(always)]
pub fn price(chance: Chance, bit: usize) -> u32 {
    let likely = if bit == 0 { chance } else { chance ^ 2047 };
    u32::from(PRICES[usize::from(likely >> 4) & 127])
}

#[inline(always)]
pub fn price_of_number(chances: &[Chance], bits: u32, value: usize) -> u32 {
    let mut node = 1 << bits | value;
    let mut all = 0;
    while node > 1 {
        let bit = node & 1;
        node >>= 1;
        all += price(chances[node], bit);
    }
    all
}

pub fn price_of_reversed(chances: &[Chance], bits: u32, value: usize) -> u32 {
    let (mut node, mut all) = (1, 0);
    for at in 0..bits {
        let bit = value >> at & 1;
        all += price(chances[node], bit);
        node = node << 1 | bit;
    }
    all
}

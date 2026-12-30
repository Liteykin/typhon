//! Reads symbols: bytes, and copies of what was there before.

use super::model::{self, AFTER_MATCH, Lengths, Model, PLAIN};
use super::range::Chance;

/// No symbol takes more bytes than this.
const LONGEST: usize = 20;

/// Where the decoder is. The library keeps this in a list of numbers.
#[derive(Clone, Copy)]
pub struct Now {
    /// The next places in the input and in the output.
    pub at: usize,
    pub to: usize,
    /// How many bytes there are since nothing was known, which is as far as matches can go back.
    pub known: usize,
    /// What is left of a match.
    pub left: usize,
    pub range: u32,
    pub code: u32,
}

/// Why the decoder stops.
#[derive(Clone, Copy, PartialEq)]
pub enum End {
    /// There are as many bytes as wanted.
    Full,
    /// The input ends in the next symbol.
    Short,
    /// The mark for the end.
    Mark,
    /// The data can't be right.
    Broken,
}

struct Reader<'r> {
    source: &'r [u8],
    at: usize,
    range: u32,
    code: u32,
    is_short: bool,
}

impl Reader<'_> {
    #[inline(always)]
    fn widen(&mut self) {
        if self.range < 1 << 24 {
            let next = self.source.get(self.at);
            self.is_short |= next.is_none();
            self.at += 1;
            self.range <<= 8;
            self.code = self.code << 8 | u32::from(*next.unwrap_or(&0));
        }
    }

    #[inline(always)]
    fn bit(&mut self, chance: &mut Chance) -> usize {
        self.widen();
        let bound = (self.range >> 11) * u32::from(*chance);
        if self.code < bound {
            self.range = bound;
            *chance += (2048 - *chance) >> 5;
            0
        } else {
            self.range -= bound;
            self.code -= bound;
            *chance -= *chance >> 5;
            1
        }
    }

    #[inline(always)]
    fn number<const BITS: u32>(&mut self, chances: &mut [Chance]) -> usize {
        let mut node = 1;
        for _ in 0..BITS {
            node = node << 1 | self.bit(&mut chances[node]);
        }
        node - (1 << BITS)
    }

    #[inline(always)]
    fn reversed(&mut self, chances: &mut [Chance], bits: u32) -> usize {
        let (mut node, mut value) = (1, 0);
        for at in 0..bits {
            let bit = self.bit(&mut chances[node]);
            node = node << 1 | bit;
            value |= bit << at;
        }
        value
    }

    /// A byte after a match. The one that the match would have given says something about it.
    #[inline(always)]
    fn after_match(&mut self, chances: &mut [Chance], other: u8) -> usize {
        let (mut node, mut offset, mut other) = (1, 0x100, usize::from(other) << 1);
        while node < 0x100 {
            let wanted = other & offset;
            let bit = self.bit(&mut chances[offset + wanted + node]);
            node = node << 1 | bit;
            offset &= if bit == 1 { other } else { !other };
            other <<= 1;
        }
        node - 0x100
    }

    fn plain(&mut self, bits: u32) -> usize {
        let mut value = 0;
        for _ in 0..bits {
            self.widen();
            self.range >>= 1;
            let bit = u32::from(self.code >= self.range);
            self.code -= self.range * bit;
            value = value << 1 | bit as usize;
        }
        value
    }

    fn length(&mut self, chances: &mut Lengths, place: usize) -> usize {
        if self.bit(&mut chances.is_middle) == 0 {
            2 + self.number::<3>(&mut chances.low[place])
        } else if self.bit(&mut chances.is_high) == 0 {
            10 + self.number::<3>(&mut chances.middle[place])
        } else {
            18 + self.number::<8>(&mut chances.high)
        }
    }

    fn distance(&mut self, model: &mut Model, length: usize) -> u32 {
        let slot = self.number::<6>(&mut model.slots[length.min(5) - 2]);
        if slot < 4 {
            return slot as u32;
        }
        let (bits, base) = model::in_slot(slot);
        let rest = if slot < PLAIN {
            self.reversed(&mut model.near[base - slot..], bits)
        } else {
            self.plain(bits - 4) << 4 | self.reversed(&mut model.far, 4)
        };
        (base + rest) as u32
    }
}

/// Goes on until there are bytes up to `until`, the input ends or something is wrong. `size` is how
/// far matches can go back at most.
pub fn run(model: &mut Model, now: &mut Now, source: &[u8], out: &mut [u8], until: usize, size: usize) -> End {
    let (mut end, _) = symbols::<false>(model, now, source, &mut out[..until], size, usize::MAX);
    if end == End::Short {
        // The input can end in any symbol. That one is read again when there is more.
        let kept = (*model, *now);
        let count;
        (end, count) = symbols::<true>(model, now, source, &mut out[..until], size, usize::MAX);
        if end == End::Short {
            (*model, *now) = kept;
            symbols::<true>(model, now, source, &mut out[..until], size, count);
        }
    }
    end
}

/// Whether the mark for the end comes next. If it doesn't, nothing changes. There has to be room for
/// another byte.
pub fn ends(model: &Model, now: &mut Now, source: &[u8], out: &mut [u8], size: usize) -> bool {
    let (mut model, mut next) = (*model, *now);
    let is_it = now.left == 0 && symbols::<true>(&mut model, &mut next, source, out, size, 1).0 == End::Mark;
    if is_it {
        *now = next;
    }
    is_it
}

/// Reads at most so many symbols, and returns how many there were. If the input can end in one of
/// them, `CAREFUL` is needed. Otherwise, this stops before.
fn symbols<const CAREFUL: bool>(
    model: &mut Model,
    now: &mut Now,
    source: &[u8],
    out: &mut [u8],
    size: usize,
    most: usize,
) -> (End, usize) {
    let mut reader = Reader { source, at: now.at, range: now.range, code: now.code, is_short: false };
    let Now { mut to, mut known, mut left, .. } = *now;
    let mut count = 0;
    let end = loop {
        if left > 0 {
            let distance = model.last[0] as usize + 1;
            if distance > known.min(size) {
                break End::Broken;
            }
            let part = left.min(out.len() - to);
            repeat(out, to, distance, part);
            (to, known, left) = (to + part, known + part, left - part);
        }
        if to == out.len() {
            break End::Full;
        }
        if count == most || !CAREFUL && source.len() - reader.at < LONGEST {
            break End::Short;
        }
        let (state, place) = (model.state, known & model.places);
        if reader.bit(&mut model.is_match[state][place]) == 0 {
            let before = if known > 0 { out[to - 1] } else { 0 };
            let letter = model.letter(known, before);
            let chances = &mut model.letters[letter];
            let letter = if state < AFTER_MATCH {
                reader.number::<8>(chances)
            } else {
                reader.after_match(chances, out[to - model.last[0] as usize - 1])
            };
            if CAREFUL && reader.is_short {
                break End::Short;
            }
            out[to] = letter as u8;
            (to, known) = (to + 1, known + 1);
            model.state = model::after_letter(state);
        } else if reader.bit(&mut model.is_repeat[state]) == 0 {
            left = reader.length(&mut model.lengths, place);
            let distance = reader.distance(model, left);
            if CAREFUL && reader.is_short {
                break End::Short;
            }
            model.use_new(distance);
            model.state = model::after_match(state);
            if distance == u32::MAX {
                break End::Mark;
            }
        } else {
            if known == 0 {
                break End::Broken;
            }
            let is_long = if reader.bit(&mut model.is_second[state]) == 0 {
                reader.bit(&mut model.is_long[state][place]) == 1
            } else {
                let which = match reader.bit(&mut model.is_third[state]) {
                    0 => 1,
                    _ => 2 + reader.bit(&mut model.is_fourth[state]),
                };
                model.use_again(which);
                true
            };
            left = if is_long { reader.length(&mut model.repeated, place) } else { 1 };
            if CAREFUL && reader.is_short {
                break End::Short;
            }
            model.state = if is_long { model::after_repeat(state) } else { model::after_single(state) };
        }
        count += 1;
    };
    *now = Now { at: reader.at, to, known, left, range: reader.range, code: reader.code };
    (end, count)
}

/// Copies what is `distance` bytes before, which can overlap with what this writes.
#[inline(always)]
fn repeat(out: &mut [u8], to: usize, distance: usize, count: usize) {
    if distance >= 16 && to + count + 16 <= out.len() {
        // More than needed is copied, because pieces of the same size are fast.
        for at in (to..to + count).step_by(16) {
            let piece: [u8; 16] = *out[at - distance..].first_chunk().expect("there is so much");
            out[at..at + 16].copy_from_slice(&piece);
        }
    } else {
        for at in to..to + count {
            out[at] = out[at - distance];
        }
    }
}

//! Writes symbols: bytes, and copies of what was there before.

use super::choice::{Choice, Prices};
use super::matches::{Finder, LONGEST};
use super::model::{self, AFTER_MATCH, Lengths, Model, PLAIN};
use super::range::{Chance, Writer};
use super::{Options, View};
use alloc::vec::Vec;

/// The most bytes in a part of LZMA2, and the most that it can take when it is compressed.
const PART: usize = 1 << 21;
const PACKED: usize = 1 << 16;
const HEADER: usize = 6;
/// The largest number of bytes that one choice looks at.
pub const AHEAD: usize = super::choice::OPTIONS + 1;

#[derive(Clone, Copy)]
pub enum Symbol {
    Letter,
    /// A match with one of the last four distances, and its length.
    Again(usize, usize),
    /// A match with a distance of its own.
    New(u32, usize),
}

impl Symbol {
    fn length(self) -> usize {
        match self {
            Symbol::Letter => 1,
            Symbol::Again(_, length) | Symbol::New(_, length) => length,
        }
    }
}

#[repr(C)]
pub struct Encoder {
    pub finder: Finder,
    pub model: Model,
    pub prices: Prices,
    pub choice: Choice,
    writer: Writer,
    options: Options,
    /// The first byte is written without a choice.
    is_started: u32,
    is_ended: u32,
    /// The number of bytes in this part of LZMA2 so far.
    part: usize,
    is_in_part: u32,
    needs_reset: u32,
    needs_properties: u32,
    needs_dictionary: u32,
}

impl Encoder {
    pub fn start(&mut self, options: Options, ring: usize) {
        self.options = options;
        self.finder = Finder::new(options.finder, options.dictionary, ring, options.nice, options.depth);
        (self.needs_reset, self.needs_properties, self.needs_dictionary) = (0, 1, 1);
        self.reset();
    }

    fn reset(&mut self) {
        let Options { context, letter_places, places, .. } = self.options;
        self.model.reset(context, letter_places, places);
        self.writer.reset();
        self.choice.clear();
        if self.options.is_fast == 0 {
            self.prices.reset(&self.model, self.finder.nice as usize, self.options.dictionary);
        }
    }

    /// Writes everything that is possible up to the limit of the finder.
    pub fn run(&mut self, view: &mut View, out: &mut Vec<u8>) {
        match self.options.is_older {
            0 => while self.part(view, out) {},
            _ => {
                while self.symbols(view, None) {
                    out.extend_from_slice(&self.writer.bytes[..self.writer.size]);
                    self.writer.size = 0;
                }
                if self.finder.is_last != 0 && self.is_ended == 0 {
                    self.is_ended = 1;
                    self.end(self.finder.at);
                }
                out.extend_from_slice(&self.writer.bytes[..self.writer.size]);
                self.writer.size = 0;
            }
        }
    }

    /// Writes a part of LZMA2, and returns whether another one can follow.
    fn part(&mut self, view: &mut View, out: &mut Vec<u8>) -> bool {
        if self.is_in_part == 0 {
            if self.finder.left() + self.finder.ahead == 0 {
                if self.finder.is_last != 0 && self.is_ended == 0 {
                    self.is_ended = 1;
                    out.push(0);
                }
                return false;
            }
            if self.needs_reset != 0 {
                self.reset();
            }
            (self.part, self.writer.size, self.is_in_part) = (0, HEADER, 1);
        }
        let start = self.finder.at - self.finder.ahead;
        let left = PART - self.part;
        let is_open = self.symbols(view, Some(if left < LONGEST { 0 } else { start + left - LONGEST }));
        self.part += self.finder.at - self.finder.ahead - start;
        if is_open {
            return false;
        }
        self.is_in_part = 0;
        let size = self.writer.size - HEADER;
        if size >= self.part {
            let count = self.part + core::mem::take(&mut self.finder.ahead);
            let [_, _, high, low] = (count as u32 - 1).to_be_bytes();
            out.extend_from_slice(&[if self.needs_dictionary != 0 { 1 } else { 2 }, high, low]);
            out.extend_from_slice(&view.window[self.finder.at - count..self.finder.at]);
            (self.needs_dictionary, self.needs_reset) = (0, 1);
            return true;
        }
        let kind = match (self.needs_properties != 0, self.needs_dictionary != 0, self.needs_reset != 0) {
            (true, true, _) => 0xe0,
            (true, false, _) => 0xc0,
            (false, _, true) => 0xa0,
            _ => 0x80,
        };
        let [_, high, middle, low] = (self.part as u32 - 1).to_be_bytes();
        let [upper, lower] = (size as u16).wrapping_sub(1).to_be_bytes();
        out.extend_from_slice(&[kind | high, middle, low, upper, lower]);
        if self.needs_properties != 0 {
            out.push(self.options.properties());
        }
        out.extend_from_slice(&self.writer.bytes[HEADER..self.writer.size]);
        (self.needs_properties, self.needs_dictionary, self.needs_reset) = (0, 0, 0);
        true
    }

    /// Writes symbols until this part is full, or all that may be read was. With `None` there are no
    /// parts, and it stops once in a while. Returns whether more can follow.
    fn symbols(&mut self, view: &mut View, limit: Option<usize>) -> bool {
        if self.is_started == 0 {
            if self.finder.at == self.finder.limit {
                return self.finder.is_last == 0 && limit.is_some();
            }
            self.finder.skip(view, 1);
            self.finder.ahead = 0;
            self.writer.bit(&mut self.model.is_match[0][0], 0);
            self.writer.number(&mut self.model.letters[0], 8, view.window[0].into());
            self.is_started = 1;
        }
        loop {
            let here = self.finder.at - self.finder.ahead;
            match limit {
                Some(limit) if here >= limit || self.writer.whole() - HEADER >= PACKED - AHEAD => break,
                None if self.writer.size > PACKED / 2 => return true,
                _ => {}
            }
            if self.finder.at >= self.finder.limit {
                if self.finder.is_last == 0 {
                    return limit.is_some();
                }
                if self.finder.ahead == 0 {
                    break;
                }
            }
            // Only the lowest bits of the place matter, and moving the window doesn't change them.
            let symbol = match self.options.is_fast {
                0 => self.choose(view, here),
                _ => self.choose_fast(view),
            };
            self.write(view.window, symbol, here);
            self.finder.ahead -= symbol.length();
        }
        if limit.is_some() {
            self.writer.finish();
        }
        false
    }

    /// The mark for the end, a match with an impossible distance.
    fn end(&mut self, place: usize) {
        self.write(&[], Symbol::New(u32::MAX, 2), place);
        self.writer.finish();
    }

    fn write(&mut self, window: &[u8], symbol: Symbol, here: usize) {
        let Encoder { model, writer, prices, .. } = self;
        let (state, place) = (model.state, here & model.places);
        writer.bit(&mut model.is_match[state][place], usize::from(!matches!(symbol, Symbol::Letter)));
        match symbol {
            Symbol::Letter => {
                let (letter, chances) = (window[here], model.letter(here, window[here - 1]));
                let chances = &mut model.letters[chances];
                if state < AFTER_MATCH {
                    writer.number(chances, 8, letter.into());
                } else {
                    write_after_match(writer, chances, letter, window[here - model.last[0] as usize - 1]);
                }
                model.state = model::after_letter(state);
            }
            Symbol::Again(which, length) => {
                writer.bit(&mut model.is_repeat[state], 1);
                writer.bit(&mut model.is_second[state], usize::from(which > 0));
                match which {
                    0 => writer.bit(&mut model.is_long[state][place], usize::from(length > 1)),
                    1 => writer.bit(&mut model.is_third[state], 0),
                    _ => {
                        writer.bit(&mut model.is_third[state], 1);
                        writer.bit(&mut model.is_fourth[state], which - 2);
                    }
                }
                model.use_again(which);
                model.state = model::after_single(state);
                if length > 1 {
                    prices.repeated.count(&model.repeated, place);
                    write_length(writer, &mut model.repeated, length, place);
                    model.state = model::after_repeat(state);
                }
            }
            Symbol::New(distance, length) => {
                writer.bit(&mut model.is_repeat[state], 0);
                prices.lengths.count(&model.lengths, place);
                write_length(writer, &mut model.lengths, length, place);
                let slot = model::slot(distance);
                writer.number(&mut model.slots[length.min(5) - 2], 6, slot);
                if slot > 3 {
                    let (bits, base) = model::in_slot(slot);
                    let rest = distance as usize - base;
                    if slot < PLAIN {
                        writer.reversed(&mut model.near[base - slot..], bits, rest);
                    } else {
                        writer.plain(bits - 4, rest >> 4);
                        writer.reversed(&mut model.far, 4, rest & 15);
                        prices.far_uses += 1;
                    }
                }
                model.use_new(distance);
                model.state = model::after_match(state);
                prices.uses += 1;
            }
        }
    }
}

/// A byte after a match. The one that the match would have given says something about it.
fn write_after_match(writer: &mut Writer, chances: &mut [Chance], letter: u8, other: u8) {
    let (mut node, mut offset, mut other) = (1, 0x100, usize::from(other) << 1);
    for at in (0..8).rev() {
        let (bit, wanted) = (usize::from(letter >> at & 1), other & offset);
        writer.bit(&mut chances[offset + wanted + node], bit);
        node = node << 1 | bit;
        offset &= if bit == 1 { other } else { !other };
        other <<= 1;
    }
}

fn write_length(writer: &mut Writer, chances: &mut Lengths, length: usize, place: usize) {
    let length = length - 2;
    writer.bit(&mut chances.is_middle, usize::from(length >= 8));
    if length < 8 {
        return writer.number(&mut chances.low[place], 3, length);
    }
    writer.bit(&mut chances.is_high, usize::from(length >= 16));
    match length < 16 {
        true => writer.number(&mut chances.middle[place], 3, length - 8),
        false => writer.number(&mut chances.high, 8, length - 16),
    }
}

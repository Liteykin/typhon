//! Which symbols to write. The fast way looks one byte ahead. The other one finds the cheapest way
//! through up to 4096 bytes, by what each decision costs right now.

use super::View;
use super::encode::{Encoder, Symbol};
use super::matches::{LONGEST, Match};
use super::model::{self, AFTER_MATCH, Lengths, Model, NEAR, PLACES, PLAIN};
use super::range::{Chance, price, price_of_number, price_of_reversed};
use crate::bytes::same;

pub const OPTIONS: usize = 1 << 12;
const ENDLESS: u32 = 1 << 30;
/// Stands for a byte where otherwise a distance is. The first four are for the last distances.
const LETTER: u32 = u32::MAX;
/// The number of slots for the largest dictionary.
const SLOTS: usize = 64;

/// The cheapest way that is known to some place.
#[derive(Clone, Copy)]
#[repr(C)]
struct Way {
    price: u32,
    /// Where its last symbol starts, and what it is.
    from: u32,
    what: u32,
    /// Whether there is a byte before that symbol, and a match with `earlier` before that byte.
    has_letter: u32,
    has_earlier: u32,
    earlier_from: u32,
    earlier: u32,
    state: u32,
    last: [u32; 4],
}

/// What each length costs. It is only counted again after some uses.
#[repr(C)]
pub struct LengthPrices {
    all: [[u32; LONGEST - 1]; PLACES],
    left: [u32; PLACES],
    size: u32,
}

#[repr(C)]
pub struct Prices {
    pub lengths: LengthPrices,
    pub repeated: LengthPrices,
    slots: [[u32; SLOTS]; 4],
    near: [[u32; NEAR]; 4],
    far: [u32; 16],
    /// How many distances were written since the prices were counted.
    pub uses: u32,
    pub far_uses: u32,
    slot_count: usize,
}

#[repr(C)]
pub struct Choice {
    ways: [Way; OPTIONS],
    /// What was found last, which can be for the next byte.
    matches: [Match; LONGEST + 1],
    count: usize,
    longest: usize,
    /// The symbols that are chosen and not yet written are from here to there.
    at: usize,
    end: usize,
}

impl LengthPrices {
    fn reset(&mut self, chances: &Lengths, longest: usize) {
        self.size = longest as u32 - 1;
        (0..PLACES).for_each(|place| self.renew(chances, place));
    }

    fn renew(&mut self, chances: &Lengths, place: usize) {
        self.left[place] = self.size;
        let middle = price(chances.is_middle, 1) + price(chances.is_high, 0);
        let high = price(chances.is_middle, 1) + price(chances.is_high, 1);
        for (length, to) in self.all[place][..self.size as usize].iter_mut().enumerate() {
            *to = match length {
                0..8 => price(chances.is_middle, 0) + price_of_number(&chances.low[place], 3, length),
                8..16 => middle + price_of_number(&chances.middle[place], 3, length - 8),
                _ => high + price_of_number(&chances.high, 8, length - 16),
            };
        }
    }

    /// A length is written. The fast way doesn't need prices.
    pub fn count(&mut self, chances: &Lengths, place: usize) {
        if self.size > 0 {
            self.left[place] -= 1;
            if self.left[place] == 0 {
                self.renew(chances, place);
            }
        }
    }

    #[inline(always)]
    fn of(&self, length: usize, place: usize) -> u32 {
        self.all[place][length - 2]
    }
}

impl Prices {
    pub fn reset(&mut self, model: &Model, nice: usize, dictionary: usize) {
        self.lengths.reset(&model.lengths, nice);
        self.repeated.reset(&model.repeated, nice);
        (self.uses, self.far_uses) = (u32::MAX / 2, u32::MAX / 2);
        self.slot_count = 2 * dictionary.next_power_of_two().trailing_zeros() as usize;
    }

    fn renew(&mut self, model: &Model) {
        if self.uses >= 128 {
            self.uses = 0;
            for (prices, chances) in self.slots.iter_mut().zip(&model.slots) {
                for (slot, to) in prices[..self.slot_count].iter_mut().enumerate() {
                    let plain = if slot < PLAIN { 0 } else { (slot as u32 / 2 - 5) << 4 };
                    *to = price_of_number(chances, 6, slot) + plain;
                }
            }
            for distance in 0..NEAR {
                let slot = model::slot(distance as u32);
                let mut rest = 0;
                if slot > 3 {
                    let (bits, base) = model::in_slot(slot);
                    rest = price_of_reversed(&model.near[base - slot..], bits, distance - base);
                }
                for (near, slots) in self.near.iter_mut().zip(&self.slots) {
                    near[distance] = slots[slot] + rest;
                }
            }
        }
        if self.far_uses >= 16 {
            self.far_uses = 0;
            self.far = core::array::from_fn(|rest| price_of_reversed(&model.far, 4, rest));
        }
    }

    /// What a match with a distance of its own costs.
    #[inline(always)]
    fn of_match(&self, distance: u32, length: usize, place: usize) -> u32 {
        let kind = length.min(5) - 2;
        let own = match distance as usize {
            near @ 0..NEAR => self.near[kind][near],
            far => self.slots[kind][model::slot(distance)] + self.far[far & 15],
        };
        own + self.lengths.of(length, place)
    }
}

/// What a byte costs. `other` is the one that the match before would have given.
fn price_of_letter(chances: &[Chance; 0x300], letter: u8, other: Option<u8>) -> u32 {
    let Some(other) = other else { return price_of_number(chances, 8, letter.into()) };
    let (mut node, mut offset, mut other, mut all) = (1, 0x100, usize::from(other) << 1, 0);
    for at in (0..8).rev() {
        let (bit, wanted) = (usize::from(letter >> at & 1), other & offset);
        all += price(chances[offset + wanted + node], bit);
        node = node << 1 | bit;
        offset &= if bit == 1 { other } else { !other };
        other <<= 1;
    }
    all
}

/// What it costs to say which of the last distances it is.
#[inline(always)]
fn price_of_repeat(model: &Model, which: usize, state: usize, place: usize) -> u32 {
    match which {
        0 => price(model.is_second[state], 0) + price(model.is_long[state][place], 1),
        1 => price(model.is_second[state], 1) + price(model.is_third[state], 0),
        _ => {
            price(model.is_second[state], 1)
                + price(model.is_third[state], 1)
                + price(model.is_fourth[state], which - 2)
        }
    }
}

fn price_of_single(model: &Model, state: usize, place: usize) -> u32 {
    price(model.is_second[state], 0) + price(model.is_long[state][place], 0)
}

/// Whether the larger distance costs so much more that a match may be a byte shorter for it.
fn is_far(small: u32, large: u32) -> bool {
    large >> 7 > small
}

fn symbol(what: u32, length: usize) -> Symbol {
    match what {
        LETTER => Symbol::Letter,
        0..4 => Symbol::Again(what as usize, length),
        _ => Symbol::New(what - 4, length),
    }
}

impl Choice {
    pub fn clear(&mut self) {
        (self.at, self.end) = (0, 0);
    }

    /// A cheaper way to `to` replaces the one that is known.
    #[inline(always)]
    fn offer(&mut self, to: usize, price: u32, from: usize, what: u32) {
        let way = &mut self.ways[to];
        if price < way.price {
            (way.price, way.from, way.what, way.has_letter) = (price, from as u32, what, 0);
        }
    }

    /// Makes sure that there are ways up to here.
    #[inline(always)]
    fn reach(&mut self, end: &mut usize, wanted: usize) {
        while *end < wanted {
            *end += 1;
            self.ways[*end].price = ENDLESS;
        }
    }

    /// Goes back from the end, and lets each way say where the next one starts.
    fn turn(&mut self, mut to: usize) {
        self.end = to;
        let Way { mut from, mut what, .. } = self.ways[to];
        while to != 0 {
            let way = self.ways[to];
            let before = from as usize;
            if way.has_letter != 0 {
                let letter = &mut self.ways[before];
                (letter.what, letter.has_letter, letter.from) = (LETTER, 0, from - 1);
                if way.has_earlier != 0 {
                    let earlier = &mut self.ways[before - 1];
                    (earlier.has_letter, earlier.from, earlier.what) = (0, way.earlier_from, way.earlier);
                }
            }
            let way = &mut self.ways[before];
            let next = (core::mem::replace(&mut way.from, to as u32), core::mem::replace(&mut way.what, what));
            (from, what) = next;
            to = before;
        }
    }

    /// The next symbol of those that are chosen.
    fn next(&mut self) -> Symbol {
        let way = &self.ways[self.at];
        let length = way.from as usize - self.at;
        self.at = way.from as usize;
        symbol(way.what, length)
    }
}

impl Encoder {
    /// What was found at the byte to write, which the finder may have seen already.
    fn found(&mut self, view: &mut View) {
        if self.finder.ahead == 0 {
            (self.choice.count, self.choice.longest) = self.finder.find(view, &mut self.choice.matches);
        }
    }

    pub fn choose_fast(&mut self, view: &mut View) -> Symbol {
        self.found(view);
        let Encoder { finder, choice, model, .. } = self;
        let (mut count, mut length) = (choice.count, choice.longest);
        let here = finder.at - 1;
        let left = (finder.left() + 1).min(LONGEST);
        if left < 2 {
            return Symbol::Letter;
        }
        let (mut again, mut which) = (0, 0);
        for (number, &last) in model.last.iter().enumerate() {
            let same = length_at(view.window, here, last, left);
            if same >= finder.nice as usize {
                finder.skip(view, same - 1);
                return Symbol::Again(number, same);
            }
            if same > again {
                (again, which) = (same, number);
            }
        }
        let mut distance = 0;
        if length >= 2 {
            distance = choice.matches[count - 1].distance;
            if length >= finder.nice as usize {
                finder.skip(view, length - 1);
                return Symbol::New(distance, length);
            }
            // A match that is one byte shorter can be so much nearer that it is better.
            while count > 1 && length == choice.matches[count - 2].length as usize + 1 {
                let other = choice.matches[count - 2];
                if !is_far(other.distance, distance) {
                    break;
                }
                count -= 1;
                (length, distance) = (other.length as usize, other.distance);
            }
            if length == 2 && distance >= 0x80 {
                length = 1;
            }
        }
        if again >= 2
            && (again + 1 >= length
                || again + 2 >= length && distance > 1 << 9
                || again + 3 >= length && distance > 1 << 15)
        {
            finder.skip(view, again - 1);
            return Symbol::Again(which, again);
        }
        if length < 2 || left <= 2 {
            return Symbol::Letter;
        }
        // The next byte can have a better one. Then this one is written alone.
        (choice.count, choice.longest) = finder.find(view, &mut choice.matches);
        let next = choice.longest;
        if next >= 2 {
            let other = choice.matches[choice.count - 1].distance;
            if next >= length && other < distance
                || next == length + 1 && !is_far(distance, other)
                || next > length + 1
                || next + 1 >= length && length >= 3 && is_far(other, distance)
            {
                return Symbol::Letter;
            }
        }
        let limit = (length - 1).max(2);
        let after = &view.window[here + 1..][..limit];
        if model.last.iter().any(|&last| {
            (here + 1).checked_sub(last as usize + 1).is_some_and(|from| view.window[from..][..limit] == *after)
        }) {
            return Symbol::Letter;
        }
        finder.skip(view, length - 2);
        Symbol::New(distance, length)
    }

    pub fn choose(&mut self, view: &mut View, here: usize) -> Symbol {
        if self.choice.at != self.choice.end {
            return self.choice.next();
        }
        if self.finder.ahead == 0 {
            self.prices.renew(&self.model);
        }
        let mut end = match self.first_ways(view, here) {
            Ok(end) => end,
            Err(symbol) => return symbol,
        };
        let mut at = 1;
        while at < end {
            (self.choice.count, self.choice.longest) = self.finder.find(view, &mut self.choice.matches);
            if self.choice.longest >= self.finder.nice as usize {
                break;
            }
            end = self.more_ways(view.window, here + at, at, end);
            at += 1;
        }
        self.choice.turn(at);
        self.choice.at = 0;
        self.choice.next()
    }

    /// The ways with a single symbol from here on. Returns how far they go, or a symbol if there is
    /// nothing to choose.
    fn first_ways(&mut self, view: &mut View, here: usize) -> Result<usize, Symbol> {
        self.found(view);
        let Encoder { finder, choice, model, prices, .. } = self;
        let (count, length, nice) = (choice.count, choice.longest, finder.nice as usize);
        let left = (finder.left() + 1).min(LONGEST);
        if left < 2 {
            return Err(Symbol::Letter);
        }
        let again = model.last.map(|last| length_at(view.window, here, last, left));
        // The first one of the longest.
        let which = (1..4).fold(0, |best, which| if again[which] > again[best] { which } else { best });
        if again[which] >= nice {
            finder.skip(view, again[which] - 1);
            return Err(Symbol::Again(which, again[which]));
        }
        if length >= nice {
            finder.skip(view, length - 1);
            return Err(Symbol::New(choice.matches[count - 1].distance, length));
        }
        let window = view.window;
        let (letter, state, place) = (window[here], model.state, here & model.places);
        let other = here.checked_sub(model.last[0] as usize + 1).map(|from| window[from]);
        if length < 2 && other != Some(letter) && again[which] < 2 {
            return Err(Symbol::Letter);
        }
        let chances = &model.letters[model.letter(here, window[here - 1])];
        let alone = price(model.is_match[state][place], 0)
            + price_of_letter(chances, letter, other.filter(|_| state >= AFTER_MATCH));
        choice.ways[0].state = state as u32;
        choice.ways[0].last = model.last;
        let first = &mut choice.ways[1];
        (first.price, first.from, first.what, first.has_letter) = (alone, 0, LETTER, 0);
        let matched = price(model.is_match[state][place], 1);
        let repeated = matched + price(model.is_repeat[state], 1);
        if other == Some(letter) {
            choice.offer(1, repeated + price_of_single(model, state, place), 0, 0);
        }
        let end = length.max(again[which]);
        if end < 2 {
            return Err(symbol(choice.ways[1].what, 1));
        }
        choice.reach(&mut 1, end);
        for (which, &longest) in again.iter().enumerate().filter(|(_, length)| **length >= 2) {
            let price = repeated + price_of_repeat(model, which, state, place);
            for length in (2..=longest).rev() {
                choice.offer(length, price + prices.repeated.of(length, place), 0, which as u32);
            }
        }
        let own = matched + price(model.is_repeat[state], 0);
        let mut from = if again[0] >= 2 { again[0] + 1 } else { 2 };
        for number in 0..count {
            let Match { length, distance } = choice.matches[number];
            for length in from..=length as usize {
                choice.offer(length, own + prices.of_match(distance, length, place), 0, distance + 4);
            }
            from = from.max(length as usize + 1);
        }
        Ok(end)
    }

    /// The state and the last distances after the cheapest way to `at`.
    fn after(&mut self, at: usize) -> (usize, [u32; 4]) {
        let ways = &mut self.choice.ways;
        let way = ways[at];
        let after = |state: u32, what: u32, is_single: bool| match (what, state as usize) {
            (LETTER, state) => model::after_letter(state),
            (0, state) if is_single => model::after_single(state),
            (0..4, state) => model::after_repeat(state),
            (_, state) => model::after_match(state),
        };
        let mut from = way.from as usize;
        let mut what = way.what;
        let mut state;
        if way.has_letter != 0 {
            from -= 1;
            if way.has_earlier != 0 {
                from = way.earlier_from as usize;
                state = after(ways[from].state, way.earlier, false);
                what = way.earlier;
            } else {
                state = ways[from].state as usize;
            }
            // The byte, and the match with the same distance after it.
            state = model::after_repeat(model::after_letter(state));
        } else {
            state = after(ways[from].state, what, from + 1 == at);
        }
        let mut last = ways[from].last;
        match what {
            LETTER => {}
            0..4 => last[..=what as usize].rotate_right(1),
            _ => {
                last.rotate_right(1);
                last[0] = what - 4;
            }
        }
        (ways[at].state, ways[at].last) = (state as u32, last);
        (state, last)
    }

    /// The ways that go on from the cheapest one to `at`. Returns how far there are ways now.
    fn more_ways(&mut self, window: &[u8], here: usize, at: usize, mut end: usize) -> usize {
        let (state, last) = self.after(at);
        let Encoder { finder, choice, model, prices, .. } = self;
        let (nice, now) = (finder.nice as usize, choice.ways[at].price);
        let whole = (finder.left() + 1).min(OPTIONS - 1 - at);
        let (letter, other) = (window[here], window[here - last[0] as usize - 1]);
        let place = here & model.places;
        // What a byte costs somewhere behind this one, after a match.
        let letter_behind = |by: usize, state: usize, distance: u32| {
            let at = here + by;
            let chances = &model.letters[model.letter(at, window[at - 1])];
            price(model.is_match[state][at & model.places], 0)
                + price_of_letter(chances, window[at], Some(window[at - distance as usize - 1]))
        };
        // What it costs to repeat the last match there.
        let again_behind = |by: usize, state: usize, length: usize| {
            let place = (here + by) & model.places;
            price(model.is_match[state][place], 1)
                + price(model.is_repeat[state], 1)
                + price_of_repeat(model, 0, state, place)
                + prices.repeated.of(length, place)
        };
        let chances = &model.letters[model.letter(here, window[here - 1])];
        let alone = now
            + price(model.is_match[state][place], 0)
            + price_of_letter(chances, letter, (state >= AFTER_MATCH).then_some(other));
        let mut is_single = alone < choice.ways[at + 1].price;
        choice.offer(at + 1, alone, at, LETTER);
        let matched = now + price(model.is_match[state][place], 1);
        let repeated = matched + price(model.is_repeat[state], 1);
        let next = &mut choice.ways[at + 1];
        if other == letter && !((next.from as usize) < at && next.what == 0) {
            let price = repeated + price_of_single(model, state, place);
            if price <= next.price {
                (next.price, next.from, next.what, next.has_letter) = (price, at as u32, 0, 0);
                is_single = true;
            }
        }
        if whole < 2 {
            return end;
        }
        let left = whole.min(nice);
        // A byte, and then the last distance again.
        if !is_single && other != letter {
            let limit = whole.min(nice + 1);
            let length = same(&window[here..], &window[here - last[0] as usize - 1..], 1, limit) - 1;
            if length >= 2 {
                let to = at + 1 + length;
                choice.reach(&mut end, to);
                let price = alone + again_behind(1, model::after_letter(state), length);
                let way = &mut choice.ways[to];
                if price < way.price {
                    (way.price, way.from, way.what) = (price, at as u32 + 1, 0);
                    (way.has_letter, way.has_earlier) = (1, 0);
                }
            }
        }
        // A match, a byte, and the same distance again. `price` is that of the match.
        let offer_with_letter =
            |choice: &mut Choice, end: &mut usize, length: usize, distance: u32, price, what, state| {
                let from = &window[here - distance as usize - 1..];
                let limit = whole.min(length + 1 + nice);
                if length + 1 >= limit {
                    return;
                }
                let more = same(&window[here..], from, length + 1, limit) - length - 1;
                if more < 2 {
                    return;
                }
                let to = at + length + 1 + more;
                choice.reach(end, to);
                let price = price
                    + letter_behind(length, state, distance)
                    + again_behind(length + 1, model::after_letter(state), more);
                let way = &mut choice.ways[to];
                if price < way.price {
                    (way.price, way.from, way.what) = (price, (at + length + 1) as u32, 0);
                    (way.has_letter, way.has_earlier, way.earlier_from, way.earlier) = (1, 1, at as u32, what);
                }
            };
        let mut start = 2;
        for (which, &distance) in last.iter().enumerate() {
            let longest = length_at(window, here, distance, left);
            if longest < 2 {
                continue;
            }
            choice.reach(&mut end, at + longest);
            let price = repeated + price_of_repeat(model, which, state, place);
            for length in (2..=longest).rev() {
                choice.offer(at + length, price + prices.repeated.of(length, place), at, which as u32);
            }
            if which == 0 {
                start = longest + 1;
            }
            let price = price + prices.repeated.of(longest, place);
            offer_with_letter(choice, &mut end, longest, distance, price, which as u32, model::after_repeat(state));
        }
        let (mut count, mut longest) = (choice.count, choice.longest);
        if longest > left {
            longest = left;
            count = choice.matches.iter().position(|found| found.length as usize >= longest).unwrap_or(0);
            choice.matches[count].length = longest as u32;
            count += 1;
        }
        if longest >= start {
            let own = matched + price(model.is_repeat[state], 0);
            choice.reach(&mut end, at + longest);
            for number in 0..count {
                let Match { length: longest, distance } = choice.matches[number];
                let longest = longest as usize;
                if longest < start {
                    continue;
                }
                let mut price = 0;
                for length in start..=longest {
                    price = own + prices.of_match(distance, length, place);
                    choice.offer(at + length, price, at, distance + 4);
                }
                let state = model::after_match(state);
                offer_with_letter(choice, &mut end, longest, distance, price, distance + 4, state);
                start = longest + 1;
            }
        }
        end
    }
}

/// How long the match with a distance is, or zero if it isn't one.
#[inline(always)]
fn length_at(window: &[u8], here: usize, distance: u32, limit: usize) -> usize {
    let Some(from) = here.checked_sub(distance as usize + 1) else { return 0 };
    let (one, other) = (&window[here..], &window[from..]);
    if one[..2] == other[..2] { same(one, other, 2, limit) } else { 0 }
}

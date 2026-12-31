//! Finds what was there before, and makes the sequences of a block from it.

use super::write::Sequence;
use crate::bytes::same;

/// How hard to look, see `_LEVELS` in the library.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Effort {
    /// How far back matches can go.
    pub window: usize,
    /// The bits of the numbers of places in both tables.
    pub hash: u32,
    pub links: u32,
    /// How many older places are tried. Zero is for the fast way, that takes what it finds first.
    pub depth: u32,
    /// How many places later a better match may start. Without `depth`, how many more places a step skips.
    pub later: u32,
    /// How many bytes a hash needs.
    pub bytes: u32,
    /// Matches of this length are taken without looking further. In the fast way, it isn't zero if
    /// there is a second table for longer matches.
    pub nice: u32,
}

/// The numbers in the tables are places plus `offset`, so that a zero is too far away for everything.
#[repr(C)]
pub struct Finder {
    pub effort: Effort,
    offset: u32,
    /// The next place that isn't in the tables.
    next: usize,
    pub repeats: [u32; 3],
}

/// What a block is made of.
#[derive(Default)]
pub struct Parts {
    pub letters: alloc::vec::Vec<u8>,
    pub sequences: alloc::vec::Vec<Sequence>,
}

#[derive(Clone, Copy)]
struct Match {
    at: usize,
    length: usize,
    distance: usize,
}

/// The data and the tables. Everything before `start` was in older blocks.
pub struct View<'v> {
    pub data: &'v [u8],
    pub start: usize,
    pub hash: &'v mut [u32],
    pub links: &'v mut [u32],
}

/// Hashes look at so many bytes, and nothing starts closer to the end.
const SPARE: usize = 8;

#[inline(always)]
fn word(data: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(*data[at..].first_chunk().expect("matches start before the last bytes"))
}

#[inline(always)]
fn half(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(*data[at..].first_chunk().expect("matches start before the last bytes"))
}

/// The number of the first bytes in a table.
#[inline(always)]
fn hashed(word: u64, bytes: u32, bits: u32) -> usize {
    ((word << (64 - 8 * bytes)).wrapping_mul(0x9E37_79B1_85EB_CA87) >> (64 - bits)) as usize
}

impl Finder {
    pub fn start(&mut self, effort: Effort) {
        *self = Finder { effort, offset: 1, next: 0, repeats: [1, 4, 8] };
    }

    /// The data moves to the front by so many bytes.
    pub fn move_back(&mut self, by: usize, tables: [&mut [u32]; 2]) {
        self.next = self.next.saturating_sub(by);
        match self.offset.checked_add(by as u32).filter(|offset| *offset < 1 << 31) {
            Some(offset) => self.offset = offset,
            None => {
                // The numbers would get too large, so all of them become smaller.
                let less = self.offset + by as u32 - 1;
                tables.into_iter().flatten().for_each(|place| *place = place.saturating_sub(less));
                self.offset = 1;
            }
        }
    }

    pub fn run(&mut self, view: &mut View, parts: &mut Parts) {
        parts.letters.clear();
        parts.sequences.clear();
        let from = match (self.effort.depth, self.effort.nice) {
            (0, 0) => self.fast::<false>(view, parts),
            (0, _) => self.fast::<true>(view, parts),
            _ => self.careful(view, parts),
        };
        parts.letters.extend_from_slice(&view.data[from..]);
    }

    /// The lowest place that a match can have.
    fn low(&self, at: usize) -> usize {
        at.saturating_sub(self.effort.window)
    }

    /// Adds a match, and all letters since `from`.
    fn add(&mut self, parts: &mut Parts, data: &[u8], from: usize, found: Match) {
        let Match { at, length, distance } = found;
        let (many, far, [one, two, three]) = (at - from, distance as u32, self.repeats);
        parts.letters.extend_from_slice(&data[from..at]);
        // Without letters, the last distance would only have made the last match longer.
        let known = if many > 0 { [one, two, three] } else { [two, three, one.wrapping_sub(1)] };
        let which = known.iter().position(|&known| known == far && known > 0);
        self.repeats = match which.map(|which| which + usize::from(many == 0)) {
            Some(0) => self.repeats,
            Some(1) => [far, one, three],
            _ => [far, one, two],
        };
        let distance = which.map_or(far + 3, |which| which as u32 + 1);
        parts.sequences.push(Sequence { letters: many as u32, distance, length: length as u32 });
    }

    /// Whether a number of a table is the place of a match here.
    #[inline(always)]
    fn place(&self, number: u32, at: usize) -> Option<usize> {
        let distance = (at as u32 + self.offset).wrapping_sub(number) as usize;
        // A distance of zero is too large after this.
        (distance.wrapping_sub(1) < at.min(self.effort.window)).then(|| at - distance)
    }

    /// Takes what a table finds first. With `TWO`, another one is for matches of eight bytes.
    fn fast<const TWO: bool>(&mut self, view: &mut View, parts: &mut Parts) -> usize {
        let View { data, start, hash, links } = view;
        let (data, Effort { window, hash: bits, links: short_bits, bytes, later, .. }) = (*data, self.effort);
        let (mut at, mut from) = (*start, *start);
        while at + SPARE < data.len() {
            let (now, here) = (word(data, at), at as u32 + self.offset);
            let long = if TWO { core::mem::replace(&mut hash[hashed(now, 8, bits)], here) } else { 0 };
            let short =
                if TWO { &mut links[hashed(now, bytes, short_bits)] } else { &mut hash[hashed(now, bytes, bits)] };
            let short = core::mem::replace(short, here);
            let repeat = self.repeats[0] as usize;
            let found = if repeat <= (at + 1).min(window) && half(data, at + 1 - repeat) == (now >> 8) as u32 {
                Match { at: at + 1, length: length_of(data, at + 1, repeat, 4), distance: repeat }
            } else if TWO && let Some(place) = self.place(long, at).filter(|&place| word(data, place) == now) {
                self.widen(data, from, at, at - place)
            } else if let Some(place) = self.place(short, at).filter(|&place| half(data, place) == now as u32) {
                self.widen(data, from, at, at - place)
            } else {
                // Where nothing is found for long, the steps get larger, and levels below zero start with larger ones.
                at += 1 + later as usize + ((at - from) >> 8);
                continue;
            };
            self.add(parts, data, from, found);
            let before = at;
            at = found.at + found.length;
            from = at;
            // Two places inside of the match, too.
            for place in [before + 2, at - 2] {
                if place + SPARE < data.len() {
                    let (word, number) = (word(data, place), place as u32 + self.offset);
                    if TWO {
                        hash[hashed(word, 8, bits)] = number;
                        links[hashed(word, bytes, short_bits)] = number;
                    } else {
                        hash[hashed(word, bytes, bits)] = number;
                    }
                }
            }
            while let Some(again) = self.again(data, at) {
                self.add(parts, data, from, again);
                at += again.length;
                from = at;
            }
        }
        from
    }

    /// A match right behind another one, with the distance before the last one.
    fn again(&self, data: &[u8], at: usize) -> Option<Match> {
        let distance = self.repeats[1] as usize;
        let is_same =
            at + SPARE < data.len() && distance <= at - self.low(at) && half(data, at) == half(data, at - distance);
        is_same.then(|| Match { at, length: length_of(data, at, distance, 4), distance })
    }

    /// A match of four bytes or more, which can start earlier than here.
    fn widen(&self, data: &[u8], from: usize, at: usize, distance: usize) -> Match {
        let end = at + length_of(data, at, distance, 4);
        let low = self.low(at) + distance;
        let (low, mut at) = (from.max(low), at);
        while at > low && data[at - 1] == data[at - 1 - distance] {
            at -= 1;
        }
        Match { at, length: end - at, distance }
    }

    /// Adds all of the data to the tables.
    pub fn learn_all(&mut self, view: &mut View) {
        let end = view.data.len().saturating_sub(SPARE);
        if self.effort.depth > 0 {
            return self.learn(view, end);
        }
        let Effort { hash, links, bytes, nice, .. } = self.effort;
        for place in 0..end {
            let (word, number) = (word(view.data, place), place as u32 + self.offset);
            view.hash[hashed(word, if nice > 0 { 8 } else { bytes }, hash)] = number;
            if nice > 0 {
                view.links[hashed(word, bytes, links)] = number;
            }
        }
    }

    /// Adds all places before `at` to the chains.
    fn learn(&mut self, view: &mut View, at: usize) {
        let mask = view.links.len() - 1;
        for place in self.next..at {
            let first = &mut view.hash[hashed(word(view.data, place), self.effort.bytes, self.effort.hash)];
            view.links[place & mask] = core::mem::replace(first, place as u32 + self.offset);
        }
        self.next = self.next.max(at);
    }

    /// The longest match here that is longer than `length`.
    fn best(&mut self, view: &mut View, at: usize, mut length: usize) -> Option<Match> {
        self.learn(view, at);
        let (data, mask, mut found) = (view.data, view.links.len() - 1, None);
        let mut number = view.hash[hashed(word(data, at), self.effort.bytes, self.effort.hash)];
        for _ in 0..self.effort.depth {
            let Some(place) = self.place(number, at) else { break };
            if data[place + length] == data[at + length] {
                let new = length_of(data, at, at - place, 0);
                if new > length {
                    (length, found) = (new, Some(Match { at, length: new, distance: at - place }));
                    if new >= self.effort.nice as usize || at + new == data.len() {
                        break;
                    }
                }
            }
            // A chain is as long as its table, and then it leads to newer places.
            let next = view.links[place & mask];
            if next >= number || at - place > mask {
                break;
            }
            number = next;
        }
        found
    }

    /// Looks for the best match here, and whether a better one starts a bit later.
    fn careful(&mut self, view: &mut View, parts: &mut Parts) -> usize {
        let data = view.data;
        let (mut at, mut from) = (view.start, view.start);
        while at + SPARE < data.len() {
            let Some(mut found) = self.any(view, at, 3) else {
                at += 1 + ((at - from) >> 8);
                continue;
            };
            let mut worth = value(&found, &self.repeats);
            let mut tried = 0;
            while tried < self.effort.later && at + 1 + SPARE < data.len() && found.length < self.effort.nice as usize {
                at += 1;
                tried += 1;
                // One more letter has to pay.
                let better = self.any(view, at, 3).map(|new| (value(&new, &self.repeats), new));
                if let Some((new_worth, new)) =
                    better.filter(|(new_worth, _)| *new_worth > worth + 1 + 3 * tried as i32)
                {
                    (found, worth, tried) = (new, new_worth, 0);
                }
            }
            if !self.repeats.contains(&(found.distance as u32)) {
                let wide = self.widen(data, from, found.at, found.distance);
                found = wide;
            }
            self.add(parts, data, from, found);
            at = found.at + found.length;
            from = at;
            while let Some(again) = self.again(data, at) {
                self.add(parts, data, from, again);
                at += again.length;
                from = at;
            }
        }
        // What the next block finds here.
        self.learn(view, data.len().saturating_sub(SPARE).max(self.next));
        from
    }

    /// The best match here, with an older distance or with a new one.
    fn any(&mut self, view: &mut View, at: usize, length: usize) -> Option<Match> {
        let (data, low) = (view.data, self.low(at));
        let mut found: Option<Match> = None;
        for distance in self.repeats.map(|repeat| repeat as usize) {
            if distance <= at - low && data[at - distance..][..3] == data[at..][..3] {
                let new = Match { at, length: length_of(data, at, distance, 3), distance };
                if found.is_none_or(|found| found.length < new.length) {
                    found = Some(new);
                }
            }
        }
        let new = self.best(view, at, length);
        match (found, new) {
            (Some(found), Some(new)) if value(&new, &self.repeats) > value(&found, &self.repeats) => Some(new),
            (None, new) => new,
            (found, _) => found,
        }
    }
}

/// What a match saves, in quarters of a letter that is written.
fn value(found: &Match, repeats: &[u32; 3]) -> i32 {
    let is_known = repeats.contains(&(found.distance as u32));
    let bits = if is_known { 1 } else { (found.distance as u32 + 3).ilog2() as i32 };
    4 * found.length as i32 - bits
}

/// How long the data here is the same as `distance` bytes before, of which `known` are known to be.
#[inline(always)]
fn length_of(data: &[u8], at: usize, distance: usize, known: usize) -> usize {
    same(&data[at - distance..], &data[at..], known, data.len() - at)
}

//! Finds what was there before: for each place, matches of growing length, each as near as possible.
//!
//! Three tables say where two, three and four bytes were seen last. From the place for four on, all
//! older ones with the same hash are in a chain, or in a binary tree that is sorted by what follows.

use super::View;
use crate::bytes::same;
use crate::checksums;

pub const LONGEST: usize = 273;

const PAIRS: usize = 1 << 10;
const TRIPLES: usize = 1 << 16;

/// Bytes that were there `distance + 1` bytes ago.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Match {
    pub length: u32,
    pub distance: u32,
}

/// Where the encoder is. The numbers in the tables are places plus `offset`, so that a zero is too
/// far away for everything.
#[repr(C)]
pub struct Finder {
    pub at: usize,
    /// How many places the finder is further than the encoder.
    pub ahead: usize,
    /// The end of what may be encoded now, and the end of what is there.
    pub limit: usize,
    pub end: usize,
    pub is_last: u32,
    /// Matches of this length are taken without looking further.
    pub nice: u32,
    depth: u32,
    /// How many bytes a hash needs, and whether there are trees.
    bytes: u32,
    is_tree: u32,
    mask: u32,
    offset: u32,
    ring_at: u32,
    ring: u32,
}

/// The number of entries in the hash tables and in the chains or trees.
pub fn sizes(finder: u32, dictionary: usize, ring: usize) -> [usize; 2] {
    let bytes = finder & 15;
    let own = [0, PAIRS, PAIRS + TRIPLES][bytes as usize - 2];
    [mask(bytes, dictionary) as usize + 1 + own, if finder > 15 { 2 * ring } else { ring }]
}

fn mask(bytes: u32, dictionary: usize) -> u32 {
    if bytes == 2 {
        return 0xffff;
    }
    let mask = (u32::MAX >> (dictionary as u32 - 1).leading_zeros()) >> 1 | 0xffff;
    match mask > 1 << 24 {
        true if bytes == 3 => (1 << 24) - 1,
        true => mask >> 1,
        false => mask,
    }
}

impl Finder {
    /// `ring` is one more than the largest distance.
    pub fn new(finder: u32, dictionary: usize, ring: usize, nice: u32, depth: u32) -> Finder {
        let (bytes, is_tree) = (finder & 15, u32::from(finder > 15));
        let nice = nice.max(bytes);
        let usual = if finder > 15 { 16 + nice / 2 } else { 4 + nice / 4 };
        Finder {
            at: 0,
            ahead: 0,
            limit: 0,
            end: 0,
            is_last: 0,
            nice,
            depth: if depth == 0 { usual } else { depth },
            bytes,
            is_tree,
            mask: mask(bytes, dictionary),
            offset: ring as u32,
            ring_at: 0,
            ring: ring as u32,
        }
    }

    /// How many bytes follow the ones that the finder has seen.
    pub fn left(&self) -> usize {
        self.end - self.at
    }

    /// Moves the bytes in the window, and with them every place.
    pub fn move_back(&mut self, by: usize) {
        self.offset += by as u32;
        self.at -= by;
        self.limit -= by;
        self.end -= by;
    }

    /// The matches at the next place. Returns their number and the length of the longest.
    pub fn find(&mut self, view: &mut View, matches: &mut [Match]) -> (usize, usize) {
        let count = self.step::<true>(view, matches);
        self.ahead += 1;
        let Some(&last) = matches[..count].last() else { return (0, 0) };
        let mut length = last.length as usize;
        if last.length == self.nice {
            let limit = (self.left() + 1).min(LONGEST);
            let here = self.at - 1;
            length = same(&view.window[here..], &view.window[here - last.distance as usize - 1..], length, limit);
        }
        (count, length)
    }

    pub fn skip(&mut self, view: &mut View, count: usize) {
        self.ahead += count;
        for _ in 0..count {
            self.step::<false>(view, &mut []);
        }
    }

    #[inline(always)]
    fn step<const FINDS: bool>(&mut self, view: &mut View, matches: &mut [Match]) -> usize {
        match (self.bytes, self.is_tree) {
            (4, 1) => self.next::<4, true, FINDS>(view, matches),
            (3, 1) => self.next::<3, true, FINDS>(view, matches),
            (2, 1) => self.next::<2, true, FINDS>(view, matches),
            (3, _) => self.next::<3, false, FINDS>(view, matches),
            _ => self.next::<4, false, FINDS>(view, matches),
        }
    }

    /// Adds the next place to the tables. If `FINDS`, it writes the matches and returns their number.
    fn next<const BYTES: usize, const IS_TREE: bool, const FINDS: bool>(
        &mut self,
        view: &mut View,
        matches: &mut [Match],
    ) -> usize {
        let limit = self.left().min(self.nice as usize);
        if limit < BYTES {
            self.at += 1;
            return 0;
        }
        let here = &view.window[self.at..];
        let now = self.at as u32 + self.offset;
        let (mut count, mut best) = (0, BYTES.min(3) - 1);
        let first;
        if BYTES == 2 {
            let place = usize::from(u16::from_le_bytes([here[0], here[1]]));
            first = core::mem::replace(&mut view.hash[place], now);
        } else {
            let two = checksums::of_byte(here[0]) ^ u32::from(here[1]);
            let three = two ^ u32::from(here[2]) << 8;
            let pair = core::mem::replace(&mut view.hash[two as usize % PAIRS], now);
            let mut near = now - pair;
            let is_there = |near: u32, length: usize| {
                near < self.ring && view.window[self.at - near as usize..][..length] == here[..length]
            };
            if BYTES == 3 {
                first = core::mem::replace(&mut view.hash[PAIRS + (three & self.mask) as usize], now);
                if FINDS && is_there(near, 1) {
                    count = 1;
                }
            } else {
                let four = three ^ checksums::of_byte(here[3]) << 5;
                let triple = core::mem::replace(&mut view.hash[PAIRS + three as usize % TRIPLES], now);
                first = core::mem::replace(&mut view.hash[PAIRS + TRIPLES + (four & self.mask) as usize], now);
                if FINDS {
                    if is_there(near, 1) {
                        matches[0] = Match { length: 2, distance: near - 1 };
                        count = 1;
                    }
                    let far = now - triple;
                    if near != far && is_there(far, 1) {
                        near = far;
                        count += 1;
                        best = 3;
                    }
                }
            }
            if count > 0 {
                let there = &view.window[self.at - near as usize..];
                let length = same(here, there, best, limit);
                matches[count - 1] = Match { length: length as u32, distance: near - 1 };
                if length == limit {
                    match IS_TREE {
                        true => _ = self.sort::<false>(view, matches, first, limit, 0, count),
                        false => view.links[self.ring_at as usize] = first,
                    }
                    self.go_on(view);
                    return count;
                }
                best = length;
            }
            if BYTES == 4 {
                best = best.max(3);
            }
        }
        let count = match IS_TREE {
            true => self.sort::<FINDS>(view, matches, first, limit, best, count),
            false => self.follow::<FINDS>(view, matches, first, limit, best, count),
        };
        self.go_on(view);
        count
    }

    /// The place in the ring for something so far back.
    #[inline(always)]
    fn ring_place(&self, back: u32) -> usize {
        let start = if back > self.ring_at { self.ring } else { 0 };
        (self.ring_at + start - back) as usize
    }

    /// Goes through the chain of places with the same hash.
    #[inline(always)]
    fn follow<const FINDS: bool>(
        &self,
        view: &mut View,
        matches: &mut [Match],
        mut other: u32,
        limit: usize,
        mut best: usize,
        mut count: usize,
    ) -> usize {
        view.links[self.ring_at as usize] = other;
        if !FINDS {
            return 0;
        }
        let (here, now) = (&view.window[self.at..], self.at as u32 + self.offset);
        for _ in 0..self.depth {
            let back = now - other;
            if back >= self.ring {
                break;
            }
            other = view.links[self.ring_place(back)];
            let there = &view.window[self.at - back as usize..];
            if there[best] == here[best] && there[0] == here[0] {
                let length = same(here, there, 1, limit);
                if length > best {
                    best = length;
                    matches[count] = Match { length: length as u32, distance: back - 1 };
                    count += 1;
                    if length == limit {
                        break;
                    }
                }
            }
        }
        count
    }

    /// Makes this place the root of its tree, and splits what was there into smaller and larger.
    #[inline(always)]
    fn sort<const FINDS: bool>(
        &self,
        view: &mut View,
        matches: &mut [Match],
        mut other: u32,
        limit: usize,
        mut best: usize,
        mut count: usize,
    ) -> usize {
        let (here, now) = (&view.window[self.at..][..limit], self.at as u32 + self.offset);
        let links = view.links.as_chunks_mut::<2>().0;
        // The places that get the next smaller and the next larger one, and what those have in common
        // with this one.
        let mut open = [(self.ring_at as usize, 0), (self.ring_at as usize, 1)];
        let mut shared = [0, 0];
        for left in (0..=self.depth).rev() {
            let back = now - other;
            if left == 0 || back >= self.ring {
                break;
            }
            let place = self.ring_place(back);
            let there = &view.window[self.at - back as usize..][..limit];
            let mut length = shared[0].min(shared[1]);
            if there[length] == here[length] {
                length = same(here, there, length + 1, limit);
                if FINDS && length > best {
                    best = length;
                    matches[count] = Match { length: length as u32, distance: back - 1 };
                    count += 1;
                }
                if length == limit {
                    let pair = links[place];
                    links[open[0].0][open[0].1] = pair[0];
                    links[open[1].0][open[1].1] = pair[1];
                    return count;
                }
            }
            let side = usize::from(there[length] > here[length]);
            links[open[side].0][open[side].1] = other;
            open[side] = (place, 1 - side);
            other = links[place][1 - side];
            shared[side] = length;
        }
        for (place, side) in open {
            links[place][side] = 0;
        }
        count
    }

    fn go_on(&mut self, view: &mut View) {
        self.at += 1;
        self.ring_at = if self.ring_at + 1 == self.ring { 0 } else { self.ring_at + 1 };
        if self.at as u32 + self.offset == u32::MAX {
            // The numbers become small again. What is too far away anyway becomes zero.
            let less = u32::MAX - self.ring;
            for table in [&mut *view.hash, &mut *view.links] {
                table.iter_mut().for_each(|place| *place = place.saturating_sub(less));
            }
            self.offset -= less;
        }
    }
}

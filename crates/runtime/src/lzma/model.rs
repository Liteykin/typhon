//! What the encoder and the decoder know about the data so far: the chances of each decision, and
//! the last four distances.

use super::range::{Chance, EVEN};

/// What the last symbols were, as a number. From this one on, the last one was a match.
pub const AFTER_MATCH: usize = 7;
const STATES: usize = 12;
/// How many ways the lowest bits of the place can matter.
pub const PLACES: usize = 16;
/// Distances below this have chances for all of their bits.
pub const NEAR: usize = 128;
/// Slots from here on have bits without chances.
pub const PLAIN: usize = 14;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Lengths {
    pub is_middle: Chance,
    pub is_high: Chance,
    pub low: [[Chance; 8]; PLACES],
    pub middle: [[Chance; 8]; PLACES],
    pub high: [Chance; 256],
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Model {
    pub is_match: [[Chance; PLACES]; STATES],
    pub is_repeat: [Chance; STATES],
    pub is_second: [Chance; STATES],
    pub is_third: [Chance; STATES],
    pub is_fourth: [Chance; STATES],
    pub is_long: [[Chance; PLACES]; STATES],
    /// The upper six bits of distances, by the length of the match.
    pub slots: [[Chance; 64]; 4],
    pub near: [Chance; NEAR - PLAIN + 1],
    pub far: [Chance; 16],
    pub lengths: Lengths,
    pub repeated: Lengths,
    pub letters: [[Chance; 0x300]; 16],
    pub state: usize,
    pub last: [u32; 4],
    /// How many upper bits of the byte before matter for a byte, and which bits of its place.
    pub context: u32,
    pub letter_places: usize,
    pub places: usize,
}

impl Lengths {
    const NEW: Lengths = Lengths {
        is_middle: EVEN,
        is_high: EVEN,
        low: [[EVEN; 8]; PLACES],
        middle: [[EVEN; 8]; PLACES],
        high: [EVEN; 256],
    };
}

impl Model {
    /// The numbers are called `lc`, `lp` and `pb` elsewhere.
    pub fn reset(&mut self, context: u32, letter_places: u32, places: u32) {
        *self = Model {
            is_match: [[EVEN; PLACES]; STATES],
            is_repeat: [EVEN; STATES],
            is_second: [EVEN; STATES],
            is_third: [EVEN; STATES],
            is_fourth: [EVEN; STATES],
            is_long: [[EVEN; PLACES]; STATES],
            slots: [[EVEN; 64]; 4],
            near: [EVEN; NEAR - PLAIN + 1],
            far: [EVEN; 16],
            lengths: Lengths::NEW,
            repeated: Lengths::NEW,
            letters: [[EVEN; 0x300]; 16],
            state: 0,
            last: [0; 4],
            context,
            letter_places: (1 << letter_places) - 1,
            places: (1 << places) - 1,
        };
    }

    /// Which chances a byte has.
    #[inline(always)]
    pub fn letter(&self, place: usize, before: u8) -> usize {
        ((place & self.letter_places) << self.context | usize::from(before) >> (8 - self.context)) & 15
    }

    /// Makes a distance the first of the last four.
    pub fn use_again(&mut self, which: usize) {
        self.last[..=which].rotate_right(1);
    }

    pub fn use_new(&mut self, distance: u32) {
        self.last.rotate_right(1);
        self.last[0] = distance;
    }
}

pub fn after_letter(state: usize) -> usize {
    match state {
        0..4 => 0,
        4..10 => state - 3,
        _ => state - 6,
    }
}

pub fn after_match(state: usize) -> usize {
    if state < AFTER_MATCH { 7 } else { 10 }
}

pub fn after_repeat(state: usize) -> usize {
    if state < AFTER_MATCH { 8 } else { 11 }
}

pub fn after_single(state: usize) -> usize {
    if state < AFTER_MATCH { 9 } else { 11 }
}

/// The upper two bits of a distance, and how many bits it has.
#[inline(always)]
pub fn slot(distance: u32) -> usize {
    if distance < 4 {
        return distance as usize;
    }
    let bits = 31 - distance.leading_zeros();
    (bits << 1 | distance >> (bits - 1) & 1) as usize
}

/// How many bits follow such a slot, and the smallest distance in it.
#[inline(always)]
pub fn in_slot(slot: usize) -> (u32, usize) {
    let bits = (slot as u32 >> 1) - 1;
    (bits, (2 | slot & 1) << bits)
}

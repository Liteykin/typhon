//! What Python knows about letters outside of ASCII.
//!
//! A table finds something about a letter in at most three steps, and is small because most parts
//! of Unicode look alike: equal parts of it are there once.

pub mod letters;
pub mod steps;
#[rustfmt::skip]
mod tables;

pub use tables::*;

/// All letters before this one have one or two bytes in UTF-8.
const TWO_BYTES: usize = 0x800;

/// A byte for each place.
struct Table<const NEAR: usize> {
    /// The first places, for all letters that have one or two bytes in UTF-8.
    first: &'static [u8; NEAR],
    /// The others are in blocks of 16, and groups of 16 blocks. This says which group comes when.
    /// After the last one, all bytes are 0.
    order: &'static [u8],
    groups: &'static [[u8; 16]],
    blocks: &'static [[u8; 16]],
}

impl<const NEAR: usize> Table<NEAR> {
    #[inline(always)]
    fn at(&self, place: usize) -> u8 {
        if let Some(&found) = self.first.get(place) {
            return found;
        }
        let Some(&group) = self.order.get(place >> 8) else { return 0 };
        let block = self.groups[group as usize][place >> 4 & 15];
        self.blocks[block as usize][place & 15]
    }
}

/// The letters with a property, as one bit for each letter.
pub struct Letters(Table<{ TWO_BYTES / 8 }>);

impl Letters {
    /// Whether the letter with this code is one of them.
    #[inline(always)]
    pub fn has(&self, code: u32) -> bool {
        self.0.at(code as usize >> 3) >> (code & 7) & 1 != 0
    }
}

/// What letters become.
pub struct Changes {
    /// The number of the change for each letter.
    table: Table<TWO_BYTES>,
    /// What the first changes add to the code of a letter.
    adds: &'static [i32],
    /// The letters that the other changes put there instead, with zeros after the last one.
    several: &'static [[u16; 3]],
    /// Whether the uppercase letters of ASCII change, and the lowercase ones.
    ascii: [bool; 2],
    /// Whether a large sigma ends a word. If so, it only becomes the second one of its letters, and
    /// otherwise the first one.
    sigma: Option<fn(&str, usize) -> bool>,
}

/// What one letter becomes.
#[derive(Clone, Copy)]
pub enum Change {
    /// The letter with this code.
    One(u32),
    /// These letters, with zeros after the last one.
    Several(&'static [u16; 3]),
}

/// The other form of an ASCII letter, if it changes. The two only differ in this bit.
#[inline(always)]
pub fn switched(letter: u8, changes: bool) -> u8 {
    letter ^ u8::from(changes) << 5
}

impl Changes {
    #[inline(always)]
    pub fn of_ascii(&self, byte: u8) -> u8 {
        let [large, small] = self.ascii;
        switched(byte, large & byte.is_ascii_uppercase() | small & byte.is_ascii_lowercase())
    }

    /// What the letter with this code becomes, which is at a place in a text.
    #[inline(always)]
    pub fn of(&self, code: u32, text: &str, at: usize) -> Change {
        let change = self.table.at(code as usize) as usize;
        if let Some(&add) = self.adds.get(change) {
            return Change::One(code.wrapping_add_signed(add));
        }
        let several = &self.several[change - self.adds.len()];
        match self.sigma {
            Some(ends_word) if code == 'Σ' as u32 => Change::One(several[ends_word(text, at) as usize].into()),
            _ => Change::Several(several),
        }
    }
}

/// Whether a letter at a place in a text is the last one of a word that has others before it.
fn ends_word(text: &str, at: usize) -> bool {
    let is_cased = |found: Option<char>| found.is_some_and(|letter| CASED.has(letter as u32));
    let (before, from) = text.split_at(at);
    is_cased(before.chars().rev().find(|&letter| !IGNORED.has(letter as u32)))
        && !is_cased(from.chars().skip(1).find(|&letter| !IGNORED.has(letter as u32)))
}

/// The value of a decimal digit.
pub fn decimal(letter: char) -> Option<u8> {
    // Decimal digits always come in groups of ten.
    let count = (0..=letter as u32).rev().take_while(|&code| DECIMAL.has(code)).count();
    count.checked_sub(1).map(|before| (before % 10) as u8)
}

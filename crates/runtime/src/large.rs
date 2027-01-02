//! Ints of more than 64 bits in objects.
//!
//! An int in an object has 64 bits, and compiled code reads and writes it without any test. If one
//! needs more, the object gets a flag, and the place has the address of the number instead. The
//! highest 16 bits of such an address are set to those of the lowest numbers that fit. So in an
//! object with the flag, a number in that range is always one of these addresses.
//!
//! The fast versions of functions don't know about this. While any object has the flag,
//! [`Context::large`] isn't 0, and only wide versions work with ints in objects.
//!
//! Such an object owns all large numbers that were stored in it, until [`tidy`] finds out which of
//! them are gone.

use crate::Context;
use crate::addresses::Addresses;
use crate::objects::{Header, Ref, start_of};
use crate::word::{self, Word};
use alloc::{boxed::Box, vec::Vec};
use core::cell::Cell;
use typhon_abi::{Layout, layout::MOST_PARTS};

/// The value of [`Context::large`] if it isn't 0. No small word looks like this.
const SOME: u64 = 1 << 62;
/// How many large numbers an object can get before looking for the ones that are gone pays off.
const FEW: usize = 16;

/// All large numbers in objects.
#[derive(Default)]
pub struct Larges {
    /// The module variables whose values need more than 64 bits, by their number.
    pub(crate) globals: Vec<Word>,
    /// The large numbers of each object.
    owned: Addresses<Owned>,
    /// Further parts of a result, until the caller takes them.
    parts: [Option<Word>; MOST_PARTS],
}

struct Owned {
    /// A number that was stored several times is in here as often, and has as many owners.
    words: Vec<Word>,
    /// The number of words at which [`tidy`] looks at them.
    limit: usize,
}

impl Context {
    pub(crate) fn larges(&mut self) -> &mut Larges {
        self.larges.get_or_insert_with(Box::default)
    }

    fn owned_by(&mut self, object: Ref) -> &mut Owned {
        self.larges().owned.get(object.address()).expect("the object has the flag")
    }

    /// Brings [`Context::large`] up to date.
    fn note_large(&mut self) {
        let larges = self.larges();
        let any = !larges.owned.is_empty() || larges.parts.iter().any(Option::is_some);
        self.large = if any { SOME } else { 0 };
    }
}

static ALONE: Header = Header::ALONE;

/// An object with the flag, for large numbers that aren't in an object.
pub fn alone_object() -> Ref {
    // SAFETY: only the flags of this object are read.
    unsafe { Ref::at(&raw const ALONE as usize) }
}

/// Whether this is the address of a large number, if it is in an object with the flag.
pub fn is_address(number: i64) -> bool {
    number as u64 >> 48 == 0x8000
}

/// An int of any size, in the form that it has in an object with the flag.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Alone(i64);

/// The caller still owns the word.
pub fn alone(word: Word) -> Alone {
    Alone(word::fits(word).filter(|&number| !is_address(number)).unwrap_or_else(|| word.address()))
}

/// Only the entries up to the length have initialized integer fields. This includes the
/// zeroed gaps of a dictionary, but never the spare capacity of its buffer.
fn ints<'i>(cx: &mut Context, object: Ref) -> impl Iterator<Item = &'i Cell<i64>> + use<'i> {
    let shape = &cx.shapes()[object.shape_number()];
    let (from, count) = match start_of(cx, object) {
        Some(list) => (list.items(), list.length()),
        None => (object.fields().cast_mut(), 1),
    };
    let places = (0..count).flat_map(move |index| shape.ints().iter().map(move |at| index * shape.size + at));
    // SAFETY: the memory belongs to the object, and has ints there. There is a single thread.
    places.map(move |place| unsafe { &*from.add(place).cast::<Cell<i64>>() })
}

/// Gives an object the flag. After this, a number that looks like an address is one.
#[cold]
fn start(cx: &mut Context, object: Ref) {
    if object.has_large() {
        return;
    }
    object.get_large();
    cx.larges().owned.insert(object.address(), Owned { words: Vec::new(), limit: FEW });
    cx.large = SOME;
    for place in ints(cx, object) {
        if is_address(place.get()) {
            let word = word::new(cx, place.get());
            place.set(word.address());
            cx.owned_by(object).words.push(word);
        }
    }
}

/// Drops the large numbers that aren't in an object any more, if there can be many of them.
fn tidy(cx: &mut Context, object: Ref) {
    let owned = cx.owned_by(object);
    if owned.words.len() < owned.limit {
        return;
    }
    let mut words = core::mem::take(&mut owned.words);
    // An append writes each part before it publishes the new length. Earlier parts of this
    // item can own the most recent words even though the scan cannot see the item yet.
    let shape = &cx.shapes()[object.shape_number()];
    let pending = match shape.layout {
        Layout::List(_) | Layout::Row(_) => shape.ints().len().saturating_sub(1),
        _ => 0,
    };
    let settled = words.len().saturating_sub(pending);
    let (mut there, mut count) = (Addresses::default(), 0);
    for number in ints(cx, object) {
        if is_address(number.get()) {
            there.insert(number.get() as usize, ());
        }
        count += 1;
    }
    let mut index = 0;
    words.retain(|&word| {
        let stays = index >= settled || there.remove(word.address() as usize).is_some();
        index += 1;
        if !stays {
            word::drop(cx, word);
        }
        stays
    });
    let owned = cx.owned_by(object);
    // Looking at all places only pays off after about as many changes.
    owned.limit = FEW + 2 * words.len() + count / 4;
    owned.words = words;
}

/// Drops the large numbers of an object whose contents are gone.
#[cold]
pub fn forget(cx: &mut Context, object: Ref) {
    object.lose_large();
    let owned = cx.larges().owned.remove(object.address());
    owned.into_iter().flat_map(|owned| owned.words).for_each(|word| word::drop(cx, word));
    cx.note_large();
}

/// Swaps the large numbers of two objects, for objects that change places or contents.
pub fn swap(cx: &mut Context, a: Ref, b: Ref) {
    if cx.large == 0 {
        return;
    }
    let all = &mut cx.larges().owned;
    let [of_a, of_b] = [a, b].map(|object| all.remove(object.address()));
    for (object, owned) in [(a, of_b), (b, of_a)] {
        object.lose_large();
        if let Some(owned) = owned {
            object.get_large();
            all.insert(object.address(), owned);
        }
    }
}

/// Parts of an object that are copied into another one, in the form that they have there. The other
/// object then owns the large numbers in them. `None` if the parts can stay as they are. There is
/// an int at each of the places `ints` in every `size` bytes.
///
/// # Safety
/// If `from` has the flag, those of its ints that look like addresses must be addresses.
#[inline]
pub unsafe fn adopted(
    cx: &mut Context,
    to: Ref,
    (from, bytes): (Ref, &[u8]),
    (ints, size): (&[usize], usize),
) -> Option<Vec<u8>> {
    // The numbers of [`alone`] can be there although no object has the flag.
    let is_large = !from.is_none() && from.has_large();
    // SAFETY: the caller promises this.
    if cx.large == 0 && !is_large { None } else { unsafe { adopted_now(cx, to, (is_large, bytes), (ints, size)) } }
}

/// # Safety
/// See [`adopted`].
#[cold]
unsafe fn adopted_now(
    cx: &mut Context,
    to: Ref,
    (is_large, bytes): (bool, &[u8]),
    (ints, size): (&[usize], usize),
) -> Option<Vec<u8>> {
    if !is_large && !to.has_large() || ints.is_empty() || bytes.is_empty() {
        return None;
    }
    let mut copy = bytes.to_vec();
    let mut has_any = false;
    for item in copy.chunks_exact_mut(size) {
        for &at in ints {
            let place = item[at..].first_chunk_mut::<8>().expect("an int has so many bytes");
            let number = i64::from_ne_bytes(*place);
            if !is_address(number) {
                continue;
            }
            if !core::mem::replace(&mut has_any, true) {
                start(cx, to);
                tidy(cx, to);
            }
            let word = match is_large {
                // SAFETY: the caller promises that this is an address.
                true => unsafe { Word::at_address(number) }.keep(),
                false => word::new(cx, number),
            };
            cx.owned_by(to).words.push(word);
            *place = word.address().to_ne_bytes();
        }
    }
    has_any.then_some(copy)
}

/// The form of an int for storing it in an object. The caller still owns the word.
pub fn set(cx: &mut Context, object: Ref, word: Word) -> i64 {
    if let Some(number) = word::fits(word).filter(|&number| !is_address(number)) {
        return number;
    }
    start(cx, object);
    tidy(cx, object);
    cx.owned_by(object).words.push(word.keep());
    word.address()
}

/// The int that is stored as `number` in an object. The caller owns it.
pub fn get(cx: &mut Context, object: Ref, number: i64) -> Word {
    if is_address(number) && object.has_large() {
        // SAFETY: in an object with the flag, a number like this is an address.
        let word = unsafe { Word::at_address(number) };
        if cfg!(debug_assertions) {
            let words = &cx.owned_by(object).words;
            assert!(words.len() > 1000 || words.contains(&word), "nobody put this number there");
        }
        return word.keep();
    }
    word::new(cx, number)
}

/// The further part of the last result that is stored as `number`.
pub fn extra(cx: &mut Context, part: usize, number: i64) -> Word {
    if cx.large != 0
        && let Some(word) = cx.larges().parts[part].take()
    {
        cx.note_large();
        return word;
    }
    word::new(cx, number)
}

/// The form of a word as a further part of a result. The caller still owns the word.
pub fn more(cx: &mut Context, part: usize, word: Word) -> i64 {
    if let Some(number) = word::fits(word) {
        return number;
    }
    let old = cx.larges().parts[part].replace(word.keep());
    old.into_iter().for_each(|word| word::drop(cx, word));
    cx.large = SOME;
    // No small word looks like this, so the caller of the function then calls [`extra`].
    i64::MIN
}

//! Dictionaries and sets.
//!
//! Both are lists of entries, with a table that says where each key is. A dictionary keeps its
//! entries in the order in which they were added. A loop over a set of numbers visits its keys in
//! the same order as in CPython, which programs can observe, so its table works exactly like
//! CPython's. For a set of texts, CPython's order is different in every run.

use crate::contents::{Wanted, compare, compare_long};
use crate::hooks::Plain;
use crate::keys::{self, Kind};
use crate::large;
use crate::lists::{Items, Start};
use crate::objects::{self, Ref, Shape, empty, empty_in_order, lose, make};
use crate::text::{self, Text};
use crate::values::{At, NewPlace, Parts, Place, Value};
use crate::word::{Whole, Word};
use crate::{Context, bytes, errors, exports, hooks, word};
use alloc::{string::String, vec, vec::Vec};
use core::cmp::Ordering;
use core::mem::{MaybeUninit, offset_of};
use core::ptr::null_mut;
use typhon_abi::layout::{Equality, PARTS};
use typhon_abi::{Failure, HASH_OF_NONE, HASH_START, Layout, Type};

#[repr(C)]
pub struct Map {
    list: Start,
    /// The number of entries, without those that were removed.
    used: usize,
    /// Changes each time that a key is added or removed.
    version: usize,
    /// Each place in the table has 0, [`GONE`], or the index of the entry plus [`TAKEN`]. That is
    /// smaller than the table, so the bits above it are free for a part of the hash.
    table: *mut u32,
    /// The size of the table, which is 0 or a power of two.
    size: u32,
    /// How many places are [`GONE`].
    gone: u32,
    /// Where `pop` starts to search in a set with CPython's order.
    finger: u32,
    /// Whether the entries of such a set are in that order.
    is_sorted: bool,
    /// The [`mark`]s of all texts or integers that ever were keys here.
    marks: u64,
}

const _: () = {
    assert!(offset_of!(Map, used) == PARTS[3] as usize);
    assert!(offset_of!(Map, version) == PARTS[4] as usize);
};

const GONE: u32 = 1;
const TAKEN: u32 = 2;
/// Every entry in the table has this bit, so that no other value looks like one.
const THERE: u32 = 1 << 31;
/// The number of places that are tested together. A processor can't predict how many steps it takes
/// to find a key, and each wrong prediction costs more than testing all of them.
const GROUP: usize = 4;

// The generated probes read one full group and share the runtime's table layout.
const _: () = assert!(GROUP == 4);
pub const MAP_FACTOR: u64 = FACTORS[0];
pub const MAP_MARKS: usize = core::mem::offset_of!(Map, marks);
pub const MAP_TABLE: usize = core::mem::offset_of!(Map, table);
pub const MAP_SIZE: usize = core::mem::offset_of!(Map, size);
pub const MAP_GONE: usize = core::mem::offset_of!(Map, gone);
pub const MAP_IS_SORTED: usize = core::mem::offset_of!(Map, is_sorted);
/// The sizes and steps of CPython's tables.
const SMALLEST: usize = 8;
const IN_A_ROW: usize = 9;
const SHIFT: u32 = 5;
const LARGEST: usize = 1 << 31;

type Result<T> = core::result::Result<T, Failure>;

/// The shape of a dictionary or a set, and its data.
fn open<'m>(cx: &mut Context, object: Ref) -> (&'m Shape, &'m mut Map) {
    debug_assert!(cx.shapes()[object.shape_number()].keys.is_some());
    // SAFETY: compiled code only passes dictionaries and sets here, and those have a shape.
    unsafe { (cx.shapes().get_unchecked(object.shape_number()), &mut *(object.address() as *mut Map)) }
}

/// The type of the keys. If it is known at compile time, no key needs a look at the shape.
trait Keys {
    /// The type of the keys in the table.
    type Own: Keys;

    /// Whether a set of these can have CPython's order.
    const CAN_BE_EXACT: bool = true;

    /// Whether this only works while no key is a large number or contains one.
    const ARE_SMALL: bool = false;

    /// Only small integer lookups use the mark of the table hash.
    const INT: bool = false;

    /// Whether a method of the program can have a say in the hash.
    const CAN_ASK: bool = false;

    /// Whether the bits of the hashes are distributed evenly already. All searches in one table
    /// must agree on this.
    fn is_mixed(shape: &Shape) -> bool {
        shape.key() == Type::Text
    }

    /// Python's hash for a table with CPython's order, and otherwise any number.
    fn hash(cx: &mut Context, shape: &Shape, key: At) -> Result<i64>;
    fn are_same(cx: &mut Context, shape: &Shape, a: At, b: At) -> Result<bool>;

    /// Whether a table certainly doesn't have a key, as far as its marks tell. That only says
    /// something about small ones.
    #[inline(always)]
    fn is_missing(_: &Map, _: At) -> bool {
        false
    }
}

struct Ints;
struct Texts;
/// Objects that are only equal to themselves.
struct Places;
struct Bytes;
/// Tuples of ints.
struct Tuples;
struct Any;

/// The ints in a key.
fn ints<'k>(shape: &Shape, key: At) -> &'k [i64] {
    // SAFETY: a key has this size, and lives as long as it is in use.
    unsafe { core::slice::from_raw_parts(key.address().cast(), shape.size_of_key() / 8) }
}

impl Keys for Ints {
    type Own = Ints;

    const ARE_SMALL: bool = true;
    const INT: bool = true;

    #[inline(always)]
    fn is_mixed(_: &Shape) -> bool {
        false
    }

    #[inline(always)]
    fn hash(_: &mut Context, shape: &Shape, key: At) -> Result<i64> {
        // SAFETY: the key is an int.
        let number = unsafe { key.read::<i64>() };
        // Only CPython's order needs CPython's hash.
        Ok(if shape.is_exact() { hash_in_set(number) } else { number })
    }

    #[inline(always)]
    fn are_same(_: &mut Context, _: &Shape, a: At, b: At) -> Result<bool> {
        // SAFETY: both keys are ints.
        Ok(unsafe { a.read::<i64>() == b.read::<i64>() })
    }
}

impl Keys for Tuples {
    type Own = Tuples;

    const ARE_SMALL: bool = true;

    #[inline(always)]
    fn is_mixed(_: &Shape) -> bool {
        false
    }

    #[inline(always)]
    fn hash(_: &mut Context, shape: &Shape, key: At) -> Result<i64> {
        let mut hash = TupleHash::default();
        ints(shape, key).iter().for_each(|&part| hash.add(hash_int(part)));
        Ok(hash.finish())
    }

    #[inline(always)]
    fn are_same(_: &mut Context, shape: &Shape, a: At, b: At) -> Result<bool> {
        Ok(ints(shape, a).iter().zip(ints(shape, b)).all(|(a, b)| a == b))
    }
}

/// Use the table hash so that a key added through a different representation gets the same bit.
#[inline(always)]
fn int_mark(hash: u64) -> u64 {
    1 << (hash.wrapping_mul(FACTORS[0]) >> 58)
}

/// One bit for a text or null, which depends on the first bytes. Most programs that go through
/// a text look for each character in a small dictionary, and find almost none.
#[inline(always)]
fn mark(key: At) -> u64 {
    // SAFETY: the key is a text or null.
    let key = unsafe { key.read::<Text>() };
    if key.object().is_none() { 0 } else { 1 << (key.word().wrapping_mul(FACTORS[0]) >> 58) }
}

impl Keys for Texts {
    type Own = Texts;

    const CAN_BE_EXACT: bool = false;

    #[inline(always)]
    fn is_mixed(_: &Shape) -> bool {
        true
    }

    #[inline]
    fn hash(cx: &mut Context, _: &Shape, key: At) -> Result<i64> {
        // SAFETY: the key is a text or null.
        let key = unsafe { key.read::<Text>() };
        Ok(if key.object().is_none() { HASH_OF_NONE } else { hash_text(cx.known_seed(), key) })
    }

    #[inline(always)]
    fn is_missing(map: &Map, key: At) -> bool {
        mark(key) & !map.marks != 0
    }

    #[inline]
    fn are_same(_: &mut Context, _: &Shape, a: At, b: At) -> Result<bool> {
        // SAFETY: both keys are texts or null.
        let [a, b] = unsafe { [a.read::<Text>(), b.read::<Text>()] };
        Ok(a == b || !a.object().is_none() && !b.object().is_none() && text::are_same(a, b))
    }
}

impl Keys for Places {
    type Own = Places;

    const CAN_BE_EXACT: bool = false;

    #[inline(always)]
    fn is_mixed(_: &Shape) -> bool {
        false
    }

    #[inline(always)]
    fn hash(_: &mut Context, _: &Shape, key: At) -> Result<i64> {
        // SAFETY: the key is an object or null.
        let key = unsafe { key.read::<Ref>() };
        Ok(if key.is_none() { HASH_OF_NONE } else { keys::hash_of_place(key) })
    }

    #[inline(always)]
    fn are_same(_: &mut Context, _: &Shape, a: At, b: At) -> Result<bool> {
        // SAFETY: both keys are objects or null.
        Ok(unsafe { a.read::<Ref>() == b.read::<Ref>() })
    }
}

impl Keys for Bytes {
    type Own = Bytes;

    const CAN_BE_EXACT: bool = false;

    #[inline(always)]
    fn is_mixed(_: &Shape) -> bool {
        false
    }

    #[inline]
    fn hash(cx: &mut Context, _: &Shape, key: At) -> Result<i64> {
        // SAFETY: the key is an object or null.
        let key = unsafe { key.read::<Ref>() };
        Ok(if key.is_none() { HASH_OF_NONE } else { hash_of_bytes(cx.known_seed(), in_key(cx, key)) })
    }

    #[inline]
    fn are_same(cx: &mut Context, _: &Shape, a: At, b: At) -> Result<bool> {
        // SAFETY: both keys are objects or null.
        let (a, b) = unsafe { (a.read::<Ref>(), b.read::<Ref>()) };
        Ok(a == b || !a.is_none() && !b.is_none() && bytes_equal(in_key(cx, a), in_key(cx, b)))
    }
}

#[inline(always)]
fn bytes_equal(a: &[u8], b: &[u8]) -> bool {
    let len = a.len();
    if len != b.len() {
        return false;
    }
    if len <= 8 {
        if len >= 4 {
            return a[..4] == b[..4] && a[len - 4..] == b[len - 4..];
        }
        if len > 0 {
            return a[0] == b[0] && a[len >> 1] == b[len >> 1] && a[len - 1] == b[len - 1];
        }
        return true;
    }
    a == b
}

fn in_key<'k>(cx: &mut Context, key: Ref) -> &'k [u8] {
    bytes::in_object(cx, key).expect("all keys are bytes").0
}

impl Keys for Any {
    type Own = Any;

    const CAN_ASK: bool = true;

    fn hash(cx: &mut Context, shape: &Shape, key: At) -> Result<i64> {
        if shape.key() != Type::Int {
            if are_small(cx, key)
                && let Some(hash) = keys::hash(cx, key_at(shape, key))
            {
                return Ok(hash);
            }
            return hash_key(cx, shape, key_at(shape, key));
        }
        if are_small(cx, key) {
            return Ints::hash(cx, shape, key);
        }
        // SAFETY: the key is an int.
        Ok(hash_whole(shape, unsafe { key.whole() }))
    }

    fn are_same(cx: &mut Context, shape: &Shape, a: At, b: At) -> Result<bool> {
        if shape.key() == Type::Int && are_small(cx, b) {
            return Ints::are_same(cx, shape, a, b);
        }
        if are_small(cx, a)
            && are_small(cx, b)
            && let Some(are_same) = keys::are_same(cx, key_at(shape, a), key_at(shape, b))
        {
            return Ok(are_same);
        }
        Ok(compare_long(cx, key_at(shape, a), key_at(shape, b), Wanted::Equality)? == Some(Ordering::Equal))
    }
}

fn key_at<'k>(shape: &Shape, key: At<'k>) -> Place<'k> {
    // SAFETY: the callers only pass keys of this shape.
    unsafe { Place::new(shape.key(), key) }
}

/// Whether there is no large number in the key, nor in any table.
fn are_small(cx: &mut Context, key: At) -> bool {
    cx.large == 0 && !key.has_large()
}

/// A key of another type than those in the table. Its address leads to a [`Place`].
struct Foreign;

impl Keys for Foreign {
    type Own = Any;

    const CAN_ASK: bool = true;

    fn hash(cx: &mut Context, shape: &Shape, key: At) -> Result<i64> {
        // SAFETY: this is such a key.
        let place = unsafe { key.read::<Place>() };
        if shape.key() != Type::Int || shape.is_exact() || cx.has_hooks() && hooks::has_hash(cx, place) {
            return hash_key(cx, shape, place);
        }
        // A table of ints without CPython's order has hashes of its own.
        let plain = if cx.has_hooks() { hooks::plain(cx, place) } else { None };
        let hash = match plain.as_ref().map_or(place, Plain::place).value(cx) {
            Some(Value::Int(whole)) => hash_whole(shape, whole),
            Some(Value::Bool(value)) => value.into(),
            // A float that isn't whole can get any hash, because no key is equal to it.
            Some(Value::Float(value)) => hash_of_equal(cx, shape, value),
            _ => 0,
        };
        plain.into_iter().for_each(|plain| plain.drop(cx));
        Ok(hash)
    }

    fn are_same(cx: &mut Context, shape: &Shape, a: At, b: At) -> Result<bool> {
        // SAFETY: the second one is such a key.
        let other = unsafe { b.read::<Place>() };
        Ok(compare(cx, key_at(shape, a), other, Wanted::Equality)? == Some(Ordering::Equal))
    }
}

/// The hash of an int, for a table with only ints.
fn hash_whole(shape: &Shape, key: Whole) -> i64 {
    // Only CPython's order needs CPython's hash.
    key.hash(|number| if shape.is_exact() { hash_int(number) } else { number })
}

/// The hash of the int that is equal to a float, if there is one.
fn hash_of_equal(cx: &mut Context, shape: &Shape, key: f64) -> i64 {
    if key.abs() < i64::MAX as f64 || !key.is_finite() {
        return key as i64;
    }
    let whole = word::truncate(cx, key);
    let hash = hash_whole(shape, Whole::Large(whole));
    word::drop(cx, whole);
    hash
}

fn hash_key(cx: &mut Context, shape: &Shape, key: Place) -> Result<i64> {
    hash_any(cx, key).map_err(|failure| {
        let as_key = if shape.is_dict() { Failure::NotAKey } else { Failure::NotAnElement };
        errors::no_key(cx, failure, as_key, key)
    })
}

fn hash_any(cx: &mut Context, key: Place) -> Result<i64> {
    if cx.has_hooks() {
        if let Some(hash) = hooks::hash(cx, key) {
            return hash;
        }
        if let Some(plain) = hooks::plain(cx, key) {
            let hash = hash_any(cx, plain.place());
            plain.drop(cx);
            return hash;
        }
    }
    let mut parts = match key.value(cx) {
        None => return Ok(HASH_OF_NONE),
        Some(Value::Bool(value)) => return Ok(value.into()),
        Some(Value::Int(value)) => return Ok(value.hash(hash_int)),
        Some(Value::Float(value)) => return hash_float(value),
        Some(Value::Text(text)) => return Ok(hash_text(cx.seed(), text)),
        Some(Value::Fields(fields)) => Parts::inside(cx, fields),
        Some(Value::Object(object)) => {
            if let Some((all, _)) = bytes::in_object(cx, object) {
                return Ok(hash_of_bytes(cx.seed(), all));
            }
            let layout = &cx.shapes()[object.shape_number()].layout;
            match layout {
                Layout::Class { equality: Equality::Identity, .. } => return Ok(keys::hash_of_place(object)),
                Layout::Class { equality: Equality::Method(_), .. } => return Ok(keys::hash_of_function(cx, object)),
                _ => {}
            }
            Parts::of(cx, object)
        }
    };
    let mut hash = TupleHash::default();
    while let Some(part) = parts.next(cx) {
        hash.add(match part.plain_int() {
            Some(value) => hash_int(value),
            None => hash_any(cx, part)?,
        });
    }
    Ok(hash.finish())
}

#[inline]
pub fn hash_of_bytes(seed: u64, all: &[u8]) -> i64 {
    let start = if let Some(&word) = all.first_chunk() {
        u64::from_le_bytes(word)
    } else if let (Some(&first), Some(&last)) = (all.first_chunk(), all.last_chunk()) {
        // The two words overlap, so the common bytes are in the same places.
        u64::from(u32::from_le_bytes(first)) | (u64::from(u32::from_le_bytes(last)) << ((all.len() - 4) * 8))
    } else {
        all.iter().rev().fold(0, |start, &byte| start << 8 | u64::from(byte))
    };
    hash_bytes(seed, start, all)
}

pub fn hash_of_int(_: &mut Context, number: i64) -> i64 {
    hash_int(number)
}

pub fn hash_of_word(_: &mut Context, number: Word) -> i64 {
    word::hash(number, hash_int)
}

/// What `hash` returns for the result of a `__hash__`.
pub fn hash_given(_: &mut Context, number: i64) -> i64 {
    finished(number)
}

pub fn hash_given_word(_: &mut Context, number: Word) -> i64 {
    word::hash(number, finished)
}

pub fn hash_of_float(cx: &mut Context, number: f64) -> i64 {
    let result = hash_float(number);
    answer(cx, result)
}

pub fn hash_of_object(cx: &mut Context, object: Ref) -> i64 {
    let result = hash_any(cx, Place::object(&object));
    answer(cx, result)
}

pub fn place_of(_: &mut Context, object: Ref) -> i64 {
    object.address() as i64
}

pub fn hash_part(_: &mut Context, all: i64, part: i64) -> i64 {
    let mut hash = TupleHash(all as u64, 0);
    hash.add(part);
    hash.0 as i64
}

pub fn hash_end(_: &mut Context, all: i64, count: i64) -> i64 {
    TupleHash(all as u64, count as u64).finish()
}

/// How Python combines the hashes of the parts of a tuple.
pub struct TupleHash(u64, u64);

const PRIMES: [u64; 3] = [11_400_714_785_074_694_791, 14_029_467_366_897_019_727, HASH_START as u64];

impl Default for TupleHash {
    fn default() -> TupleHash {
        TupleHash(PRIMES[2], 0)
    }
}

impl TupleHash {
    #[inline(always)]
    pub fn add(&mut self, part: i64) {
        let all = self.0.wrapping_add((part as u64).wrapping_mul(PRIMES[1]));
        *self = TupleHash(all.rotate_left(31).wrapping_mul(PRIMES[0]), self.1 + 1);
    }

    #[inline(always)]
    pub fn finish(self) -> i64 {
        let all = self.0.wrapping_add(self.1 ^ PRIMES[2] ^ 3_527_539);
        if all == u64::MAX { 1_546_275_796 } else { all as i64 }
    }
}

/// Python computes the hashes of numbers modulo this prime.
const PRIME: u64 = (1 << 61) - 1;

/// CPython uses -1 to report an error, so no hash is -1.
fn finished(hash: i64) -> i64 {
    if hash == -1 { -2 } else { hash }
}

#[inline]
pub fn hash_int(number: i64) -> i64 {
    if (0..PRIME as i64).contains(&number) {
        return number;
    }
    let rest = (number.unsigned_abs() % PRIME) as i64;
    finished(if number < 0 { -rest } else { rest })
}

/// The same for a set, where most ints are their own hash. The rest is apart, because the compiler
/// would calculate it each time otherwise, and for all other tables too.
#[inline(always)]
fn hash_in_set(number: i64) -> i64 {
    #[cold]
    #[inline(never)]
    fn other(number: i64) -> i64 {
        hash_int(number)
    }
    if (0..PRIME as i64).contains(&number) { number } else { other(number) }
}

pub fn hash_float(number: f64) -> Result<i64> {
    if number.is_nan() {
        return Err(Failure::NanAsKey);
    }
    if number.is_infinite() {
        return Ok(if number > 0.0 { 314_159 } else { -314_159 });
    }
    let bits = number.to_bits();
    let (power, digits) = ((bits >> 52 & 0x7FF) as i64, bits & ((1 << 52) - 1));
    let (digits, power) = if power == 0 { (digits, 1) } else { (digits | 1 << 52, power) };
    // 2**61 is 1 modulo the prime, so multiplying by a power of two rotates the digits.
    let places = (power - 1075).rem_euclid(61) as u32;
    let hash = ((digits << places & PRIME) | digits >> (61 - places)) as i64;
    let hash = if hash as u64 == PRIME { 0 } else { hash };
    Ok(finished(if number < 0.0 { -hash } else { hash }))
}

/// Multiplies two numbers and mixes both halves of the result.
#[inline(always)]
fn fold(a: u64, b: u64) -> u64 {
    let both = a as u128 * b as u128;
    both as u64 ^ (both >> 64) as u64
}

const FACTORS: [u64; 2] = [0x9E37_79B9_7F4A_7C15, 0xD6E8_FEB8_6659_FD93];

/// Without the seed, it isn't possible to find texts with the same hash. The last step is the one
/// that the table applies to every hash.
#[inline]
pub fn hash_text(seed: u64, text: Text) -> i64 {
    hash_bytes(seed, text.word(), text.str().as_bytes())
}

/// The same for bytes. `start` has the first eight, with zeros for missing ones.
#[inline]
fn hash_bytes(seed: u64, start: u64, bytes: &[u8]) -> i64 {
    let (size, mut a, mut b) = (bytes.len(), start, seed);
    if size > 8 {
        let word = |bytes: &[u8]| u64::from_le_bytes(*bytes.first_chunk().unwrap_or(&[0; 8]));
        let mut rest = bytes;
        while let Some((block, after)) = rest.split_first_chunk::<16>()
            && !after.is_empty()
        {
            b = fold(word(block) ^ FACTORS[0], word(&block[8..]) ^ b);
            rest = after;
        }
        // The rest is read from both ends, which can overlap.
        let last = word(&bytes[size - 8..]);
        (a, b) = (if rest.len() > 8 { word(rest) } else { last }, last ^ b);
    }
    (fold(a ^ FACTORS[0], b) ^ size as u64) as i64
}

/// Whether this has CPython's order. For some keys, that is known at compile time.
#[inline(always)]
fn is_exact<K: Keys>(shape: &Shape) -> bool {
    K::CAN_BE_EXACT && shape.is_exact()
}

/// The hash that the table uses.
#[inline(always)]
fn hash_of<K: Keys>(cx: &mut Context, shape: &Shape, key: At) -> Result<u64> {
    let hash = K::hash(cx, shape, key)? as u64;
    debug_assert!(K::is_mixed(shape) == (shape.key() == Type::Text), "this has other keys");
    let is_ready = K::is_mixed(shape) || is_exact::<K>(shape);
    Ok(if is_ready { hash } else { fold(hash ^ cx.known_seed(), FACTORS[0]) })
}

/// The places where a key can be, one after the other.
struct Search {
    at: usize,
    /// Where the current row started, and how many places are left in it.
    row: usize,
    left: usize,
    rest: u64,
    mask: usize,
    is_exact: bool,
}

impl Search {
    #[inline(always)]
    fn new(hash: u64, size: usize, is_exact: bool) -> Search {
        let mask = size - 1;
        let at = hash as usize & if is_exact { mask } else { mask & !(GROUP - 1) };
        Search { at, row: at, left: Search::in_row(at, mask), rest: hash, mask, is_exact }
    }

    #[inline(always)]
    fn in_row(at: usize, mask: usize) -> usize {
        if at + IN_A_ROW <= mask { IN_A_ROW } else { 0 }
    }

    #[inline(always)]
    fn next(&mut self) {
        if !self.is_exact {
            self.at = (self.at + 1) & self.mask;
        } else if self.left > 0 {
            (self.at, self.left) = (self.at + 1, self.left - 1);
        } else {
            self.rest >>= SHIFT;
            self.row = (5 * self.row + 1).wrapping_add(self.rest as usize) & self.mask;
            (self.at, self.left) = (self.row, Search::in_row(self.row, self.mask));
        }
    }
}

/// A bitmask of the slots in a group for which `test` holds.
#[inline(always)]
fn group_mask(group: [u32; GROUP], mut test: impl FnMut(u32) -> bool) -> u32 {
    let mut all = 0;
    for (i, &slot) in group.iter().enumerate() {
        all |= u32::from(test(slot)) << i;
    }
    all
}

/// Where a key is.
struct Found {
    /// The index in the table.
    at: usize,
    /// The index of the entry.
    place: usize,
}

impl Map {
    fn table<'t>(&self) -> &'t mut [u32] {
        match self.size {
            0 => &mut [],
            // SAFETY: this is the size of the table, and only this module uses it.
            size => unsafe { core::slice::from_raw_parts_mut(self.table, size as usize) },
        }
    }

    fn at(&self, shape: &Shape, place: usize) -> *mut u8 {
        self.list.items().wrapping_add(place * shape.size)
    }

    /// The memory of all entries, including the unused part.
    fn memory(&mut self, shape: &Shape) -> &mut [MaybeUninit<u8>] {
        match self.list.room() {
            0 => &mut [],
            // SAFETY: this is the size of the memory, and nothing else accesses it.
            room => unsafe { core::slice::from_raw_parts_mut(self.list.items().cast(), room * shape.size) },
        }
    }

    /// All entries. Those that were removed are all zeros.
    fn entries<'i>(&'i self, shape: &'i Shape) -> Items<'i> {
        // SAFETY: the callers only pass the map's own shape.
        unsafe { Items::of(shape, &self.list, self.object()) }
    }

    /// The object of this map. Both start at the same address.
    fn object(&self) -> Ref {
        // SAFETY: every map is a part of an object.
        unsafe { Ref::at(&raw const *self as usize) }
    }

    /// The key of an entry, or the whole entry.
    fn key(&self, shape: &Shape, place: usize) -> At<'_> {
        At::inside(self.object(), self.at(shape, place))
    }

    pub fn has_gaps(&self) -> bool {
        self.used != self.list.length()
    }

    /// The indexes of the entries, in the order of the table.
    fn places(&self) -> impl Iterator<Item = usize> + use<> {
        let table = self.table();
        table.iter().filter(|slot| **slot >= TAKEN).map(|slot| place_in(*slot, table.len()))
    }

    /// The same in the order of a loop in Python.
    fn in_order(&self, shape: &Shape) -> Vec<usize> {
        if !shape.is_exact() && !self.has_gaps() {
            return (0..self.used).collect();
        }
        let mut places: Vec<usize> = self.places().collect();
        if !shape.is_exact() {
            places.sort_unstable();
        }
        places
    }

    /// Finds a key, or else the free place in the table that it could get.
    #[inline(always)]
    fn find<K: Keys, const INSERT: bool>(
        &self,
        cx: &mut Context,
        shape: &Shape,
        key: At,
        hash: u64,
    ) -> Result<core::result::Result<Found, usize>> {
        let table = self.table();
        if table.is_empty() {
            return Ok(Err(0));
        }
        let is_exact = is_exact::<K>(shape);
        let (mut search, tag) = (Search::new(hash, table.len(), is_exact), tag(hash, table.len()));
        if !is_exact {
            return self.find_in_groups::<K, INSERT>(cx, shape, key, search.at, tag);
        }
        // CPython takes the last place on the way whose key is gone.
        let mut gone = None;
        loop {
            let (at, slot) = (search.at, table[search.at]);
            if slot == 0 {
                return Ok(Err(gone.unwrap_or(at)));
            }
            if slot == GONE {
                if INSERT {
                    gone = Some(at);
                }
            } else if (slot ^ tag) as usize >= table.len() {
                // This is another key.
            } else {
                let place = place_in(slot, table.len());
                if K::are_same(cx, shape, self.key(shape, place), key)? {
                    return Ok(Ok(Found { at, place }));
                }
            }
            search.next();
        }
    }

    /// The same for a table without CPython's order.
    #[inline(always)]
    fn find_in_groups<K: Keys, const INSERT: bool>(
        &self,
        cx: &mut Context,
        shape: &Shape,
        key: At,
        mut at: usize,
        tag: u32,
    ) -> Result<core::result::Result<Found, usize>> {
        let table = self.table();
        let mut gone = None;
        loop {
            // SAFETY: the size of a table is a multiple of a group, and `at` is below it.
            let group = unsafe { *table.as_ptr().add(at).cast::<[u32; GROUP]>() };
            let mut same = group_mask(group, |slot| ((slot ^ tag) as usize) < table.len());
            while same != 0 {
                let lane = same.trailing_zeros() as usize;
                let place = place_in(group[lane], table.len());
                if K::are_same(cx, shape, self.key(shape, place), key)? {
                    return Ok(Ok(Found { at: at + lane, place }));
                }
                same &= same - 1;
            }
            if INSERT && self.gone > 0 && gone.is_none() {
                let found = group_mask(group, |slot| slot == GONE);
                gone = (found != 0).then(|| at + found.trailing_zeros() as usize);
            }
            let free = group_mask(group, |slot| slot == 0);
            if free != 0 {
                return Ok(Err(gone.unwrap_or(at + free.trailing_zeros() as usize)));
            }
            at = (at + GROUP) & (table.len() - 1);
        }
    }

    /// The place of an entry in the table. A gap has none.
    fn slot_of(&self, shape: &Shape, place: usize, hash: u64) -> Option<usize> {
        let table = self.table();
        let mut search = Search::new(hash, table.len(), shape.is_exact());
        while table[search.at] != 0 {
            if table[search.at] >= TAKEN && place_in(table[search.at], table.len()) == place {
                return Some(search.at);
            }
            search.next();
        }
        None
    }

    /// The free place for a key that is known to be new.
    fn free_slot(&self, hash: u64, is_exact: bool) -> usize {
        if self.size == 0 {
            return 0;
        }
        let mut search = Search::new(hash, self.size as usize, is_exact);
        while self.table()[search.at] != 0 {
            search.next();
        }
        search.at
    }

    /// Makes a new table with at least `least` places. With CPython's order, it has more.
    #[cold]
    fn rebuild<K: Keys>(&mut self, cx: &mut Context, shape: &Shape, least: usize) -> Result<()> {
        let is_exact = shape.is_exact();
        let mut size = SMALLEST;
        while size < least + is_exact as usize {
            size *= 2;
        }
        if size > LARGEST {
            return Err(Failure::OutOfMemory);
        }
        // A method of the program can fail, so it is called before anything changes.
        let known: Option<Result<Vec<u64>>> = (K::CAN_ASK && cx.has_hooks()).then(|| {
            let mut places: Vec<usize> = self.places().collect();
            if !is_exact {
                places.sort_unstable();
            }
            places.into_iter().map(|place| hash_of::<K>(cx, shape, self.key(shape, place))).collect()
        });
        let known = known.transpose()?;
        self.close_gaps(shape);
        let new = cx.heap.try_get(4 * size).ok_or(Failure::OutOfMemory)?.cast::<u32>();
        // SAFETY: the memory is new, and large enough.
        let table = unsafe {
            new.write_bytes(0, size);
            core::slice::from_raw_parts_mut(new, size)
        };
        // Keys with the same hash must stay in their order.
        let mut in_table = self.places();
        for index in 0..self.used {
            let place = if is_exact { in_table.next().expect("a set has no gaps") } else { index };
            let hash = match &known {
                Some(known) => known[index],
                None => hash_of::<K>(cx, shape, self.key(shape, place))?,
            };
            let mut search = Search::new(hash, size, is_exact);
            while table[search.at] != 0 {
                search.next();
            }
            table[search.at] = slot_for(hash, place, size);
        }
        self.give_table_back(cx);
        (self.table, self.size, self.gone) = (new, size as u32, 0);
        Ok(())
    }

    /// Moves the entries of a dictionary together. The table still has their old indexes.
    fn close_gaps(&mut self, shape: &Shape) {
        if !self.has_gaps() {
            return;
        }
        let mut is_there = vec![false; self.list.length()];
        self.places().for_each(|place| is_there[place] = true);
        for (next, place) in (0..is_there.len()).filter(|&place| is_there[place]).enumerate() {
            self.memory(shape).copy_within(place * shape.size..(place + 1) * shape.size, next * shape.size);
        }
        self.list.shorten(self.used);
    }

    /// How many entries fit before a larger table is needed.
    fn limit(&self) -> usize {
        self.size as usize * 2 / 3
    }

    /// Makes room for this many entries, and in a dictionary for one more, which is where the
    /// contents of a removed entry go.
    #[cold]
    fn reserve(&mut self, cx: &mut Context, shape: &Shape, all: usize) -> Result<()> {
        // SAFETY: the callers only pass the map's own shape.
        let is_done = unsafe { self.list.reserve_entries(cx, shape.size, all + shape.is_dict() as usize) };
        if is_done { Ok(()) } else { Err(Failure::OutOfMemory) }
    }

    fn give_table_back(&mut self, cx: &mut Context) {
        if self.size > 0 {
            // SAFETY: this is how much memory the table has, and it isn't used any more.
            unsafe { cx.heap.give_back(self.table.cast(), 4 * self.size as usize) };
        }
        (self.table, self.size, self.gone) = (null_mut(), 0, 0);
    }

    /// Gives back all memory, without dropping the entries.
    ///
    /// # Safety
    /// `size` must be the size of an entry.
    pub unsafe fn give_items_back(&mut self, cx: &mut Context, size: usize) {
        // SAFETY: the caller promises this.
        unsafe { self.list.give_items_back(cx, size) };
        self.give_table_back(cx);
        (self.used, self.finger, self.is_sorted) = (0, 0, true);
        self.version += 1;
    }
}

/// The bits of a hash that fit next to an index in a table of this size.
#[inline(always)]
fn tag(hash: u64, size: usize) -> u32 {
    (hash.wrapping_mul(FACTORS[0]) >> 32) as u32 & !(size as u32 - 1) | THERE
}

#[inline(always)]
fn place_in(slot: u32, size: usize) -> usize {
    (slot as usize & (size - 1)).wrapping_sub(TAKEN as usize)
}

fn slot_for(hash: u64, place: usize, size: usize) -> u32 {
    tag(hash, size) | (place as u32 + TAKEN)
}

/// Adds a key that isn't there yet, and returns the index of its entry.
fn add<K: Keys>(cx: &mut Context, shape: &Shape, map: &mut Map, key: At, hash: u64, at: usize) -> Result<usize> {
    let is_exact = shape.is_exact();
    let mut at = at;
    let is_full = map.size == 0 || !is_exact && map.list.length().max(map.used + map.gone as usize) >= map.limit();
    if is_full {
        map.rebuild::<K>(cx, shape, if is_exact { 0 } else { 3 * map.used })?;
        at = map.free_slot(hash, is_exact);
    }
    let (place, size, of_key) = (map.list.length(), shape.size, shape.size_of_key());
    if place + shape.is_dict() as usize >= map.list.room() {
        let all = if is_exact { 2 * place } else { map.limit() };
        map.reserve(cx, shape, all.max(4))?;
    }
    if K::is_mixed(shape) {
        map.marks |= mark(key);
    } else if (K::INT || shape.key() == Type::Int) && map.marks != u64::MAX {
        map.marks |= int_mark(hash);
    }
    let entry = map.at(shape, place);
    let is_small = K::ARE_SMALL || K::is_mixed(shape) || are_small(cx, key);
    let adopted = if is_small { None } else { adopted_key(cx, shape, map.key(shape, place).object(), key) };
    let key = adopted.as_ref().map_or(key.address(), |adopted| adopted.as_ptr());
    // SAFETY: there is room for one more entry, and the key has this size.
    unsafe {
        entry.copy_from_nonoverlapping(key, of_key);
        entry.add(of_key).write_bytes(0, size - of_key);
        for link in shape.item_links().filter(|&link| link < of_key) {
            entry.add(link).cast::<Ref>().read().keep();
        }
        map.list.set_length(place + 1);
    }
    let reuses = map.table()[at] == GONE;
    map.gone -= reuses as u32;
    map.table()[at] = slot_for(hash, place, map.size as usize);
    (map.used, map.version, map.is_sorted) = (map.used + 1, map.version + 1, false);
    if is_exact && !reuses && 5 * (map.used + map.gone as usize) >= 3 * (map.size as usize - 1) {
        map.rebuild::<K>(cx, shape, larger(map.used))?;
    }
    Ok(place)
}

/// See [`large::adopted`].
#[cold]
fn adopted_key(cx: &mut Context, shape: &Shape, to: Ref, key: At) -> Option<Vec<u8>> {
    let size = shape.size_of_key();
    // SAFETY: a key has this size.
    unsafe { large::adopted(cx, to, key.bytes(size), (ints_below(shape, size), size)) }
}

/// The same for the value of an entry.
#[cold]
fn adopted_value(cx: &mut Context, shape: &Shape, to: Ref, entry: At) -> Option<Vec<u8>> {
    let of_key = shape.size_of_key();
    let ints = shape.ints()[ints_below(shape, of_key).len()..].iter().map(|at| at - of_key);
    let (ints, size) = (ints.collect::<Vec<_>>(), shape.size - of_key);
    // SAFETY: this is the rest of the entry.
    unsafe { large::adopted(cx, to, entry.wrapping_add(of_key).bytes(size), (&ints, size)) }
}

/// The offsets of the ints in the first part of an entry.
fn ints_below(shape: &Shape, end: usize) -> &[usize] {
    let count = shape.ints().iter().take_while(|&&at| at < end).count();
    &shape.ints()[..count]
}

/// The number of places that CPython wants in the table of a set with this many keys.
fn larger(used: usize) -> usize {
    if used > 50_000 { 2 * used } else { 4 * used }
}

/// The index of the entry with a key, which is added if it isn't there.
fn place<K: Keys>(cx: &mut Context, object: Ref, key: At) -> Result<usize> {
    let (shape, map) = open(cx, object);
    let hash = hash_of::<K>(cx, shape, key)?;
    match map.find::<K, true>(cx, shape, key, hash)? {
        Ok(found) => Ok(found.place),
        Err(at) => add::<K>(cx, shape, map, key, hash, at),
    }
}

fn find<K: Keys>(cx: &mut Context, object: Ref, key: At) -> Result<Option<usize>> {
    let (shape, map) = open(cx, object);
    if map.used == 0 {
        return Ok(None);
    }
    if K::is_missing(map, key) {
        if cfg!(debug_assertions) {
            let hash = hash_of::<K>(cx, shape, key)?;
            assert!(map.find::<K, false>(cx, shape, key, hash)?.is_err(), "the marks are wrong");
        }
        return Ok(None);
    }
    let hash = hash_of::<K>(cx, shape, key)?;
    if K::INT && map.marks != u64::MAX && int_mark(hash) & map.marks == 0 {
        debug_assert!(map.find::<K, false>(cx, shape, key, hash)?.is_err(), "the marks are wrong");
        return Ok(None);
    }
    Ok(map.find::<K, false>(cx, shape, key, hash)?.ok().map(|found| found.place))
}

/// The same for a key that the program looks for. Python asks for its hash even if there is nothing
/// in the table.
fn seek<K: Keys>(cx: &mut Context, object: Ref, key: At) -> Result<Option<usize>> {
    if K::CAN_ASK && cx.has_hooks() {
        let (shape, map) = open(cx, object);
        if map.used == 0 {
            hash_of::<K>(cx, shape, key)?;
        }
    }
    find::<K>(cx, object, key)
}

/// Removes the entry with a key, and returns the index where its contents still are.
fn take<K: Keys>(cx: &mut Context, object: Ref, key: At) -> Result<Option<usize>> {
    let (shape, map) = open(cx, object);
    let hash = hash_of::<K>(cx, shape, key)?;
    let Ok(found) = map.find::<K, false>(cx, shape, key, hash)? else { return Ok(None) };
    take_out::<K::Own>(cx, shape, map, found).map(Some)
}

fn take_out<K: Keys>(cx: &mut Context, shape: &Shape, map: &mut Map, Found { at, place }: Found) -> Result<usize> {
    let (table, last) = (map.table(), map.list.length() - 1);
    // In a set, the last entry takes its place. A method can fail, so this comes first.
    let moves = place != last && !shape.is_dict();
    let hash_of_last = if moves { hash_of::<K>(cx, shape, map.key(shape, last))? } else { 0 };
    (map.used, map.version) = (map.used - 1, map.version + 1);
    // If the next place is free, no search has to go past this one.
    if !shape.is_exact() && table[(at + 1) & (table.len() - 1)] == 0 {
        table[at] = 0;
    } else {
        (table[at], map.gone, map.is_sorted) = (GONE, map.gone + 1, false);
    }
    if place == last {
        map.list.shorten(last);
    } else if shape.is_dict() {
        // The order stays, so this leaves a gap. There is always room for one more entry.
        let (size, memory) = (shape.size, map.memory(shape));
        memory.copy_within(place * size..(place + 1) * size, (last + 1) * size);
        memory[place * size..][..size].fill(MaybeUninit::new(0));
        return Ok(last + 1);
    } else {
        if let Some(at) = map.slot_of(shape, last, hash_of_last) {
            table[at] = slot_for(hash_of_last, place, table.len());
        }
        let (others, moved) = map.memory(shape).split_at_mut(last * shape.size);
        others[place * shape.size..][..shape.size].swap_with_slice(&mut moved[..shape.size]);
        map.list.shorten(last);
        return Ok(last);
    }
    Ok(place)
}

/// The result of a routine, or a default value if it failed.
fn answer<T: Default>(cx: &mut Context, result: Result<T>) -> T {
    result.unwrap_or_else(|failure| {
        cx.fail::<()>(failure);
        T::default()
    })
}

fn place_or_none(cx: &mut Context, result: Result<Option<usize>>) -> i64 {
    answer(cx, result.map(|place| place.map_or(-1, |place| place as i64)))
}

fn place_there(cx: &mut Context, result: Result<usize>) -> i64 {
    answer(cx, result) as i64
}

/// The address of a key that was passed as a value.
fn at<'k, T>(cx: &mut Context, map: Ref, key: &'k T) -> At<'k> {
    debug_assert!(cx.shapes()[map.shape_number()].size_of_key() <= size_of::<T>(), "this has other keys");
    At::plain(key)
}

/// The address of a key that was passed as an object, which is either the key itself or contains
/// it.
fn inside<'k>(cx: &mut Context, map: Ref, key: &'k Ref) -> At<'k> {
    let ty = cx.shapes()[map.shape_number()].key();
    if let Type::Value(_) = ty { At::fields(*key) } else { at(cx, map, key) }
}

/// A routine that searches for a key. While objects have large numbers, some kinds of keys need
/// another search. It isn't inlined, because it is rare.
macro_rules! for_key {
    ($name:ident $what:ident $answer:ident $keys:ident $at:ident($($key:ident: $ty:ty),*) $value:expr) => {
        pub fn $name(cx: &mut Context, map: Ref, $($key: $ty),*) -> i64 {
            #[cold]
            fn carefully(cx: &mut Context, map: Ref, $($key: $ty),*) -> i64 {
                let key = $value;
                let key = $at(cx, map, &key);
                let found = $what::<Any>(cx, map, key);
                $answer(cx, found)
            }
            if $keys::ARE_SMALL && cx.large != 0 {
                return carefully(cx, map, $($key),*);
            }
            let key = $value;
            let key = $at(cx, map, &key);
            let found = $what::<$keys>(cx, map, key);
            $answer(cx, found)
        }
    };
}

macro_rules! for_each_kind {
    ($($find:ident $place:ident $take:ident $keys:ident $at:ident $args:tt $value:expr;)*) => {$(
        for_key!($find seek place_or_none $keys $at $args $value);
        for_key!($place place place_there $keys $at $args $value);
        for_key!($take take place_or_none $keys $at $args $value);
    )*};
}

for_each_kind! {
    find_int place_int take_int Ints at(key: i64) key;
    find_raw place_raw take_raw Any at(key: i64) key;
    find_text place_text take_text Texts at(key: Ref) key;
    find_parts place_parts take_parts Tuples at(a: i64, b: i64, c: i64) [a, b, c];
    find_itself place_itself take_itself Places at(key: Ref) key;
    find_bytes place_bytes take_bytes Bytes at(key: Ref) key;
    find_equal place_equal take_equal Any inside(key: Ref) key;
}

fn kind(cx: &mut Context, map: Ref) -> Kind {
    let shape = &cx.shapes()[map.shape_number()];
    *shape.kind.get_or_init(|| keys::kind(cx, shape.key()))
}

pub fn find_object(cx: &mut Context, map: Ref, key: Ref) -> i64 {
    match kind(cx, map) {
        Kind::Itself => find_itself(cx, map, key),
        Kind::Bytes => find_bytes(cx, map, key),
        Kind::Other => find_equal(cx, map, key),
    }
}

pub fn place_object(cx: &mut Context, map: Ref, key: Ref) -> i64 {
    match kind(cx, map) {
        Kind::Itself => place_itself(cx, map, key),
        Kind::Bytes => place_bytes(cx, map, key),
        Kind::Other => place_equal(cx, map, key),
    }
}

pub fn take_object(cx: &mut Context, map: Ref, key: Ref) -> i64 {
    match kind(cx, map) {
        Kind::Itself => take_itself(cx, map, key),
        Kind::Bytes => take_bytes(cx, map, key),
        Kind::Other => take_equal(cx, map, key),
    }
}

/// The same for a key of any other type.
pub fn find_other(cx: &mut Context, map: Ref, key: Ref) -> i64 {
    let key = Place::object(&key);
    let found = seek::<Foreign>(cx, map, At::plain(&key));
    place_or_none(cx, found)
}

pub fn take_other(cx: &mut Context, map: Ref, key: Ref) -> i64 {
    let key = Place::object(&key);
    let found = take::<Foreign>(cx, map, At::plain(&key));
    place_or_none(cx, found)
}

macro_rules! for_words {
    ($($name:ident $what:ident($($key:ident),*) $answer:ident;)*) => {$(
        pub fn $name(cx: &mut Context, map: Ref, $($key: Word),*) -> i64 {
            let key = [$(large::alone($key)),*];
            let found = $what::<Any>(cx, map, At::alone(&key));
            $answer(cx, found)
        }
    )*};
}

// The same for keys that can need more than 64 bits.
for_words! {
    find_word find(key) place_or_none;
    place_word place(key) place_there;
    take_word take(key) place_or_none;
    find_words find(a, b, c) place_or_none;
    place_words place(a, b, c) place_there;
    take_words take(a, b, c) place_or_none;
}

pub fn float_bits(cx: &mut Context, number: f64) -> i64 {
    if number.is_nan() { cx.fail(Failure::NanAsKey) } else { number.to_bits() as i64 }
}

fn new_of(cx: &mut Context, shape: usize) -> Ref {
    // The other functions rely on the seed.
    cx.seed();
    // SAFETY: the object only has the parts that are written below.
    let new = unsafe { make(cx, shape) };
    let map = Map {
        list: new.empty_list(),
        used: 0,
        version: 0,
        table: null_mut(),
        size: 0,
        gone: 0,
        finger: 0,
        is_sorted: true,
        marks: 0,
    };
    // SAFETY: the memory is new, and large enough for this shape.
    unsafe { (new.address() as *mut Map).write(map) };
    new
}

pub fn new(cx: &mut Context, shape: usize, count: i64) -> Ref {
    let new = new_of(cx, shape);
    exports::MapReserve(cx, new, count);
    new
}

pub fn reserve(cx: &mut Context, object: Ref, more: i64) {
    let (shape, map) = open(cx, object);
    let all = map.used + usize::try_from(more).unwrap_or(0).min(LARGEST);
    let result = if more <= 0 {
        Ok(())
    } else if shape.is_exact() {
        make_room(cx, shape, map, all)
    } else if all > map.limit() {
        map.rebuild::<Any>(cx, shape, all.div_ceil(2) * 3)
    } else {
        Ok(())
    };
    answer(cx, result)
}

/// Makes room like CPython before it adds many keys to a set, which then has up to `used`.
fn make_room(cx: &mut Context, shape: &Shape, map: &mut Map, used: usize) -> Result<()> {
    let is_small = 5 * (used + map.gone as usize) >= 3 * (map.size.max(SMALLEST as u32) as usize - 1);
    match map.size {
        _ if is_small => map.rebuild::<Any>(cx, shape, 2 * used),
        0 => map.rebuild::<Any>(cx, shape, 0),
        _ => Ok(()),
    }
}

pub fn tidy(cx: &mut Context, object: Ref) {
    let result = tidied(cx, object);
    answer(cx, result)
}

/// Puts the entries in the order of a loop, without gaps. They stay in the same piece of memory.
/// Compiled code remembers indexes, so this only happens when it asks for it.
fn tidied(cx: &mut Context, object: Ref) -> Result<()> {
    let (shape, map) = open(cx, object);
    if !shape.is_exact() {
        // The order of the entries is always right here.
        if map.has_gaps() && cx.has_hooks() && object.is_open() {
            return Err(Failure::ShownAndChanged);
        }
        return if map.has_gaps() { map.rebuild::<Any>(cx, shape, map.size as usize) } else { Ok(()) };
    }
    if map.is_sorted {
        return Ok(());
    }
    if cx.has_hooks() && object.is_open() {
        return Err(Failure::ShownAndChanged);
    }
    let is_right = map.places().enumerate().all(|(index, place)| index == place);
    if !is_right {
        let (size, mask) = (shape.size, map.size - 1);
        let mut sorted = Vec::new();
        sorted.try_reserve_exact(map.used * size).map_err(|_| Failure::OutOfMemory)?;
        for (next, slot) in map.table().iter_mut().filter(|slot| **slot >= TAKEN).enumerate() {
            let place = place_in(*slot, map.size as usize);
            sorted.extend_from_slice(&map.memory(shape)[place * size..][..size]);
            *slot = *slot & !mask | (next as u32 + TAKEN);
        }
        map.memory(shape)[..sorted.len()].copy_from_slice(&sorted);
    }
    map.is_sorted = true;
    Ok(())
}

pub fn take_any(cx: &mut Context, object: Ref) -> i64 {
    let (shape, map) = open(cx, object);
    if map.used == 0 {
        return cx.fail(if shape.is_dict() { Failure::EmptyDict } else { Failure::EmptySet });
    }
    let result = if shape.is_exact() {
        let table = map.table();
        let mut at = map.finger as usize & (table.len() - 1);
        while table[at] < TAKEN {
            at = (at + 1) & (table.len() - 1);
        }
        map.finger = at as u32 + 1;
        take_out::<Any>(cx, shape, map, Found { at, place: place_in(table[at], table.len()) })
    } else {
        take_last(cx, shape, map)
    };
    answer(cx, result) as i64
}

/// Removes the last entry, and the gaps after it.
fn take_last(cx: &mut Context, shape: &Shape, map: &mut Map) -> Result<usize> {
    loop {
        let place = map.list.length() - 1;
        let hash = hash_of::<Any>(cx, shape, map.key(shape, place))?;
        if let Some(at) = map.slot_of(shape, place, hash) {
            return take_out::<Any>(cx, shape, map, Found { at, place });
        }
        map.list.shorten(place);
    }
}

pub fn clear(cx: &mut Context, object: Ref) {
    let (shape, map) = open(cx, object);
    lose_all(cx, shape, map, 0..map.list.length());
    // SAFETY: this is its shape.
    unsafe { map.give_items_back(cx, shape.size) };
    map.marks = 0;
    if object.has_large() {
        large::forget(cx, object);
    }
    empty(cx);
}

/// Takes an owner from the objects in some entries. The caller has to call [`empty`] after that,
/// which starts with what was lost last. That has to be the first key.
fn lose_all(cx: &mut Context, shape: &Shape, map: &Map, places: core::ops::Range<usize>) {
    for place in places.rev() {
        let links = |of_value| shape.item_links().filter(move |&link| (link >= shape.size_of_key()) == of_value);
        for link in links(true).chain(links(false)) {
            // SAFETY: the shape says that there is the address of an object, or null.
            let object = unsafe { map.at(shape, place).add(link).cast::<Ref>().read() };
            if !object.is_none() {
                lose(cx, object);
            }
        }
    }
}

/// A dictionary or a set with the same entries.
pub fn copy(cx: &mut Context, object: Ref) -> Ref {
    let new = new_of(cx, object.shape_number());
    let result = merged(cx, new, object);
    answer(cx, result);
    new
}

/// The number of entries in a dictionary or a set.
pub fn length(cx: &mut Context, object: Ref) -> usize {
    open(cx, object).1.used
}

/// The place for the value of an entry, after dropping the old value.
pub fn blank_value(cx: &mut Context, dict: Ref, place: usize) -> NewPlace {
    let (shape, map) = open(cx, dict);
    let Layout::Dict(_, value) = shape.layout else { unreachable!("sets have no values") };
    let (entry, of_key) = (map.at(shape, place), shape.size_of_key());
    // SAFETY: the shape says where the objects in an entry are.
    unsafe {
        for link in shape.item_links().filter(|&link| link >= of_key) {
            objects::drop(cx, entry.add(link).cast::<Ref>().replace(Ref::NONE));
        }
        entry.add(of_key).write_bytes(0, shape.size - of_key);
        NewPlace::new(value, entry.add(of_key), dict)
    }
}

/// A map with a place for a key that isn't finished yet. There is nothing else in it.
pub fn blank_key(cx: &mut Context, shape: usize) -> (Ref, NewPlace) {
    let apart = new_of(cx, shape);
    let (shape, map) = open(cx, apart);
    // SAFETY: there is room for two entries, although only one is needed, and none is in use.
    unsafe {
        if !map.list.reserve_entries(cx, shape.size, 2) {
            cx.fail::<()>(Failure::OutOfMemory);
        }
        let at = map.at(shape, 0);
        at.write_bytes(0, shape.size);
        (apart, NewPlace::new(shape.key(), at, apart))
    }
}

/// Moves the key from [`blank_key`] into a map, and frees its own map.
pub fn place_made(cx: &mut Context, object: Ref, apart: Ref) -> Result<usize> {
    let (shape, map) = open(cx, apart);
    let at = map.at(shape, 0);
    let place = place::<Any>(cx, object, At::inside(apart, at));
    let of_key = shape.size_of_key();
    for link in shape.item_links().filter(|&link| link < of_key) {
        // SAFETY: the shape says where the objects in an entry are, and nobody else has these.
        objects::drop(cx, unsafe { at.add(link).cast::<Ref>().replace(Ref::NONE) });
    }
    objects::drop(cx, apart);
    place
}

/// The set that Python makes when it adds the keys of this one one by one.
pub fn again(cx: &mut Context, set: Ref) -> Ref {
    let new = new_of(cx, set.shape_number());
    let result = each(cx, set, |cx, key| place::<Any>(cx, new, key).map(|_| ()));
    answer(cx, result);
    new
}

pub fn merge(cx: &mut Context, object: Ref, more: Ref) {
    let result = merged(cx, object, more);
    answer(cx, result);
    empty_in_order(cx);
}

/// Adds all entries of `more` to `object`. The caller has to call [`empty`] after that.
fn merged(cx: &mut Context, object: Ref, more: Ref) -> Result<()> {
    let ((shape, map), (_, other)) = (open(cx, object), open(cx, more));
    if object == more || other.used == 0 {
        return Ok(());
    }
    let is_exact = shape.is_exact();
    if is_exact {
        make_room(cx, shape, map, map.used + other.used)?;
    } else {
        exports::MapReserve(cx, object, if map.used == 0 { other.used as i64 } else { 0 });
    }
    if map.used == 0
        && map.gone == 0
        && other.gone == 0
        && map.size == other.size
        && !map.has_gaps()
        && !other.has_gaps()
    {
        return copy_table(cx, shape, map, other);
    }
    // Like Python, this doesn't compare the keys if all of them must be new.
    let are_new = map.used == 0 && (is_exact && map.gone == 0 || 3 * other.used >= 2 * other.list.length());
    let places = other.in_order(shape);
    for from in places {
        let key = other.key(shape, from);
        let to = if are_new {
            let map = open(cx, object).1;
            let hash = hash_of::<Any>(cx, shape, key)?;
            let at = map.free_slot(hash, shape.is_exact());
            add::<Any>(cx, shape, map, key, hash, at)?
        } else {
            place::<Any>(cx, object, key)?
        };
        let map = open(cx, object).1;
        let (from, to, of_key) = (other.at(shape, from), map.at(shape, to), shape.size_of_key());
        for link in shape.item_links().rev().filter(|&link| link >= of_key) {
            // SAFETY: both are entries of this shape.
            unsafe {
                from.add(link).cast::<Ref>().read().keep();
                let old = to.add(link).cast::<Ref>().read();
                if !old.is_none() {
                    lose(cx, old);
                }
            }
        }
        let adopted = if cx.large == 0 { None } else { adopted_value(cx, shape, object, At::inside(more, from)) };
        let value = adopted.as_ref().map_or(from.wrapping_add(of_key).cast_const(), |adopted| adopted.as_ptr());
        // SAFETY: both have a value of this size, and the old one has lost its owner.
        unsafe { to.add(of_key).copy_from_nonoverlapping(value, shape.size - of_key) };
    }
    Ok(())
}

/// The same for an empty one whose table is as large as that of the other one.
fn copy_table(cx: &mut Context, shape: &Shape, map: &mut Map, other: &Map) -> Result<()> {
    map.reserve(cx, shape, if shape.is_exact() { other.used } else { map.limit() })?;
    map.list.add(cx, map.object(), other.entries(shape));
    map.table().copy_from_slice(other.table());
    (map.used, map.version, map.is_sorted) = (other.used, map.version + 1, other.is_sorted);
    map.marks |= other.marks;
    Ok(())
}

pub fn combine(cx: &mut Context, a: Ref, b: Ref, how: i64) -> Ref {
    let result = combined(cx, a, b, how);
    match result {
        Ok(new) => new,
        Err(failure) => {
            cx.fail::<()>(failure);
            Ref::NONE
        }
    }
}

fn combined(cx: &mut Context, a: Ref, b: Ref, how: i64) -> Result<Ref> {
    let used = |cx: &mut Context, set: Ref| open(cx, set).1.used;
    let sizes = (used(cx, a), used(cx, b));
    let start = |cx: &mut Context, from: Option<Ref>| -> Result<Ref> {
        let new = new_of(cx, a.shape_number());
        done(cx, new, |cx| from.map_or(Ok(()), |from| merged(cx, new, from)))
    };
    // A set that isn't complete is dropped.
    fn done(cx: &mut Context, new: Ref, fill: impl FnOnce(&mut Context) -> Result<()>) -> Result<Ref> {
        fill(cx).map(|()| new).inspect_err(|_| crate::objects::drop(cx, new))
    }
    match how {
        0 if a == b => start(cx, Some(a)),
        0 => {
            // The smaller one determines the order.
            let (from, other) = if sizes.1 > sizes.0 { (a, b) } else { (b, a) };
            let new = start(cx, None)?;
            done(cx, new, |cx| pick(cx, new, from, other, true))
        }
        1 if sizes.0 >> 2 > sizes.1 => {
            let new = start(cx, Some(a))?;
            done(cx, new, |cx| leave_out(cx, new, b))
        }
        1 => {
            let new = start(cx, None)?;
            done(cx, new, |cx| pick(cx, new, a, b, false))
        }
        2 => {
            let new = start(cx, Some(b))?;
            done(cx, new, |cx| flip(cx, new, a))
        }
        _ => {
            let new = start(cx, Some(a))?;
            if a == b { Ok(new) } else { done(cx, new, |cx| merged(cx, new, b)) }
        }
    }
}

/// Calls `each` with every key of a set, in its order.
fn each(cx: &mut Context, set: Ref, mut each: impl FnMut(&mut Context, At) -> Result<()>) -> Result<()> {
    let (shape, map) = open(cx, set);
    map.in_order(shape).into_iter().try_for_each(|place| each(cx, map.key(shape, place)))
}

/// The keys of a dictionary whose keys are texts.
pub fn names(cx: &mut Context, dict: Ref) -> Vec<Text> {
    let (shape, map) = open(cx, dict);
    let keys = map.in_order(shape).into_iter().map(|place| key_at(shape, map.key(shape, place)));
    let name = |key: Place| if let Some(Value::Text(name)) = key.value(cx) { Some(name) } else { None };
    keys.filter_map(name).collect()
}

/// Adds the keys of `from` that are in another set, or those that aren't.
fn pick(cx: &mut Context, new: Ref, from: Ref, other: Ref, is_in: bool) -> Result<()> {
    let shape = open(cx, from).0;
    if cx.large == 0 && shape.key() == Type::Int {
        return each(cx, from, |cx, key| {
            let key = key_at(shape, key).plain_int().expect("there are no large ones");
            if (exports::MapFindInt(cx, other, key) >= 0) == is_in {
                exports::MapPlaceInt(cx, new, key);
            }
            cx.failure().map_or(Ok(()), Err)
        });
    }
    each(cx, from, |cx, key| {
        if find::<Any>(cx, other, key)?.is_some() == is_in {
            place::<Any>(cx, new, key)?;
        }
        Ok(())
    })
}

/// Removes a key, and drops its contents. Returns whether it was there.
fn discard(cx: &mut Context, set: Ref, key: At) -> Result<bool> {
    let Some(place) = take::<Any>(cx, set, key)? else { return Ok(false) };
    let (shape, map) = open(cx, set);
    lose_all(cx, shape, map, place..place + 1);
    Ok(true)
}

fn leave_out(cx: &mut Context, set: Ref, other: Ref) -> Result<()> {
    each(cx, other, |cx, key| discard(cx, set, key).map(|_| ()))
}

/// Adds the keys that aren't there, and removes those that are.
fn flip(cx: &mut Context, set: Ref, other: Ref) -> Result<()> {
    each(cx, other, |cx, key| {
        if !discard(cx, set, key)? {
            place::<Any>(cx, set, key)?;
        }
        Ok(())
    })
}

pub fn reduce(cx: &mut Context, set: Ref, other: Ref, how: i64) {
    let result = reduced(cx, set, other, how);
    answer(cx, result);
    empty(cx);
}

fn reduced(cx: &mut Context, set: Ref, other: Ref, how: i64) -> Result<()> {
    if how == 0 || how == 3 {
        let new = if how == 0 { combined(cx, set, other, 0)? } else { other };
        let (map, new_map) = (open(cx, set).1, open(cx, new).1);
        // Both swap their contents, so the old ones are dropped with the new object.
        let version = map.version + 1;
        core::mem::swap(map, new_map);
        map.list.swap_headers(&mut new_map.list);
        // The flag for large numbers is in the header.
        large::swap(cx, set, new);
        map.version = version;
        if how == 0 {
            lose(cx, new);
        }
        return Ok(());
    }
    if set == other {
        exports::MapClear(cx, set);
        return Ok(());
    }
    if how == 2 {
        return flip(cx, set, other);
    }
    let (shape, map) = open(cx, set);
    let is_much_larger = open(cx, other).1.used >> 3 > map.used;
    let new = if is_much_larger { Some(combined(cx, set, other, 0)?) } else { None };
    let result = leave_out(cx, set, new.unwrap_or(other));
    new.into_iter().for_each(|new| _ = lose(cx, new));
    result?;
    if shape.is_exact() && map.size > 0 && map.gone > (map.size - 1) / 4 {
        map.rebuild::<Any>(cx, shape, larger(map.used))?;
    }
    Ok(())
}

pub fn compare_sets(cx: &mut Context, a: Ref, b: Ref, how: i64) -> i64 {
    let sizes = (open(cx, a).1.used, open(cx, b).1.used);
    let fits = match how {
        0 => sizes.0 <= sizes.1,
        1 => sizes.0 < sizes.1,
        _ => true,
    };
    let (from, other) = if how == 2 && sizes.0 > sizes.1 { (b, a) } else { (a, b) };
    let mut holds = fits;
    let result = if fits {
        each(cx, from, |cx, key| {
            holds &= find::<Any>(cx, other, key)?.is_some() == (how != 2);
            Ok(())
        })
    } else {
        Ok(())
    };
    answer(cx, result);
    holds as i64
}

/// The indexes of the entries of a dictionary or a set, in Python's order.
pub fn in_order(cx: &mut Context, object: Ref) -> Vec<usize> {
    let (shape, map) = open(cx, object);
    map.in_order(shape)
}

/// The keys and values of a dictionary in their order, if there are no gaps between them.
pub fn plain_entries<'p>(
    cx: &mut Context,
    object: Ref,
) -> Option<impl Iterator<Item = (Place<'p>, Place<'p>)> + use<'p>> {
    let (shape, map) = open(cx, object);
    let Layout::Dict(key, value) = shape.layout else { return None };
    let (of_key, size, items) = (shape.size_of_key(), shape.size, map.list.items());
    (!map.has_gaps()).then(|| {
        (0..map.used).map(move |index| {
            let at = At::inside(object, items.wrapping_add(index * size));
            // SAFETY: there are so many entries, each with a key and a value of these types.
            unsafe { (Place::new(key, at), Place::new(value, at.wrapping_add(of_key))) }
        })
    })
}

/// The indexes of the entries with the same keys in another dictionary or set, or `None` if a key
/// is missing there.
pub fn matches(cx: &mut Context, a: Ref, b: Ref) -> Result<Option<Vec<usize>>> {
    let ((shape, map), (other_shape, other)) = (open(cx, a), open(cx, b));
    if map.used != other.used {
        return Ok(None);
    }
    let mut places = Vec::with_capacity(map.used);
    for place in map.in_order(shape) {
        let key = map.key(shape, place);
        let found = match shape.key() == other_shape.key() {
            true => find::<Any>(cx, b, key)?,
            false => find::<Foreign>(cx, b, At::plain(&key_at(shape, key)))?,
        };
        let Some(found) = found else { return Ok(None) };
        places.push(found);
    }
    Ok(Some(places))
}

pub fn no_key(cx: &mut Context, key: Text) {
    cx.fail_with(Failure::KeyNotFound, String::from(key.str()))
}

//! Text: its layout in memory, and what operators do with it.
//!
//! The characters are in UTF-8, after a header, their size in bytes, and their number. If those two
//! are the same, every character has one byte, and finding one takes a single step. Otherwise the
//! neighbours of the last one are remembered that have as many bytes, so that going through a text
//! from either end stays cheap.

use crate::Context;
use crate::clib::find_bytes;
use crate::lists::{List, no_memory, slice_of};
use crate::objects::{Header, Ref, drop};
use crate::room::Room;
use crate::unicode::Change;
use crate::unicode::steps::{ascii_in, change};
use alloc::{string::String, vec::Vec};
use core::cmp::Ordering;
use core::mem::{MaybeUninit, offset_of};
use core::slice;
use typhon_abi::Failure;
use typhon_abi::layout::{BYTES, FIELDS, SIZE};

/// A text that has an owner. Compiled code only passes texts where one is expected.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Text(Ref);

/// The start of a text in memory. Its characters come right after it.
#[repr(C)]
struct Start {
    header: Header,
    sizes: Sizes,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Sizes {
    size: u32,
    /// The number of bytes that there is room for.
    room: u32,
    /// The number of characters.
    length: usize,
}

const START: usize = BYTES as usize;
const _: () = assert!(size_of::<Start>() == START && core::mem::offset_of!(Start, sizes) == SIZE as usize);

/// A text of one character that is never freed.
#[repr(C)]
struct Letter(Start, [u8; 8]);

const _: () = assert!(size_of::<Letter>() == START + 8);

impl Letter {
    const fn new(size: u32, code: u8) -> Letter {
        let sizes = Sizes { size, room: 0, length: size as usize };
        Letter(Start { header: Header::TEXT_FOREVER, sizes }, [code, 0, 0, 0, 0, 0, 0, 0])
    }

    /// This is only allowed for those that never move.
    fn text(&self) -> Ref {
        // SAFETY: this looks like any other text, and its owners aren't counted.
        unsafe { Ref::at(&raw const *self as usize) }
    }
}

static EMPTY: Letter = Letter::new(0, 0);

/// All ASCII characters as texts that are never freed.
#[unsafe(export_name = "typhon_letters")]
static LETTERS: [Letter; 128] = {
    let mut letters = [const { Letter::new(1, 0) }; 128];
    let mut code = 0;
    while code < 128 {
        letters[code] = Letter::new(1, code as u8);
        code += 1;
    }
    letters
};

/// Characters next to each other with the same number of bytes, in a text that isn't only ASCII.
#[repr(C)]
pub struct Run {
    /// The address of the text.
    text: usize,
    /// The index of the first one.
    first: usize,
    /// How many there are, if they are ASCII. Otherwise 0, so compiled code only has to look here.
    letters: usize,
    /// How much farther from the start of the text a character is than its index.
    shift: usize,
    count: usize,
    /// The number of bytes of each one.
    width: usize,
}

/// The offsets of the parts that compiled code looks at: the text, the index of the first
/// character, the number of ASCII characters, and how much farther away they are.
pub const RUN: [usize; 4] =
    [offset_of!(Run, text), offset_of!(Run, first), offset_of!(Run, letters), offset_of!(Run, shift)];

impl Run {
    pub const NONE: Run = Run { text: 0, first: 0, letters: 0, shift: 0, count: 0, width: 0 };

    /// So many characters with this number of bytes, from one on whose index and offset are known.
    fn new(text: Text, (first, start): (usize, usize), count: usize, width: usize) -> Run {
        let letters = if width == 1 { count } else { 0 };
        Run { text: text.address(), first, letters, shift: START + start - first, count, width }
    }

    /// The offset of a character in bytes, if it is one of these.
    #[inline(always)]
    fn byte_of(&self, text: Text, place: usize) -> Option<usize> {
        let index = place.wrapping_sub(self.first);
        (self.text == text.address() && index < self.count).then(|| self.byte(index))
    }

    fn byte(&self, index: usize) -> usize {
        self.shift + self.first - START + index * self.width
    }
}

/// So many characters are looked at together.
const NEIGHBOURS: usize = 256;

/// A character that is fewer than this many away from the last one is near.
const NEAR: usize = 64;

/// How many bytes the character has that starts with this one.
fn width_of(first: u8) -> usize {
    first.leading_ones().max(1) as usize
}

/// The highest bit of each of these bytes, which ASCII characters don't have.
fn high_bits(bytes: &[u8; 8]) -> u64 {
    u64::from_le_bytes(*bytes) & 0x8080_8080_8080_8080
}

/// The number of ASCII characters that these bytes start with, as far as anyone looks.
fn letters_after(bytes: &[u8]) -> usize {
    let mut count = 0;
    for word in bytes.as_chunks().0.iter().take(NEIGHBOURS / 8) {
        let high = high_bits(word);
        if high != 0 {
            return count + high.trailing_zeros() as usize / 8;
        }
        count += 8;
    }
    count + bytes[count..].iter().take(7).take_while(|byte| byte.is_ascii()).count()
}

/// The same for those that the bytes end with.
fn letters_before(bytes: &[u8]) -> usize {
    let mut count = 0;
    for word in bytes.as_rchunks().1.iter().rev().take(NEIGHBOURS / 8) {
        let high = high_bits(word);
        if high != 0 {
            return count + high.leading_zeros() as usize / 8;
        }
        count += 8;
    }
    count + bytes[..bytes.len() - count].iter().rev().take(7).take_while(|byte| byte.is_ascii()).count()
}

/// How many characters with this number of bytes, which is more than one, these bytes start with, as
/// far as anyone looks. The first one is known to be one.
fn others_after(bytes: &[u8], width: usize) -> usize {
    // The highest bits say whether a byte starts a character, and how many bytes that has. A word
    // has room for several characters.
    let (starts, bits, size) = match width {
        2 => (0x80C0_80C0_80C0_80C0, 0xC0E0_C0E0_C0E0_C0E0, 8),
        3 => (0x8080_E080_80E0, 0xC0C0_F0C0_C0F0, 6),
        _ => (0x8080_80F0_8080_80F0, 0xC0C0_C0F8_C0C0_C0F8, 8),
    };
    let mut at = 0;
    while at < NEIGHBOURS
        && let Some(word) = bytes[at..].first_chunk()
    {
        let other = (u64::from_le_bytes(*word) ^ starts) & bits;
        if other != 0 {
            return at / width + other.trailing_zeros() as usize / 8 / width;
        }
        at += size;
    }
    (at / width).max(1)
}

/// How many characters with this number of bytes the bytes end with, as far as anyone looks. This
/// stays out of the way of those who go forwards.
#[inline(never)]
fn alike_before(bytes: &[u8], width: usize) -> usize {
    if width == 1 {
        return letters_before(bytes);
    }
    bytes.rchunks_exact(width).take(NEIGHBOURS / width).take_while(|bytes| width_of(bytes[0]) == width).count()
}

/// What the runtime keeps for programs with text.
#[derive(Default)]
pub struct Texts {
    /// What is being written into a text, if it is too much for the buffer.
    pub captured: Vec<u8>,
    /// What the program has printed, while it captures its own output.
    pub kept: Option<Vec<u8>>,
    /// The outputs that wait while the program sends its output elsewhere, from the outside in.
    pub outer: Vec<Outer>,
}

pub struct Outer {
    pub kept: Option<Vec<u8>>,
    /// What isn't written yet, and how much of it was flushed.
    pub waiting: Vec<u8>,
    pub settled: usize,
}

impl Text {
    /// An object as a text. It can also be `None`.
    #[inline(always)]
    pub fn of(object: Ref) -> Text {
        assert!(object.is_none() || object.is_text(), "this is something else");
        Text(object)
    }

    pub fn object(self) -> Ref {
        self.0
    }

    fn start(self) -> *mut Start {
        self.0.fields().wrapping_sub(FIELDS as usize).cast_mut().cast()
    }

    /// The address of the characters.
    fn bytes(self) -> *mut u8 {
        self.start().wrapping_add(1).cast()
    }

    fn sizes(self) -> Sizes {
        // SAFETY: every text starts like this, and it has an owner while a routine runs.
        unsafe { (*self.start()).sizes }
    }

    pub fn size(self) -> usize {
        self.sizes().size as usize
    }

    pub fn room(self) -> usize {
        self.sizes().room as usize
    }

    pub fn length(self) -> usize {
        self.sizes().length
    }

    pub fn is_ascii(self) -> bool {
        self.size() == self.length()
    }

    pub fn str<'t>(self) -> &'t str {
        // SAFETY: only a draft writes texts, and always whole characters. The owner keeps it for as
        // long as a routine runs.
        unsafe { str::from_utf8_unchecked(slice::from_raw_parts(self.bytes(), self.size())) }
    }

    /// The first 8 bytes, with zeros after the end of a shorter text. So short texts, which are the
    /// most common, are as easy to compare as numbers.
    #[inline(always)]
    pub fn word(self) -> u64 {
        // SAFETY: every text has at least this much room, which is always initialized.
        u64::from_le_bytes(unsafe { self.bytes().cast::<[u8; 8]>().read() })
    }

    fn address(self) -> usize {
        self.start() as usize
    }

    /// The offset of a character in bytes, for an index up to the length.
    #[inline(always)]
    pub fn byte_of(self, cx: &mut Context, place: usize) -> usize {
        self.known_byte_of(cx, place).unwrap_or_else(|| self.look_up(cx, place))
    }

    #[inline(always)]
    fn known_byte_of(self, cx: &Context, place: usize) -> Option<usize> {
        if self.is_ascii() { Some(place) } else { cx.run.byte_of(self, place) }
    }

    /// Finds a character, and remembers it. If the last one was near, it also looks at those around
    /// it, because most programs go on with the next one. Two texts in turn, or both ends of a long
    /// one, would only forget what the other has found.
    #[inline(never)]
    fn look_up(self, cx: &mut Context, place: usize) -> usize {
        // Many searches go up to the end, and the next one starts where this one did.
        if place == self.length() {
            return self.size();
        }
        let (bytes, run) = (self.str().as_bytes(), &mut cx.run);
        let mut near = if place <= self.length() / 2 { (0, 0) } else { (self.length(), self.size()) };
        let mut is_near = false;
        if run.text == self.address() {
            let after = run.first + run.count;
            let known = if place >= after { (after, run.byte(run.count)) } else { (run.first, run.byte(0)) };
            let distance = known.0.abs_diff(place);
            if distance < near.0.abs_diff(place) {
                near = known;
            }
            is_near = distance < NEAR;
        }
        let byte = if near.0 == place { near.1 } else { self.next_to(near.1, near.0, place) };
        let rest = &bytes[byte..];
        let width = width_of(rest[0]);
        if !is_near {
            *run = Run::new(self, (place, byte), 1, width);
            return byte;
        }
        let before = if place < near.0 { alike_before(&bytes[..byte], width) } else { 0 };
        let has_more = width > 1 && rest.get(width).is_some_and(|next| !next.is_ascii());
        let (first, start, count, width) = if before > 0 {
            (place - before, byte - before * width, before + 1, width)
        } else if has_more {
            (place, byte, others_after(rest, width), width)
        } else if width > 1 {
            // The letters after a single other character are worth more than the character.
            (place + 1, byte + width, letters_after(&rest[width..]), 1)
        } else {
            (place, byte, letters_after(rest), 1)
        };
        *run = Run::new(self, (first, start), count, width);
        byte
    }

    /// Where a character starts, from where another one does.
    fn next_to(self, at: usize, character: usize, place: usize) -> usize {
        match place.checked_sub(character) {
            Some(more) => forward(self.str().as_bytes(), at, more),
            None => back(self.str().as_bytes(), at, character - place),
        }
    }

    /// The characters between two indexes.
    pub fn between<'t>(self, cx: &mut Context, start: usize, stop: usize) -> &'t str {
        if self.is_ascii() {
            return &self.str()[start..stop];
        }
        // Whoever cuts a piece out goes on at its end, and has mostly just been there.
        let known = cx.run.byte_of(self, start);
        let end = self.byte_of(cx, stop);
        let start = known.unwrap_or_else(|| {
            if stop - start <= start { self.next_to(end, stop, start) } else { self.next_to(0, 0, start) }
        });
        &self.str()[start..end]
    }

    /// Notes that this text is freed or moved.
    pub fn forget(self, cx: &mut Context) {
        if cx.run.text == self.address() {
            cx.run = Run::NONE;
        }
    }
}

/// How many bytes in a word don't start a character. Those start with the bits 10.
#[inline(always)]
fn others(word: u64) -> usize {
    (word >> 7 & !(word >> 6) & 0x0101_0101_0101_0101).count_ones() as usize
}

fn is_start(bytes: &[u8], at: usize) -> bool {
    bytes.get(at).is_none_or(|byte| byte & 0xC0 != 0x80)
}

/// Where the character starts that is so many after the first one that starts from `at` on.
#[inline]
fn forward(bytes: &[u8], mut at: usize, mut count: usize) -> usize {
    while count >= 8
        && let Some(word) = bytes.get(at..).and_then(|rest| rest.first_chunk())
    {
        // This many aren't more than what is left.
        count -= 8 - others(u64::from_ne_bytes(*word));
        at += 8;
    }
    loop {
        if is_start(bytes, at) {
            if count == 0 {
                return at;
            }
            count -= 1;
        }
        at += 1;
    }
}

/// Where the character starts that is so many before `at`.
fn back(bytes: &[u8], mut at: usize, mut count: usize) -> usize {
    while count > 8
        && let Some(word) = bytes[..at].last_chunk()
    {
        count -= 8 - others(u64::from_ne_bytes(*word));
        at -= 8;
    }
    while count > 0 {
        at -= 1;
        count -= is_start(bytes, at) as usize;
    }
    at
}

/// The number of characters. Most texts are short, so this goes in small steps.
pub fn characters(text: &str) -> usize {
    let (words, rest) = text.as_bytes().as_chunks::<8>();
    let last = rest.iter().fold(0, |word, &byte| word << 8 | u64::from(byte));
    text.len() - words.iter().map(|&word| others(u64::from_ne_bytes(word))).sum::<usize>() - others(last)
}

/// Whole characters, and their number.
#[derive(Clone, Copy)]
struct Piece<'p> {
    bytes: &'p [u8],
    length: usize,
}

impl<'p> Piece<'p> {
    fn of(text: &'p str) -> Piece<'p> {
        Piece { bytes: text.as_bytes(), length: characters(text) }
    }

    /// The same for bytes that are known to be whole characters.
    fn written(bytes: &'p [u8]) -> Piece<'p> {
        match bytes.is_ascii() {
            true => Piece { bytes, length: bytes.len() },
            false => Piece::of(str::from_utf8(bytes).expect("only whole characters are written")),
        }
    }
}

impl<'p> From<Text> for Piece<'p> {
    fn from(text: Text) -> Piece<'p> {
        Piece { bytes: text.str().as_bytes(), length: text.length() }
    }
}

/// A text that nothing else refers to, so it can still get characters.
pub struct Draft {
    text: Text,
    sizes: Sizes,
}

/// The size of the largest text, with some space for its start.
const MOST_BYTES: u64 = u32::MAX as u64 - 64;
/// Processors have addresses for this many bytes.
const MOST_MEMORY: u64 = 1 << 47;

impl Draft {
    /// An empty one with room for this many bytes. Without enough memory, the program fails.
    #[inline]
    fn new(cx: &mut Context, size: usize) -> Option<Draft> {
        // Small pieces of memory come in steps of 16 bytes.
        let total = (START + size.max(1)).next_multiple_of(16);
        let sizes = Sizes { size: 0, room: room_in(cx, total)?, length: 0 };
        let Some(memory) = cx.heap.try_get(total) else {
            no_memory(cx);
            return None;
        };
        // SAFETY: the memory is new and large enough, also for an empty text.
        let new = unsafe {
            memory.cast::<Start>().write(Start { header: Header::TEXT, sizes });
            memory.add(START).cast::<u64>().write(0);
            Ref::at(memory as usize)
        };
        Some(Draft { text: Text(new), sizes })
    }

    /// Gets more room, with some to spare, so that adding a little many times stays cheap.
    fn grow(&mut self, cx: &mut Context, more: usize) -> Option<()> {
        let (size, old) = (self.sizes.size as usize, self.sizes.room as usize);
        let total = (START + size + more + (size + more) / 2).next_multiple_of(16);
        let room = room_in(cx, total)?;
        self.text.forget(cx);
        let Some(moved) = cx.heap.resize(self.text.start().cast(), START + old, total) else {
            no_memory(cx);
            return None;
        };
        // SAFETY: the text has moved there.
        self.text = Text(unsafe { Ref::at(moved as usize) });
        self.sizes.room = room;
        Some(())
    }

    /// The room after the characters.
    #[inline(always)]
    fn free(&mut self) -> &mut [MaybeUninit<u8>] {
        let (size, room) = (self.sizes.size as usize, self.sizes.room as usize);
        // SAFETY: the text has this much room, and only this draft refers to it.
        unsafe { slice::from_raw_parts_mut(self.text.bytes().add(size).cast(), room - size) }
    }

    /// Notes what was written at the start of [`Draft::free`].
    ///
    /// # Safety
    /// There must be `size` bytes, which are `length` whole characters.
    #[inline(always)]
    unsafe fn note(&mut self, size: usize, length: usize) {
        self.sizes.size += size as u32;
        self.sizes.length += length;
    }

    #[inline(always)]
    fn push(&mut self, piece: Piece) {
        let size = piece.bytes.len();
        copy(piece.bytes, &mut self.free()[..size]);
        // SAFETY: this is what was just copied.
        unsafe { self.note(size, piece.length) };
    }

    /// Adds a piece, and makes room for it if there is too little.
    #[inline(always)]
    fn add(&mut self, cx: &mut Context, piece: Piece) -> Option<()> {
        if self.free().len() < piece.bytes.len() {
            self.grow(cx, piece.bytes.len())?;
        }
        self.push(piece);
        Some(())
    }

    /// Adds letters that are changed. `ascii` changes a byte, and `other` gets the code of a letter, and
    /// where it starts.
    #[inline(always)]
    pub fn add_changed(
        &mut self,
        cx: &mut Context,
        all: &[u8],
        mut ascii: impl FnMut(u8) -> u8,
        mut other: impl FnMut(u32, usize) -> Change,
    ) -> Option<()> {
        // Many letters are added at once, so that only then somebody has to look for room. After those
        // that fit into the first 112 bytes, there is place for one that becomes three.
        const MOST: usize = 112;
        let (mut letters, mut size, mut length) = ([0; MOST + 16], 0, 0);
        let mut at = 0;
        while let Some(&first) = all.get(at) {
            if size > MOST - 16 {
                self.add(cx, Piece { bytes: &letters[..size], length })?;
                (size, length) = (0, 0);
            }
            let (rest, place) = (&all[at..], &mut letters[size..MOST]);
            if first.is_ascii() {
                let bytes = ascii_in(rest, place.len());
                place.iter_mut().zip(bytes).for_each(|(to, &byte)| *to = ascii(byte));
                (at, size, length) = (at + bytes.len(), size + bytes.len(), length + bytes.len());
                continue;
            }
            let done = change(
                rest,
                place,
                #[inline(always)]
                |code, before| other(code, at + before),
            );
            (at, size, length) = (at + done.size, size + done.size, length + done.count);
            let Some((had, last)) = done.last else { continue };
            at += had;
            let several = match last {
                Change::One(code) => [code, 0, 0],
                Change::Several(codes) => codes.map(u32::from),
            };
            for letter in several.into_iter().take_while(|&code| code != 0).filter_map(char::from_u32) {
                size += letter.encode_utf8(&mut letters[size..]).len();
                length += 1;
            }
        }
        self.add(cx, Piece { bytes: &letters[..size], length })
    }

    #[inline(always)]
    fn finish(self) -> Ref {
        // SAFETY: this is the place for the sizes, and nothing else refers to the text yet.
        unsafe { (*self.text.start()).sizes = self.sizes };
        self.text.0
    }
}

/// Whether there can be a text of this size, and fails otherwise. The largest ones don't fit into
/// the memory of any computer, and a program can handle that.
pub fn can_have(cx: &mut Context, size: usize) -> bool {
    let size = size as u64;
    if size > MOST_BYTES {
        cx.fail::<()>(if size > MOST_MEMORY { Failure::TooMuchMemory } else { Failure::TextTooLarge });
    }
    size <= MOST_BYTES
}

/// The number of bytes that a text has room for in this much memory.
fn room_in(cx: &mut Context, total: usize) -> Option<u32> {
    let room = u32::try_from(total - START).ok();
    if room.is_none() {
        cx.fail::<()>(Failure::TextTooLarge);
    }
    room
}

/// A new text of all pieces, one after the other, which have `size` bytes together.
fn build<'p>(cx: &mut Context, size: usize, pieces: impl Iterator<Item = Piece<'p>>) -> Ref {
    if size == 0 {
        return empty();
    }
    let Some(mut new) = Draft::new(cx, size) else { return Ref::NONE };
    pieces.for_each(|piece| new.push(piece));
    new.finish()
}

fn build_one(cx: &mut Context, piece: Piece) -> Ref {
    build(cx, piece.bytes.len(), [piece].into_iter())
}

/// Copies bytes to a place of the same size. Short copies rarely warrant a call.
#[inline]
pub(crate) fn copy(from: &[u8], to: &mut [MaybeUninit<u8>]) {
    assert_eq!(from.len(), to.len());
    // The two halves can overlap.
    macro_rules! halves {
        ($size:literal) => {
            if let (Some(a), Some(b)) = (from.first_chunk::<$size>(), from.last_chunk::<$size>()) {
                to[..$size].write_copy_of_slice(a);
                to[from.len() - $size..].write_copy_of_slice(b);
            }
        };
    }
    match from.len() {
        0 => {}
        1 => _ = to[0].write(from[0]),
        2..=3 => halves!(2),
        4..=7 => halves!(4),
        8..=16 => halves!(8),
        _ => _ = to.write_copy_of_slice(from),
    }
}

/// All texts of a list, with another one in between.
pub fn join(cx: &mut Context, between: Text, list: List) -> Ref {
    let items = list.texts(cx);
    let Some((first, others)) = items.split_first() else { return empty() };
    if others.is_empty() {
        return first.0.keep();
    }
    let size = items.iter().map(|item| item.size()).sum::<usize>() + between.size() * others.len();
    if size == 0 {
        return empty();
    }
    let Some(mut new) = Draft::new(cx, size) else { return Ref::NONE };
    if between.size() == 0 {
        for &item in items {
            new.push(item.into());
        }
    } else {
        let between = Piece::from(between);
        new.push((*first).into());
        for &item in others {
            new.push(between);
            new.push(item.into());
        }
    }
    new.finish()
}

pub fn new(cx: &mut Context, parts: &[&str]) -> Ref {
    build(cx, parts.iter().map(|part| part.len()).sum(), parts.iter().map(|part| Piece::of(part)))
}

/// A new text from one that belongs to the context.
pub fn from_context(cx: &mut Context, get: impl Fn(&mut Context) -> &str) -> Ref {
    let size = get(cx).len();
    if size == 0 {
        return empty();
    }
    let Some(mut new) = Draft::new(cx, size) else { return Ref::NONE };
    new.push(Piece::of(get(cx)));
    new.finish()
}

/// The same for bytes that are known to be whole characters.
pub fn of_bytes(cx: &mut Context, bytes: &[u8]) -> Ref {
    build_one(cx, Piece::written(bytes))
}

/// A new text of `size` bytes, which `write` puts there. Returns `None` if `write` fails, or if the
/// result isn't UTF-8 or isn't `is_fine`.
pub fn fill(
    cx: &mut Context,
    size: usize,
    write: impl FnOnce(&mut Room) -> bool,
    is_fine: impl FnOnce(&[u8]) -> bool,
) -> Option<Ref> {
    let Some(mut text) = Draft::new(cx, size) else { return Some(Ref::NONE) };
    let mut room = Room::new(&mut text.free()[..size]);
    let is_written = write(&mut room) && room.is_full() && is_fine(room.filled());
    let whole = room.filled();
    let length = match is_written {
        true if whole.is_ascii() => Some(size),
        true => str::from_utf8(whole).ok().map(characters),
        false => None,
    };
    match length {
        // SAFETY: the room is full of whole characters.
        Some(length) => unsafe { text.note(size, length) },
        None => {
            drop(cx, text.finish());
            return None;
        }
    }
    Some(text.finish())
}

/// A part of a text as a separate text.
pub fn part_of(cx: &mut Context, whole: Text, part: &str) -> Ref {
    text_of_part(cx, whole, part).0
}

#[inline]
pub fn text_of_part(cx: &mut Context, whole: Text, part: &str) -> Text {
    match part.as_bytes() {
        [] => return Text(empty()),
        [byte] => return Text(LETTERS[*byte as usize].text()),
        _ => {}
    }
    if part.len() == whole.size() {
        return Text(whole.0.keep());
    }
    let all = whole.str().as_bytes();
    let at = (part.as_ptr() as usize).wrapping_sub(all.as_ptr() as usize);
    if whole.is_ascii()
        && let Some(rest) = all.get(at..)
        && let Some(bytes) = rest.get(..part.len())
    {
        // Reading too much and removing the rest needs no branch for the size.
        return match rest.first_chunk() {
            Some(&start) if (1..=8).contains(&part.len()) => Text(short(cx, u64::from_le_bytes(start), part.len())),
            _ => Text(build_one(cx, Piece { bytes, length: part.len() })),
        };
    }
    Text(build_one(cx, Piece::of(part)))
}

/// A new text of the first 1 to 8 ASCII characters in a word, with zeros after them.
#[inline]
fn short(cx: &mut Context, word: u64, size: usize) -> Ref {
    let Some(mut new) = Draft::new(cx, 8) else { return Ref::NONE };
    let others = 64 - 8 * size;
    let word = word & 0x7F7F_7F7F_7F7F_7F7F;
    new.free()[..8].write_copy_of_slice(&(word << others >> others).to_le_bytes());
    // SAFETY: there are 8 bytes in ASCII, and at most as many characters.
    unsafe { new.note(size, size) };
    new.finish()
}

/// A new text with each character changed. All of them are ASCII.
pub fn mapped(cx: &mut Context, text: Text, change: impl Fn(u8) -> u8) -> Ref {
    let from = text.str().as_bytes();
    of_ascii(cx, from.len(), from.iter().map(|&byte| change(byte)))
}

/// A new text that is about as long as another one. `add` returns `None` if there is no memory.
#[inline(always)]
pub fn changed(cx: &mut Context, text: Text, add: impl FnOnce(&mut Context, &mut Draft) -> Option<()>) -> Ref {
    let Some(mut new) = Draft::new(cx, text.size()) else { return Ref::NONE };
    let is_whole = add(cx, &mut new).is_some();
    let new = new.finish();
    if is_whole {
        return new;
    }
    drop(cx, new);
    Ref::NONE
}

/// A new text of at most `most` ASCII characters.
#[inline(always)]
fn of_ascii(cx: &mut Context, most: usize, letters: impl Iterator<Item = u8>) -> Ref {
    let Some(mut new) = Draft::new(cx, most) else { return Ref::NONE };
    let write = |(to, letter): (&mut MaybeUninit<u8>, u8)| _ = to.write(letter & 0x7F);
    let count = new.free()[..most].iter_mut().zip(letters).map(write).count();
    // SAFETY: this many were written, and each is an ASCII character.
    unsafe { new.note(count, count) };
    new.finish()
}

pub fn empty() -> Ref {
    EMPTY.text()
}

/// The text of one character.
pub fn letter(cx: &mut Context, code: i64) -> Ref {
    if (0..128).contains(&code) {
        return LETTERS[code as usize].text();
    }
    let letter = char::from_u32(code as u32).expect("this is the number of a character");
    build_one(cx, Piece::of(letter.encode_utf8(&mut [0; 4])))
}

/// The code point at an index, which is below the length.
pub fn code(cx: &mut Context, text: Text, place: usize) -> i64 {
    // The rest is a function of its own, so that this one needs no frame.
    #[inline(never)]
    fn other(cx: &mut Context, text: Text, place: usize) -> i64 {
        let at = text.byte_of(cx, place);
        text.str()[at..].chars().next().map_or(0, |c| c as i64)
    }
    // The lowest bits of the first byte, and six of each further one.
    let join = |first: u8, rest: &[u8]| rest.iter().fold(first.into(), |all, &byte| all << 6 | i64::from(byte & 63));
    match text.known_byte_of(cx, place).and_then(|at| text.str().as_bytes().get(at..)) {
        Some(&[byte @ 0..128, ..]) => byte.into(),
        Some(&[first @ 0xC0..0xE0, second, ..]) => join(first & 31, &[second]),
        Some(&[first @ 0xE0..0xF0, second, third, ..]) => join(first & 15, &[second, third]),
        _ => other(cx, text, place),
    }
}

pub fn add(cx: &mut Context, first: Text, second: Text) -> Ref {
    if first.size() == 0 {
        // Both can be the same text, so the first one can only be dropped once the second one is
        // kept.
        let kept = second.0.keep();
        drop(cx, first.0);
        return kept;
    }
    append(cx, first, second.str(), second.length())
}

pub fn push(cx: &mut Context, text: Text, code: i64) -> Ref {
    let letter = char::from_u32(code as u32).expect("this is the number of a character");
    append(cx, text, letter.encode_utf8(&mut [0; 4]), 1)
}

/// Adds `length` characters to a text, and takes it over.
fn append(cx: &mut Context, first: Text, more: &str, length: usize) -> Ref {
    if more.is_empty() {
        return first.0;
    }
    let is_same = first.str().as_ptr() == more.as_ptr();
    if is_same || !first.0.has_one_owner() {
        return copied(cx, first, more, length);
    }
    // Nothing else refers to the first one, so it can grow in place.
    let mut draft = Draft { text: first, sizes: first.sizes() };
    if draft.free().len() < more.len() {
        return grown(cx, first, more, length);
    }
    draft.push(Piece { bytes: more.as_bytes(), length });
    draft.finish()
}

/// The same for a text that has other owners.
#[inline(never)]
fn copied(cx: &mut Context, first: Text, more: &str, length: usize) -> Ref {
    let more = Piece { bytes: more.as_bytes(), length };
    let both = build(cx, first.size() + more.bytes.len(), [first.into(), more].into_iter());
    drop(cx, first.0);
    both
}

/// The same for a text that has too little room.
#[inline(never)]
fn grown(cx: &mut Context, first: Text, more: &str, length: usize) -> Ref {
    let mut draft = Draft { text: first, sizes: first.sizes() };
    if draft.grow(cx, more.len()).is_none() {
        return Ref::NONE;
    }
    draft.push(Piece { bytes: more.as_bytes(), length });
    draft.finish()
}

pub fn repeat(cx: &mut Context, text: Text, times: i64) -> Ref {
    let times = if text.size() == 0 { 0 } else { usize::try_from(times).unwrap_or(0) };
    if times <= 1 {
        return if times == 0 { empty() } else { text.0.keep() };
    }
    let size = text.size().saturating_mul(times);
    if !can_have(cx, size) {
        return Ref::NONE;
    }
    let Some(mut new) = Draft::new(cx, size) else { return Ref::NONE };
    let to = &mut new.free()[..size];
    match text.str().as_bytes() {
        [byte] => to.fill(MaybeUninit::new(*byte)),
        bytes => to.chunks_exact_mut(bytes.len()).for_each(|to| _ = to.write_copy_of_slice(bytes)),
    }
    // SAFETY: this is the same text, `times` times.
    unsafe { new.note(size, text.length() * times) };
    new.finish()
}

/// The order of texts is that of their code points, which is also the order of the bytes.
#[inline]
pub fn order(a: Text, b: Text) -> Ordering {
    // The first bytes as numbers in which the very first one counts most.
    let (x, y) = (a.word().swap_bytes(), b.word().swap_bytes());
    if x != y {
        return x.cmp(&y);
    }
    // If one of them ends there, the other one starts with it.
    if a.size().min(b.size()) <= 8 {
        return a.size().cmp(&b.size());
    }
    a.str().cmp(b.str())
}

pub fn compare(_: &mut Context, a: Text, b: Text) -> i64 {
    order(a, b) as i64
}

pub fn equal(_: &mut Context, a: Text, b: Text) -> i64 {
    // Either can be `None`.
    let are_there = !a.0.is_none() && !b.0.is_none();
    (a == b || are_there && are_same(a, b)) as i64
}

/// Whether two texts have the same characters.
#[inline]
pub fn are_same(x: Text, y: Text) -> bool {
    let size = x.size();
    if (size ^ y.size()) as u64 | (x.word() ^ y.word()) != 0 {
        return false;
    }
    if size <= 8 {
        return true;
    }
    // The last 8 bytes can overlap with the first.
    let (a, b) = (x.str().as_bytes(), y.str().as_bytes());
    let last = |bytes: &[u8]| bytes.last_chunk::<8>().map(|&last| u64::from_ne_bytes(last));
    // The rest is almost always the same too, and most texts are too short to be worth a call.
    let words = |text: Text| text.str().as_bytes().as_chunks::<8>().0;
    last(a) == last(b) && (size <= 16 || words(x).iter().zip(words(y)).skip(1).all(|(a, b)| a == b))
}

pub fn slice(cx: &mut Context, text: Text, start: i64, stop: i64, step: i64) -> Ref {
    let (count, first) = slice_of(text.length(), start, stop, step);
    if count == 0 {
        return empty();
    }
    if step == 1 {
        let part = text.between(cx, first, first + count);
        return part_of(cx, text, part);
    }
    let places = (0..count as i64).map(|index| (first as i64 + index * step) as usize);
    if text.is_ascii() {
        return of_ascii(cx, count, places.map(|place| text.str().as_bytes()[place]));
    }
    let letter = |place| text.str()[text.byte_of(cx, place)..].chars().next();
    let new: String = places.filter_map(letter).collect();
    build_one(cx, Piece::of(&new))
}

/// The offset of a part in bytes.
pub fn find(text: &str, part: &str) -> Option<usize> {
    find_bytes(text.as_bytes(), part.as_bytes())
}

/// The same, for the last one.
pub fn find_last(text: &str, part: &str) -> Option<usize> {
    let (text, part) = (text.as_bytes(), part.as_bytes());
    (0..(text.len() + 1).saturating_sub(part.len())).rev().find(|&at| text[at..].starts_with(part))
}

/// From here on, everything that is printed goes into a text.
pub fn start(cx: &mut Context) {
    cx.capture();
}

/// Ends this, and returns the text.
pub fn end(cx: &mut Context) -> Ref {
    let size = cx.end_capture();
    if size == 0 {
        return empty();
    }
    let Some(mut new) = Draft::new(cx, size) else { return Ref::NONE };
    new.push(Piece::written(cx.captured(size)));
    new.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How often the program has to look for a character that isn't one of those it remembers.
    fn searches(text: Text, places: impl Iterator<Item = usize>) -> usize {
        let (mut cx, letters) = (Context::new(), text.str().chars().collect::<Vec<char>>());
        let mut look = |place: usize| {
            let is_new = cx.run.byte_of(text, place).is_none();
            assert_eq!(code(&mut cx, text, place), letters[place] as i64, "{place} of {}", text.str());
            is_new
        };
        places.filter(|&place| look(place)).count()
    }

    #[test]
    fn neighbours_wait_until_the_last_one_was_near() {
        let mut cx = Context::new();
        let texts = [(); 2].map(|()| Text::of(new(&mut cx, &["漢字仮名"; 100])));
        let mut remembered = |which: usize, place: usize| {
            code(&mut cx, texts[which], place);
            cx.run.count
        };
        // Two texts in turn, and then both ends of a long one, forget what the other has found.
        for place in 0..9 {
            assert_eq!([0, 1].map(|which| remembered(which, place)), [1, 1]);
        }
        for place in 0..9 {
            assert_eq!([place, 399 - place].map(|place| remembered(0, place)), [1, 1]);
        }
        assert!(remembered(0, 389) > 50 && remembered(0, 200) == 1);
    }

    #[test]
    fn words_are_found_at_once() {
        let mut cx = Context::new();
        for (word, most) in [("άλφα και ", 5), ("schön für ", 5), ("漢字仮名 ", 3), ("😀😀 or 😀 ", 5)]
        {
            let text = Text::of(new(&mut cx, &[word; 100]));
            let count = text.length();
            for searches in [searches(text, 0..count), searches(text, (0..count).rev())] {
                assert!(searches <= 100 * most, "{searches} searches for {count} characters of {word}");
            }
        }
    }
}

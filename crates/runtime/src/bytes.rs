//! The operations of `bytes` and `bytearray` that lists don't have.

use crate::Context;
use crate::clib::{find_byte, find_bytes};
use crate::exports;
use crate::format::escape;
use crate::lists::{self, List};
use crate::objects::{self, Ref};
use crate::room::Room;
use crate::text::{self, Text};
use alloc::string::String;
use typhon_abi::{Layout, Type};

/// Whether the items of a list are bytes.
pub fn is_it(layout: &Layout) -> bool {
    matches!(layout, Layout::List(Type::Byte) | Layout::Row(Type::Byte))
}

/// The bytes in an object, if it is `bytes` or a `bytearray`, and whether the program can change
/// them.
pub fn in_object<'d>(cx: &mut Context, object: Ref) -> Option<(&'d [u8], bool)> {
    let layout = &cx.shapes()[object.shape_number()].layout;
    let list = if is_it(layout) { List::of(cx, object)? } else { return None };
    Some((list.bytes(cx), matches!(layout, Layout::List(_))))
}

/// The bytes between two indexes.
fn between<'d>(cx: &mut Context, data: List, start: i64, end: i64) -> &'d [u8] {
    data.bytes(cx).get(start.max(0) as usize..end.max(0) as usize).unwrap_or_default()
}

/// How many bytes are the same, of which `length` are known to be.
#[inline(always)]
pub fn same(one: &[u8], other: &[u8], mut length: usize, limit: usize) -> usize {
    let (one, other) = (&one[..limit], &other[..limit]);
    while let (Some(first), Some(second)) = (one[length..].first_chunk(), other[length..].first_chunk()) {
        let different = u64::from_le_bytes(*first) ^ u64::from_le_bytes(*second);
        if different != 0 {
            return length + different.trailing_zeros() as usize / 8;
        }
        length += 8;
    }
    while length < limit && one[length] == other[length] {
        length += 1;
    }
    length
}

/// How many bytes `repeat` can change behind what it writes.
pub const SPARE: usize = 32;

/// Writes a copy of the bytes that are `far` before `to` there. They can overlap.
#[inline(always)]
pub fn repeat(out: &mut [u8], to: usize, far: usize, length: usize) {
    // Both ends are inside, so that nothing has to be tested again.
    let out = &mut out[to - far..to + length + SPARE];
    if far >= 16 {
        for at in (0..length).step_by(16) {
            out.copy_within(at..at + 16, far + at);
        }
    } else if far == 1 {
        let byte = out[0];
        out[1..=length].fill(byte);
    } else {
        // The part that repeats doubles until it is long enough for whole steps.
        let mut known = far;
        while known < 16 {
            out.copy_within(0..16, known);
            known *= 2;
        }
        let step = known;
        while known < far + length {
            out.copy_within(known - step..known - step + 16, known);
            known += 16;
        }
    }
}

/// A new `bytes` of this size. It is all zeros before `write` changes it.
pub fn new(cx: &mut Context, size: usize, write: impl FnOnce(&mut [u8])) -> Ref {
    let fill = |_: &mut Context, room: &mut Room| {
        write(room.zeros());
        true
    };
    made(cx, size, fill).unwrap_or(Ref::NONE)
}

/// A new `bytes` with a copy of `size` bytes that the context has.
pub fn from_context(cx: &mut Context, size: usize, get: impl FnOnce(&mut Context) -> &[u8]) -> Ref {
    let copy = |cx: &mut Context, room: &mut Room| {
        room.push(get(cx));
        true
    };
    made(cx, size, copy).expect("there are so many")
}

/// A new `bytes` that `write` fills completely. If `write` returns `false`, there is no object.
pub fn fill(cx: &mut Context, size: usize, write: impl FnOnce(&mut Room) -> bool) -> Option<Ref> {
    made(cx, size, |_, room| write(room))
}

fn made(cx: &mut Context, size: usize, write: impl FnOnce(&mut Context, &mut Room) -> bool) -> Option<Ref> {
    let shape = cx.shape_of_bytes();
    lists::fill(cx, shape, size, write)
}

pub fn of_text(cx: &mut Context, text: Text, is_utf8: i64) -> Ref {
    let text = text.str();
    if is_utf8 != 0 || text.is_ascii() {
        return new(cx, text.len(), |all| all.copy_from_slice(text.as_bytes()));
    }
    new(cx, text.chars().count(), |all| all.iter_mut().zip(text.chars()).for_each(|(to, letter)| *to = letter as u8))
}

pub fn to_text(cx: &mut Context, data: List, start: i64, end: i64, is_utf8: i64) -> Ref {
    let data = between(cx, data, start, end);
    if is_utf8 != 0 || data.is_ascii() {
        return text::of_bytes(cx, data);
    }
    let size = data.iter().map(|byte| 1 + (byte >> 7) as usize).sum();
    let write = |room: &mut Room| {
        data.iter().for_each(|&byte| room.push(char::from(byte).encode_utf8(&mut [0; 2]).as_bytes()));
        true
    };
    text::fill(cx, size, write, |_| true).unwrap_or(Ref::NONE)
}

/// Makes a `bytes` of all that a `bytearray` has, which is empty after that.
pub fn taken(cx: &mut Context, data: List) -> Ref {
    let shape = cx.shape_of_bytes();
    lists::taken(cx, data, shape)
}

pub fn fault(cx: &mut Context, data: List, start: i64) -> i64 {
    let data = between(cx, data, start, data.length() as i64);
    start + str::from_utf8(data).map_or_else(|problem| problem.valid_up_to(), str::len) as i64
}

pub fn find(cx: &mut Context, data: List, part: List, start: i64, end: i64, is_last: i64) -> i64 {
    let size = part.length() as i64;
    if end - start < size {
        return -1;
    }
    let (data, part) = (between(cx, data, start, end), between(cx, part, 0, size));
    place(data, part, is_last != 0).map_or(-1, |at| start + at as i64)
}

/// The first or the last place of a part.
pub fn place(data: &[u8], part: &[u8], is_last: bool) -> Option<usize> {
    match *part {
        [] => Some(if is_last { data.len() } else { 0 }),
        [byte] if !is_last => find_byte(data, byte),
        _ if !is_last => find_bytes(data, part),
        _ => (0..=data.len().checked_sub(part.len())?).rev().find(|&at| data[at..].starts_with(part)),
    }
}

/// Writes bytes the way `repr` does.
pub fn write(cx: &mut Context, data: &[u8]) {
    let quote = if data.contains(&b'\'') && !data.contains(&b'"') { b'"' } else { b'\'' };
    cx.print_bytes(&[b'b', quote]);
    for part in data.chunk_by(|&a, &b| [a, b].iter().all(|&byte| is_plain(byte, quote))) {
        match *part {
            [byte] if !is_plain(byte, quote) => escape(cx, byte.into()),
            _ => cx.print_bytes(part),
        }
    }
    cx.print_bytes(&[quote]);
}

/// Bytes as a part of an error message or of its arguments.
pub fn shown(cx: &mut Context, data: &[u8]) -> String {
    text::start(cx);
    write(cx, data);
    let shown = Text::of(exports::TextEnd(cx));
    let text = shown.str().into();
    objects::drop(cx, shown.object());
    text
}

/// Whether a byte is written as itself.
fn is_plain(byte: u8, quote: u8) -> bool {
    matches!(byte, b' '..=b'~') && byte != quote && byte != b'\\'
}

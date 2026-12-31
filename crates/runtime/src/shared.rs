//! `mmap`: see `library/mmap.py`, which checks all places before it calls these.

use crate::lists::List;
use crate::objects::Ref;
use crate::os::shared::Shared;
use crate::slots::Slots;
use crate::{Context, bytes, calls};
use alloc::boxed::Box;
use core::ops::Range;

fn all(cx: &mut Context) -> &mut Slots<Shared> {
    cx.shared.get_or_insert_with(Box::default)
}

fn range(from: i64, to: i64) -> Range<usize> {
    from as usize..to as usize
}

/// The number for new memory, or a negative one after a failure.
pub fn starts(cx: &mut Context, size: i64, allow: i64, flags: i64, file: i64, offset: i64) -> i64 {
    match Shared::new(size as usize, allow as i32, flags as i32, file as i32, offset) {
        Some(new) => all(cx).add(new),
        None => calls::noted(-1),
    }
}

pub fn ends(cx: &mut Context, number: i64) {
    all(cx).take(number);
}

pub fn part(cx: &mut Context, number: i64, from: i64, to: i64) -> Ref {
    bytes::from_context(cx, (to - from) as usize, |cx| &all(cx).at(number).bytes()[range(from, to)])
}

pub fn byte(cx: &mut Context, number: i64, at: i64) -> i64 {
    all(cx).at(number).bytes()[at as usize].into()
}

pub fn put(cx: &mut Context, number: i64, at: i64, data: List) {
    let data = data.bytes(cx);
    all(cx).at(number).bytes_mut()[at as usize..][..data.len()].copy_from_slice(data);
}

pub fn put_byte(cx: &mut Context, number: i64, at: i64, byte: i64) {
    all(cx).at(number).bytes_mut()[at as usize] = byte as u8;
}

pub fn shift(cx: &mut Context, number: i64, to: i64, from: i64, end: i64) {
    all(cx).at(number).bytes_mut().copy_within(range(from, end), to as usize);
}

pub fn find(cx: &mut Context, number: i64, part: List, from: i64, to: i64, is_last: i64) -> i64 {
    let part = part.bytes(cx);
    let found = bytes::place(&all(cx).at(number).bytes()[range(from, to)], part, is_last != 0);
    found.map_or(-1, |at| from + at as i64)
}

pub fn save(cx: &mut Context, number: i64, from: i64, to: i64, how: i64) -> i64 {
    let result = all(cx).at(number).save(range(from, to), how as i32);
    calls::noted(result.into())
}

pub fn advise(cx: &mut Context, number: i64, from: i64, to: i64, what: i64) -> i64 {
    let result = all(cx).at(number).advise(range(from, to), what as i32);
    calls::noted(result.into())
}

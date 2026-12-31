//! What a `Pickler` or an `Unpickler` remembers from one pickle to the next.

use crate::Context;
use crate::objects::{self, Ref};
use crate::pickling::Known;
use crate::slots::Slots;
use alloc::{boxed::Box, collections::BTreeMap, string::String, vec::Vec};

#[derive(Default)]
pub struct Memo {
    /// What was written already, by its number.
    pub written: BTreeMap<Known, usize>,
    /// How many numbers there are, also for what nobody can find again.
    pub count: usize,
    /// The objects among them. They stay as long as this does, so none of them can get the address of another.
    pub held: Vec<Ref>,
    /// What was read already, by its number.
    pub read: BTreeMap<usize, Kept>,
}

/// Something from an earlier pickle.
pub enum Kept {
    Text(String),
    Bytes(Vec<u8>),
    Global(String, String),
    /// An object that would have to be the same one.
    Object,
}

fn memos(cx: &mut Context) -> &mut Slots<Memo> {
    cx.memos.get_or_insert_with(Box::default)
}

/// The number for a new one. 0 is for no memory at all.
pub fn starts(cx: &mut Context) -> i64 {
    memos(cx).add(Memo::default()) + 1
}

/// Nobody needs it any more.
pub fn ends(cx: &mut Context, number: i64) {
    let memo = take(cx, number);
    memo.held.into_iter().for_each(|object| objects::drop(cx, object));
}

/// Takes the memory out while something is written or read.
pub fn take(cx: &mut Context, number: i64) -> Memo {
    if number == 0 { Memo::default() } else { memos(cx).take(number - 1).unwrap_or_default() }
}

/// Puts it back afterwards.
pub fn give(cx: &mut Context, number: i64, memo: Memo) {
    if number > 0 {
        memos(cx).put_back(number - 1, memo);
    }
}

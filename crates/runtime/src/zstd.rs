//! Data in the format of `zstd`, without the headers around it: see `library/compression/zstd.py`.
//!
//! The library keeps what this knows in a `bytearray`: a struct with numbers at the start, and for
//! packing the data so far and the tables behind it.

mod bits;
mod find;
mod read;
mod states;
mod sums;
mod symbols;
mod write;

use crate::lists::List;
use crate::objects::Ref;
use crate::plain::{Plain, as_plain, first};
use crate::{Context, bytes};
use alloc::vec::Vec;
use find::{Effort, Finder, Parts, View};
use read::BLOCK;
use sums::Sum;

// SAFETY: these are structs of integers and arrays of them.
unsafe impl Plain for Unpacker {}
// SAFETY: as above.
unsafe impl Plain for Packer {}

#[repr(C)]
struct Unpacker {
    state: read::State,
    sum: Sum,
}

/// Behind it are the window and the tables.
#[repr(C)]
struct Packer {
    finder: Finder,
    sum: Sum,
    /// Up to where the window is filled, and up to where its data is packed.
    end: usize,
    done: usize,
    is_started: u32,
    has_blocks: u32,
}

fn effort(settings: List, cx: &mut Context) -> Effort {
    let &[window, hash, links, depth, later, bytes, nice] = settings.ints(cx).as_array().expect("there are seven");
    Effort {
        window: window as usize,
        hash: hash as u32,
        links: links as u32,
        depth: depth as u32,
        later: later as u32,
        bytes: bytes as u32,
        nice: nice as u32,
    }
}

impl Effort {
    /// The sizes of the window and of both tables.
    fn sizes(&self) -> [usize; 3] {
        let window = self.window + (self.window / 4).max(2 * self.block());
        let links = if self.depth > 0 || self.nice > 0 { 1 << self.links } else { 0 };
        [window.next_multiple_of(16), 1 << self.hash, links]
    }

    fn block(&self) -> usize {
        self.window.min(BLOCK)
    }
}

/// How large the `bytearray` has to be: for unpacking without settings, and otherwise for packing.
pub fn size(cx: &mut Context, settings: List) -> i64 {
    if settings.ints(cx).is_empty() {
        return size_of::<Unpacker>() as i64;
    }
    let [window, hash, links] = effort(settings, cx).sizes();
    (size_of::<Packer>() + window + 4 * (hash + links)) as i64
}

/// Prepares unpacking. A dictionary with tables has them at the start of `tables`. Returns how many
/// bytes they took, or -1 if they are wrong.
pub fn start(cx: &mut Context, state: List, tables: List) -> i64 {
    let tables = tables.bytes(cx);
    let (Unpacker { state, sum }, _) = first(state.bytes_mut(cx));
    state.start();
    sum.start();
    if tables.is_empty() { 0 } else { state.read_tables(tables).map_or(-1, |size| size as i64) }
}

/// Unpacks a block to `at` in the memory behind the state, where everything before it is known. Returns how
/// many bytes that are, or what is wrong: see [`read::Wrong`].
pub fn read(cx: &mut Context, state: List, data: List, from: i64, end: i64, at: i64, most: i64) -> i64 {
    let data = &data.bytes(cx)[from as usize..end as usize];
    let (Unpacker { state, .. }, memory) = first(state.bytes_mut(cx));
    match state.read(data, memory, at as usize, most as usize) {
        Ok(size) => size as i64,
        Err(wrong) => wrong as i64,
    }
}

/// Adds unpacked data to the checksum, and returns it.
pub fn sum(cx: &mut Context, state: List, data: List) -> i64 {
    let data = data.bytes(cx);
    let (Unpacker { sum, .. }, _) = first(state.bytes_mut(cx));
    sum.add(data);
    sum.value() as u32 as i64
}

/// Puts a dictionary in front of the data. `repeats` are its last distances.
pub fn learn(cx: &mut Context, state: List, settings: List, data: List, repeats: List) {
    let (effort, data) = (effort(settings, cx), data.bytes(cx));
    let data = &data[data.len().saturating_sub(effort.window)..];
    let repeats = repeats.ints(cx).as_array().expect("there are three").map(|repeat| repeat as u32);
    let (packer, window, [hash, links]) = Packer::of(state.bytes_mut(cx), effort);
    window[..data.len()].copy_from_slice(data);
    (packer.end, packer.done, packer.finder.repeats) = (data.len(), data.len(), repeats);
    packer.finder.learn_all(&mut View { data, start: 0, hash, links });
}

/// Packs more data, and returns what is ready. `mode` is 1 if everything has to be, and 2 if this is the
/// end of the frame.
pub fn write(cx: &mut Context, state: List, settings: List, data: List, mode: i64) -> Ref {
    let (effort, data) = (effort(settings, cx), data.bytes(cx));
    let out = pack(state.bytes_mut(cx), effort, data, mode);
    bytes::fill(cx, out.len(), |room| {
        room.push(&out);
        true
    })
    .unwrap_or(Ref::NONE)
}

/// The checksum of the data so far.
pub fn packed_sum(cx: &mut Context, state: List) -> i64 {
    let (Packer { sum, .. }, _) = first::<Packer>(state.bytes_mut(cx));
    sum.value() as u32 as i64
}

fn pack(state: &mut [u8], effort: Effort, mut data: &[u8], mode: i64) -> Vec<u8> {
    let (packer, window, [hash, links]) = Packer::of(state, effort);
    let (mut out, mut parts, block) = (Vec::new(), Parts::default(), effort.block());
    packer.sum.add(data);
    while !data.is_empty() {
        // A full block waits until it is known whether it is the last one.
        if packer.end - packer.done == block {
            packer.put(&mut View { data: window, start: 0, hash, links }, &mut parts, &mut out, false);
        }
        if packer.end == window.len() {
            let by = packer.done.saturating_sub(effort.window);
            window.copy_within(by.., 0);
            (packer.end, packer.done) = (packer.end - by, packer.done - by);
            packer.finder.move_back(by, [hash, links]);
        }
        let room = (block - (packer.end - packer.done)).min(window.len() - packer.end);
        let (now, later) = data.split_at(data.len().min(room));
        window[packer.end..][..now.len()].copy_from_slice(now);
        packer.end += now.len();
        data = later;
    }
    if mode == 2 || mode == 1 && packer.end > packer.done {
        packer.put(&mut View { data: window, start: 0, hash, links }, &mut parts, &mut out, mode == 2);
    }
    out
}

impl Packer {
    /// The parts of the memory.
    fn of(state: &mut [u8], effort: Effort) -> (&mut Packer, &mut [u8], [&mut [u32]; 2]) {
        let (packer, rest) = first::<Packer>(state);
        if packer.is_started == 0 {
            packer.is_started = 1;
            packer.finder.start(effort);
            packer.sum.start();
        }
        let [window, hashes, _] = effort.sizes();
        let (window, tables) = rest.split_at_mut(window);
        (packer, window, as_plain(tables).split_at_mut(hashes).into())
    }

    /// Packs what is there as a block.
    fn put(&mut self, view: &mut View, parts: &mut Parts, out: &mut Vec<u8>, is_last: bool) {
        let before = self.finder.repeats;
        (view.data, view.start) = (&view.data[..self.end], self.done);
        self.finder.run(view, parts);
        let data = &view.data[self.done..];
        if !write::put_block(out, data, &parts.letters, &parts.sequences, is_last, self.has_blocks == 0) {
            // Who reads a block that isn't packed learns no distances.
            self.finder.repeats = before;
        }
        (self.done, self.has_blocks) = (self.end, 1);
    }
}

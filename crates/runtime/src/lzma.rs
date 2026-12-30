//! Data in the formats of `xz`, without the headers around it: see `library/lzma.py`.
//!
//! The library keeps what this knows in a `bytearray`: a struct with numbers at the start, and the
//! bytes and tables behind it.

mod choice;
mod decode;
mod encode;
mod matches;
mod model;
mod range;

use crate::lists::List;
use crate::objects::Ref;
use crate::plain::{Plain, as_plain, first};
use crate::{Context, bytes};
use alloc::vec::Vec;
use decode::{End, Now};
use encode::{AHEAD, Encoder};
use model::Model;

// SAFETY: these are structs of integers and arrays of them.
unsafe impl Plain for State {}
// SAFETY: as above.
unsafe impl Plain for Model {}

/// What the program wants, see `_settings` in the library.
#[derive(Clone, Copy)]
#[repr(C)]
struct Options {
    /// The size of the dictionary: how far back matches can go.
    dictionary: usize,
    is_fast: u32,
    /// Whether there are no parts, but a mark for the end.
    is_older: u32,
    finder: u32,
    nice: u32,
    depth: u32,
    context: u32,
    letter_places: u32,
    places: u32,
}

impl Options {
    fn new(settings: &[i64]) -> Options {
        let mut settings = settings.iter().map(|&setting| setting as u32);
        let mut next = || settings.next().expect("the library gives all of them");
        Options {
            dictionary: next() as usize,
            is_fast: next(),
            is_older: next(),
            finder: next(),
            nice: next(),
            depth: next(),
            context: next(),
            letter_places: next(),
            places: next(),
        }
    }

    fn properties(&self) -> u8 {
        ((self.places * 5 + self.letter_places) * 9 + self.context) as u8
    }
}

/// What the encoder has read, and where the finder has seen it.
struct View<'v> {
    window: &'v [u8],
    hash: &'v mut [u32],
    links: &'v mut [u32],
}

#[repr(C)]
struct State {
    encoder: Encoder,
    /// How many of the bytes behind this are the window, and how many places the hashes have. As
    /// long as they are zero, nothing has started.
    window: usize,
    hashes: usize,
}

/// How many bytes the encoder needs to know behind the ones that it writes.
const BEHIND: usize = AHEAD + matches::LONGEST;

/// Bytes that stay in the window behind the finder: the dictionary, or a part that is written as it
/// is, and what the finder is ahead.
fn kept(options: &Options) -> usize {
    options.dictionary.max(1 << 16) + 2 * AHEAD
}

/// The sizes of the window, the ring, the table of hashes and the one of links. `expected` is the
/// size of the data, or negative if nobody knows it.
fn sizes(options: &Options, expected: i64) -> [usize; 4] {
    let Options { dictionary, finder, .. } = *options;
    let (window, ring) = match usize::try_from(expected) {
        Ok(size) => (size, dictionary.min(size) + 1),
        Err(_) => (kept(options) + dictionary / 2 + (1 << 19), dictionary + 1),
    };
    let [hashes, links] = matches::sizes(finder, dictionary, ring);
    [window.next_multiple_of(16), ring, hashes, links]
}

/// How large the `bytearray` has to be.
pub fn size(cx: &mut Context, settings: List, expected: i64) -> i64 {
    let [window, _, hashes, links] = sizes(&Options::new(settings.ints(cx)), expected);
    (size_of::<State>() + window + 4 * (hashes + links)) as i64
}

/// Compresses more data, and returns what is ready.
pub fn write(cx: &mut Context, state: List, settings: List, data: List, expected: i64, is_last: i64) -> Ref {
    let (settings, data) = (settings.ints(cx), data.bytes(cx));
    let out = compress(state.bytes_mut(cx), &Options::new(settings), data, expected, is_last != 0);
    bytes::fill(cx, out.len(), |room| {
        room.push(&out);
        true
    })
    .unwrap_or(Ref::NONE)
}

fn compress(state: &mut [u8], options: &Options, mut data: &[u8], expected: i64, is_last: bool) -> Vec<u8> {
    let (State { encoder, window, hashes }, rest) = first::<State>(state);
    if *hashes == 0 {
        let ring;
        [*window, ring, *hashes, _] = sizes(options, expected);
        encoder.start(*options, ring);
    }
    let (window, tables) = rest.split_at_mut(*window);
    let (hash, links) = as_plain(tables).split_at_mut(*hashes);
    let mut out = Vec::new();
    loop {
        let finder = &mut encoder.finder;
        if finder.end == window.len() && !data.is_empty() {
            // The encoder looks at the lowest bits of places, so these have to stay the same.
            let by = (finder.at - kept(options)) & !15;
            window.copy_within(by.., 0);
            finder.move_back(by);
        }
        let (now, later) = data.split_at(data.len().min(window.len() - finder.end));
        window[finder.end..][..now.len()].copy_from_slice(now);
        finder.end += now.len();
        let is_end = is_last && later.is_empty();
        finder.is_last = is_end.into();
        finder.limit = if is_end { finder.end } else { finder.end.saturating_sub(BEHIND) };
        encoder.run(&mut View { window, hash, links }, &mut out);
        data = later;
        if data.is_empty() {
            return out;
        }
    }
}

/// Decodes data, see [`decode::run`]. `numbers` says where it is, and `state` has the chances and
/// behind them the bytes so far, with room for more up to `until`. If `may_end` isn't zero, the mark
/// for the end is looked for behind the last byte, for which there has to be room.
pub fn read(cx: &mut Context, numbers: List, state: List, data: List, end: i64, until: i64, may_end: i64) -> i64 {
    let source = &data.bytes(cx)[..end as usize];
    let &[at, to, known, left, range, code, size, properties] = numbers.ints(cx).as_array().expect("there are eight");
    let mut now = Now {
        at: at as usize,
        to: to as usize,
        known: known as usize,
        left: left as usize,
        range: range as u32,
        code: code as u32,
    };
    let (model, out) = first::<Model>(state.bytes_mut(cx));
    if let Ok(properties) = u32::try_from(properties) {
        model.reset(properties % 9, properties / 9 % 5, properties / 45);
    }
    let mut result = decode::run(model, &mut now, source, out, until as usize, size as usize);
    if result == End::Full
        && may_end != 0
        && decode::ends(model, &mut now, source, &mut out[..=until as usize], size as usize)
    {
        result = End::Mark;
    }
    let Now { at, to, known, left, range, code } = now;
    let all = [at, to, known, left, range as usize, code as usize, size as usize].map(|number| number as i64);
    numbers.numbers_mut(cx)[..7].copy_from_slice(&all);
    numbers.numbers_mut(cx)[7] = -1;
    result as i64
}

/// How many bytes the decoder needs before the ones that it writes.
pub fn head(_: &mut Context) -> i64 {
    size_of::<Model>() as i64
}

/// The difference of each byte to one before it, or the bytes for such differences. `before` has the
/// bytes in front of the data, as many as the distance is.
pub fn delta(cx: &mut Context, data: List, before: List, is_back: i64) -> Ref {
    let (data, before) = (data.bytes(cx), before.bytes(cx));
    bytes::new(cx, data.len(), |out| {
        for (at, &byte) in data.iter().enumerate() {
            let other = match at.checked_sub(before.len()) {
                None => before[at],
                Some(place) if is_back != 0 => out[place],
                Some(place) => data[place],
            };
            out[at] = if is_back != 0 { byte.wrapping_add(other) } else { byte.wrapping_sub(other) };
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checksums;
    use alloc::format;

    /// Words that come again, with other bytes between them.
    fn data(size: usize) -> Vec<u8> {
        let (mut seed, mut out) = (1u32, Vec::new());
        while out.len() < size {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let word = seed >> 16;
            match word % 16 {
                0 => out.push((word >> 4) as u8),
                _ => out.extend_from_slice(format!("word{} ", word % 97).as_bytes()),
            }
        }
        out.truncate(size);
        out
    }

    /// Zeros that are aligned like the memory of a `bytearray`.
    fn aligned(room: &mut Vec<u8>, size: usize) -> &mut [u8] {
        room.resize(size + 16, 0);
        let start = room.as_ptr().align_offset(16);
        &mut room[start..start + size]
    }

    fn pack(options: &Options, data: &[u8], step: usize, expected: i64) -> Vec<u8> {
        let ([window, _, hashes, links], mut room) = (sizes(options, expected), Vec::new());
        let state = aligned(&mut room, size_of::<State>() + window + 4 * (hashes + links));
        let mut out: Vec<u8> =
            data.chunks(step).flat_map(|part| compress(state, options, part, expected, false)).collect();
        out.extend(compress(state, options, &[], expected, true));
        out
    }

    /// Reads data with a mark at its end.
    fn unpack(settings: &[i64], packed: &[u8], room: usize) -> (End, u32, Vec<u8>) {
        let mut memory = Vec::new();
        let (model, out) = first::<Model>(aligned(&mut memory, size_of::<Model>() + room + 32));
        let [dictionary, .., context, letter_places, places] = settings else { unreachable!() };
        model.reset(*context as u32, *letter_places as u32, *places as u32);
        let code = packed[1..5].iter().fold(0, |code, &byte| code << 8 | u32::from(byte));
        let mut now = Now { at: 5, to: 0, known: 0, left: 0, range: u32::MAX, code };
        let end = decode::run(model, &mut now, packed, out, room, *dictionary as usize);
        (end, now.code, out[..now.to].to_vec())
    }

    /// The same bytes as those of `liblzma` 5.8, whether the data comes at once or in pieces.
    #[test]
    fn packs_like_others() {
        let data = data(60000);
        for (settings, size, sum) in [
            ([262144, 1, 0, 3, 128, 4, 3, 0, 2], 13978, 0x549b_d577),
            ([65536, 1, 0, 4, 273, 48, 3, 0, 2], 13509, 0xe949_822b),
            ([65536, 0, 0, 20, 64, 0, 3, 0, 2], 11452, 0x04c9_bd86),
            ([4096, 0, 0, 18, 273, 8, 0, 2, 0], 12531, 0x055a_7168),
            ([32768, 0, 0, 19, 24, 0, 4, 0, 1], 11239, 0x1ebb_4244),
            ([65536, 0, 1, 20, 64, 0, 3, 0, 2], 11451, 0xb899_1b03),
            ([16384, 1, 1, 4, 32, 2, 1, 3, 4], 14528, 0x9c3e_47ea),
        ] {
            let options = Options::new(&settings);
            for (step, expected) in [(data.len(), data.len() as i64), (7777, -1)] {
                let packed = pack(&options, &data, step, expected);
                assert_eq!((packed.len(), checksums::crc32(0, &packed)), (size, sum), "{settings:?}");
                if options.is_older != 0 {
                    let (end, code, found) = unpack(&settings, &packed, data.len() + 1);
                    assert!(end == End::Mark && code == 0 && found == data);
                }
            }
        }
    }

    /// Data that is damaged ends in some way, and never outside of the memory.
    #[test]
    fn reads_damaged_data() {
        let (settings, data) = ([4096, 1, 1, 4, 32, 2, 3, 0, 2], data(3000));
        let packed = pack(&Options::new(&settings), &data, data.len(), -1);
        for at in 5..packed.len() {
            let mut damaged = packed.clone();
            damaged[at] ^= 1 << (at % 8);
            let (end, code, found) = unpack(&settings, &damaged, 4000);
            assert!(end != End::Mark || code != 0 || found != data);
            let (end, _, found) = unpack(&settings, &packed[..at], 4000);
            assert!(end == End::Short && data.starts_with(&found));
        }
    }
}

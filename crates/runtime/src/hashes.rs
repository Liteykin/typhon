//! The hash functions of `hashlib`.
//!
//! The state of an unfinished hash is in a `bytearray`, so a program can add bytes piece by piece,
//! and copy the state at any time.

mod blake;
#[allow(unsafe_code)]
mod fast;
mod keccak;
mod older;
pub mod passwords;
mod sha;

use crate::Context;
use crate::lists::List;
use core::array;

/// The number of each function in `library/hashlib.py`.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Md5,
    Sha1,
    Sha224,
    Sha256,
    Sha384,
    Sha512,
    Sha512Part224,
    Sha512Part256,
    Ripemd160,
    Sm3,
    /// MD5 and SHA-1 behind each other. MD5 has the lower half of each word, SHA-1 the upper one.
    Md5Sha1,
    Blake2b,
    Blake2s,
    /// SHA-3 and SHAKE, with the size of their blocks and the byte after the data.
    Sponge {
        block: u8,
        end: u8,
    },
}

/// The largest state: its size so far, and the 25 lanes of SHA-3. The others have eight words and
/// the start of a block there.
const SIZE: usize = 208;
const WORDS: usize = 64;
/// Where BLAKE2 has its `last_node`.
const IS_LAST: usize = SIZE - 9;

/// Which function it is, known already here or only while the program runs.
trait Known: Copy {
    fn kind(self) -> Kind;
}

impl Known for Kind {
    fn kind(self) -> Kind {
        self
    }
}

/// The function with this number, or another one that only starts in another way.
#[derive(Clone, Copy)]
struct Fixed<const NUMBER: i64>;

impl<const NUMBER: i64> Known for Fixed<NUMBER> {
    fn kind(self) -> Kind {
        Kind::new(NUMBER)
    }
}

/// One of SHA-3 and SHAKE by its number.
#[derive(Clone, Copy)]
struct Sponge(i64);

impl Known for Sponge {
    fn kind(self) -> Kind {
        Kind::sponge(self.0)
    }
}

#[derive(Clone, Copy)]
struct State<K> {
    known: K,
    /// The number of bytes so far.
    length: u64,
    bytes: [u8; SIZE - 8],
}

impl Kind {
    fn new(number: i64) -> Kind {
        match number {
            0 => Kind::Md5,
            1 => Kind::Sha1,
            2 => Kind::Sha224,
            3 => Kind::Sha256,
            4 => Kind::Sha384,
            5 => Kind::Sha512,
            6..=11 => Kind::sponge(number),
            12 => Kind::Blake2b,
            13 => Kind::Blake2s,
            14 => Kind::Sha512Part224,
            15 => Kind::Sha512Part256,
            16 => Kind::Ripemd160,
            17 => Kind::Sm3,
            _ => Kind::Md5Sha1,
        }
    }

    fn sponge(number: i64) -> Kind {
        let (block, end) = match number {
            6 => (144, 6),
            7 => (136, 6),
            8 => (104, 6),
            9 => (72, 6),
            10 => (168, 0x1f),
            _ => (136, 0x1f),
        };
        Kind::Sponge { block, end }
    }

    fn block(self) -> usize {
        match self {
            Kind::Sha384 | Kind::Sha512 | Kind::Sha512Part224 | Kind::Sha512Part256 | Kind::Blake2b => 128,
            Kind::Sponge { block, .. } => block.into(),
            _ => 64,
        }
    }

    fn is_blake(self) -> bool {
        matches!(self, Kind::Blake2b | Kind::Blake2s)
    }

    fn is_little(self) -> bool {
        self.is_blake() || matches!(self, Kind::Md5 | Kind::Ripemd160)
    }

    /// Mixes whole blocks into the words of a state, whose data has this length with them. It has
    /// all functions in it, so only what knows the kind while compiling gets rid of the others.
    #[inline(always)]
    fn add(self, words: &mut [u64; 8], blocks: &[u8], length: u64) {
        match self {
            Kind::Md5 => older::md5(words, blocks.as_chunks().0),
            Kind::Sha1 => sha::sha1(words, blocks.as_chunks().0),
            Kind::Sha224 | Kind::Sha256 => sha::sha256(words, blocks.as_chunks().0),
            Kind::Ripemd160 => older::ripemd160(words, blocks.as_chunks().0),
            Kind::Sm3 => older::sm3(words, blocks.as_chunks().0),
            Kind::Md5Sha1 => {
                let mut upper = words.map(|word| word >> 32);
                older::md5(words, blocks.as_chunks().0);
                sha::sha1(&mut upper, blocks.as_chunks().0);
                words.iter_mut().zip(upper).for_each(|(word, upper)| *word |= upper << 32);
            }
            Kind::Blake2b | Kind::Blake2s => {
                let before = length - blocks.len() as u64;
                let add = if self == Kind::Blake2b { blake::big } else { blake::small };
                for (block, end) in blocks.chunks_exact(self.block()).zip(1..) {
                    add(words, block, before + end * block.len() as u64, [0; 2]);
                }
            }
            _ => sha::sha512(words, blocks.as_chunks().0),
        }
    }

    /// Writes what stands behind the last bytes of data with this length, and returns where it ends.
    fn pad(self, last: &mut [u8; 256], length: u64) -> usize {
        let block = self.block();
        let there = length as usize % block;
        last[there] = 0x80;
        let size = if there + 1 + block / 8 > block { 2 * block } else { block };
        let bits = length.wrapping_mul(8);
        last[size - 8..size].copy_from_slice(&if self.is_little() { bits.to_le_bytes() } else { bits.to_be_bytes() });
        size
    }

    /// Writes the words of the state as the result.
    fn show(self, words: [u64; 8], result: &mut [u8]) {
        let size = self.block() / 16;
        for (place, word) in result.chunks_mut(size).zip(words) {
            match self.is_little() {
                true => place.copy_from_slice(&word.to_le_bytes()[..place.len()]),
                false => place.copy_from_slice(&word.to_be_bytes()[8 - size..][..place.len()]),
            }
        }
    }

    fn start(self) -> [u64; 8] {
        let roots = |from: usize| array::from_fn(|index| sha::ROOTS[from + index]);
        match self {
            Kind::Md5 | Kind::Sha1 | Kind::Ripemd160 => {
                [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476, 0xc3d2_e1f0, 0, 0, 0]
            }
            Kind::Sha224 => roots(8).map(|root: u64| root & 0xffff_ffff),
            Kind::Sha256 | Kind::Blake2s => roots(0).map(|root: u64| root >> 32),
            Kind::Sha384 => roots(8),
            Kind::Sha512 | Kind::Blake2b => roots(0),
            Kind::Sha512Part224 => sha::PART_224,
            Kind::Sha512Part256 => sha::PART_256,
            Kind::Sm3 => older::SM3,
            // Both begin with the same words.
            Kind::Md5Sha1 => Kind::Sha1.start().map(|word| word << 32 | word),
            Kind::Sponge { .. } => [0; 8],
        }
    }
}

/// Runs `add` for a function that works with 32 bits.
fn small(words: &mut [u64; 8], add: impl FnOnce(&mut [u32; 8])) {
    let mut half = words.map(|word| word as u32);
    add(&mut half);
    *words = half.map(u64::from);
}

/// The words of a block.
fn words<W, const BYTES: usize, const COUNT: usize>(block: &[u8], read: fn([u8; BYTES]) -> W) -> [W; COUNT] {
    let all = block.as_chunks().0;
    array::from_fn(|at| read(all[at]))
}

impl<K: Known> State<K> {
    fn new(known: K) -> State<K> {
        let mut now = State { known, length: 0, bytes: [0; SIZE - 8] };
        now.set_words(known.kind().start());
        now
    }

    fn kind(&self) -> Kind {
        self.known.kind()
    }

    /// The start for results of this size. Only BLAKE2 has several sizes, and wants to know it.
    fn plain(known: K, size: usize) -> State<K> {
        let mut now = State::new(known);
        if now.kind().is_blake() {
            now.mix(&[size as u8, 0, 1, 1]);
        }
        now
    }

    /// Mixes parameters into the start.
    fn mix(&mut self, parameters: &[u8]) {
        let mut words = self.words();
        for (word, bytes) in words.iter_mut().zip(parameters.chunks(self.kind().block() / 16)) {
            *word ^= bytes.iter().rev().fold(0, |all, &byte| all << 8 | u64::from(byte));
        }
        self.set_words(words);
    }

    /// Reads such a `bytearray`.
    fn read(known: K, bytes: &[u8]) -> State<K> {
        let (length, bytes) = bytes.split_first_chunk().expect("the library made it");
        State { known, length: u64::from_ne_bytes(*length), bytes: *bytes.first_chunk().expect("the library made it") }
    }

    fn write(&self, bytes: &mut [u8]) {
        let (length, bytes) = bytes.split_at_mut(8);
        length.copy_from_slice(&self.length.to_ne_bytes());
        bytes.copy_from_slice(&self.bytes);
    }

    fn words(&self) -> [u64; 8] {
        words(&self.bytes, u64::from_ne_bytes)
    }

    fn set_words(&mut self, words: [u64; 8]) {
        self.bytes.as_chunks_mut().0.iter_mut().zip(words).for_each(|(to, word)| *to = word.to_ne_bytes());
    }

    /// How many bytes there are that aren't mixed in yet. BLAKE2 keeps its last block until the end.
    fn rest(&self) -> usize {
        let block = self.kind().block();
        match self.kind().is_blake() && self.length > 0 {
            true => (self.length as usize - 1) % block + 1,
            false => self.length as usize % block,
        }
    }

    fn take(&mut self, mut data: &[u8]) {
        if let Kind::Sponge { .. } = self.kind() {
            return self.soak(data);
        }
        let (block, there) = (self.kind().block(), self.rest());
        let kept = usize::from(self.kind().is_blake());
        if there + data.len() < block + kept {
            return self.keep(data, there);
        }
        if there > 0 {
            let first = data.split_off(..block - there).expect("there is more");
            let mut full: [u8; 128] = *self.bytes[WORDS..].first_chunk().expect("there is room for a block");
            full[there..block].copy_from_slice(first);
            self.add(&full[..block], first.len());
        }
        let whole = (data.len() - kept) / block * block;
        let blocks = data.split_off(..whole).expect("it isn't longer");
        self.add(blocks, whole);
        self.keep(data, 0);
    }

    /// Keeps bytes that don't fill a block.
    fn keep(&mut self, data: &[u8], at: usize) {
        self.bytes[WORDS + at..][..data.len()].copy_from_slice(data);
        self.length = self.length.wrapping_add(data.len() as u64);
    }

    /// Mixes in whole blocks. So many of their bytes are new.
    fn add(&mut self, blocks: &[u8], new: usize) {
        self.length = self.length.wrapping_add(new as u64);
        let mut words = self.words();
        self.kind().add(&mut words, blocks, self.length);
        self.set_words(words);
    }

    /// Adds bytes to the state of SHA-3, which goes over the lanes themselves.
    fn soak(&mut self, mut data: &[u8]) {
        let (block, there) = (self.kind().block(), self.rest());
        self.length = self.length.wrapping_add(data.len() as u64);
        let mut lanes: [u64; 25] = words(&self.bytes, u64::from_ne_bytes);
        let first = data.split_off(..data.len().min(block - there)).expect("it isn't longer");
        soak(&mut lanes, first, there);
        if there + first.len() == block {
            keccak::mix(&mut lanes);
        }
        let blocks = data.chunks_exact(block);
        let rest = blocks.remainder();
        blocks.for_each(|block| keccak::add(&mut lanes, block));
        soak(&mut lanes, rest, 0);
        self.bytes.as_chunks_mut().0.iter_mut().zip(lanes).for_each(|(to, lane)| *to = lane.to_ne_bytes());
    }

    /// Adds the padding, and writes the result.
    fn end(mut self, result: &mut [u8]) {
        if self.kind() == Kind::Md5Sha1 {
            let (first, second) = result.split_at_mut(16);
            let State { length, bytes, .. } = self;
            State { known: Fixed::<0>, length, bytes }.end(first);
            self.set_words(self.words().map(|word| word >> 32));
            return State { known: Fixed::<1>, length, bytes: self.bytes }.end(second);
        }
        let (block, there) = (self.kind().block(), self.rest());
        if let Kind::Sponge { end, .. } = self.kind() {
            let mut lanes: [u64; 25] = words(&self.bytes, u64::from_ne_bytes);
            soak(&mut lanes, &[end], there);
            soak(&mut lanes, &[0x80], block - 1);
            for part in result.chunks_mut(block) {
                keccak::mix(&mut lanes);
                let bytes = lanes.into_iter().flat_map(u64::to_le_bytes);
                part.iter_mut().zip(bytes).for_each(|(to, byte)| *to = byte);
            }
            return;
        }
        let mut last = [0; 256];
        last[..there].copy_from_slice(&self.bytes[WORDS..][..there]);
        if self.kind().is_blake() {
            let ends = [u64::MAX, if self.bytes[IS_LAST] > 0 { u64::MAX } else { 0 }];
            let (mut words, length) = (self.words(), self.length);
            match self.kind() {
                Kind::Blake2b => blake::big(&mut words, &last[..block], length, ends),
                _ => blake::small(&mut words, &last[..block], length, ends),
            }
            self.set_words(words);
        } else {
            let size = self.kind().pad(&mut last, self.length);
            self.add(&last[..size], 0);
        }
        self.kind().show(self.words(), result);
    }
}

/// Adds bytes to the lanes of SHA-3 from some place on.
fn soak(lanes: &mut [u64; 25], bytes: &[u8], at: usize) {
    for (at, &byte) in (at..).zip(bytes) {
        lanes[at / 8] ^= u64::from(byte) << (at % 8 * 8);
    }
}

/// Starts a new state. Only BLAKE2 has parameters.
pub fn start(cx: &mut Context, kind: i64, to: List, parameters: List) {
    let mut now = State::new(Kind::new(kind));
    now.mix(parameters.bytes(cx));
    now.write(to.bytes_mut(cx));
}

/// Adds bytes to a state, or writes the result for both if there is a place for it.
fn run<K: Known>(cx: &mut Context, known: K, state: List, data: List, result: List) {
    let mut now = State::read(known, state.bytes(cx));
    now.take(data.bytes(cx));
    match result.bytes(cx).is_empty() {
        true => now.write(state.bytes_mut(cx)),
        false => now.end(result.bytes_mut(cx)),
    }
}

/// One routine for each function, so that a program only has those that it can use.
macro_rules! functions {
    ($($name:ident = $known:expr;)*) => {
        $(pub fn $name(cx: &mut Context, kind: i64, state: List, data: List, result: List) {
            run(cx, $known(kind), state, data, result);
        })*
    };
}

functions! {
    md5 = |_| Fixed::<0>;
    sha1 = |_| Fixed::<1>;
    sha256 = |_| Fixed::<3>;
    sha512 = |_| Fixed::<5>;
    sha3 = Sponge;
    blake2b = |_| Fixed::<12>;
    blake2s = |_| Fixed::<13>;
    ripemd160 = |_| Fixed::<16>;
    sm3 = |_| Fixed::<17>;
    md5_sha1 = |_| Fixed::<18>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::string::String;
    use alloc::vec::Vec;

    /// Not every Python has these, so no program can compare them with it.
    #[test]
    fn hashes_of_few_libraries() {
        let data: Vec<u8> = (0..1280).map(|at| at as u8).collect();
        for (kind, size, wanted) in [
            (Kind::Ripemd160, 0, "9c1185a5c5e9fc54612808977ee8f548b2258d31"),
            (Kind::Ripemd160, 3, "6d8d360567ac2cc8c4ec11deede0adcacdda388a"),
            (Kind::Ripemd160, 55, "3c86963b3ff646a65ae42996e9664c747cc7e5e6"),
            (Kind::Ripemd160, 56, "ebdd79cfd4fd9949ef8089673d2620427f487cfb"),
            (Kind::Ripemd160, 64, "2581f5e9f957b44b0fa24d31996de47409dd1e0f"),
            (Kind::Ripemd160, 1280, "7d9db3ac9355aab2aed928ba9be2c3bf0e8c9d48"),
            (Kind::Sm3, 0, "1ab21d8355cfa17f8e61194831e81a8f22bec8c728fefb747ed035eb5082aa2b"),
            (Kind::Sm3, 3, "d18c17ef9f985ba361f06b599a1ec3cae9bd5de6967cac33944e5f8b67b6dcc2"),
            (Kind::Sm3, 55, "a79cf9dcee3404abf7f769698201647fd9d3ff61d629d0f58bb4b5579a427db8"),
            (Kind::Sm3, 56, "62f7363b15f4de76dd925c493b9d6d00d4ba0ef2a1f334c1d0f13b293aeb40d1"),
            (Kind::Sm3, 64, "93566f236d157aae078d1ddb5cebdbba1520b5142e22a8915564345ba2ae1d63"),
            (Kind::Sm3, 1280, "b6cc0a441e5b27feabdc182eeecd50003afa7d8011c54ea088c3f52f734feaf9"),
            (Kind::Md5Sha1, 0, "d41d8cd98f00b204e9800998ecf8427eda39a3ee5e6b4b0d3255bfef95601890afd80709"),
            (Kind::Md5Sha1, 3, "b95f67f61ebb03619622d798f45fc2d30c7a623fd2bbc05b06423be359e4021d36e721ad"),
            (Kind::Md5Sha1, 55, "6912ee65fff2d9f9ce2508cddf8bcda08ae2d46729cfe68ff927af5eec9c7d1b66d65ac2"),
            (Kind::Md5Sha1, 56, "51fdd1acda72405dfdfa03fcb85896d7636e2ec698dac903498e648bd2f3af641d3c88cb"),
            (Kind::Md5Sha1, 64, "b2d3f56bc197fd985d5965079b5e7148c6138d514ffa2135bfce0ed0b8fac65669917ec7"),
            (Kind::Md5Sha1, 1280, "82829f1f3f2bb0f18b25f278e5bba8bde37a04cb2353309f5cff4ee036cfb91a5e31cefd"),
        ] {
            let mut result = [0; 36];
            let result = &mut result[..wanted.len() / 2];
            // It is the same if the data comes in pieces.
            for piece in [1, 7, 64, 2000] {
                let mut now = State::new(kind);
                data[..size].chunks(piece).for_each(|data| now.take(data));
                now.end(result);
                assert_eq!(result.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), wanted);
            }
        }
    }
}

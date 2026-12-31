//! What makes keys from passwords: PBKDF2 and scrypt.

use super::{Kind, State, words};
use crate::Context;
use crate::bytes;
use crate::lists::{self, List};
use crate::objects::Ref;
use alloc::vec::Vec;
use core::array;

/// The size of the largest hash.
const LARGEST: usize = 64;

/// A hash with a key: the inner and the outer one, after the key alone.
struct Keyed {
    inner: State<Kind>,
    outer: State<Kind>,
    /// The size of the results.
    size: usize,
}

impl Keyed {
    fn new(kind: Kind, size: usize, key: &[u8]) -> Keyed {
        let block = kind.block();
        let mut start = [0; 168];
        match key.len() <= block {
            true => start[..key.len()].copy_from_slice(key),
            false => hash(State::plain(kind, size), &[key], &mut start[..size]),
        }
        let with = |byte: u8| {
            let mut state = State::plain(kind, size);
            state.take(&start.map(|key| key ^ byte)[..block]);
            state
        };
        Keyed { inner: with(0x36), outer: with(0x5c), size }
    }

    /// The hash of some parts, one after the other.
    fn of(&self, parts: &[&[u8]]) -> [u8; LARGEST] {
        let (mut inner, mut result) = ([0; LARGEST], [0; LARGEST]);
        hash(self.inner, parts, &mut inner[..self.size]);
        hash(self.outer, &[&inner[..self.size]], &mut result[..self.size]);
        result
    }

    /// Whether the state is only words, into which blocks with a padding behind the data are mixed.
    fn has_blocks(&self) -> bool {
        !matches!(self.inner.known, Kind::Sponge { .. } | Kind::Blake2b | Kind::Blake2s | Kind::Md5Sha1)
    }

    /// PBKDF2: a key of any size, for which `rounds` hashes were made for each part.
    fn stretch(&self, salt: &[u8], rounds: i64, key: &mut [u8]) {
        for (part, number) in key.chunks_mut(self.size).zip(1u32..) {
            let mut last = self.of(&[salt, &number.to_be_bytes()]);
            let mut all = last;
            let mut add = |last: &[u8]| all = array::from_fn(|at| all[at] ^ last[at]);
            if self.has_blocks() {
                // Each round hashes data of the same size, so what stands behind it doesn't change.
                let (kind, mut block) = (self.inner.known, [0; 256]);
                let end = kind.pad(&mut block, (kind.block() + self.size) as u64);
                block[..self.size].copy_from_slice(&last[..self.size]);
                for _ in 1..rounds {
                    for state in [&self.inner, &self.outer] {
                        let mut words = state.words();
                        kind.add(&mut words, &block[..end], 0);
                        kind.show(words, &mut block[..self.size]);
                    }
                    add(&block[..LARGEST]);
                }
            } else {
                for _ in 1..rounds {
                    last = self.of(&[&last[..self.size]]);
                    add(&last);
                }
            }
            part.copy_from_slice(&all[..part.len()]);
        }
    }
}

fn hash(mut state: State<Kind>, parts: &[&[u8]], result: &mut [u8]) {
    parts.iter().for_each(|part| state.take(part));
    state.end(result);
}

/// Four rows of four numbers, each row a diagonal of Salsa's square. So the rows are what gets
/// added, and the processor can do that for four numbers at once.
type Block = [[u32; 4]; 4];

/// The place of each of these numbers in the square.
const DIAGONALS: [[usize; 4]; 4] = [[0, 5, 10, 15], [4, 9, 14, 3], [8, 13, 2, 7], [12, 1, 6, 11]];

/// Eight rounds of Salsa20.
fn salsa(block: &mut Block) {
    let old = *block;
    let [mut a, mut b, mut c, mut d] = old;
    let mix = |to: [u32; 4], x: [u32; 4], y: [u32; 4], turn: u32| -> [u32; 4] {
        array::from_fn(|at| to[at] ^ x[at].wrapping_add(y[at]).rotate_left(turn))
    };
    // The columns first and then the rows, for which the diagonals change their places.
    for _ in 0..8 {
        b = mix(b, a, d, 7);
        c = mix(c, b, a, 9);
        d = mix(d, c, b, 13);
        a = mix(a, d, c, 18);
        (b, c, d) = ([d[1], d[2], d[3], d[0]], [c[2], c[3], c[0], c[1]], [b[3], b[0], b[1], b[2]]);
    }
    for (new, (row, old)) in block.iter_mut().zip([a, b, c, d].into_iter().zip(old)) {
        *new = array::from_fn(|at| row[at].wrapping_add(old[at]));
    }
}

fn xor(to: &mut [Block], other: &[Block]) {
    for (to, other) in to.as_flattened_mut().iter_mut().zip(other.as_flattened()) {
        *to = array::from_fn(|at| to[at] ^ other[at]);
    }
}

/// Mixes all blocks with each other. The even ones go to the front, the odd ones behind them.
fn mix(from: &[Block], to: &mut [Block]) {
    let mut last = from[from.len() - 1];
    let half = from.len() / 2;
    for (at, block) in from.iter().enumerate() {
        xor(array::from_mut(&mut last), array::from_ref(block));
        salsa(&mut last);
        to[at / 2 + at % 2 * half] = last;
    }
}

/// The part of scrypt that needs memory: writes many versions of a chunk, and mixes them again in
/// an order that nobody knows before.
fn fill(chunk: &mut [u8], memory: &mut [Block], count: usize) {
    let size = chunk.len() / 64;
    let (now, memory) = memory.split_at_mut(size);
    let (next, versions) = memory.split_at_mut(size);
    for (block, bytes) in now.iter_mut().zip(chunk.as_chunks::<64>().0) {
        let square: [u32; 16] = words(bytes, u32::from_le_bytes);
        *block = DIAGONALS.map(|row| row.map(|place| square[place]));
    }
    for version in versions.chunks_exact_mut(size) {
        version.copy_from_slice(now);
        mix(version, now);
    }
    for _ in 0..count {
        let place = now[size - 1][0][0] as usize % count;
        xor(now, &versions[place * size..][..size]);
        next.copy_from_slice(now);
        mix(next, now);
    }
    for (block, bytes) in now.iter().zip(chunk.as_chunks_mut::<64>().0) {
        for (&place, word) in DIAGONALS.as_flattened().iter().zip(block.as_flattened()) {
            bytes[4 * place..][..4].copy_from_slice(&word.to_le_bytes());
        }
    }
}

/// `pbkdf2_hmac`, with the number of the hash and the size of its results.
pub fn stretch(cx: &mut Context, kind: i64, sized: i64, password: List, salt: List, rounds: i64, size: i64) -> Ref {
    let keyed = Keyed::new(Kind::new(kind), sized as usize, password.bytes(cx));
    let salt = salt.bytes(cx);
    bytes::new(cx, size as usize, |key| keyed.stretch(salt, rounds, key))
}

/// `scrypt`, with `count` versions of `parallel` chunks, each of `blocks` times 128 bytes.
pub fn scrypt(cx: &mut Context, password: List, salt: List, count: i64, blocks: i64, parallel: i64, size: i64) -> Ref {
    let keyed = Keyed::new(Kind::Sha256, 32, password.bytes(cx));
    let (count, chunk) = (count as usize, 128 * blocks as usize);
    let (mut chunks, mut memory) = (Vec::new(), Vec::new());
    let versions = (count + 2) * (chunk / 64);
    if chunks.try_reserve_exact(chunk * parallel as usize).is_err() || memory.try_reserve_exact(versions).is_err() {
        return lists::too_much(cx);
    }
    chunks.resize(chunk * parallel as usize, 0);
    memory.resize(versions, Block::default());
    keyed.stretch(salt.bytes(cx), 1, &mut chunks);
    chunks.chunks_exact_mut(chunk).for_each(|chunk| fill(chunk, &mut memory, count));
    bytes::new(cx, size as usize, |key| keyed.stretch(&chunks, 1, key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::string::String;

    /// The first ways only mix blocks, the others use the whole state.
    #[test]
    fn keys_of_all_kinds() {
        for (kind, size, wanted) in [
            (Kind::Md5, 16, "f6acd4bda3e4d3d831a5f61da9ca9d5c3877566e979f4928778d81be4f2e9433a31043bbf3945c35"),
            (Kind::Ripemd160, 20, "9ca4d509610a8b37dcf0f67242c5dce427aba359131da62169c0a7e6280f8455763db3bbd875de6a"),
            (Kind::Sm3, 32, "f2a075c888a5188892c4860f9b33ad24a7fd5c5685b6f7a6bc12f76e2cd732e26b04243840242693"),
            (Kind::Sha256, 32, "ad35240ac683febfaf3cd49d845473fbbbaa2437f5f82d5a415ae00ac76c6bfccf9a9b8d6d2fe4a1"),
            (Kind::Sha512, 64, "b6b07cb2cebf4ad84468391a543824fccffe0e0769dbe6bddf10a65673c4b648e612d44918f9ce9a"),
            (Kind::Md5Sha1, 36, "0b27d100f7b897d89d0dd9db83ff858e465dd092df3192521f51bf677757dd997ddbb530db9d0fa4"),
            (Kind::new(7), 32, "6677065466c97fdef1c15ae8d95020ca948334f53eceeafc6115ddf405f6d6a4f75ba13a75082d8d"),
        ] {
            let mut key = [0; 40];
            Keyed::new(kind, size, b"password").stretch(b"salt", 3, &mut key);
            assert_eq!(key.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), wanted);
        }
    }
}

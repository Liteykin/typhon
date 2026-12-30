//! The hash functions of `hashlib`.
//!
//! The state of an unfinished hash is in a `bytearray`, so a program can add bytes piece by piece,
//! and copy the state at any time.

use crate::Context;
use crate::bytes;
use crate::lists::List;
use crate::objects::Ref;
use core::array;

/// The size of the largest block, which is that of SHA-512.
const BLOCK: usize = 128;

#[derive(Clone, Copy)]
struct State {
    /// The number of bytes so far.
    length: u64,
    words: [u64; 8],
    /// The bytes that don't fill a block yet.
    rest: [u8; BLOCK],
}

/// The number of each function in `library/hashlib.py`.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Md5,
    Sha1,
    Sha224,
    Sha256,
    Sha384,
    Sha512,
}

impl Kind {
    fn new(number: i64) -> Kind {
        [Kind::Md5, Kind::Sha1, Kind::Sha224, Kind::Sha256, Kind::Sha384, Kind::Sha512][number as usize]
    }

    fn block(self) -> usize {
        if matches!(self, Kind::Sha384 | Kind::Sha512) { BLOCK } else { BLOCK / 2 }
    }

    /// The size of the result in bytes.
    fn size(self) -> usize {
        match self {
            Kind::Md5 => 16,
            Kind::Sha1 => 20,
            Kind::Sha224 => 28,
            Kind::Sha256 => 32,
            Kind::Sha384 => 48,
            Kind::Sha512 => 64,
        }
    }

    fn start(self) -> [u64; 8] {
        let roots = |from: usize| core::array::from_fn(|index| ROOTS[from + index]);
        match self {
            Kind::Md5 | Kind::Sha1 => [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476, 0xc3d2_e1f0, 0, 0, 0],
            Kind::Sha224 => roots(8).map(|root: u64| root & 0xffff_ffff),
            Kind::Sha256 => roots(0).map(|root: u64| root >> 32),
            Kind::Sha384 => roots(8),
            Kind::Sha512 => roots(0),
        }
    }

    fn add(self, words: &mut [u64; 8], block: &[u8]) {
        match self {
            Kind::Md5 => small(words, |words| md5(words, block)),
            Kind::Sha1 => small(words, |words| sha1(words, block)),
            Kind::Sha224 | Kind::Sha256 => small(words, |words| sha256(words, block)),
            Kind::Sha384 | Kind::Sha512 => sha512(words, block),
        }
    }
}

/// Runs `add` for a function that works with 32 bits.
fn small(words: &mut [u64; 8], add: impl FnOnce(&mut [u32; 8])) {
    let mut half = words.map(|word| word as u32);
    add(&mut half);
    *words = half.map(u64::from);
}

impl State {
    /// Reads such a `bytearray`: the numbers, and then the rest.
    fn read(bytes: &[u8]) -> State {
        let (numbers, rest) = bytes.split_last_chunk().expect("the library made it");
        let mut numbers = numbers.as_chunks().0.iter().map(|&number| u64::from_ne_bytes(number));
        let mut next = || numbers.next().expect("the library made it");
        State { length: next(), words: array::from_fn(|_| next()), rest: *rest }
    }

    fn write(&self, bytes: &mut [u8]) {
        let (numbers, rest) = bytes.split_last_chunk_mut().expect("the library made it");
        let all = [self.length].into_iter().chain(self.words);
        numbers.as_chunks_mut().0.iter_mut().zip(all).for_each(|(to, number)| *to = number.to_ne_bytes());
        *rest = self.rest;
    }

    fn take(&mut self, kind: Kind, mut data: &[u8]) {
        let block = kind.block();
        let there = self.length as usize % block;
        self.length = self.length.wrapping_add(data.len() as u64);
        if there > 0 {
            let count = data.len().min(block - there);
            self.rest[there..there + count].copy_from_slice(&data[..count]);
            data = &data[count..];
            if there + count < block {
                return;
            }
            kind.add(&mut self.words, &self.rest[..block]);
        }
        let blocks = data.chunks_exact(block);
        let rest = blocks.remainder();
        blocks.for_each(|data| kind.add(&mut self.words, data));
        self.rest[..rest.len()].copy_from_slice(rest);
    }

    /// Adds the padding with the total length, and writes the result.
    fn end(mut self, kind: Kind, result: &mut [u8]) {
        let (block, bits) = (kind.block(), self.length.wrapping_mul(8));
        let there = self.length as usize % block;
        self.rest[there] = 0x80;
        self.rest[there + 1..].fill(0);
        if there + 1 + block / 8 > block {
            kind.add(&mut self.words, &self.rest[..block]);
            self.rest.fill(0);
        }
        let is_little = kind == Kind::Md5;
        let bits = if is_little { bits.to_le_bytes() } else { bits.to_be_bytes() };
        self.rest[block - 8..block].copy_from_slice(&bits);
        kind.add(&mut self.words, &self.rest[..block]);
        let size = block / 16;
        for (place, word) in result.chunks_mut(size).zip(self.words) {
            let bytes = if is_little { (word << 32).swap_bytes() } else { word }.to_be_bytes();
            place.copy_from_slice(&bytes[8 - size..][..place.len()]);
        }
    }
}

const ROOTS: [u64; 16] = [
    0x6a09_e667_f3bc_c908,
    0xbb67_ae85_84ca_a73b,
    0x3c6e_f372_fe94_f82b,
    0xa54f_f53a_5f1d_36f1,
    0x510e_527f_ade6_82d1,
    0x9b05_688c_2b3e_6c1f,
    0x1f83_d9ab_fb41_bd6b,
    0x5be0_cd19_137e_2179,
    0xcbbb_9d5d_c105_9ed8,
    0x629a_292a_367c_d507,
    0x9159_015a_3070_dd17,
    0x152f_ecd8_f70e_5939,
    0x6733_2667_ffc0_0b31,
    0x8eb4_4a87_6858_1511,
    0xdb0c_2e0d_64f9_8fa7,
    0x47b5_481d_befa_4fa4,
];
const CUBE_ROOTS: [u64; 80] = [
    0x428a_2f98_d728_ae22,
    0x7137_4491_23ef_65cd,
    0xb5c0_fbcf_ec4d_3b2f,
    0xe9b5_dba5_8189_dbbc,
    0x3956_c25b_f348_b538,
    0x59f1_11f1_b605_d019,
    0x923f_82a4_af19_4f9b,
    0xab1c_5ed5_da6d_8118,
    0xd807_aa98_a303_0242,
    0x1283_5b01_4570_6fbe,
    0x2431_85be_4ee4_b28c,
    0x550c_7dc3_d5ff_b4e2,
    0x72be_5d74_f27b_896f,
    0x80de_b1fe_3b16_96b1,
    0x9bdc_06a7_25c7_1235,
    0xc19b_f174_cf69_2694,
    0xe49b_69c1_9ef1_4ad2,
    0xefbe_4786_384f_25e3,
    0x0fc1_9dc6_8b8c_d5b5,
    0x240c_a1cc_77ac_9c65,
    0x2de9_2c6f_592b_0275,
    0x4a74_84aa_6ea6_e483,
    0x5cb0_a9dc_bd41_fbd4,
    0x76f9_88da_8311_53b5,
    0x983e_5152_ee66_dfab,
    0xa831_c66d_2db4_3210,
    0xb003_27c8_98fb_213f,
    0xbf59_7fc7_beef_0ee4,
    0xc6e0_0bf3_3da8_8fc2,
    0xd5a7_9147_930a_a725,
    0x06ca_6351_e003_826f,
    0x1429_2967_0a0e_6e70,
    0x27b7_0a85_46d2_2ffc,
    0x2e1b_2138_5c26_c926,
    0x4d2c_6dfc_5ac4_2aed,
    0x5338_0d13_9d95_b3df,
    0x650a_7354_8baf_63de,
    0x766a_0abb_3c77_b2a8,
    0x81c2_c92e_47ed_aee6,
    0x9272_2c85_1482_353b,
    0xa2bf_e8a1_4cf1_0364,
    0xa81a_664b_bc42_3001,
    0xc24b_8b70_d0f8_9791,
    0xc76c_51a3_0654_be30,
    0xd192_e819_d6ef_5218,
    0xd699_0624_5565_a910,
    0xf40e_3585_5771_202a,
    0x106a_a070_32bb_d1b8,
    0x19a4_c116_b8d2_d0c8,
    0x1e37_6c08_5141_ab53,
    0x2748_774c_df8e_eb99,
    0x34b0_bcb5_e19b_48a8,
    0x391c_0cb3_c5c9_5a63,
    0x4ed8_aa4a_e341_8acb,
    0x5b9c_ca4f_7763_e373,
    0x682e_6ff3_d6b2_b8a3,
    0x748f_82ee_5def_b2fc,
    0x78a5_636f_4317_2f60,
    0x84c8_7814_a1f0_ab72,
    0x8cc7_0208_1a64_39ec,
    0x90be_fffa_2363_1e28,
    0xa450_6ceb_de82_bde9,
    0xbef9_a3f7_b2c6_7915,
    0xc671_78f2_e372_532b,
    0xca27_3ece_ea26_619c,
    0xd186_b8c7_21c0_c207,
    0xeada_7dd6_cde0_eb1e,
    0xf57d_4f7f_ee6e_d178,
    0x06f0_67aa_7217_6fba,
    0x0a63_7dc5_a2c8_98a6,
    0x113f_9804_bef9_0dae,
    0x1b71_0b35_131c_471b,
    0x28db_77f5_2304_7d84,
    0x32ca_ab7b_40c7_2493,
    0x3c9e_be0a_15c9_bebc,
    0x431d_67c4_9c10_0d4c,
    0x4cc5_d4be_cb3e_42b6,
    0x597f_299c_fc65_7e2a,
    0x5fcb_6fab_3ad6_faec,
    0x6c44_198c_4a47_5817,
];
const SINES: [u32; 64] = [
    0xd76a_a478,
    0xe8c7_b756,
    0x2420_70db,
    0xc1bd_ceee,
    0xf57c_0faf,
    0x4787_c62a,
    0xa830_4613,
    0xfd46_9501,
    0x6980_98d8,
    0x8b44_f7af,
    0xffff_5bb1,
    0x895c_d7be,
    0x6b90_1122,
    0xfd98_7193,
    0xa679_438e,
    0x49b4_0821,
    0xf61e_2562,
    0xc040_b340,
    0x265e_5a51,
    0xe9b6_c7aa,
    0xd62f_105d,
    0x0244_1453,
    0xd8a1_e681,
    0xe7d3_fbc8,
    0x21e1_cde6,
    0xc337_07d6,
    0xf4d5_0d87,
    0x455a_14ed,
    0xa9e3_e905,
    0xfcef_a3f8,
    0x676f_02d9,
    0x8d2a_4c8a,
    0xfffa_3942,
    0x8771_f681,
    0x6d9d_6122,
    0xfde5_380c,
    0xa4be_ea44,
    0x4bde_cfa9,
    0xf6bb_4b60,
    0xbebf_bc70,
    0x289b_7ec6,
    0xeaa1_27fa,
    0xd4ef_3085,
    0x0488_1d05,
    0xd9d4_d039,
    0xe6db_99e5,
    0x1fa2_7cf8,
    0xc4ac_5665,
    0xf429_2244,
    0x432a_ff97,
    0xab94_23a7,
    0xfc93_a039,
    0x655b_59c3,
    0x8f0c_cc92,
    0xffef_f47d,
    0x8584_5dd1,
    0x6fa8_7e4f,
    0xfe2c_e6e0,
    0xa301_4314,
    0x4e08_11a1,
    0xf753_7e82,
    0xbd3a_f235,
    0x2ad7_d2bb,
    0xeb86_d391,
];

fn sha256(state: &mut [u32; 8], block: &[u8]) {
    let mut all = [0u32; 64];
    for (word, bytes) in all.iter_mut().zip(block.as_chunks().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    for at in 16..64 {
        let (x, y) = (all[at - 15], all[at - 2]);
        let x = x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
        let y = y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10);
        all[at] = all[at - 16].wrapping_add(x).wrapping_add(all[at - 7]).wrapping_add(y);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for (word, root) in all.into_iter().zip(CUBE_ROOTS) {
        let mixed = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let picked = (e & f) ^ (!e & g);
        let x = h.wrapping_add(mixed).wrapping_add(picked).wrapping_add((root >> 32) as u32).wrapping_add(word);
        let mixed = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let y = mixed.wrapping_add((a & b) ^ (a & c) ^ (b & c));
        (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(x), c, b, a, x.wrapping_add(y));
    }
    for (old, new) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *old = old.wrapping_add(new);
    }
}

/// Like `sha256`, with 64 bits, other distances and more rounds.
fn sha512(state: &mut [u64; 8], block: &[u8]) {
    let mut all = [0u64; 80];
    for (word, bytes) in all.iter_mut().zip(block.as_chunks().0) {
        *word = u64::from_be_bytes(*bytes);
    }
    for at in 16..80 {
        let (x, y) = (all[at - 15], all[at - 2]);
        let x = x.rotate_right(1) ^ x.rotate_right(8) ^ (x >> 7);
        let y = y.rotate_right(19) ^ y.rotate_right(61) ^ (y >> 6);
        all[at] = all[at - 16].wrapping_add(x).wrapping_add(all[at - 7]).wrapping_add(y);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for (word, root) in all.into_iter().zip(CUBE_ROOTS) {
        let mixed = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
        let picked = (e & f) ^ (!e & g);
        let x = h.wrapping_add(mixed).wrapping_add(picked).wrapping_add(root).wrapping_add(word);
        let mixed = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
        let y = mixed.wrapping_add((a & b) ^ (a & c) ^ (b & c));
        (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(x), c, b, a, x.wrapping_add(y));
    }
    for (old, new) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *old = old.wrapping_add(new);
    }
}

fn sha1(state: &mut [u32; 8], block: &[u8]) {
    let mut all = [0u32; 80];
    for (word, bytes) in all.iter_mut().zip(block.as_chunks().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    for at in 16..80 {
        all[at] = (all[at - 3] ^ all[at - 8] ^ all[at - 14] ^ all[at - 16]).rotate_left(1);
    }
    let [mut a, mut b, mut c, mut d, mut e, ..] = *state;
    for (round, word) in all.into_iter().enumerate() {
        let (mixed, constant) = match round / 20 {
            0 => ((b & c) | (!b & d), 0x5a82_7999),
            1 => (b ^ c ^ d, 0x6ed9_eba1),
            2 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
            _ => (b ^ c ^ d, 0xca62_c1d6u32),
        };
        let new = a.rotate_left(5).wrapping_add(mixed).wrapping_add(e).wrapping_add(constant).wrapping_add(word);
        (e, d, c, b, a) = (d, c, b.rotate_left(30), a, new);
    }
    for (old, new) in state.iter_mut().zip([a, b, c, d, e]) {
        *old = old.wrapping_add(new);
    }
}

fn md5(state: &mut [u32; 8], block: &[u8]) {
    const TURNS: [[u32; 4]; 4] = [[7, 12, 17, 22], [5, 9, 14, 20], [4, 11, 16, 23], [6, 10, 15, 21]];
    let mut all = [0u32; 16];
    for (word, bytes) in all.iter_mut().zip(block.as_chunks().0) {
        *word = u32::from_le_bytes(*bytes);
    }
    let [mut a, mut b, mut c, mut d, ..] = *state;
    for (round, sine) in SINES.into_iter().enumerate() {
        let (mixed, place) = match round / 16 {
            0 => ((b & c) | (!b & d), round),
            1 => ((d & b) | (!d & c), 5 * round + 1),
            2 => (b ^ c ^ d, 3 * round + 5),
            _ => (c ^ (b | !d), 7 * round),
        };
        let sum = a.wrapping_add(mixed).wrapping_add(sine).wrapping_add(all[place % 16]);
        (a, d, c, b) = (d, c, b, b.wrapping_add(sum.rotate_left(TURNS[round / 16][round % 4])));
    }
    for (old, new) in state.iter_mut().zip([a, b, c, d]) {
        *old = old.wrapping_add(new);
    }
}

/// Adds bytes to a state. With `is_new`, it starts a new one.
pub fn take(cx: &mut Context, kind: i64, to: List, data: List, is_new: i64) {
    let kind = Kind::new(kind);
    let mut now = match is_new != 0 {
        true => State { length: 0, words: kind.start(), rest: [0; BLOCK] },
        false => State::read(to.bytes(cx)),
    };
    now.take(kind, data.bytes(cx));
    now.write(to.bytes_mut(cx));
}

/// The result for everything so far. More bytes can be added afterwards.
pub fn end(cx: &mut Context, kind: i64, of: List) -> Ref {
    let kind = Kind::new(kind);
    let now = State::read(of.bytes(cx));
    bytes::new(cx, kind.size(), |result| now.end(kind, result))
}

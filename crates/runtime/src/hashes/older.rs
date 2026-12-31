//! MD5, RIPEMD-160 and SM3.

use super::{small, words};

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

pub fn md5(state: &mut [u64; 8], blocks: &[[u8; 64]]) {
    small(state, |state| blocks.iter().for_each(|block| md5_block(state, block)));
}

fn md5_block(state: &mut [u32; 8], block: &[u8; 64]) {
    let all = &words(block, u32::from_le_bytes);
    let mut now = [state[0], state[1], state[2], state[3]];
    md5_quarter::<0>(&mut now, all, 0, 1, [7, 12, 17, 22], |b, c, d| d ^ (b & (c ^ d)));
    // No bit is in both parts, so adding them is the same, and one of them is known earlier.
    md5_quarter::<1>(&mut now, all, 1, 5, [5, 9, 14, 20], |b, c, d| (!d & c).wrapping_add(d & b));
    md5_quarter::<2>(&mut now, all, 5, 3, [4, 11, 16, 23], |b, c, d| b ^ c ^ d);
    md5_quarter::<3>(&mut now, all, 0, 7, [6, 10, 15, 21], |b, c, d| c ^ (b | !d));
    state.iter_mut().zip(now).for_each(|(old, new)| *old = old.wrapping_add(new));
}

/// Sixteen rounds, which take the words from `first` on in steps of `step`.
#[inline(always)]
fn md5_quarter<const QUARTER: usize>(
    now: &mut [u32; 4],
    all: &[u32; 16],
    first: usize,
    step: usize,
    turns: [u32; 4],
    mix: fn(u32, u32, u32) -> u32,
) {
    for four in 0..4 {
        for at in 0..4 {
            let round = 4 * four + at;
            let [a, b, c, d] = [4, 5, 6, 7].map(|place| now[(place - at) % 4]);
            let sum = a.wrapping_add(SINES[16 * QUARTER + round]).wrapping_add(all[(first + step * round) % 16]);
            now[(4 - at) % 4] = b.wrapping_add(sum.wrapping_add(mix(b, c, d)).rotate_left(turns[at]));
        }
    }
}

/// Which word each round takes, and how far it turns the sum: first in the left line, then in the
/// right one.
const PLACES: [[u8; 80]; 2] = [
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 7, 4, 13, 1, 10, 6, 15, 3, 12, 0, 9, 5, 2, 14, 11, 8, 3,
        10, 14, 4, 9, 15, 8, 1, 2, 7, 0, 6, 13, 11, 5, 12, 1, 9, 11, 10, 0, 8, 12, 4, 13, 3, 7, 15, 14, 5, 6, 2, 4, 0,
        5, 9, 7, 12, 2, 10, 14, 1, 3, 8, 11, 6, 15, 13,
    ],
    [
        5, 14, 7, 0, 9, 2, 11, 4, 13, 6, 15, 8, 1, 10, 3, 12, 6, 11, 3, 7, 0, 13, 5, 10, 14, 15, 8, 12, 4, 9, 1, 2, 15,
        5, 1, 3, 7, 14, 6, 9, 11, 8, 12, 2, 10, 0, 4, 13, 8, 6, 4, 1, 3, 11, 15, 0, 5, 12, 2, 13, 9, 7, 10, 14, 12, 15,
        10, 4, 1, 5, 8, 7, 6, 2, 13, 14, 0, 3, 9, 11,
    ],
];
const TURNS: [[u8; 80]; 2] = [
    [
        11, 14, 15, 12, 5, 8, 7, 9, 11, 13, 14, 15, 6, 7, 9, 8, 7, 6, 8, 13, 11, 9, 7, 15, 7, 12, 15, 9, 11, 7, 13, 12,
        11, 13, 6, 7, 14, 9, 13, 15, 14, 8, 13, 6, 5, 12, 7, 5, 11, 12, 14, 15, 14, 15, 9, 8, 9, 14, 5, 6, 8, 6, 5, 12,
        9, 15, 5, 11, 6, 8, 13, 12, 5, 12, 13, 14, 11, 8, 5, 6,
    ],
    [
        8, 9, 9, 11, 13, 15, 15, 5, 7, 7, 8, 11, 14, 14, 12, 6, 9, 13, 15, 7, 12, 8, 9, 11, 7, 7, 12, 7, 6, 15, 13, 11,
        9, 7, 15, 11, 8, 6, 6, 14, 12, 13, 5, 14, 13, 13, 7, 5, 15, 5, 8, 11, 14, 14, 6, 14, 6, 9, 12, 9, 12, 5, 15, 8,
        8, 5, 12, 9, 12, 5, 14, 6, 8, 13, 6, 5, 15, 13, 11, 11,
    ],
];
const SUMS: [[u32; 5]; 2] =
    [[0, 0x5a82_7999, 0x6ed9_eba1, 0x8f1b_bcdc, 0xa953_fd4e], [0x50a2_8be6, 0x5c4d_d124, 0x6d70_3ef3, 0x7a6d_76e9, 0]];

pub fn ripemd160(state: &mut [u64; 8], blocks: &[[u8; 64]]) {
    small(state, |state| blocks.iter().for_each(|block| ripemd160_block(state, block)));
}

fn ripemd160_block(state: &mut [u32; 8], block: &[u8; 64]) {
    let all = &words(block, u32::from_le_bytes);
    let start = [state[0], state[1], state[2], state[3], state[4]];
    let (mut left, mut right) = (start, start);
    ripemd160_part(&mut left, &mut right, all, 0, |b, c, d| b ^ c ^ d, |b, c, d| b ^ (c | !d));
    ripemd160_part(&mut left, &mut right, all, 1, |b, c, d| d ^ (b & (c ^ d)), |b, c, d| c ^ (d & (b ^ c)));
    ripemd160_part(&mut left, &mut right, all, 2, |b, c, d| (b | !c) ^ d, |b, c, d| (b | !c) ^ d);
    ripemd160_part(&mut left, &mut right, all, 3, |b, c, d| c ^ (d & (b ^ c)), |b, c, d| d ^ (b & (c ^ d)));
    ripemd160_part(&mut left, &mut right, all, 4, |b, c, d| b ^ (c | !d), |b, c, d| b ^ c ^ d);
    for at in 0..5 {
        state[at] = start[(at + 1) % 5].wrapping_add(left[(at + 2) % 5]).wrapping_add(right[(at + 3) % 5]);
    }
}

/// Sixteen rounds of both lines.
#[inline(always)]
fn ripemd160_part(
    left: &mut [u32; 5],
    right: &mut [u32; 5],
    all: &[u32; 16],
    part: usize,
    mix_left: fn(u32, u32, u32) -> u32,
    mix_right: fn(u32, u32, u32) -> u32,
) {
    let step = |now: &mut [u32; 5], line: usize, round: usize, mixed: u32| {
        let [a, b, c, d, e] = *now;
        let word = all[PLACES[line][round] as usize % 16];
        let sum = a.wrapping_add(mixed).wrapping_add(word).wrapping_add(SUMS[line][part]);
        *now = [e, sum.rotate_left(TURNS[line][round].into()).wrapping_add(e), b, c.rotate_left(10), d];
    };
    for round in 16 * part..16 * part + 16 {
        step(left, 0, round, mix_left(left[1], left[2], left[3]));
        step(right, 1, round, mix_right(right[1], right[2], right[3]));
    }
}

/// Where SM3 starts.
pub const SM3: [u64; 8] =
    [0x7380_166f, 0x4914_b2b9, 0x1724_42d7, 0xda8a_0600, 0xa96f_30bc, 0x1631_38aa, 0xe38d_ee4d, 0xb0fb_0e4e];

pub fn sm3(state: &mut [u64; 8], blocks: &[[u8; 64]]) {
    small(state, |state| blocks.iter().for_each(|block| sm3_block(state, block)));
}

fn sm3_block(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut all = words(block, u32::from_be_bytes);
    let mut now = *state;
    sm3_part(&mut now, &mut all, 0x79cc_4519, |a, b, c| a ^ b ^ c, |e, f, g| e ^ f ^ g);
    for part in 1..4 {
        let constant = 0x7a87_9d8au32.rotate_left(16 * part);
        sm3_part(&mut now, &mut all, constant, |a, b, c| (a & b) | (c & (a | b)), |e, f, g| g ^ (e & (f ^ g)));
    }
    state.iter_mut().zip(now).for_each(|(old, new)| *old ^= new);
}

/// Sixteen rounds.
#[inline(always)]
fn sm3_part(
    now: &mut [u32; 8],
    all: &mut [u32; 16],
    constant: u32,
    first: fn(u32, u32, u32) -> u32,
    second: fn(u32, u32, u32) -> u32,
) {
    for at in 0..16 {
        let [a, b, c, d, e, f, g, h] = *now;
        let turned = a.rotate_left(12);
        let x = turned.wrapping_add(e).wrapping_add(constant.rotate_left(at as u32)).rotate_left(7);
        // The word of this round is replaced by the one that it has 16 rounds later.
        let (word, other) = (all[at], all[(at + 4) % 16]);
        let mixed = word ^ all[(at + 7) % 16] ^ all[(at + 13) % 16].rotate_left(15);
        let mixed = mixed ^ mixed.rotate_left(15) ^ mixed.rotate_left(23);
        all[at] = mixed ^ all[(at + 3) % 16].rotate_left(7) ^ all[(at + 10) % 16];
        let one = first(a, b, c).wrapping_add(d).wrapping_add(x ^ turned).wrapping_add(word ^ other);
        let two = second(e, f, g).wrapping_add(h).wrapping_add(x).wrapping_add(word);
        *now = [one, a, b.rotate_left(9), c, two ^ two.rotate_left(9) ^ two.rotate_left(17), e, f.rotate_left(19), g];
    }
}

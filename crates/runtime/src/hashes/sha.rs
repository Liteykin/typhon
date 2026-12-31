//! SHA-1 and SHA-2.

use super::{fast, small};

pub const ROOTS: [u64; 16] = [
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
/// Where SHA-512/224 and SHA-512/256 start.
pub const PART_224: [u64; 8] = [
    0x8c3d_37c8_1954_4da2,
    0x73e1_9966_89dc_d4d6,
    0x1dfa_b7ae_32ff_9c82,
    0x679d_d514_582f_9fcf,
    0x0f6d_2b69_7bd4_4da8,
    0x77e3_6f73_04c4_8942,
    0x3f9d_85a8_6a1d_36c8,
    0x1112_e6ad_91d6_92a1,
];
pub const PART_256: [u64; 8] = [
    0x2231_2194_fc2b_f72c,
    0x9f55_5fa3_c84c_64c2,
    0x2393_b86b_6f53_b151,
    0x9638_7719_5940_eabd,
    0x9628_3ee2_a88e_ffe3,
    0xbe5e_1e25_5386_3992,
    0x2b01_99fc_2c85_b8aa,
    0x0eb7_2ddc_81c5_2ca2,
];
/// The upper halves of the first 64 are the numbers of SHA-256.
pub const CUBE_ROOTS: [u64; 80] = [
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

/// The numbers of SHA-256, four for each of its instructions.
pub const SMALL_ROOTS: [[u32; 4]; 16] = {
    let mut all = [[0; 4]; 16];
    let mut at = 0;
    while at < 64 {
        all[at / 4][at % 4] = (CUBE_ROOTS[at] >> 32) as u32;
        at += 1;
    }
    all
};

pub fn sha256(state: &mut [u64; 8], blocks: &[[u8; 64]]) {
    small(state, |state| {
        if !fast::sha256(state, blocks) {
            blocks.iter().for_each(|block| sha256_block(state, block));
        }
    });
}

fn sha256_block(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut words: [u32; 16] = super::words(block, u32::from_be_bytes);
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for (group, roots) in SMALL_ROOTS.as_flattened().as_chunks::<16>().0.iter().enumerate() {
        for at in 0..16 {
            if group > 0 {
                let (x, y) = (words[(at + 1) % 16], words[(at + 14) % 16]);
                let x = x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
                let y = y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10);
                words[at] = words[at].wrapping_add(x).wrapping_add(words[(at + 9) % 16]).wrapping_add(y);
            }
            let mixed = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let picked = (e & f) ^ (!e & g);
            let x = h.wrapping_add(mixed).wrapping_add(picked).wrapping_add(roots[at]).wrapping_add(words[at]);
            let mixed = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let y = mixed.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(x), c, b, a, x.wrapping_add(y));
        }
    }
    for (old, new) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *old = old.wrapping_add(new);
    }
}

pub fn sha512(state: &mut [u64; 8], blocks: &[[u8; 128]]) {
    if !fast::sha512(state, blocks) {
        blocks.iter().for_each(|block| sha512_block(state, block));
    }
}

/// Like `sha256_block`, with 64 bits, other distances and more rounds.
fn sha512_block(state: &mut [u64; 8], block: &[u8; 128]) {
    let mut words: [u64; 16] = super::words(block, u64::from_be_bytes);
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for (group, roots) in CUBE_ROOTS.as_chunks::<16>().0.iter().enumerate() {
        for at in 0..16 {
            if group > 0 {
                let (x, y) = (words[(at + 1) % 16], words[(at + 14) % 16]);
                let x = x.rotate_right(1) ^ x.rotate_right(8) ^ (x >> 7);
                let y = y.rotate_right(19) ^ y.rotate_right(61) ^ (y >> 6);
                words[at] = words[at].wrapping_add(x).wrapping_add(words[(at + 9) % 16]).wrapping_add(y);
            }
            let mixed = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let picked = (e & f) ^ (!e & g);
            let x = h.wrapping_add(mixed).wrapping_add(picked).wrapping_add(roots[at]).wrapping_add(words[at]);
            let mixed = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let y = mixed.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(x), c, b, a, x.wrapping_add(y));
        }
    }
    for (old, new) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *old = old.wrapping_add(new);
    }
}

pub fn sha1(state: &mut [u64; 8], blocks: &[[u8; 64]]) {
    small(state, |state| {
        if !fast::sha1(state, blocks) {
            blocks.iter().for_each(|block| sha1_block(state, block));
        }
    });
}

fn sha1_block(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut words: [u32; 16] = super::words(block, u32::from_be_bytes);
    let [mut a, mut b, mut c, mut d, mut e, ..] = *state;
    for round in 0..80 {
        let at = round % 16;
        if round >= 16 {
            let mixed = words[(at + 13) % 16] ^ words[(at + 8) % 16] ^ words[(at + 2) % 16] ^ words[at];
            words[at] = mixed.rotate_left(1);
        }
        let (mixed, constant) = match round / 20 {
            0 => ((b & c) | (!b & d), SHA1[0]),
            1 => (b ^ c ^ d, SHA1[1]),
            2 => ((b & c) | (b & d) | (c & d), SHA1[2]),
            _ => (b ^ c ^ d, SHA1[3]),
        };
        let new = a.rotate_left(5).wrapping_add(mixed).wrapping_add(e).wrapping_add(constant).wrapping_add(words[at]);
        (e, d, c, b, a) = (d, c, b.rotate_left(30), a, new);
    }
    for (old, new) in state.iter_mut().zip([a, b, c, d, e]) {
        *old = old.wrapping_add(new);
    }
}

/// The numbers of SHA-1, each for twenty rounds.
pub const SHA1: [u32; 4] = [0x5a82_7999, 0x6ed9_eba1, 0x8f1b_bcdc, 0xca62_c1d6];

#[cfg(test)]
mod tests {
    use super::*;

    /// Blocks of bytes that look random.
    fn blocks<const SIZE: usize>() -> [[u8; SIZE]; 40] {
        let mut now = 1u32;
        [(); 40].map(|()| {
            [(); SIZE].map(|()| {
                now = now.wrapping_mul(1_103_515_245).wrapping_add(12345);
                (now >> 16) as u8
            })
        })
    }

    #[test]
    fn both_ways_agree() {
        let start = |from| core::array::from_fn(|at| ROOTS[from + at]);
        for count in [1, 2, 3, 40] {
            let (mut fast, mut plain) = (start(0), start(0));
            sha512(&mut fast, &blocks()[..count]);
            blocks()[..count].iter().for_each(|block| sha512_block(&mut plain, block));
            assert_eq!(fast, plain);
            let start = start(8).map(|word: u64| word & 0xffff_ffff);
            for (add, add_block) in [(sha1 as fn(&mut _, &[_]), sha1_block as fn(&mut _, &_)), (sha256, sha256_block)] {
                let (mut fast, mut plain) = (start, start);
                // SHA-1 has five words, and what is behind them stays.
                add(&mut fast, &blocks()[..count]);
                small(&mut plain, |plain| blocks()[..count].iter().for_each(|block| add_block(plain, block)));
                assert_eq!(fast, plain);
            }
        }
    }
}

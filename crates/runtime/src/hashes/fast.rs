//! SHA-1, SHA-2 and SHA-3 with the instructions that many processors have for them.
//!
//! Each function returns whether this processor has them. If not, it did nothing.

#[cfg(target_arch = "aarch64")]
pub use arm::*;
#[cfg(target_arch = "x86_64")]
pub use intel::*;

#[cfg(target_arch = "aarch64")]
mod arm {
    use crate::hashes::keccak;
    use crate::hashes::sha::{CUBE_ROOTS, SHA1, SMALL_ROOTS};
    use crate::processor::{Ability, has};
    use core::arch::aarch64::*;
    use core::array::from_fn;

    pub fn sha1(state: &mut [u32; 8], blocks: &[[u8; 64]]) -> bool {
        // SAFETY: the processor has the instructions.
        has(Ability::Sha2) && unsafe { sha1_blocks(state, blocks) }
    }

    pub fn sha256(state: &mut [u32; 8], blocks: &[[u8; 64]]) -> bool {
        // SAFETY: the processor has the instructions.
        has(Ability::Sha2) && unsafe { sha256_blocks(state, blocks) }
    }

    pub fn sha512(state: &mut [u64; 8], blocks: &[[u8; 128]]) -> bool {
        // SAFETY: the processor has the instructions.
        has(Ability::Sha512) && unsafe { sha512_blocks(state, blocks) }
    }

    pub fn keccak(lanes: &mut [u64; 25]) -> bool {
        // SAFETY: the processor has the instructions.
        has(Ability::Sha512) && unsafe { keccak_lanes(lanes) }
    }

    // The compiler makes a single instruction of each of these.
    #[target_feature(enable = "neon")]
    fn four(words: &[u32; 4]) -> uint32x4_t {
        let two = vsetq_lane_u32::<1>(words[1], vdupq_n_u32(words[0]));
        vsetq_lane_u32::<3>(words[3], vsetq_lane_u32::<2>(words[2], two))
    }

    #[target_feature(enable = "neon")]
    fn two(words: &[u64; 2]) -> uint64x2_t {
        vsetq_lane_u64::<1>(words[1], vdupq_n_u64(words[0]))
    }

    #[target_feature(enable = "neon")]
    fn bytes(bytes: &[u8; 16]) -> uint8x16_t {
        let halves = bytes.as_chunks().0;
        vreinterpretq_u8_u64(two(&[u64::from_le_bytes(halves[0]), u64::from_le_bytes(halves[1])]))
    }

    #[target_feature(enable = "neon")]
    fn store(words: &mut [u32; 4], from: uint32x4_t) {
        *words = [
            vgetq_lane_u32::<0>(from),
            vgetq_lane_u32::<1>(from),
            vgetq_lane_u32::<2>(from),
            vgetq_lane_u32::<3>(from),
        ];
    }

    #[target_feature(enable = "neon,sha2")]
    fn sha1_blocks(state: &mut [u32; 8], blocks: &[[u8; 64]]) -> bool {
        let (front, rest) = state.split_first_chunk_mut().expect("there are eight");
        let (mut abcd, mut e) = (four(front), rest[0]);
        for block in blocks {
            let parts = block.as_chunks().0;
            let mut words: [_; 4] = from_fn(|at| vreinterpretq_u32_u8(vrev32q_u8(bytes(&parts[at]))));
            let old = (abcd, e);
            for (quarter, &constant) in SHA1.iter().enumerate() {
                for group in 5 * quarter..5 * quarter + 5 {
                    let at = group % 4;
                    let sum = vaddq_u32(words[at], vdupq_n_u32(constant));
                    // The word of this round is replaced by the one that it has 16 rounds later.
                    let mixed = vsha1su0q_u32(words[at], words[(at + 1) % 4], words[(at + 2) % 4]);
                    words[at] = vsha1su1q_u32(mixed, words[(at + 3) % 4]);
                    let next = vsha1h_u32(vgetq_lane_u32::<0>(abcd));
                    abcd = match quarter {
                        0 => vsha1cq_u32(abcd, e, sum),
                        2 => vsha1mq_u32(abcd, e, sum),
                        _ => vsha1pq_u32(abcd, e, sum),
                    };
                    e = next;
                }
            }
            (abcd, e) = (vaddq_u32(abcd, old.0), e.wrapping_add(old.1));
        }
        store(front, abcd);
        rest[0] = e;
        true
    }

    #[target_feature(enable = "neon,sha2")]
    fn sha256_blocks(state: &mut [u32; 8], blocks: &[[u8; 64]]) -> bool {
        let [front, back] = state.as_chunks_mut().0 else { unreachable!("there are eight") };
        let (mut abcd, mut efgh) = (four(front), four(back));
        for block in blocks {
            let parts = block.as_chunks().0;
            let mut words: [_; 4] = from_fn(|at| vreinterpretq_u32_u8(vrev32q_u8(bytes(&parts[at]))));
            let old = (abcd, efgh);
            for roots in SMALL_ROOTS.as_chunks::<4>().0 {
                for at in 0..4 {
                    let sum = vaddq_u32(words[at], four(&roots[at]));
                    let mixed = vsha256su0q_u32(words[at], words[(at + 1) % 4]);
                    words[at] = vsha256su1q_u32(mixed, words[(at + 2) % 4], words[(at + 3) % 4]);
                    (abcd, efgh) = (vsha256hq_u32(abcd, efgh, sum), vsha256h2q_u32(efgh, abcd, sum));
                }
            }
            (abcd, efgh) = (vaddq_u32(abcd, old.0), vaddq_u32(efgh, old.1));
        }
        store(front, abcd);
        store(back, efgh);
        true
    }

    #[target_feature(enable = "neon,sha3")]
    fn sha512_blocks(state: &mut [u64; 8], blocks: &[[u8; 128]]) -> bool {
        let pairs = state.as_chunks_mut::<2>().0;
        let mut now: [_; 4] = from_fn(|at| two(&pairs[at]));
        for block in blocks {
            let parts = block.as_chunks().0;
            let mut words: [_; 8] = from_fn(|at| vreinterpretq_u64_u8(vrev64q_u8(bytes(&parts[at]))));
            let old = now;
            for roots in CUBE_ROOTS.as_chunks::<16>().0 {
                let roots = roots.as_chunks().0;
                for at in 0..8 {
                    let [ab, cd, ef, gh] = now;
                    let sum = vaddq_u64(words[at], two(&roots[at]));
                    let sum = vaddq_u64(vextq_u64::<1>(sum, sum), gh);
                    let half = vsha512hq_u64(sum, vextq_u64::<1>(ef, gh), vextq_u64::<1>(cd, ef));
                    now = [vsha512h2q_u64(half, cd, ab), ab, vaddq_u64(cd, half), ef];
                    let mixed = vsha512su0q_u64(words[at], words[(at + 1) % 8]);
                    let other = vextq_u64::<1>(words[(at + 4) % 8], words[(at + 5) % 8]);
                    words[at] = vsha512su1q_u64(mixed, words[(at + 7) % 8], other);
                }
            }
            now = from_fn(|at| vaddq_u64(now[at], old[at]));
        }
        for (pair, now) in pairs.iter_mut().zip(now) {
            *pair = [vgetq_lane_u64::<0>(now), vgetq_lane_u64::<1>(now)];
        }
        true
    }

    /// Writes something out for each of these numbers, so that everything stays in registers.
    macro_rules! each {
        ($name:ident in $($number:literal)* => $body:expr) => { $({ const $name: usize = $number; $body })* };
    }

    /// The same as `keccak::mix`. Each vector has the same lane twice.
    #[target_feature(enable = "neon,sha3")]
    fn keccak_lanes(lanes: &mut [u64; 25]) -> bool {
        let mut now = [vdupq_n_u64(0); 25];
        for at in 0..25 {
            now[at] = vdupq_n_u64(lanes[at]);
        }
        for round in keccak::ROUNDS {
            let mut sums = [now[0]; 5];
            each!(X in 0 1 2 3 4 => {
                let three = veor3q_u64(now[X], now[X + 5], now[X + 10]);
                sums[X] = veor3q_u64(three, now[X + 15], now[X + 20]);
            });
            let mut mixed = [now[0]; 5];
            each!(X in 0 1 2 3 4 => mixed[X] = vrax1q_u64(sums[(X + 4) % 5], sums[(X + 1) % 5]));
            let mut moved = [veorq_u64(now[0], mixed[0]); 25];
            macro_rules! turn {
                ($($from:literal $turn:literal $to:literal,)*) => {
                    $(moved[$to] = vxarq_u64::<{ 64 - $turn }>(now[$from], mixed[$from % 5]);)*
                };
            }
            turn! {
                1 1 10, 10 3 7, 7 6 11, 11 10 17, 17 15 18, 18 21 3, 3 28 5, 5 36 16, 16 45 8, 8 55 21, 21 2 24,
                24 14 4, 4 27 15, 15 41 23, 23 56 19, 19 8 13, 13 25 12, 12 43 2, 2 62 20, 20 18 14, 14 39 22, 22 61 9,
                9 20 6, 6 44 1,
            }
            each!(AT in 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 => {
                let row = AT / 5 * 5;
                now[AT] = vbcaxq_u64(moved[AT], moved[row + (AT + 2) % 5], moved[row + (AT + 1) % 5]);
            });
            now[0] = veorq_u64(now[0], vdupq_n_u64(round));
        }
        for at in 0..25 {
            lanes[at] = vgetq_lane_u64::<0>(now[at]);
        }
        true
    }
}

#[cfg(target_arch = "x86_64")]
mod intel {
    use crate::hashes::sha::SMALL_ROOTS;
    use crate::processor::{Ability, has};
    use core::arch::x86_64::*;
    use core::array::from_fn;

    pub fn sha1(state: &mut [u32; 8], blocks: &[[u8; 64]]) -> bool {
        // SAFETY: the processor has the instructions.
        has(Ability::Sha2) && unsafe { sha1_blocks(state, blocks) }
    }

    pub fn sha256(state: &mut [u32; 8], blocks: &[[u8; 64]]) -> bool {
        // SAFETY: the processor has the instructions.
        has(Ability::Sha2) && unsafe { sha256_blocks(state, blocks) }
    }

    // Few of these processors have instructions for the others.
    pub fn sha512(_: &mut [u64; 8], _: &[[u8; 128]]) -> bool {
        false
    }

    pub fn keccak(_: &mut [u64; 25]) -> bool {
        false
    }

    #[target_feature(enable = "sse2")]
    fn four(words: [u32; 4]) -> __m128i {
        let [a, b, c, d] = words.map(|word| word as i32);
        _mm_set_epi32(d, c, b, a)
    }

    #[target_feature(enable = "sse4.1")]
    fn words(from: __m128i) -> [u32; 4] {
        [
            _mm_extract_epi32::<0>(from),
            _mm_extract_epi32::<1>(from),
            _mm_extract_epi32::<2>(from),
            _mm_extract_epi32::<3>(from),
        ]
        .map(|word| word as u32)
    }

    #[target_feature(enable = "sha,sse4.1")]
    fn sha1_blocks(state: &mut [u32; 8], blocks: &[[u8; 64]]) -> bool {
        let [a, b, c, d, e, ..] = *state;
        // The instructions want the first word on top.
        let (mut abcd, mut e) = (four([d, c, b, a]), four([0, 0, 0, e]));
        for block in blocks {
            let parts = block.as_chunks::<16>().0;
            let mut words: [_; 4] = from_fn(|at| {
                let [a, b, c, d]: [u32; 4] = crate::hashes::words(&parts[at], u32::from_be_bytes);
                four([d, c, b, a])
            });
            let old = (abcd, e);
            let mut sum = _mm_add_epi32(e, words[0]);
            for group in 0..20 {
                let at = group % 4;
                if group >= 4 {
                    let mixed = _mm_sha1msg1_epu32(words[at], words[(at + 1) % 4]);
                    let mixed = _mm_xor_si128(mixed, words[(at + 2) % 4]);
                    words[at] = _mm_sha1msg2_epu32(mixed, words[(at + 3) % 4]);
                }
                if group > 0 {
                    sum = _mm_sha1nexte_epu32(e, words[at]);
                }
                e = abcd;
                abcd = match group / 5 {
                    0 => _mm_sha1rnds4_epu32::<0>(abcd, sum),
                    1 => _mm_sha1rnds4_epu32::<1>(abcd, sum),
                    2 => _mm_sha1rnds4_epu32::<2>(abcd, sum),
                    _ => _mm_sha1rnds4_epu32::<3>(abcd, sum),
                };
            }
            (abcd, e) = (_mm_add_epi32(abcd, old.0), _mm_sha1nexte_epu32(e, old.1));
        }
        let ([d, c, b, a], [.., e]) = (words(abcd), words(e));
        state[..5].copy_from_slice(&[a, b, c, d, e]);
        true
    }

    #[target_feature(enable = "sha,sse4.1")]
    fn sha256_blocks(state: &mut [u32; 8], blocks: &[[u8; 64]]) -> bool {
        let [a, b, c, d, e, f, g, h] = *state;
        let (mut abef, mut cdgh) = (four([f, e, b, a]), four([h, g, d, c]));
        for block in blocks {
            let parts = block.as_chunks::<16>().0;
            let mut words: [_; 4] = from_fn(|at| four(crate::hashes::words(&parts[at], u32::from_be_bytes)));
            let old = (abef, cdgh);
            for (group, &roots) in SMALL_ROOTS.iter().enumerate() {
                let at = group % 4;
                if group >= 4 {
                    let mixed = _mm_sha256msg1_epu32(words[at], words[(at + 1) % 4]);
                    let mixed = _mm_add_epi32(mixed, _mm_alignr_epi8::<4>(words[(at + 3) % 4], words[(at + 2) % 4]));
                    words[at] = _mm_sha256msg2_epu32(mixed, words[(at + 3) % 4]);
                }
                let sum = _mm_add_epi32(words[at], four(roots));
                cdgh = _mm_sha256rnds2_epu32(cdgh, abef, sum);
                abef = _mm_sha256rnds2_epu32(abef, cdgh, _mm_shuffle_epi32::<0x0e>(sum));
            }
            (abef, cdgh) = (_mm_add_epi32(abef, old.0), _mm_add_epi32(cdgh, old.1));
        }
        let ([f, e, b, a], [h, g, d, c]) = (words(abef), words(cdgh));
        *state = [a, b, c, d, e, f, g, h];
        true
    }
}

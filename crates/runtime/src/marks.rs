//! Finds all bytes of a kind in a text.
//!
//! Searching for one after the other costs a call each time, and a processor can't predict the
//! distance to the next one. So 64 bytes are tested at once, and the results are the bits of a
//! number.

const BLOCK: usize = 64;

/// The indexes of all bytes that a test finds, one after the other.
#[derive(Clone)]
pub struct Marks<'t, T> {
    bytes: &'t [u8],
    /// Where the block after the current one starts.
    next: usize,
    /// The marks in the current block that are still to come.
    left: u64,
    test: T,
}

/// The indexes of the bytes that the test finds, which must be ASCII. The test runs for every byte,
/// so it has to be simple.
pub fn marks<T: Fn(u8) -> bool>(bytes: &[u8], test: T) -> Marks<'_, T> {
    Marks { bytes, next: 0, left: 0, test }
}

impl<T: Fn(u8) -> bool> Marks<'_, T> {
    /// Tests the next block. Returns `false` after the last one.
    #[inline(always)]
    fn advance(&mut self) -> bool {
        let Some(rest) = self.bytes.get(self.next..).filter(|rest| !rest.is_empty()) else { return false };
        self.next += BLOCK;
        self.left = match rest.first_chunk() {
            Some(block) => bits(block.map(|byte| (self.test)(byte) as u8)),
            None => {
                let mut block = [0; BLOCK];
                block[..rest.len()].copy_from_slice(rest);
                bits(block.map(|byte| (self.test)(byte) as u8)) & ((1 << rest.len()) - 1)
            }
        };
        true
    }

    /// Keep the first block for iteration. A short text only needs to be scanned once.
    pub fn count_and_keep(&mut self) -> usize
    where
        T: Clone,
    {
        if self.next == 0 {
            self.advance();
        }
        self.clone().count()
    }

    /// The number of marks that are left.
    pub fn count(mut self) -> usize {
        let mut count = self.left.count_ones();
        while self.advance() {
            count += self.left.count_ones();
        }
        count as usize
    }
}

impl<T: Fn(u8) -> bool> Iterator for Marks<'_, T> {
    type Item = usize;

    #[inline(always)]
    fn next(&mut self) -> Option<usize> {
        while self.left == 0 {
            if !self.advance() {
                return None;
            }
        }
        let at = self.next - BLOCK + self.left.trailing_zeros() as usize;
        self.left &= self.left - 1;
        Some(at)
    }
}

/// The lowest bits of 64 bytes that are 0 or 1.
#[cfg(target_arch = "aarch64")]
#[inline(always)]
fn bits(block: [u8; BLOCK]) -> u64 {
    use core::arch::aarch64::*;
    // SAFETY: every such processor has these instructions, and they only read the block.
    unsafe {
        let places = vreinterpretq_u8_u64(vdupq_n_u64(0x8040_2010_0804_0201));
        let all = vld1q_u8_x4(block.as_ptr());
        let [a, b, c, d] = [all.0, all.1, all.2, all.3].map(|part| vmulq_u8(part, places));
        let half = vpaddq_u8(vpaddq_u8(a, b), vpaddq_u8(c, d));
        vgetq_lane_u64::<0>(vreinterpretq_u64_u8(vpaddq_u8(half, half)))
    }
}

/// The lowest bits of 64 bytes that are 0 or 1, using baseline SSE2 on x86-64.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn bits(block: [u8; BLOCK]) -> u64 {
    use core::arch::x86_64::*;
    // SAFETY: SSE2 is always present on x86_64, and `block` is 64 bytes.
    unsafe {
        let ptr = block.as_ptr().cast::<__m128i>();
        let zero = _mm_setzero_si128();
        let lane = |index: usize| {
            // Each byte is 0 or 1; subtracting from 0 turns 1 into 0xFF (MSB 1) and 0 into 0x00.
            let mask = _mm_sub_epi8(zero, _mm_loadu_si128(ptr.add(index)));
            u64::from(_mm_movemask_epi8(mask) as u32)
        };
        lane(0) | (lane(1) << 16) | (lane(2) << 32) | (lane(3) << 48)
    }
}

/// The same for all other processors.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
#[inline(always)]
fn bits(block: [u8; BLOCK]) -> u64 {
    bits_of_words(block)
}

/// The multiplication moves the bits of 8 bytes next to each other.
#[cfg(any(test, not(any(target_arch = "aarch64", target_arch = "x86_64"))))]
fn bits_of_words(block: [u8; BLOCK]) -> u64 {
    let word = |at: usize| u64::from_le_bytes(core::array::from_fn(|i| block[at + i]));
    (0..8).fold(0, |all, index| all | (word(8 * index).wrapping_mul(0x0102_0408_1020_4080) >> 56) << (8 * index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    #[test]
    fn all_places_are_found() {
        for size in (0..200).chain([1000, 1024, 4097]) {
            for step in [1, 2, 3, 7, 8, 63, 64, 65, 500] {
                let bytes: Vec<u8> = (0..size).map(|at| if at % step == step - 1 { b',' } else { b'\0' }).collect();
                let wanted: Vec<usize> = (0..size).filter(|at| at % step == step - 1).collect();
                let mut found = marks(&bytes, |byte| byte == b',');
                assert_eq!(found.count_and_keep(), wanted.len(), "{size} bytes, every {step}");
                assert_eq!(found.collect::<Vec<_>>(), wanted, "{size} bytes, every {step}");
                let others = marks(&bytes, |byte| byte == 0);
                assert_eq!(others.count(), size - wanted.len(), "what is after the end doesn't count");
            }
        }
    }

    #[test]
    fn both_ways_to_collect_bits_agree() {
        let mut state = 1u64;
        for _ in 0..1000 {
            let block = core::array::from_fn(|_| {
                state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                (state >> 63) as u8
            });
            assert_eq!(bits(block), bits_of_words(block));
            assert_eq!(bits(block), (0..BLOCK).fold(0, |all, i| all | u64::from(block[i]) << i));
        }
    }
}

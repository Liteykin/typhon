//! The checksums of `zlib`, `binascii` and the formats of archives.
//!
//! A cyclic checksum is the rest of a division of polynomials, whose factors are single bits. The
//! ones here have their highest power in the lowest bit. All of them count in 64 bits, where one
//! with 32 bits just never has the upper ones.

use crate::Context;
use crate::lists::List;

/// The checksum of ZIP, Gzip and PNG.
const CRC32: Crc = Crc::new(0xedb8_8320, 32);
/// The one that XZ prefers.
const CRC64: Crc = Crc::new(0xc96c_5795_d787_0f42, 64);

/// How many bytes are added at once.
const LANES: usize = 8;

struct Crc {
    /// What each byte adds that comes this many bytes before the last one.
    tables: [[u64; 256]; 4],
    /// What the two halves of 16 bytes are multiplied with, to move them on by all lanes.
    far: [u64; 2],
    /// The same for a move by 16 bytes.
    near: [u64; 2],
}

/// What one byte adds to the checksum of ZIP. Others use that as a hash.
#[inline(always)]
pub fn of_byte(byte: u8) -> u32 {
    static TABLE: [u32; 256] = {
        let (mut table, mut byte) = ([0; 256], 0);
        while byte < 256 {
            table[byte] = CRC32.tables[0][byte] as u32;
            byte += 1;
        }
        table
    };
    TABLE[usize::from(byte)]
}

impl Crc {
    const fn new(polynomial: u64, bits: u32) -> Crc {
        let mut tables = [[0; 256]; 4];
        let mut byte = 0;
        while byte < 256 {
            let mut rest = byte as u64;
            let mut table = 0;
            while table < 4 {
                let mut bit = 0;
                while bit < 8 {
                    rest = shifted(rest, polynomial);
                    bit += 1;
                }
                tables[table][byte] = rest;
                table += 1;
            }
            byte += 1;
        }
        Crc { tables, far: factors(128 * LANES as u32, polynomial, bits), near: factors(128, polynomial, bits) }
    }

    /// The checksum of all bytes so far, without what `zlib` does before and after.
    fn add(&self, mut now: u64, data: &[u8]) -> u64 {
        let (blocks, mut rest) = data.as_chunks::<{ 16 * LANES }>();
        if let Some(folded) = fold(self, now, blocks) {
            now = self.add_slowly(0, &folded);
        } else {
            rest = data;
        }
        self.add_slowly(now, rest)
    }

    fn add_slowly(&self, mut now: u64, data: &[u8]) -> u64 {
        let (words, rest) = data.as_chunks::<4>();
        for word in words {
            let [a, b, c, d] = (now as u32 ^ u32::from_le_bytes(*word)).to_le_bytes();
            let [last, third, second, first] = &self.tables;
            now = now >> 32 ^ first[a as usize] ^ second[b as usize] ^ third[c as usize] ^ last[d as usize];
        }
        rest.iter().fold(now, |now, byte| now >> 8 ^ self.tables[0][(now as u8 ^ byte) as usize])
    }
}

/// Moves a polynomial one bit on.
const fn shifted(rest: u64, polynomial: u64) -> u64 {
    if rest & 1 != 0 { rest >> 1 ^ polynomial } else { rest >> 1 }
}

/// The rest of a power of two, with its highest bit where one with 64 bits has it.
const fn power(mut exponent: u32, polynomial: u64, bits: u32) -> u64 {
    let mut rest = 1 << (bits - 1);
    while exponent > 0 {
        rest = shifted(rest, polynomial);
        exponent -= 1;
    }
    rest << (64 - bits)
}

/// What the halves of 16 bytes are multiplied with, to move them on by so many bits.
const fn factors(distance: u32, polynomial: u64, bits: u32) -> [u64; 2] {
    [power(distance + 63, polynomial, bits), power(distance - 1, polynomial, bits)]
}

/// Replaces blocks by 16 bytes with the same rest, for the processors that can multiply
/// polynomials.
fn fold(crc: &Crc, now: u64, blocks: &[[u8; 16 * LANES]]) -> Option<[u8; 16]> {
    #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
    if crate::processor::has(crate::processor::Ability::Polynomials) {
        // SAFETY: the processor has the instructions.
        return unsafe { fast::fold(crc, now, blocks) };
    }
    None
}

#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
mod fast {
    use super::{Crc, LANES};
    #[cfg(target_arch = "aarch64")]
    use core::arch::aarch64::*;
    #[cfg(target_arch = "x86_64")]
    use core::arch::x86_64::*;
    use core::array::from_fn;

    #[cfg(target_arch = "aarch64")]
    type Lane = uint64x2_t;
    #[cfg(target_arch = "x86_64")]
    type Lane = __m128i;

    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    fn lane([low, high]: [u64; 2]) -> Lane {
        vcombine_u64(vcreate_u64(low), vcreate_u64(high))
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse4.1")]
    fn lane([low, high]: [u64; 2]) -> Lane {
        _mm_set_epi64x(high as i64, low as i64)
    }

    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    fn words(lane: Lane) -> [u64; 2] {
        [vgetq_lane_u64::<0>(lane), vgetq_lane_u64::<1>(lane)]
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse4.1")]
    fn words(lane: Lane) -> [u64; 2] {
        [_mm_extract_epi64::<0>(lane) as u64, _mm_extract_epi64::<1>(lane) as u64]
    }

    /// Moves a lane on by the distance of the factors, and adds the bytes that are there.
    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon,aes")]
    fn moved(lane: Lane, factors: Lane, next: Lane) -> Lane {
        let low = vmull_p64(vgetq_lane_u64::<0>(lane), vgetq_lane_u64::<0>(factors));
        let high = vmull_high_p64(vreinterpretq_p64_u64(lane), vreinterpretq_p64_u64(factors));
        veorq_u64(veorq_u64(vreinterpretq_u64_p128(low), vreinterpretq_u64_p128(high)), next)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse4.1,pclmulqdq")]
    fn moved(lane: Lane, factors: Lane, next: Lane) -> Lane {
        let (low, high) = (_mm_clmulepi64_si128::<0>(lane, factors), _mm_clmulepi64_si128::<17>(lane, factors));
        _mm_xor_si128(_mm_xor_si128(low, high), next)
    }

    #[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon,aes"))]
    #[cfg_attr(target_arch = "x86_64", target_feature(enable = "sse4.1,pclmulqdq"))]
    pub fn fold(crc: &Crc, now: u64, blocks: &[[u8; 16 * LANES]]) -> Option<[u8; 16]> {
        let read = |block: &[u8; 16 * LANES]| -> [[u64; 2]; LANES] {
            let words = block.as_chunks::<8>().0;
            from_fn(|at| [u64::from_le_bytes(words[2 * at]), u64::from_le_bytes(words[2 * at + 1])])
        };
        let (first, blocks) = blocks.split_first()?;
        let mut first = read(first);
        first[0][0] ^= now;
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = first.map(|words| lane(words));
        let far = lane(crc.far);
        for block in blocks {
            let next = read(block);
            a = moved(a, far, lane(next[0]));
            b = moved(b, far, lane(next[1]));
            c = moved(c, far, lane(next[2]));
            d = moved(d, far, lane(next[3]));
            e = moved(e, far, lane(next[4]));
            f = moved(f, far, lane(next[5]));
            g = moved(g, far, lane(next[6]));
            h = moved(h, far, lane(next[7]));
        }
        let near = lane(crc.near);
        for next in [b, c, d, e, f, g, h] {
            a = moved(a, near, next);
        }
        let [low, high] = words(a);
        Some((u128::from(high) << 64 | u128::from(low)).to_le_bytes())
    }
}

/// What each byte adds to the checksum of BinHex, whose polynomial is 0x1021.
const HQX: [u16; 256] = {
    let mut table = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        let mut rest = (byte as u16) << 8;
        let mut bit = 0;
        while bit < 8 {
            rest = if rest >> 15 != 0 { rest << 1 ^ 0x1021 } else { rest << 1 };
            bit += 1;
        }
        table[byte] = rest;
        byte += 1;
    }
    table
};

fn hqx(now: u16, data: &[u8]) -> u16 {
    data.iter().fold(now, |now, byte| now << 8 ^ HQX[(now >> 8) as usize ^ *byte as usize])
}

/// Two sums: the one of all bytes, and the one of all values that the first sum had.
fn adler(now: u32, data: &[u8]) -> u32 {
    const PRIME: u32 = 65521;
    const WIDTH: usize = 64;
    let (mut low, mut high) = ((now & 0xffff) % PRIME, (now >> 16) % PRIME);
    // So many bytes can be added before a sum with 32 bits is too large.
    for part in data.chunks(86 * WIDTH) {
        let (blocks, rest) = part.as_chunks::<WIDTH>();
        // The sums of the columns and of all blocks, and what the latter was before each block.
        let (mut columns, mut sum, mut before) = ([0u16; WIDTH], 0, 0);
        for block in blocks {
            before += sum;
            sum += block.iter().map(|&byte| u32::from(byte)).sum::<u32>();
            columns.iter_mut().zip(block).for_each(|(column, &byte)| *column += u16::from(byte));
        }
        high += low * (WIDTH * blocks.len()) as u32 + WIDTH as u32 * before;
        high += columns.iter().zip((1..=WIDTH as u32).rev()).map(|(&sum, times)| u32::from(sum) * times).sum::<u32>();
        low += sum;
        for byte in rest {
            low += u32::from(*byte);
            high += low;
        }
        (low, high) = (low % PRIME, high % PRIME);
    }
    high << 16 | low
}

/// The checksum of `zip` and `gzip`.
pub fn crc32(now: u32, data: &[u8]) -> u32 {
    !CRC32.add(u64::from(!now), data) as u32
}

/// A checksum of more data, where `now` is the one so far.
pub fn checksum(cx: &mut Context, kind: i64, data: List, now: i64) -> i64 {
    let data = data.bytes(cx);
    match kind {
        0 => crc32(now as u32, data).into(),
        1 => !CRC64.add(!now as u64, data) as i64,
        2 => adler(now as u32, data).into(),
        _ => hqx(now as u16, data).into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways_agree() {
        let data: [u8; 700] = core::array::from_fn(|at| (at * at + 7 * at) as u8);
        for crc in [CRC32, CRC64] {
            for size in 0..data.len() {
                assert_eq!(crc.add(1234, &data[..size]), crc.add_slowly(1234, &data[..size]));
            }
        }
        assert_eq!(!CRC32.add(0xffff_ffff, b"123456789") as u32, 0xcbf4_3926);
        assert_eq!(!CRC64.add(!0, b"123456789"), 0x995d_c9bb_df19_39fa);
        assert_eq!((hqx(0, b"123456789"), adler(1, b"123456789")), (0x31c3, 0x091e_01de));
    }
}

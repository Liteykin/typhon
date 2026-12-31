//! SHA-3 and SHAKE.

use super::fast;

/// How far each lane turns, in the order in which the lanes take each other's places.
const TURNS: [u32; 24] = [1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 2, 14, 27, 41, 56, 8, 25, 43, 62, 18, 39, 61, 20, 44];
const PLACES: [usize; 24] = [10, 7, 11, 17, 18, 3, 5, 16, 8, 21, 24, 4, 15, 23, 19, 13, 12, 2, 20, 14, 22, 9, 6, 1];
pub const ROUNDS: [u64; 24] = [
    0x0000_0000_0000_0001,
    0x0000_0000_0000_8082,
    0x8000_0000_0000_808a,
    0x8000_0000_8000_8000,
    0x0000_0000_0000_808b,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8009,
    0x0000_0000_0000_008a,
    0x0000_0000_0000_0088,
    0x0000_0000_8000_8009,
    0x0000_0000_8000_000a,
    0x0000_0000_8000_808b,
    0x8000_0000_0000_008b,
    0x8000_0000_0000_8089,
    0x8000_0000_0000_8003,
    0x8000_0000_0000_8002,
    0x8000_0000_0000_0080,
    0x0000_0000_0000_800a,
    0x8000_0000_8000_000a,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8080,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8008,
];

/// Mixes the whole state.
pub fn mix(lanes: &mut [u64; 25]) {
    if !fast::keccak(lanes) {
        mix_plainly(lanes);
    }
}

fn mix_plainly(lanes: &mut [u64; 25]) {
    for round in ROUNDS {
        let sums: [u64; 5] =
            core::array::from_fn(|x| lanes[x] ^ lanes[x + 5] ^ lanes[x + 10] ^ lanes[x + 15] ^ lanes[x + 20]);
        for x in 0..5 {
            let mixed = sums[(x + 4) % 5] ^ sums[(x + 1) % 5].rotate_left(1);
            (0..5).for_each(|y| lanes[x + 5 * y] ^= mixed);
        }
        let mut moved = lanes[1];
        for (turn, place) in TURNS.into_iter().zip(PLACES) {
            moved = core::mem::replace(&mut lanes[place], moved.rotate_left(turn));
        }
        for row in lanes.as_chunks_mut::<5>().0 {
            let old = *row;
            (0..5).for_each(|x| row[x] = old[x] ^ (!old[(x + 1) % 5] & old[(x + 2) % 5]));
        }
        lanes[0] ^= round;
    }
}

/// Adds a whole block.
pub fn add(lanes: &mut [u64; 25], block: &[u8]) {
    for (lane, bytes) in lanes.iter_mut().zip(block.as_chunks().0) {
        *lane ^= u64::from_le_bytes(*bytes);
    }
    mix(lanes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways_agree() {
        let mut fast = core::array::from_fn(|at| (at as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mut plain = fast;
        for _ in 0..100 {
            mix(&mut fast);
            mix_plainly(&mut plain);
            assert_eq!(fast, plain);
        }
    }
}

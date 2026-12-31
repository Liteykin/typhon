//! BLAKE2.

use super::sha::ROOTS;
use super::words;
use core::array;

/// Which words each round mixes.
const ORDER: [[u8; 16]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
    [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
    [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
    [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
    [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
    [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
    [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
    [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
];
/// BLAKE2b and BLAKE2s are the same, with other words, turns and rounds.
macro_rules! blake {
    ($name:ident, $word:ty, [$($round:literal)*], $turns:expr, $start:expr) => {
        /// Adds a block that ends after `length` bytes of the whole. `ends` has two words that are
        /// zero before the last block.
        pub fn $name(state: &mut [u64; 8], block: &[u8], length: u64, ends: [u64; 2]) {
            type Row = [$word; 4];
            fn add(x: Row, y: Row) -> Row {
                array::from_fn(|at| x[at].wrapping_add(y[at]))
            }
            fn turn<const BY: u32>(x: Row, y: Row) -> Row {
                array::from_fn(|at| (x[at] ^ y[at]).rotate_right(BY))
            }
            // The four rows of the state are mixed with each other, first in columns and then in diagonals.
            #[inline(always)]
            fn round<const ROUND: usize>([mut a, mut b, mut c, mut d]: [Row; 4], all: &[$word; 16]) -> [Row; 4] {
                const TURNS: [u32; 4] = $turns;
                for half in 0..2 {
                    let words = |from: usize| -> Row {
                        array::from_fn(|at| all[ORDER[ROUND % 10][8 * half + from + 2 * at] as usize])
                    };
                    a = add(add(a, words(0)), b);
                    d = turn::<{ TURNS[0] }>(d, a);
                    c = add(c, d);
                    b = turn::<{ TURNS[1] }>(b, c);
                    a = add(add(a, words(1)), b);
                    d = turn::<{ TURNS[2] }>(d, a);
                    c = add(c, d);
                    b = turn::<{ TURNS[3] }>(b, c);
                    // This way the diagonals become columns, and after the second half columns again.
                    let by = 1 + 2 * half;
                    b = array::from_fn(|at| b[(at + by) % 4]);
                    c = array::from_fn(|at| c[(at + 2) % 4]);
                    d = array::from_fn(|at| d[(at + 4 - by) % 4]);
                }
                [a, b, c, d]
            }
            let all: [$word; 16] = words(block, <$word>::from_le_bytes);
            let old = state.map(|word| word as $word);
            let ends = [length, (u128::from(length) >> <$word>::BITS) as u64, ends[0], ends[1]];
            let row = |from: usize| -> Row { array::from_fn(|at| old[from + at]) };
            let start = |from: usize| -> Row { array::from_fn(|at| $start(ROOTS[from + at])) };
            let last = start(4);
            let mut now = [row(0), row(4), start(0), array::from_fn(|at| last[at] ^ ends[at] as $word)];
            $(now = round::<$round>(now, &all);)*
            for at in 0..8 {
                state[at] = (old[at] ^ now[at / 4][at % 4] ^ now[2 + at / 4][at % 4]).into();
            }
        }
    };
}

blake!(big, u64, [0 1 2 3 4 5 6 7 8 9 10 11], [32, 24, 16, 63], |root| root);
blake!(small, u32, [0 1 2 3 4 5 6 7 8 9], [16, 12, 8, 7], |root: u64| (root >> 32) as u32);

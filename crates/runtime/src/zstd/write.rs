//! Packs a block: its letters with prefix codes, and what the sequences are made of with states.

use super::bits::Writer;
use super::read::{BLOCK, COUNTS, LENGTHS, LIMITS, USUAL};
use super::states::{Counts, WriteTable};
use alloc::vec::Vec;

/// The longest code that others have to understand.
const MOST_BITS: usize = 11;

/// So many letters, and then a match. The distance is written as a number that can mean an older one.
#[derive(Clone, Copy)]
pub struct Sequence {
    pub letters: u32,
    pub distance: u32,
    pub length: u32,
}

/// Which code small values have.
const fn codes_of<const N: usize>(starts: &[u32; 53], first: u32) -> [u8; N] {
    let (mut all, mut value, mut code) = ([0; N], 0, 0);
    while value < N {
        if code + 1 < 53 && starts[code + 1] <= value as u32 + first && starts[code + 1] > starts[code] {
            code += 1;
        }
        all[value] = code as u8;
        value += 1;
    }
    all
}

const COUNT_CODES: [u8; 64] = codes_of(&COUNTS.0, 0);
const LENGTH_CODES: [u8; 128] = codes_of(&LENGTHS.0, 3);

pub fn code_of_count(count: u32) -> u8 {
    COUNT_CODES.get(count as usize).copied().unwrap_or_else(|| count.ilog2() as u8 + 19)
}

pub fn code_of_length(length: u32) -> u8 {
    let rest = length - 3;
    LENGTH_CODES.get(rest as usize).copied().unwrap_or_else(|| rest.ilog2() as u8 + 36)
}

/// Adds the three bytes in front of a block. The kinds are 0 for plain, 1 for a byte that repeats, and
/// 2 for a packed one.
fn put_head(out: &mut Vec<u8>, size: usize, kind: usize, is_last: bool) {
    out.extend_from_slice(&(size << 3 | kind << 1 | usize::from(is_last)).to_le_bytes()[..3]);
}

/// Adds a block with the data, in the smallest form. Returns whether it is packed.
pub fn put_block(
    out: &mut Vec<u8>,
    data: &[u8],
    letters: &[u8],
    sequences: &[Sequence],
    is_last: bool,
    is_first: bool,
) -> bool {
    let start = out.len();
    if data.len() > 3 && !is_first && data.iter().all(|byte| *byte == data[0]) {
        put_head(out, data.len(), 1, is_last);
        out.push(data[0]);
        return false;
    }
    if data.len() > 6 {
        put_head(out, 0, 2, is_last);
        put_letters(out, letters);
        put_sequences(out, sequences);
        let size = out.len() - start - 3;
        if size + (data.len() >> 6) + 2 < data.len() && size < BLOCK {
            let head = (size << 3 | 2 << 1 | usize::from(is_last)).to_le_bytes();
            out[start..start + 3].copy_from_slice(&head[..3]);
            return true;
        }
        out.truncate(start);
    }
    put_head(out, data.len(), 0, is_last);
    out.extend_from_slice(data);
    false
}

fn put_letters(out: &mut Vec<u8>, letters: &[u8]) {
    let mut uses = [0; 256];
    letters.iter().for_each(|&letter| uses[usize::from(letter)] += 1);
    let is_single = letters.len() > 2 && uses[usize::from(letters[0])] as usize == letters.len();
    if !is_single && letters.len() >= 64 && put_packed(out, letters, &uses) {
        return;
    }
    let (count, kind) = (letters.len(), usize::from(is_single));
    match count {
        0..32 => out.push((count << 3 | kind) as u8),
        32..4096 => out.extend_from_slice(&((count << 4 | 1 << 2 | kind) as u16).to_le_bytes()),
        _ => out.extend_from_slice(&(count << 4 | 3 << 2 | kind).to_le_bytes()[..3]),
    }
    out.extend_from_slice(if is_single { &letters[..1] } else { letters });
}

/// A code for a letter: its bits, and how many there are.
type Code = (u16, u8);

fn put_packed(out: &mut Vec<u8>, letters: &[u8], uses: &[u32; 256]) -> bool {
    let (sizes, bits) = sizes_of(uses);
    let all: usize = uses.iter().zip(sizes).map(|(uses, size)| *uses as usize * usize::from(size)).sum();
    if all / 8 + (letters.len() >> 6) + 12 >= letters.len() {
        return false;
    }
    let start = out.len();
    let (head, form, width) = match letters.len() {
        0..256 => (3, 0, 10),
        256..1024 => (3, 1, 10),
        1024..16384 => (4, 2, 14),
        _ => (5, 3, 18),
    };
    out.resize(start + head, 0);
    let codes = codes_for(&sizes, bits);
    if !put_weights(out, &sizes, bits) {
        out.truncate(start);
        return false;
    }
    if form == 0 {
        put_stream(out, letters, &codes);
    } else {
        let places = out.len();
        out.extend_from_slice(&[0; 6]);
        for (at, part) in letters.chunks(letters.len().div_ceil(4)).enumerate() {
            let before = out.len();
            put_stream(out, part, &codes);
            if at < 3 {
                let size = (out.len() - before) as u16;
                out[places + 2 * at..][..2].copy_from_slice(&size.to_le_bytes());
            }
        }
    }
    let size = out.len() - start - head;
    if size + (letters.len() >> 6) + 2 >= letters.len() {
        out.truncate(start);
        return false;
    }
    let numbers = 2 | form << 2 | (letters.len() as u64) << 4 | (size as u64) << (4 + width);
    out[start..start + head].copy_from_slice(&numbers.to_le_bytes()[..head]);
    true
}

/// Letters are read from the last bit on, so the last one is written first.
fn put_stream(out: &mut Vec<u8>, letters: &[u8], codes: &[Code; 256]) {
    let mut writer = Writer::new(out, letters.len() * MOST_BITS / 8);
    for letters in letters.rchunks(5) {
        for &letter in letters.iter().rev() {
            let (code, size) = codes[usize::from(letter)];
            writer.add(code.into(), u32::from(size) % 16);
        }
        writer.flush();
    }
    writer.finish_with_mark();
}

/// How many bits each letter gets, and the most that one has. There are two different letters at least.
fn sizes_of(uses: &[u32; 256]) -> ([u8; 256], usize) {
    let mut letters: Vec<usize> = (0..256).filter(|&letter| uses[letter] > 0).collect();
    letters.sort_unstable_by_key(|&letter| (uses[letter], letter));
    let count = letters.len();
    // The two rarest nodes become one until a single one is left. Both the letters and the nodes that
    // are made are in order already.
    let mut nodes: Vec<(u32, usize)> = letters.iter().map(|&letter| (uses[letter], 0)).collect();
    let (mut letter, mut made) = (0, count);
    for next in count..2 * count - 1 {
        let mut all = 0;
        for _ in 0..2 {
            let takes_letter = letter < count && (made == next || nodes[letter].0 <= nodes[made].0);
            let at = if takes_letter { &mut letter } else { &mut made };
            all += nodes[*at].0;
            nodes[*at].1 = next;
            *at += 1;
        }
        nodes.push((all, 0));
    }
    let mut depths = alloc::vec![0; nodes.len()];
    for at in (0..nodes.len() - 1).rev() {
        depths[at] = depths[nodes[at].1] + 1;
    }
    let depths = &mut depths[..count];
    // Codes that are too long become shorter, and others longer for that.
    let part = |depth: &mut usize| 1usize << (MOST_BITS - *depth);
    depths.iter_mut().for_each(|depth| *depth = (*depth).min(MOST_BITS));
    let mut all: usize = depths.iter_mut().map(part).sum();
    while all > 1 << MOST_BITS {
        let depth = depths.iter_mut().filter(|depth| **depth < MOST_BITS).max().expect("a code can get longer");
        *depth += 1;
        all -= part(depth);
    }
    for depth in depths.iter_mut().rev() {
        while part(depth) <= (1 << MOST_BITS) - all {
            all += part(depth);
            *depth -= 1;
        }
    }
    let mut sizes = [0; 256];
    letters.iter().zip(&*depths).for_each(|(&letter, &depth)| sizes[letter] = depth as u8);
    (sizes, *depths.iter().max().expect("there are letters"))
}

/// Longer codes have smaller values.
fn codes_for(sizes: &[u8; 256], bits: usize) -> [Code; 256] {
    let (mut codes, mut next) = ([(0, 0); 256], 0);
    for size in (1..=bits).rev() {
        for letter in (0..256).filter(|&letter| usize::from(sizes[letter]) == size) {
            codes[letter] = ((next >> (bits - size)) as u16, size as u8);
            next += 1usize << (bits - size);
        }
    }
    codes
}

/// Adds the sizes of the codes. It isn't possible if there are too many that are all the same.
fn put_weights(out: &mut Vec<u8>, sizes: &[u8; 256], bits: usize) -> bool {
    let last = sizes.iter().rposition(|&size| size > 0).expect("there are letters");
    let weights: Vec<u8> = sizes[..last].iter().map(|&size| if size > 0 { bits as u8 + 1 - size } else { 0 }).collect();
    let start = out.len();
    out.push(0);
    let mut uses = [0; MOST_BITS + 1];
    weights.iter().for_each(|&weight| uses[usize::from(weight)] += 1);
    if weights.len() > 2 && uses.iter().filter(|uses| **uses > 0).count() > 1 {
        let counts = Counts::fit(&uses, weights.len() as u32, 6.min(weights.len().ilog2() + 2).max(5));
        counts.write(out);
        let table = WriteTable::new(&counts);
        let (mut states, mut writer) = ([None; 2], Writer::new(out, weights.len()));
        for (at, &weight) in weights.iter().enumerate().rev() {
            match &mut states[at % 2] {
                Some(state) => {
                    table.put(state, weight, &mut writer);
                    writer.flush();
                }
                state => *state = Some(table.first(weight)),
            }
        }
        for state in states.into_iter().rev().flatten() {
            writer.put(state.into(), table.bits);
        }
        writer.finish_with_mark();
        let size = out.len() - start - 1;
        if size < 128 && (weights.len() > 128 || size < weights.len().div_ceil(2)) {
            out[start] = size as u8;
            return true;
        }
        out.truncate(start + 1);
    }
    out[start] = 127u8.wrapping_add(weights.len() as u8);
    out.extend(weights.chunks(2).map(|pair| pair[0] << 4 | pair.get(1).unwrap_or(&0)));
    weights.len() <= 128
}

fn put_sequences(out: &mut Vec<u8>, sequences: &[Sequence]) {
    match sequences.len() {
        count @ ..128 => out.push(count as u8),
        count @ ..0x7F00 => out.extend_from_slice(&[(count >> 8) as u8 + 128, count as u8]),
        count => {
            out.push(255);
            out.extend_from_slice(&((count - 0x7F00) as u16).to_le_bytes());
        }
    }
    if sequences.is_empty() {
        return;
    }
    let codes = sequences
        .iter()
        .map(|one| [code_of_count(one.letters), one.distance.ilog2() as u8, code_of_length(one.length)]);
    let codes: Vec<[u8; 3]> = codes.collect();
    let modes = out.len();
    out.push(0);
    let tables: [WriteTable; 3] = core::array::from_fn(|kind| {
        let (table, mode) = put_table(out, &codes, kind);
        out[modes] |= mode << (6 - 2 * kind);
        table
    });
    let [counts, distances, lengths] = &tables;
    let mut writer = Writer::new(out, 12 * sequences.len());
    let last = codes[codes.len() - 1];
    let mut states = [0, 1, 2].map(|kind| tables[kind].first(last[kind]));
    for (at, (one, code)) in sequences.iter().zip(&codes).enumerate().rev() {
        if at + 1 < codes.len() {
            distances.put(&mut states[1], code[1], &mut writer);
            lengths.put(&mut states[2], code[2], &mut writer);
            counts.put(&mut states[0], code[0], &mut writer);
        }
        let [count, distance, length] = code.map(usize::from);
        // The states took 26 bits at most, and most values are small.
        let more = u32::from(COUNTS.1[count] + LENGTHS.1[length]);
        if more + distance as u32 > 30 {
            writer.flush();
        }
        writer.add((one.letters - COUNTS.0[count]).into(), COUNTS.1[count].into());
        writer.add((one.length - LENGTHS.0[length]).into(), LENGTHS.1[length].into());
        if more + distance as u32 > 56 {
            writer.flush();
        }
        writer.add(one.distance.into(), distance as u32 % 32);
        writer.flush();
    }
    for kind in [2, 1, 0] {
        writer.put(states[kind].into(), tables[kind].bits);
    }
    writer.finish_with_mark();
}

/// Adds the smallest table for one of the three kinds of numbers, and returns its mode.
fn put_table(out: &mut Vec<u8>, codes: &[[u8; 3]], kind: usize) -> (WriteTable, u8) {
    let mut uses = [0; 53];
    codes.iter().for_each(|code| uses[usize::from(code[kind])] += 1);
    let first = codes[0][kind];
    let different = uses.iter().filter(|uses| **uses > 0).count();
    let usual = USUAL[kind].price(&uses);
    if different == 1 && usual.is_none_or(|price| price > 8 << 8) {
        out.push(first);
        return (WriteTable::single(), 1);
    }
    if different > 1 {
        let total = codes.len() as u32;
        let bits = (total.ilog2().saturating_sub(1)).max(different.ilog2() + 2).clamp(5, LIMITS[kind].1);
        let counts = Counts::fit(&uses, total, bits);
        let start = out.len();
        counts.write(out);
        let price = counts.price(&uses).expect("every symbol has a place") + (((out.len() - start) as u64 * 8) << 8);
        if usual.is_none_or(|usual| price < usual) {
            return (WriteTable::new(&counts), 2);
        }
        out.truncate(start);
    }
    (WriteTable::new(&USUAL[kind]), 0)
}

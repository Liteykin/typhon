//! The letters of a block: prefix codes, whose lengths are written as weights.

use super::bits::Backward;
use super::states::{Codes, Counts, ReadTable, SYMBOLS};

/// The longest code that is read. Nobody writes more than 11 bits.
const MOST_BITS: u32 = 12;
const PLACES: usize = 1 << MOST_BITS;

/// For the next bits: the letter, and above it how many of the bits are its code.
#[repr(C)]
pub struct Letters {
    places: [u16; PLACES],
    /// Zero if there is no table.
    bits: u32,
}

impl Letters {
    pub fn is_set(&self) -> bool {
        self.bits > 0
    }

    pub fn forget(&mut self) {
        self.bits = 0;
    }

    /// Reads the weights, and returns how many bytes they took.
    pub fn read(&mut self, data: &[u8]) -> Option<usize> {
        let (&head, rest) = data.split_first()?;
        let mut weights = [0; 256];
        let (count, size) = match usize::from(head) {
            size @ ..128 => (read_packed(rest.get(..size)?, &mut weights)?, size),
            head => {
                let count = head - 127;
                let size = count.div_ceil(2);
                for (pair, byte) in weights.chunks_mut(2).zip(rest.get(..size)?) {
                    pair.copy_from_slice(&[byte >> 4, byte & 15]);
                }
                (count, size)
            }
        };
        self.set(&mut weights, count)?;
        Some(size + 1)
    }

    /// The last weight isn't written, because it fills what is left.
    fn set(&mut self, weights: &mut [u8; 256], count: usize) -> Option<()> {
        weights[count..].fill(0);
        let mut uses = [0; MOST_BITS as usize + 1];
        for &weight in &weights[..count] {
            *uses.get_mut(usize::from(weight))? += 1;
        }
        let total: u32 = (1..).zip(&uses[1..]).map(|(weight, uses)| uses << (weight - 1)).sum();
        let bits = total.checked_ilog2()? + 1;
        let left = (1 << bits) - total;
        if bits > MOST_BITS || !left.is_power_of_two() {
            return None;
        }
        weights[count] = left.ilog2() as u8 + 1;
        uses[usize::from(weights[count])] += 1;
        if uses[1] < 2 || uses[1] % 2 == 1 {
            return None;
        }
        // The longest codes come first.
        let (mut starts, mut next) = ([0; MOST_BITS as usize + 1], 0);
        for weight in 1..=MOST_BITS as usize {
            starts[weight] = next;
            next += (uses[weight] as usize) << (weight - 1);
        }
        for (letter, &weight) in weights[..=count].iter().enumerate().filter(|(_, weight)| **weight > 0) {
            let (start, size) = (&mut starts[usize::from(weight)], 1 << (weight - 1));
            self.places[*start..*start + size].fill((bits as u16 + 1 - u16::from(weight)) << 8 | letter as u16);
            *start += size;
        }
        self.bits = bits;
        Some(())
    }

    /// Reads one stream. All bits have to be used.
    pub fn unpack(&self, data: &[u8], out: &mut [u8]) -> Option<()> {
        let mut reader = Backward::new(data)?;
        self.finish(&mut reader, out)
    }

    /// Reads four streams at the same time.
    pub fn unpack_four(&self, data: &[u8], out: &mut [u8]) -> Option<()> {
        let (sizes, mut data) = data.split_first_chunk::<6>()?;
        let part = out.len().div_ceil(4);
        if 3 * part > out.len() {
            return None;
        }
        let mut readers = [const { None }; 3];
        for (reader, size) in readers.iter_mut().zip(sizes.as_chunks().0) {
            let (stream, rest) = data.split_at_checked(u16::from_le_bytes(*size).into())?;
            *reader = Some(Backward::new(stream)?);
            data = rest;
        }
        let [one, two, three] = readers;
        let mut readers = [one?, two?, three?, Backward::new(data)?];
        let (one, rest) = out.split_at_mut(part);
        let (two, rest) = rest.split_at_mut(part);
        let (three, four) = rest.split_at_mut(part);
        let mut parts = [one, two, three, four];
        // A load has 56 bits at least.
        let done = match self.bits {
            ..=11 => self.rounds::<5>(&mut readers, &mut parts),
            _ => self.rounds::<4>(&mut readers, &mut parts),
        };
        for (reader, part) in readers.iter_mut().zip(parts) {
            self.finish(reader, &mut part[done..])?;
        }
        Some(())
    }

    /// Reads as long as all streams have that many letters, and returns how many each got.
    fn rounds<const N: usize>(&self, readers: &mut [Backward; 4], parts: &mut [&mut [u8]; 4]) -> usize {
        let [one, two, three, four] = parts.each_mut().map(|part| part.as_chunks_mut::<N>().0);
        let rounds = four.len();
        for (((one, two), three), four) in one.iter_mut().zip(two).zip(three).zip(four) {
            let mut bits = readers.each_ref().map(Backward::load);
            let mut used = [0; 4];
            for at in 0..N {
                for (stream, out) in [&mut *one, &mut *two, &mut *three, &mut *four].into_iter().enumerate() {
                    let place = self.place(bits[stream]);
                    out[at] = place as u8;
                    bits[stream] = bits[stream].wrapping_shl(u32::from(place >> 8));
                    used[stream] += place >> 8;
                }
            }
            for (reader, used) in readers.iter_mut().zip(used) {
                reader.left -= used as isize;
            }
        }
        rounds * N
    }

    fn finish(&self, reader: &mut Backward, out: &mut [u8]) -> Option<()> {
        for out in out {
            let place = self.place(reader.load());
            *out = place as u8;
            reader.left -= (place >> 8) as isize;
        }
        (reader.left == 0).then_some(())
    }

    #[inline(always)]
    fn place(&self, bits: u64) -> u16 {
        self.places[(bits >> (64 - self.bits.clamp(1, MOST_BITS))) as usize % PLACES]
    }
}

/// A weight is its symbol.
const WEIGHTS: Codes = {
    let (mut values, mut at) = ([0; SYMBOLS], 0);
    while at < SYMBOLS {
        values[at] = at as u32;
        at += 1;
    }
    (values, [0; SYMBOLS])
};

/// Weights that are packed themselves, with two states that take turns.
fn read_packed(data: &[u8], weights: &mut [u8; 256]) -> Option<usize> {
    let (counts, size) = Counts::read(data, MOST_BITS as usize + 1, 6)?;
    let mut table = ReadTable::EMPTY;
    table.set(&counts, &WEIGHTS);
    let mut reader = Backward::new(&data[size..])?;
    let mut states = [reader.take(table.bits), reader.take(table.bits)];
    if reader.left < 0 {
        return None;
    }
    for count in 0..254 {
        let state = &mut states[count % 2];
        let (entry, mut bits) = (table.entry(*state), reader.loaded());
        weights[count] = entry.value as u8;
        *state = entry.next(&mut bits);
        reader.used(&bits);
        if reader.left < 0 {
            weights[count + 1] = table.entry(states[(count + 1) % 2]).value as u8;
            return Some(count + 2);
        }
    }
    None
}

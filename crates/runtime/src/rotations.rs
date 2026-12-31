//! Sorts the rotations of a block for `bzip2`. Rotations can be the same, and then their order depends on the
//! way to it. So these are the steps of the C library, and the data that comes out is the same to the byte.

/// Smaller blocks are only sorted by ranks.
const SMALL: usize = 10000;
/// How many keys are behind the block, so that most steps don't have to start again at its front.
pub const MORE: usize = 34;
/// How deep the first way looks at single bytes.
const DEEPEST: usize = 14;

/// Sorts the numbers of all rotations. The block has its first 34 bytes again behind its end. `room` has a
/// number for each of them, 34 more, and then 65537 for a large block, or one for each 32 bytes and two more.
pub fn sort(block: &[u8], order: &mut [u32], room: &mut [u32]) {
    let size = order.len();
    let (keys, room) = room.split_at_mut(block.len());
    if let Some(ends) = room.first_chunk_mut().filter(|_| size >= SMALL)
        && (Rotations { block, keys, size, left: 9 * size as i64 }).sort(order, ends).is_some()
    {
        return;
    }
    Ranks { order, ranks: &mut keys[..size], starts: room }.sort(&block[..size]);
}

/// Sorts in large steps first, where each step has a third of the last one.
fn sort_in_steps<T: Copy>(items: &mut [T], mut is_greater: impl FnMut(T, T) -> bool) {
    let mut step = 1;
    while 3 * step + 1 < items.len() {
        step = 3 * step + 1;
    }
    while step > 0 {
        for end in step..items.len() {
            let (moved, mut at) = (items[end], end);
            while at >= step && is_greater(items[at - step], moved) {
                items[at] = items[at - step];
                at -= step;
            }
            items[at] = moved;
        }
        step /= 3;
    }
}

/// Puts what is less than the middle in front, and what is greater at the end. Returns where the ones that are
/// the same start and end.
#[inline(always)]
fn split(items: &mut [u32], middle: u32, key: impl Fn(u32) -> u32) -> (usize, usize) {
    // What is the same goes to both ends first.
    let (mut left, mut right, mut same_left, mut same_right) = (0, items.len(), 0, items.len());
    loop {
        while left < right && key(items[left]) <= middle {
            if key(items[left]) == middle {
                items.swap(left, same_left);
                same_left += 1;
            }
            left += 1;
        }
        while left < right && key(items[right - 1]) >= middle {
            if key(items[right - 1]) == middle {
                items.swap(right - 1, same_right - 1);
                same_right -= 1;
            }
            right -= 1;
        }
        if left == right {
            break;
        }
        items.swap(left, right - 1);
        left += 1;
        right -= 1;
    }
    let (less, greater) = (left - same_left, same_right - left);
    let count = same_left.min(less);
    (0..count).for_each(|at| items.swap(at, left - count + at));
    let count = greater.min(items.len() - same_right);
    (0..count).for_each(|at| items.swap(left + at, items.len() - count + at));
    (less, items.len() - greater)
}

/// Sorts by the first two bytes, and then one group after the other. What is known about the order of a group
/// helps with all others.
struct Rotations<'r> {
    block: &'r [u8],
    /// Each byte, and below it the order of the rotation that starts there, as far as it is known.
    keys: &'r mut [u32],
    size: usize,
    /// How many more steps this may take. A block with long parts that are the same needs too many.
    left: i64,
}

impl Rotations<'_> {
    /// Returns `None` if this takes too long.
    fn sort(&mut self, order: &mut [u32], ends: &mut [u32; 65537]) -> Option<()> {
        let (block, size) = (self.block, self.size);
        for (key, &byte) in self.keys.iter_mut().zip(block) {
            *key = u32::from(byte) << 16;
        }
        ends.fill(0);
        let pair = |at: usize| usize::from(block[at]) << 8 | usize::from(block[at + 1]);
        (0..size).for_each(|at| ends[pair(at)] += 1);
        let mut sum = 0;
        for end in &mut *ends {
            sum += *end;
            *end = sum;
        }
        for at in (0..size).rev() {
            let end = &mut ends[pair(at)];
            *end -= 1;
            order[*end as usize] = at as u32;
        }
        // Now these are the starts. Groups with few rotations come first.
        let starts = ends;
        let start = |first: usize, second: usize| starts[first << 8 | second] as usize;
        let group = |first: usize, second: usize| start(first, second)..starts[(first << 8 | second) + 1] as usize;
        let count = |byte: u8| start(usize::from(byte) + 1, 0) - start(byte.into(), 0);
        let mut bytes: [u8; 256] = core::array::from_fn(|byte| byte as u8);
        sort_in_steps(&mut bytes, |one, other| count(one) > count(other));
        let mut is_done = [false; 256];
        for byte in bytes.map(usize::from) {
            for next in (0..256).filter(|&next| next != byte && !is_done[next]) {
                self.sort_group(&mut order[group(byte, next)])?;
            }
            // The rotations that start one byte earlier have the same order.
            let mut open: [_; 256] = core::array::from_fn(|before| group(before, byte));
            let before = |at: u32| {
                let at = (at as usize).checked_sub(1).unwrap_or(size - 1);
                (at, usize::from(block[at]))
            };
            let mut at = start(byte, 0);
            while at < open[byte].start {
                let (place, first) = before(order[at]);
                if !is_done[first] {
                    order[open[first].start] = place as u32;
                    open[first].start += 1;
                }
                at += 1;
            }
            let mut at = start(byte + 1, 0);
            while at > open[byte].end {
                at -= 1;
                let (place, first) = before(order[at]);
                if !is_done[first] {
                    open[first].end -= 1;
                    order[open[first].end] = place as u32;
                }
            }
            is_done[byte] = true;
            let known = &order[start(byte, 0)..start(byte + 1, 0)];
            let shift = (0..).find(|shift| known.len() >> shift <= 65534).unwrap_or(0);
            for (rank, &place) in known.iter().enumerate() {
                let key = (byte << 16 | rank >> shift) as u32;
                self.keys[place as usize] = key;
                if (place as usize) < MORE {
                    self.keys[size + place as usize] = key;
                }
            }
        }
        Some(())
    }

    /// Sorts rotations that have the first two bytes in common.
    fn sort_group(&mut self, all: &mut [u32]) -> Option<()> {
        let mut waiting = [(0, 0, 0); 100];
        waiting[0] = (0, all.len(), 2);
        let mut count = 1;
        while count > 0 {
            count -= 1;
            let (start, end, depth) = waiting[count];
            let items = &mut all[start..end];
            if items.len() <= 20 || depth > DEEPEST {
                sort_in_steps(items, |one, other| self.is_greater(one as usize + depth, other as usize + depth));
                if self.left < 0 {
                    return None;
                }
                continue;
            }
            let key = |place: u32| self.block[place as usize + depth].into();
            let mut some = [items[0], items[items.len() - 1], items[(items.len() - 1) / 2]].map(key);
            some.sort_unstable();
            let (from, to) = split(items, some[1], key);
            // The largest part waits longest, so there are never many of them.
            let mut parts =
                [(start, start + from, depth), (start + to, end, depth), (start + from, start + to, depth + 1)];
            parts.sort_unstable_by_key(|(start, end, _)| start.wrapping_sub(*end));
            for part in parts.into_iter().filter(|(start, end, _)| end - start > 1) {
                waiting[count] = part;
                count += 1;
            }
        }
        Some(())
    }

    #[inline(always)]
    fn is_greater(&mut self, one: usize, other: usize) -> bool {
        // The order of what comes soon isn't used, because the C library doesn't do it either.
        let start = |at: usize| u128::from_be_bytes(*self.block[at..].first_chunk().expect("the block goes on"));
        let (first, second) = (start(one), start(other));
        if first != second {
            return first > second;
        }
        let wrap = |at: usize| if at >= self.size { at - self.size } else { at };
        let (mut one, mut other) = (one + 12, other + 12);
        for _ in 0..=(self.size + 8) / 8 {
            let (first, second) = (&self.keys[one..one + 8], &self.keys[other..other + 8]);
            for (first, second) in first.iter().zip(second) {
                if first != second {
                    return first > second;
                }
            }
            (one, other) = (wrap(one + 8), wrap(other + 8));
            self.left -= 1;
            if self.left < 0 {
                break;
            }
        }
        false
    }
}

/// Sorts by twice as many bytes each time: a rank for the first ones is known, and one for those after them.
struct Ranks<'r> {
    order: &'r mut [u32],
    ranks: &'r mut [u32],
    /// A bit for each place in the order where a group starts whose rotations could be the same.
    starts: &'r mut [u32],
}

impl Ranks<'_> {
    fn sort(&mut self, block: &[u8]) {
        let size = block.len();
        self.starts.fill(0);
        let mut ends = [0; 256];
        block.iter().for_each(|&byte| ends[usize::from(byte)] += 1);
        let mut sum = 0;
        for end in &mut ends {
            self.start(sum);
            sum += *end;
            *end = sum;
        }
        self.start(size);
        for (at, &byte) in (0..).zip(block) {
            let end = &mut ends[usize::from(byte)];
            *end -= 1;
            self.order[*end] = at;
        }
        let mut width = 1;
        while width <= size {
            let mut start = 0;
            for (at, &place) in (0..).zip(&*self.order) {
                if self.starts[at / 32] >> (at % 32) & 1 == 1 {
                    start = at;
                }
                let before = place as usize + if place as usize >= width { 0 } else { size };
                self.ranks[before - width] = start as u32;
            }
            if !self.sort_groups() {
                break;
            }
            width *= 2;
        }
    }

    fn start(&mut self, at: usize) {
        self.starts[at / 32] |= 1 << (at % 32);
    }

    /// The first place from one on where a group starts, or where none does.
    fn find(&self, from: usize, has_start: bool) -> usize {
        let skipped = if has_start { 0 } else { u32::MAX };
        let mut word = (self.starts[from / 32] ^ skipped) & u32::MAX << (from % 32);
        let mut at = from / 32;
        while word == 0 {
            at += 1;
            word = self.starts[at] ^ skipped;
        }
        32 * at + word.trailing_zeros() as usize
    }

    /// Sorts everything that is still the same. Returns whether there was anything.
    fn sort_groups(&mut self) -> bool {
        let (size, mut end, mut is_one) = (self.order.len(), 0, false);
        loop {
            let start = self.find(end, false) - 1;
            if start >= size {
                return is_one;
            }
            end = self.find(start + 1, true);
            is_one = true;
            self.sort_group(start, end);
            let mut before = None;
            for at in start..end {
                let rank = self.ranks[self.order[at] as usize];
                if before.replace(rank) != Some(rank) {
                    self.start(at);
                }
            }
        }
    }

    fn sort_group(&mut self, start: usize, end: usize) {
        let key = |place: u32| self.ranks[place as usize];
        let mut waiting = [(0, 0); 100];
        waiting[0] = (start, end);
        let (mut count, mut chance) = (1, 0);
        while count > 0 {
            count -= 1;
            let (start, end) = waiting[count];
            let items = &mut self.order[start..end];
            if items.len() <= 10 {
                for step in if items.len() > 4 { &[4, 1][..] } else { &[1] } {
                    sort_from_the_end(items, *step, key);
                }
                continue;
            }
            chance = (chance * 7621 + 1) % 32768;
            let middle = [0, (items.len() - 1) / 2, items.len() - 1][chance % 3];
            let (from, to) = split(items, key(items[middle]), key);
            let (less, greater) = ((start, start + from), (start + to, end));
            let parts = if from > end - start - to { [less, greater] } else { [greater, less] };
            for part in parts.into_iter().filter(|(start, end)| end - start > 1) {
                waiting[count] = part;
                count += 1;
            }
        }
    }
}

fn sort_from_the_end(items: &mut [u32], step: usize, key: impl Fn(u32) -> u32) {
    for first in (0..items.len() - step).rev() {
        let (moved, mut to) = (items[first], first + step);
        while to < items.len() && key(moved) > key(items[to]) {
            items[to - step] = items[to];
            to += step;
        }
        items[to - step] = moved;
    }
}

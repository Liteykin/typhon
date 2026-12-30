//! Decides in which order the blocks of a function are written.
//!
//! They come in the order of the source. But in a chain of tests that would mean a jump from each
//! one to the next, so what belongs to a test waits there until the last one is done. A loop always
//! stays in one piece, and what rarely runs comes at the very end.

use super::flow::targets;
use super::{Code, Selected};

/// `ends` has the first block after each loop at its header, and 0 at all other blocks. `before`
/// gives the blocks that lead to one.
pub fn order<'t>(code: &Selected, cold: &[bool], ends: &[u32], before: impl Fn(u32) -> &'t [u32]) -> Vec<u32> {
    let mut order = Order { code, cold, ends, before, all: vec![] };
    let end = code.blocks.len() as u32;
    order.write(0, end, true);
    order.all.extend((0..end).filter(|&block| cold[block as usize] && exists(code, block)));
    order.all
}

pub fn exists(code: &Selected, block: u32) -> bool {
    let block = &code.blocks[block as usize];
    block.end > block.start
}

struct Order<'t, F> {
    code: &'t Selected,
    cold: &'t [bool],
    ends: &'t [u32],
    before: F,
    all: Vec<u32>,
}

impl<'t, F: Fn(u32) -> &'t [u32]> Order<'_, F> {
    /// Adds the blocks from `first` up to `end`. `is_whole` if that is a function or a loop, and
    /// not a part of one.
    fn write(&mut self, first: u32, end: u32, is_whole: bool) {
        // Each with the block that it leads to. Those further up are never later than the others.
        let mut waiting: Vec<(u32, u32, u32)> = vec![];
        let mut block = first;
        while block < end {
            while let Some((first, end, _)) = waiting.pop_if(|part| part.2 <= block) {
                self.write(first, end, false);
            }
            let loop_end = self.ends[block as usize].min(end);
            if loop_end > block && !(block == first && is_whole) {
                self.write(block, loop_end, true);
                block = loop_end;
                continue;
            }
            if !self.cold[block as usize] && exists(self.code, block) {
                self.all.push(block);
            }
            match self.other_side(block, end) {
                Some((other, after)) => {
                    let after = waiting.last().map_or(after, |last| after.min(last.2));
                    waiting.push((block + 1, other, after));
                    block = other;
                }
                None => block += 1,
            }
        }
        while let Some((first, end, _)) = waiting.pop() {
            self.write(first, end, false);
        }
    }

    /// If a block ends with a test, and what follows it should wait: the other side of the test,
    /// and the block where both sides meet again, or `end` if they don't.
    fn other_side(&self, block: u32, end: u32) -> Option<(u32, u32)> {
        let [first, other] = self.code.blocks[block as usize].ways.map(|way| way.to);
        let is_hot = |block: u32| !self.cold[block as usize];
        if first != block + 1 || other <= first || other >= end || !is_hot(first) || !is_hot(other) {
            return None;
        }
        let mut after = end;
        for inside in first..other {
            let from = if inside == first { block } else { first };
            if (self.before)(inside).iter().any(|before| !(from..other).contains(before)) {
                return None;
            }
            after = targets(self.code, inside).filter(|&to| to >= other && is_hot(to)).fold(after, u32::min);
        }
        let last = self.code.blocks[other as usize].end as usize - 1;
        let is_chain = matches!(self.code.insts[last].code, Code::Branch(_));
        (after > other && (is_chain || after == end)).then_some((other, after))
    }
}

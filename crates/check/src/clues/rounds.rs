//! What a round starts with. Two rounds that start with the same find the same, so the second one
//! isn't needed.

use super::opens::Solved;
use super::{Clues, FREE_ROUNDS, Slot, TypesGiven};
use crate::Ty;
use crate::lessons::Learned;
use std::cell::OnceCell;
use typhon_base::{QuickMap as HashMap, QuickSet as HashSet};
use typhon_syntax::{Sym, Tree};

/// Everything that a round reads of what the ones before it found out.
#[derive(Clone, PartialEq)]
pub(super) struct Start {
    known: HashMap<Slot, Ty>,
    known_sets: HashMap<Slot, Vec<(TypesGiven, Ty)>>,
    passed: HashSet<Slot>,
    taken: HashMap<(u32, Sym), Slot>,
    in_loops: std::collections::HashMap<u16, Ty>,
    solved: Solved,
    learned: Learned,
    /// How much there is of everything that never gets less.
    sizes: [usize; 8],
    /// How often the program got other parts.
    version: usize,
}

impl Clues {
    pub(super) fn start(&self) -> Start {
        let widened = self.widened.values().map(|evidence| evidence.seen.len() + 1).sum();
        let sizes = [
            self.links.len(),
            self.pairs.len(),
            self.methods.len(),
            self.wrapped.len(),
            self.looked_for.len(),
            self.loops.len(),
            self.asked.len(),
            widened,
        ];
        Start {
            known: self.known.clone(),
            known_sets: self.known_sets.clone(),
            passed: self.passed.clone(),
            taken: self.taken.clone(),
            in_loops: self.types.in_loops.clone(),
            solved: self.opens.solved(),
            learned: self.lessons.learned(),
            sizes,
            version: self.version,
        }
    }

    /// Goes back to what an earlier round started with.
    pub(super) fn start_with(&mut self, start: Start, tree: &mut Tree) {
        self.known = start.known;
        self.known_sets = start.known_sets;
        self.passed = start.passed;
        self.taken = start.taken;
        self.types.in_loops = start.in_loops;
        self.opens.start_with(start.solved);
        self.lessons.start_with(start.learned, tree);
        self.calls = OnceCell::new();
    }

    /// Makes the functions that a round found, and notes whether that changed the program.
    pub(super) fn apply_lessons(&mut self, start: &Start, tree: &mut Tree) {
        let has_other_parts = self.lessons.apply(tree);
        self.version += usize::from(has_other_parts);
        if has_other_parts || !self.lessons.has_same_calls(&start.learned) {
            self.calls = OnceCell::new();
        }
    }

    /// Counts rounds that aren't needed. Only so many of them look for the classes that fit a
    /// protocol. All do that or none, because it only depends on whether the program has one.
    pub(super) fn leave_out(&mut self, rounds: usize) {
        let looks = &mut self.lessons.protocols.looks;
        *looks += if *looks > 0 { rounds as u32 } else { 0 };
    }
}

/// If a round starts with the same as one before, the rounds between them would come again and
/// again. This is what the first round starts with that only makes types wider.
pub(super) fn after_circles<T: Clone + PartialEq>(starts: &[T], start: &T) -> Option<T> {
    let first = starts.iter().position(|before| before == start)?;
    let length = starts.len() - first;
    Some(starts[first + (FREE_ROUNDS - first) % length].clone())
}

#[cfg(test)]
mod tests {
    use super::{FREE_ROUNDS, after_circles};

    #[test]
    fn circles_end_where_all_rounds_would() {
        for first in 0..FREE_ROUNDS {
            for length in 1..=FREE_ROUNDS - first {
                let start_of = |round: usize| if round < first { round } else { first + (round - first) % length };
                let starts: Vec<usize> = (0..first + length).map(start_of).collect();
                let again = start_of(first + length);
                assert_eq!(after_circles(&starts, &again), Some(start_of(FREE_ROUNDS)), "{first} {length}");
            }
        }
        assert_eq!(after_circles(&[1, 2], &3), None);
    }
}

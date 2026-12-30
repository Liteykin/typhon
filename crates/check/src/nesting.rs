//! Which functions the code of an expression is in.

use crate::walk::Checker;
use std::cmp::Reverse;
use typhon_syntax::{ExprId, Tree};

/// All functions by where their code is. One that is inside of another has a part of its code.
#[derive(Default)]
pub(crate) struct Nesting {
    all: Vec<Stretch>,
}

/// The expressions of a function.
struct Stretch {
    start: u32,
    end: u32,
    function: u32,
    /// The index of the function right around it.
    outer: Option<usize>,
}

impl Nesting {
    fn new(tree: &Tree) -> Nesting {
        let stretch = |(function, code): (u32, &typhon_syntax::Function)| {
            let (start, end) = code.exprs;
            (start < end).then_some(Stretch { start, end, function, outer: None })
        };
        let mut all: Vec<Stretch> = (0..).zip(&tree.functions).filter_map(stretch).collect();
        all.sort_unstable_by_key(|one| (one.start, Reverse((one.end, one.function))));
        let mut open: Vec<usize> = vec![];
        for index in 0..all.len() {
            while open.last().is_some_and(|&outer| all[outer].end <= all[index].start) {
                open.pop();
            }
            all[index].outer = open.last().copied();
            open.push(index);
        }
        Nesting { all }
    }

    /// The functions around an expression, from the inside out.
    fn around(&self, at: ExprId) -> impl Iterator<Item = u32> {
        let at = at.index() as u32;
        let last = self.all.partition_point(|one| one.start <= at).checked_sub(1);
        let started = std::iter::successors(last, |&index| self.all[index].outer).map(|index| &self.all[index]);
        started.filter(move |one| at < one.end).map(|one| one.function)
    }
}

impl Checker<'_, '_> {
    /// The functions around an expression, from the inside out.
    pub(crate) fn functions_around(&self, at: ExprId) -> impl Iterator<Item = u32> {
        self.nesting.get_or_init(|| Nesting::new(self.tree)).around(at)
    }
}

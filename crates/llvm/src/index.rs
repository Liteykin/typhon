//! Indexes that could count from the end.
//!
//! `xs[i]` counts from the start if `i` is at least 0, and from the end otherwise. Almost all
//! indexes count from the start, and then a single test shows both that and that there is such an
//! item. So the other case only has to be looked at when that test fails.

use crate::function::Translator;
use typhon_ir::{Binary, Block, Op, Order, Val};

/// An index that can count from the start or from the end, with the operations that decide it.
#[derive(Clone, Copy)]
pub struct Index {
    /// The index of the item from the start.
    place: Val,
    /// The index in the program, and the length of the list.
    index: Val,
    length: Val,
    is_within: Val,
    pub check: Val,
}

impl Translator<'_, '_> {
    /// Finds the indexes in a block for which a single test is enough.
    pub fn find_indexes(&mut self, body: &[Val]) {
        let f = self.f;
        self.indexes.clear();
        if self.is_wide() || self.trial.is_some() {
            return;
        }
        for (at, &place) in body.iter().enumerate() {
            let Op::Select(test, from_end, index) = f.op(place) else { continue };
            let Op::Compare(Order::Lt, tested, zero) = f.op(test) else { continue };
            let Op::Binary(Binary::Add, added, length) = f.op(from_end) else { continue };
            if tested != index || added != index || f.op(zero) != Op::Int(0) || self.range(index).lo >= 0 {
                continue;
            }
            // The test comes right after it, so no operation uses `place` before.
            let mut next = body[at + 1..].iter().copied().filter(|&v| !f.op(v).is_constant());
            if let Some(is_within) = next.next()
                && f.op(is_within) == Op::Within(place, length)
                && let Some(check) = next.next()
                && matches!(f.op(check), Op::Check(test, ..) if test == is_within)
            {
                self.indexes.push(Index { place, index, length, is_within, check });
            }
        }
    }

    /// Whether an operation is a part of such an index, and doesn't need code of its own.
    pub fn is_in_index(&self, v: Val) -> bool {
        self.indexes.iter().any(|i| i.place == v || i.is_within == v)
    }

    pub fn index_of(&self, check: Val) -> Option<Index> {
        self.indexes.iter().copied().find(|i| i.check == check)
    }

    /// The test for one of them. `stop` writes the code for an index without an item.
    pub fn check_index(&mut self, i: Index, stop: impl FnOnce(&mut Self, &str)) {
        let (f, block) = (self.f, self.f.home(i.check));
        self.line(format_args!("%v{} = bitcast i1 true to i1", i.is_within.0));
        let is_before = |mut at: Block, before: Block| {
            while at > before {
                at = f.block(at).parent;
            }
            at == before
        };
        let same = |&(place, index, length, home): &(Val, Val, Val, Block)| {
            ((index, length) == (i.index, i.length) && is_before(block, home)).then_some(place)
        };
        if let Some(place) = self.checked.iter().find_map(same) {
            return self.same(i.place, &format!("%v{}", place.0));
        }
        let (index, length) = (self.get(i.index), self.get(i.length));
        let [other, there] = ["other", "there"].map(|label| self.new_label(label));
        let is_there = self.value(format_args!("icmp ult i64 {index}, {length}"));
        self.line(format_args!("br i1 {is_there}, label %{there}, label %{other}, !prof !1"));
        let before = std::mem::replace(&mut self.label, other.clone());
        self.start(other);
        let from_end = self.value(format_args!("add i64 {index}, {length}"));
        let is_missing = self.value(format_args!("icmp uge i64 {from_end}, {length}"));
        stop(self, &is_missing);
        let after = self.label.clone();
        self.line(format_args!("br label %{there}"));
        self.start(there);
        self.line(format_args!("%v{} = phi i64 [ {index}, %{before} ], [ {from_end}, %{after} ]", i.place.0));
        self.checked.push((i.place, i.index, i.length, block));
    }
}

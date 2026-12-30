//! `zip` over something that has to be asked for one item after the other.
//!
//! Each round asks the parts from left to right, and the first one without an item ends all of
//! them. The code of a generator is around all rounds, so only one part can be a generator.

use crate::build::{Builder, High, Join, Mutations};
use crate::generators::Each;
use crate::lists::Source;
use typhon_ir::*;

/// A part that waits until somebody asks it, and where it ends if it knows that.
type Asked = (Source, Option<High>);

/// Where to go once a part has no item, and how many `try`s are around that.
struct Over {
    join: Join,
    tries: usize,
}

impl<'c, 'a> Builder<'_, 'c, 'a> {
    pub fn push_zip(&mut self, ty: Type, parts: &[Source], slots: &[u32], changes: &Mutations, body: Each<'_, 'c, 'a>) {
        let (mut parts, mut changes) = (parts.to_vec(), changes.clone());
        for part in &mut parts {
            if let Source::Object(object, iteration) = *part {
                *part = self.items_of(object, iteration);
            }
            if let Source::Next { class, .. } = *part {
                self.add_changes_of_next(class, &mut changes);
            }
        }
        let mut before: Vec<Asked> = vec![];
        for part in parts {
            let end = self.has_places(&part).then(|| self.end_of(&part, &changes));
            before.push((part, end));
        }
        let is_generator = |(part, end): &Asked| end.is_none() && !is_asked(part);
        let mut after = before.iter().position(is_generator).map_or(vec![], |at| before.split_off(at));
        let generator = if after.is_empty() { None } else { Some(after.remove(0).0) };

        let owned = before.iter().chain(&after).filter_map(|(part, _)| self.owned(part)).collect();
        self.owning(owned, slots, |b| b.zipped((before, generator, after), ty, slots, &changes, body));
    }

    fn zipped(
        &mut self,
        (before, generator, after): (Vec<Asked>, Option<Source>, Vec<Asked>),
        ty: Type,
        slots: &[u32],
        changes: &Mutations,
        body: Each<'_, 'c, 'a>,
    ) {
        let zero = self.int(0);
        self.with_slots(&[zero], |b, round| {
            let (round, slots) = (round[0], [slots, round].concat());
            let mut over = Over { join: Join::of(&slots), tries: b.tries.len() };
            let Some(generator) = generator else {
                b.forever(&slots, changes, &mut |b| {
                    let items = b.next_items(&before, round, &mut over);
                    let item = b.tuple(ty, &items);
                    b.next_round(round);
                    body(b, item);
                });
                return b.meet(over.join);
            };
            let first = b.next_items(&before, round, &mut over);
            b.with_slots(&first, |b, kept| {
                b.push(&generator, &[&slots, kept].concat(), changes, &mut |b, item| {
                    let mut items = b.values(kept);
                    items.push(item);
                    items.extend(b.next_items(&after, round, &mut over));
                    let item = b.tuple(ty, &items);
                    b.next_round(round);
                    body(b, item);
                    if b.reachable {
                        let next = b.next_items(&before, round, &mut over);
                        b.set_all(kept, &next);
                    }
                });
            });
            b.jump_to(&mut over.join);
            b.meet(over.join);
        });
    }

    fn next_round(&mut self, round: u32) {
        let one = self.int(1);
        let next = self.emit(Op::Binary(Binary::Add, self.vars[round as usize], one), Type::Int);
        self.set(round, next);
    }

    /// The items of these parts for a round.
    fn next_items(&mut self, parts: &[Asked], round: u32, over: &mut Over) -> Vec<Val> {
        let round = self.vars[round as usize];
        let slots = over.join.slots.clone();
        let mut stop = |b: &mut Self| {
            let mark = b.mark();
            b.leave_tries(over.tries);
            b.jump_to(&mut over.join);
            b.go_back(mark);
        };
        let mut items = vec![];
        for (part, end) in parts {
            items.push(match (part, end) {
                (_, None) => self.next_asked(part, round, &slots, &mut stop),
                (_, Some(end)) => {
                    let is_there = self.is_below(round, end);
                    let (go_on, nothing) = (self.new_block(), self.new_block());
                    self.end(End::Branch(is_there, self.target(go_on), self.target(nothing)));
                    self.start(nothing);
                    stop(self);
                    self.start(go_on);
                    self.nth(part, round)
                }
            });
        }
        items
    }

    /// The next item of an object that gives them, or of an `enumerate` around it.
    fn next_asked(&mut self, part: &Source, round: Val, slots: &[u32], stop: &mut dyn FnMut(&mut Self)) -> Val {
        match *part {
            Source::Next { object, class, .. } => self.next_or(object, class, slots, stop),
            Source::Counted(ty, start, ref items) => {
                let item = self.next_asked(items, round, slots, stop);
                let number = self.emit(Op::Binary(Binary::CheckedAdd, start, round), Type::Int);
                self.tuple(ty, &[number, item])
            }
            _ => unreachable!("only one part can be a generator"),
        }
    }
}

/// Whether something can be asked for one item after the other.
fn is_asked(part: &Source) -> bool {
    match part {
        Source::Next { .. } => true,
        Source::Counted(_, _, items) => is_asked(items),
        _ => false,
    }
}

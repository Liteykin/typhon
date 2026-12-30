//! `with` for a function with `@contextmanager`.
//!
//! The code of that function is put where the `with` is, and the block at its `yield`. So an
//! exception from the block meets the `try`s of the function by itself. `return`, `break` and
//! `continue` can't leave right away, because the rest of the function comes first: they note
//! where to go, and that happens after it.

use crate::build::{Builder, Join, UNSET};
use crate::lists::Source;
use typhon_ir::*;
use typhon_syntax::{StmtId, StmtKind};

/// How far a `with` is. One of its variables has this.
#[derive(Clone, Copy, PartialEq)]
enum State {
    /// The function hasn't come to its `yield`.
    Before,
    /// The block runs, or an exception from it is on its way.
    Inside,
    After,
    /// The block wants to go somewhere else.
    Return,
    Break,
    Continue,
}

/// The ways out of a block that lead somewhere else than to its end.
const WAYS: [State; 3] = [State::Return, State::Break, State::Continue];

/// The block of a `with`, while its code is added.
pub struct Managing {
    state: u32,
    /// The variable for what a `return` gives back.
    value: Option<u32>,
    /// How many `try`s there are around the function that manages it, and where its `yield` is.
    pub outer: usize,
    pub place: Place,
    /// Where the function goes on.
    after: Join,
    /// Which of [`WAYS`] the block takes.
    takes: [bool; 3],
}

impl<'c, 'a> Builder<'_, 'c, 'a> {
    /// Whether this statement keeps the manager of a `with`, and that is a generator.
    pub fn is_managed(&self, id: StmtId) -> bool {
        let managers = &self.program.checked.managers;
        !managers.is_empty()
            && matches!(self.program.tree[id].kind, StmtKind::Assign { target, .. } if managers.contains_key(&target.sym))
    }

    /// Runs a `with` from the statement that keeps its manager on. Returns where it ends.
    pub fn managed(&mut self, id: StmtId) -> StmtId {
        let tree = self.program.tree;
        let StmtKind::Assign { target: manager, value } = tree[id].kind else { unreachable!("it was asked before") };
        let (enter, around) = (tree[id].end, tree.block_of(id));
        let StmtKind::Try { last, .. } = tree[around].kind else { unreachable!("this is what it looks for") };
        let end = tree[around].end;
        let swallows = self.program.checked.managers[&manager.sym].swallows;

        let exprs = self.program.tree.expressions(value.index() + 1, enter, end);
        let changes = self.changes_in(exprs, enter.0..end.0, None);
        let mut slots = self.set_in(enter, end);
        slots.extend(self.slot(manager));
        let source = self.at(tree.span(value), |b| b.called_generator(value));
        let Some(Source::Yields { function, args, sources }) = source else {
            unreachable!("the checker only allows these")
        };
        if !self.reachable {
            return end;
        }

        // Not every way out of the block sets all of its variables.
        let sets = self.program.own_statements(enter, end).filter_map(|id| tree[id].kind.sets());
        let names = sets.flat_map(|(name, _)| [name].into_iter().chain(self.namesakes(name)));
        for name in names.collect::<Vec<_>>() {
            if let Some(slot) = self.slot(name).filter(|&slot| self.vars[slot as usize] == UNSET) {
                let value = self.zero(self.variable_type(name));
                self.set(slot, value);
            }
        }
        // Where it goes has variables of its own.
        let start = self.state(State::Before);
        let gives = |at: u32| matches!(tree[StmtId(at)].kind, StmtKind::Return(_));
        let returns = (enter.0..end.0).any(gives).then(|| self.returned_type()).flatten();
        let start: Vec<Val> = [start].into_iter().chain(returns.map(|ty| self.zero(ty))).collect();
        let (mark, base) = (self.mark(), self.add_slots(&start));
        let (state, value_slot) = (base, returns.map(|_| base + 1));
        slots.extend(base..self.vars.len() as u32);
        let slots = self.distinct(slots.into_iter());

        // The values that nobody looks at don't need a variable.
        let is_kept = matches!(tree[enter].kind, StmtKind::Assign { .. });
        let first = if is_kept { enter } else { tree[enter].end };
        let (mut takes, mut ends, outer) = ([false; 3], false, self.tries.len());
        self.at(tree.span(value), |b| {
            b.run_generator(function, &args, &sources, &slots, &changes, Some(state), &mut |b, item| {
                if is_kept {
                    b.write_variable(manager, item);
                }
                let place = b.yields_at;
                let block = Managing { state, value: value_slot, outer, place, after: Join::of(&slots), takes };
                b.enter_block(block);
                b.statements(first, around);
                if b.reachable {
                    b.statements(StmtId(around.0 + 1), last);
                }
                ends |= b.reachable;
                b.set_state(state, State::After);
                let mut block = b.leave_block();
                b.jump_to(&mut block.after);
                takes = block.takes;
                b.meet(block.after);
            });
            if b.reachable {
                b.check_state(state, State::Before, false, Failure::NoYield);
            }
        });
        self.go_where_wanted(state, value_slot, takes, ends || swallows);
        self.drop_slots(mark, base);
        end
    }

    /// The type that the current function returns.
    fn returned_type(&self) -> Option<Type> {
        let function = self.scope.function;
        if self.scope.ends.is_some() || self.program.makes.get(function as usize).copied().flatten().is_some() {
            return None;
        }
        self.program.whole.signatures[function as usize].returns
    }

    /// After a `with`: goes where its block wanted to go. `goes_on` says whether it can also go
    /// on from here.
    fn go_where_wanted(&mut self, state: u32, value: Option<u32>, takes: [bool; 3], goes_on: bool) {
        let mut wanted = WAYS.into_iter().zip(takes).filter(|(_, is_taken)| *is_taken).map(|(way, _)| way).peekable();
        while let Some(way) = wanted.next() {
            if !self.reachable {
                return;
            }
            let now = self.vars[state as usize];
            let is_it = match self.known_int(now) {
                Some(now) => Some(now == way as i64),
                None if !goes_on && wanted.peek().is_none() => Some(true),
                None => None,
            };
            if is_it == Some(false) {
                continue;
            }
            let no = is_it.is_none().then(|| {
                let (yes, no) = (self.new_block(), self.new_block());
                let number = self.state(way);
                let is_it = self.compare_ints(Order::Eq, now, number);
                self.end(End::Branch(is_it, self.target(yes), self.target(no)));
                self.start(yes);
                no
            });
            let mark = self.mark();
            match way {
                State::Return => {
                    let made = self.program.makes.get(self.scope.function as usize).copied().flatten();
                    let value = match (value, made) {
                        (Some(slot), _) => Some(self.vars[slot as usize]),
                        (None, Some(_)) => self.made(self.scope.function),
                        (None, None) => None,
                    };
                    self.leave_function(value);
                }
                _ => self.leave_loop(way == State::Break),
            }
            self.go_back(mark);
            match no {
                Some(no) => self.start(no),
                None => return,
            }
        }
    }

    /// Lets the function around a block run to its end before the code goes `way`. Returns
    /// whether there is such a block inside of the `try`s from `left` on.
    pub fn is_left_later(&mut self, left: usize, way: Way, value: Option<Val>) -> bool {
        let Some(index) = self.block_around(left) else { return false };
        self.leave_tries(index + 1);
        if !self.reachable {
            return true;
        }
        let way = match way {
            Way::Return => State::Return,
            Way::Break => State::Break,
            Way::Continue => State::Continue,
        };
        let block = self.block_at(index);
        block.takes[way as usize - State::Return as usize] = true;
        let (state, slot) = (block.state, block.value);
        self.set_state(state, way);
        if let (Some(slot), Some(value)) = (slot, value) {
            self.set(slot, value);
        }
        let mut after = std::mem::take(&mut self.block_at(index).after);
        self.jump_to(&mut after);
        self.block_at(index).after = after;
        true
    }

    /// At the `yield`: the function has to come here once, and the block starts.
    pub fn start_block(&mut self, state: u32) {
        let now = self.vars[state as usize];
        if self.known_int(now) != Some(State::Before as i64) {
            self.check_state(state, State::Before, true, Failure::SecondYield);
        }
        self.set_state(state, State::Inside);
    }

    fn check_state(&mut self, slot: u32, state: State, is_wanted: bool, failure: Failure) {
        let (now, number) = (self.vars[slot as usize], self.state(state));
        let order = if is_wanted { Order::Eq } else { Order::Ne };
        let holds = self.compare_ints(order, now, number);
        if self.known_int(now).is_none_or(|now| (now == state as i64) != is_wanted) {
            self.check(holds, failure);
        }
    }

    fn state(&mut self, state: State) -> Val {
        self.int(state as i64)
    }

    fn set_state(&mut self, slot: u32, state: State) {
        if self.reachable {
            let state = self.state(state);
            self.set(slot, state);
        }
    }

    /// Whether the exception on its way out of the function around this point can be one from the
    /// block of its `with`.
    pub fn can_be_from_block(&self, state: u32) -> bool {
        self.known_int(self.vars[state as usize]).is_none_or(|now| now == State::Inside as i64)
    }
}

/// Where a `return` and the like go.
#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    Return,
    Break,
    Continue,
}

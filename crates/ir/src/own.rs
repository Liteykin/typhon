//! Decides where memory is given back.
//!
//! Every value on the heap counts its owners. An operation borrows what it uses, unless it says
//! otherwise. Code that owns a value releases it right after the last use. A value that is passed
//! on for the last time changes hands without any counting, and a value on loan, which something
//! else certainly keeps alive, is never counted.

use crate::live::{Edges, homes, needed_from_outside, uses_at_end};
use crate::rebuild::Rebuild;
use crate::{Block, Counter, End, Function, List, Loop, Op, Part, Routine, Target, Type, Unary, Val};

/// How the code that has a value holds it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Hold {
    /// There is nothing to count.
    Free,
    /// Something else owns it. Storing it takes an owner of its own.
    Loan,
    Owned,
    /// It comes as a loan, but has to be owned from the start.
    Kept,
}

impl Hold {
    pub fn is_owned(self) -> bool {
        matches!(self, Hold::Owned | Hold::Kept)
    }
}

/// How each value of a function is held, and the routines that add and remove an owner.
pub(crate) struct Holds {
    pub of: Vec<Hold>,
    pub keep: Routine,
    pub drop: Routine,
}

impl Holds {
    /// For ints of any size. All of them are owned, except those that can't be large.
    pub fn of_words(f: &Function) -> Holds {
        let hold = |(op, ty): (&Op, &Type)| match op {
            _ if *ty != Type::Word => Hold::Free,
            Op::Unary(Unary::IntToWord, _) => Hold::Free,
            // The result is one of two other values, which gets one more owner.
            Op::Select(..) => Hold::Kept,
            _ => Hold::Owned,
        };
        let of = f.ops.iter().zip(&f.types).map(hold).collect();
        Holds { of, keep: Routine::WordKeep, drop: Routine::WordDrop }
    }

    pub fn get(&self, v: Val) -> Hold {
        self.of[v.0 as usize]
    }
}

/// Calls `each` with every value that an operation takes over.
pub(crate) fn taken_by(f: &Function, op: Op, mut each: impl FnMut(Val)) {
    let mut each = |v: Val| each(f.owner(v));
    match op {
        Op::Wide(_, args, _) => f.list(args).iter().filter(|a| f.ty(**a) == Type::Word).for_each(|&a| each(a)),
        Op::Runtime(
            Routine::WordInto | Routine::WordGive | Routine::WordDrop | Routine::Drop | Routine::Throw,
            args,
        ) => f.list(args).iter().for_each(|&a| each(a)),
        Op::Call(_, args) => f.list(args).iter().filter(|a| f.is_handed_over(f.ty(**a))).for_each(|&a| each(a)),
        // The first text grows into the result if it has no other owner.
        Op::Runtime(Routine::TextAdd | Routine::TextPush, args) => each(f.list(args)[0]),
        Op::Set(_, _, a) | Op::Put(_, _, a, _) | Op::Store(_, a) | Op::Give(_, a) if f.ty(a).is_ref() => each(a),
        _ => {}
    }
}

/// Calls `each` with every value that an operation needs. Items need the list they are in.
pub(crate) fn uses_of(f: &Function, op: Op, mut each: impl FnMut(Val)) {
    if let Op::Failed(_) = op {
        // It tests whether the operation failed, and doesn't use its result.
        return;
    }
    f.uses(op, |v| {
        let v = f.owner(v);
        each(v);
        if let (Type::Address, Op::Part(Part::Items, list)) = (f.ty(v), f.op(v)) {
            each(f.owner(list));
        }
    });
}

/// The same for the end of a block. A value for a parameter only counts if the parameter is `live`.
pub(crate) fn uses_of_end(f: &Function, end: End, live: &[bool], mut each: impl FnMut(Val)) {
    uses_at_end(f, end, live, |v| each(f.owner(v)));
}

/// Adds the counting to a function that has none. Also returns the old operation that each new one
/// belongs to.
pub(crate) fn own(f: &Function, live: &[bool], holds: &Holds) -> (Function, Vec<Val>) {
    let (home, edges) = (homes(f), Edges::new(f));
    let mut uses = vec![];
    for block in f.all_blocks() {
        let mut each = |v: Val| {
            if home[v.0 as usize] != block.0 && holds.get(v).is_owned() {
                uses.push((v, block.0));
            }
        };
        f.body(block).filter(|v| live[v.0 as usize]).for_each(|v| uses_of(f, f.op(v), &mut each));
        uses_of_end(f, f.block(block).end, live, each);
    }
    let needed = needed_from_outside(
        f.blocks.len(),
        uses,
        |v| home[v.0 as usize],
        |block, open| {
            open.extend(edges.of(Block(block)).map(|(from, _)| from.0));
        },
    );
    let mut own = Own {
        to: Rebuild::new(f),
        live,
        holds,
        needed,
        values: vec![Val(u32::MAX); f.ops.len()],
        last: vec![Val(u32::MAX); f.ops.len()],
        blocks: vec![],
        between: vec![],
    };
    f.all_blocks().for_each(|block| own.block(block));
    // What a test proves also holds in the block behind an added one, if no other way leads there.
    for &(between, to) in &own.between {
        if edges.of(to).count() == 1 {
            own.to.new.blocks[own.blocks[to.0 as usize].0 as usize].parent = between;
        }
    }
    // Every block has its new number, so the jumps can get their targets.
    for data in &mut own.to.new.blocks {
        data.end = match data.end {
            End::Jump(to) => End::Jump(old_target(to, &own.blocks)),
            End::Branch(test, yes, no) => End::Branch(test, old_target(yes, &own.blocks), old_target(no, &own.blocks)),
            end => end,
        };
    }
    let end = Block(own.to.new.blocks.len() as u32);
    let new = |v: Val| own.values[v.0 as usize];
    // A block on the way out of a loop isn't a part of it, even if it comes right after it.
    let end_of = |l: &Loop| {
        let mut end = own.blocks.get(l.end.0 as usize).copied().unwrap_or(end);
        let leads_out = |at: Block| own.between.iter().any(|b| b.0 == at && !(l.header..l.end).contains(&b.1));
        while leads_out(Block(end.0 - 1)) {
            end = Block(end.0 - 1);
        }
        end
    };
    let loops = f.loops.iter().map(|l| Loop {
        header: own.blocks[l.header.0 as usize],
        end: end_of(l),
        counter: l.counter.map(|c| Counter {
            param: new(c.param),
            low: new(c.low),
            high: new(c.high),
            step: new(c.step),
        }),
        ..*l
    });
    own.to.new.loops = loops.collect();
    (own.to.new, own.to.from)
}

/// Marks a block number that is still one of the old function.
const OLD: u32 = 1 << 31;

fn old_target(to: Target, blocks: &[Block]) -> Target {
    match to.block.0.checked_sub(OLD) {
        Some(old) => Target { block: blocks[old as usize], ..to },
        None => to,
    }
}

struct Own<'f> {
    to: Rebuild<'f>,
    live: &'f [bool],
    holds: &'f Holds,
    /// The owned values that each block needs from earlier blocks.
    needed: Vec<Vec<Val>>,
    /// The new number of each value.
    values: Vec<Val>,
    /// The last operation of the current block that uses each value.
    last: Vec<Val>,
    /// The new number of each block.
    blocks: Vec<Block>,
    /// The blocks that were added on the way to an old one, each with that old block.
    between: Vec<(Block, Block)>,
}

/// Stands for the end of a block as the last use of a value.
const END: Val = Val(u32::MAX - 1);

impl Own<'_> {
    fn get(&self, v: Val) -> Val {
        self.values[v.0 as usize]
    }

    fn call(&mut self, routine: Routine, v: Val) {
        let args = [self.get(v)];
        let args = self.to.list(args);
        self.to.emit(Op::Runtime(routine, args), Type::Nothing);
    }

    fn keep(&mut self, v: Val) {
        self.call(self.holds.keep, v);
    }

    fn drop(&mut self, v: Val) {
        self.call(self.holds.drop, v);
    }

    fn block(&mut self, block: Block) {
        let f = self.to.old;
        let data = *f.block(block);
        // A block has the first one as its parent, or a parent that comes before it.
        let parent = if block.0 == 0 { Block(0) } else { self.blocks[data.parent.0 as usize] };
        self.to.place = data.place;
        let here = self.to.start(parent);
        self.blocks.push(here);

        let body: Vec<Val> = f.body(block).filter(|v| self.live[v.0 as usize]).collect();
        for &v in &body {
            uses_of(f, f.op(v), |used| self.last[used.0 as usize] = v);
        }
        let mut at_end = vec![];
        uses_of_end(f, data.end, self.live, |v| at_end.push(v));
        data.end.targets().for_each(|t| at_end.extend(&self.needed[t.block.0 as usize]));
        at_end.retain(|&v| self.holds.get(v).is_owned());
        at_end.sort_unstable();
        at_end.dedup();
        at_end.iter().for_each(|v| self.last[v.0 as usize] = END);

        // The first block has to keep the signature of the function.
        for param in f.params(block).filter(|p| self.live[p.0 as usize] || block.0 == 0) {
            self.to.now = param;
            self.values[param.0 as usize] = self.to.param(f.ty(param));
        }
        for param in f.params(block).filter(|p| self.live[p.0 as usize]) {
            self.drop_if_unused(param);
        }
        for v in body {
            self.op(v);
        }
        self.end(data.end, &at_end);
    }

    fn drop_if_unused(&mut self, v: Val) {
        if self.holds.get(v).is_owned() && self.last[v.0 as usize].0 == u32::MAX {
            self.drop(v);
        }
    }

    fn op(&mut self, v: Val) {
        let (f, op) = (self.to.old, self.to.old.op(v));
        self.to.now = v;
        let (mut used, mut taken) = (vec![], vec![]);
        uses_of(f, op, |u| {
            if self.holds.get(u) != Hold::Free {
                used.push(u);
            }
        });
        taken_by(f, op, |u| taken.push(u));
        used.sort_unstable();
        used.dedup();
        let mut gone = vec![];
        for u in used {
            let dies = self.holds.get(u).is_owned() && self.last[u.0 as usize] == v;
            let taken = taken.iter().filter(|&&t| t == u).count();
            // An object that moved into itself would silently lose its last owner.
            let moves = dies && taken > 0 && !self.closes_circle(op, u);
            (moves as usize..taken).for_each(|_| self.keep(u));
            if dies && !moves {
                gone.push(u);
            }
        }
        let op = match op {
            Op::Call(callee, args) => Op::Call(callee, self.copy_list(args)),
            Op::Wide(callee, args, is_careful) => Op::Wide(callee, self.copy_list(args), is_careful),
            Op::Runtime(routine, args) => Op::Runtime(routine, self.copy_list(args)),
            op => op.with(|u| self.get(u)),
        };
        self.values[v.0 as usize] = self.to.emit(op, f.ty(v));
        if self.holds.get(v) == Hold::Kept {
            self.keep(v);
        }
        // Like Python, this starts with what was made last.
        gone.into_iter().rev().for_each(|u| self.drop(u));
        self.drop_if_unused(v);
    }

    /// Whether an operation could put `v` into something that is only alive because of `v`. The
    /// runtime looks for cycles when an owner is released, so `v` has to be released explicitly
    /// then.
    fn closes_circle(&self, op: Op, v: Val) -> bool {
        let f = self.to.old;
        let list_of = |items: Val| match f.op(items) {
            Op::Part(Part::Items, list) => Some(list),
            _ => None,
        };
        let mut at = match op {
            Op::Set(object, ..) => Some(object),
            Op::Put(items, ..) => list_of(items),
            _ => return false,
        };
        // What was taken out of a place can be the object that was read from there before.
        let is_new = matches!(f.op(v), Op::Runtime(..));
        let can_be_same = |other: Val| [v, other].iter().any(|&v| f.is_mixed(f.ty(v))) || f.ty(other) == f.ty(v);
        // Goes back to where the loan comes from.
        while let Some(object) = at {
            if object == v {
                return true;
            }
            at = match f.op(object) {
                _ if self.holds.get(object).is_owned() => return false,
                Op::Get(..) | Op::At(..) | Op::Load(_) if !is_new && can_be_same(object) => return true,
                Op::Get(from, _) | Op::Unary(Unary::Known, from) => Some(from),
                Op::At(items, ..) => list_of(items),
                Op::Param if f.home(object).0 == 0 => return false,
                Op::Load(_) | Op::Null | Op::Text(_) | Op::Whole(_) => return false,
                _ => None,
            };
        }
        true
    }

    fn copy_list(&mut self, args: List) -> List {
        let args: Vec<Val> = self.to.old.list(args).iter().map(|&a| self.get(a)).collect();
        self.to.list(args)
    }

    /// `owned` is what this block still owns at its end.
    fn end(&mut self, end: End, owned: &[Val]) {
        match end {
            End::Jump(to) => {
                self.pass_on(to, owned);
                let to = self.target(to);
                self.to.end(End::Jump(to));
            }
            End::Branch(test, yes, no) => {
                let here = self.to.new.blocks.len() - 1;
                let test = self.get(test);
                // What only one side needs is released on the way to the other. The block for that
                // takes over the arguments, so that no value of a loop is used outside of it.
                let mut side = |to: Target| {
                    let target = self.target(to);
                    if self.passes_evenly(to, owned) {
                        return target;
                    }
                    let between = self.to.start(Block(here as u32));
                    self.between.push((between, to.block));
                    let mut args = self.to.new.list(target.args).to_vec();
                    let mut passed = vec![];
                    for arg in &mut args {
                        if !self.to.new.op(*arg).is_constant() {
                            passed.push(*arg);
                            *arg = self.to.param(self.to.new.ty(*arg));
                        }
                    }
                    self.pass_on(to, owned);
                    let args = self.to.list(args);
                    self.to.end(End::Jump(Target { args, ..target }));
                    Target { block: between, args: self.to.list(passed) }
                };
                let (yes, no) = (side(yes), side(no));
                self.to.new.blocks[here].end = End::Branch(test, yes, no);
            }
            End::Return(value) => {
                let owner = value.map(|v| self.to.old.owner(v));
                if let Some(v) = owner.filter(|&v| self.holds.get(v) == Hold::Loan) {
                    self.keep(v);
                }
                let value = value.map(|v| self.get(v));
                self.to.end(End::Return(value));
            }
            end => self.to.end(end),
        }
    }

    fn target(&mut self, to: Target) -> Target {
        let f = self.to.old;
        let args = f.list(to.args).iter().zip(f.params(to.block)).filter(|(_, p)| self.live[p.0 as usize]);
        let args: Vec<Val> = args.map(|(&a, _)| self.get(a)).collect();
        Target { block: Block(OLD | to.block.0), args: self.to.list(args) }
    }

    /// The values that a jump passes on, and the parameters that get them.
    fn passed(&self, to: Target) -> impl Iterator<Item = (Val, Val)> {
        let f = self.to.old;
        let args = f.list(to.args).iter().map(|&a| f.owner(a)).zip(f.params(to.block));
        args.filter(|(_, p)| self.live[p.0 as usize])
    }

    /// The number of owners that a value needs on the other side of a jump.
    fn owners(&self, to: Target, v: Val) -> usize {
        let passed = self.passed(to).filter(|(a, _)| *a == v).count();
        passed + self.needed[to.block.0 as usize].contains(&v) as usize
    }

    /// The loans that turn into owned values on the way.
    fn new_owners(&self, to: Target) -> Vec<Val> {
        let becomes_owned = |(a, p): &(Val, Val)| self.holds.get(*a) == Hold::Loan && self.holds.get(*p).is_owned();
        self.passed(to).filter(becomes_owned).map(|(a, _)| a).collect()
    }

    fn passes_evenly(&self, to: Target, owned: &[Val]) -> bool {
        owned.iter().all(|&v| self.owners(to, v) == 1) && self.new_owners(to).is_empty()
    }

    fn pass_on(&mut self, to: Target, owned: &[Val]) {
        // A loan may depend on something that is released here, so it gets its owner first.
        self.new_owners(to).into_iter().for_each(|v| self.keep(v));
        for &v in owned.iter().rev() {
            match self.owners(to, v) {
                0 => self.drop(v),
                owners => (1..owners).for_each(|_| self.keep(v)),
            }
        }
    }
}

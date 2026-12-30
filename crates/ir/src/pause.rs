//! Functions that stop in the middle and go on from there when they are called again.
//!
//! A generator that is stored somewhere is such a function. Its only parameter is an object with
//! everything that it needs to go on, except for what is just as easy to compute again. While the
//! function runs, all of that is in registers, as in any other function.
//!
//! Every loop still has a single way in. To go on inside of one, the function enters it at its
//! start, with a number that says where to go from there. So whatever is true for a loop stays
//! true, and the other passes don't have to know about pauses.

use crate::live::{Edges, homes, live_with_loops, needed_from_outside, uses_at_end};
use crate::rebuild::Rebuild;
use crate::{Block, Counter, End, Function, List, Loop, Op, Order, Part, Target, Type, Unary, Val};
use std::collections::HashMap;

/// These replace the number of the pause in the object of a function: the function is finished, or
/// it is running. 0 is its start.
pub const FINISHED: i64 = -1;
pub const RUNNING: i64 = -2;

/// Marks a block number that is still one of the old function.
const OLD: u32 = 1 << 31;

/// The values that exist at some point: the new number of each old one.
type Values = HashMap<Val, Val>;

/// Cuts a function at each of its [`Function::pauses`]. `state` is the offset where its object
/// stores how far it is, and `place` finds a place there for a value of a type.
pub fn cut(mut f: Function, state: u32, mut place: impl FnMut(Type) -> u32) -> Function {
    leave_out_dead(&mut f);
    let is_inside = |l: &Loop, block: Block| l.header <= block && block < l.end;
    let pauses = std::mem::take(&mut f.pauses);
    let (&(last, start), pauses) = pauses.split_first().expect("the first one is the start");
    let reached = |&&(from, _): &&(Block, Block)| matches!(f.block(from).end, End::Return(_));
    let pauses: Vec<(Block, Block)> = pauses.iter().filter(reached).copied().collect();
    for l in &mut f.loops {
        if pauses.iter().any(|&(_, to)| is_inside(l, to)) {
            // The loop can be entered with any number.
            l.counter = None;
        }
    }
    let live = live_with_loops(&f);
    f.ops.iter_mut().zip(&live).filter(|(op, live)| !**live && **op != Op::Param).for_each(|(op, _)| *op = Op::Gone);
    let find = Find { f: &f, live: &live, home: homes(&f), edges: Edges::new(&f), last, pauses: &pauses };
    let (needed, mut crosses) = find.needed();
    let stops = |l: &&Loop| pauses.iter().any(|&(_, to)| is_inside(l, to));
    for l in f.loops.iter().filter(stops) {
        // A function that goes on inside of the loop skips everything that was computed before it.
        needed[l.header.0 as usize].iter().for_each(|v| crosses[v.0 as usize] = true);
    }
    let is_saved = |v: &&Val| crosses[v.0 as usize] && !find.is_made_again(**v);
    let saved: Vec<Vec<Val>> =
        pauses.iter().map(|(_, to)| needed[to.0 as usize].iter().filter(is_saved).copied().collect()).collect();
    let mut places: HashMap<Val, u32> = HashMap::new();
    for &v in saved.iter().flatten() {
        places.entry(v).or_insert_with(|| place(f.ty(v)));
    }
    let loops = f.loops.iter().map(|l| (l.header, l.end));
    let loops: Vec<Around> = loops
        .filter_map(|(header, end)| {
            let inside = |&k: &usize| header <= pauses[k].1 && pauses[k].1 < end;
            let first = (0..pauses.len()).find(inside)?;
            let last = (0..pauses.len()).rfind(inside)?;
            let mut wanted: Vec<Val> = saved[first..=last].iter().flatten().copied().collect();
            wanted.sort_unstable();
            wanted.dedup();
            // What the loop needs in any case, and what is only needed to go on inside of it.
            let mut takes = needed[header.0 as usize].clone();
            let own = |v: &Val| takes.contains(v) || find.home[v.0 as usize] == header.0 && f.op(*v) == Op::Param;
            let more: Vec<Val> = wanted.iter().copied().filter(|v| !own(v)).collect();
            takes.extend(more);
            Some(Around { header, first, last, wanted, takes })
        })
        .collect();
    let ends = Edges::new(&f);
    let mut cut = Cut {
        to: Rebuild::new(&f),
        live: &live,
        edges: ends,
        state,
        start,
        last,
        pauses: &pauses,
        saved: &saved,
        places: &places,
        loops: &loops,
        needed: &needed,
        crosses: &crosses,
        made_again: (0..f.ops.len() as u32).map(|v| find.is_made_again(Val(v))).collect(),
        now: Block(0),
        values: vec![Val(u32::MAX); f.ops.len()],
        constants: HashMap::new(),
        blocks: vec![],
        at_end: vec![Values::new(); f.blocks.len()],
        resumed: vec![Values::new(); pauses.len()],
        takes: vec![vec![]; f.blocks.len()],
        open: vec![],
        counters: vec![None; f.loops.len()],
        read: None,
    };
    f.all_blocks().for_each(|block| cut.block(block));
    cut.finish()
}

/// A loop that the function stops in.
struct Around {
    header: Block,
    /// The indexes of the first and the last pause in it.
    first: usize,
    last: usize,
    /// All values that are needed to go on somewhere in the loop.
    wanted: Vec<Val>,
    /// What the loop takes in addition to its own parameters.
    takes: Vec<Val>,
}

/// Empties the blocks that nothing leads to, so that nothing is saved for them.
fn leave_out_dead(f: &mut Function) {
    let (mut seen, mut open) = (vec![false; f.blocks.len()], vec![Block(0)]);
    while let Some(block) = open.pop() {
        if !std::mem::replace(&mut seen[block.0 as usize], true) {
            open.extend(f.block(block).end.targets().map(|to| to.block));
            open.extend(f.pauses.iter().filter(|pause| pause.0 == block).map(|pause| pause.1));
        }
    }
    for block in f.all_blocks().filter(|block| !seen[block.0 as usize]) {
        f.body(block).for_each(|v| f.ops[v.0 as usize] = Op::Gone);
        f.blocks[block.0 as usize].end = End::Never;
    }
}

struct Find<'f> {
    f: &'f Function,
    live: &'f [bool],
    home: Vec<u32>,
    edges: Edges,
    /// The last block of the code that runs at every call.
    last: Block,
    pauses: &'f [(Block, Block)],
}

impl Find<'_> {
    /// Whether a value is computed again after a pause, from something else that is saved. The
    /// address of items isn't worth saving, and has no place in an object.
    fn is_made_again(&self, v: Val) -> bool {
        let op = self.f.op(v);
        matches!(op, Op::Unary(Unary::Known, _) | Op::Part(Part::Items, _) | Op::Table(_) | Op::Text(_) | Op::Whole(_))
    }

    /// For each block, the values that it or a later one needs from earlier blocks. And for each
    /// value, whether it is needed after a pause that comes after it.
    fn needed(&self) -> (Vec<Vec<Val>>, Vec<bool>) {
        let f = self.f;
        let matters = |v: Val| !f.op(v).is_constant() && self.home[v.0 as usize] > self.last.0;
        let mut uses = vec![];
        for block in f.all_blocks() {
            let mut each = |v: Val| {
                if self.home[v.0 as usize] != block.0 && matters(v) {
                    uses.push((v, block.0));
                }
            };
            f.body(block).for_each(|v| f.uses(f.op(v), &mut each));
            uses_at_end(f, f.block(block).end, self.live, each);
        }
        for l in f.loops.iter().filter_map(|l| Some((l.header, l.counter?))) {
            let (header, counter) = l;
            for v in [counter.low, counter.high, counter.step] {
                if self.home[v.0 as usize] != header.0 && matters(v) {
                    uses.push((v, header.0));
                }
            }
        }
        loop {
            let before = |block: u32, open: &mut Vec<u32>| {
                open.extend(self.edges.of(Block(block)).map(|(from, _)| from.0));
                open.extend(self.pauses.iter().filter(|pause| pause.1.0 == block).map(|pause| pause.0.0));
            };
            let needed = needed_from_outside(f.blocks.len(), uses.clone(), |v| self.home[v.0 as usize], before);
            // A value that is computed again needs its operands.
            let count = uses.len();
            for &(_, to) in self.pauses {
                for &v in needed[to.0 as usize].iter().filter(|v| self.is_made_again(**v)) {
                    f.uses(f.op(v), |from| {
                        if matters(from) && self.home[from.0 as usize] != to.0 && !needed[to.0 as usize].contains(&from)
                        {
                            uses.push((from, to.0));
                        }
                    });
                }
            }
            if uses.len() == count {
                let mut crosses = vec![false; f.ops.len()];
                for (_, to) in self.pauses {
                    needed[to.0 as usize].iter().for_each(|v| crosses[v.0 as usize] = true);
                }
                return (needed, crosses);
            }
        }
    }
}

struct Cut<'f> {
    to: Rebuild<'f>,
    live: &'f [bool],
    edges: Edges,
    state: u32,
    start: Block,
    last: Block,
    pauses: &'f [(Block, Block)],
    saved: &'f [Vec<Val>],
    places: &'f HashMap<Val, u32>,
    loops: &'f [Around],
    needed: &'f [Vec<Val>],
    /// The values that can have several definitions in the new function.
    crosses: &'f [bool],
    made_again: Vec<bool>,
    /// The old block that is being copied.
    now: Block,
    /// The new number of each value at this point.
    values: Vec<Val>,
    /// The constants that the current new block has.
    constants: HashMap<Val, Val>,
    /// The new number of each old block, or of the first one that it became.
    blocks: Vec<Block>,
    /// The values that exist at the end of each old block.
    at_end: Vec<Values>,
    /// The values that exist where the function goes on after each pause.
    resumed: Vec<Values>,
    /// What each block takes in addition to its own parameters.
    takes: Vec<Vec<Val>>,
    /// The jumps that still need these values: the new block, and the old one that it belongs to.
    open: Vec<(Block, Block)>,
    /// The start, the end and the step of the counter of each loop.
    counters: Vec<Option<[Val; 3]>>,
    /// The number from the object that says where to go on, and the object.
    read: Option<(Val, Val)>,
}

/// A place to go on at: the start, a pause, or a loop with some pauses.
#[derive(Clone, Copy)]
enum Next {
    Start,
    Pause(usize),
    Loop(usize),
}

impl<'f> Cut<'f> {
    fn get(&mut self, v: Val) -> Val {
        let op = self.to.old.op(v);
        if !op.is_constant() {
            return self.values[v.0 as usize];
        }
        if let Some(&here) = self.constants.get(&v) {
            return here;
        }
        let here = self.to.emit(op, self.to.old.ty(v));
        self.constants.insert(v, here);
        here
    }

    fn start(&mut self) -> Block {
        self.constants.clear();
        // `find_parents` sets the parent in the end.
        self.to.start(Block(0))
    }

    fn nothing(&mut self, ty: Type) -> Val {
        let op = match ty {
            Type::Int => Op::Int(0),
            Type::Float => Op::Float(0.0),
            Type::Bool => Op::Bool(false),
            _ => Op::Null,
        };
        self.to.emit(op, ty)
    }

    fn around(&self, header: Block) -> Option<usize> {
        self.loops.iter().position(|l| l.header == header)
    }

    fn block(&mut self, block: Block) {
        let f = self.to.old;
        let data = *f.block(block);
        self.now = block;
        self.to.place = data.place;
        let here = self.start();
        self.blocks.push(here);
        let from: Vec<Block> = self.edges.of(block).map(|(from, _)| from).filter(|from| *from < block).collect();
        let pause = self.pauses.iter().position(|pause| pause.1 == block);
        let around = self.around(block);

        for param in f.params(block).filter(|p| self.live[p.0 as usize] || block.0 == 0) {
            self.to.now = param;
            self.values[param.0 as usize] = self.to.param(f.ty(param));
        }
        let wanted: Vec<Val> =
            self.needed[block.0 as usize].iter().copied().filter(|v| self.crosses[v.0 as usize]).collect();
        if let Some(index) = around {
            self.takes[block.0 as usize] = self.loops[index].takes.clone();
        } else if let Some(pause) = pause {
            for &v in wanted.iter().filter(|v| !self.made_again[v.0 as usize]) {
                self.values[v.0 as usize] = self.resumed[pause][&v];
            }
            wanted.iter().for_each(|&v| self.make_again(v));
        } else if let [first, others @ ..] = &from[..] {
            // Only what isn't the same on every way becomes a parameter.
            let of = |block: &Block, v: &Val| self.at_end[block.0 as usize].get(v).copied();
            let (same, differs): (Vec<Val>, Vec<Val>) =
                wanted.iter().partition(|v| others.iter().all(|other| of(other, v) == of(first, v)));
            let same: Vec<(Val, Val)> = same.into_iter().filter_map(|v| Some((v, of(first, &v)?))).collect();
            same.into_iter().for_each(|(v, new)| self.values[v.0 as usize] = new);
            self.takes[block.0 as usize] = differs;
        }
        for v in self.takes[block.0 as usize].clone() {
            self.to.now = v;
            self.values[v.0 as usize] = self.to.param(f.ty(v));
        }
        if let Some(index) = around {
            self.enter_loop(index);
        }

        for v in f.body(block).filter(|v| f.op(*v) != Op::Gone) {
            self.op(v);
        }
        self.to.now = f.body(block).last().unwrap_or(self.to.now);
        self.end(block, data.end);
    }

    /// Computes a value again that wasn't saved.
    fn make_again(&mut self, v: Val) {
        let f = self.to.old;
        if self.made_again[v.0 as usize] {
            f.uses(f.op(v), |from| {
                if self.made_again[from.0 as usize] {
                    self.make_again(from);
                }
            });
            self.op(v);
        }
    }

    fn op(&mut self, v: Val) {
        let f = self.to.old;
        let op = f.op(v);
        if op.is_constant() {
            return;
        }
        self.to.now = v;
        f.uses(op, |used| _ = self.get(used));
        let get = |v: Val| self.constants.get(&v).copied().unwrap_or(self.values[v.0 as usize]);
        let new = match op {
            Op::Call(callee, args) => Op::Call(callee, copied(&mut self.to, args, get)),
            Op::Wide(callee, args, is_new) => Op::Wide(callee, copied(&mut self.to, args, get), is_new),
            Op::Runtime(routine, args) => Op::Runtime(routine, copied(&mut self.to, args, get)),
            op => op.with(get),
        };
        let new = self.to.emit(new, f.ty(v));
        self.values[v.0 as usize] = new;
        if let (Op::Get(object, at), true) = (op, self.now.0 == 0)
            && at == self.state
        {
            self.read = Some((new, self.values[object.0 as usize]));
        }
    }

    /// The first block of a loop only decides whether a round starts, or the function goes on
    /// inside.
    fn enter_loop(&mut self, index: usize) {
        let loops = self.loops;
        let l = &loops[index];
        let resume = self.to.param(Type::Int);
        let zero = self.to.emit(Op::Int(0), Type::Int);
        let is_round = self.to.emit(Op::Compare(Order::Eq, resume, zero), Type::Bool);
        let here = Block(self.to.new.blocks.len() as u32 - 1);
        let mut known = Values::new();
        for &v in &l.wanted {
            known.insert(v, self.values[v.0 as usize]);
        }
        let inside = self.next_ones(Some(index));
        let go_on = match inside[..] {
            [next] => self.jump_on(next, &known, resume),
            _ => {
                let first = self.start();
                self.choose(&inside, resume, |cut, next| cut.jump_on(next, &known, resume));
                Target { block: first, args: List::default() }
            }
        };
        let round = self.start();
        let round = Target { block: round, args: List::default() };
        self.to.new.blocks[here.0 as usize].end = End::Branch(is_round, round, go_on);
    }

    /// The places to go on at directly inside of a loop, or directly in the function without one.
    fn next_ones(&self, around: Option<usize>) -> Vec<Next> {
        let is_within = |inner: usize, outer: usize| {
            let (a, b) = (&self.loops[inner], &self.loops[outer]);
            inner != outer
                && b.header < a.header
                && b.first <= a.first
                && a.last <= b.last
                && self.is_in(a.header, outer)
        };
        let closest = |inside: &dyn Fn(usize) -> bool| {
            (0..self.loops.len()).filter(|&l| inside(l)).max_by_key(|&l| self.loops[l].header.0)
        };
        let loops = (0..self.loops.len()).filter(|&l| closest(&|outer| is_within(l, outer)) == around);
        let pauses = (0..self.pauses.len()).filter(|&k| closest(&|l| self.is_in(self.pauses[k].1, l)) == around);
        let mut all: Vec<(usize, Next)> = loops.map(|l| (self.loops[l].first, Next::Loop(l))).collect();
        all.extend(pauses.map(|k| (k, Next::Pause(k))));
        all.sort_by_key(|next| next.0);
        let start = around.is_none().then_some(Next::Start);
        start.into_iter().chain(all.into_iter().map(|next| next.1)).collect()
    }

    fn is_in(&self, block: Block, l: usize) -> bool {
        let header = self.loops[l].header;
        let of = self.to.old.loops.iter().find(|of| of.header == header).expect("it is one of them");
        header <= block && block < of.end
    }

    /// Goes to one of several places, by the number that says where to go on.
    fn choose(&mut self, all: &[Next], state: Val, mut go: impl FnMut(&mut Self, Next) -> Target) {
        let (&last, others) = all.split_last().expect("there is something to go on with");
        for &next in others {
            let here = self.to.new.blocks.len() - 1;
            let up_to = match next {
                Next::Start => 0,
                Next::Pause(k) => k + 1,
                Next::Loop(l) => self.loops[l].last + 1,
            };
            let up_to = self.to.emit(Op::Int(up_to as i64), Type::Int);
            let is_here = self.to.emit(Op::Compare(Order::Le, state, up_to), Type::Bool);
            let yes = go(self, next);
            let no = self.start();
            self.to.new.blocks[here].end = End::Branch(is_here, yes, Target { block: no, args: List::default() });
        }
        let here = self.to.new.blocks.len() - 1;
        let to = go(self, last);
        self.to.new.blocks[here].end = End::Jump(to);
    }

    /// The jump to a place to go on at, with the values that are known here.
    fn jump_on(&mut self, next: Next, known: &Values, state: Val) -> Target {
        let f = self.to.old;
        match next {
            Next::Start => Target { block: Block(OLD | self.start.0), args: List::default() },
            Next::Pause(k) => {
                self.resumed[k] = self.saved[k].iter().map(|v| (*v, known[v])).collect();
                Target { block: Block(OLD | self.pauses[k].1.0), args: List::default() }
            }
            Next::Loop(l) => {
                let loops = self.loops;
                let l = &loops[l];
                let own = f.params(l.header).filter(|p| self.live[p.0 as usize]);
                let all: Vec<Val> = own.chain(l.takes.iter().copied()).collect();
                let mut args = vec![];
                for v in all {
                    args.push(match known.get(&v).filter(|_| l.wanted.contains(&v)) {
                        Some(&value) => value,
                        None => self.nothing(f.ty(v)),
                    });
                }
                args.push(state);
                Target { block: Block(OLD | l.header.0), args: self.to.list(args) }
            }
        }
    }

    /// The end of the code that runs at every call. It loads everything from the object that is
    /// needed where the function goes on, and goes there.
    fn go_on(&mut self) {
        let (state, object) = self.read.expect("it reads this first");
        let all = self.next_ones(None);
        self.choose(&all, state, |cut, next| {
            let wanted = match next {
                Next::Start => return cut.jump_on(next, &Values::new(), state),
                Next::Pause(k) => &cut.saved[k],
                Next::Loop(l) => &cut.loops[l].wanted,
            };
            let here = cut.start();
            let mut known = Values::new();
            for &v in wanted {
                let (ty, at) = (cut.to.old.ty(v), cut.places[&v]);
                cut.to.now = v;
                let mut value = cut.to.emit(Op::Get(object, at), ty);
                if ty.is_ref() {
                    let nothing = cut.to.emit(Op::Null, ty);
                    cut.to.emit(Op::Set(object, at, nothing), Type::Nothing);
                    value = cut.to.emit(Op::Unary(Unary::Moved, value), ty);
                }
                known.insert(v, value);
            }
            let to = cut.jump_on(next, &known, state);
            cut.to.end(End::Jump(to));
            Target { block: here, args: List::default() }
        });
    }

    fn end(&mut self, block: Block, end: End) {
        let f = self.to.old;
        if block == self.last {
            return self.go_on();
        }
        let here = Block(self.to.new.blocks.len() as u32 - 1);
        let end = match end {
            End::Return(value) => {
                let pause = self.pauses.iter().position(|pause| pause.0 == block);
                if let Some((_, object)) = self.read.filter(|_| block > self.last) {
                    for &v in pause.map_or(&[][..], |k| &self.saved[k]) {
                        let (value, at) = (self.get(v), self.places[&v]);
                        self.to.emit(Op::Set(object, at, value), Type::Nothing);
                    }
                    let next = pause.map_or(FINISHED, |k| k as i64 + 1);
                    let next = self.to.emit(Op::Int(next), Type::Int);
                    self.to.emit(Op::Set(object, self.state, next), Type::Nothing);
                }
                let value = value.map(|v| self.get(v));
                End::Return(value)
            }
            End::Branch(test, yes, no) => {
                let test = self.get(test);
                let (yes, no) = (self.target(yes), self.target(no));
                End::Branch(test, yes, no)
            }
            End::Jump(to) => End::Jump(self.target(to)),
            end => end,
        };
        self.to.end(end);
        self.open.push((here, block));
        let later = f.block(block).end.targets().flat_map(|to| self.needed[to.block.0 as usize].iter());
        let later = later.filter(|v| self.crosses[v.0 as usize]);
        self.at_end[block.0 as usize] = later.map(|&v| (v, self.values[v.0 as usize])).collect();
    }

    /// The jump to another old block. What that block takes in addition is only known in advance
    /// for a loop.
    fn target(&mut self, to: Target) -> Target {
        let f = self.to.old;
        let args = f.list(to.args).iter().zip(f.params(to.block)).filter(|(_, p)| self.live[p.0 as usize]);
        let mut args: Vec<Val> = args.map(|(&a, _)| a).collect::<Vec<_>>().into_iter().map(|a| self.get(a)).collect();
        if let Some(index) = self.around(to.block) {
            let (needed, loops) = (&self.needed[to.block.0 as usize], self.loops);
            for &v in &loops[index].takes {
                args.push(if needed.contains(&v) { self.values[v.0 as usize] } else { self.nothing(f.ty(v)) });
            }
            args.push(self.to.emit(Op::Int(0), Type::Int));
        }
        if let Some(index) = f.loops.iter().position(|l| l.header == to.block && self.now < to.block)
            && let Some(counter) = f.loops[index].counter
        {
            self.counters[index] = Some([counter.low, counter.high, counter.step].map(|v| self.get(v)));
        }
        Target { block: Block(OLD | to.block.0), args: self.to.list(args) }
    }

    fn finish(mut self) -> Function {
        for (here, block) in std::mem::take(&mut self.open) {
            let end = self.to.new.block(here).end;
            let mut full = |to: Target| {
                let old = Block(to.block.0 & !OLD);
                let takes = &self.takes[old.0 as usize];
                if takes.is_empty() || self.loops.iter().any(|l| l.header == old) {
                    return to;
                }
                let more = takes.iter().map(|v| self.at_end[block.0 as usize][v]);
                let args: Vec<Val> = self.to.new.list(to.args).iter().copied().chain(more).collect();
                Target { args: self.to.list(args), ..to }
            };
            let end = match end {
                End::Jump(to) => End::Jump(full(to)),
                End::Branch(test, yes, no) => End::Branch(test, full(yes), full(no)),
                end => end,
            };
            self.to.new.blocks[here.0 as usize].end = end;
        }
        let new = |to: Target| match to.block.0 & OLD {
            0 => to,
            _ => Target { block: self.blocks[(to.block.0 & !OLD) as usize], ..to },
        };
        for data in &mut self.to.new.blocks {
            data.end = match data.end {
                End::Jump(to) => End::Jump(new(to)),
                End::Branch(test, yes, no) => End::Branch(test, new(yes), new(no)),
                end => end,
            };
        }
        let old = self.to.old;
        let end = Block(self.to.new.blocks.len() as u32);
        let loops = old.loops.iter().zip(&self.counters).map(|(l, counter)| Loop {
            header: self.blocks[l.header.0 as usize],
            end: self.blocks.get(l.end.0 as usize).copied().unwrap_or(end),
            counter: l.counter.and_then(|c| {
                let [low, high, step] = (*counter)?;
                Some(Counter { param: self.values[c.param.0 as usize], low, high, step })
            }),
            ..*l
        });
        let loops = loops.collect();
        let mut f = self.to.new;
        f.loops = loops;
        find_parents(&mut f);
        f
    }
}

fn copied(to: &mut Rebuild, args: List, get: impl Fn(Val) -> Val) -> List {
    let args: Vec<Val> = to.old.list(args).iter().map(|&a| get(a)).collect();
    to.list(args)
}

/// Finds the closest block that every path to each block goes through. The only jumps back lead to
/// the start of a loop, from inside of it.
fn find_parents(f: &mut Function) {
    let edges = Edges::new(f);
    for block in 1..f.blocks.len() as u32 {
        let mut parent: Option<Block> = None;
        for (from, _) in edges.of(Block(block)).filter(|(from, _)| from.0 < block) {
            parent = Some(parent.map_or(from, |other| common_parent(f, other, from)));
        }
        f.blocks[block as usize].parent = parent.unwrap_or(Block(0));
    }
}

/// The closest block that every path to both of these goes through.
pub(crate) fn common_parent(f: &Function, mut a: Block, mut b: Block) -> Block {
    while a != b {
        if a > b {
            a = f.block(a).parent;
        } else {
            b = f.block(b).parent;
        }
    }
    a
}

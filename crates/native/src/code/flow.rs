//! Finds out where the values of a function are needed, before they get registers.

use super::order::{exists, order};
use super::{Call, Callee, Class, Code, Inst, Machine, NONE, Place, Selected, Value};

/// How a value is used.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// It must be in a register.
    Register,
    /// It can be anywhere, but a register is best.
    Place,
    /// It almost never matters where it is.
    Rare,
}

/// A place in the order of the code. Each instruction has one, and so do both ends of a block.
pub type Position = u32;
pub const NEVER: Position = LAST - 1;
/// Says about a use that the value isn't needed any more afterwards.
pub const LAST: u32 = 1 << 31;

/// The loop that some code isn't in.
pub const NO_LOOP: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub struct Loop {
    pub header: u32,
    /// The first block after it.
    pub end: u32,
    pub outer: u32,
    pub depth: u32,
    pub start: Position,
    /// Its last position, without the blocks that rarely run.
    pub finish: Position,
    /// The first call that loses registers.
    pub first_call: Position,
    /// For ints and floats, how many values need a register at the same time.
    pub most: [u32; 2],
    /// The same for those that are needed after a call.
    pub most_at_calls: [u32; 2],
    /// How many of them only wait for the end of the loop.
    pub idle: [u32; 2],
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Span {
    pub start: Position,
    pub finish: Position,
    /// The innermost loop, or [`NO_LOOP`].
    pub inside: u32,
    /// The values from before that it or a later one needs, in [`Flow::live`].
    pub live: (u32, u32),
    /// The blocks that lead here, in [`Flow::before`].
    pub before: (u32, u32),
}

pub struct Flow {
    /// The blocks in the order of their code. Those that rarely run come last.
    pub order: Vec<u32>,
    pub blocks: Vec<Span>,
    pub loops: Vec<Loop>,
    pub live: Vec<Value>,
    pub before: Vec<u32>,
    /// For each use and each definition, from the last one to the first, where the value is
    /// used next, and [`LAST`] if no way from there leads to a use.
    pub uses: Vec<u32>,
    /// How many calls a value has to survive. Those in loops count more.
    pub crosses: Vec<u32>,
    /// The first and the last position where each value is needed.
    pub spans: Vec<(Position, Position)>,
    /// Which register would be good for a value: `r | LAST` for the register `r`, or the
    /// parameter of a block that it becomes. Or [`NONE`].
    pub wishes: Vec<u32>,
    /// The constants that each loop uses, as pairs.
    pub constants: Vec<(u32, Value)>,
}

/// Collects all values that an instruction uses, in the order of [`Flow::uses`]. Constants only
/// count where they must be in a register. What a call needs after it returned is in
/// [`needs_after`].
pub fn uses(code: &Selected, inst: &Inst, into: &mut Vec<(Value, Kind)>) {
    into.clear();
    into.extend(inst.args.iter().filter(|&&arg| arg != NONE).map(|&arg| (arg, Kind::Register)));
    let (list, kind) = match inst.code {
        Code::Call(call) => (code.calls[call as usize].args(), Kind::Place),
        Code::Rare(_, call) => (code.calls[call as usize].args(), Kind::Rare),
        Code::Leave(_, exit) => (code.exits[exit as usize].needs.unwrap_or((0, 0)), Kind::Rare),
        _ => return,
    };
    into.extend(variables(code, list).map(|value| (value, kind)));
}

/// What the wide version needs if it goes on after this instruction, which is a call.
pub fn needs_after(code: &Selected, inst: &Inst) -> impl DoubleEndedIterator<Item = Value> {
    let lands = if let Code::Call(call) = inst.code { code.calls[call as usize].lands } else { None };
    variables(code, lands.and_then(|exit| code.exits[exit as usize].needs).unwrap_or((0, 0)))
}

fn variables(code: &Selected, (first, end): (u32, u32)) -> impl DoubleEndedIterator<Item = Value> {
    let values = code.values[first as usize..end as usize].iter().copied();
    values.filter(|&value| code.constant[value as usize] == NONE)
}

/// The parameters that get values at the very end of a block, and which ones. Constants are left
/// out.
pub fn moved(code: &Selected, block: u32) -> impl DoubleEndedIterator<Item = (Value, Value)> {
    let ways = code.blocks[block as usize].ways;
    let moves = ways.into_iter().flat_map(|way| &code.moves[way.moves.0 as usize..way.moves.1 as usize]);
    moves.copied().filter(|&(_, value)| code.constant[value as usize] == NONE)
}

/// Where a function gets its arguments. Routines get the context before them.
pub fn places<M: Machine>(classes: impl Iterator<Item = Class>, is_routine: bool) -> impl Iterator<Item = Place> {
    let mut registers = [&M::INT_ARGS[is_routine as usize..], M::FLOAT_ARGS];
    let mut pushed = 0;
    classes.map(move |class| match registers[class as usize].split_off_first() {
        Some(&register) => Place::Register(register),
        None => {
            pushed += 1;
            Place::Pushed(pushed - 1)
        }
    })
}

/// The arguments of a call, and where it expects them.
pub fn arguments<M: Machine>(code: &Selected, call: &Call) -> impl Iterator<Item = (Value, Place)> {
    let values = &code.values[call.first as usize..(call.first + call.count) as usize];
    let count = values.len() - call.wide.is_some() as usize;
    let classes = values[..count].iter().map(|&value| code.classes[value as usize]);
    let all = places::<M>(classes, matches!(call.callee, Callee::Routine(_)));
    // The one that chooses between both versions is only for the call itself.
    values.iter().copied().zip(all.chain([Place::Register(M::TEST)]))
}

pub fn targets(code: &Selected, block: u32) -> impl Iterator<Item = u32> {
    code.blocks[block as usize].ways.into_iter().map(|way| way.to).filter(|&to| to != NONE)
}

/// The first block after each loop, at its header. A jump back is what makes one.
fn loop_ends(code: &Selected, cold: &[bool]) -> Vec<u32> {
    let mut ends = vec![0; code.blocks.len()];
    for block in (0..ends.len() as u32).filter(|&block| exists(code, block) && !cold[block as usize]) {
        for to in targets(code, block).filter(|to| *to <= block) {
            ends[to as usize] = ends[to as usize].max(block + 1);
        }
    }
    ends
}

/// The start of each part of a list that `counts` splits up.
fn ranges(counts: &[u32]) -> Vec<(u32, u32)> {
    let mut end = 0;
    let range = |&count: &u32| {
        end += count;
        (end - count, end - count)
    };
    counts.iter().map(range).collect()
}

impl Flow {
    pub fn new<M: Machine>(code: &Selected, cold: &[bool]) -> Flow {
        let count = code.blocks.len();
        let mut flow = Flow {
            order: vec![],
            blocks: vec![Span { inside: NO_LOOP, ..Span::default() }; count],
            loops: vec![],
            live: vec![],
            before: vec![],
            uses: vec![],
            crosses: vec![0; code.classes.len()],
            spans: vec![(NEVER, 0); code.classes.len()],
            wishes: vec![NONE; code.classes.len()],
            constants: vec![],
        };
        flow.find_ways(code);
        let ends = loop_ends(code, cold);
        flow.order = order(code, cold, &ends, |block| flow.before(block));
        flow.find_loops(code, cold, &ends);
        flow.find_live(code);
        flow.look_back::<M>(code, cold);
        flow
    }

    pub fn live(&self, block: u32) -> &[Value] {
        let (first, end) = self.blocks[block as usize].live;
        &self.live[first as usize..end as usize]
    }

    pub fn before(&self, block: u32) -> &[u32] {
        let (first, end) = self.blocks[block as usize].before;
        &self.before[first as usize..end as usize]
    }

    /// Places the blocks, and finds out about the loops.
    fn find_loops(&mut self, code: &Selected, cold: &[bool], ends: &[u32]) {
        let mut position = 0;
        for &block in &self.order {
            // The start comes before the first instruction, and the end after the last one.
            let place = &mut self.blocks[block as usize];
            let b = &code.blocks[block as usize];
            place.start = position;
            place.finish = position + b.end - b.start + 1;
            position = place.finish + 1;
        }
        let mut inside = NO_LOOP;
        for block in 0..self.blocks.len() as u32 {
            while inside != NO_LOOP && self.loops[inside as usize].end <= block {
                inside = self.loops[inside as usize].outer;
            }
            if cold[block as usize] {
                continue;
            }
            let place = self.blocks[block as usize];
            if ends[block as usize] > 0 {
                let around = self.loops.get(inside as usize);
                self.loops.push(Loop {
                    header: block,
                    end: around.map_or(u32::MAX, |around| around.end).min(ends[block as usize]),
                    outer: inside,
                    depth: around.map_or(0, |around| around.depth) + 1,
                    start: place.start,
                    finish: place.finish,
                    first_call: NEVER,
                    most: [0; 2],
                    most_at_calls: [0; 2],
                    idle: [0; 2],
                });
                inside = self.loops.len() as u32 - 1;
            }
            self.blocks[block as usize].inside = inside;
            let mut around = inside;
            while let Some(l) = self.loops.get_mut(around as usize) {
                l.finish = l.finish.max(place.finish);
                around = l.outer;
            }
        }
    }

    fn find_ways(&mut self, code: &Selected) {
        let mut counts = vec![0; self.blocks.len()];
        let all = || (0..code.blocks.len() as u32).filter(|&block| exists(code, block));
        all().for_each(|block| targets(code, block).for_each(|to| counts[to as usize] += 1));
        self.before = vec![0; counts.iter().sum::<u32>() as usize];
        for (place, range) in self.blocks.iter_mut().zip(ranges(&counts)) {
            place.before = range;
        }
        for block in all() {
            for to in targets(code, block) {
                let end = &mut self.blocks[to as usize].before.1;
                self.before[*end as usize] = block;
                *end += 1;
            }
        }
    }

    /// Finds the values that are needed in other blocks than their own: from each use, it goes
    /// back on all ways up to where the value is made.
    fn find_live(&mut self, code: &Selected) {
        let count = code.classes.len();
        let (mut home, mut seen) = (vec![NONE; count], vec![NONE; count]);
        let mut far: Vec<(Value, u32)> = vec![];
        let mut list = vec![];
        for (block, b) in (0..).zip(&code.blocks) {
            let params = &code.params[b.params.0 as usize..b.params.1 as usize];
            params.iter().for_each(|&param| home[param as usize] = block);
            let mut add = |home: &[u32], value: Value| {
                let is_new = home[value as usize] != block && seen[value as usize] != block;
                if is_new && code.constant[value as usize] == NONE {
                    seen[value as usize] = block;
                    far.push((value, block));
                }
            };
            for inst in &code.insts[b.start as usize..b.end as usize] {
                uses(code, inst, &mut list);
                list.iter().for_each(|&(value, _)| add(&home, value));
                needs_after(code, inst).for_each(|value| add(&home, value));
                if inst.to != NONE {
                    home[inst.to as usize] = block;
                }
            }
            moved(code, block).for_each(|(_, value)| add(&home, value));
        }
        let far = sorted(&far, count);
        let mut marks = vec![NONE; self.blocks.len()];
        let mut found: Vec<(u32, Value)> = vec![];
        let mut open = vec![];
        for (value, block) in far {
            open.push(block);
            while let Some(block) = open.pop() {
                if marks[block as usize] != value && home[value as usize] != block {
                    marks[block as usize] = value;
                    found.push((block, value));
                    open.extend(self.before(block));
                }
            }
        }
        let mut counts = vec![0; self.blocks.len()];
        found.iter().for_each(|pair| counts[pair.0 as usize] += 1);
        for ((place, (first, _)), count) in self.blocks.iter_mut().zip(ranges(&counts)).zip(counts) {
            place.live = (first, first + count);
        }
        self.live = sorted(&found, self.blocks.len()).into_iter().map(|pair| pair.1).collect();
    }

    /// Goes over all code from its end to its start, and notes for each use when the next one is.
    fn look_back<M: Machine>(&mut self, code: &Selected, cold: &[bool]) {
        let count = code.classes.len();
        let mut back = Back {
            flow: self,
            code,
            alive: vec![NONE; count],
            since: vec![0; count],
            next: vec![NEVER; count],
            calls: 0,
            now: [0; 2],
            most: [0; 2],
            block: NONE,
        };
        let mut list = vec![];
        for index in (0..back.flow.order.len()).rev() {
            let block = back.flow.order[index];
            back.block::<M>(block, cold[block as usize], &mut list);
        }
        // A loop also uses what those inside of it do.
        for index in 0..self.constants.len() {
            let (inside, value) = self.constants[index];
            let mut around = self.loops[inside as usize].outer;
            while around != NO_LOOP {
                self.constants.push((around, value));
                around = self.loops[around as usize].outer;
            }
        }
        self.constants.sort_unstable();
        self.constants.dedup();
    }

    /// The loop around a block and all those around that one.
    pub fn around(&self, inside: u32) -> impl Iterator<Item = u32> {
        let exists = |l: u32| Some(l).filter(|&l| l != NO_LOOP);
        std::iter::successors(exists(inside), move |&l| exists(self.loops[l as usize].outer))
    }
}

/// The way back through the code.
struct Back<'t> {
    flow: &'t mut Flow,
    code: &'t Selected,
    /// The last block in which each value was alive, where the way is right now.
    alive: Vec<u32>,
    /// What `calls` was when it got alive.
    since: Vec<u32>,
    next: Vec<Position>,
    /// The weight of all calls so far.
    calls: u32,
    /// How many values of each class are alive, and the most of them in this block.
    now: [u32; 2],
    most: [u32; 2],
    block: u32,
}

impl Back<'_> {
    /// Something needs the value here. Returns the note about that.
    fn needed(&mut self, value: Value, position: Position) -> u32 {
        let v = value as usize;
        let next = self.next[v];
        if self.alive[v] == self.block {
            return next;
        }
        self.alive[v] = self.block;
        self.since[v] = self.calls;
        self.flow.spans[v].1 = self.flow.spans[v].1.max(position);
        let class = self.code.classes[v] as usize;
        self.now[class] += 1;
        self.most[class] = self.most[class].max(self.now[class]);
        next | LAST
    }

    /// The value doesn't exist before this. Returns the note about that.
    fn begins(&mut self, value: Value, position: Position) -> u32 {
        let v = value as usize;
        let span = &mut self.flow.spans[v];
        *span = (span.0.min(position), span.1.max(position));
        if self.alive[v] != self.block {
            return self.next[v] | LAST;
        }
        self.alive[v] = NONE;
        self.now[self.code.classes[v] as usize] -= 1;
        self.flow.crosses[v] = self.flow.crosses[v].saturating_add(self.calls - self.since[v]);
        self.next[v]
    }

    fn block<M: Machine>(&mut self, block: u32, is_cold: bool, list: &mut Vec<(Value, Kind)>) {
        let code = self.code;
        let (place, b) = (self.flow.blocks[block as usize], &code.blocks[block as usize]);
        let weight = match self.flow.loops.get(place.inside as usize) {
            _ if is_cold => 0,
            Some(l) => 1 << (3 * l.depth.min(5)),
            None => 1,
        };
        (self.block, self.calls, self.now, self.most) = (block, 0, [0; 2], [0; 2]);
        for to in targets(code, block) {
            let (first, end) = self.flow.blocks[to as usize].live;
            for index in first..end {
                self.needed(self.flow.live[index as usize], place.finish);
            }
        }
        for (param, value) in moved(code, block).rev() {
            let note = self.needed(value, place.finish);
            self.flow.uses.push(note);
            self.next[value as usize] = place.finish;
            self.flow.wishes[value as usize] = param;
        }
        let insts = &code.insts[b.start as usize..b.end as usize];
        for (index, inst) in insts.iter().enumerate().rev() {
            let position = place.start + 1 + index as u32;
            if inst.to != NONE {
                let note = self.begins(inst.to, position);
                self.flow.uses.push(note);
            }
            for value in needs_after(code, inst).rev() {
                let note = self.needed(value, position);
                self.flow.uses.push(note);
            }
            self.wish::<M>(inst);
            if matches!(inst.code, Code::Call(_)) && weight > 0 {
                self.calls = self.calls.saturating_add(weight);
                let mut around = place.inside;
                while let Some(l) = self.flow.loops.get_mut(around as usize) {
                    l.first_call = position;
                    l.most_at_calls = [0, 1].map(|class| l.most_at_calls[class].max(self.now[class]));
                    around = l.outer;
                }
            }
            uses(code, inst, list);
            for &(value, kind) in list.iter().rev() {
                let note = if code.constant[value as usize] == NONE {
                    self.needed(value, position)
                } else {
                    if place.inside != NO_LOOP && !is_cold {
                        self.flow.constants.push((place.inside, value));
                    }
                    self.next[value as usize]
                };
                self.flow.uses.push(note);
                if kind != Kind::Rare {
                    self.next[value as usize] = position;
                }
            }
        }
        for &param in code.params[b.params.0 as usize..b.params.1 as usize].iter().rev() {
            let note = self.begins(param, place.start);
            self.flow.uses.push(note);
        }
        let mut around = if is_cold { NO_LOOP } else { place.inside };
        while let Some(l) = self.flow.loops.get_mut(around as usize) {
            l.most = [0, 1].map(|class| l.most[class].max(self.most[class]));
            around = l.outer;
        }
        for index in place.live.0..place.live.1 {
            let value = self.flow.live[index as usize];
            self.begins(value, place.start);
            if let Some(l) = self.flow.loops.get_mut(place.inside as usize)
                && l.header == block
                && self.next[value as usize] > l.finish
            {
                l.idle[code.classes[value as usize] as usize] += 1;
            }
        }
    }

    /// Notes which registers would be good for what this instruction uses.
    fn wish<M: Machine>(&mut self, inst: &Inst) {
        let code = self.code;
        match inst.code {
            Code::Call(call) => {
                for (value, place) in arguments::<M>(code, &code.calls[call as usize]) {
                    // Whoever needs it after the call has better wishes.
                    if let Place::Register(register) = place
                        && self.alive[value as usize] != self.block
                    {
                        self.flow.wishes[value as usize] = register as u32 | LAST;
                    }
                }
            }
            Code::Return if inst.args[0] != NONE => {
                let is_int = code.classes[inst.args[0] as usize] == Class::Int;
                let register = if is_int { M::INT_RESULT } else { M::FLOAT_RESULT };
                self.flow.wishes[inst.args[0] as usize] = register as u32 | LAST;
            }
            Code::Move if self.alive[inst.args[0] as usize] != self.block => {
                self.flow.wishes[inst.args[0] as usize] = inst.to;
            }
            _ => {}
        }
    }
}

/// The pairs in the order of their keys, which are below `count`. Those with the same key stay in
/// their order.
fn sorted(pairs: &[(u32, u32)], count: usize) -> Vec<(u32, u32)> {
    let mut counts = vec![0; count];
    pairs.iter().for_each(|pair| counts[pair.0 as usize] += 1);
    let mut places = ranges(&counts);
    let mut result = vec![(0, 0); pairs.len()];
    for &pair in pairs {
        let place = &mut places[pair.0 as usize].1;
        result[*place as usize] = pair;
        *place += 1;
    }
    result
}

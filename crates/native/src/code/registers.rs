//! Finds a register for each value, and room on the stack for those that don't get one.
//!
//! It goes over the code once, from its start to its end, and always knows which value is in
//! which register. When a new value needs a register and none is free, the value that is needed
//! last goes to memory. A block starts with what one of the blocks before it ends with, and a loop
//! chooses for itself. In the end, wherever two blocks don't agree, a few moves on the way between
//! them make up for it.
//!
//! A value never changes, so it has to be written to memory at most once on every way.

use super::flow::{Flow, Kind, LAST, Loop, NEVER, NO_LOOP, Position, arguments, moved, needs_after, places, uses};
use super::moves::{self, Move};
use super::{Call, Callee, Class, Code, Constant, FLOATS, Inst, Machine, NONE, Place, Register, Selected, Set, Value};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::marker::PhantomData;

/// A value that should be in a register at the start of a block.
#[derive(Clone, Copy)]
struct Wanted {
    value: Value,
    /// The one that would be best, or [`NOWHERE`].
    register: Register,
    is_stored: bool,
    /// Whether it is a parameter of the block.
    is_new: bool,
}

/// The register of a value that has none.
pub const NOWHERE: Register = Register::MAX;

/// What is in the registers at some point: each value with its register, and whether it is in
/// memory too.
pub type State = Vec<(Register, Value, bool)>;

/// A function whose instructions have registers.
pub struct Allocated {
    pub insts: Vec<Inst>,
    /// The instructions of each block.
    pub blocks: Vec<(u32, u32)>,
    /// What happens on the two ways out of each block, as a part of `moves`.
    pub edges: Vec<[(u32, u32); 2]>,
    pub moves: Vec<Inst>,
    /// Where the values of calls and exits are, in the same order as [`Selected::values`].
    pub places: Vec<Place>,
    /// What goes to memory right before an instruction, in the order of the instructions.
    pub early: Vec<(u32, Register, i32)>,
    /// How many values the stack has room for.
    pub slots: u32,
    /// The registers it uses that belong to the caller.
    pub saved: Set,
    /// What is in the registers when each block starts.
    pub starts: Vec<State>,
    // Only for `check.rs`:
    /// Where each value is on the stack, or [`NO_SLOT`].
    pub slots_of: Vec<i32>,
    /// Which of the instructions aren't there to move something around.
    pub chosen: Vec<u32>,
}

pub const NO_SLOT: i32 = i32::MIN;

struct Registers<'t, M> {
    code: &'t mut Selected,
    flow: &'t Flow,
    /// How many of [`Flow::uses`] are left.
    uses: usize,
    // For each value:
    /// Where it is right now.
    home: Vec<Register>,
    next: Vec<Position>,
    used: Vec<Position>,
    /// The instruction after the one that makes it, its first register, and how deep in loops
    /// that is.
    born: Vec<(u32, Register, u32)>,
    /// It goes to memory right when it is made.
    is_early: Vec<bool>,
    has_slot: Vec<bool>,
    /// The register that it starts in, or that one of the values starts in that become it.
    first: Vec<Register>,
    /// The last block that needs it from before.
    here: Vec<u32>,
    // For each register:
    owner: [Value; 64],
    taken: Set,
    stored: Set,
    // About the current block:
    now: Position,
    inside: u32,
    depth: u32,
    /// The registers of the values that change in each round of the loops around, for each loop.
    claims: Vec<Set>,
    ends: Vec<Option<State>>,
    out: Allocated,
    moves: Vec<Move>,
    machine: PhantomData<M>,
}

pub fn bit(register: Register) -> Set {
    1 << register
}

/// The registers in a set, from the lowest one on.
pub fn each(mut set: Set) -> impl Iterator<Item = Register> {
    std::iter::from_fn(move || {
        let register = (set != 0).then(|| set.trailing_zeros() as Register);
        set &= set.wrapping_sub(1);
        register
    })
}

pub fn allocate<M: Machine>(code: &mut Selected, flow: &Flow) -> Allocated {
    let (values, blocks) = (code.classes.len(), code.blocks.len());
    let out = Allocated {
        insts: Vec::with_capacity(code.insts.len() + code.insts.len() / 2),
        blocks: vec![(0, 0); blocks],
        edges: vec![[(0, 0); 2]; blocks],
        moves: vec![],
        places: vec![Place::Stack(0); code.values.len()],
        early: vec![],
        slots: 0,
        saved: 0,
        starts: vec![vec![]; blocks],
        slots_of: vec![],
        chosen: vec![],
    };
    let mut registers = Registers::<M> {
        code,
        flow,
        uses: flow.uses.len(),
        home: vec![NOWHERE; values],
        next: vec![NEVER; values],
        used: vec![0; values],
        born: vec![(0, NOWHERE, 0); values],
        is_early: vec![false; values],
        has_slot: vec![false; values],
        first: vec![NOWHERE; values],
        here: vec![NONE; values],
        owner: [NONE; 64],
        taken: 0,
        stored: 0,
        now: 0,
        inside: NO_LOOP,
        depth: 0,
        claims: vec![0; flow.loops.len()],
        ends: vec![None; blocks],
        out,
        moves: vec![],
        machine: PhantomData,
    };
    let mut list = vec![];
    for &block in &flow.order {
        registers.block(block, &mut list);
    }
    registers.finish()
}

impl<M: Machine> Registers<'_, M> {
    // What is where

    fn is_constant(&self, value: Value) -> bool {
        self.code.constant[value as usize] != NONE
    }

    fn constant(&self, value: Value) -> Constant {
        self.code.constants[self.code.constant[value as usize] as usize]
    }

    fn class(&self, value: Value) -> Class {
        self.code.classes[value as usize]
    }

    fn occupy(&mut self, register: Register, value: Value, is_stored: bool) {
        self.owner[register as usize] = value;
        self.home[value as usize] = register;
        self.taken |= bit(register);
        self.stored = self.stored & !bit(register) | if is_stored { bit(register) } else { 0 };
        self.out.saved |= bit(register) & M::SAVED;
    }

    fn free(&mut self, register: Register) {
        self.home[self.owner[register as usize] as usize] = NOWHERE;
        self.taken &= !bit(register);
    }

    fn free_value(&mut self, value: Value) {
        if self.home[value as usize] != NOWHERE {
            self.free(self.home[value as usize]);
        }
    }

    fn state(&self) -> State {
        let with_value = |register| {
            let value = self.owner[register as usize];
            (register, value, self.stored & bit(register) != 0 || self.is_early[value as usize])
        };
        each(self.taken).map(with_value).collect()
    }

    fn place(&self, value: Value) -> Place {
        match self.home[value as usize] {
            NOWHERE if self.is_constant(value) => Place::Constant(self.constant(value)),
            NOWHERE => {
                debug_assert!(self.has_slot[value as usize], "the value {value} is nowhere");
                Place::Stack(value as i32)
            }
            register => Place::Register(register),
        }
    }

    fn emit(&mut self, code: Code, to: u32, arg: u32, from: u32) {
        self.out.insts.push(Inst { code, to, args: [arg, NONE, NONE, NONE], number: 0, from });
    }

    /// Makes sure that the value in a register is in memory too.
    fn store(&mut self, register: Register, from: u32) {
        let value = self.owner[register as usize];
        if self.is_constant(value) || self.stored & bit(register) != 0 || self.is_early[value as usize] {
            return;
        }
        self.has_slot[value as usize] = true;
        self.stored |= bit(register);
        if self.depth > self.born[value as usize].2 {
            // Once is better than in every round.
            self.is_early[value as usize] = true;
        } else {
            self.emit(Code::Spill(value as i32), NONE, register as u32, from);
        }
    }

    fn relocate(&mut self, from: Register, to: Register, origin: u32) {
        let (value, is_stored) = (self.owner[from as usize], self.stored & bit(from) != 0);
        self.emit(Code::Move, to as u32, from as u32, origin);
        self.free(from);
        self.occupy(to, value, is_stored);
    }

    // Choices

    /// How far away the next use is. In a loop, a value from before it comes up again in the next
    /// round.
    fn distance(&self, value: Value) -> u32 {
        let (next, used) = (self.next[value as usize], self.used[value as usize]);
        for l in self.flow.around(self.inside).map(|l| &self.flow.loops[l as usize]) {
            if next <= l.finish {
                break;
            }
            let is_older = self.is_constant(value) || self.flow.spans[value as usize].0 < l.start;
            if used >= l.start && used > 0 && is_older {
                return l.finish - self.now + 1;
            }
        }
        next.saturating_sub(self.now)
    }

    /// The register that whatever uses the value would like it to be in.
    fn wish(&self, value: Value) -> Option<Register> {
        let mut value = value;
        for _ in 0..4 {
            let wish = self.flow.wishes[value as usize];
            if wish == NONE {
                return None;
            }
            if wish & LAST != 0 {
                return Some((wish & !LAST) as Register);
            }
            if self.first[wish as usize] != NOWHERE {
                return Some(self.first[wish as usize]);
            }
            value = wish;
        }
        None
    }

    /// The best one of several free registers for a value. `like` is where it comes from.
    fn choose(&self, value: Value, free: Set, like: Register) -> Register {
        let crosses = self.flow.crosses[value as usize];
        let is_good = |register: Register| {
            register != NOWHERE && free & bit(register) != 0 && (crosses == 0 || M::SAVED & bit(register) != 0)
        };
        if let Some(wish) = self.wish(value).filter(|&wish| is_good(wish)) {
            return wish;
        }
        if is_good(like) {
            return like;
        }
        let (saved, plain) = (free & M::SAVED, free & !M::SAVED);
        let used = saved & self.out.saved;
        // A register that belongs to the caller costs as much as one way to memory and back.
        let first = if crosses > 0 { [used, saved] } else { [0; 2] };
        let claims = self.claims.get(self.inside as usize).copied().unwrap_or(0);
        let args = M::INT_ARGS.iter().chain(M::FLOAT_ARGS).fold(0, |set, &register| set | bit(register));
        let rest = [plain & !claims & !args, plain & !claims, plain, used, saved];
        let best = first.into_iter().chain(rest).find(|set| *set != 0).expect("one of them is free");
        best.trailing_zeros() as Register
    }

    /// Finds a register for a value that isn't in `busy`, and frees it if there is no other way.
    fn pick(&mut self, value: Value, busy: Set, like: Register, from: u32) -> Register {
        let all = M::FREE & self.class(value).registers() & !busy;
        if all & !self.taken != 0 {
            return self.choose(value, all & !self.taken, like);
        }
        let score = |register: &Register| {
            let owner = self.owner[*register as usize];
            let is_clean =
                self.is_constant(owner) || self.stored & bit(*register) != 0 || self.is_early[owner as usize];
            // Going to memory costs something too.
            (self.distance(owner) as u64) << if is_clean { 2 } else { 1 }
        };
        let register = each(all).max_by_key(score).expect("no instruction needs all registers");
        self.store(register, from);
        self.free(register);
        register
    }

    // Instructions

    fn push(&mut self, inst: Inst) {
        if cfg!(debug_assertions) {
            self.out.chosen.push(self.out.insts.len() as u32);
        }
        self.out.insts.push(inst);
    }

    fn note(&mut self) -> u32 {
        self.uses -= 1;
        self.flow.uses[self.uses]
    }

    /// Reads the note about the next use. Says whether this was the last one.
    fn use_of(&mut self, value: Value, kind: Kind) -> bool {
        let note = self.note();
        if kind != Kind::Rare {
            self.next[value as usize] = note & !LAST;
            self.used[value as usize] = self.now;
        }
        note & LAST != 0
    }

    fn block(&mut self, block: u32, list: &mut Vec<(Value, Kind)>) {
        self.enter(block);
        let first = self.out.insts.len() as u32;
        if self.now == 0 {
            self.begin(block);
        }
        let b = self.code.blocks[block as usize];
        for index in b.start..b.end {
            self.now += 1;
            let inst = self.code.insts[index as usize];
            match inst.code {
                Code::Call(call) => self.call(inst, call, list),
                _ => self.inst(inst, list),
            }
        }
        self.out.blocks[block as usize] = (first, self.out.insts.len() as u32);
        self.uses -= moved(self.code, block).count();
        self.ends[block as usize] = Some(self.state());
    }

    fn inst(&mut self, inst: Inst, list: &mut Vec<(Value, Kind)>) {
        uses(self.code, &inst, list);
        // From here on, only the ones that aren't needed any more are in the list.
        list.retain(|&(value, kind)| self.use_of(value, kind));
        let (wants, from) = (M::wants(&inst), inst.from);
        let mut args = inst.args;
        let register_of = |this: &Self, value: Value| if value == NONE { NOWHERE } else { this.home[value as usize] };
        let mut busy =
            (args.iter()).map(|&arg| register_of(self, arg)).filter(|&r| r != NOWHERE).fold(0, |set, r| set | bit(r));
        let mut late = 0;
        for index in (0..4).filter(|&index| inst.args[index] != NONE) {
            let arg = inst.args[index];
            let avoid = if wants.apart >> index & 1 != 0 { wants.loses } else { 0 };
            let mut register = self.home[arg as usize];
            if register == NOWHERE {
                let place = self.place(arg);
                register = self.pick(arg, busy | avoid, NOWHERE, from);
                match place {
                    Place::Constant(constant) => self.emit(Code::Constant(constant), register as u32, NONE, from),
                    _ => self.emit(Code::Reload(arg as i32), register as u32, NONE, from),
                }
                self.occupy(register, arg, true);
            } else if avoid & bit(register) != 0 {
                let other = self.pick(arg, busy | avoid, NOWHERE, from);
                self.relocate(register, other, from);
                register = other;
            }
            busy |= bit(register);
            late |= if wants.late >> index & 1 != 0 { bit(register) } else { 0 };
            args[index] = register as u32;
        }
        for register in each(wants.loses & self.taken) {
            let value = self.owner[register as usize];
            if list.iter().any(|gone| gone.0 == value) {
                continue;
            }
            let free = M::FREE & self.class(value).registers() & !self.taken & !busy & !wants.loses;
            if free != 0 && !self.is_constant(value) {
                self.relocate(register, self.choose(value, free, NOWHERE), from);
            } else {
                self.store(register, from);
                self.free(register);
            }
        }
        match inst.code {
            Code::Leave(_, exit) => self.note_places(self.code.exits[exit as usize].needs),
            Code::Rare(_, call) => self.note_places(Some(self.code.calls[call as usize].args())),
            _ => {}
        }
        for &(value, _) in list.iter() {
            let home = self.home[value as usize];
            if home != NOWHERE && late & bit(home) == 0 {
                self.free(home);
            }
        }
        let mut result = NONE;
        if inst.to != NONE {
            let is_unused = self.use_of(inst.to, Kind::Register);
            let like = match inst.code {
                Code::Rare(..) => args[2],
                Code::Select(_) => args[3],
                _ => args[0],
            };
            let like = if like == NONE { NOWHERE } else { like as Register };
            let register = match wants.result {
                Some(register) => register,
                None => self.pick(inst.to, late | wants.loses, like, from),
            };
            self.occupy(register, inst.to, false);
            result = register as u32;
            self.be_born(inst.to, register, self.out.insts.len() as u32 + 1);
            if is_unused {
                list.push((inst.to, Kind::Register));
            }
        }
        if let Code::Rare(_, call) = inst.code {
            let others = if result == NONE { self.taken } else { self.taken & !bit(result as Register) };
            self.code.calls[call as usize].keeps = others & !M::SAVED;
        }
        list.iter().for_each(|&(value, _)| self.free_value(value));
        self.push(Inst { to: result, args, ..inst });
    }

    /// Notes where a value starts, so that it can go to memory there.
    fn be_born(&mut self, value: Value, register: Register, index: u32) {
        self.born[value as usize] = (index, register, self.depth);
        self.suggest(value, register);
    }

    /// Those that become the same value should all be in the same register.
    fn suggest(&mut self, value: Value, register: Register) {
        self.first[value as usize] = register;
        let wish = self.flow.wishes[value as usize];
        if wish & LAST == 0 && self.first[wish as usize] == NOWHERE {
            self.first[wish as usize] = register;
        }
    }

    fn note_places(&mut self, list: Option<(u32, u32)>) {
        let (first, end) = list.unwrap_or((0, 0));
        for index in first as usize..end as usize {
            self.out.places[index] = self.place(self.code.values[index]);
        }
    }

    /// A call loses all registers that aren't saved.
    fn call(&mut self, inst: Inst, call: u32, list: &mut Vec<(Value, Kind)>) {
        let (index, from) = (call as usize, inst.from);
        uses(self.code, &inst, list);
        list.retain(|&(value, kind)| self.use_of(value, kind));
        let gone = list.len();
        let needs: Vec<Value> = needs_after(self.code, &inst).collect();
        list.extend(needs.into_iter().map(|value| (value, Kind::Rare)));
        let mut kept = gone;
        for index in gone..list.len() {
            if self.use_of(list[index].0, Kind::Rare) {
                list.swap(index, kept);
                kept += 1;
            }
        }
        list.truncate(kept);
        for register in each(self.taken & !M::SAVED) {
            let value = self.owner[register as usize];
            if self.is_constant(value) || list[..gone].iter().any(|gone| gone.0 == value) {
                continue;
            }
            let free = M::SAVED & self.out.saved & self.class(value).registers() & !self.taken;
            if free != 0 && self.next[value as usize] != NEVER {
                self.relocate(register, self.choose(value, free, NOWHERE), from);
            } else {
                self.store(register, from);
            }
        }
        let mut moves = std::mem::take(&mut self.moves);
        let c: Call = self.code.calls[index];
        if let Callee::Routine(_) = c.callee {
            moves.push((Place::Register(M::INT_ARGS[0]), Place::Register(M::CONTEXT)));
        }
        for (value, to) in arguments::<M>(self.code, &c) {
            moves.push((to, self.place(value)));
        }
        moves::all::<M>(&mut moves, from, &mut self.out.insts);
        self.moves = moves;
        each(self.taken & !M::SAVED).for_each(|register| self.free(register));
        list[..gone].iter().for_each(|&(value, _)| self.free_value(value));
        if let Some(exit) = c.lands {
            self.note_places(self.code.exits[exit as usize].needs);
        }
        list[gone..].iter().for_each(|&(value, _)| self.free_value(value));
        if inst.to == NONE {
            return self.push(inst);
        }
        let is_int = self.class(inst.to) == Class::Int;
        let result = if is_int { M::INT_RESULT } else { M::FLOAT_RESULT };
        self.push(Inst { to: result as u32, ..inst });
        if !self.use_of(inst.to, Kind::Register) {
            self.occupy(result, inst.to, false);
            self.born[inst.to as usize] = (self.out.insts.len() as u32, result, self.depth);
            let free = M::FREE & self.class(inst.to).registers() & !self.taken | bit(result);
            let register = self.choose(inst.to, free, result);
            self.suggest(inst.to, register);
            if register != result {
                self.relocate(result, register, from);
            }
        }
    }

    // Blocks

    /// Puts the arguments of the function into registers.
    fn begin(&mut self, block: u32) {
        let (first, end) = self.code.blocks[block as usize].params;
        let params: Vec<Value> = self.code.params[first as usize..end as usize].to_vec();
        let places: Vec<Place> = places::<M>(params.iter().map(|&param| self.class(param)), false).collect();
        let mut pushed = vec![];
        for (&param, place) in params.iter().zip(places) {
            let is_unused = self.use_of(param, Kind::Register);
            match place {
                _ if is_unused => {}
                Place::Register(register) => {
                    self.occupy(register, param, false);
                    self.be_born(param, register, self.out.insts.len() as u32);
                }
                Place::Pushed(index) => pushed.push((param, index)),
                _ => unreachable!("arguments are nowhere else"),
            }
        }
        for register in each(self.taken) {
            let value = self.owner[register as usize];
            let free = M::SAVED & self.class(value).registers() & !self.taken;
            if self.flow.crosses[value as usize] > 1 && free != 0 {
                self.relocate(register, self.choose(value, free, NOWHERE), NONE);
            }
        }
        for (param, index) in pushed {
            let register = self.pick(param, 0, NOWHERE, NONE);
            self.emit(Code::Pushed(index), register as u32, NONE, NONE);
            self.occupy(register, param, false);
            self.be_born(param, register, self.out.insts.len() as u32);
        }
    }

    /// Chooses what is in the registers at the start of a block.
    fn enter(&mut self, block: u32) {
        let flow = self.flow;
        each(self.taken).for_each(|register| self.free(register));
        let span = flow.blocks[block as usize];
        (self.now, self.inside) = (span.start, span.inside);
        let l = flow.loops.get(span.inside as usize);
        self.depth = l.map_or(0, |l| l.depth);
        if span.start == 0 {
            return;
        }
        let params = self.code.blocks[block as usize].params;
        let mut wanted: Vec<Wanted> = vec![];
        for index in params.0..params.1 {
            let param = self.code.params[index as usize];
            if !self.use_of(param, Kind::Register) {
                wanted.push(Wanted { value: param, register: NOWHERE, is_stored: false, is_new: true });
            }
        }
        let new: Vec<Value> = wanted.iter().map(|w| w.value).collect();
        flow.live(block).iter().for_each(|&value| self.here[value as usize] = block);
        // The block right before this one is the best example, because nothing jumps from there.
        let done = || flow.before(block).iter().filter(|before| self.ends[**before as usize].is_some());
        let base = done().max_by_key(|before| flow.blocks[**before as usize].start);
        let count = done().count() as u32;
        if let Some(&base) = base {
            let mut found: Vec<(Value, u32, u32)> = vec![];
            if count > 1 {
                // How many of the others have a value in a register, and how many only there.
                for &before in done() {
                    for &(_, value, is_stored) in self.ends[before as usize].iter().flatten() {
                        match found.iter_mut().find(|known| known.0 == value) {
                            Some(known) => (known.1, known.2) = (known.1 + 1, known.2 + !is_stored as u32),
                            None => found.push((value, 1, !is_stored as u32)),
                        }
                    }
                }
            }
            for &(register, value, is_stored) in self.ends[base as usize].iter().flatten() {
                let is_constant = self.is_constant(value);
                if !is_constant && self.here[value as usize] != block {
                    continue;
                }
                let known =
                    found.iter().find(|known| known.0 == value).map_or((count, !is_stored as u32), |k| (k.1, k.2));
                let is_far = self.distance(value) > span.finish - span.start;
                if known.0 < count && is_far && (is_constant || is_stored) {
                    continue;
                }
                wanted.push(Wanted { value, register, is_stored: known.1 == 0, is_new: false });
            }
            let ways = self.code.blocks[base as usize].ways;
            let way = ways.into_iter().find(|way| way.to == block).expect("one of them leads here");
            for &(param, value) in &self.code.moves[way.moves.0 as usize..way.moves.1 as usize] {
                // If nobody else needs the value, its register is the best one.
                let is_free = self.is_constant(value) || self.here[value as usize] != block;
                let home = self.ends[base as usize].iter().flatten().find(|known| known.1 == value);
                if let (true, Some(home), Some(wanted)) = (is_free, home, wanted.iter_mut().find(|w| w.value == param))
                {
                    wanted.register = home.0;
                }
            }
        }
        match l.filter(|l| l.header == block) {
            Some(l) => self.enter_loop(block, l, &mut wanted),
            None => self.limit(&mut wanted, M::FREE),
        }
        self.settle(block, &wanted, &new);
    }

    /// Leaves out those that are needed last if there are too many.
    fn limit(&self, wanted: &mut Vec<Wanted>, all: Set) {
        for set in [all & !FLOATS, all & FLOATS] {
            let is_same = |w: &Wanted| M::FREE & self.class(w.value).registers() & set != 0;
            while wanted.iter().filter(|w| is_same(w)).count() > set.count_ones() as usize {
                let score = |w: &(usize, &Wanted)| self.distance(w.1.value);
                let last = wanted.iter().enumerate().filter(|w| is_same(w.1)).max_by_key(score);
                wanted.swap_remove(last.expect("there are too many").0);
            }
        }
    }

    /// A loop has its own idea of what should be in registers: first what it uses, then its
    /// constants, and only then what waits for the end of it.
    fn enter_loop(&mut self, block: u32, l: &Loop, wanted: &mut Vec<Wanted>) {
        let flow = self.flow;
        let has_calls = l.first_call != NEVER;
        let before = std::mem::take(wanted);
        let old = |value: Value| before.iter().find(|w| w.value == value).copied();
        let (mut used, mut idle) = (vec![], vec![]);
        for &value in flow.live(block) {
            let known = old(value);
            if self.next[value as usize] <= l.finish {
                used.push(known.unwrap_or(Wanted { value, register: NOWHERE, is_stored: true, is_new: false }));
            } else {
                idle.extend(known);
            }
        }
        used.extend(before.iter().filter(|w| w.is_new).copied());
        let first = flow.constants.partition_point(|pair| pair.0 < self.inside);
        let constants = flow.constants[first..].iter().take_while(|pair| pair.0 == self.inside).map(|pair| pair.1);
        let mut constants: Vec<Value> = constants.collect();
        constants.sort_by_key(|&value| Reverse(M::price(self.constant(value))));
        // The loops around this one have constants too.
        idle.extend(before.iter().filter(|w| self.is_constant(w.value) && !constants.contains(&w.value)));
        let mut lost = vec![];
        for class in [Class::Int, Class::Float] {
            let all = M::FREE & class.registers() & if has_calls { M::SAVED } else { Set::MAX };
            let most = if has_calls { l.most_at_calls } else { l.most }[class as usize];
            let needed = most.saturating_sub(l.idle[class as usize]);
            let mut room = all.count_ones().saturating_sub(needed) as usize;
            let mut own: Vec<Wanted> = used.iter().filter(|w| self.class(w.value) == class).copied().collect();
            if has_calls {
                // What only lives up to the first call can have any register.
                own.retain(|w| {
                    let is_short = w.is_new && flow.crosses[w.value as usize] == 0;
                    lost.extend(is_short.then_some(*w));
                    !is_short
                });
            }
            own.sort_by_key(|w| self.next[w.value as usize]);
            for w in own.drain((all.count_ones() as usize).min(own.len())..) {
                // Up to the first call, a new value can also wait in another register.
                lost.extend((w.is_new && self.next[w.value as usize] < l.first_call).then_some(w));
            }
            wanted.extend(own);
            for &value in constants.iter().filter(|&&value| self.class(value) == class).take(room) {
                wanted.push(old(value).unwrap_or(Wanted { value, register: NOWHERE, is_stored: true, is_new: false }));
                room -= 1;
            }
            wanted.extend(idle.iter().filter(|w| self.class(w.value) == class).take(room));
        }
        if has_calls {
            for w in wanted.iter_mut().filter(|w| w.register != NOWHERE && M::SAVED & bit(w.register) == 0) {
                w.register = NOWHERE;
            }
            // First those that must have a saved one.
            for w in std::mem::take(wanted) {
                let free = M::SAVED & self.class(w.value).registers() & !self.taken;
                if w.register != NOWHERE && free & bit(w.register) != 0 {
                    self.occupy(w.register, w.value, w.is_stored);
                } else {
                    wanted.push(w);
                }
            }
            for w in wanted.drain(..) {
                let free = M::SAVED & self.class(w.value).registers() & !self.taken;
                if free != 0 {
                    let register = self.choose(w.value, free, NOWHERE);
                    self.occupy(register, w.value, w.is_stored);
                }
            }
            wanted.extend(lost);
        }
    }

    /// Gives everything that is wanted a register, and notes that this is how the block starts.
    fn settle(&mut self, block: u32, wanted: &[Wanted], new: &[Value]) {
        let is_free = |this: &Self, w: &Wanted| w.register != NOWHERE && this.taken & bit(w.register) == 0;
        for w in wanted.iter().filter(|w| !w.is_new) {
            if is_free(self, w) {
                self.occupy(w.register, w.value, w.is_stored);
            }
        }
        for w in wanted {
            let free = M::FREE & self.class(w.value).registers() & !self.taken;
            if free != 0 && self.home[w.value as usize] == NOWHERE {
                let like = if is_free(self, w) { w.register } else { NOWHERE };
                let register = self.choose(w.value, free, like);
                self.occupy(register, w.value, w.is_stored);
            }
        }
        for index in self.flow.blocks[block as usize].live.0..self.flow.blocks[block as usize].live.1 {
            let value = self.flow.live[index as usize] as usize;
            self.has_slot[value] |= self.home[value] == NOWHERE;
        }
        let mut claims = 0;
        for &param in new {
            match self.home[param as usize] {
                NOWHERE => self.has_slot[param as usize] = true,
                register => {
                    self.be_born(param, register, self.out.insts.len() as u32);
                    claims |= bit(register);
                }
            }
        }
        if let Some(l) = self.flow.loops.get(self.inside as usize).filter(|l| l.header == block) {
            self.claims[self.inside as usize] = claims | self.claims.get(l.outer as usize).unwrap_or(&0);
        }
        self.out.starts[block as usize] = self.state();
    }

    // The end

    fn finish(mut self) -> Allocated {
        let slots = self.assign_slots();
        for inst in &mut self.out.insts {
            if let Code::Reload(slot) | Code::Spill(slot) = &mut inst.code {
                *slot = slots[*slot as usize];
            }
        }
        for place in &mut self.out.places {
            if let Place::Stack(slot) = place {
                *slot = slots[*slot as usize];
            }
        }
        each(self.taken).for_each(|register| self.free(register));
        for &block in &self.flow.order {
            let end = self.ends[block as usize].take().expect("all blocks are done");
            end.iter().for_each(|&(register, value, _)| self.home[value as usize] = register);
            for index in 0..2 {
                if self.code.blocks[block as usize].ways[index].to != NONE {
                    self.connect(block, index, &end, &slots);
                }
            }
            end.iter().for_each(|&(_, value, _)| self.home[value as usize] = NOWHERE);
        }
        let early = (0..slots.len()).filter(|&value| self.is_early[value]);
        self.out.early = early.map(|value| (self.born[value].0, self.born[value].1, slots[value])).collect();
        self.out.early.sort_unstable();
        for &block in self.flow.order.iter().filter(|_| cfg!(debug_assertions)) {
            // The parameters only go to memory once the block has started.
            let mut start = std::mem::take(&mut self.out.starts[block as usize]);
            let is_old = |value: Value| !self.is_param(block, value);
            start.iter_mut().for_each(|known| known.2 |= self.is_early[known.1 as usize] && is_old(known.1));
            self.out.starts[block as usize] = start;
        }
        self.out.slots_of = slots;
        self.out
    }

    /// Values that are never needed at the same time can share their place on the stack.
    fn assign_slots(&mut self) -> Vec<i32> {
        let mut slots = vec![NO_SLOT; self.has_slot.len()];
        let mut values: Vec<(Position, Position, usize)> = (0..slots.len())
            .filter(|&value| self.has_slot[value])
            .map(|value| (self.flow.spans[value].0, self.flow.spans[value].1, value))
            .collect();
        values.sort_unstable();
        let (mut busy, mut free) = (BinaryHeap::new(), vec![]);
        for (start, end, value) in values {
            while let Some(&Reverse((last, slot))) = busy.peek()
                && last < start
            {
                busy.pop();
                free.push(slot);
            }
            slots[value] = free.pop().unwrap_or_else(|| {
                self.out.slots += 1;
                self.out.slots as i32 - 1
            });
            busy.push(Reverse((end, slots[value])));
        }
        slots
    }

    /// Makes the registers at the end of a block those that the next one starts with. `home` says
    /// where everything is before.
    fn connect(&mut self, block: u32, index: usize, end: &State, slots: &[i32]) {
        let way = self.code.blocks[block as usize].ways[index];
        let start = std::mem::take(&mut self.out.starts[way.to as usize]);
        let place = |this: &Self, value: Value| match this.place(value) {
            Place::Stack(value) => Place::Stack(slots[value as usize]),
            other => other,
        };
        let at_start = |value: Value| start.iter().find(|known| known.1 == value);
        let mut moves = std::mem::take(&mut self.moves);
        for &(register, value, _) in &start {
            if !self.is_param(way.to, value) {
                moves.push((Place::Register(register), place(self, value)));
            }
        }
        for &(param, value) in &self.code.moves[way.moves.0 as usize..way.moves.1 as usize] {
            let to = match at_start(param) {
                Some(&(register, ..)) => Place::Register(register),
                None if self.has_slot[param as usize] => Place::Stack(slots[param as usize]),
                None => continue,
            };
            moves.push((to, place(self, value)));
        }
        for &(register, value, is_stored) in end {
            if is_stored || self.is_constant(value) || self.is_early[value as usize] {
                continue;
            }
            let is_needed = self.flow.live(way.to).binary_search(&value).is_ok();
            if is_needed && at_start(value).is_none_or(|known| known.2) {
                let depth =
                    self.flow.loops.get(self.flow.blocks[block as usize].inside as usize).map_or(0, |l| l.depth);
                if depth > self.born[value as usize].2 {
                    self.is_early[value as usize] = true;
                } else {
                    moves.push((Place::Stack(slots[value as usize]), Place::Register(register)));
                }
            }
        }
        let first = self.out.moves.len() as u32;
        moves::all::<M>(&mut moves, NONE, &mut self.out.moves);
        self.moves = moves;
        self.out.edges[block as usize][index] = (first, self.out.moves.len() as u32);
        self.out.starts[way.to as usize] = start;
    }

    fn is_param(&self, block: u32, value: Value) -> bool {
        let (first, end) = self.code.blocks[block as usize].params;
        self.code.params[first as usize..end as usize].binary_search(&value).is_ok()
    }
}

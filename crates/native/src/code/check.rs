//! Makes sure that every instruction finds its values where it looks for them. Only debug builds
//! do this.
//!
//! Each block says what is where when it starts. From there on, this follows what the
//! instructions move around, and in the end the next blocks must find what they expect.

use super::flow::{Flow, arguments, places};
use super::registers::{Allocated, NO_SLOT, bit, each};
use super::{Callee, Code, Constant, Inst, Machine, NONE, Place, Register, Selected, Value};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Held {
    Value(Value),
    Constant(Constant),
    Context,
}

#[derive(Clone)]
struct State {
    registers: [Option<Held>; 64],
    stack: HashMap<i32, Held>,
    pushed: HashMap<u32, Held>,
}

impl State {
    fn find(&self, place: Place) -> Option<Held> {
        match place {
            Place::Register(register) => self.registers[register as usize],
            Place::Stack(slot) => self.stack.get(&slot).copied(),
            Place::Constant(constant) => Some(Held::Constant(constant)),
            Place::Pushed(index) => self.pushed.get(&index).copied(),
        }
    }

    fn put(&mut self, place: Place, held: Held) {
        match place {
            Place::Register(register) => self.registers[register as usize] = Some(held),
            Place::Stack(slot) => _ = self.stack.insert(slot, held),
            Place::Pushed(index) => _ = self.pushed.insert(index, held),
            Place::Constant(_) => unreachable!("nothing can be put there"),
        }
    }

    /// Does what one of the instructions does that only move things around.
    fn follow(&mut self, inst: &Inst) {
        let (from, to) = (Place::Register(inst.args[0] as Register), Place::Register(inst.to as Register));
        let (to, from) = match inst.code {
            Code::Move => (to, from),
            Code::Constant(constant) => (to, Place::Constant(constant)),
            Code::Reload(slot) => (to, Place::Stack(slot)),
            Code::Spill(slot) => (Place::Stack(slot), from),
            Code::Push(index) => (Place::Pushed(index), from),
            Code::Pushed(index) => (to, Place::Pushed(index)),
            _ => unreachable!("{inst:?} does more than that"),
        };
        self.put(to, self.find(from).expect("nobody moves what isn't there"));
    }
}

struct Check<'t> {
    code: &'t Selected,
    flow: &'t Flow,
    allocated: &'t Allocated,
}

pub fn check<M: Machine>(code: &Selected, flow: &Flow, allocated: &Allocated) {
    let check = Check { code, flow, allocated };
    flow.order.iter().for_each(|&block| check.block::<M>(block));
}

impl Check<'_> {
    fn held(&self, value: Value) -> Held {
        match self.code.constant[value as usize] {
            NONE => Held::Value(value),
            index => Held::Constant(self.code.constants[index as usize]),
        }
    }

    /// What a block expects when it starts, as places and values.
    fn expected(&self, block: u32) -> Vec<(Place, Value)> {
        let mut result = vec![];
        let start = &self.allocated.starts[block as usize];
        for &(register, value, is_stored) in start {
            result.push((Place::Register(register), value));
            if is_stored && self.code.constant[value as usize] == NONE {
                result.push((Place::Stack(self.allocated.slots_of[value as usize]), value));
            }
        }
        let (first, end) = self.code.blocks[block as usize].params;
        let params = &self.code.params[first as usize..end as usize];
        for &value in self.flow.live(block).iter().chain(params) {
            let slot = self.allocated.slots_of[value as usize];
            // Nobody needs a parameter that is nowhere.
            let is_unused = slot == NO_SLOT && params.contains(&value);
            if !is_unused && start.iter().all(|known| known.1 != value) {
                result.push((Place::Stack(slot), value));
            }
        }
        result
    }

    fn expect(&self, state: &State, place: Place, value: Value, inst: &Inst) {
        assert_eq!(state.find(place), Some(self.held(value)), "{inst:?} expects the value {value} in {place:?}");
    }

    fn block<M: Machine>(&self, block: u32) {
        let mut state = State { registers: [None; 64], stack: HashMap::new(), pushed: HashMap::new() };
        state.registers[M::CONTEXT as usize] = Some(Held::Context);
        let b = self.code.blocks[block as usize];
        let is_start = self.flow.blocks[block as usize].start == 0;
        let params = &self.code.params[b.params.0 as usize..b.params.1 as usize];
        let places = places::<M>(params.iter().map(|&param| self.code.classes[param as usize]), false);
        let expected = if is_start { places.zip(params.iter().copied()).collect() } else { self.expected(block) };
        for (place, value) in expected {
            state.put(place, self.held(value));
        }
        let mut chosen = self.code.insts[b.start as usize..b.end as usize].iter();
        let (first, end) = self.allocated.blocks[block as usize];
        let mut early = self.allocated.early.iter().skip_while(|early| early.0 < first).peekable();
        for at in first..end {
            while let Some(&(_, register, slot)) = early.next_if(|early| early.0 == at) {
                state.put(Place::Stack(slot), state.registers[register as usize].expect("it was just made"));
            }
            let inst = &self.allocated.insts[at as usize];
            match self.allocated.chosen.binary_search(&at) {
                Ok(_) => self.inst::<M>(&mut state, chosen.next().expect("there is one for each"), inst),
                Err(_) => state.follow(inst),
            }
        }
        assert!(chosen.next().is_none(), "some instructions are missing");
        for (index, way) in b.ways.iter().enumerate().filter(|way| way.1.to != NONE) {
            let mut state = state.clone();
            let (first, end) = self.allocated.edges[block as usize][index];
            self.allocated.moves[first as usize..end as usize].iter().for_each(|inst| state.follow(inst));
            let moves = &self.code.moves[way.moves.0 as usize..way.moves.1 as usize];
            for (place, value) in self.expected(way.to) {
                let value = moves.iter().find(|known| known.0 == value).map_or(value, |known| known.1);
                let held = state.find(place);
                assert_eq!(held, Some(self.held(value)), "{value} isn't in {place:?} from {block} to {}", way.to);
            }
        }
    }

    /// `inst` with values and `chosen` with registers are the same instruction.
    fn inst<M: Machine>(&self, state: &mut State, inst: &Inst, chosen: &Inst) {
        let wants = M::wants(inst);
        for index in (0..4).filter(|&index| inst.args[index] != NONE) {
            let register = chosen.args[index] as Register;
            self.expect(state, Place::Register(register), inst.args[index], chosen);
            assert!(wants.apart >> index & 1 == 0 || wants.loses & bit(register) == 0, "{chosen:?} loses an argument");
            assert!(wants.late >> index & 1 == 0 || chosen.to != register as u32, "{chosen:?} needs it longer");
        }
        let expect_all = |state: &State, (first, end): (u32, u32)| {
            for index in first as usize..end as usize {
                self.expect(state, self.allocated.places[index], self.code.values[index], chosen);
            }
        };
        let mut lost = wants.loses;
        match inst.code {
            Code::Call(call) => {
                let call = &self.code.calls[call as usize];
                for (value, place) in arguments::<M>(self.code, call) {
                    self.expect(state, place, value, chosen);
                }
                if matches!(call.callee, Callee::Routine(_)) {
                    assert_eq!(state.registers[M::INT_ARGS[0] as usize], Some(Held::Context));
                }
                each(M::FREE & !M::SAVED).for_each(|register| state.registers[register as usize] = None);
                expect_all(state, call.lands.and_then(|exit| self.code.exits[exit as usize].needs).unwrap_or((0, 0)));
            }
            Code::Leave(_, exit) => expect_all(state, self.code.exits[exit as usize].needs.unwrap_or((0, 0))),
            Code::Rare(_, call) => {
                let call = &self.code.calls[call as usize];
                expect_all(state, call.args());
                lost |= M::FREE & !M::SAVED & !call.keeps;
            }
            _ => {}
        }
        each(lost).for_each(|register| state.registers[register as usize] = None);
        if inst.to != NONE {
            state.put(Place::Register(chosen.to as Register), self.held(inst.to));
        }
    }
}

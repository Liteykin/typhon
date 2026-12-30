//! Writes the bytes of a function whose values have their registers.
//!
//! What almost never runs comes after everything else: failed checks, the ways into the wide
//! version, and calls that only some numbers need.

use super::buffer::{Buffer, Label, Reach};
use super::check;
use super::flow::{Flow, arguments};
use super::moves::{self, class_of};
use super::registers::{Allocated, allocate, bit, each};
use super::select::Selector;
use super::{Callee, Class, Code, Cond, Constant, Data, Frame, Inst, Machine, NONE, Place, Register, Selected, Set};
use super::{ROUTINE_FAILED, Sides, Size, Test, Version, Written};
use std::collections::BTreeMap;
use typhon_ir::{End, Failure, Function, Op, RESULT, Routine, START, Type, layout};
use typhon_runtime::{ENTER, FAILED, HAND_OVER, POINT, STACK_RESERVE, TAKEN, routine};

/// Compiles one version of a function.
pub fn compile<M: Machine>(f: &Function, version: Version) -> Written {
    let live = match version {
        Version::Fast { exits, .. } => &exits.live,
        Version::Wide { .. } => &typhon_ir::live(f),
    };
    let (reached, cold) = paths(f, live);
    let mut code = Selector::<M>::new(f, version, live, &cold).run(&reached);
    let flow = Flow::new::<M>(&code, &cold);
    let allocated = allocate::<M>(&mut code, &flow);
    if cfg!(debug_assertions) {
        check::check::<M>(&code, &flow, &allocated);
    }
    let returns = match version {
        Version::Fast { fills, .. } if f.returns == Some(Type::Int) || fills => Returns::HandsOver(f.returns),
        _ => Returns::Plain,
    };
    let count = allocated.insts.len() + allocated.moves.len() + 4 * code.values.len();
    let mut reach = match count {
        0..4_000 => Reach::Near,
        4_000..100_000 => Reach::Middle,
        _ => Reach::Far,
    };
    loop {
        let writer = Writer::<M>::new(f, &code, (&flow, &cold), &allocated, returns, reach);
        if let Some(written) = writer.run() {
            return Written { callees: code.callees, ..written };
        }
        assert!(reach != Reach::Far, "the function is too large");
        reach = if reach == Reach::Near { Reach::Middle } else { Reach::Far };
    }
}

/// Which blocks something leads to, and which of them rarely run.
fn paths(f: &Function, live: &[bool]) -> (Vec<bool>, Vec<bool>) {
    let count = f.blocks.len();
    let (mut reached, mut often) = (vec![false; count], vec![false; count]);
    let mut cold = vec![false; count];
    (reached[0], often[0]) = (true, true);
    let is_rare = |op: Op| match op {
        Op::Runtime(routine, _) => routine == Routine::ListGrow || routine.notes_place(),
        _ => false,
    };
    for block in f.all_blocks().filter(|block| block.0 < count as u32) {
        let index = block.0 as usize;
        // Whatever leads here comes first, except for jumps from inside of a loop.
        if !reached[index] {
            continue;
        }
        let is_loud = f.body(block).any(|v| live[v.0 as usize] && is_rare(f.op(v)));
        cold[index] = index > 0 && (!often[index] || is_loud);
        for target in f.block(block).end.targets() {
            reached[target.block.0 as usize] = true;
            often[target.block.0 as usize] |= !cold[index];
        }
    }
    // What always leads to a rare block is rare too.
    for block in f.all_blocks().collect::<Vec<_>>().into_iter().rev().filter(|block| block.0 > 0) {
        let end = f.block(block).end;
        let leads_there = end.targets().all(|target| cold[target.block.0 as usize]);
        cold[block.0 as usize] |= leads_there && matches!(end, End::Jump(_) | End::Branch(..) | End::Never);
    }
    (reached, cold)
}

/// Finds the blocks that only jump to another one, and where that ends.
fn leads(code: &Selected, allocated: &Allocated) -> Vec<u32> {
    let mut leads: Vec<u32> = (0..code.blocks.len() as u32).collect();
    let is_empty = |block: usize| {
        let ((first, end), moves) = (allocated.blocks[block], allocated.edges[block][0]);
        let only_jumps = end - first == 1 && matches!(allocated.insts[first as usize].code, Code::Jump);
        // Its parameters may go to memory there.
        let stores = || allocated.early.binary_search_by_key(&first, |early| early.0).is_ok();
        only_jumps && moves.0 == moves.1 && !stores()
    };
    for block in (1..leads.len()).rev().filter(|&block| is_empty(block)) {
        let to = code.blocks[block].ways[0].to as usize;
        // A loop that does nothing at all has to stay.
        if to > block || !is_empty(to) {
            leads[block] = leads[to];
        }
    }
    leads
}

/// What to do with the result of the wide version.
#[derive(Clone, Copy)]
enum Returns {
    Plain,
    /// The caller may have to go on in its wide version too.
    HandsOver(Option<Type>),
}

impl Returns {
    /// Whether the result has to wait on the stack until it is clear where the caller goes on.
    fn is_kept(self) -> bool {
        matches!(self, Returns::HandsOver(Some(ty)) if ty != Type::Int)
    }
}

/// Code that comes after everything else.
enum Later {
    /// Stops the program.
    Stop { label: Label, code: u8, from: u32 },
    /// Goes on in the wide version.
    Leave { label: Label, exit: u32, from: u32 },
    /// Calls a routine and comes back.
    Rare { label: Label, back: Label, inst: Inst, call: u32 },
    /// Calls the wide version of a function instead of the other one, and comes back.
    Wide { label: Label, back: Label, call: u32, from: u32 },
    /// The moves between two blocks.
    Between { label: Label, block: u32, way: usize },
}

struct Writer<'t, M> {
    f: &'t Function,
    code: &'t Selected,
    flow: &'t Flow,
    cold: &'t [bool],
    allocated: &'t Allocated,
    returns: Returns,
    frame: Frame,
    /// The block that each one leads to if it does nothing else. All others lead to themselves.
    leads: Vec<u32>,
    /// The first place on the stack where rare calls save registers.
    kept: u32,
    out: Buffer,
    blocks: Vec<Label>,
    later: Vec<Later>,
    /// The code that all ways into the wide version end with.
    leave: Option<Label>,
    /// Labels instead of places in the second part.
    handlers: Vec<(u32, Label)>,
    /// The operation that the code belongs to, and since when.
    origin: (u32, u32),
    written: Written,
    machine: std::marker::PhantomData<M>,
}

const IS_ZERO: Test = Test { cond: Cond::Equal, sides: Sides::Number };
const IS_NOT_ZERO: Test = Test { cond: Cond::NotEqual, sides: Sides::Number };
const IS_NEGATIVE: Test = Test { cond: Cond::Less, sides: Sides::Number };

impl<'t, M: Machine> Writer<'t, M> {
    fn new(
        f: &'t Function,
        code: &'t Selected,
        (flow, cold): (&'t Flow, &'t [bool]),
        allocated: &'t Allocated,
        returns: Returns,
        reach: Reach,
    ) -> Self {
        let mut out = Buffer::new(reach, 8 * allocated.insts.len() + 256);
        let blocks = f.blocks.iter().map(|_| out.new_label()).collect();
        let is_pushed = |(_, place): &(u32, Place)| matches!(place, Place::Pushed(_));
        let pushed = |call| arguments::<M>(code, call).filter(is_pushed).count() as u32;
        let pushed = code.calls.iter().map(pushed).max().unwrap_or(0);
        let kept = code.calls.iter().map(|call| call.keeps.count_ones()).max().unwrap_or(0);
        let result = returns.is_kept() as u32;
        let saved = M::saved_words(allocated.saved);
        let words = allocated.slots + result + kept + pushed;
        let words = (words + saved).next_multiple_of(2) - saved;
        let gets_pushed = allocated.insts.iter().any(|inst| matches!(inst.code, Code::Pushed(_)));
        let calls = !code.calls.is_empty() || !code.exits.is_empty();
        let frame =
            Frame { exists: calls || gets_pushed || words + saved > 0, saved: allocated.saved, size: 8 * words };
        Writer {
            f,
            code,
            flow,
            cold,
            allocated,
            returns,
            frame,
            leads: leads(code, allocated),
            kept: allocated.slots + result,
            out,
            blocks,
            later: vec![],
            leave: None,
            handlers: vec![],
            origin: (NONE, 0),
            written: Written::default(),
            machine: std::marker::PhantomData,
        }
    }

    /// Writes everything. `None` if something was too far away.
    fn run(mut self) -> Option<Written> {
        M::start(&mut self.out, &self.frame);
        if self.code.needs_stack {
            // Routines aren't ours, so they don't expect to run out of stack.
            M::probe(&mut self.out, STACK_RESERVE as u32);
        }
        let mut early = self.allocated.early.iter().peekable();
        let order: Vec<u32> = self.flow.order.iter().copied().filter(|&b| self.leads[b as usize] == b).collect();
        for (index, &block) in order.iter().enumerate() {
            self.out.place(self.blocks[block as usize]);
            let next = order.get(index + 1).copied();
            let (first, end) = self.allocated.blocks[block as usize];
            for at in first..end {
                while let Some(&(_, register, slot)) = early.next_if(|early| early.0 == at) {
                    self.simple(Code::Spill(slot), NONE, register as u32, 0);
                }
                let inst = self.allocated.insts[at as usize];
                self.mark(inst.from);
                self.inst(block, next, inst);
            }
        }
        debug_assert!(early.next().is_none(), "something never went to memory");
        while let Some(later) = self.later.pop() {
            self.later(later);
        }
        if let Some(leave) = self.leave {
            self.leave(leave);
        }
        self.mark(NONE);
        let handlers = self.handlers.iter().map(|&(back, label)| [back, self.out.find(label).expect("it was written")]);
        self.written.handlers = handlers.collect();
        let fits = self.out.finish(M::fill_in) && self.data();
        fits.then_some(Written { code: self.out.bytes, ..self.written })
    }

    /// The code from here on belongs to another operation.
    fn mark(&mut self, from: u32) {
        let (before, since) = self.origin;
        if before != from {
            let here = self.out.here();
            if before != NONE && since < here {
                self.written.origins.push([since, here, before]);
            }
            self.origin = (from, here);
        }
    }

    /// Writes an instruction with at most one argument.
    fn simple(&mut self, code: Code, to: u32, arg: u32, number: i64) {
        let inst = Inst { code, to, args: [arg, NONE, NONE, NONE], number, from: NONE };
        M::write(&mut self.out, &inst, &self.frame);
    }

    fn load_context(&mut self, to: Register, offset: usize) {
        self.simple(Code::Load(Size::Word, 0), to as u32, NONE, offset as i64);
    }

    fn store_context(&mut self, register: Register, offset: usize) {
        let size = if class_of(register) == Class::Int { Size::Word } else { Size::Float };
        let args = [NONE, NONE, register as u32, NONE];
        let inst = Inst { code: Code::Store(size, 0), to: NONE, args, number: offset as i64, from: NONE };
        M::write(&mut self.out, &inst, &self.frame);
    }

    fn copy(&mut self, to: Register, from: Register) {
        if to != from {
            self.simple(Code::Move, to as u32, from as u32, 0);
        }
    }

    fn jump_if(&mut self, test: Test, register: Register, to: Label) {
        M::jump_if(&mut self.out, test, [register as u32, NONE, NONE, NONE], 0, to);
    }

    /// Where an argument is that has no register, as a place on the stack. `is_ours` if somebody
    /// else gave it to this function.
    fn pushed(&self, index: u32, is_ours: bool) -> i32 {
        match is_ours {
            // Above the saved registers are the address of the frame before and the way back.
            true => -((M::saved_words(self.frame.saved) + 3 + index) as i32),
            false => (self.frame.size / 8 - 1 - index) as i32,
        }
    }

    fn moves(&mut self, list: &[Inst]) {
        for inst in list {
            match inst.code {
                Code::Push(index) => self.simple(Code::Spill(self.pushed(index, false)), NONE, inst.args[0], 0),
                _ => M::write(&mut self.out, inst, &self.frame),
            }
        }
    }

    fn inst(&mut self, block: u32, next: Option<u32>, inst: Inst) {
        match inst.code {
            Code::Trap(test, failure) => {
                let label = self.stop(failure, inst.from);
                M::jump_if(&mut self.out, test, inst.args, inst.number, label);
            }
            Code::Leave(test, exit) => {
                let label = self.out.new_label();
                M::jump_if(&mut self.out, test, inst.args, inst.number, label);
                self.later.push(Later::Leave { label, exit, from: inst.from });
            }
            Code::Rare(test, call) => {
                let (label, back) = (self.out.new_label(), self.out.new_label());
                M::jump_if(&mut self.out, test, inst.args, inst.number, label);
                if inst.args[2] != NONE {
                    self.copy(inst.to as Register, inst.args[2] as Register);
                }
                self.out.place(back);
                self.later.push(Later::Rare { label, back, inst, call });
            }
            Code::Call(call) => self.call(call, inst.from, self.cold[block as usize]),
            Code::Push(_) => self.moves(&[inst]),
            Code::Pushed(index) => self.simple(Code::Reload(self.pushed(index, true)), inst.to, NONE, 0),
            Code::Branch(test) => self.branch(block, next, test, &inst),
            Code::Jump => self.go(block, 0, next),
            Code::Return => {
                if inst.args[0] != NONE {
                    let is_int = class_of(inst.args[0] as Register) == Class::Int;
                    self.copy(if is_int { M::INT_RESULT } else { M::FLOAT_RESULT }, inst.args[0] as Register);
                }
                M::end(&mut self.out, &self.frame);
            }
            Code::Never => M::stop(&mut self.out),
            _ => M::write(&mut self.out, &inst, &self.frame),
        }
    }

    /// Code that stops the program for a reason.
    fn stop(&mut self, code: u8, from: u32) -> Label {
        if let Some(&Later::Stop { label, code: last, from: before }) = self.later.last()
            && (last, before) == (code, from)
        {
            return label;
        }
        let label = self.out.new_label();
        self.later.push(Later::Stop { label, code, from });
        label
    }

    // Between blocks

    fn has_moves(&self, block: u32, way: usize) -> bool {
        let (first, end) = self.allocated.edges[block as usize][way];
        first < end
    }

    /// Whether the moves of one way do no harm if the other one is taken after all.
    fn can_move_early(&self, block: u32, way: usize, inst: &Inst) -> bool {
        let (first, end) = self.allocated.edges[block as usize][way];
        let other = self.code.blocks[block as usize].ways[1 - way].to;
        let start = self.allocated.starts[other as usize].iter().map(|known| known.0 as u32);
        let needed = start.chain(inst.args).filter(|&arg| arg != NONE).fold(0, |set, arg| set | 1 << arg);
        let mut moves = self.allocated.moves[first as usize..end as usize].iter();
        moves.all(|inst| inst.to != NONE && bit(inst.to as Register) & needed == 0)
    }

    fn move_between(&mut self, block: u32, way: usize) {
        let (first, end) = self.allocated.edges[block as usize][way];
        let allocated = self.allocated;
        self.moves(&allocated.moves[first as usize..end as usize]);
    }

    /// The block that a way leads to in the end.
    fn target(&self, block: u32, way: usize) -> u32 {
        match self.code.blocks[block as usize].ways[way].to {
            NONE => NONE,
            to => self.leads[to as usize],
        }
    }

    /// Moves what has to move and goes to the next block, which may be right here.
    fn go(&mut self, block: u32, way: usize, next: Option<u32>) {
        self.move_between(block, way);
        let to = self.target(block, way);
        if Some(to) != next {
            M::jump(&mut self.out, self.blocks[to as usize]);
        }
    }

    fn branch(&mut self, block: u32, next: Option<u32>, test: Test, inst: &Inst) {
        let to = [0, 1].map(|way| Some(self.target(block, way)));
        let has_moves = [0, 1].map(|way| self.has_moves(block, way));
        // One way goes on right here, and the other one jumps. The end of a loop goes on with its
        // moves, because it almost always takes that way.
        let is_round = |way: usize| to[way] <= Some(block) && has_moves[way] && !has_moves[1 - way];
        if let Some(way) = [0, 1].into_iter().find(|&way| is_round(way) && self.can_move_early(block, way, inst)) {
            self.move_between(block, way);
            let (test, to) = (if way == 0 { test } else { test.opposite() }, self.target(block, way));
            M::jump_if(&mut self.out, test, inst.args, inst.number, self.blocks[to as usize]);
            return self.go(block, 1 - way, next);
        }
        let here = if is_round(0) {
            0
        } else if is_round(1) || to[1] == next {
            1
        } else if to[0] == next || has_moves[0] {
            0
        } else {
            1
        };
        let label = if has_moves[1 - here] {
            let label = self.out.new_label();
            self.later.push(Later::Between { label, block, way: 1 - here });
            label
        } else {
            self.blocks[self.target(block, 1 - here) as usize]
        };
        let test = if here == 1 { test } else { test.opposite() };
        M::jump_if(&mut self.out, test, inst.args, inst.number, label);
        self.go(block, here, next);
    }

    // Calls

    fn callee(&mut self, callee: Callee) {
        match callee {
            Callee::Function(index) => {
                let at = M::call(&mut self.out);
                self.written.calls.push([at, index]);
            }
            Callee::Routine(which) => M::call_context(&mut self.out, routine(which)),
        }
    }

    /// Stops the program if the routine that was just called says so.
    fn stop_if_failed(&mut self, from: u32) {
        let (label, spare) = (self.stop(ROUTINE_FAILED, from), M::SPARE[Class::Int as usize]);
        self.load_context(spare, FAILED);
        self.jump_if(IS_NOT_ZERO, spare, label);
    }

    fn call(&mut self, index: u32, from: u32, is_cold: bool) {
        let code = self.code;
        let call = &code.calls[index as usize];
        if is_cold && !self.code.needs_stack && matches!(call.callee, Callee::Routine(_)) {
            M::probe(&mut self.out, STACK_RESERVE as u32);
        }
        let after = self.out.new_label();
        if call.skips_none {
            self.jump_if(IS_ZERO, M::INT_ARGS[1], after);
        }
        if call.wide.is_some() {
            let label = self.out.new_label();
            self.jump_if(IS_NEGATIVE, M::TEST, label);
            self.later.push(Later::Wide { label, back: after, call: index, from });
        }
        self.callee(call.callee);
        if let Some(exit) = call.lands {
            let label = self.out.new_label();
            self.handlers.push((self.out.here(), label));
            self.later.push(Later::Leave { label, exit, from });
        }
        if call.stops {
            self.stop_if_failed(from);
        }
        self.out.place(after);
    }

    // What comes later

    fn later(&mut self, later: Later) {
        match later {
            Later::Stop { label, code, from } => {
                self.mark(from);
                self.out.place(label);
                self.written.traps.push([self.out.here(), code as u32]);
                M::stop(&mut self.out);
            }
            Later::Between { label, block, way } => {
                self.mark(NONE);
                self.out.place(label);
                self.go(block, way, None);
            }
            Later::Leave { label, exit, from } => {
                self.mark(NONE);
                self.out.place(label);
                self.give_exit(exit, from);
            }
            Later::Wide { label, back, call, from } => {
                self.mark(from);
                self.out.place(label);
                let call = &self.code.calls[call as usize];
                let args = arguments::<M>(self.code, call).take(call.count as usize - 1);
                for (index, (_, place)) in args.enumerate() {
                    let place = match place {
                        Place::Pushed(index) => Place::Stack(self.pushed(index, false)),
                        other => other,
                    };
                    self.give(place, TAKEN + 8 * index);
                }
                self.simple(Code::Constant(Constant::Int(START)), M::INT_ARGS[0] as u32, NONE, 0);
                self.callee(Callee::Function(call.wide.expect("there is one")));
                M::jump(&mut self.out, back);
            }
            Later::Rare { label, back, inst, call } => {
                self.mark(inst.from);
                self.out.place(label);
                self.rare(&inst, call);
                M::jump(&mut self.out, back);
            }
        }
    }

    fn rare(&mut self, inst: &Inst, index: u32) {
        let code = self.code;
        let call = &code.calls[index as usize];
        if !self.code.needs_stack {
            M::probe(&mut self.out, STACK_RESERVE as u32);
        }
        let first = self.kept as i32;
        let kept = |set: Set| each(set).zip(first..);
        for (register, slot) in kept(call.keeps) {
            self.simple(Code::Spill(slot), NONE, register as u32, 0);
        }
        let mut list = vec![(Place::Register(M::INT_ARGS[0]), Place::Register(M::CONTEXT))];
        let places = &self.allocated.places[call.first as usize..];
        list.extend(arguments::<M>(code, call).zip(places).map(|((_, to), &from)| (to, from)));
        let mut insts = vec![];
        moves::all::<M>(&mut list, NONE, &mut insts);
        self.moves(&insts);
        self.callee(call.callee);
        if call.stops {
            self.stop_if_failed(inst.from);
        }
        if inst.to != NONE {
            let to = inst.to as Register;
            let result = if class_of(to) == Class::Int { M::INT_RESULT } else { M::FLOAT_RESULT };
            match call.means {
                Some((cond, number)) => {
                    let code = Code::Set(Test { cond, sides: Sides::Number });
                    self.simple(code, inst.to, result as u32, number);
                }
                None => self.copy(to, result),
            }
        }
        for (register, slot) in kept(call.keeps) {
            self.simple(Code::Reload(slot), register as u32, NONE, 0);
        }
    }

    // The way into the wide version

    /// Puts a value into the context.
    fn give(&mut self, place: Place, offset: usize) {
        let register = match place {
            Place::Register(register) => register,
            Place::Stack(slot) => {
                let spare = M::SPARE[Class::Float as usize];
                self.simple(Code::Reload(slot), spare as u32, NONE, 0);
                spare
            }
            Place::Constant(constant) => {
                let class = if matches!(constant, Constant::Float(_)) { Class::Float } else { Class::Int };
                let spare = M::SPARE[class as usize];
                self.simple(Code::Constant(constant), spare as u32, NONE, 0);
                spare
            }
            Place::Pushed(_) => unreachable!("arguments are only written"),
        };
        self.store_context(register, offset);
    }

    fn give_exit(&mut self, exit: u32, from: u32) {
        let exit = &self.code.exits[exit as usize];
        let Some((first, end)) = exit.needs else {
            self.mark(from);
            self.written.traps.push([self.out.here(), Failure::TooBig as u32]);
            return M::stop(&mut self.out);
        };
        for (index, at) in (first..end).enumerate() {
            let is_result = exit.has_result && at + 1 == end;
            let place = self.allocated.places[at as usize];
            self.give(place, TAKEN + 8 * if is_result { RESULT as usize } else { index });
        }
        self.give(Place::Constant(Constant::Int(exit.point)), POINT);
        let leave = *self.leave.get_or_insert_with(|| self.out.new_label());
        M::jump(&mut self.out, leave);
    }

    /// Finds the wide version, calls it, and returns what it returns. Without the way back to
    /// here, nobody would know which function this is.
    fn leave(&mut self, label: Label) {
        self.mark(NONE);
        self.out.place(label);
        if !self.code.needs_stack {
            M::probe(&mut self.out, STACK_RESERVE as u32);
        }
        let [context, first, second] = [M::CONTEXT, M::INT_ARGS[0], M::INT_ARGS[1]];
        self.copy(first, context);
        M::call_context(&mut self.out, ENTER);
        self.copy(M::TEST, M::INT_RESULT);
        self.load_context(first, POINT);
        M::call_register(&mut self.out, M::TEST);
        if let Returns::HandsOver(returns) = self.returns {
            // A large result goes to another place in the caller. After any other one, the caller
            // goes on there too if objects have large numbers by now.
            let result = if returns == Some(Type::Float) { M::FLOAT_RESULT } else { M::INT_RESULT };
            let slot = self.allocated.slots as i32;
            if self.returns.is_kept() {
                self.simple(Code::Spill(slot), NONE, result as u32, 0);
            }
            match returns {
                None => self.simple(Code::Constant(Constant::Int(0)), second as u32, NONE, 0),
                _ => self.copy(second, result),
            }
            self.copy(first, context);
            M::call_context(&mut self.out, HAND_OVER);
            if self.returns.is_kept() {
                self.simple(Code::Reload(slot), result as u32, NONE, 0);
            }
        }
        M::end(&mut self.out, &self.frame);
    }

    // What comes after the code

    /// Writes the texts and other constants, and fills in how far away they are. Says if that is
    /// not too far.
    fn data(&mut self) -> bool {
        let list = std::mem::take(&mut self.out.data);
        let mut known: BTreeMap<Constant, u32> = list.iter().map(|&(_, constant, _)| (constant, 0)).collect();
        for (&constant, place) in &mut known {
            let bytes = &mut self.out.bytes;
            if !matches!(constant, Constant::Data(Data::Bytes(_))) {
                bytes.resize(bytes.len().next_multiple_of(8), 0);
            }
            *place = bytes.len() as u32;
            match constant {
                Constant::Int(value) => bytes.extend(value.to_le_bytes()),
                Constant::Float(value) => bytes.extend(value.to_le_bytes()),
                Constant::Data(Data::Text(text)) => bytes.extend(layout::literal(&self.f.texts[text as usize])),
                Constant::Data(Data::Bytes(text)) => bytes.extend(self.f.texts[text as usize].as_bytes()),
                Constant::Data(Data::Table(table)) => bytes.extend(&self.f.tables[table as usize]),
                Constant::Data(Data::Whole(shape)) => {
                    bytes.extend(layout::whole(typhon_ir::Shape(shape)).to_le_bytes());
                }
            }
        }
        list.into_iter().all(|(at, constant, kind)| {
            M::fill_in(&mut self.out.bytes, at as usize, kind, known[&constant] as i64 - at as i64)
        })
    }
}

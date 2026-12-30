//! Takes apart the values that consist of several parts.
//!
//! A tuple, a small object that never changes and a number that can be `None` are single values in
//! Python, but none of them is on the heap. This pass replaces each by its parts, the numbers and
//! objects that it consists of, and each part gets a register of its own.

use crate::rebuild::Rebuild;
use crate::{Block, Counter, End, Function, Layout, List, Loop, Op, Routine, Slot, Target, Type, Unary, Val};
use typhon_abi::layout::{parts, width};

/// The parts of all types in a list, such as those of a function's parameters.
pub fn split_types(types: impl Iterator<Item = Type>, layouts: &[Layout]) -> Vec<Type> {
    let mut all = vec![];
    types.for_each(|ty| parts(layouts, ty, &mut all));
    all
}

/// Which part of all module variables is the first one of each of them.
pub fn first_parts(globals: &[Type], layouts: &[Layout]) -> Vec<u32> {
    let mut next = 0;
    let first = |&ty: &Type| {
        next += width(layouts, ty);
        next - width(layouts, ty)
    };
    globals.iter().map(first).collect()
}

/// `globals` is what [`first_parts`] says.
pub fn split(f: Function, layouts: &[Layout], globals: &[u32]) -> Function {
    let is_whole = |ty: &Type| matches!(ty, Type::Value(_));
    let changes = |op: &Op| match *op {
        Op::Group(_) => true,
        Op::Load(global) | Op::Store(global, _) => globals[global as usize] != global,
        _ => false,
    };
    if !f.types.iter().chain(&f.returns).any(is_whole) && !f.ops.iter().any(changes) {
        return f;
    }
    let all = Vec::with_capacity(f.ops.len() + f.ops.len() / 8);
    let mut split = Split { to: Rebuild::new(&f), layouts, globals, all, parts: vec![List::default(); f.ops.len()] };
    split.to.new.returns = f.returns.map(|ty| split_types([ty].into_iter(), layouts)[0]);
    for block in f.all_blocks() {
        split.block(block);
    }
    let one = |v: Val| split.get(v)[0];
    let loops = f.loops.iter().map(|l| Loop {
        counter: l.counter.map(|c| Counter {
            param: one(c.param),
            low: one(c.low),
            high: one(c.high),
            step: one(c.step),
        }),
        ..*l
    });
    split.to.new.loops = loops.collect();
    split.to.new.pauses = f.pauses.clone();
    split.to.new
}

struct Split<'f> {
    to: Rebuild<'f>,
    layouts: &'f [Layout],
    globals: &'f [u32],
    /// The parts of all values so far, and which of them belong to each value.
    all: Vec<Val>,
    parts: Vec<List>,
}

impl Split<'_> {
    fn get(&self, v: Val) -> &[Val] {
        &self.all[self.parts[v.0 as usize].range()]
    }

    fn part(&self, v: Val, index: u32) -> Val {
        self.get(v)[index as usize]
    }

    fn block(&mut self, block: Block) {
        let f = self.to.old;
        let data = *f.block(block);
        self.to.place = data.place;
        self.to.start(data.parent);
        let params = f.params(block).map(|v| (v, true));
        for (v, is_param) in params.chain(f.body(block).map(|v| (v, false))) {
            self.to.now = v;
            let start = self.all.len() as u32;
            match is_param {
                true => self.each(f.ty(v), |split, _, ty| split.to.param(ty)),
                false => self.op(v),
            }
            self.parts[v.0 as usize] = List { start, len: self.all.len() as u32 - start };
        }
        let end = match data.end {
            End::Jump(to) => End::Jump(self.target(to)),
            End::Branch(test, yes, no) => End::Branch(self.part(test, 0), self.target(yes), self.target(no)),
            End::Return(Some(v)) => {
                for index in 1..self.get(v).len() as u32 {
                    self.to.emit(Op::Give(index - 1, self.part(v, index)), Type::Nothing);
                }
                End::Return(Some(self.part(v, 0)))
            }
            end => end,
        };
        self.to.end(end);
    }

    fn target(&mut self, to: Target) -> Target {
        Target { args: self.list(to.args), ..to }
    }

    fn list(&mut self, list: List) -> List {
        let Split { to, all, parts, .. } = self;
        to.list(to.old.list(list).iter().flat_map(|v| &all[parts[v.0 as usize].range()]).copied())
    }

    /// Calls `each` for every part of a type, with the part's index and type, and adds what it gives.
    fn each(&mut self, ty: Type, mut each: impl FnMut(&mut Self, u32, Type) -> Val) {
        let mut add = |split: &mut Self, index, ty| {
            let part = each(split, index, ty);
            split.all.push(part);
        };
        match ty {
            Type::Value(_) => {
                let types = split_types([ty].into_iter(), self.layouts);
                (0..).zip(types).for_each(|(index, ty)| add(self, index, ty));
            }
            ty => add(self, 0, ty),
        }
    }

    /// Keeps what does something at its end until here, because the whole value still has it. Python
    /// lets go of the last part first.
    fn stay(&mut self, whole: List) {
        for index in whole.range().rev() {
            let part = self.all[index];
            if matches!(self.to.new.ty(part), Type::Ref(shape) if self.to.old.ending.has(shape.0.into())) {
                let args = self.to.list([part]);
                self.to.emit(Op::Runtime(Routine::KeepOpen, args), Type::Nothing);
            }
        }
    }

    /// Adds the parts of an operation.
    fn op(&mut self, v: Val) {
        let (f, ty) = (self.to.old, self.to.old.ty(v));
        let nothing = Type::Nothing;
        match f.op(v) {
            Op::Group(list) => {
                let start = self.all.len() as u32;
                for &v in f.list(list) {
                    self.all.extend_from_within(self.parts[v.0 as usize].range());
                }
                self.stay(List { start, len: self.all.len() as u32 - start });
            }
            Op::Field(whole, first) => {
                let whole = self.parts[whole.0 as usize];
                self.stay(whole);
                let start = whole.range().start + first as usize;
                self.all.extend_from_within(start..start + width(self.layouts, ty) as usize);
            }
            Op::Select(test, a, b) => {
                let test = self.part(test, 0);
                self.each(ty, |split, i, ty| split.to.emit(Op::Select(test, split.part(a, i), split.part(b, i)), ty));
            }
            Op::Load(global) => {
                let first = self.globals[global as usize];
                self.each(ty, |split, i, ty| split.to.emit(Op::Load(first + i), ty));
            }
            Op::Store(global, a) => {
                let first = self.globals[global as usize];
                self.each(f.ty(a), |split, i, _| split.to.emit(Op::Store(first + i, split.part(a, i)), nothing));
            }
            Op::Get(object, offset) => {
                let object = self.part(object, 0);
                self.each(ty, |split, i, ty| split.to.emit(Op::Get(object, offset + 8 * i), ty));
            }
            Op::Set(object, offset, a) => {
                let object = self.part(object, 0);
                self.each(f.ty(a), |split, i, _| {
                    split.to.emit(Op::Set(object, offset + 8 * i, split.part(a, i)), nothing)
                });
            }
            Op::At(items, index, slot) => {
                let (items, index, count) = (self.part(items, 0), self.part(index, 0), width(self.layouts, ty));
                self.each(ty, |split, i, ty| split.to.emit(Op::At(items, index, part_of(slot, i, count)), ty));
            }
            Op::Put(items, index, a, slot) => {
                let (items, index, count) = (self.part(items, 0), self.part(index, 0), self.get(a).len() as u32);
                self.each(f.ty(a), |split, i, _| {
                    split.to.emit(Op::Put(items, index, split.part(a, i), part_of(slot, i, count)), nothing)
                });
            }
            Op::Unary(Unary::Moved, a) => self.each(ty, |split, i, ty| match (ty.is_ref(), split.part(a, i)) {
                (true, a) => split.to.emit(Op::Unary(Unary::Moved, a), ty),
                (false, a) => a,
            }),
            Op::Call(callee, args) => {
                let args = self.list(args);
                self.each(ty, |split, i, ty| {
                    split.to.emit(if i == 0 { Op::Call(callee, args) } else { Op::Extra(i - 1) }, ty)
                });
            }
            Op::Runtime(routine, args) => {
                let args = self.list(args);
                let one = self.to.emit(Op::Runtime(routine, args), ty);
                self.all.push(one);
            }
            op => {
                let one = self.to.emit(op.with(|v| self.all[self.parts[v.0 as usize].start as usize]), ty);
                self.all.push(one);
            }
        }
    }
}

/// The slot of one of `count` parts of an item.
fn part_of(slot: Slot, i: u32, count: u32) -> Slot {
    let width = if slot == Slot::WHOLE { count as u8 } else { slot.width };
    Slot { width, at: slot.at + i as u8 }
}

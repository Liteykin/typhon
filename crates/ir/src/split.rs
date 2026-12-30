//! Takes apart the values that consist of several parts.
//!
//! A tuple, a small object that never changes and a number that can be `None` are single values in
//! Python, but none of them is on the heap. This pass replaces each by its parts, the numbers and
//! objects that it consists of, and each part gets a register of its own.

use crate::rebuild::Rebuild;
use crate::{Block, Counter, End, Function, Layout, List, Loop, Op, Routine, Slot, Target, Type, Unary, Val};
use typhon_abi::layout::parts;

/// The parts of all types in a list, such as those of a function's parameters.
pub fn split_types(types: impl Iterator<Item = Type>, layouts: &[Layout]) -> Vec<Type> {
    let mut all = vec![];
    types.for_each(|ty| parts(layouts, ty, &mut all));
    all
}

pub fn split(f: Function, layouts: &[Layout], globals: &[Type]) -> Function {
    let is_whole = |ty: &Type| matches!(ty, Type::Value(_));
    let is_group = |op: &Op| matches!(op, Op::Group(_));
    if !f.types.iter().chain(&f.returns).chain(globals).any(is_whole) && !f.ops.iter().any(is_group) {
        return f;
    }
    // The index of the first part of each module variable.
    let mut first = 0;
    let globals = globals.iter().map(|&ty| {
        let start = first;
        first += split_types([ty].into_iter(), layouts).len() as u32;
        start
    });
    let globals = globals.collect();
    let mut split = Split { to: Rebuild::new(&f), layouts, globals, parts: vec![vec![]; f.ops.len()] };
    split.to.new.returns = f.returns.map(|ty| split.types(ty)[0]);
    for block in f.all_blocks() {
        split.block(block);
    }
    let one = |v: Val| split.parts[v.0 as usize][0];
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
    globals: Vec<u32>,
    /// The parts of each value.
    parts: Vec<Vec<Val>>,
}

impl Split<'_> {
    fn types(&self, ty: Type) -> Vec<Type> {
        split_types([ty].into_iter(), self.layouts)
    }

    fn get(&self, v: Val) -> &[Val] {
        &self.parts[v.0 as usize]
    }

    fn block(&mut self, block: Block) {
        let f = self.to.old;
        let data = *f.block(block);
        self.to.place = data.place;
        self.to.start(data.parent);
        for v in f.params(block) {
            self.to.now = v;
            self.parts[v.0 as usize] = self.types(f.ty(v)).into_iter().map(|ty| self.to.param(ty)).collect();
        }
        for v in f.body(block) {
            self.to.now = v;
            self.parts[v.0 as usize] = self.op(v);
        }
        let end = match data.end {
            End::Jump(to) => End::Jump(self.target(to)),
            End::Branch(test, yes, no) => End::Branch(self.get(test)[0], self.target(yes), self.target(no)),
            End::Return(Some(v)) => {
                let all = self.get(v).to_vec();
                for (index, &part) in all.iter().enumerate().skip(1) {
                    self.to.emit(Op::Give(index as u32 - 1, part), Type::Nothing);
                }
                End::Return(Some(all[0]))
            }
            end => end,
        };
        self.to.end(end);
    }

    fn target(&mut self, to: Target) -> Target {
        Target { args: self.list(to.args), ..to }
    }

    fn list(&mut self, list: List) -> List {
        let all: Vec<Val> = self.to.old.list(list).iter().flat_map(|&v| self.get(v)).copied().collect();
        self.to.list(all)
    }

    /// Calls `each` for every part of a type, with the part's index and type.
    fn each(&mut self, ty: Type, mut each: impl FnMut(&mut Rebuild, u32, Type) -> Val) -> Vec<Val> {
        let types = self.types(ty);
        types.into_iter().enumerate().map(|(index, ty)| each(&mut self.to, index as u32, ty)).collect()
    }

    /// Keeps what does something at its end until here, because the whole value still has it. Python
    /// lets go of the last part first.
    fn stay(&mut self, parts: &[Val]) {
        let ends =
            |part: &Val| matches!(self.to.new.ty(*part), Type::Ref(shape) if self.to.old.ending.has(shape.0.into()));
        let ending: Vec<Val> = parts.iter().copied().filter(ends).collect();
        for part in ending.into_iter().rev() {
            let args = self.to.list([part]);
            self.to.emit(Op::Runtime(Routine::KeepOpen, args), Type::Nothing);
        }
    }

    fn op(&mut self, v: Val) -> Vec<Val> {
        let (f, ty) = (self.to.old, self.to.old.ty(v));
        let nothing = Type::Nothing;
        match f.op(v) {
            Op::Group(list) => {
                let all: Vec<Val> = f.list(list).iter().flat_map(|&v| self.get(v)).copied().collect();
                self.stay(&all);
                all
            }
            Op::Field(whole, first) => {
                let (count, all) = (self.types(ty).len(), self.get(whole).to_vec());
                self.stay(&all);
                all[first as usize..][..count].to_vec()
            }
            Op::Select(test, a, b) => {
                let (test, a, b) = (self.get(test)[0], self.get(a).to_vec(), self.get(b).to_vec());
                self.each(ty, |to, i, ty| to.emit(Op::Select(test, a[i as usize], b[i as usize]), ty))
            }
            Op::Load(global) => {
                let first = self.globals[global as usize];
                self.each(ty, |to, i, ty| to.emit(Op::Load(first + i), ty))
            }
            Op::Store(global, a) => {
                let (first, a) = (self.globals[global as usize], self.get(a).to_vec());
                self.each(f.ty(a_type(f, v)), |to, i, _| to.emit(Op::Store(first + i, a[i as usize]), nothing))
            }
            Op::Get(object, offset) => {
                let object = self.get(object)[0];
                self.each(ty, |to, i, ty| to.emit(Op::Get(object, offset + 8 * i), ty))
            }
            Op::Set(object, offset, a) => {
                let (object, a) = (self.get(object)[0], self.get(a).to_vec());
                self.each(f.ty(a_type(f, v)), |to, i, _| {
                    to.emit(Op::Set(object, offset + 8 * i, a[i as usize]), nothing)
                })
            }
            Op::At(items, index, slot) => {
                let (items, index) = (self.get(items)[0], self.get(index)[0]);
                let slot = |i, count| part_of(slot, i, count);
                let count = self.types(ty).len();
                self.each(ty, |to, i, ty| to.emit(Op::At(items, index, slot(i, count)), ty))
            }
            Op::Put(items, index, a, slot) => {
                let (items, index, a) = (self.get(items)[0], self.get(index)[0], self.get(a).to_vec());
                self.each(f.ty(a_type(f, v)), |to, i, _| {
                    to.emit(Op::Put(items, index, a[i as usize], part_of(slot, i, a.len())), nothing)
                })
            }
            Op::Unary(Unary::Moved, a) => {
                let a = self.get(a).to_vec();
                self.each(ty, |to, i, ty| match ty.is_ref() {
                    true => to.emit(Op::Unary(Unary::Moved, a[i as usize]), ty),
                    false => a[i as usize],
                })
            }
            Op::Call(callee, args) => {
                let args = self.list(args);
                if ty == nothing {
                    return vec![self.to.emit(Op::Call(callee, args), nothing)];
                }
                self.each(ty, |to, i, ty| to.emit(if i == 0 { Op::Call(callee, args) } else { Op::Extra(i - 1) }, ty))
            }
            Op::Runtime(routine, args) => {
                let args = self.list(args);
                vec![self.to.emit(Op::Runtime(routine, args), ty)]
            }
            op => vec![self.to.emit(op.with(|v| self.parts[v.0 as usize][0]), ty)],
        }
    }
}

/// The value that an operation stores.
fn a_type(f: &Function, v: Val) -> Val {
    match f.op(v) {
        Op::Store(_, a) | Op::Set(_, _, a) | Op::Put(_, _, a, _) => a,
        _ => unreachable!("only these store something"),
    }
}

/// The slot of one of `count` parts of an item.
fn part_of(slot: Slot, i: u32, count: usize) -> Slot {
    let width = if slot == Slot::WHOLE { count as u8 } else { slot.width };
    Slot { width, at: slot.at + i as u8 }
}

//! Picks instructions for the operations of a function.
//!
//! It goes backwards. So whoever uses a value is seen first, and can take the operation that
//! makes it along: an addition becomes a part of an address, a comparison a part of a jump. What
//! nobody asked for by the time it comes up is left out.

mod numbers;
mod objects;

use super::repeats::Repeats;
use super::{Call, Callee, Change, Class, Code, Cond, Constant, Data, Exit, Inst, Machine, Math, NONE};
use super::{Selected, Sides, Size, Test, Value, Way};
use std::marker::PhantomData;
use typhon_ir::layout::MOST_TAKEN;
use typhon_ir::{Binary, Block, End, Exits, Failure, Function, List, Numbers, Op, Order, Part, Range, Ranges};
use typhon_ir::{Routine, Slot, Type, Unary, Val, WIDE, layout};
use typhon_runtime::{EXTRA, FAILED, FAULTS_NEED_STACK, GLOBALS, LARGE, TAKEN, WHOLES};

pub use objects::Look;

/// Which version of a function to compile.
#[derive(Clone, Copy)]
pub enum Version<'t> {
    Fast {
        ranges: &'t Ranges,
        exits: &'t Exits,
        /// See [`typhon_ir::Outlook`].
        fills: bool,
    },
    /// With the original operation that each of its operations belongs to.
    Wide { from: &'t [Val] },
}

/// Ints up to here are exactly floats.
const EXACT: i64 = 1 << 53;

/// Says about the address of an item that this operation makes it.
const FIRST: Value = 1 << 31;

/// The second side of a calculation or a comparison.
#[derive(Clone, Copy)]
enum Side {
    Value(Value),
    Number(i64),
    /// Shifted to the left, or below zero to the right with its sign.
    Shifted(Value, i64),
}

/// A test with what it looks at.
#[derive(Clone, Copy)]
struct Asked {
    test: Test,
    args: [Value; 2],
    number: i64,
}

impl Asked {
    fn new(cond: Cond, sides: Sides, args: [Value; 2], number: i64) -> Asked {
        Asked { test: Test { cond, sides }, args, number }
    }

    fn opposite(self) -> Asked {
        Asked { test: self.test.opposite(), ..self }
    }
}

const OVERFLOW: Asked = Asked { test: Test { cond: Cond::Overflow, sides: Sides::Flags }, args: [NONE; 2], number: 0 };
const PRODUCT_OVERFLOW: Asked =
    Asked { test: Test { cond: Cond::ProductOverflow, sides: Sides::Flags }, args: [NONE; 2], number: 0 };

pub struct Selector<'t, M> {
    f: &'t Function,
    version: Version<'t>,
    looks: &'t [Look],
    /// The blocks that rarely run.
    cold: &'t [bool],
    /// Which operations matter. Those that no instruction asks for are left out all the same.
    live: &'t [bool],
    /// See [`Function::tested`].
    tested: Vec<bool>,
    /// The value that each operation gives. Several can have the same one.
    same: Vec<Value>,
    /// The same, but tests also count as another name for an earlier one. They are made again
    /// each time, because that's faster than to keep the answer.
    equal: Vec<Value>,
    repeats: Repeats<'t>,
    /// The address of an item with several parts, if more than one operation is about that item.
    /// The first of them makes it, see [`FIRST`].
    items: Vec<Value>,
    /// How many operations use each value.
    uses: Vec<u32>,
    /// Whether something wants the value in a register.
    needed: Vec<bool>,
    /// The operation that is being translated, and the first one of its block.
    now: Val,
    first: u32,
    is_cold: bool,
    /// The functions that are called. Their order is a part of what the function is known by.
    callees: Numbers,
    /// Finds constants that are there already, by a number made from their bits.
    known: Vec<Value>,
    out: Selected,
    machine: PhantomData<M>,
}

pub fn class(ty: Type) -> Class {
    if ty == Type::Float { Class::Float } else { Class::Int }
}

fn size(ty: Type) -> Size {
    match ty {
        Type::Float => Size::Float,
        Type::Bool => Size::Byte,
        _ => Size::Word,
    }
}

fn int_cond(order: Order) -> Cond {
    use Cond::*;
    [Equal, NotEqual, Less, NotGreater, Greater, NotLess][order as usize]
}

impl<'t, M: Machine> Selector<'t, M> {
    pub fn new(f: &'t Function, version: Version<'t>, looks: &'t [Look], live: &'t [bool], cold: &'t [bool]) -> Self {
        let count = f.ops.len();
        let out = Selected {
            insts: Vec::with_capacity(count + count / 2),
            blocks: vec![super::Block::default(); f.blocks.len()],
            classes: f.types[..count].iter().map(|&ty| class(ty)).collect(),
            constant: vec![NONE; count],
            ..Selected::default()
        };
        Selector {
            f,
            version,
            looks,
            cold,
            tested: f.tested(live),
            live,
            same: (0..count as u32).collect(),
            equal: (0..count as u32).collect(),
            repeats: Repeats::new(f),
            items: vec![NONE; count],
            uses: vec![0; count],
            needed: vec![false; count],
            now: Val(0),
            first: 0,
            is_cold: false,
            callees: f.callees(),
            known: vec![NONE; count.next_power_of_two().max(16)],
            out,
            machine: PhantomData,
        }
    }

    /// Picks everything. Blocks that nobody can get to aren't `reached`.
    pub fn run(mut self, reached: &[bool]) -> Selected {
        let f = self.f;
        for block in f.all_blocks().filter(|block| reached[block.0 as usize]) {
            self.look(block);
        }
        for block in f.all_blocks().collect::<Vec<_>>().into_iter().rev() {
            if !reached[block.0 as usize] {
                continue;
            }
            self.first = f.block(block).first;
            let end = f.blocks.get(block.0 as usize + 1).map_or(f.ops.len() as u32, |next| next.first);
            self.is_cold = self.cold[block.0 as usize];
            // Everything is written the wrong way around first.
            let last = self.out.insts.len();
            self.end(block);
            self.out.insts[last..].reverse();
            for v in (self.first + f.block(block).params..end).rev().map(Val) {
                let makes_address = self.items[v.0 as usize] != NONE && self.items[v.0 as usize] & FIRST != 0;
                if self.needed[v.0 as usize] || makes_address || self.live[v.0 as usize] && self.must_run(v) {
                    self.now = v;
                    let start = self.out.insts.len();
                    self.op(v);
                    self.out.insts[start..].reverse();
                }
            }
            let first = self.out.params.len() as u32;
            let params = f.params(block).filter(|v| block.0 == 0 || self.live[v.0 as usize]);
            self.out.params.extend(params.map(|v| v.0));
            let place = &mut self.out.blocks[block.0 as usize];
            (place.start, place.end) = (self.out.insts.len() as u32, last as u32);
            place.params = (first, self.out.params.len() as u32);
        }
        self.out.insts.reverse();
        let count = self.out.insts.len() as u32;
        for block in &mut self.out.blocks {
            (block.start, block.end) = (count - block.start, count - block.end);
        }
        self.out.callees = self.callees.all;
        self.out
    }

    /// Finds the operations of a block that only are another name for some value, and counts how
    /// often each value is used.
    fn look(&mut self, block: Block) {
        let f = self.f;
        self.repeats.enter(block);
        for v in f.body(block).filter(|v| self.live[v.0 as usize]) {
            let same = match f.op(v) {
                Op::Int(value) => self.constant(Constant::Int(value)),
                Op::Bool(value) => self.constant(Constant::Int(value as i64)),
                Op::Null => self.constant(Constant::Int(0)),
                Op::Float(value) => self.constant(Constant::Float(value.to_bits())),
                Op::Text(text) => self.constant(Constant::Data(Data::Text(text))),
                Op::Table(table) => self.constant(Constant::Data(Data::Table(table))),
                Op::Unary(Unary::IntToWord | Unary::WordToInt | Unary::Moved | Unary::Known, a) => self.same(a),
                Op::Select(test, a, b) if let Some(holds) = self.int(test) => self.same(if holds != 0 { a } else { b }),
                op => {
                    let found = self.repeats.find(v, &self.equal).map(|found| self.same(found));
                    let is_test = matches!(op, Op::Compare(..) | Op::CompareMixed(..) | Op::Within(..));
                    if let Some(same) = found.filter(|_| !is_test) {
                        same
                    } else {
                        self.equal[v.0 as usize] = found.unwrap_or(v.0);
                        self.share_item(v);
                        f.uses(op, |used| self.uses[self.same[used.0 as usize] as usize] += 1);
                        continue;
                    }
                }
            };
            self.same[v.0 as usize] = same;
            self.equal[v.0 as usize] = same;
        }
        let end = f.block(block).end;
        if let End::Branch(v, ..) | End::Return(Some(v)) = end {
            self.uses[self.same[v.0 as usize] as usize] += 1;
        }
        for target in end.targets() {
            for (&arg, param) in f.list(target.args).iter().zip(f.params(target.block)) {
                self.uses[self.same[arg.0 as usize] as usize] += self.live[param.0 as usize] as u32;
            }
        }
    }

    /// Lets an operation use the address of an item that an earlier one in the block needs too.
    fn share_item(&mut self, v: Val) {
        if let Op::At(items, index, slot) | Op::Put(items, index, _, slot) = self.f.op(v)
            && slot.width > 1
            && self.int(index).is_none()
            && let Some(first) = self.repeats.same_item(v, [self.same(items), self.same(index)], slot.width)
        {
            if self.items[first.0 as usize] == NONE {
                self.items[first.0 as usize] = self.new_int() | FIRST;
            }
            self.items[v.0 as usize] = self.items[first.0 as usize] & !FIRST;
        }
    }

    fn must_run(&self, v: Val) -> bool {
        let op = self.f.op(v);
        if matches!(op, Op::Extra(_) | Op::Taken(_)) {
            return false;
        }
        // What a method does can matter, even if nobody needs the answer.
        self.same[v.0 as usize] == v.0
            && (op.has_effect() || self.f.asks && matches!(op, Op::Runtime(routine, _) if routine.asks()))
    }

    // Values

    fn same(&self, v: Val) -> Value {
        self.same[v.0 as usize]
    }

    /// Asks for a value in a register.
    fn get(&mut self, v: Val) -> Value {
        let same = self.same(v);
        self.needed[same as usize] = true;
        same
    }

    fn side(&mut self, v: Val) -> Side {
        self.int(v).map_or_else(|| Side::Value(self.get(v)), Side::Number)
    }

    fn known_constant(&self, v: Val) -> Option<Constant> {
        self.out.constants.get(self.out.constant[self.same(v) as usize] as usize).copied()
    }

    fn int(&self, v: Val) -> Option<i64> {
        match self.known_constant(v)? {
            Constant::Int(value) => Some(value),
            _ => None,
        }
    }

    /// The operation behind a value that nobody else uses, so that it can become a part of what
    /// uses it. That only goes for operations that give the same result later on.
    fn inside(&self, v: Val) -> Option<Op> {
        let same = self.same(v);
        let is_alone = same >= self.first && self.uses[same as usize] == 1 && !self.needed[same as usize];
        (is_alone && (same as usize) < self.f.ops.len()).then(|| self.f.ops[same as usize])
    }

    fn range(&self, v: Val) -> Range {
        match self.version {
            Version::Fast { ranges, .. } => ranges.at(self.now, v),
            Version::Wide { .. } => Range::ALL,
        }
    }

    fn new_value(&mut self, class: Class) -> Value {
        self.out.classes.push(class);
        self.out.constant.push(NONE);
        self.uses.push(0);
        self.needed.push(true);
        self.out.classes.len() as Value - 1
    }

    fn new_int(&mut self) -> Value {
        self.new_value(Class::Int)
    }

    fn new_float(&mut self) -> Value {
        self.new_value(Class::Float)
    }

    fn constant(&mut self, constant: Constant) -> Value {
        if 2 * self.out.constants.len() >= self.known.len() {
            let all: Vec<Value> = self.known.iter().copied().filter(|&value| value != NONE).collect();
            self.known = vec![NONE; 2 * self.known.len()];
            for value in all {
                let place = self.find(self.out.constants[self.out.constant[value as usize] as usize]);
                self.known[place] = value;
            }
        }
        let place = self.find(constant);
        if self.known[place] == NONE {
            let class = if matches!(constant, Constant::Float(_)) { Class::Float } else { Class::Int };
            self.known[place] = self.new_value(class);
            self.out.constant[self.known[place] as usize] = self.out.constants.len() as u32;
            self.out.constants.push(constant);
        }
        self.known[place]
    }

    /// Where a constant is in `known`, or where it can go.
    fn find(&self, constant: Constant) -> usize {
        let (kind, bits) = match constant {
            Constant::Int(value) => (0, value as u64),
            Constant::Float(bits) => (1, bits),
            Constant::Data(Data::Text(text)) => (2, text as u64),
            Constant::Data(Data::Bytes(text)) => (3, text as u64),
            Constant::Data(Data::Table(table)) => (4, table as u64),
        };
        let mut place = ((bits ^ kind << 60).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20) as usize;
        loop {
            place &= self.known.len() - 1;
            let known = self.known[place];
            if known == NONE || self.out.constants[self.out.constant[known as usize] as usize] == constant {
                return place;
            }
            place += 1;
        }
    }

    // Instructions

    fn emit(&mut self, code: Code, to: Value, args: [Value; 4], number: i64) {
        let from = match self.version {
            Version::Wide { from } => from.get(self.now.0 as usize).map_or(NONE, |v| v.0),
            Version::Fast { .. } => self.now.0,
        };
        self.out.insts.push(Inst { code, to, args, number, from });
    }

    fn number(&mut self, to: Value, math: Math, a: Value, number: i64) {
        self.math(to, math, a, Side::Number(number));
    }

    /// `to = a math b`, in the shortest form that there is.
    fn math(&mut self, to: Value, math: Math, a: Value, b: Side) {
        match b {
            Side::Number(number) if math == Math::Sub && number != i64::MIN => {
                self.math(to, Math::Add, a, Side::Number(-number));
            }
            Side::Number(number) if M::fits(math, number) => {
                self.emit(Code::MathNumber(math), to, [a, NONE, NONE, NONE], number);
            }
            Side::Shifted(b, by) if M::takes_shift(math, by) => {
                self.emit(Code::MathShifted(math), to, [a, b, NONE, NONE], by);
            }
            _ => {
                let b = self.alone(b);
                self.emit(Code::Math(math), to, [a, b, NONE, NONE], 0);
            }
        }
    }

    /// The same with a new value for the result.
    fn new_math(&mut self, math: Math, a: Value, b: Side) -> Value {
        let class = self.out.classes[a as usize];
        let to = self.new_value(class);
        self.math(to, math, a, b);
        to
    }

    /// One side as a value of its own.
    fn alone(&mut self, side: Side) -> Value {
        match side {
            Side::Value(value) => value,
            Side::Number(number) => self.constant(Constant::Int(number)),
            Side::Shifted(value, by) if by < 0 => self.new_math(Math::Sar, value, Side::Number(-by)),
            Side::Shifted(value, by) => self.new_math(Math::Shl, value, Side::Number(by)),
        }
    }

    fn change(&mut self, to: Value, change: Change, a: Value) {
        self.emit(Code::Change(change), to, [a, NONE, NONE, NONE], 0);
    }

    fn new_change(&mut self, change: Change, a: Value) -> Value {
        let is_float = matches!(change, Change::IntToFloat | Change::AbsoluteFloat);
        let to = self.new_value(if is_float { Class::Float } else { Class::Int });
        self.change(to, change, a);
        to
    }

    /// Another name for a value.
    fn copy(&mut self, to: Value, from: Value) {
        self.emit(Code::Move, to, [from, NONE, NONE, NONE], 0);
    }

    /// Reads something from the context.
    fn load_context(&mut self, to: Value, size: Size, at: usize) {
        self.emit(Code::Load(size, 0), to, [NONE; 4], at as i64);
    }

    fn store_context(&mut self, size: Size, at: usize, value: Value) {
        self.emit(Code::Store(size, 0), NONE, [NONE, NONE, value, NONE], at as i64);
    }

    /// A value to store. Zero doesn't need a register.
    fn stored(&mut self, v: Val) -> Value {
        let is_zero = matches!(self.known_constant(v), Some(Constant::Int(0) | Constant::Float(0)));
        if is_zero { NONE } else { self.get(v) }
    }

    fn select(&mut self, to: Value, asked: Asked, yes: Value, no: Value) {
        let zero = |this: &Self, value: Value| {
            let constant = if value == NONE { NONE } else { this.out.constant[value as usize] };
            constant != NONE && this.out.constants[constant as usize] == Constant::Int(0)
        };
        let [yes, no] = [yes, no].map(|value| if M::ZERO && zero(self, value) { NONE } else { value });
        self.emit(Code::Select(asked.test), to, [asked.args[0], asked.args[1], yes, no], asked.number);
    }

    fn set(&mut self, to: Value, asked: Asked) {
        self.emit(Code::Set(asked.test), to, [asked.args[0], asked.args[1], NONE, NONE], asked.number);
    }

    fn stop_if(&mut self, asked: Asked, failure: Failure) {
        let code = Code::Trap(asked.test, failure as u8);
        self.emit(code, NONE, [asked.args[0], asked.args[1], NONE, NONE], asked.number);
    }

    // Tests

    fn compare(&mut self, cond: Cond, a: Value, b: Side) -> Asked {
        match b {
            Side::Number(number) if M::fits(Math::Sub, number) => Asked::new(cond, Sides::Number, [a, NONE], number),
            Side::Shifted(b, by) if by < 0 && M::SHIFTS => Asked::new(cond, Sides::Shifted, [a, b], -by),
            b => Asked::new(cond, Sides::Both, [a, self.alone(b)], 0),
        }
    }

    fn compare_ints(&mut self, mut cond: Cond, mut a: Val, mut b: Val) -> Asked {
        if self.int(a).is_some() && self.int(b).is_none() {
            (cond, a, b) = (cond.flipped(), b, a);
        }
        let is_equality = matches!(cond, Cond::Equal | Cond::NotEqual);
        if is_equality && self.int(b) == Some(0) {
            match self.inside(a) {
                Some(Op::Binary(Binary::And, a, b)) => return self.bits(cond, a, b),
                Some(Op::Binary(Binary::Rem | Binary::Mod, a, by)) if let Some(size) = self.int(by) => {
                    // The bits below a power of two are the remainder, also for negative numbers.
                    if size > 0 && size.count_ones() == 1 && M::fits(Math::And, size - 1) {
                        return Asked::new(cond, Sides::BitsNumber, [self.get(a), NONE], size - 1);
                    }
                }
                _ => {}
            }
        }
        let a = self.get(a);
        let b = self.side(b);
        self.compare(cond, a, b)
    }

    fn bits(&mut self, cond: Cond, a: Val, b: Val) -> Asked {
        let (a, b) = if self.int(a).is_some() { (b, a) } else { (a, b) };
        match self.int(b) {
            Some(number) if M::fits(Math::And, number) => {
                Asked::new(cond, Sides::BitsNumber, [self.get(a), NONE], number)
            }
            _ => Asked::new(cond, Sides::Bits, [self.get(a), self.get(b)], 0),
        }
    }

    fn compare_floats(&mut self, order: Order, a: Value, b: Value) -> Asked {
        let (cond, sides) = match order {
            Order::Eq => (Cond::EqualFloats, [a, b]),
            Order::Ne => (Cond::NotEqualFloats, [a, b]),
            Order::Lt => (Cond::LessFloats, [a, b]),
            Order::Le => (Cond::LessEqualFloats, [a, b]),
            Order::Gt => (Cond::LessFloats, [b, a]),
            Order::Ge => (Cond::LessEqualFloats, [b, a]),
        };
        Asked::new(cond, Sides::Both, sides, 0)
    }

    fn is_zero(&mut self, value: Value) -> Asked {
        self.compare(Cond::Equal, value, Side::Number(0))
    }

    fn is_below_zero(&mut self, value: Value) -> Asked {
        self.compare(Cond::Less, value, Side::Number(0))
    }

    /// Whether taking one away doesn't fit, which only goes for the lowest number.
    fn is_lowest(&mut self, value: Value) -> Asked {
        self.compare(Cond::Overflow, value, Side::Number(1))
    }

    /// How to find out if a bool is true.
    fn test(&mut self, v: Val) -> Asked {
        if let Some(op) = self.inside(v) {
            if let Some(asked) = self.test_op(op) {
                return asked;
            }
            if let Op::Binary(Binary::And, a, b) = op {
                return self.bits(Cond::NotEqual, a, b);
            }
        }
        let value = self.get(v);
        if self.uses[value as usize] == 1 && matches!(self.f.ops.get(value as usize), Some(Op::Failed(_))) {
            // Then it doesn't have to be 0 or 1.
            self.uses[value as usize] = 0;
        }
        self.is_zero(value).opposite()
    }

    /// The same for the operation that makes it, if that is a kind of comparison.
    fn test_op(&mut self, op: Op) -> Option<Asked> {
        Some(match op {
            Op::Compare(order, a, b) if self.f.ty(a) == Type::Float => {
                let (a, b) = (self.get(a), self.get(b));
                self.compare_floats(order, a, b)
            }
            Op::Compare(order, a, b) => self.compare_ints(int_cond(order), a, b),
            Op::CompareMixed(order, a, b) if self.is_exact(a) => {
                let (a, b) = (self.get(a), self.get(b));
                let a = self.new_change(Change::IntToFloat, a);
                self.compare_floats(order, a, b)
            }
            Op::Within(index, length) => self.compare_ints(Cond::Below, index, length),
            Op::Unary(Unary::Not, a) => self.test(a).opposite(),
            Op::Unary(Unary::IsSmall, a) => {
                let word = self.get(a);
                let large = self.any_large(&[word]);
                self.is_below_zero(large).opposite()
            }
            _ => return None,
        })
    }

    /// A number that is below zero exactly if some of these aren't their own words, because then
    /// their first two bits differ.
    fn any_large(&mut self, words: &[Value]) -> Value {
        let moved = |this: &mut Self, word| this.new_math(Math::Xor, word, Side::Shifted(word, 1));
        let mut any = moved(self, words[0]);
        for &word in &words[1..] {
            let next = moved(self, word);
            any = self.new_math(Math::Or, any, Side::Value(next));
        }
        any
    }

    /// Whether every value this can have is exactly a float.
    fn is_exact(&self, v: Val) -> bool {
        self.range(v).within(Range::new(-EXACT, EXACT))
    }

    /// Whether some of these may not be exactly a float.
    fn test_exact(&mut self, values: &[Val]) -> Option<Asked> {
        let mut all = None;
        for &v in values {
            if self.is_exact(v) {
                continue;
            }
            let value = self.get(v);
            let moved = self.new_math(Math::Add, value, Side::Number(EXACT));
            all = Some(all.map_or(moved, |all| self.new_math(Math::Or, all, Side::Value(moved))));
        }
        // What is left has to be below 2 ** 54.
        let high = self.new_math(Math::Shr, all?, Side::Number(EXACT.ilog2() as i64 + 1));
        Some(self.is_zero(high).opposite())
    }

    // The way into the wide version

    fn can_leave(&self) -> bool {
        matches!(self.version, Version::Fast { exits, .. } if exits.find(self.now).is_some())
    }

    /// The way for the current operation.
    fn exit(&mut self) -> u32 {
        let Version::Fast { exits, .. } = self.version else { unreachable!("this is the wide version") };
        let exit = exits.find(self.now).expect("every operation that can leave has an exit");
        let (first, needs) = (self.out.values.len() as u32, exits.needs(exit));
        let mut result = Exit { needs: None, has_result: false, point: exit.point() };
        if needs.len() <= MOST_TAKEN {
            for &v in needs {
                let value = self.get(v);
                self.uses[value as usize] += 1;
                self.out.values.push(value);
            }
            let (op, ty) = (self.f.op(self.now), self.f.ty(self.now));
            // After a call, the runtime has done that.
            if exit.after && matches!(op, Op::Runtime(..)) && ty != Type::Nothing {
                result.has_result = true;
                self.out.values.push(self.now.0);
            }
            result.needs = Some((first, self.out.values.len() as u32));
        }
        self.out.exits.push(result);
        self.out.exits.len() as u32 - 1
    }

    /// If the test holds, the result needs more than 64 bits, and the function goes on in its
    /// wide version.
    fn leave_if(&mut self, asked: Asked) {
        let exit = self.exit();
        self.emit(Code::Leave(asked.test, exit), NONE, [asked.args[0], asked.args[1], NONE, NONE], asked.number);
    }

    /// After a routine that can put large numbers into objects, the function goes on in its wide
    /// version if there are any.
    fn leave_if_large(&mut self) {
        if self.can_leave() {
            let large = self.large();
            let leaves = self.is_zero(large).opposite();
            self.leave_if(leaves);
        }
    }

    /// The lowest number stands for a larger one that is in the context.
    fn leave_if_lowest(&mut self, value: Value) {
        let asked = self.is_lowest(value);
        self.leave_if(asked);
    }

    // Calls

    fn new_call(&mut self, callee: Callee, args: &[Value], result: Value) -> Call {
        let first = self.out.values.len() as u32;
        self.out.values.extend(args);
        Call {
            callee,
            first,
            count: args.len() as u32,
            result,
            skips_none: false,
            wide: None,
            stops: false,
            lands: None,
            means: None,
            keeps: 0,
        }
    }

    fn emit_call(&mut self, call: Call) {
        self.out.needs_stack |= FAULTS_NEED_STACK && !matches!(call.callee, Callee::Routine(_));
        self.out.calls.push(call);
        self.emit(Code::Call(self.out.calls.len() as u32 - 1), call.result, [NONE; 4], 0);
    }

    fn stops(&self, which: Routine) -> bool {
        which.fails() && !self.tested[self.now.0 as usize]
    }

    fn runtime(&mut self, which: Routine, args: &[Value], result: Value) {
        self.out.needs_stack |= !self.is_cold;
        // The rest of the register can be anything.
        let is_bool = which.returns() == Type::Bool && result != NONE;
        let raw = if is_bool { self.new_int() } else { result };
        let call = Call { stops: self.stops(which), ..self.new_call(Callee::Routine(which), args, raw) };
        self.emit_call(call);
        if is_bool {
            self.number(result, Math::And, raw, 1);
        }
    }

    /// `fast`, but if the test holds, the result of a routine.
    fn rare(&mut self, to: Value, asked: Asked, fast: Value, which: Routine, args: &[Value]) {
        let call = Call { stops: self.stops(which), ..self.new_call(Callee::Routine(which), args, to) };
        self.emit_rare(to, asked, fast, call);
    }

    fn emit_rare(&mut self, to: Value, asked: Asked, fast: Value, call: Call) {
        self.out.calls.push(call);
        let code = Code::Rare(asked.test, self.out.calls.len() as u32 - 1);
        self.emit(code, to, [asked.args[0], asked.args[1], fast, NONE], asked.number);
    }

    fn call(&mut self, callee: u32, args: List, to: Value) {
        let args: Vec<Value> = self.f.list(args).iter().map(|&a| self.get(a)).collect();
        let callee = Callee::Function(self.callees.number(callee) as u32);
        let lands = self.can_leave().then(|| self.exit());
        let call = Call { lands, ..self.new_call(callee, &args, to) };
        self.emit_call(call);
    }

    /// Calls the fast version of a function if all ints are small, and otherwise the wide one.
    /// If it has to be careful, it can't be the fast one either while there are large numbers in
    /// objects.
    fn wide_call(&mut self, callee: u32, args: List, is_careful: bool, to: Value) {
        let list = self.f.list(args);
        let mut args: Vec<Value> = list.iter().map(|&a| self.get(a)).collect();
        let words = list.iter().zip(&args).filter(|(a, _)| self.f.ty(**a) == Type::Word);
        let mut words: Vec<Value> = words.map(|(_, &value)| value).collect();
        if is_careful {
            words.push(self.large());
        }
        args.push(self.any_large(&words));
        let fast = Callee::Function(self.callees.number(callee) as u32);
        let wide = Some(self.callees.number(callee | WIDE) as u32);
        let call = Call { wide, ..self.new_call(fast, &args, to) };
        self.emit_call(call);
    }

    /// Isn't 0 while objects have large numbers, and then it is no small word either.
    fn large(&mut self) -> Value {
        let large = self.new_int();
        self.load_context(large, Size::Word, LARGE);
        large
    }

    // Operations

    fn end(&mut self, block: Block) {
        let f = self.f;
        // A jump belongs to no operation.
        self.now = Val(NONE);
        let end = f.block(block).end;
        for (index, target) in end.targets().enumerate() {
            let first = self.out.moves.len() as u32;
            for (&arg, param) in f.list(target.args).iter().zip(f.params(target.block)) {
                if self.live[param.0 as usize] {
                    let arg = self.get(arg);
                    self.out.moves.push((param.0, arg));
                }
            }
            let moves = (first, self.out.moves.len() as u32);
            self.out.blocks[block.0 as usize].ways[index] = Way { to: target.block.0, moves };
        }
        match end {
            End::Jump(_) => self.emit(Code::Jump, NONE, [NONE; 4], 0),
            End::Branch(test, ..) => {
                let asked = self.test(test);
                self.emit(Code::Branch(asked.test), NONE, [asked.args[0], asked.args[1], NONE, NONE], asked.number);
            }
            End::Return(value) => {
                let value = value.map_or(NONE, |v| self.get(v));
                self.emit(Code::Return, NONE, [value, NONE, NONE, NONE], 0);
            }
            End::Never | End::Open => self.emit(Code::Never, NONE, [NONE; 4], 0),
        }
    }

    fn op(&mut self, v: Val) {
        let (f, to, op) = (self.f, v.0, self.f.op(v));
        match op {
            Op::Param | Op::Gone | Op::Int(_) | Op::Float(_) | Op::Bool(_) | Op::Null => {}
            Op::Text(_) | Op::Table(_) => {}
            Op::Whole(shape) => {
                let first = self.new_int();
                self.load_context(first, Size::Word, WHOLES);
                self.math(to, Math::Add, first, Side::Number(8 * shape.0 as i64));
            }
            Op::Unary(Unary::IntToWord | Unary::WordToInt | Unary::Moved | Unary::Known, _) => {}
            Op::Binary(op, a, b) if f.ty(a) == Type::Float => self.floats(op, a, b, to),
            Op::Binary(op, a, b) => self.ints(op, a, b, to),
            Op::Compare(..) | Op::Within(..) | Op::Unary(Unary::IsSmall, _) => {
                let asked = self.test_op(op).expect("it is a comparison");
                self.set(to, asked);
            }
            Op::Unary(Unary::Not, a) => match self.inside(a).and_then(|op| self.test_op(op)) {
                Some(asked) => self.set(to, asked.opposite()),
                None => {
                    let a = self.get(a);
                    self.number(to, Math::Xor, a, 1);
                }
            },
            Op::CompareMixed(order, a, b) => self.compare_mixed(order, a, b, to),
            Op::Unary(op, a) => self.unary(op, a, to),
            Op::Select(test, a, b) => {
                let (asked, a, b) = (self.test(test), self.get(a), self.get(b));
                self.select(to, asked, a, b);
            }
            Op::Check(test, failure, _) => {
                let asked = self.test(test).opposite();
                self.stop_if(asked, failure);
            }
            Op::Load(global) => {
                self.load_context(to, size(f.ty(v)), GLOBALS + 8 * global as usize);
                if self.can_leave() {
                    self.leave_if_lowest(to);
                }
            }
            Op::Store(global, a) => {
                if self.can_leave() {
                    let value = self.get(a);
                    self.leave_if_lowest(value);
                }
                let value = self.stored(a);
                self.store_context(size(f.ty(a)), GLOBALS + 8 * global as usize, value);
            }
            Op::Call(callee, args) => self.call(callee, args, self.result(v)),
            Op::Wide(callee, args, is_careful) => self.wide_call(callee, args, is_careful, self.result(v)),
            Op::Taken(index) => self.load_context(to, size(f.ty(v)), TAKEN + 8 * index as usize),
            Op::Huge(text) => match self.version {
                Version::Fast { .. } => {
                    let zero = self.constant(Constant::Int(0));
                    let always = self.is_zero(zero);
                    self.leave_if(always);
                    self.copy(to, zero);
                }
                Version::Wide { .. } => {
                    let args = self.bytes(text);
                    self.runtime(Routine::WordParse, &args, to);
                }
            },
            Op::Runtime(which, args) => self.routine(which, args, self.result(v)),
            Op::Get(object, offset) => {
                let object = self.get(object);
                self.emit(Code::Load(size(f.ty(v)), 0), to, [object, NONE, NONE, NONE], offset as i64);
            }
            Op::Set(object, offset, a) => {
                let (object, value) = (self.get(object), self.stored(a));
                self.emit(Code::Store(size(f.ty(a)), 0), NONE, [object, NONE, value, NONE], offset as i64);
            }
            Op::Part(part, list) => {
                let list = self.get(list);
                let offset = layout::PARTS[part as usize] as i64;
                self.emit(Code::Load(Size::Word, 0), to, [list, NONE, NONE, NONE], offset);
            }
            Op::SetLength(list, length) => {
                let (list, length) = (self.get(list), self.stored(length));
                let offset = layout::PARTS[Part::Length as usize] as i64;
                self.emit(Code::Store(Size::Word, 0), NONE, [list, NONE, length, NONE], offset);
            }
            Op::At(items, index, slot) => {
                let size = if slot == Slot::BYTE { Size::Byte } else { size(f.ty(v)) };
                let (args, shift, offset) = self.item(items, index, size, slot);
                self.emit(Code::Load(size, shift), to, args, offset);
            }
            Op::Put(items, index, a, slot) => {
                let size = if slot == Slot::BYTE { Size::Byte } else { size(f.ty(a)) };
                let (mut args, shift, offset) = self.item(items, index, size, slot);
                args[2] = self.stored(a);
                self.emit(Code::Store(size, shift), NONE, args, offset);
            }
            Op::Give(part, a) => {
                let value = self.stored(a);
                self.store_context(size(f.ty(a)), EXTRA + 8 * part as usize, value);
            }
            Op::Extra(part) => self.load_context(to, size(f.ty(v)), EXTRA + 8 * part as usize),
            Op::Failed(_) if self.uses[to as usize] == 0 => self.load_context(to, Size::Word, FAILED),
            Op::Failed(_) => {
                let failed = self.new_int();
                self.load_context(failed, Size::Word, FAILED);
                let asked = self.is_zero(failed).opposite();
                self.set(to, asked);
            }
            Op::Group(_) | Op::Field(..) => unreachable!("`split` takes these apart"),
            Op::Print(text) => {
                let args = self.bytes(text);
                self.runtime(Routine::PrintText, &args, NONE);
            }
        }
    }

    /// Where the result of a call goes, if anybody wants it.
    fn result(&self, v: Val) -> Value {
        if self.f.ty(v) == Type::Nothing { NONE } else { v.0 }
    }

    /// Where the characters of a text are, and their size.
    fn bytes(&mut self, text: u32) -> [Value; 2] {
        let size = self.f.texts[text as usize].len() as i64;
        [self.constant(Constant::Data(Data::Bytes(text))), self.constant(Constant::Int(size))]
    }

    /// Where a part of an item is: the parts of its address, and how far to shift the index.
    fn item(&mut self, items: Val, index: Val, size: Size, slot: Slot) -> ([Value; 4], u8, i64) {
        let step = match slot {
            Slot::BYTE => 1,
            Slot::WHOLE => {
                if size == Size::Byte {
                    1
                } else {
                    8
                }
            }
            _ => 8 * slot.width as i64,
        };
        let part = 8 * slot.at as i64;
        let shared = self.items[self.now.0 as usize];
        if shared != NONE {
            let address = shared & !FIRST;
            if shared & FIRST != 0 {
                let (items, index) = (self.get(items), self.get(index));
                self.item_address(address, items, index, step);
            }
            return ([address, NONE, NONE, NONE], 0, part);
        }
        let base = self.get(items);
        if let Some(offset) = self.int(index).and_then(|index| index.checked_mul(step)?.checked_add(part))
            && i32::try_from(offset).is_ok()
        {
            return ([base, NONE, NONE, NONE], 0, offset);
        }
        let index = self.get(index);
        if !matches!(step, 1 | 8) {
            let address = self.new_int();
            self.item_address(address, base, index, step);
            return ([address, NONE, NONE, NONE], 0, part);
        }
        let shift = step.trailing_zeros() as u8;
        ([base, index, NONE, NONE], shift, part)
    }

    /// `to = items + index * step`
    fn item_address(&mut self, to: Value, items: Value, index: Value, step: i64) {
        if step.count_ones() == 1 {
            return self.math(to, Math::Add, items, Side::Shifted(index, step.trailing_zeros() as i64));
        }
        let distance = self.new_int();
        self.times(distance, index, step);
        self.math(to, Math::Add, items, Side::Value(distance));
    }

    /// Some routines have a short answer for almost every case.
    fn routine(&mut self, which: Routine, args: List, to: Value) {
        let list = self.f.list(args);
        let args: Vec<Value> = list.iter().map(|&a| self.get(a)).collect();
        if self.word_routine(which, list, &args, to) {
            return;
        }
        match which {
            _ if which.grows() => {
                self.runtime(which, &args, to);
                if !self.tested[self.now.0 as usize] {
                    return self.leave_if_lowest(to);
                }
                // An exception doesn't need the wide version to find out what it is.
                let (failed, one, waits) = (self.new_int(), self.constant(Constant::Int(1)), self.new_int());
                self.load_context(failed, Size::Word, FAILED);
                let is_lowest = self.is_lowest(to);
                self.select(waits, is_lowest, failed, one);
                let leaves = self.is_zero(waits);
                self.leave_if(leaves);
            }
            Routine::RangeLength if self.int(list[2]).is_some_and(|step| step != 0) => {
                let step = self.int(list[2]).expect("just checked");
                let (low, high) = if step > 0 { (args[0], args[1]) } else { (args[1], args[0]) };
                let mut rounds = self.new_math(Math::Sub, high, Side::Value(low));
                if step.unsigned_abs() > 1 {
                    let last = self.new_math(Math::Sub, rounds, Side::Number(1));
                    let step = self.constant(Constant::Int(step.unsigned_abs() as i64));
                    let rest = self.new_math(Math::DivPlain, last, Side::Value(step));
                    rounds = self.new_math(Math::Add, rest, Side::Number(1));
                }
                let (any, zero) = (self.compare(Cond::Less, low, Side::Value(high)), self.constant(Constant::Int(0)));
                self.select(to, any, rounds, zero);
            }
            // Almost every text is ASCII, and then each character is a byte.
            Routine::TextCode => {
                let (size, length, byte) = (self.new_int(), self.new_int(), self.new_int());
                let part = layout::PARTS[Part::Length as usize] as i64;
                self.emit(Code::Load(Size::Half, 0), size, [args[0], NONE, NONE, NONE], layout::SIZE as i64);
                self.emit(Code::Load(Size::Word, 0), length, [args[0], NONE, NONE, NONE], part);
                let letters = self.new_math(Math::Add, args[0], Side::Value(args[1]));
                self.emit(Code::Load(Size::Byte, 0), byte, [letters, NONE, NONE, NONE], layout::BYTES as i64);
                let is_other = self.compare(Cond::NotEqual, size, Side::Value(length));
                self.rare(to, is_other, byte, which, &args);
            }
            Routine::Keep => {
                let code = Code::Keep { can_be_none: !self.is_some(list[0]), can_be_code: self.f.can_be_code(list[0]) };
                let work = self.new_int();
                self.emit(code, work, [args[0], NONE, NONE, NONE], 0);
            }
            Routine::New if self.make(list, &args, to) => self.leave_if_large(),
            Routine::Drop if self.lose(list[0], &args) => self.leave_if_large(),
            Routine::Drop => {
                self.out.needs_stack |= !self.is_cold;
                let skips_none = !self.is_some(list[0]);
                let stops = self.stops(which);
                let call = Call { skips_none, stops, ..self.new_call(Callee::Routine(which), &args, NONE) };
                self.emit_call(call);
                self.leave_if_large();
            }
            Routine::ForgetNote => self.store_context(Size::Word, FAILED, NONE),
            // Only LLVM has to be kept from leaving something out.
            Routine::KeepOpen => {}
            _ => {
                self.runtime(which, &args, to);
                self.leave_if_large();
            }
        }
    }

    /// Whether an object is known not to be `None`.
    fn is_some(&self, v: Val) -> bool {
        self.range(v).lo > 0
    }

    /// Small numbers rarely need a routine. Says whether this one is done.
    fn word_routine(&mut self, which: Routine, list: &[Val], args: &[Value], to: Value) -> bool {
        let (fast, large) = match which {
            Routine::WordAdd | Routine::WordSub | Routine::WordAnd | Routine::WordOr | Routine::WordXor => {
                let math = match which {
                    Routine::WordAdd => Math::Add,
                    Routine::WordSub => Math::Sub,
                    Routine::WordAnd => Math::And,
                    Routine::WordOr => Math::Or,
                    _ => Math::Xor,
                };
                let fast = self.new_math(math, args[0], Side::Value(args[1]));
                (fast, self.any_large(&[args[0], args[1], fast]))
            }
            Routine::WordMul => {
                let fast = self.new_math(Math::Mul, args[0], Side::Value(args[1]));
                let high = self.new_math(Math::MulHigh, args[0], Side::Value(args[1]));
                let large = self.any_large(&[args[0], args[1], fast]);
                let fits = self.compare(Cond::Equal, high, Side::Shifted(fast, -63));
                (fast, self.unless(fits, large))
            }
            Routine::WordShr if let Some(by) = self.int(list[1]).filter(|by| (0..64).contains(by)) => {
                let fast = self.new_math(Math::Sar, args[0], Side::Number(by));
                (fast, self.any_large(&args[..1]))
            }
            Routine::WordFloorDiv | Routine::WordMod if self.int(list[1]).is_none_or(|by| by != 0) => {
                let op = if which == Routine::WordMod { Binary::Mod } else { Binary::FloorDiv };
                let (mut large, fast) = (self.any_large(args), self.new_int());
                if let Some(by) = self.int(list[1]).filter(|by| *by > 0) {
                    self.divide_by(fast, op, args[0], by, false);
                } else {
                    // Neither 0 nor -1. Dividing the lowest small word by -1 gives a large one.
                    let more = self.new_math(Math::Add, args[1], Side::Number(1));
                    let usual = self.compare(Cond::Above, more, Side::Number(1));
                    large = self.unless(usual, large);
                    let (never, one, by) = (self.is_below_zero(large), self.constant(Constant::Int(1)), self.new_int());
                    self.select(by, never, one, args[1]);
                    self.divide(fast, op, args[0], by);
                }
                (fast, large)
            }
            // The difference of two small numbers always fits.
            Routine::WordCompare => {
                let fast = self.new_math(Math::Sub, args[0], Side::Value(args[1]));
                (fast, self.any_large(args))
            }
            Routine::WordToFloat => {
                let fast = self.new_float();
                self.change(fast, Change::IntToFloat, args[0]);
                (fast, self.any_large(args))
            }
            Routine::WordNew | Routine::WordInto | Routine::WordAnswer => (args[0], self.any_large(args)),
            Routine::WordGive => {
                let large = self.large();
                (args[0], self.any_large(&[args[0], large]))
            }
            Routine::WordLoad | Routine::WordStore | Routine::WordGet | Routine::WordSet => {
                (args[1], self.any_large(&args[1..]))
            }
            Routine::WordExtra | Routine::WordMore => (args[1], self.any_large(&args[1..])),
            Routine::WordKeep | Routine::WordDrop => (NONE, self.any_large(args)),
            _ => return false,
        };
        let asked = self.is_below_zero(large);
        self.rare(to, asked, fast, which, args);
        true
    }

    /// `value` if the test holds, and otherwise a number below zero.
    fn unless(&mut self, asked: Asked, value: Value) -> Value {
        let (minus, to) = (self.constant(Constant::Int(-1)), self.new_int());
        self.select(to, asked, value, minus);
        to
    }
}

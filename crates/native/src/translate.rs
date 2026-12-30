//! Translates the IR to Cranelift's. This is where each check gets its cheapest form.
//!
//! A check is one comparison and one jump that is never taken. The jump leads to an instruction
//! that stops the program, far away from the code that matters.

use crate::link::{BYTES, FUNCTIONS, TABLES, TEXTS, WHOLE};
use cranelift_codegen::cursor::{Cursor, FuncCursor};
use cranelift_codegen::ir::condcodes::{FloatCC, IntCC};
use cranelift_codegen::ir::immediates::Ieee64;
use cranelift_codegen::ir::types::{F64, I8, I64};
use cranelift_codegen::ir::{self, AbiParam, FuncRef, InstBuilder, MemFlagsData, SigRef, TrapCode, Value};
use cranelift_codegen::ir::{AliasRegionData, BlockArg, BlockCall, ExceptionTableData, ExceptionTableItem};
use cranelift_codegen::isa::TargetIsa;
use cranelift_codegen::packed_option::ReservedValue;
use typhon_ir::layout::MOST_TAKEN;
use typhon_ir::{Binary, Block, End, Exits, Failure, Function, List, Op, Order, RESULT, Range, Ranges, Routine, START};
use typhon_ir::{Numbers, Part, Signature, Slot, Target, Type, Unary, Val, WIDE, layout, place};
use typhon_runtime::{ENTER, EXTRA, FAILED, GLOBALS, HAND_OVER, LARGE, POINT, STACK_RESERVE, TAKEN, routine};

/// The routine that was called just before has noted what went wrong. This is the last trap code
/// that Cranelift leaves to its users.
pub const ROUTINE_FAILED: u8 = 250;

const _: () = assert!(Failure::ALL.len() < ROUTINE_FAILED as usize);

fn trap(failure: Failure) -> TrapCode {
    TrapCode::unwrap_user(failure as u8 + 1)
}

/// The failure that belongs to the code of a trap.
pub fn failure_of(code: u8) -> Failure {
    // The processor's own division stops with this trap.
    if code == TrapCode::INTEGER_DIVISION_BY_ZERO.as_raw().get() {
        return Failure::DivideByZero;
    }
    Failure::ALL[code as usize - 1]
}

#[derive(Clone, Copy)]
pub enum Version<'t> {
    Fast {
        ranges: &'t Ranges,
        exits: &'t Exits,
        /// See [`typhon_ir::Outlook`].
        fills: bool,
    },
    /// `from` has the original operation that each operation belongs to.
    Wide { from: &'t [Val] },
}

pub struct Translator<'t> {
    at: FuncCursor<'t>,
    isa: &'t dyn TargetIsa,
    f: &'t Function,
    version: Version<'t>,
    /// Where the function goes on in its wide version, and for which operation.
    exits: Vec<(ir::Block, Val)>,
    now: Val,
    signatures: &'t [Signature],
    /// Which operations are needed. The others are left out, parameters included.
    live: Vec<bool>,
    /// See [`Function::tested`].
    tested: Vec<bool>,
    values: Vec<Value>,
    blocks: Vec<ir::Block>,
    /// The functions that are called, and Cranelift's names for them.
    callees: Numbers,
    functions: Vec<FuncRef>,
    routines: Vec<(Routine, SigRef)>,
}

fn machine(ty: Type) -> ir::Type {
    match ty {
        Type::Int | Type::Word | Type::Ref(_) | Type::Address => I64,
        Type::Float => F64,
        _ => I8,
    }
}

fn int_order(order: Order) -> IntCC {
    use IntCC::*;
    [Equal, NotEqual, SignedLessThan, SignedLessThanOrEqual, SignedGreaterThan, SignedGreaterThanOrEqual]
        [order as usize]
}

fn float_order(order: Order) -> FloatCC {
    use FloatCC::*;
    [Equal, NotEqual, LessThan, LessThanOrEqual, GreaterThan, GreaterThanOrEqual][order as usize]
}

/// Ints up to here are exact as floats.
const EXACT: i64 = 1 << 53;

impl<'t> Translator<'t> {
    pub fn new(
        func: &'t mut ir::Function,
        isa: &'t dyn TargetIsa,
        f: &'t Function,
        version: Version<'t>,
        signatures: &'t [Signature],
    ) -> Self {
        let live = match version {
            Version::Fast { exits, .. } => exits.live.clone(),
            Version::Wide { .. } => typhon_ir::live(f),
        };
        Translator {
            at: FuncCursor::new(func),
            isa,
            f,
            version,
            exits: vec![],
            now: Val(0),
            signatures,
            tested: f.tested(&live),
            live,
            values: vec![Value::reserved_value(); f.ops.len()],
            blocks: vec![],
            callees: Numbers::default(),
            functions: vec![],
            routines: vec![],
        }
    }

    /// Translates everything, and returns the functions that are called.
    pub fn run(mut self, function: u32) -> Vec<u32> {
        let f = self.f;
        // Otherwise the first instruction sets the base, and one without a place turns off all
        // others.
        self.at.func.params.ensure_base_srcloc(ir::SourceLoc::new(0));
        self.at.func.signature = match self.version {
            Version::Fast { .. } => self.signature(&self.signatures[function as usize]),
            Version::Wide { .. } => self.wide_signature(self.f.returns),
        };
        self.blocks = f.blocks.iter().map(|_| self.at.func.dfg.make_block()).collect();
        let mut reached = vec![false; f.blocks.len()];
        reached[0] = true;
        for block in f.all_blocks() {
            // Every block that leads here comes first, except for jumps from inside of a loop.
            if !reached[block.0 as usize] {
                continue;
            }
            let here = self.blocks[block.0 as usize];
            self.at.insert_block(here);
            let is_rare = |v: Val| matches!(f.op(v), Op::Runtime(routine, _) if routine.notes_place());
            if block.0 > 0 && f.body(block).any(is_rare) {
                self.at.func.layout.set_cold(here);
            }
            for param in f.params(block) {
                if !self.is_live(param) && block.0 > 0 {
                    continue;
                }
                self.values[param.0 as usize] = self.at.func.dfg.append_block_param(here, machine(f.ty(param)));
            }
            if block.0 == 0 {
                self.touch_stack();
            }
            for v in f.body(block) {
                if !self.is_live(v) {
                    continue;
                }
                let origin = if let Version::Wide { from } = self.version { from[v.0 as usize] } else { v };
                self.at.set_srcloc(ir::SourceLoc::new(origin.0));
                self.values[v.0 as usize] = self.op(v);
            }
            self.at.set_srcloc(ir::SourceLoc::default());
            f.block(block).end.targets().for_each(|t| reached[t.block.0 as usize] = true);
            self.end(block);
        }
        self.leave();
        self.callees.all
    }

    /// A wide version takes the number of the point where it starts. The rest is in the context.
    fn wide_signature(&self, returns: Option<Type>) -> ir::Signature {
        self.signature(&Signature { params: vec![Type::Int], returns })
    }

    fn signature(&self, signature: &Signature) -> ir::Signature {
        let mut result = ir::Signature::new(self.isa.default_call_conv());
        result.params.extend(signature.params.iter().map(|&ty| AbiParam::new(machine(ty))));
        result.returns.extend(signature.returns.map(|ty| AbiParam::new(machine(ty))));
        result
    }

    /// Routines don't test whether the stack is used up. A function that calls them first makes
    /// sure that there is enough.
    fn touch_stack(&mut self) {
        if self.f.ops.iter().any(|op| matches!(op, Op::Runtime(..) | Op::Print(_))) {
            self.need_stack();
        }
    }

    fn need_stack(&mut self) {
        let stack = self.at.ins().get_stack_pointer(I64);
        let flags = MemFlagsData::new().with_trap_code(Some(TrapCode::STACK_OVERFLOW));
        self.at.ins().load(I8, flags, stack, -(STACK_RESERVE as i32));
    }

    /// If `test` holds, the result needs more than 64 bits, and the function goes on in its wide
    /// version.
    fn leave_if(&mut self, test: Value) {
        let (exit, next) = (self.at.func.dfg.make_block(), self.at.func.dfg.make_block());
        self.at.ins().brif(test, exit, &[], next, &[]);
        self.at.insert_block(next);
        self.exits.push((exit, self.now));
    }

    fn leave_if_order(&mut self, order: IntCC, a: Value, b: Value) {
        let test = self.at.ins().icmp(order, a, b);
        self.leave_if(test);
    }

    /// The function also goes on in its wide version if a routine has called a method that put
    /// large numbers into objects.
    fn leave_if_large(&mut self) {
        if self.can_leave(self.now) {
            let large = self.large();
            self.leave_if(large);
        }
    }

    /// The lowest number stands for a larger one that is in the context.
    fn leave_if_lowest(&mut self, value: Value) {
        // Subtracting one overflows only for the lowest number.
        let one = self.int(1);
        let (_, lowest) = self.at.ins().ssub_overflow(value, one);
        self.leave_if(lowest);
    }

    /// Writes the exits, after everything else.
    fn leave(&mut self) {
        let Version::Fast { exits, fills, .. } = self.version else { return };
        if self.exits.is_empty() {
            return;
        }
        let leave = self.at.func.dfg.make_block();
        for (block, v) in std::mem::take(&mut self.exits) {
            self.at.insert_block(block);
            self.at.func.layout.set_cold(block);
            let exit = exits.find(v).expect("every operation that can leave has an exit");
            let needs = exits.needs(exit);
            if needs.len() > MOST_TAKEN {
                self.at.ins().trap(trap(Failure::TooBig));
                continue;
            }
            let values: Vec<Value> = needs.iter().map(|&v| self.get(v)).collect();
            self.give(&values);
            if exit.after && matches!(self.f.op(v), Op::Runtime(..)) && self.f.ty(v) != Type::Nothing {
                // After a call, the runtime has stored the result already.
                let (context, result) = (self.at.ins().get_pinned_reg(I64), self.get(v));
                self.at.ins().store(MemFlagsData::trusted(), result, context, (TAKEN + 8 * RESULT as usize) as i32);
            }
            // As an argument of the block, thousands of points would keep the backend busy.
            let (context, point) = (self.at.ins().get_pinned_reg(I64), self.int(exit.point()));
            self.at.ins().store(MemFlagsData::trusted(), point, context, POINT as i32);
            self.at.ins().jump(leave, &[]);
        }
        self.at.insert_block(leave);
        self.at.func.layout.set_cold(leave);
        self.need_stack();
        // The return address in this function tells the runtime which wide version to use.
        let context = self.at.ins().get_pinned_reg(I64);
        let mut find = ir::Signature::new(self.isa.default_call_conv());
        find.params.push(AbiParam::new(I64));
        find.returns.push(AbiParam::new(I64));
        let find = self.at.func.import_signature(find);
        let enter = self.at.ins().load(I64, MemFlagsData::trusted(), context, ENTER as i32);
        let call = self.at.ins().call_indirect(find, enter, &[context]);
        let address = self.at.func.dfg.first_result(call);
        let point = self.at.ins().load(I64, MemFlagsData::trusted(), context, POINT as i32);
        let signature = self.wide_signature(self.f.returns);
        let signature = self.at.func.import_signature(signature);
        let call = self.at.ins().call_indirect(signature, address, &[point]);
        let mut results = self.at.func.dfg.inst_results(call).to_vec();
        if self.f.returns == Some(Type::Int) || fills {
            // A large result goes to another place in the caller. After any other result, the
            // caller goes on there too if objects have large numbers.
            let mut hand_over = ir::Signature::new(self.isa.default_call_conv());
            hand_over.params = vec![AbiParam::new(I64); 2];
            hand_over.returns.push(AbiParam::new(I64));
            let hand_over = self.at.func.import_signature(hand_over);
            let address = self.at.ins().load(I64, MemFlagsData::trusted(), context, HAND_OVER as i32);
            let result = match (results.first(), self.f.returns.map(machine)) {
                (Some(&result), Some(F64)) => self.at.ins().bitcast(I64, MemFlagsData::new(), result),
                (Some(&result), Some(I8)) => self.at.ins().uextend(I64, result),
                (Some(&result), _) => result,
                _ => self.int(0),
            };
            let call = self.at.ins().call_indirect(hand_over, address, &[context, result]);
            if self.f.returns == Some(Type::Int) {
                results = self.at.func.dfg.inst_results(call).to_vec();
            }
        }
        self.at.ins().return_(&results);
    }

    /// Puts values into the context, for a wide version.
    fn give(&mut self, values: &[Value]) {
        let context = self.at.ins().get_pinned_reg(I64);
        for (index, &value) in values.iter().enumerate() {
            self.at.ins().store(MemFlagsData::trusted(), value, context, (TAKEN + 8 * index) as i32);
        }
    }

    /// A number that isn't negative exactly if all of these are their own words.
    fn small(&mut self, words: &[Value]) -> Value {
        let offset = self.int(1 << 62);
        let moved: Vec<Value> = words.iter().map(|&word| self.at.ins().iadd(word, offset)).collect();
        moved.into_iter().reduce(|a, b| self.at.ins().bor(a, b)).expect("there is a word")
    }

    fn are_small(&mut self, words: &[Value]) -> Value {
        let (small, zero) = (self.small(words), self.int(0));
        self.at.ins().icmp(IntCC::SignedGreaterThanOrEqual, small, zero)
    }

    /// Calls a routine unless `test` holds.
    fn unless(&mut self, test: Value, routine: Routine, args: &[Value]) {
        let (slow, after) = (self.at.func.dfg.make_block(), self.at.func.dfg.make_block());
        self.at.ins().brif(test, after, &[], slow, &[]);
        self.at.insert_block(slow);
        self.runtime(routine, args);
        self.at.ins().jump(after, &[]);
        self.at.insert_block(after);
    }

    /// The result of `fast` if `test` holds, and otherwise that of `slow`. Unlike in
    /// [`Self::or_call`], `fast` only runs if the test holds.
    fn if_small(
        &mut self,
        test: Value,
        fast: impl FnOnce(&mut Self) -> Value,
        slow: impl FnOnce(&mut Self) -> Value,
        ty: ir::Type,
    ) -> Value {
        let [yes, no, after] = std::array::from_fn(|_| self.at.func.dfg.make_block());
        let result = self.at.func.dfg.append_block_param(after, ty);
        self.at.ins().brif(test, yes, &[], no, &[]);
        self.at.insert_block(yes);
        let value = fast(self);
        self.at.ins().jump(after, &[BlockArg::Value(value)]);
        self.at.insert_block(no);
        let value = slow(self);
        self.at.ins().jump(after, &[BlockArg::Value(value)]);
        self.at.insert_block(after);
        result
    }

    /// Operations on words that rarely need the routine. `None` if this one always does.
    fn word_routine(&mut self, which: Routine, list: List, args: &[Value]) -> Option<Value> {
        let is_known = |this: &Self, index: usize| {
            let v = this.f.list(list)[index];
            let Op::Unary(Unary::IntToWord, int) = this.f.op(v) else { return None };
            this.known(int)
        };
        let (fast, test) = match which {
            Routine::WordAdd | Routine::WordSub => {
                let result = match which {
                    Routine::WordAdd => self.at.ins().iadd(args[0], args[1]),
                    _ => self.at.ins().isub(args[0], args[1]),
                };
                (result, self.are_small(&[args[0], args[1], result]))
            }
            Routine::WordMul => {
                let (product, over) = self.at.ins().smul_overflow(args[0], args[1]);
                let small = self.are_small(&[args[0], args[1], product]);
                (product, self.at.ins().band_not(small, over))
            }
            Routine::WordAnd | Routine::WordOr | Routine::WordXor => {
                let result = match which {
                    Routine::WordAnd => self.at.ins().band(args[0], args[1]),
                    Routine::WordOr => self.at.ins().bor(args[0], args[1]),
                    _ => self.at.ins().bxor(args[0], args[1]),
                };
                (result, self.are_small(args))
            }
            Routine::WordShr if is_known(self, 1).is_some_and(|by| (0..64).contains(&by)) => {
                (self.at.ins().sshr(args[0], args[1]), self.are_small(&args[..1]))
            }
            Routine::WordFloorDiv | Routine::WordMod if is_known(self, 1).is_none_or(|by| by != 0) => {
                let small = self.are_small(args);
                // The divisor is neither 0 nor -1. Dividing the lowest small word by -1 gives a
                // large one.
                let more = self.at.ins().iadd_imm_u(args[1], 1);
                let usual = self.at.ins().icmp_imm_u(IntCC::UnsignedGreaterThan, more, 1);
                let test = self.at.ins().band(small, usual);
                let op = if which == Routine::WordMod { Binary::Mod } else { Binary::FloorDiv };
                let (x, y, by) = (args[0], args[1], is_known(self, 1).filter(|by| *by > 0));
                return Some(self.if_small(
                    test,
                    |this| match by {
                        Some(by) => this.divide_by(op, x, y, by),
                        None => this.divide(op, x, y),
                    },
                    |this| this.runtime(which, &[x, y]).expect("it has a result"),
                    I64,
                ));
            }
            // The difference of two small numbers always fits.
            Routine::WordCompare => (self.at.ins().isub(args[0], args[1]), self.are_small(args)),
            Routine::WordToFloat => (self.at.ins().fcvt_from_sint(F64, args[0]), self.are_small(args)),
            Routine::WordNew | Routine::WordInto | Routine::WordAnswer => (args[0], self.are_small(args)),
            Routine::WordGive => {
                let large = self.large();
                (args[0], self.are_small(&[args[0], large]))
            }
            Routine::WordLoad | Routine::WordStore | Routine::WordGet | Routine::WordSet => {
                (args[1], self.are_small(&args[1..]))
            }
            Routine::WordExtra | Routine::WordMore => (args[1], self.are_small(&args[1..])),
            Routine::WordKeep | Routine::WordDrop => {
                let test = self.are_small(args);
                self.unless(test, which, args);
                return Some(Value::reserved_value());
            }
            _ => return None,
        };
        Some(self.or_call(test, fast, which, args))
    }

    /// Isn't 0 while objects have large numbers, and then it is no small word either.
    fn large(&mut self) -> Value {
        let context = self.at.ins().get_pinned_reg(I64);
        self.at.ins().load(I64, MemFlagsData::trusted(), context, LARGE as i32)
    }

    /// Calls the fast version of a function if all ints are small, and otherwise the wide one. If
    /// `is_careful` is set, large numbers in objects also need the wide one.
    fn wide_call(&mut self, callee: u32, args: List, is_careful: bool) -> Value {
        let f = self.f;
        let values: Vec<Value> = f.list(args).iter().map(|&a| self.get(a)).collect();
        let words = f.list(args).iter().zip(&values).filter(|(a, _)| f.ty(**a) == Type::Word);
        let mut words: Vec<Value> = words.map(|(_, &value)| value).collect();
        if is_careful {
            words.push(self.large());
        }
        let small = self.are_small(&words);
        let signature = &self.signatures[callee as usize];
        let (fast, wide) = (self.signature(signature), self.wide_signature(signature.returns));
        let (fast, wide) = (self.function(callee, fast), self.function(callee | WIDE, wide));
        let call = |this: &mut Self, function: FuncRef, args: &[Value]| {
            let call = this.at.ins().call(function, args);
            this.at.func.dfg.inst_results(call).first().copied()
        };
        let slow = |this: &mut Self| {
            this.give(&values);
            let start = this.int(START);
            call(this, wide, &[start])
        };
        let Some(ty) = signature.returns.map(machine) else {
            let [yes, no, after] = std::array::from_fn(|_| self.at.func.dfg.make_block());
            self.at.ins().brif(small, yes, &[], no, &[]);
            self.at.insert_block(yes);
            call(self, fast, &values);
            self.at.ins().jump(after, &[]);
            self.at.insert_block(no);
            slow(self);
            self.at.ins().jump(after, &[]);
            self.at.insert_block(after);
            return Value::reserved_value();
        };
        let result = "it returns something";
        self.if_small(small, |this| call(this, fast, &values).expect(result), |this| slow(this).expect(result), ty)
    }

    fn is_live(&self, v: Val) -> bool {
        self.live[v.0 as usize]
    }

    fn get(&self, v: Val) -> Value {
        self.values[v.0 as usize]
    }

    fn range(&self, v: Val) -> Range {
        match self.version {
            Version::Fast { ranges, .. } => ranges.at(self.now, v),
            Version::Wide { .. } => Range::ALL,
        }
    }

    fn known(&self, v: Val) -> Option<i64> {
        match self.f.op(v) {
            Op::Int(value) => Some(value),
            _ => None,
        }
    }

    fn int(&mut self, value: i64) -> Value {
        self.at.ins().iconst(I64, value)
    }

    fn shl(&mut self, value: Value, by: u32) -> Value {
        let by = self.int(by as i64);
        self.at.ins().ishl(value, by)
    }

    /// An arithmetic shift, which fills with the sign: 63 places give 0 or -1.
    fn sar(&mut self, value: Value, by: u32) -> Value {
        let by = self.int(by as i64);
        self.at.ins().sshr(value, by)
    }

    /// `fast` if `test` holds, and otherwise the result of a routine.
    fn or_call(&mut self, test: Value, fast: Value, routine: Routine, args: &[Value]) -> Value {
        let ty = self.at.func.dfg.value_type(fast);
        let (slow, after) = (self.at.func.dfg.make_block(), self.at.func.dfg.make_block());
        let result = self.at.func.dfg.append_block_param(after, ty);
        self.at.ins().brif(test, after, &[BlockArg::Value(fast)], slow, &[]);
        self.at.insert_block(slow);
        self.at.func.layout.set_cold(slow);
        let value = self.runtime(routine, args).expect("the routine has a result");
        self.at.ins().jump(after, &[BlockArg::Value(value)]);
        self.at.insert_block(after);
        result
    }

    fn runtime(&mut self, which: Routine, args: &[Value]) -> Option<Value> {
        let signature = match self.routines.iter().find(|r| r.0 == which) {
            Some((_, signature)) => *signature,
            None => {
                let mut signature = ir::Signature::new(self.isa.default_call_conv());
                let params = which.params().iter().map(|&ty| AbiParam::new(machine(ty)));
                signature.params.extend([AbiParam::new(I64)].into_iter().chain(params));
                if which.returns() != Type::Nothing {
                    signature.returns.push(AbiParam::new(machine(which.returns())));
                }
                let signature = self.at.func.import_signature(signature);
                self.routines.push((which, signature));
                signature
            }
        };
        let context = self.at.ins().get_pinned_reg(I64);
        let fixed = MemFlagsData::trusted().with_readonly(true).with_can_move(true);
        let address = self.at.ins().load(I64, fixed, context, routine(which) as i32);
        let args: Vec<Value> = [context].into_iter().chain(args.iter().copied()).collect();
        let call = self.at.ins().call_indirect(signature, address, &args);
        if which.fails() && !self.tested[self.now.0 as usize] {
            let failed = self.failure();
            self.at.ins().trapnz(failed, TrapCode::unwrap_user(ROUTINE_FAILED));
        }
        self.at.func.dfg.inst_results(call).first().copied()
    }

    /// What the last routine or function has noted: 0 if it worked.
    fn failure(&mut self) -> Value {
        let context = self.at.ins().get_pinned_reg(I64);
        self.at.ins().load(I64, MemFlagsData::trusted(), context, FAILED as i32)
    }

    /// A function by its number, which can be that of a wide version.
    fn function(&mut self, callee: u32, signature: ir::Signature) -> FuncRef {
        let number = self.callees.number(callee);
        if number == self.functions.len() {
            let function = self.declare(FUNCTIONS, number as u32, signature);
            self.functions.push(function);
        }
        self.functions[number]
    }

    fn call(&mut self, callee: u32, args: List) -> Value {
        let signature = self.signature(&self.signatures[callee as usize]);
        let function = self.function(callee, signature);
        let args: Vec<Value> = self.f.list(args).iter().map(|&a| self.get(a)).collect();
        if self.can_leave(self.now) {
            return self.call_with_exit(function, &args);
        }
        let call = self.at.ins().call(function, &args);
        self.at.func.dfg.inst_results(call).first().copied().unwrap_or(Value::reserved_value())
    }

    /// Calls a function whose result can need more than 64 bits, or that can put such numbers into
    /// objects. In both cases it returns to the exit, so there is nothing to test here. See
    /// `hand_over` in the runtime.
    fn call_with_exit(&mut self, function: FuncRef, args: &[Value]) -> Value {
        let (exit, next) = (self.at.func.dfg.make_block(), self.at.func.dfg.make_block());
        let signature = self.at.func.dfg.ext_funcs[function].signature;
        let returns = self.at.func.dfg.signatures[signature].returns.first().map(|returns| returns.value_type);
        let result = returns.map(|ty| self.at.func.dfg.append_block_param(next, ty));
        let pool = &mut self.at.func.dfg.value_lists;
        let normal = BlockCall::new(next, result.map(|_| BlockArg::TryCallRet(0)), pool);
        let large = ExceptionTableItem::Default(BlockCall::new(exit, [], pool));
        let table = ExceptionTableData::new(signature, normal, [large]);
        let table = self.at.func.dfg.exception_tables.push(table);
        self.at.ins().try_call(function, args, table);
        self.at.insert_block(next);
        self.exits.push((exit, self.now));
        result.unwrap_or(Value::reserved_value())
    }

    /// A name for something that is close to this function in memory.
    fn declare(&mut self, space: u32, index: u32, signature: ir::Signature) -> FuncRef {
        let signature = self.at.func.import_signature(signature);
        let name = ir::UserExternalName::new(space, index);
        let name = ir::ExternalName::User(self.at.func.declare_imported_user_function(name));
        self.at.func.import_function(ir::ExtFuncData { name, signature, colocated: true, patchable: false })
    }

    fn end(&mut self, block: Block) {
        let args = |this: &Self, target: Target| {
            let args = this.f.list(target.args).iter().zip(this.f.params(target.block));
            args.filter(|(_, p)| this.is_live(*p)).map(|(&a, _)| BlockArg::Value(this.get(a))).collect::<Vec<_>>()
        };
        match self.f.block(block).end {
            End::Jump(to) => {
                let values = args(self, to);
                self.at.ins().jump(self.blocks[to.block.0 as usize], &values);
            }
            End::Branch(test, yes, no) => {
                let (first, second) = (args(self, yes), args(self, no));
                let (yes, no) = (self.blocks[yes.block.0 as usize], self.blocks[no.block.0 as usize]);
                let test = self.get(test);
                self.at.ins().brif(test, yes, &first, no, &second);
            }
            End::Return(value) => {
                let value = value.map(|v| self.get(v));
                self.at.ins().return_(value.as_slice());
            }
            End::Never | End::Open => {
                self.at.ins().trap(TrapCode::HEAP_OUT_OF_BOUNDS);
            }
        }
    }

    fn op(&mut self, v: Val) -> Value {
        self.now = v;
        let nothing = Value::reserved_value();
        let f = self.f;
        match f.op(v) {
            Op::Param | Op::Gone => nothing,
            Op::Int(value) => self.int(value),
            Op::Float(value) => self.at.ins().f64const(Ieee64::with_float(value)),
            Op::Bool(value) => self.at.ins().iconst(I8, value as i64),
            Op::Binary(op, a, b) if f.ty(a) == Type::Float => self.floats(op, a, b),
            Op::Binary(op, a, b) => self.ints(op, a, b),
            Op::Unary(op, a) => {
                let value = self.get(a);
                match op {
                    Unary::IntToFloat => self.at.ins().fcvt_from_sint(F64, value),
                    Unary::BoolToInt => self.at.ins().uextend(I64, value),
                    Unary::Not => {
                        let one = self.at.ins().iconst(I8, 1);
                        self.at.ins().bxor(value, one)
                    }
                    Unary::Negate => self.at.ins().fneg(value),
                    Unary::Absolute if f.ty(a) == Type::Float => self.at.ins().fabs(value),
                    Unary::Absolute => self.at.ins().iabs(value),
                    Unary::CheckedAbsolute => {
                        self.leave_if_lowest(value);
                        self.at.ins().iabs(value)
                    }
                    Unary::BitLength => {
                        let size = self.at.ins().iabs(value);
                        let zeros = self.at.ins().clz(size);
                        let all = self.at.ins().iconst(I64, 64);
                        self.at.ins().isub(all, zeros)
                    }
                    Unary::BitCount => {
                        let size = self.at.ins().iabs(value);
                        self.at.ins().popcnt(size)
                    }
                    Unary::CheckedTruncate => {
                        let size = self.at.ins().fabs(value);
                        let end = self.at.ins().f64const(9223372036854775808.0);
                        // This also holds for NaN.
                        let fits = self.at.ins().fcmp(FloatCC::LessThan, size, end);
                        let too_large = self.at.ins().icmp_imm_u(IntCC::Equal, fits, 0);
                        self.leave_if(too_large);
                        self.at.ins().fcvt_to_sint_sat(I64, value)
                    }
                    Unary::Truncate => self.at.ins().fcvt_to_sint_sat(I64, value),
                    Unary::Nearest => self.at.ins().nearest(value),
                    Unary::Floor => self.at.ins().floor(value),
                    Unary::Root => self.at.ins().sqrt(value),
                    Unary::IntToWord | Unary::WordToInt | Unary::Moved | Unary::Known => value,
                    Unary::IsSmall => self.are_small(&[value]),
                }
            }
            Op::Compare(order, a, b) => {
                let (x, y) = (self.get(a), self.get(b));
                match f.ty(a) {
                    Type::Float => self.at.ins().fcmp(float_order(order), x, y),
                    _ => self.at.ins().icmp(int_order(order), x, y),
                }
            }
            Op::CompareMixed(order, a, b) => self.compare_mixed(order, a, b),
            Op::Select(test, a, b) => {
                let (test, a, b) = (self.get(test), self.get(a), self.get(b));
                self.at.ins().select(test, a, b)
            }
            Op::Check(test, failure, _) => {
                let test = self.get(test);
                self.at.ins().trapz(test, trap(failure));
                nothing
            }
            Op::Load(global) => {
                let context = self.at.ins().get_pinned_reg(I64);
                let offset = (GLOBALS + 8 * global as usize) as i32;
                let value = self.at.ins().load(machine(f.ty(v)), MemFlagsData::trusted(), context, offset);
                if self.can_leave(v) {
                    self.leave_if_lowest(value);
                }
                value
            }
            Op::Store(global, a) => {
                if self.can_leave(v) {
                    self.leave_if_lowest(self.get(a));
                }
                let (context, value) = (self.at.ins().get_pinned_reg(I64), self.get(a));
                let offset = (GLOBALS + 8 * global as usize) as i32;
                self.at.ins().store(MemFlagsData::trusted(), value, context, offset);
                nothing
            }
            Op::Call(callee, args) => self.call(callee, args),
            Op::Wide(callee, args, is_careful) => self.wide_call(callee, args, is_careful),
            Op::Taken(index) => {
                let context = self.at.ins().get_pinned_reg(I64);
                let offset = (TAKEN + 8 * index as usize) as i32;
                self.at.ins().load(machine(f.ty(v)), MemFlagsData::trusted(), context, offset)
            }
            Op::Text(text) => self.text(TEXTS, text),
            Op::Table(table) => self.text(TABLES, table),
            Op::Whole(shape) => self.text(WHOLE, shape.0.into()),
            Op::Huge(text) => match self.version {
                Version::Fast { .. } => {
                    let always = self.at.ins().iconst(I8, 1);
                    self.leave_if(always);
                    self.int(0)
                }
                Version::Wide { .. } => {
                    let (address, size) = self.bytes(text);
                    self.runtime(Routine::WordParse, &[address, size]).expect("it has a result")
                }
            },
            Op::Runtime(routine, args) => self.routine(routine, args),
            Op::Null => self.int(0),
            Op::Get(object, offset) => {
                let (flags, object) = (self.memory(place::place(f, f.op(v))), self.get(object));
                self.at.ins().load(machine(f.ty(v)), flags, object, offset as i32)
            }
            Op::Set(object, offset, a) => {
                let flags = self.memory(place::place(f, f.op(v)));
                let (object, value) = (self.get(object), self.get(a));
                self.at.ins().store(flags, value, object, offset as i32);
                nothing
            }
            Op::Part(part, list) => {
                let (flags, list) = (self.memory(place::place(f, f.op(v))), self.get(list));
                self.at.ins().load(I64, flags, list, layout::PARTS[part as usize] as i32)
            }
            Op::SetLength(list, length) => {
                let flags = self.memory(place::place(f, f.op(v)));
                let (list, length) = (self.get(list), self.get(length));
                self.at.ins().store(flags, length, list, layout::PARTS[Part::Length as usize] as i32);
                nothing
            }
            Op::At(items, index, slot) => {
                let (flags, ty) = (self.memory(place::items(f.ty(v))), machine(f.ty(v)));
                let (address, offset) = self.item(items, index, ty, slot);
                match slot {
                    Slot::BYTE => self.at.ins().uload8(I64, flags, address, offset),
                    _ => self.at.ins().load(ty, flags, address, offset),
                }
            }
            Op::Put(items, index, a, slot) => {
                let (flags, ty) = (self.memory(place::items(f.ty(a))), machine(f.ty(a)));
                let (address, offset) = self.item(items, index, ty, slot);
                let value = self.get(a);
                match slot {
                    Slot::BYTE => self.at.ins().istore8(flags, value, address, offset),
                    _ => self.at.ins().store(flags, value, address, offset),
                };
                nothing
            }
            Op::Give(part, a) => {
                let (context, value) = (self.at.ins().get_pinned_reg(I64), self.get(a));
                self.at.ins().store(MemFlagsData::trusted(), value, context, (EXTRA + 8 * part as usize) as i32);
                nothing
            }
            Op::Extra(part) => {
                let context = self.at.ins().get_pinned_reg(I64);
                let offset = (EXTRA + 8 * part as usize) as i32;
                self.at.ins().load(machine(f.ty(v)), MemFlagsData::trusted(), context, offset)
            }
            Op::Failed(_) => {
                let failed = self.failure();
                self.at.ins().icmp_imm_u(IntCC::NotEqual, failed, 0)
            }
            Op::Group(_) | Op::Field(..) => unreachable!("`split` takes these apart"),
            Op::Within(index, length) => {
                let (index, length) = (self.get(index), self.get(length));
                self.at.ins().icmp(IntCC::UnsignedLessThan, index, length)
            }
            Op::Print(text) => {
                let (address, size) = self.bytes(text);
                self.runtime(Routine::PrintText, &[address, size]);
                nothing
            }
        }
    }

    /// How to read or write a place, see [`place::place`].
    fn memory(&mut self, place: u32) -> MemFlagsData {
        let region = AliasRegionData { user_id: place, description: "".into() };
        let region = self.at.func.dfg.alias_regions.insert(region);
        MemFlagsData::trusted().with_alias_region(Some(region))
    }

    /// The place of a part of an item: an address and an offset.
    fn item(&mut self, items: Val, index: Val, ty: ir::Type, slot: Slot) -> (Value, i32) {
        let size = match slot {
            Slot::BYTE => 1,
            Slot::WHOLE => ty.bytes() as i64,
            _ => 8 * slot.width as i64,
        };
        let (items, part) = (self.get(items), 8 * slot.at as i64);
        let known = self.known(index).and_then(|i| i.checked_mul(size)?.checked_add(part)?.try_into().ok());
        if let Some(offset) = known {
            return (items, offset);
        }
        let index = self.get(index);
        let offset = match size.count_ones() == 1 {
            true if size == 1 => index,
            true => self.shl(index, size.trailing_zeros()),
            false => {
                let size = self.int(size);
                self.at.ins().imul(index, size)
            }
        };
        (self.at.ins().iadd(items, offset), part as i32)
    }

    /// The address of a text. The linker puts it right after the function.
    fn text(&mut self, space: u32, text: u32) -> Value {
        let place = self.declare(space, text, ir::Signature::new(self.isa.default_call_conv()));
        self.at.ins().func_addr(I64, place)
    }

    /// The address of a text's characters, and their size.
    fn bytes(&mut self, text: u32) -> (Value, Value) {
        (self.text(BYTES, text), self.int(self.f.texts[text as usize].len() as i64))
    }

    fn can_leave(&self, v: Val) -> bool {
        matches!(self.version, Version::Fast { exits, .. } if exits.find(v).is_some())
    }

    /// Calls a routine. Some have a short answer for almost every case, which is computed here.
    fn routine(&mut self, which: Routine, args_list: List) -> Value {
        let list = self.f.list(args_list);
        let args: Vec<Value> = list.iter().map(|&a| self.get(a)).collect();
        if let Some(value) = self.word_routine(which, args_list, &args) {
            return value;
        }
        match which {
            _ if which.grows() => {
                let result = self.runtime(which, &args).expect("it has a result");
                if self.tested[self.now.0 as usize] {
                    // If an exception is pending, the wide version isn't needed.
                    let (failed, lowest) = (self.failure(), self.int(i64::MIN));
                    let is_lowest = self.at.ins().icmp(IntCC::Equal, result, lowest);
                    let works = self.at.ins().icmp_imm_u(IntCC::Equal, failed, 0);
                    let leaves = self.at.ins().band(is_lowest, works);
                    self.leave_if(leaves);
                } else {
                    self.leave_if_lowest(result);
                }
                result
            }
            Routine::RangeLength if self.known(list[2]).is_some_and(|step| step != 0) => {
                let step = self.known(list[2]).expect("just checked");
                let (low, high) = if step > 0 { (args[0], args[1]) } else { (args[1], args[0]) };
                let distance = self.at.ins().isub(high, low);
                let (one, zero) = (self.int(1), self.int(0));
                let last = self.at.ins().isub(distance, one);
                let size = self.int(step.unsigned_abs() as i64);
                let rounds = self.at.ins().udiv(last, size);
                let rounds = self.at.ins().iadd(rounds, one);
                let any = self.at.ins().icmp(IntCC::SignedLessThan, low, high);
                self.at.ins().select(any, rounds, zero)
            }
            // Almost every text is ASCII, and then each character is a byte.
            Routine::TextCode => {
                let (flags, part) = (self.memory(place::LETTERS), Part::Length as usize);
                let length_flags = self.memory(part as u32);
                let sizes = self.memory(place::SIZES);
                let size = self.at.ins().uload32(sizes, args[0], layout::SIZE as i32);
                let length = self.at.ins().load(I64, length_flags, args[0], layout::PARTS[part] as i32);
                let is_ascii = self.at.ins().icmp(IntCC::Equal, size, length);
                let [fast, slow, after] = [0; 3].map(|_| self.at.func.dfg.make_block());
                let result = self.at.func.dfg.append_block_param(after, I64);
                self.at.ins().brif(is_ascii, fast, &[], slow, &[]);
                self.at.insert_block(slow);
                self.at.func.layout.set_cold(slow);
                let found = self.runtime(which, &args).expect("the routine has a result");
                self.at.ins().jump(after, &[BlockArg::Value(found)]);
                self.at.insert_block(fast);
                let at = self.at.ins().iadd(args[0], args[1]);
                let byte = self.at.ins().uload8(I64, flags, at, layout::BYTES as i32);
                self.at.ins().jump(after, &[BlockArg::Value(byte)]);
                self.at.insert_block(after);
                result
            }
            Routine::Keep => {
                let after = self.unless_none(args[0]);
                let flags = self.memory(place::HEADER);
                let header = self.at.ins().load(I64, flags, args[0], 0);
                if self.f.can_be_code(list[0]) {
                    let counts = self.at.func.dfg.make_block();
                    let is_forever = self.at.ins().band_imm_u(header, layout::FOREVER as i64);
                    self.at.ins().brif(is_forever, after, &[], counts, &[]);
                    self.at.insert_block(counts);
                }
                let one = self.int(1);
                let more = self.at.ins().iadd(header, one);
                self.at.ins().store(flags, more, args[0], 0);
                self.at.ins().jump(after, &[]);
                self.at.insert_block(after);
                Value::reserved_value()
            }
            Routine::KeepOpen => Value::reserved_value(),
            Routine::Drop => {
                let after = self.unless_none(args[0]);
                self.runtime(which, &args);
                self.at.ins().jump(after, &[]);
                self.at.insert_block(after);
                Value::reserved_value()
            }
            _ => {
                let result = self.runtime(which, &args).unwrap_or(Value::reserved_value());
                self.leave_if_large();
                result
            }
        }
    }

    /// Runs the code after it only if there is an object. Returns the block where both ways meet.
    fn unless_none(&mut self, object: Value) -> ir::Block {
        let (some, after) = (self.at.func.dfg.make_block(), self.at.func.dfg.make_block());
        self.at.ins().brif(object, some, &[], after, &[]);
        self.at.insert_block(some);
        after
    }

    /// Whether every value of this int is exact as a float.
    fn is_exact(&self, v: Val) -> bool {
        self.range(v).within(Range::new(-EXACT, EXACT))
    }

    /// A test for the values that aren't known to be exact as floats.
    fn test_exact(&mut self, values: &[Val]) -> Option<Value> {
        let mut all: Option<Value> = None;
        for &v in values {
            if self.is_exact(v) {
                continue;
            }
            let (value, offset, size) = (self.get(v), self.int(EXACT), self.int(2 * EXACT));
            let moved = self.at.ins().iadd(value, offset);
            let test = self.at.ins().icmp(IntCC::UnsignedLessThanOrEqual, moved, size);
            all = Some(match all {
                Some(all) => self.at.ins().band(all, test),
                None => test,
            });
        }
        all
    }

    fn compare_mixed(&mut self, order: Order, a: Val, b: Val) -> Value {
        let (x, y) = (self.get(a), self.get(b));
        let float = self.at.ins().fcvt_from_sint(F64, x);
        let fast = self.at.ins().fcmp(float_order(order), float, y);
        let Some(exact) = self.test_exact(&[a]) else { return fast };
        let (slow, after) = (self.at.func.dfg.make_block(), self.at.func.dfg.make_block());
        let result = self.at.func.dfg.append_block_param(after, I8);
        self.at.ins().brif(exact, after, &[BlockArg::Value(fast)], slow, &[]);
        self.at.insert_block(slow);
        self.at.func.layout.set_cold(slow);
        let found = self.runtime(Routine::CompareMixed, &[x, y]).expect("the routine has a result");
        let zero = self.int(0);
        let mut holds = self.at.ins().icmp(int_order(order), found, zero);
        if matches!(order, Order::Gt | Order::Ge) {
            // 2 means that the float is NaN, and then only `!=` holds.
            let two = self.int(2);
            let number = self.at.ins().icmp(IntCC::NotEqual, found, two);
            holds = self.at.ins().band(holds, number);
        }
        self.at.ins().jump(after, &[BlockArg::Value(holds)]);
        self.at.insert_block(after);
        result
    }

    fn floats(&mut self, op: Binary, a: Val, b: Val) -> Value {
        let (x, y) = (self.get(a), self.get(b));
        match op {
            Binary::Add => self.at.ins().fadd(x, y),
            Binary::Sub => self.at.ins().fsub(x, y),
            Binary::Mul => self.at.ins().fmul(x, y),
            _ => {
                // Dividing by a power of two is the same as multiplying by its inverse.
                if let Op::Float(value) = self.f.op(b)
                    && value.to_bits() << 12 == 0
                    && value.recip().is_normal()
                {
                    let inverse = self.at.ins().f64const(value.recip());
                    return self.at.ins().fmul(x, inverse);
                }
                self.at.ins().fdiv(x, y)
            }
        }
    }

    fn ints(&mut self, op: Binary, a: Val, b: Val) -> Value {
        let (x, y) = (self.get(a), self.get(b));
        match op {
            Binary::Add => self.at.ins().iadd(x, y),
            Binary::Sub => self.at.ins().isub(x, y),
            Binary::Mul => match (self.known(a), self.known(b)) {
                (_, Some(times)) => self.times(x, y, times),
                (Some(times), _) => self.times(y, x, times),
                _ => self.at.ins().imul(x, y),
            },
            Binary::And => self.at.ins().band(x, y),
            Binary::Or => self.at.ins().bor(x, y),
            Binary::Xor => self.at.ins().bxor(x, y),
            Binary::Shl => self.at.ins().ishl(x, y),
            Binary::Shr => self.at.ins().sshr(x, y),
            Binary::CheckedAdd => self.checked_add(a, b),
            Binary::CheckedSub => self.checked_sub(a, b),
            Binary::CheckedMul => match (self.known(a), self.known(b)) {
                (_, Some(times)) => self.checked_times(a, y, times),
                (Some(times), _) => self.checked_times(b, x, times),
                _ => self.checked_mul(x, y),
            },
            Binary::CheckedShl => self.checked_shl(a, b),
            Binary::CheckedShr => {
                // Shifting by more than 63 places gives the same result as 63.
                let most = self.int(63);
                if self.range(b).lo < 0 {
                    let zero = self.int(0);
                    let wrong = self.at.ins().icmp(IntCC::SignedLessThan, y, zero);
                    self.at.ins().trapnz(wrong, trap(Failure::NegativeShift));
                }
                let places = self.at.ins().umin(y, most);
                self.at.ins().sshr(x, places)
            }
            Binary::Div => self.divide_natural(x, y, self.known(b)),
            Binary::Rem => {
                let by = self.known(b);
                let quotient = self.divide_natural(x, y, by);
                self.rest(x, quotient, y, by)
            }
            Binary::CheckedFloorDiv | Binary::FloorDiv | Binary::Mod => {
                if op == Binary::CheckedFloorDiv {
                    // Only the lowest number can have a quotient that is too large.
                    self.leave_if_lowest(x);
                }
                match self.known(b).filter(|by| *by > 0) {
                    Some(by) => self.divide_by(op, x, y, by),
                    None => self.divide(op, x, y),
                }
            }
            Binary::Quotient => {
                let x = self.at.ins().fcvt_from_sint(F64, x);
                let y = self.at.ins().fcvt_from_sint(F64, y);
                self.at.ins().fdiv(x, y)
            }
            Binary::Ratio => {
                let top = self.at.ins().fcvt_from_sint(F64, x);
                let bottom = self.at.ins().fcvt_from_sint(F64, y);
                let fast = self.at.ins().fdiv(top, bottom);
                match self.test_exact(&[a, b]) {
                    Some(exact) => self.or_call(exact, fast, Routine::Ratio, &[x, y]),
                    None => fast,
                }
            }
        }
    }

    /// If one side is known not to be negative, the sum must not be below the other.
    fn checked_add(&mut self, a: Val, b: Val) -> Value {
        let (x, y) = (self.get(a), self.get(b));
        for (one, other) in [(b, x), (a, y)] {
            let range = self.range(one);
            if range.lo >= 0 || range.hi <= 0 {
                let sum = self.at.ins().iadd(x, y);
                let wrong = if range.lo >= 0 { IntCC::SignedLessThan } else { IntCC::SignedGreaterThan };
                self.leave_if_order(wrong, sum, other);
                return sum;
            }
        }
        let (sum, wrong) = self.at.ins().sadd_overflow(x, y);
        self.leave_if(wrong);
        sum
    }

    fn checked_sub(&mut self, a: Val, b: Val) -> Value {
        let (x, y) = (self.get(a), self.get(b));
        let range = self.range(b);
        if range.lo >= 0 || range.hi <= 0 {
            let difference = self.at.ins().isub(x, y);
            let wrong = if range.lo >= 0 { IntCC::SignedGreaterThan } else { IntCC::SignedLessThan };
            self.leave_if_order(wrong, difference, x);
            return difference;
        }
        if self.known(a) == Some(0) {
            // Only the lowest number has no opposite.
            self.leave_if_lowest(y);
            return self.at.ins().ineg(y);
        }
        let (difference, wrong) = self.at.ins().ssub_overflow(x, y);
        self.leave_if(wrong);
        difference
    }

    fn checked_mul(&mut self, x: Value, y: Value) -> Value {
        let (product, wrong) = self.at.ins().smul_overflow(x, y);
        self.leave_if(wrong);
        product
    }

    /// `x * times`, as a shift and an addition where that is enough. A multiplication takes three
    /// cycles, and the rest of the program often waits for the result.
    fn times(&mut self, x: Value, constant: Value, times: i64) -> Value {
        match shifts(times) {
            Some((by, 0)) => self.shl(x, by),
            Some((by, extra)) => {
                let shifted = self.shl(x, by);
                if extra > 0 { self.at.ins().iadd(x, shifted) } else { self.at.ins().isub(shifted, x) }
            }
            None => self.at.ins().imul(x, constant),
        }
    }

    fn checked_times(&mut self, a: Val, constant: Value, times: i64) -> Value {
        let x = self.get(a);
        let Some((by, extra)) = shifts(times) else { return self.checked_mul(x, constant) };
        let product = self.times(x, constant, times);
        if extra == 0 {
            // Shifting back must give the same number.
            let back = self.sar(product, by);
            self.leave_if_order(IntCC::NotEqual, x, back);
        } else if times == 3 && self.range(a).lo >= 0 {
            // From 0 to 2**63, three times a number wraps around to less than itself.
            self.leave_if_order(IntCC::SignedLessThan, product, x);
        } else {
            // The high half must be nothing but copies of the sign. No other instruction waits for
            // it.
            let high = self.at.ins().smulhi(x, constant);
            let sign = self.sar(product, 63);
            self.leave_if_order(IntCC::NotEqual, high, sign);
        }
        product
    }

    fn checked_shl(&mut self, a: Val, b: Val) -> Value {
        let (x, y) = (self.get(a), self.get(b));
        let shifted = self.at.ins().ishl(x, y);
        let back = self.at.ins().sshr(shifted, y);
        let mut wrong = self.at.ins().icmp(IntCC::NotEqual, x, back);
        if !self.range(b).within(Range::new(0, 63)) {
            // The wide version also handles a negative distance.
            let size = self.int(64);
            let far = self.at.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, y, size);
            wrong = self.at.ins().bor(wrong, far);
        }
        self.leave_if(wrong);
        shifted
    }

    /// Divides by a positive constant.
    fn divide_by(&mut self, op: Binary, x: Value, y: Value, by: i64) -> Value {
        // Flipping all bits of a negative number gives one that isn't negative. Flipping the
        // quotient again gives exactly the one that is rounded down.
        let sign = self.sar(x, 63);
        let natural = self.at.ins().bxor(x, sign);
        let quotient = self.divide_natural(natural, y, Some(by));
        let quotient = self.at.ins().bxor(quotient, sign);
        if op == Binary::Mod { self.rest(x, quotient, y, Some(by)) } else { quotient }
    }

    /// Python rounds down, and the processor rounds toward zero.
    fn divide(&mut self, op: Binary, x: Value, y: Value) -> Value {
        let zero = self.int(0);
        if op == Binary::Mod {
            let rest = self.at.ins().srem(x, y);
            let some = self.at.ins().icmp(IntCC::NotEqual, rest, zero);
            let signs = self.at.ins().bxor(rest, y);
            let differ = self.at.ins().icmp(IntCC::SignedLessThan, signs, zero);
            let adjust = self.at.ins().band(some, differ);
            let adjusted = self.at.ins().iadd(rest, y);
            return self.at.ins().select(adjust, adjusted, rest);
        }
        let quotient = self.at.ins().sdiv(x, y);
        let product = self.at.ins().imul(quotient, y);
        let rest = self.at.ins().isub(x, product);
        let some = self.at.ins().icmp(IntCC::NotEqual, rest, zero);
        let signs = self.at.ins().bxor(rest, y);
        let differ = self.at.ins().icmp(IntCC::SignedLessThan, signs, zero);
        let adjust = self.at.ins().band(some, differ);
        let adjust = self.at.ins().uextend(I64, adjust);
        self.at.ins().isub(quotient, adjust)
    }

    /// `x / y` for an `x` that isn't negative and a positive `y`, which is a constant if it is
    /// `known`.
    fn divide_natural(&mut self, x: Value, y: Value, known: Option<i64>) -> Value {
        let Some(size) = known else { return self.at.ins().udiv(x, y) };
        let size = size as u64;
        if size.is_power_of_two() {
            let by = self.int(size.trailing_zeros() as i64);
            return self.at.ins().ushr(x, by);
        }
        // Multiplying by the inverse, rounded up to 64 bits, is exact for all 63 bits of `x`
        // (Granlund and Montgomery, 1994).
        let by = size.ilog2();
        let inverse = ((1u128 << (64 + by)) / size as u128 + 1) as u64;
        let inverse = self.int(inverse as i64);
        let high = self.at.ins().umulhi(x, inverse);
        let by = self.int(by as i64);
        self.at.ins().ushr(high, by)
    }

    fn rest(&mut self, x: Value, quotient: Value, y: Value, known: Option<i64>) -> Value {
        let product = match known {
            Some(size) => self.times(quotient, y, size),
            None => self.at.ins().imul(quotient, y),
        };
        self.at.ins().isub(x, product)
    }
}

/// `times` as a power of two, plus 1, 0 or -1.
fn shifts(times: i64) -> Option<(u32, i32)> {
    let power = |n: i64| (n > 1 && n.count_ones() == 1).then(|| n.trailing_zeros());
    let near = [(times, 0), (times.checked_sub(1)?, 1), (times.checked_add(1)?, -1)];
    near.into_iter().find_map(|(n, extra)| Some((power(n)?, extra)))
}

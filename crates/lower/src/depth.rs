//! Counting calls, for programs that handle a `RecursionError`.
//!
//! Two variables at the end of those of the module say how deep the running function is and how deep
//! the program may get. A call sets the first one for the function that it calls and puts it back
//! when that is over. Code that was put in place of a call only adds to the number when it calls
//! something itself. The error belongs to the function that wants to call another one, as in
//! Python.

use crate::build::Builder;
use crate::{GENERATOR, HOOK, LAMBDA, Program};
use typhon_ir::*;

/// What Python starts with.
const LIMIT: i64 = 1000;
/// How deep the code of the module is.
const MODULE: i64 = 1;

/// The numbers of the two variables.
#[derive(Clone, Copy)]
pub struct Limits {
    depth: u32,
    limit: u32,
    /// Whether anybody could see that there are too many calls.
    counts: bool,
}

impl Program<'_, '_> {
    /// Makes room for the two variables if somebody needs them.
    pub(crate) fn add_limits(&mut self) {
        let tree = self.tree;
        let is_asked = |f: &typhon_syntax::Function| f.remarks.is_native && tree.name(f.name) == "RecursionLimit";
        let counts = self.checked.counts_calls && self.errors.catches;
        if !counts && !tree.functions[..tree.prelude.functions as usize].iter().any(is_asked) {
            return;
        }
        let depth = self.whole.globals.len() as u32;
        self.limits = Some(Limits { depth, limit: depth + 1, counts });
        self.whole.globals.extend([Type::Int; 2]);
        let first = self.globals.len() as u32;
        self.whole.first.extend([first, first + 1]);
        self.globals.extend([Type::Int; 2]);
    }

    /// The variables, if a call of this function counts. The library works in another way than that
    /// of Python, so nobody counts what it does.
    pub(crate) fn limits_of(&self, function: u32) -> Option<Limits> {
        let is_written = || matches!(function, GENERATOR | LAMBDA) || self.shown(self.written(function)) != HOOK;
        self.limits.filter(|limits| limits.counts && is_written())
    }
}

impl Builder<'_, '_, '_> {
    /// Sets the two variables before the module does anything else.
    pub fn start_to_count(&mut self) {
        let Some(limits) = self.program.limits else { return };
        for (variable, value) in [(limits.depth, MODULE), (limits.limit, LIMIT)] {
            let value = self.int(value);
            self.add(Op::Store(variable, value), Type::Nothing);
        }
    }

    /// Makes sure that there may be one more call, and counts it for an operation that calls a
    /// function. Returns what [`Builder::end_call`] needs after that.
    pub fn count_call(&mut self, op: Op) -> Option<(Limits, Val)> {
        let limits = self.program.limits?;
        let counts = match op {
            Op::Call(callee, _) => self.program.limits_of(callee).is_some(),
            Op::Runtime(routine, _) if limits.counts && self.f.asks && routine.asks() => false,
            _ => return None,
        };
        if !counts && self.calls_inside() == 0 {
            return None;
        }
        let (depth, own) = self.own_depth(limits);
        let mut next = own;
        if counts {
            self.check_depth(limits, own);
            let one = self.int(1);
            next = self.add(Op::Binary(Binary::Add, own, one), Type::Int);
        }
        self.add(Op::Store(limits.depth, next), Type::Nothing);
        Some((limits, depth))
    }

    /// Goes back to where the program was before a call.
    pub fn end_call(&mut self, counted: Option<(Limits, Val)>) {
        if let Some((limits, depth)) = counted {
            self.add(Op::Store(limits.depth, depth), Type::Nothing);
        }
    }

    /// Makes sure that there may be one more call, where the code of a function comes instead of it.
    pub fn check_call_of(&mut self, function: u32) {
        if self.reachable
            && let Some(limits) = self.program.limits_of(function)
        {
            let own = self.own_depth(limits).1;
            self.check_depth(limits, own);
        }
    }

    fn check_depth(&mut self, limits: Limits, own: Val) {
        let limit = self.add(Op::Load(limits.limit), Type::Int);
        let is_fine = self.add(Op::Compare(Order::Lt, own, limit), Type::Bool);
        self.check(is_fine, Failure::TooDeep);
    }

    /// How deep the running function is, and the same for the code that was put here.
    fn own_depth(&mut self, limits: Limits) -> (Val, Val) {
        let depth = self.add(Op::Load(limits.depth), Type::Int);
        let inside = self.calls_inside();
        if inside == 0 {
            return (depth, depth);
        }
        let inside = self.int(inside);
        (depth, self.add(Op::Binary(Binary::Add, depth, inside), Type::Int))
    }

    /// How many calls of the program have their code around this point, instead of being calls.
    fn calls_inside(&self) -> i64 {
        let frame = |at: u32| &self.f.frames[at as usize];
        let around = std::iter::successors(Some(self.place.frame), |&at| frame(at).called.map(|place| place.frame));
        around.filter(|&at| frame(at).called.is_some() && frame(at).function != HOOK).count() as i64
    }

    /// `RecursionLimit` of the library.
    pub fn recursion_limit(&mut self) -> Val {
        self.add(Op::Load(self.program.limits.expect("this asks for it").limit), Type::Int)
    }

    /// Without the variables, nobody could see the new limit.
    pub fn set_recursion_limit(&mut self, limit: Val) {
        if let Some(limits) = self.program.limits {
            self.add(Op::Store(limits.limit, limit), Type::Nothing);
        }
    }

    /// How deep the program is, or as deep as the module if nobody counts.
    pub fn recursion_depth(&mut self) -> Val {
        match self.program.limits.filter(|limits| limits.counts) {
            Some(limits) => self.add(Op::Load(limits.depth), Type::Int),
            None => self.int(MODULE),
        }
    }
}

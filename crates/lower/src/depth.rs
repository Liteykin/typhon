//! Counting calls, for programs that handle a `RecursionError` or set a limit in a function.
//!
//! Two variables at the end of those of the module say how deep the running function is and how deep
//! the program may get. A call sets the first one for the function that it calls and puts it back
//! when that is over. Code that was put in place of a call only adds to the number when it calls
//! something itself. The error belongs to the function that wants to call another one, as in
//! Python.

use crate::build::Builder;
use crate::{GENERATOR, HOOK, LAMBDA, Program};
use typhon_check::{Depth, Use};
use typhon_ir::*;
use typhon_syntax::{BinaryOp, Expr, ExprId, Function};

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
        let is_asked = |f: &Function| f.remarks.is_native && tree.name(f.name) == "RecursionLimit";
        let counts = self.errors.catches && (self.checked.counts_calls || self.counts_for_limit());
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

    /// Whether nothing else can say how deep the program is where it sets a limit. Python never gets
    /// deeper than the last limit was, so one that is only raised can't be too low.
    pub(crate) fn counts_for_limit(&self) -> bool {
        let tree = self.tree;
        let is_it = |callee| {
            let Use::Function(function) = self.checked.scope.get(callee) else { return false };
            function < tree.prelude.functions && self.name(function) == "setrecursionlimit"
        };
        let limits = tree.exprs.iter().filter_map(|expr| match *expr {
            Expr::Call { callee, args } if is_it(callee) => Some(tree.args[args.range()].first()?.value),
            _ => None,
        });
        let mut limits = limits.map(|limit| self.written_limit(limit));
        let first = limits.next().flatten();
        let is_raised = first.is_some_and(|limit| limit >= LIMIT) && limits.all(|limit| limit == first);
        self.checked.depth == Depth::Counted && !is_raised
    }

    /// A limit that is written as a number or as a power like `10**6`.
    fn written_limit(&self, id: ExprId) -> Option<i64> {
        let Expr::Binary(BinaryOp::Pow, left, right) = self.tree[id] else { return self.tree.literal_int(id) };
        let [base, power] = [left, right].map(|side| self.tree.literal_int(side));
        base?.checked_pow(u32::try_from(power?).ok()?)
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
            let mut own = self.own_depth(limits).1;
            self.check_depth(limits, own);
            for _ in 1..self.calls_for(function) {
                let one = self.int(1);
                own = self.add(Op::Binary(Binary::Add, own, one), Type::Int);
                self.check_depth(limits, own);
            }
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
        let is_call = |&at: &u32| frame(at).called.is_some() && frame(at).function != HOOK;
        around.filter(is_call).map(|at| self.calls_for(frame(at).function)).sum()
    }

    /// How many calls Python needs to run a function. A `with` calls the methods of the object that
    /// `@contextmanager` makes, and those go on with the generator.
    fn calls_for(&self, function: u32) -> i64 {
        let code = self.program.tree.functions.get(function as usize);
        if code.is_some_and(|code| code.remarks.is_manager) { 2 } else { 1 }
    }

    /// `RecursionLimit` of the library.
    pub fn recursion_limit(&mut self) -> Val {
        self.add(Op::Load(self.program.limits.expect("this asks for it").limit), Type::Int)
    }

    pub fn set_recursion_limit(&mut self, limit: Val) {
        let variable = self.program.limits.expect("this asks for it too").limit;
        self.add(Op::Store(variable, limit), Type::Nothing);
    }

    /// How deep the program is, or 0 if nobody knows.
    pub fn recursion_depth(&mut self) -> Val {
        let limits = self.program.limits.filter(|limits| limits.counts);
        match (self.program.checked.depth, limits) {
            (Depth::Module, _) => self.int(MODULE),
            (Depth::Counted, Some(limits)) => self.own_depth(limits).1,
            _ => self.int(0),
        }
    }
}

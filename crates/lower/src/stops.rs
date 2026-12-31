//! A `StopIteration` that comes out of the code of a generator or coroutine becomes a
//! `RuntimeError`, because whoever goes on with it would take the first one for its end.

use crate::Constant;
use crate::build::Builder;
use crate::errors::{Kind, Try};
use typhon_check::{Ty, Types};
use typhon_ir::layout::exception;
use typhon_ir::{End, Routine, Type};
use typhon_syntax::Sym;

/// The exceptions that may not come out, and their names.
const STOPS: [(Sym, &str); 2] =
    [(Sym::STOP_ITERATION, "StopIteration"), (Sym::STOP_ASYNC_ITERATION, "StopAsyncIteration")];

impl Builder<'_, '_, '_> {
    /// Something around the code of a function that waits for these, if one can come out of it.
    pub(crate) fn wait_for_stops(&mut self, function: u32) -> bool {
        // If nothing catches anything, nobody calls this function.
        if !self.program.checked.stops.has(function) || !self.program.catches() {
            return false;
        }
        let code = &self.program.tree.functions[function as usize];
        // One that ends an `async for` can only be the end of something that has a `yield`.
        let count = if code.yields && code.remarks.is_async { 2 } else { 1 };
        let mut slots = self.turns.last().map(|turn| turn.consumer.slots.clone()).unwrap_or_default();
        slots.extend(self.slots_left_behind());
        let around = self.until_raised(&STOPS.map(|stop| stop.0)[..count], &slots, true);
        self.tries.push(around);
        true
    }

    /// Raises other exceptions instead of those that were found there.
    pub(crate) fn replace_stops(&mut self, function: u32) {
        let Some(Try { others, kind: Kind::Handlers(mut handlers), .. }) = self.tries.pop() else {
            unreachable!("nothing else is left at the end of a function")
        };
        self.meet(others);
        self.choose_handler(&mut handlers);
        for (handler, (_, name)) in handlers.into_iter().zip(STOPS) {
            self.meet(handler.ways);
            if self.reachable {
                self.replace_stop(function, name);
            }
        }
    }

    fn replace_stop(&mut self, function: u32, name: &str) {
        if let Some(state) = self.turns.last().and_then(|turn| turn.state)
            && self.can_be_from_block(state)
        {
            // One from the block of a `with` goes on as it is.
            let is_from_block = self.routine(Routine::Left, &[], Type::Bool);
            let (yes, no) = (self.new_block(), self.new_block());
            self.end(End::Branch(is_from_block, self.target(yes), self.target(no)));
            self.start(yes);
            self.pass_on();
            self.start(no);
        }
        let code = &self.program.tree.functions[function as usize];
        let what = match (code.remarks.is_async, code.yields) {
            (false, _) => "generator",
            (true, false) => "coroutine",
            (true, true) => "async generator",
        };
        let ty = self.program.machine(Some(Ty::Class(Types::EXCEPTION)));
        let stop = self.routine(Routine::Catch, &[], ty);
        let class = self.program.exception("RuntimeError").expect("a program that catches anything has it");
        let text = self.literal_text(format!("{what} raised {name}"));
        let error = self.exception_of(class, &[(text, Ty::Str)]);
        let yes = self.constant(Constant::Bool(true));
        for (offset, value) in [(exception::CAUSE, stop), (exception::CONTEXT, stop), (exception::IS_QUIET, yes)] {
            self.set_attribute(error, offset, value, false);
        }
        // The function itself isn't among the calls that led to this one.
        self.routine(Routine::Again, &[error], Type::Nothing);
        self.pass_on();
    }
}

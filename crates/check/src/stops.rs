//! Which generators and coroutines have to look out for a `StopIteration` that comes out of their
//! own code. Whoever goes on with them would take it for their end, so Python raises a
//! `RuntimeError` instead.

use crate::walk::Checker;
use typhon_base::Set;
use typhon_syntax::Sym;

impl Checker<'_, '_> {
    /// Notes that the code at this point can raise one.
    pub(crate) fn note_stop(&mut self) {
        if let Some(current) = self.current {
            self.can_stop.insert(current);
        }
    }

    /// Whether an exception of this class can be one.
    pub(crate) fn can_be_stop(&self, class: u16) -> bool {
        let known = &self.out.known;
        let is_stop = |other: u16| {
            let name = self.tree.classes[other as usize].name.sym;
            matches!(name, Sym::STOP_ITERATION | Sym::STOP_ASYNC_ITERATION) && other < known.prelude
        };
        (0..known.prelude)
            .filter(|&stop| is_stop(stop))
            .any(|stop| known.is_below(class, stop) || known.is_below(stop, class))
    }

    /// Finds the generators and coroutines of the program where one can come out.
    pub(crate) fn find_stops(&mut self) {
        let tree = self.tree;
        let mut callers = vec![vec![]; tree.functions.len()];
        for function in 0..tree.functions.len() as u32 {
            for &callee in self.out.calls.calls(function) {
                callers[callee as usize].push(function);
            }
        }
        let is_first = |function: &u32| {
            let code = &tree.functions[*function as usize];
            // `send` and `throw` raise one, and what an asynchronous generator awaits can do that.
            let is_sent = code.remarks.is_native && tree.name(code.name) == "GeneratorNext";
            is_sent || code.yields && code.remarks.is_async || self.can_stop.has(*function)
        };
        let mut open: Vec<u32> = (0..tree.functions.len() as u32).filter(is_first).collect();
        let mut seen = Set::default();
        while let Some(function) = open.pop() {
            if seen.has(function) {
                continue;
            }
            seen.insert(function);
            let code = &tree.functions[function as usize];
            let is_own = !self.source.is_built_in(tree.name_span(code.name));
            if is_own && (code.yields || code.remarks.is_async) {
                self.out.stops.insert(function);
            } else if !matches!(code.name.sym, Sym::NEXT | Sym::ASYNC_NEXT) {
                // Loops ask these, and take it for the end. All others are noted themselves.
                open.extend(&callers[function as usize]);
            }
        }
    }
}

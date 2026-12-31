//! Calls of `timeit` with code in a text, see [`crate::timed`]. The function that the code became
//! goes along with the other arguments.

use super::*;
use crate::timed::RUN;

impl<'a> Parser<'a> {
    /// The file of the library that has `timeit`, if the program needs it.
    fn timeit(&self) -> Option<usize> {
        let library = self.source.module("timeit").filter(|&file| Source::is_library(file));
        library.filter(|&file| self.files[file].is_read())
    }

    /// Looks for the names of the functions that take code.
    pub(super) fn find_timers(&mut self) {
        if let Some(file) = self.timeit() {
            self.timers = Some(["timeit", "repeat", "Timer"].map(|name| self.of_library(file, name)));
        }
    }

    /// The arguments of a call, with the function for its code if it is one of those functions.
    pub(super) fn timed_call(&mut self, callee: Token, mut args: List) -> Result<List> {
        if self.in_library || !self.timers.is_some_and(|timers| timers.contains(&callee.sym)) {
            return Ok(args);
        }
        for index in args.range() {
            let value = self.tree.args[index].value;
            if let Expr::Call { callee, args } = self.tree[value]
                && (args.len, self.tree.symbols.name(callee)) == (0, "globals")
            {
                // The function around the code is in the right file already.
                self.tree.exprs[value.index()] = Expr::NoneValue;
            }
        }
        let Some(index) = self.source.timed_by(callee.lo) else { return Ok(args) };
        let timed = self.source.timed(index);
        if let Some(problem) = &timed.problem {
            return Err(problem.clone());
        }
        let known = self.timed.iter().find(|known| known.0 == index).map(|known| known.1);
        let function = known.unwrap_or_else(|| {
            let own = self.tree.symbols.fresh(&timed.name);
            self.timed.push((index, own));
            own
        });
        let value = self.add(Expr::Name(function), callee.lo);
        let name = Name { sym: self.tree.symbols.known("code"), at: callee.lo };
        self.tree.args.push(Arg { name: Some(name), value });
        args.len += 1;
        Ok(args)
    }

    /// Reads the functions of all texts, as if the program ended with them. Each one knows the
    /// names that the code in it does.
    pub(super) fn timed_texts(&mut self) -> Result<()> {
        let (Some(file), Some(library)) = (self.source.timed_file(), self.timeit()) else { return Ok(()) };
        self.files[Source::MAIN].finish();
        self.files[file].finish();
        for (index, own) in std::mem::take(&mut self.timed) {
            let timed = self.source.timed(index);
            self.file = timed.sees.unwrap_or(file);
            let run = self.of_library(library, RUN);
            for (name, own) in [(RUN, run), (&timed.name, own)] {
                let name = self.tree.symbols.known(name);
                self.here().known.insert(name, own);
            }
            self.lexer = Lexer::starting_at(self.source, file, timed.start, vec![]);
            self.refill();
            let (from, around) = (self.tok.lo, self.around());
            self.in_timed = true;
            let result = self.statement();
            self.in_timed = false;
            if let Err(problem) = result {
                self.recover(problem, from, &around)?;
            }
        }
        self.file = Source::MAIN;
        Ok(())
    }
}

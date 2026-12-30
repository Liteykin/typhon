//! Calls of the functions of `struct`, see [`crate::packed`]. Each goes to the function that the
//! library has for its format.

use super::*;
use crate::packed::{PACKERS, WRITE_IT};
use typhon_base::{Packed, PackedProblem};

impl<'a> Parser<'a> {
    /// Looks for the names of the functions that have a format.
    pub(super) fn find_packers(&mut self) {
        let library = self.source.module("struct").filter(|&file| Source::is_library(file));
        let Some(file) = library.filter(|&file| self.files[file].is_read()) else { return };
        self.packers = PACKERS.map(|name| self.of_library(file, name)).to_vec();
        let source: &'a Source = self.source;
        let mut classes =
            source.packed().iter().filter(|packed| packed.function == "Struct" && packed.problem.is_none());
        if let Some(first) = classes.next()
            && classes.all(|other| other.name == first.name)
        {
            // The type `Struct` can only mean this one.
            let class = self.of_library(file, &first.name);
            let name = self.tree.symbols.known("Struct");
            self.files[file].known.insert(name, class);
            self.packers.push(class);
        }
    }

    /// The function that a call goes to.
    pub(super) fn packed_call(&mut self, callee: Token, args: List) -> Result<Sym> {
        if self.in_library || !self.packers.contains(&callee.sym) {
            return Ok(callee.sym);
        }
        let source: &'a Source = self.source;
        let Some(packed) = source.packed().iter().find(|packed| packed.call == callee.lo) else {
            let what = "a format that is only known while the program runs is";
            return Err(Box::new(Diagnostic::unsupported(what, Span::new(callee.lo, callee.hi)).help(WRITE_IT)));
        };
        match &packed.problem {
            Some(PackedProblem::Mistake(what)) => {
                let title = format!("`struct` can't read this format: {what}");
                return Err(Box::new(Diagnostic::new("E0207", title, packed.format, "")));
            }
            Some(PackedProblem::Later { what, help }) => {
                return Err(Box::new(Diagnostic::unsupported(what, packed.format).help(*help)));
            }
            None => self.check_values(packed, args)?,
        }
        let file = self.source.module("struct").expect("it is a part of the library");
        Ok(self.of_library(file, &packed.name))
    }

    /// Whether a call has as many values as its format needs.
    fn check_values(&self, packed: &Packed, args: List) -> Result<()> {
        let all = &self.tree.args[args.range()];
        let is_plain = |arg: &Arg| arg.name.is_none() && !matches!(self.tree[arg.value], Expr::Spread(_));
        // Before them come the format, and what `pack_into` writes to.
        let before = if packed.function == "pack" { 1 } else { 3 };
        let Some(wanted) = packed.values.filter(|_| all.len() >= before && all.iter().all(is_plain)) else {
            return Ok(());
        };
        let count = all.len() - before;
        if count == wanted {
            return Ok(());
        }
        let several = |count: usize| if count == 1 { "1 value".to_string() } else { format!("{count} values") };
        let title = format!(
            "this format needs {}, but there {} {count}",
            several(wanted),
            if count == 1 { "is" } else { "are" }
        );
        Err(Box::new(Diagnostic::new("E0205", title, packed.format, "")))
    }
}

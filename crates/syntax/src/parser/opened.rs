//! Files over other files: `TextIOWrapper(file)`, and `open` with `buffering=0`.
//!
//! The library makes the classes of `io` for the files of the system. If a program calls one, it
//! goes over a file that the program has, which a function of the library does.

use super::*;

/// The file of the library with what few programs need of `io`.
pub(super) const RAW: &str = "builtins.raw";

/// What this file calls there for these names of a program.
pub(super) const NAMES: [(&str, &str); 3] =
    [("open", "_open_raw"), ("BufferedReader", "_buffered_reader"), ("BufferedWriter", "_buffered_writer")];

impl<'a> Parser<'a> {
    /// What stands for a name of `io` that is in the other file.
    pub(super) fn raw_file(&mut self, file: usize, name: Sym) -> Result<Option<Sym>> {
        let is_it = |other: &&str| file == Source::IO && self.tree.symbols.name(name) == *other;
        let found = ["RawIOBase", "FileIO", "BufferedRWPair"].into_iter().find(is_it);
        found.map(|name| self.of_raw(name)).transpose()
    }

    fn of_raw(&mut self, name: &'static str) -> Result<Sym> {
        let raw = self.source.module(RAW).expect("it is a part of the library");
        self.library_file(raw)?;
        Ok(self.of_library(raw, name))
    }

    /// What a program calls instead of a class of `io`, or of `open`.
    pub(super) fn opened_call(&mut self, callee: Token, args: List) -> Result<Token> {
        if self.in_library || self.files[Source::IO].known.is_empty() {
            return Ok(callee);
        }
        let (name, other) = match self.tree.symbols.name(callee.sym) {
            "TextIOWrapper" => ("TextIOWrapper", "_text_wrapper"),
            "BufferedReader" => ("BufferedReader", "_buffered_reader"),
            "BufferedWriter" => ("BufferedWriter", "_buffered_writer"),
            "BufferedRandom" => ("BufferedRandom", ""),
            "open" if self.has_no_buffer(args) => ("open", "_open_raw"),
            _ => return Ok(callee),
        };
        if self.of_library(Source::IO, name) != callee.sym {
            return Ok(callee);
        }
        let known = self.tree.symbols.known(other);
        let span = Span::new(callee.lo, callee.hi);
        let sym = match other {
            "" => {
                let problem = Diagnostic::unsupported("making a `BufferedRandom` is", span);
                return Err(Box::new(problem.help("`open(file, \"rb+\")` returns one")));
            }
            "_text_wrapper" if self.files[Source::IO].known.contains_key(&known) => self.of_library(Source::IO, other),
            "_text_wrapper" => {
                let problem = Diagnostic::unsupported("calling `TextIOWrapper` by another name is", span);
                return Err(Box::new(problem.help("use the name that it has in `io`")));
            }
            other => self.of_raw(other)?,
        };
        Ok(Token { sym, ..callee })
    }

    /// Whether `buffering` is 0 in a call of `open`.
    fn has_no_buffer(&self, args: List) -> bool {
        let args = &self.tree.args[args.range()];
        let by_name = |arg: &&Arg| arg.name.is_some_and(|name| self.tree.name(name) == "buffering");
        let by_place = args.get(2).filter(|_| args[..3].iter().all(|arg| arg.name.is_none()));
        let given = args.iter().find(by_name).or(by_place);
        given.is_some_and(|arg| matches!(self.tree[arg.value], Expr::Int(0)))
    }
}

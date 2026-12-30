//! `sys.stdout = file`, which changes where `print` writes.
//!
//! A program that does this reads `sys.stdout` from a variable that can have any file for text,
//! and its `print` writes to that one. All others always have the terminal or what stands for it.

use super::*;

/// What such a program needs of `sys`.
pub(super) const NAMES: &str = "_stdout _set_stdout";

const OUTPUT: &str = "sys.stdout";

/// Where a text sets something, such as `sys.stdout`.
pub(super) fn place_set(text: &str, whole: &str) -> Option<usize> {
    let is_set = |&at: &usize| {
        let after = text[at + whole.len()..].trim_start_matches(' ');
        after.starts_with('=') && !after.starts_with("==")
    };
    text.match_indices(whole).map(|found| found.0).find(is_set)
}

pub(super) fn output_set(text: &str) -> Option<usize> {
    place_set(text, OUTPUT)
}

impl<'a> Parser<'a> {
    /// The file of the library with `sys`, if this isn't it.
    fn sys_elsewhere(&self) -> Option<usize> {
        let file = self.source.module("sys").filter(|&file| Source::is_library(file))?;
        (self.file != file).then_some(file)
    }

    /// Reads the variables before anything that uses them.
    pub(super) fn read_redirects(&mut self) -> Result<()> {
        match self.sys_elsewhere().filter(|_| self.sets_output) {
            Some(file) => self.read_once(file, Span::default()),
            None => Ok(()),
        }
    }

    /// What stands for a name in `sys` that isn't there itself.
    pub(super) fn redirected(&mut self, file: usize, name: Sym) -> Option<Sym> {
        if self.sys_elsewhere() != Some(file) {
            return None;
        }
        let other = match self.tree.symbols.name(name) {
            "stdout" if self.sets_output => "_stdout",
            "__stdin__" => "stdin",
            "__stdout__" => "stdout",
            "__stderr__" => "stderr",
            _ => return None,
        };
        Some(self.of_library(file, other))
    }

    /// `sys.stdout = file`, from the `=` on, if that is what stands before it.
    pub(super) fn redirect(&mut self, id: StmtId, target: ExprId) -> Result<bool> {
        let Expr::Name(sym) = self.tree[target] else { return Ok(false) };
        let Some(file) = self.sys_elsewhere().filter(|_| self.is(Kind::Assign)) else { return Ok(false) };
        let stderr = self.tree.symbols.known("stderr");
        if !self.in_library && self.files[file].known.contains_key(&stderr) && self.of_library(file, "stderr") == sym {
            // What Python says about an exception that nobody catches would go there too.
            let problem = Diagnostic::unsupported("setting `sys.stderr` is", self.tree.span(target));
            let help = "`with redirect_stderr(file):` from `contextlib` does it for a block";
            return Err(Box::new(problem.help(help)));
        }
        if !self.sets_output || sym != self.of_library(file, "_stdout") {
            return Ok(false);
        }
        self.advance();
        let value = self.expression()?;
        if self.is(Kind::Assign) {
            return unsupported("setting this and something else at once is", self.span());
        }
        let setter = self.of_library(file, "_set_stdout");
        let call = self.call_with(setter, &[value], self.tree.span(target).lo);
        self.close(id, StmtKind::Expr(call));
        Ok(true)
    }

    /// The arguments of a call, with the file that `print` writes to if the program changes it.
    pub(super) fn redirected_call(&mut self, callee: Token, args: List) -> Result<List> {
        if !self.sets_output {
            return Ok(args);
        }
        let span = Span::new(callee.lo, callee.hi);
        if callee.sym == Sym::of(Builtin::Input) && args.len > 0 {
            let problem = Diagnostic::unsupported("a text for `input` in a program that sets `sys.stdout` is", span);
            return Err(Box::new(problem.help("print it first, with `end=\"\"` and `flush=True`")));
        }
        let has_file = |arg: &Arg| arg.name.is_some_and(|name| self.tree.name(name) == "file");
        if callee.sym != Sym::of(Builtin::Print) || self.tree.args[args.range()].iter().any(has_file) {
            return Ok(args);
        }
        if self.shown.is_some() {
            return unsupported("an example in a program that sets `sys.stdout` is", span);
        }
        let Some(file) = self.sys_elsewhere() else { return Ok(args) };
        let name = Name { sym: self.tree.symbols.known("file"), at: callee.lo };
        let out = self.of_library(file, "_stdout");
        let value = self.add(Expr::Name(out), callee.lo);
        let start = self.tree.args.len() as u32;
        self.tree.args.extend_from_within(args.range());
        self.tree.args.push(Arg { name: Some(name), value });
        Ok(List { start, len: args.len + 1 })
    }

    /// Whoever only has the function `print` would write past the file, and the library has its
    /// own way for a block.
    pub(super) fn check_redirects(&self) -> Result<()> {
        if !self.sets_output {
            return Ok(());
        }
        let library = &self.tree.functions[..self.tree.prelude.functions as usize];
        if library.iter().any(|function| self.tree.name(function.name) == "_send_output") {
            let set = |file| {
                let at = self.source.range(file).start + output_set(self.source.text_of(file))?;
                Some(Span::new(at as u32, (at + OUTPUT.len()) as u32))
            };
            let own = (0..self.files.len()).filter(|&file| !Source::is_library(file));
            let what = "setting `sys.stdout` in a program with `redirect_stdout` or `fileinput` is";
            return unsupported(what, own.filter_map(set).next().unwrap_or_default());
        }
        let is_print = |expr: &Expr| matches!(*expr, Expr::Name(name) if name == Sym::of(Builtin::Print));
        match self.tree.exprs.iter().position(is_print) {
            Some(at) => {
                let what = "`print` without a call in a program that sets `sys.stdout` is";
                let problem = Diagnostic::unsupported(what, self.tree.expr_spans[at]);
                Err(Box::new(problem.help("`lambda text: print(text)` does the same")))
            }
            None => Ok(()),
        }
    }
}

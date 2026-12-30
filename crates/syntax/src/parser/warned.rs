//! Calls of `warnings.warn`, which writes the place of the call and the line of code there.

use super::*;

/// The parameter with the place of the caller, in a function that can warn about that. Nobody gives
/// it, so each call has its own place there.
#[derive(Clone, Copy)]
pub(super) struct Caller {
    name: Sym,
    /// The call that warns.
    used: Option<Span>,
}

impl Parser<'_> {
    /// Looks for the name of the function that warns.
    pub(super) fn find_warner(&mut self) {
        let library = self.source.module("warnings").filter(|&file| Source::is_library(file));
        if let Some(file) = library.filter(|&file| self.files[file].is_read()) {
            self.warner = Some(self.of_library(file, "warn"));
        }
    }

    /// Only a call has a place, so nobody can pass that function on.
    pub(super) fn check_warner(&self) -> Result<()> {
        let Some(warner) = self.warner else { return Ok(()) };
        let is_it = |expr: &Expr| matches!(*expr, Expr::Name(name) if name == warner);
        match self.tree.exprs.iter().position(is_it) {
            Some(at) => unsupported("`warnings.warn` without a call is", self.tree.expr_spans[at]),
            None => Ok(()),
        }
    }

    /// The arguments of a call, with its place if it is one of that function.
    pub(super) fn warned_call(&mut self, callee: Token, args: List) -> Result<List> {
        if self.in_library || self.warner != Some(callee.sym) {
            return Ok(args);
        }
        if self.shown.is_some() || self.in_timed {
            // Python shows a made up name of a file for these.
            return unsupported(
                "a warning in an example or in the code for `timeit` is",
                Span::new(callee.lo, callee.hi),
            );
        }
        let given = self.tree.args[args.range()].to_vec();
        for (index, arg) in given.iter().enumerate() {
            let is_level = arg.name.map_or(index == 2, |name| self.tree.name(name) == "stacklevel");
            if !is_level || matches!(self.tree[arg.value], Expr::Int(0 | 1)) {
                continue;
            }
            let span = Span::new(callee.lo, self.tree.span(arg.value).hi);
            let Some(caller) = self.caller.as_mut().filter(|_| matches!(self.tree[arg.value], Expr::Int(2))) else {
                let problem = Diagnostic::unsupported("a warning about this caller is", self.tree.span(arg.value));
                let help = "`stacklevel=2` works in functions, methods and `__init__`; without it, the warning is \
                            about this line";
                return Err(Box::new(problem.help(help)));
            };
            caller.used = Some(span);
            let place = caller.name;
            return Ok(self.with_place(given, |parser| {
                [
                    ("_file", parser.add(Expr::Name(place), callee.lo)),
                    ("_line", parser.add(Expr::Int(0), callee.lo)),
                    ("_code", parser.text("".into(), callee.lo)),
                    ("_module", parser.text("".into(), callee.lo)),
                ]
            }));
        }
        // `warnings.warn` starts before the name that this is.
        let (line, start) = self.source.line_at(self.source.before_types(Span::new(callee.lo, callee.hi)).lo);
        let (file, module) = (self.source.full_path(self.file), self.module_name(self.file));
        let code = self.source.line_text(start).trim().to_string();
        Ok(self.with_place(given, |parser| {
            [
                ("_file", parser.text(file.into(), callee.lo)),
                ("_line", parser.add(Expr::Int(line as u64), callee.lo)),
                ("_code", parser.text(code.into(), callee.lo)),
                ("_module", parser.text(module.into(), callee.lo)),
            ]
        }))
    }

    /// Arguments, and after them those that say where the call is.
    fn with_place(&mut self, given: Vec<Arg>, place: impl FnOnce(&mut Self) -> [(&'static str, ExprId); 4]) -> List {
        let place = place(self);
        let start = self.tree.args.len() as u32;
        self.tree.args.extend(given);
        for (name, value) in place {
            let name = Name { sym: self.tree.symbols.known(name), at: self.tree.span(value).lo };
            self.tree.args.push(Arg { name: Some(name), value });
        }
        List { start, len: self.tree.args.len() as u32 - start }
    }

    /// Whether `deprecated` from `warnings` comes next.
    pub(super) fn is_deprecated(&mut self) -> bool {
        self.is_decorator("warnings", "deprecated", Helper::Deprecated)
    }

    /// Gives a function the place of its caller, if it can need that. Its body comes next.
    pub(super) fn know_caller(
        &mut self,
        name: Name,
        kind: MethodKind,
        params: &mut Vec<Param>,
        deprecated: Option<Span>,
    ) -> Result<()> {
        let is_level = |text: &str| text.contains("stacklevel") || text.contains("warn(") && text.contains(", 2)");
        if self.in_library || deprecated.is_none() && !is_level(self.next_block()) {
            return Ok(());
        }
        let text = self.tree.name(name);
        // The program calls all others itself, always with the same arguments.
        let is_called = !(text.starts_with("__") && text.ends_with("__")) || text == "__init__";
        if kind == MethodKind::Property || !is_called {
            return match deprecated {
                Some(span) => unsupported("`@deprecated` for a function like this is", span),
                None => Ok(()),
            };
        }
        self.note_lines();
        let at = name.at;
        let place = Name { sym: self.tree.symbols.fresh("place of the caller"), at };
        let param = Param {
            name: place,
            ty: Some(self.add(Expr::Name(Sym::of(Builtin::Str)), at)),
            default: Some(self.add(Expr::Place, at)),
            given: Given::Here,
        };
        let is_open = |param: &Param| matches!(param.given, Given::Others | Given::All);
        params.insert(params.iter().position(is_open).unwrap_or(params.len()), param);
        self.caller = Some(Caller { name: place.sym, used: None });
        Ok(())
    }

    /// The text of the block that comes next, from the `:` on.
    fn next_block(&self) -> &str {
        let (text, at) = (self.source.padded(), self.tok.lo as usize);
        let depth = |line: &str| line.len() - line.trim_start().len();
        let start = text[..at].rfind('\n').map_or(0, |end| end + 1);
        let own = depth(&text[start..]);
        let ends = |line: &&str| !line.trim().is_empty() && depth(line) <= own;
        let mut lines = text[at..].split_inclusive('\n');
        let first = lines.next().map_or(0, str::len);
        let rest: usize = lines.take_while(|line| !ends(line)).map(str::len).sum();
        &text[at..at + first + rest]
    }

    /// Python runs the code of a generator for whoever asks it for the next value.
    pub(super) fn check_caller(&self) -> Result<()> {
        match self.caller.and_then(|caller| caller.used).filter(|_| self.yields) {
            Some(span) => unsupported("a warning about the caller of a generator is", span),
            None => Ok(()),
        }
    }

    /// The same for a generator expression that starts here.
    pub(super) fn no_caller_after(&self, lo: u32) -> Result<()> {
        match self.caller.and_then(|caller| caller.used).filter(|span| span.lo >= lo) {
            Some(span) => unsupported("a warning about the caller in a generator expression is", span),
            None => Ok(()),
        }
    }

    /// `@deprecated("text", category=Kind)` warns about the caller before a function does anything.
    pub(super) fn warn_of_deprecated(&mut self, span: Span) -> Result<()> {
        let id = self.open();
        let after = (self.tok, self.ahead, self.last);
        let place = self.lexer.enter(span.lo, span.hi);
        self.refill();
        while !matches!(self.tok.kind, Kind::OpenParen | Kind::End) {
            self.advance();
        }
        self.expect(Kind::OpenParen)?;
        let text = self.expression()?;
        let mut category = None;
        let mut is_quiet = false;
        while self.eat(Kind::Comma) && !self.is(Kind::CloseParen) {
            let name = self.name("the name of an argument")?;
            self.expect(Kind::Assign)?;
            let value = self.expression()?;
            match (self.tree.name(name), self.tree[value]) {
                ("category", Expr::NoneValue) => is_quiet = true,
                ("category", _) => category = Some(value),
                ("stacklevel", Expr::Int(1)) => {}
                _ => return unsupported("this argument of `deprecated` is", self.tree.name_span(name)),
            }
        }
        self.expect(Kind::CloseParen)?;
        self.lexer.leave(place);
        (self.tok, self.ahead, self.last) = after;
        let caller = self.caller.as_mut().expect("the function got it");
        if is_quiet {
            self.close(id, StmtKind::Pass);
            return Ok(());
        }
        caller.used = Some(span);
        let caller = self.caller.expect("the function has it").name;
        let caller = self.add(Expr::Name(caller), span.lo);
        let file = self.source.module("warnings").expect("the library has it");
        let callee = self.of_library(file, "_deprecated");
        let args: Vec<ExprId> = [Some(text), Some(caller), category].into_iter().flatten().collect();
        let call = self.call_with(callee, &args, span.lo);
        self.close(id, StmtKind::Expr(call));
        Ok(())
    }

    /// The `__name__` of a file.
    fn module_name(&self, file: usize) -> String {
        match &*self.source.files()[file].module {
            "" => modules::MAIN.into(),
            module => module.into(),
        }
    }

    /// Notes the lines of all files, for calls that tell where they are.
    pub(super) fn note_lines(&mut self) {
        if !self.tree.lines.is_empty() {
            return;
        }
        for file in (0..self.source.files().len()).filter(|&file| !Source::is_library(file)) {
            let starts = self.source.line_starts(file);
            self.tree.lines.push(Lines { path: self.source.full_path(file), module: self.module_name(file), starts });
        }
    }
}

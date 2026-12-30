//! Imports inside functions and other blocks.
//!
//! Python makes a local variable of the name there. Here, it stands for the module or the
//! function itself, from the import to the end of its block. That is the same, as long as
//! nothing else in the function mentions the name, where it might not be set.

use super::*;

/// What an imported name stands for.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Bound {
    Same(Sym),
    Module(usize),
    /// A module that only means something to the parser, or a part of one.
    Known(&'static str),
    Helper(Helper),
}

/// A name that a block imports.
#[derive(Clone, Copy)]
pub(super) struct Inner {
    name: Sym,
    to: Bound,
    /// What it stood for outside, which is only there for some of them.
    before: Option<Bound>,
    /// Where it can be used.
    valid: Span,
    import: Span,
}

impl<'a> Parser<'a> {
    /// Gives an imported name its meaning, until the end of the block.
    pub(super) fn imports_as(&mut self, name: Name, to: Bound) -> Result<()> {
        let sym = name.sym;
        if self.depth == 0 || self.only_types {
            self.check_replaced(name, to)?;
            match to {
                Bound::Same(own) => _ = self.here().known.insert(sym, own),
                Bound::Module(file) => _ = self.here().modules.insert(sym, file),
                Bound::Known(module) => self.here().known_modules.push((sym, module)),
                Bound::Helper(helper) => self.here().helpers.push((sym, helper)),
            }
            return Ok(());
        }
        let span = self.tree.name_span(name);
        if !self.in_function {
            if self.here().stands_for(sym) == Some(to) {
                return Ok(());
            }
            let names = self.here();
            if names.known.contains_key(&sym) || names.stands_for(sym).is_some() {
                let what =
                    format!("importing `{}`, which is something else before this block, is", self.tree.name(name));
                return unsupported(&what, span);
            }
        } else if self.here().hidden.contains(&sym) {
            return unsupported("an import that replaces a variable or a parameter is", span);
        }
        let mut before = None;
        match to {
            Bound::Same(own) => self.renamed.push((sym, own)),
            Bound::Module(file) => before = self.here().modules.insert(sym, file).map(Bound::Module),
            // The first one counts.
            Bound::Known(module) => self.here().known_modules.insert(0, (sym, module)),
            Bound::Helper(helper) => self.here().helpers.insert(0, (sym, helper)),
        }
        let valid = Span::new(self.last, u32::MAX);
        self.bound.push(Inner { name: sym, to, before, valid, import: span });
        Ok(())
    }

    /// Fails if an import gives a name another meaning that a function before it uses. In Python,
    /// the function has the last one as well.
    fn check_replaced(&mut self, name: Name, to: Bound) -> Result<()> {
        let before = self.here().stands_for(name.sym).unwrap_or(Bound::Same(name.sym));
        if before == to || self.only_types || Source::is_library(self.file) || !self.is_in_function(name.sym) {
            return Ok(());
        }
        // What isn't there yet has an error of its own.
        if let Bound::Same(own) = before
            && !self.is_defined(own)
        {
            return Ok(());
        }
        let text = self.tree.name(name);
        let what = format!("importing `{text}`, which is something else in a function before this, is");
        let problem = Diagnostic::unsupported(&what, self.tree.name_span(name));
        Err(Box::new(problem.help(format!("give it another name, as in `import ... as other_{text}`"))))
    }

    /// Whether something with this name was there so far.
    fn is_defined(&self, name: Sym) -> bool {
        let is_set = |stmt: &Stmt| match stmt.kind {
            StmtKind::Assign { target, .. } | StmtKind::Declare { target, .. } | StmtKind::For { target, .. } => {
                target.sym == name
            }
            _ => false,
        };
        self.tree.functions.iter().any(|function| function.name.sym == name)
            || self.tree.classes.iter().any(|class| class.name.sym == name)
            || self.tree.stmts.iter().any(is_set)
    }

    /// Whether a function of this file mentions a name that isn't its own.
    fn is_in_function(&mut self, name: Sym) -> bool {
        let written = |function: &&Function| {
            function.file as usize == self.file
                && !function.remarks.is_hidden
                && self.tree.params(function).iter().all(|param| param.name.sym != name)
        };
        let part = |function: &Function| {
            let body = &self.tree.stmt_spans[function.body.0.0 as usize..function.body.1.0 as usize];
            (function.header.hi, body.iter().map(|span| span.hi).max().unwrap_or(0))
        };
        let parts: Vec<(u32, u32)> = self.tree.functions.iter().filter(written).map(part).collect();
        if parts.is_empty() {
            return false;
        }
        let tokens = self.tokens(Span::new(self.source.range(self.file).start as u32, self.tok.lo));
        let is_name = |token: &Token| token.kind == Kind::Name && token.sym == name;
        let is_used = |place: usize| is_name(&tokens[place]) && (place == 0 || tokens[place - 1].kind != Kind::Dot);
        let is_inside = |at: u32| parts.iter().any(|part| part.0 <= at && at < part.1);
        (0..tokens.len()).any(|place| is_used(place) && is_inside(tokens[place].lo))
    }

    /// The end of a block, which had this many imported names before.
    pub(super) fn unbind(&mut self, count: usize) {
        while self.bound.len() > count {
            let inner = self.bound.pop().expect("there are more");
            match (inner.to, inner.before) {
                (Bound::Same(own), _) => {
                    let place = self.renamed.iter().rposition(|&known| known == (inner.name, own));
                    _ = place.map(|place| self.renamed.remove(place));
                }
                (Bound::Module(_), Some(Bound::Module(file))) => _ = self.here().modules.insert(inner.name, file),
                (Bound::Module(_), _) => _ = self.here().modules.remove(&inner.name),
                (Bound::Known(_), _) => _ = self.here().known_modules.remove(0),
                (Bound::Helper(_), _) => _ = self.here().helpers.remove(0),
            }
            if self.in_function {
                self.unbound.push(Inner { valid: Span::new(inner.valid.lo, self.tok.lo), ..inner });
            }
        }
    }

    /// The end of a function, which has its body after its `header`. Fails if it mentions a name
    /// where that might not be imported.
    pub(super) fn check_bound(&mut self, count: usize, header: Span, params: &[Param]) -> Result<()> {
        if self.unbound.len() == count {
            return Ok(());
        }
        let imported = self.unbound.split_off(count);
        let is_there = |token: &Token| {
            let of_name = |inner: &&Inner| inner.name == token.sym;
            let mut all = imported.iter().filter(of_name);
            all.any(|inner| inner.import.lo == token.lo || inner.valid.lo <= token.lo && token.lo < inner.valid.hi)
        };
        if let Some(param) = params.iter().find(|p| imported.iter().any(|inner| inner.name == p.name.sym)) {
            return unsupported("a parameter with the name of an import is", self.tree.name_span(param.name));
        }
        let tokens = self.tokens(Span::new(header.hi, self.last));
        let mut open = 0;
        for (place, token) in tokens.iter().enumerate() {
            match token.kind {
                Kind::OpenParen | Kind::OpenBracket | Kind::OpenBrace => open += 1,
                Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace => open -= 1,
                Kind::Name if !is_there(token) => {
                    let Some(inner) = imported.iter().find(|inner| inner.name == token.sym) else { continue };
                    let before = place.checked_sub(1).map(|place| tokens[place].kind);
                    // `value.name`, `f(name=…)`, and the module that a name comes from.
                    let is_other = matches!(before, Some(Kind::Dot | Kind::From | Kind::Import))
                        || open > 0 && tokens.get(place + 1).is_some_and(|next| next.kind == Kind::Assign);
                    if is_other {
                        continue;
                    }
                    let text = self.tree.symbols.name(token.sym);
                    let title = format!("`{text}` might not be imported at this point");
                    let label = "the import makes it a local variable of the whole function";
                    let problem = Diagnostic::new("E0301", title, Span::new(token.lo, token.hi), label);
                    let help = "import it at the start of the function or of the file";
                    return Err(Box::new(problem.also(inner.import, "imported here").help(help)));
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The tokens of a part of this file.
    fn tokens(&mut self, part: Span) -> Vec<Token> {
        let file = self.source.file_of(part.lo);
        let mut lexer = match self.source.examples() == Some(file) {
            true => Lexer::starting_at(self.source, file, self.source.range(file).start as u32, self.source.without()),
            false => Lexer::new(self.source, file),
        };
        let next = || Some(lexer.next(&mut self.tree.symbols));
        let all = std::iter::from_fn(next).skip_while(|token| token.lo < part.lo);
        all.take_while(|token| !matches!(token.kind, Kind::End | Kind::Error) && token.lo < part.hi).collect()
    }

    /// Reads a `try` that only imports something, with an `except ImportError` for the case that
    /// it isn't there. What the compiler has is always there, so that part never runs.
    pub(super) fn optional_import(&mut self) -> Result<bool> {
        let rest = self.source.padded()[self.ahead.hi as usize..].trim_start();
        if self.ahead.kind != Kind::Colon || !(rest.starts_with("import ") || rest.starts_with("from ")) {
            return Ok(false);
        }
        let mut tokens = self.tokens(Span::new(self.tok.lo, u32::MAX));
        // The end of a block before this one is at the same place.
        tokens.drain(..tokens.iter().position(|token| token.kind == Kind::Try).unwrap_or(0));
        let kind = |at: usize| tokens.get(at).map(|token: &Token| token.kind);
        let handlers = after_block(&tokens, 2);
        let is_import = |at: usize| match kind(at) {
            Some(Kind::Newline) => matches!(
                kind(at + 1),
                Some(Kind::Import | Kind::From | Kind::Indent | Kind::Dedent | Kind::Newline | Kind::Except)
            ),
            Some(Kind::Indent) => matches!(kind(at + 1), Some(Kind::Import | Kind::From)),
            other => other != Some(Kind::Semicolon),
        };
        let mut at = handlers;
        while kind(at) == Some(Kind::Except) {
            at += 1;
            while kind(at) != Some(Kind::Colon) {
                let is_error =
                    |token: &Token| matches!(self.tree.symbols.name(token.sym), "ImportError" | "ModuleNotFoundError");
                match kind(at) {
                    Some(Kind::Name) if is_error(&tokens[at]) => {}
                    Some(Kind::OpenParen | Kind::CloseParen | Kind::Comma) => {}
                    _ => return Ok(false),
                }
                at += 1;
            }
            at = after_block(&tokens, at + 1);
        }
        if at == handlers || matches!(kind(at), Some(Kind::Else | Kind::Finally)) || !(2..handlers).all(is_import) {
            return Ok(false);
        }
        self.advance();
        self.advance();
        while !self.is(Kind::Except) {
            match self.tok.kind {
                Kind::Indent | Kind::Dedent | Kind::Newline => _ = self.advance(),
                _ => self.simple_line()?,
            }
        }
        // Nothing in there gets a meaning, so that each token stays one.
        let (last, has_known) = (self.last, std::mem::replace(&mut self.has_known, false));
        (handlers..at).for_each(|_| _ = self.advance());
        (self.last, self.has_known) = (last, has_known);
        Ok(true)
    }
}

/// The first token after a block whose `:` comes right before `at`.
fn after_block(tokens: &[Token], at: usize) -> usize {
    let is_long = tokens.get(at).is_some_and(|token| token.kind == Kind::Newline);
    let mut level = 0;
    for (place, token) in tokens.iter().enumerate().skip(at) {
        match token.kind {
            Kind::Indent => level += 1,
            Kind::Dedent => level -= 1,
            _ => {}
        }
        let is_last = if is_long { token.kind == Kind::Dedent } else { token.kind == Kind::Newline };
        if is_last && level == 0 {
            return place + 1;
        }
    }
    tokens.len()
}

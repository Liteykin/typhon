//! Calls of `eval`, `exec` and `compile` with a text that is known, see [`crate::evaluated`]. The
//! code in it takes the place of the call.

use super::*;
use crate::evaluated::is_everywhere;
use typhon_base::Evaluated;

const HELP: &str = "Typhon compiles all code before the program runs, so it has to be written in the program";

/// What a call gives the code to work with.
enum Names {
    /// The variables around the call.
    Same,
    /// Those of the file, although the call is in a function.
    Module,
    /// Only these, with their names in the code and here.
    Own(Vec<(Sym, Sym)>),
}

impl<'a> Parser<'a> {
    /// `eval("x + 1")`
    pub(super) fn eval(&mut self, callee: Token) -> Result<ExprId> {
        let found = self.known_text(callee, "eval")?;
        if !found.is_expression {
            // `eval(compile("x = 1", "name", "exec"))` is the same as `exec`, and gives `None`.
            return unsupported("`eval` of statements is", callee.span());
        }
        let first = self.tree.named.len();
        let names = self.names_for_code(found)?;
        let renamed = self.renamed.len();
        if let Names::Own(own) = &names {
            self.renamed.extend(own);
        }
        let mut parts = self.tree.named[first..].to_vec();
        let value = self.code_of(found, |parser| parser.expression_list());
        self.renamed.truncate(renamed);
        let value = value?;
        let Names::Own(own) = names else { return Ok(value) };
        if own.is_empty() {
            return Ok(value);
        }
        // `(a := 1, b := 2, a + b)[2]`
        parts.push(value);
        let start = self.tree.items.len() as u32;
        self.tree.items.extend(&parts);
        let all = self.add(Expr::Tuple(List { start, len: parts.len() as u32 }), callee.lo);
        let index = self.add(Expr::Int(parts.len() as u64 - 1), callee.lo);
        Ok(self.add(Expr::Item { object: all, index }, callee.lo))
    }

    /// Whether Python's own `exec` is called here.
    pub(super) fn is_exec(&self) -> bool {
        self.ahead.kind == Kind::OpenParen && !self.files[self.file].known.contains_key(&Sym::EXEC)
    }

    /// `exec("x = 1")` as a statement.
    pub(super) fn exec(&mut self) -> Result<()> {
        let callee = self.advance();
        let found = self.known_text(callee, "exec")?;
        let around = self.open();
        let names = self.names_for_code(found)?;
        self.close(around, StmtKind::Pass);
        if !matches!(self.tok.kind, Kind::Newline | Kind::Semicolon | Kind::End) {
            return unsupported("a call of `exec` inside of an expression is", callee.span());
        }
        let renamed = self.renamed.len();
        match names {
            Names::Same if found.is_inner => self.own_variables(found, callee.lo),
            Names::Own(own) => {
                self.renamed.extend(own);
                self.own_variables(found, callee.lo);
            }
            Names::Module => {
                for name in &found.sets {
                    let id = self.open();
                    let sym = self.tree.symbols.known(name);
                    let sym = self.meaning(sym);
                    self.close(id, StmtKind::Global(Name { sym, at: callee.lo }));
                }
            }
            Names::Same => {}
        }
        let result = self.code_of(found, |parser| match found.is_expression {
            true => parser.simple_line(),
            false => parser.statements(),
        });
        self.renamed.truncate(renamed);
        result
    }

    /// `compile("x + 1", "name", "eval")`, which [`Parser::eval`] looks through.
    pub(super) fn compile(&mut self, callee: Token) -> Result<ExprId> {
        let found = self.known_text(callee, "compile")?;
        self.pass_arguments();
        self.tree.texts.push(found.name.clone().into());
        let name = self.add(Expr::Str(self.tree.texts.len() as u32 - 1), callee.lo);
        self.library_file(Source::VALUES)?;
        let callee = Token { sym: self.of_library(Source::VALUES, "_code_object"), ..callee };
        Ok(self.call_with(callee.sym, &[name], callee.lo))
    }

    fn known_text(&mut self, callee: Token, what: &str) -> Result<&'a Evaluated> {
        let source: &'a Source = self.source;
        let Some(found) = source.evaluated_by(callee.lo) else {
            let what = format!("`{what}` with a text that only the running program knows is");
            return Err(Box::new(Diagnostic::unsupported(&what, callee.span()).help(HELP)));
        };
        match &found.problem {
            Some(problem) => Err(problem.clone()),
            None => Ok(found),
        }
    }

    /// Goes on after the parentheses that start here.
    fn pass_arguments(&mut self) {
        let mut open = 0;
        loop {
            let kind = self.advance().kind;
            open += matches!(kind, Kind::OpenParen | Kind::OpenBracket | Kind::OpenBrace | Kind::Format) as i32;
            open -= matches!(kind, Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace | Kind::FormatEnd) as i32;
            if open == 0 || kind == Kind::End {
                return;
            }
        }
    }

    /// Reads the arguments after the text, which say what names the code knows.
    fn names_for_code(&mut self, found: &'a Evaluated) -> Result<Names> {
        self.expect(Kind::OpenParen)?;
        // The text itself is known already.
        let mut open = 0;
        while open > 0 || !matches!(self.tok.kind, Kind::Comma | Kind::CloseParen) {
            let kind = self.advance().kind;
            open += matches!(kind, Kind::OpenParen | Kind::OpenBracket | Kind::OpenBrace | Kind::Format) as i32;
            open -= matches!(kind, Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace | Kind::FormatEnd) as i32;
        }
        let mut names = Names::Same;
        while self.eat(Kind::Comma) && !self.is(Kind::CloseParen) {
            if self.is(Kind::Name) && self.ahead.kind == Kind::Assign {
                self.advance();
                self.advance();
            }
            let at = self.tok;
            let is_call = self.is(Kind::Name) && self.ahead.kind == Kind::OpenParen;
            match self.lexer.text(at) {
                "globals" if is_call => {
                    self.advance();
                    self.pass_arguments();
                    names = if found.is_inner { Names::Module } else { Names::Same };
                }
                "locals" if is_call => {
                    self.advance();
                    self.pass_arguments();
                    names = Names::Same;
                }
                "None" => _ = self.advance(),
                "{" => {
                    let mut own = if let Names::Own(own) = names { own } else { vec![] };
                    self.given_names(&mut own)?;
                    names = Names::Own(own);
                }
                _ => {
                    let what = "a dictionary with the names for the code that isn't written here is";
                    return unsupported(what, self.span());
                }
            }
        }
        self.expect(Kind::CloseParen)?;
        if let Names::Own(own) = &names {
            self.only_given(found, own)?;
        }
        Ok(names)
    }

    /// `{"a": 1}`, which gives each value a name.
    fn given_names(&mut self, own: &mut Vec<(Sym, Sym)>) -> Result<()> {
        self.expect(Kind::OpenBrace)?;
        while !self.is(Kind::CloseBrace) {
            let key = self.tok;
            if key.kind != Kind::Str || self.ahead.kind != Kind::Colon {
                return unsupported("anything but a text as the name of a variable is", self.span());
            }
            let name = self.lexer.text(key).trim_matches(['"', '\'']);
            self.advance();
            self.advance();
            let value = self.expression()?;
            let outer = self.tree.symbols.known(name);
            let target = Name { sym: self.tree.symbols.fresh(name), at: key.lo };
            let id = self.add(Expr::SetName { target, value }, key.lo);
            self.tree.named.push(id);
            let around = self.open();
            self.close(around, StmtKind::Named { target, value });
            own.push((outer, target.sym));
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseBrace)?;
        Ok(())
    }

    /// With such a dictionary, the code doesn't see the variables around it.
    fn only_given(&mut self, found: &Evaluated, own: &[(Sym, Sym)]) -> Result<()> {
        let Some(words) = crate::words(self.source, found.file) else { return Ok(()) };
        let own: Vec<&str> = own.iter().map(|own| self.tree.symbols.name(own.0)).collect();
        let is_set = |name: &str| found.sets.iter().any(|set| set == name) || own.contains(&name);
        let mut inside = vec![];
        for (at, word) in words.iter().enumerate().filter(|(_, word)| word.kind == Kind::Name) {
            let name = self.lexer.text(*word);
            let is_part = at > 0 && words[at - 1].kind == Kind::Dot;
            let is_argument = words.get(at + 1).is_some_and(|next| next.kind == Kind::Assign);
            if at > 0 && matches!(words[at - 1].kind, Kind::For | Kind::Lambda) {
                // What such a part of an expression names itself isn't looked at any closer.
                inside.push(name);
            }
            if !is_part && !is_argument && !is_set(name) && !inside.contains(&name) && !is_everywhere(name) {
                let title = format!("cannot find `{name}`");
                let problem =
                    Diagnostic::new("E0303", title, word.span(), "the code only knows what the call gives it");
                return Err(Box::new(problem));
            }
        }
        Ok(())
    }

    /// The variables that the code in a function sets are gone after it.
    fn own_variables(&mut self, found: &'a Evaluated, at: u32) {
        for name in &found.sets {
            let written = self.tree.symbols.known(name);
            let target = Name { sym: self.tree.symbols.fresh(name), at };
            if found.reads_first.contains(name) {
                let id = self.open();
                let sym = self.meaning(written);
                let value = self.add(Expr::Name(sym), at);
                self.close(id, StmtKind::Assign { target, value });
            }
            self.renamed.push((written, target.sym));
        }
    }

    /// Reads all code of a text, and goes on after the call.
    fn code_of<T>(&mut self, found: &Evaluated, read: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let lexer = std::mem::replace(&mut self.lexer, Lexer::new(self.source, found.file));
        let here = (self.tok, self.ahead, self.last);
        self.refill();
        let mut result = read(self);
        while self.is(Kind::Newline) {
            self.advance();
        }
        if result.is_ok() && !self.is(Kind::End) {
            result = self.unexpected("the end of the text");
        }
        (self.tok, self.ahead, self.last) = here;
        self.lexer = lexer;
        result
    }
}

//! `@overload`: several ways to call one function, with one piece of code for all of them.
//!
//! The code is read again for each way, and becomes a function of its own with these types. A
//! call means the first one that takes its arguments. So nothing has to ask for types at run
//! time, and the checker sees whether the code keeps what each of them promises.

use super::classes::Above;
use super::closures::Of;
use super::{Parser, Result, fail, unsupported};
use crate::lexer::Lexer;
use crate::symbols::Sym;
use crate::token::{Kind, Token};
use crate::tree::{Expr, ExprId, Given, List, Name, Param};
use typhon_base::{Diagnostic, Span};

/// A place in the text that is read more than once.
#[derive(Clone)]
pub(super) struct Again<'a> {
    lexer: Lexer<'a>,
    tok: Token,
    ahead: Token,
    last: u32,
}

/// One `def` below an `@overload`.
#[derive(Clone)]
pub(super) struct Overload<'a> {
    from: Again<'a>,
    pub number: usize,
}

/// How a function can be called, as an `@overload` says it.
pub(super) struct Way {
    pub name: Name,
    pub header: Span,
    params: Vec<Param>,
    pub returns: ExprId,
    /// How many type parameters there are, with its own.
    type_params: usize,
}

impl<'a> Parser<'a> {
    pub(super) fn again(&self) -> Again<'a> {
        Again { lexer: self.lexer.clone(), tok: self.tok, ahead: self.ahead, last: self.last }
    }

    pub(super) fn go_again(&mut self, to: &Again<'a>) {
        self.lexer = to.lexer.clone();
        (self.tok, self.ahead, self.last) = (to.tok, to.ahead, to.last);
    }

    /// All `def`s with `@overload`, and the one with the code. The first decorators have been
    /// read already.
    pub(super) fn overloads(&mut self, mut above: Above<'a>) -> Result<()> {
        let (name, is_async) = self.next_function().expect("the caller has seen it");
        let span = self.tree.name_span(name);
        if self.in_function || self.in_loop || self.depth > self.class.is_some() as u32 {
            return unsupported("`@overload` inside other code is", span);
        }
        if self.in_protocol {
            return unsupported("`@overload` in a protocol is", span);
        }
        let text = self.tree.name(name);
        let is_arithmetic = Sym::is_operator(name.sym) && !name.sym.is_comparison();
        if text.starts_with("__")
            && text.ends_with("__")
            && !is_arithmetic
            && !matches!(name.sym, Sym::GET_ITEM | Sym::GET)
        {
            return unsupported(&format!("`@overload` for `{text}` is"), span);
        }
        let mut all = vec![];
        while above.is_overload {
            all.push(Overload { from: self.again(), number: all.len() });
            self.pass_block()?;
            above = if self.is(Kind::At) { self.above()? } else { Above::default() };
            let next = self.next_function().filter(|next| next.0.sym == name.sym);
            if next.is_some_and(|next| next.1 != is_async) {
                return unsupported("`@overload` where only some are an `async def` is", span);
            }
            if next.is_none() {
                let title = format!("`{}` has only `@overload`s, but no code", self.tree.name(name));
                return fail(title, span, "write the function itself right after them, without `@overload`");
            }
        }
        if !above.wrappers.is_empty() || above.sets.is_some() {
            return unsupported("another decorator for a function with `@overload` is", span);
        }
        let code = self.again();
        for overload in all {
            self.go_again(&code);
            let mut above = above.clone();
            above.overload = Some(overload);
            above.remarks.is_async = is_async;
            self.function(above)?;
        }
        Ok(())
    }

    /// The name after `def` or `async def`, and whether it is the latter.
    fn next_function(&mut self) -> Option<(Name, bool)> {
        let start = self.again();
        let is_async = self.eat(Kind::Async);
        let name = self.is(Kind::Def).then_some(Name { sym: self.ahead.sym, at: self.ahead.lo });
        self.go_again(&start);
        name.map(|name| (name, is_async))
    }

    /// Goes past a `def` that is only there for its types, or past a class.
    pub(super) fn pass_block(&mut self) -> Result<()> {
        let mut open = 0;
        while open > 0 || !self.is(Kind::Colon) {
            match self.tok.kind {
                Kind::OpenParen | Kind::OpenBracket | Kind::OpenBrace => open += 1,
                Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace => open -= 1,
                Kind::Newline | Kind::End => return self.unexpected("`:`"),
                _ => {}
            }
            self.advance();
        }
        self.advance();
        let mut deep = 0;
        loop {
            let last = self.last;
            let kind = self.advance().kind;
            // The end of a line or a block has no text, so `last` stays at the last statement.
            if matches!(kind, Kind::Newline | Kind::Indent | Kind::Dedent) {
                self.last = last;
            }
            match kind {
                Kind::Newline if deep == 0 && !self.is(Kind::Indent) => return Ok(()),
                Kind::Indent => deep += 1,
                Kind::Dedent if deep == 1 => return Ok(()),
                Kind::Dedent => deep -= 1,
                Kind::End => return self.unexpected("the function itself"),
                _ => {}
            }
        }
    }

    /// Reads the line with the types, and comes back to the code.
    pub(super) fn way(&mut self, overload: &Overload<'a>) -> Result<Way> {
        let code = self.again();
        self.go_again(&overload.from);
        let lo = self.tok.lo;
        self.eat(Kind::Async);
        self.advance();
        let name = self.name("a function name")?;
        self.type_parameters()?;
        self.expect(Kind::OpenParen)?;
        let mut params = vec![];
        self.parameters(&mut params, Kind::CloseParen, Of::Overload)?;
        self.expect(Kind::CloseParen)?;
        if !self.eat(Kind::Arrow) {
            let title = format!("this `@overload` of `{}` doesn't say what it returns", self.tree.name(name));
            let problem = Diagnostic::new("E0204", title, self.tree.name_span(name), "");
            return Err(Box::new(problem.help("write that before the `:`, as in `-> int:`")));
        }
        let returns = self.annotation()?;
        let header = Span::new(lo, self.last);
        self.go_again(&code);
        Ok(Way { name, header, params, returns, type_params: self.type_params.len() })
    }

    /// The type parameters of the code. Those with the name of one of the `@overload` are the
    /// same, and the others don't matter for it.
    pub(super) fn same_type_parameters(&mut self, start: usize) -> Result<()> {
        let (params, renamed) = (self.type_params.len(), self.renamed.len());
        self.type_parameters()?;
        let known = self.renamed[start..renamed].to_vec();
        let is_other = |written: Sym| known.iter().all(|known| known.0 != written);
        let others: Vec<(Sym, Sym)> = self.renamed.drain(renamed..).filter(|own| is_other(own.0)).collect();
        let own = self.type_params.split_off(params).into_iter();
        self.type_params.extend(own.filter(|param| others.iter().any(|other| other.1 == param.name.sym)));
        self.renamed.extend(others);
        Ok(())
    }

    /// Gives the parameters of the code the types that an `@overload` has for them.
    pub(super) fn with_types(&mut self, params: &mut [Param], way: &Way) -> Result<()> {
        let own = &self.type_params[way.type_params..].to_vec();
        self.type_params.truncate(way.type_params);
        let mut is_used = vec![false; way.params.len()];
        for (index, param) in params.iter_mut().enumerate() {
            let is_place = |p: &Param| matches!(p.given, Given::ByPlace | Given::Rest | Given::Others);
            let same = way.params.iter().position(|p| p.name.sym == param.name.sym);
            let same = same.or_else(|| way.params.get(index).filter(|p| is_place(p)).map(|_| index));
            let ty = same.and_then(|same| way.params[same].ty);
            let is_nothing = ty.is_some_and(|ty| matches!(self.tree[ty], Expr::NoneValue));
            let written = param.ty.filter(|&ty| !self.tree.mentions(ty, own));
            match same {
                Some(same) => {
                    let wanted = &way.params[same];
                    is_used[same] = true;
                    if param.takes_many() != wanted.takes_many() || param.given == Given::All {
                        return unsupported("this parameter next to `@overload` is", self.tree.name_span(param.name));
                    }
                    if wanted.default.is_some() && param.default.is_none() {
                        let title = format!("`{}` has a default only here", self.tree.name(param.name));
                        let problem = Diagnostic::new("E0201", title, self.tree.name_span(wanted.name), "");
                        let own = self.tree.name_span(param.name);
                        return Err(Box::new(problem.also(own, "the function itself needs a value for it")));
                    }
                    if !param.takes_many() {
                        param.given = wanted.given;
                    }
                    param.default = param.default.filter(|_| wanted.default.is_some());
                    // What it leaves open is as the code says.
                    param.ty = if is_nothing { Some(self.nothing(written, param.name)) } else { wanted.ty.or(written) };
                }
                // Nobody can give a value for it, so it always has its default.
                None => {
                    let Some(default) = param.default else {
                        if param.takes_many() {
                            param.ty = written.or(param.ty);
                            continue;
                        }
                        let title = format!("this `@overload` has no parameter `{}`", self.tree.name(param.name));
                        let problem = Diagnostic::new("E0201", title, way.header, "");
                        let own = self.tree.name_span(param.name);
                        return Err(Box::new(problem.also(own, "the function itself needs a value for it")));
                    };
                    param.given = Given::Never;
                    if let Expr::NoneValue = self.tree[default] {
                        param.ty = Some(self.nothing(written, param.name));
                    }
                }
            }
        }
        if let Some(extra) = is_used.iter().position(|is_used| !is_used) {
            let extra = way.params[extra].name;
            let title = format!("the function itself has no parameter `{}`", self.tree.name(extra));
            return fail(title, self.tree.name_span(extra), "");
        }
        Ok(())
    }

    /// `Literal[None, int | None]`, the type of a parameter that is always `None` here.
    fn nothing(&mut self, written: Option<ExprId>, name: Name) -> ExprId {
        let none = self.add(Expr::NoneValue, name.at);
        let parts = match written {
            Some(written) => {
                let start = self.tree.items.len() as u32;
                self.tree.items.extend([none, written]);
                self.add(Expr::Tuple(List { start, len: 2 }), name.at)
            }
            None => none,
        };
        let object = self.add(Expr::Name(Sym::LITERAL), name.at);
        self.add(Expr::Item { object, index: parts }, name.at)
    }

    /// Goes past the default of a parameter that only stands next to `@overload`.
    pub(super) fn pass_default(&mut self) {
        let mut open = 0;
        while open > 0 || !matches!(self.tok.kind, Kind::Comma | Kind::CloseParen) {
            match self.tok.kind {
                Kind::OpenParen | Kind::OpenBracket | Kind::OpenBrace => open += 1,
                Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace => open -= 1,
                Kind::Newline | Kind::End => return,
                _ => {}
            }
            self.advance();
        }
    }

    /// The name of a method for one of its `@overload`s, which is the same in all classes, so that
    /// each of them replaces the same one of a base.
    pub(super) fn name_of_version(&mut self, name: Sym, number: usize) -> Sym {
        while self.versions.len() < number {
            self.versions.push(vec![]);
        }
        if let Some(found) = self.versions[number - 1].iter().find(|known| known.0 == name) {
            return found.1;
        }
        let version = self.tree.symbols.fresh(self.tree.symbols.name(name));
        self.versions[number - 1].push((name, version));
        version
    }
}

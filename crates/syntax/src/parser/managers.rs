//! `with`, and the `__exit__` that ends it.
//!
//! `with manager as name:` is a `try` whose `finally` calls `manager.__exit__`. Python tells
//! that about an exception in three ways: its class, the object, and where it was raised. The
//! object says all of it, so here `__exit__` only has that one, and the names of the other
//! two stand for it.
//!
//! `with suppress(KeyError):` is a `try` whose `except KeyError` does nothing.

use super::*;

/// What the other parameters of the `__exit__` around this point are called.
#[derive(Clone, Copy)]
pub(super) struct Told {
    kind: Name,
    trace: Name,
    error: Name,
    /// Whether this is about an inner function, which only knows them as variables.
    is_inner: bool,
}

impl Told {
    pub(super) fn for_inner(self) -> Told {
        Told { is_inner: true, ..self }
    }
}

/// Something that a program turned out to use.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Used {
    /// The parameter of an `__exit__` at this place, as more than a test for whether there is an
    /// exception.
    Kind(u32),
    Trace(u32),
    /// A part of the library that no text mentions.
    Part(&'static str),
}

/// One of the things after `with`, whose block is still open.
enum Open {
    Manager(Name),
    /// What `suppress` is for.
    Suppress(Vec<(Sym, Span)>),
}

impl<'a> Parser<'a> {
    /// `with`, from that word on. The `async` before it has been read.
    pub(super) fn with_statement(&mut self, is_async: bool) -> Result<()> {
        self.need_prelude()?;
        self.advance();
        let mut bracket =
            self.is(Kind::OpenParen) && self.lexer.is_around_all(self.tok.lo) && self.eat(Kind::OpenParen);
        let mut open = vec![];
        loop {
            let (first, lo) = (self.open(), self.tok.lo);
            if self.is(Kind::Name) && self.ahead.kind == Kind::OpenParen && self.is_suppress(self.tok.sym) {
                let classes = self.suppressed()?;
                open.push((first, Open::Suppress(classes), Span::new(lo, self.last)));
                if bracket && self.eat(Kind::CloseParen) {
                    bracket = false;
                    break;
                }
                if !self.eat(Kind::Comma) || bracket && self.is(Kind::CloseParen) {
                    break;
                }
                continue;
            }
            let value = self.expression()?;
            let span = Span::new(lo, self.last);
            let manager = Name { sym: self.tree.symbols.fresh(self.lexer.snippet(span)), at: lo };
            self.close(first, StmtKind::Assign { target: manager, value });
            if bracket && self.is(Kind::CloseParen) {
                // `with (a) as b`, or the end of all of them.
                self.advance();
                bracket = false;
            }
            self.enter(manager, span, is_async)?;
            open.push((self.open(), Open::Manager(manager), span));
            if bracket && self.is(Kind::CloseParen) {
                break;
            }
            if !self.eat(Kind::Comma) || bracket && self.is(Kind::CloseParen) {
                break;
            }
        }
        if bracket {
            self.expect(Kind::CloseParen)?;
        }
        self.block("with")?;
        for (around, manager, span) in open.into_iter().rev() {
            let last = self.next_stmt();
            let id = self.open();
            let manager = match manager {
                Open::Manager(manager) => manager,
                Open::Suppress(classes) => {
                    let classes: Vec<ExprId> = classes
                        .into_iter()
                        .map(|(class, span)| {
                            let class = self.add(Expr::Name(class), span.lo);
                            self.tree.expr_spans[class.index()] = span;
                            class
                        })
                        .collect();
                    let start = self.tree.items.len() as u32;
                    self.tree.items.extend(&classes);
                    let classes = self.add(Expr::Tuple(List { start, len: classes.len() as u32 }), span.lo);
                    self.tree.expr_spans[classes.index()] = span;
                    let nothing = self.open();
                    self.close(nothing, StmtKind::Pass);
                    self.close(id, StmtKind::Except { classes: Some(classes), name: None });
                    self.tree.stmt_spans[id.0 as usize] = span;
                    let end = self.next_stmt();
                    self.close(around, StmtKind::Try { handlers: last, other: end, last: end });
                    self.tree.stmt_spans[around.0 as usize].lo = span.lo;
                    continue;
                }
            };
            let error = Name { sym: self.tree.symbols.fresh("its exception"), at: manager.at };
            let nothing = self.add(Expr::NoneValue, span.lo);
            let left = self.exit(manager, nothing, is_async);
            let value = self.add(Expr::Name(error.sym), span.lo);
            let raised = self.exit(manager, value, is_async);
            self.close(id, StmtKind::Leave { error, left, raised });
            self.tree.stmt_spans[id.0 as usize] = span;
            self.close(around, StmtKind::Try { handlers: last, other: last, last });
            self.tree.stmt_spans[around.0 as usize].lo = span.lo;
        }
        Ok(())
    }

    /// `suppress(ValueError, KeyError)`
    fn suppressed(&mut self) -> Result<Vec<(Sym, Span)>> {
        self.advance();
        self.advance();
        let mut classes = vec![];
        while !self.is(Kind::CloseParen) {
            let (start, lo) = (self.mark(), self.tok.lo);
            let class = self.expression()?;
            let span = Span::new(lo, self.last);
            let Expr::Name(name) = self.tree[class] else {
                return unsupported("anything but the name of an exception in `suppress` is", span);
            };
            classes.push((name, span));
            self.forget_since(start);
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseParen)?;
        if self.is(Kind::As) {
            return unsupported("a name for `suppress` is", self.span());
        }
        Ok(classes)
    }

    /// Calls `__enter__`, and gives its result the name after `as`.
    fn enter(&mut self, manager: Name, span: Span, is_async: bool) -> Result<()> {
        let id = self.open();
        let mut parts = None;
        let target = match self.eat(Kind::As) {
            false => None,
            true if self.is(Kind::Name) && matches!(self.ahead.kind, Kind::Comma | Kind::Colon | Kind::CloseParen) => {
                Some(self.new_variable("a name")?)
            }
            true if self.is(Kind::OpenParen) => {
                let lo = self.advance().lo;
                let names = self.names()?;
                only_one_rest(&names)?;
                let is_one = names.len() == 1 && self.last == names[0].1.hi;
                self.expect(Kind::CloseParen)?;
                match names[..] {
                    [(Target::Name(name), _)] if is_one => Some(name),
                    _ => {
                        let sym = self.tree.symbols.fresh(self.lexer.snippet(Span::new(lo, self.last)));
                        parts = Some(names);
                        Some(Name { sym, at: lo })
                    }
                }
            }
            true => return unsupported("anything but a name after `as` is", self.span()),
        };
        let object = self.add(Expr::Name(manager.sym), span.lo);
        let enter = self.method(object, if is_async { Sym::ASYNC_ENTER } else { Sym::ENTER }, &[]);
        let value = if is_async { self.awaiting(enter, span.lo) } else { enter };
        for expr in [object, enter, value] {
            self.tree.expr_spans[expr.index()] = span;
        }
        self.close(id, target.map_or(StmtKind::Expr(value), |target| StmtKind::Assign { target, value }));
        self.tree.stmt_spans[id.0 as usize] = span;
        if let (Some(parts), Some(target)) = (parts, target) {
            let whole = self.add(Expr::Name(target.sym), target.at);
            self.take_apart(parts, whole);
        }
        Ok(())
    }

    fn exit(&mut self, manager: Name, error: ExprId, is_async: bool) -> ExprId {
        let object = self.add(Expr::Name(manager.sym), manager.at);
        let call = self.method(object, if is_async { Sym::ASYNC_EXIT } else { Sym::EXIT }, &[error]);
        let value = if is_async { self.awaiting(call, manager.at) } else { call };
        for expr in [error, object, call, value] {
            self.tree.expr_spans[expr.index()] = self.tree.name_span(manager);
        }
        value
    }

    /// `object.name(args)`
    pub(super) fn method(&mut self, object: ExprId, name: Sym, args: &[ExprId]) -> ExprId {
        let start = self.tree.args.len() as u32;
        self.tree.args.extend([object].iter().chain(args).map(|&value| Arg { name: None, value }));
        let args = List { start, len: args.len() as u32 + 1 };
        self.add(Expr::Method { name, args }, self.tree.span(object).lo)
    }

    /// The parameters of an `__exit__` after `self`.
    pub(super) fn exit_parameters(&mut self, params: &mut Vec<Param>) -> Result<()> {
        self.need_prelude()?;
        let lo = self.tok.lo;
        if self.eat(Kind::Star) {
            // `*args` takes all three, and nobody looks at them.
            let name = self.unread()?;
            let error = Name { sym: self.tree.symbols.fresh("exception"), at: lo };
            let ty = self.exception_or_none(lo);
            params.push(Param { name: error, ty: Some(ty), default: None, given: Given::ByPlaceOrName });
            self.told = Some(Told { kind: name, trace: name, error, is_inner: false });
            if self.eat(Kind::Comma) && self.is(Kind::StarStar) {
                return unsupported("a parameter for any named arguments is", self.span());
            }
            return Ok(());
        }
        let kind = self.unread()?;
        self.expect(Kind::Comma)?;
        self.parameter(params, Given::ByPlaceOrName, Of::Function)?;
        let last = params.len() - 1;
        let error = params[last].name;
        if let Some(ty) = params[last].ty.filter(|&ty| matches!(self.tree[ty], Expr::Name(Sym::OBJECT))) {
            // It takes anything, and gets nothing but this.
            params[last].ty = Some(self.exception_or_none(self.tree.span(ty).lo));
        }
        self.expect(Kind::Comma)?;
        let trace = self.unread()?;
        self.eat(Kind::Comma);
        self.told = Some(Told { kind, trace, error, is_inner: false });
        Ok(())
    }

    fn exception_or_none(&mut self, lo: u32) -> ExprId {
        let class = self.add(Expr::Name(Sym::BASE_EXCEPTION), lo);
        let nothing = self.add(Expr::NoneValue, lo);
        self.add(Expr::Binary(BinaryOp::Or, class, nothing), lo)
    }

    /// A parameter whose type is always the same, so that it doesn't matter.
    fn unread(&mut self) -> Result<Name> {
        let name = self.name("a parameter name")?;
        if !self.eat(Kind::Colon) {
            let title = format!("the parameter `{}` needs a type", self.tree.name(name));
            let span = self.tree.name_span(name);
            let problem = Diagnostic::new("E0204", title, span, "");
            self.note(problem.safe_fix("nobody has to know more about it", vec![(span.after(), ": object".into())]));
            return Ok(name);
        }
        let start = self.mark();
        self.annotation()?;
        self.forget_since(start);
        Ok(name)
    }

    /// Takes expressions back that nobody needs.
    fn forget_since(&mut self, start: Start) {
        self.tree.exprs.truncate(start.exprs);
        self.tree.expr_spans.truncate(start.exprs);
        self.tree.guards.truncate(start.guards);
    }

    /// Gives the class of the exception and its traceback to those `__exit__` that use them, as
    /// `kind = None if error is None else type(error)` at the start.
    pub(super) fn exit_values(&mut self) {
        let Some(told) = self.told.filter(|told| !told.is_inner) else { return };
        for (name, is_trace) in [(told.kind, false), (told.trace, true)] {
            if !self.used.contains(&if is_trace { Used::Trace(name.at) } else { Used::Kind(name.at) }) {
                continue;
            }
            let (id, at) = (self.open(), name.at);
            let then = self.add(Expr::NoneValue, at);
            let [tested, nothing] = [Expr::Name(told.error.sym), Expr::NoneValue].map(|part| self.add(part, at));
            let test = self.add(Expr::Compare(CompareOp::Is, tested, nothing), at);
            let error = self.add(Expr::Name(told.error.sym), at);
            let other = if is_trace {
                let name = self.tree.symbols.known("__traceback__");
                self.add(Expr::Attribute { object: error, name }, at)
            } else {
                self.call_with(Sym::TYPE, &[error], at)
            };
            self.guard((error, other), test, false);
            let value = self.add(Expr::IfElse { test, then, other }, at);
            let span = self.tree.name_span(name);
            self.tree.expr_spans[then.index()..].fill(span);
            self.close_at(id, StmtKind::Assign { target: name, value }, span);
        }
    }

    /// What a name means that stands for the exception, or `None` for any other name. The
    /// token after it is the next one.
    pub(super) fn told(&mut self, name: Token) -> Result<Option<ExprId>> {
        let Some(told) = self.told.filter(|told| told.kind.sym == name.sym || told.trace.sym == name.sym) else {
            return Ok(None);
        };
        let is_kind = told.kind.sym == name.sym;
        let used = if is_kind { Used::Kind(told.kind.at) } else { Used::Trace(told.trace.at) };
        let (is_known, are_one) = (self.used.contains(&used), told.kind.at == told.trace.at);
        if told.is_inner {
            return if is_known || are_one { Ok(None) } else { self.need_used(used) };
        }
        let error = told.error.sym;
        if self.is(Kind::Dot) && self.ahead.sym == Sym::DUNDER_NAME && is_kind {
            self.advance();
            self.advance();
            let value = self.add(Expr::Name(error), name.lo);
            return Ok(Some(self.call_with(Sym::of(Builtin::Named), &[value], name.lo)));
        }
        if self.is(Kind::Is) && self.is_none_next() {
            self.advance();
            let is_not = self.eat(Kind::Not);
            self.advance();
            return Ok(Some(self.is_there(name, error, is_known, is_not)));
        }
        if self.is(Kind::Colon) && self.is_whole_test(name) {
            return Ok(Some(self.is_there(name, error, is_known, true)));
        }
        if are_one {
            let problem = Diagnostic::unsupported("this use of what `__exit__` gets is", Span::new(name.lo, name.hi));
            return Err(Box::new(problem.help("give each of the three a name: `kind`, `error` and `trace`")));
        }
        if is_known { Ok(None) } else { self.need_used(used) }
    }

    /// Stops here and starts again with something that turned out to be used.
    #[cold]
    pub(super) fn need_used<T>(&mut self, used: Used) -> Result<T> {
        self.needs = Some(Need::Used(used));
        fail("this needs more than what is there", self.span(), "")
    }

    /// Whether the `is` that is the next token belongs to `is None` or `is not None`.
    fn is_none_next(&self) -> bool {
        let rest = self.source.padded()[self.tok.hi as usize..].trim_start();
        rest.strip_prefix("not ").unwrap_or(rest).trim_start().starts_with("None")
    }

    /// Whether a name before a `:` is all that an `if` or a `while` tests, or the end of that.
    fn is_whole_test(&self, name: Token) -> bool {
        let before = &self.source.padded()[..name.lo as usize];
        let line = before[before.rfind('\n').map_or(0, |at| at + 1)..].trim_start();
        ["if ", "elif ", "while "].iter().any(|word| line.starts_with(word)) && !line.contains('{')
    }

    /// The test `kind is not None` as `error is not None`, or the opposite of that. If the name is a
    /// variable, the test says something about both.
    fn is_there(&mut self, name: Token, error: Sym, is_known: bool, is_not: bool) -> ExprId {
        let mut test = |op, sym| {
            let [value, nothing] = [Expr::Name(sym), Expr::NoneValue].map(|part| self.add(part, name.lo));
            self.add(Expr::Compare(op, value, nothing), name.lo)
        };
        if !is_known {
            return test(if is_not { CompareOp::IsNot } else { CompareOp::Is }, error);
        }
        let tests = [error, name.sym].map(|sym| test(CompareOp::IsNot, sym));
        let list = List { start: self.tree.items.len() as u32, len: 2 };
        self.tree.items.extend(tests);
        let both = self.add(Expr::And(list), name.lo);
        if is_not { both } else { self.add(Expr::Unary(UnaryOp::Not, both), name.lo) }
    }

    /// `issubclass(kind, ValueError)` in an `__exit__`, which asks for the class of the
    /// exception. The bracket is the next token.
    pub(super) fn is_kind(&mut self, lo: u32) -> Result<Option<ExprId>> {
        let Some(told) = self.told.filter(|told| told.kind.sym == self.ahead.sym) else { return Ok(None) };
        self.advance();
        let at = self.advance().lo;
        self.expect(Kind::Comma)?;
        let value = self.add(Expr::Name(told.error.sym), at);
        let classes = self.expression()?;
        self.expect(Kind::CloseParen)?;
        let start = self.tree.args.len() as u32;
        self.tree.args.extend([value, classes].map(|value| Arg { name: None, value }));
        let callee = Sym::of(Builtin::IsInstance);
        Ok(Some(self.add(Expr::Call { callee, args: List { start, len: 2 } }, lo)))
    }

    /// The arguments of `object.__exit__(kind, error, trace)`, of which only one counts.
    pub(super) fn exit_arguments(&mut self, object: ExprId) -> Result<List> {
        self.expect(Kind::OpenParen)?;
        let lo = self.tok.lo;
        let told = self.told;
        let is = |token: Token, name: fn(Told) -> Name| told.is_some_and(|told| name(told).sym == token.sym);
        let error = if self.eat(Kind::Star) {
            let name = self.advance();
            match told {
                Some(told) if told.kind.sym == name.sym => self.add(Expr::Name(told.error.sym), lo),
                _ => return unsupported("unpacking arguments is", Span::new(lo, self.last)),
            }
        } else {
            let (mut error, mut named) = (None, vec![]);
            for place in 0..3 {
                let token = self.tok;
                match place {
                    1 => error = Some(self.expression()?),
                    _ if self.is(Kind::NoneValue) || is(token, |t| t.kind) || is(token, |t| t.trace) => {
                        self.advance();
                    }
                    // `type(error)` and `error.__traceback__` say nothing that `error` doesn't.
                    0 if token.sym == Sym::TYPE && self.ahead.kind == Kind::OpenParen => {
                        self.advance();
                        self.advance();
                        named.push(self.advance());
                        self.expect(Kind::CloseParen)?;
                    }
                    2 if token.kind == Kind::Name && self.ahead.kind == Kind::Dot => {
                        named.push(self.advance());
                        self.advance();
                        if self.tree.symbols.name(self.tok.sym) != "__traceback__" {
                            return unsupported("this argument of `__exit__` is", self.span());
                        }
                        self.advance();
                    }
                    _ => return unsupported("this argument of `__exit__` is", self.span()),
                }
                if !self.eat(Kind::Comma) && place < 2 {
                    return self.unexpected("three values: the class, the exception and the traceback");
                }
            }
            let error = error.expect("it is the second one");
            let given = self.source.snippet(self.tree.span(error));
            if named.iter().any(|name| self.source.snippet(Span::new(name.lo, name.hi)) != given) {
                return unsupported(
                    "a class or a traceback of another exception in `__exit__` is",
                    Span::new(lo, self.last),
                );
            }
            error
        };
        self.expect(Kind::CloseParen)?;
        let start = self.tree.args.len() as u32;
        self.tree.args.extend([object, error].map(|value| Arg { name: None, value }));
        Ok(List { start, len: 2 })
    }
}

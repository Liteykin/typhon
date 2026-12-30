//! Code that waits: `yield`, `await`, and everything that starts with `async`.

use super::*;

/// What is special about the function around a point, as far as it was read.
#[derive(Clone, Copy, Default)]
pub(super) struct Waits {
    /// Where its `def` is, if it is an `async def`.
    is_async: bool,
    def: u32,
    /// Whether it uses what a `yield` gives back.
    listens: bool,
    /// Whether a `return` has a value.
    returns: bool,
    /// Whether it is the `__await__` of a class. With a `yield`, it waits like an `async def`.
    is_await: bool,
}

/// The types for code that waits, whose classes the library has.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Waiting {
    Generator,
    Coroutine,
    Awaitable,
    /// What an event loop knows of an `Awaitable`, whatever it gives.
    Wait,
    AsyncIterable,
    AsyncIterator,
    AsyncGenerator,
    /// `AsyncContextManager`
    AsyncManager,
}

impl Waiting {
    fn class(self) -> &'static str {
        match self {
            Waiting::Generator => "_Generator",
            Waiting::Coroutine => "_Coroutine",
            Waiting::Awaitable => "_Awaitable",
            Waiting::Wait => "_Wait",
            Waiting::AsyncIterable => "_AsyncIterable",
            Waiting::AsyncIterator => "_AsyncIterator",
            Waiting::AsyncGenerator => "_AsyncGenerator",
            Waiting::AsyncManager => "_AsyncContextManager",
        }
    }
}

/// What a program calls a class of the library with this name.
pub(super) fn own_name(class: &str) -> Option<&'static str> {
    use Waiting::*;
    let all = [Generator, Coroutine, Awaitable, Wait, AsyncIterable, AsyncIterator, AsyncGenerator, AsyncManager];
    all.into_iter().map(Waiting::class).find(|&name| name == class).map(|name| &name[1..])
}

impl<'a> Parser<'a> {
    /// `async def`, `async for` or `async with`
    pub(super) fn async_statement(&mut self, mut above: Above<'a>) -> Result<()> {
        let word = Span::new(self.tok.lo, self.tok.hi);
        match self.ahead.kind {
            Kind::Def => {
                above.remarks.is_async = true;
                self.function(above)
            }
            Kind::For | Kind::With => {
                let name = if self.ahead.kind == Kind::For { "async for" } else { "async with" };
                self.needs_async(name, Span::new(word.lo, self.ahead.hi))?;
                self.advance();
                if self.is(Kind::For) { self.for_statement(word.lo) } else { self.with_statement(true) }
            }
            _ => {
                self.advance();
                self.unexpected("`def`, `for` or `with` after `async`")
            }
        }
    }

    /// Gets ready for the body of a function whose first word is at `def`.
    pub(super) fn starts_waiting(&mut self, is_async: bool, def: u32, is_await: bool) {
        self.waits = Waits { is_async, def, is_await: is_await && !is_async, ..Waits::default() };
    }

    /// What the function that ends here is, next to what is written above it.
    pub(super) fn waiting_remarks(&self, yields: bool) -> (bool, bool) {
        let Waits { is_async, listens, returns, is_await, .. } = self.waits;
        (is_async || is_await && yields, self.yields && !is_async && (listens || returns))
    }

    /// The type of what a function gives, once all of it was read. An `__await__` with a `yield` is
    /// an `async def`. Without one, it returns something that can wait.
    pub(super) fn end_own_await(
        &mut self,
        body: StmtId,
        returns: Option<ExprId>,
        header: Span,
    ) -> Result<Option<ExprId>> {
        if !self.waits.is_await {
            return Ok(returns);
        }
        let result = returns.and_then(|returns| {
            let Expr::Item { object, index } = self.tree[returns] else { return None };
            let generator = self.waiting_class(Waiting::Generator);
            let (Expr::Name(class), Expr::Tuple(types)) = (self.tree[object], self.tree[index]) else { return None };
            (class == generator).then(|| (object, self.tree.items[types.range()][2]))
        });
        let Some((object, result)) = result else {
            let problem = Diagnostic::new("E0201", "`__await__` returns a `Generator`", header, "");
            return Err(Box::new(problem.help("`-> Generator[Any, None, int]` says that `await` gives an `int`")));
        };
        if std::mem::take(&mut self.yields) {
            return Ok(Some(result));
        }
        for stmt in &self.tree.stmts[body.0 as usize..] {
            if let StmtKind::Return(Some(value)) = stmt.kind
                && !matches!(self.tree[value], Expr::Method { name: Sym::AWAIT, .. })
            {
                let what = "an `__await__` that returns anything but what another one gave is";
                return unsupported(what, self.tree.span(value));
            }
        }
        let class = self.waiting_class(Waiting::Awaitable);
        self.tree.exprs[object.index()] = Expr::Name(class);
        let returns = returns.expect("it has a type");
        self.tree.exprs[returns.index()] = Expr::Item { object, index: result };
        Ok(Some(returns))
    }

    /// Reports a decorator for a `with` on a function that isn't made for it.
    pub(super) fn check_managers(&self, number: u32) -> Result<()> {
        let code = &self.tree.functions[number as usize];
        let (right, wrong) = match code.remarks {
            Remarks { is_manager: true, is_async: true, .. } => ("asynccontextmanager", "contextmanager"),
            Remarks { is_async_manager: true, is_async: false, .. } => ("contextmanager", "asynccontextmanager"),
            Remarks { is_async_manager: true, .. } if !code.yields => {
                let title = format!("`{}` has `@asynccontextmanager`, but no `yield`", self.tree.name(code.name));
                let help = "the block of an `async with` runs where the `yield` is";
                return fail(title, self.tree.name_span(code.name), help);
            }
            _ => return Ok(()),
        };
        let title = format!("`@{wrong}` doesn't work for this function");
        let problem = Diagnostic::new("E0203", title, self.tree.name_span(code.name), "");
        Err(Box::new(problem.help(format!("it needs `@{right}` from `contextlib`"))))
    }

    /// `@asynccontextmanager`: what this function gives becomes a part of an object for `async with`.
    /// So `f` returns `_AsyncManager(g(...))`, and `g` has the code.
    pub(super) fn managed(&mut self, number: u32) -> Result<()> {
        let code = self.tree.functions[number as usize];
        let (name, at) = (code.name, code.name.at);
        let item = code.returns.and_then(|returns| match self.tree[returns] {
            Expr::Item { index, .. } => match self.tree[index] {
                Expr::Tuple(types) => Some(self.tree.items[types.start as usize]),
                _ => Some(index),
            },
            _ => None,
        });
        if code.generic.is_some() || item.is_none() && code.returns.is_some() {
            let what = "`@asynccontextmanager` for this function is";
            let problem = Diagnostic::unsupported(what, self.tree.name_span(name));
            return Err(Box::new(problem.help("it has to say that it returns an `AsyncIterator[...]`")));
        }
        let hidden = Name { sym: self.tree.symbols.fresh(self.tree.name(name)), at };
        self.tree.functions[number as usize].name = hidden;

        let made = self.start_made(name.sym, at);
        let number = made.number;
        let library = self.source.module("contextlib").expect("the decorator comes from there");
        let class = self.of_library(library, "_AsyncManager");
        let object = self.add(Expr::Name(class), at);
        let returns = item.map(|index| self.add(Expr::Item { object, index }, at));
        let exprs = self.tree.exprs.len() as u32;
        let mut params = self.tree.params(&code).to_vec();
        let args = self.passes_params(&mut params, at);
        let call = match code.class.is_some() && code.kind != MethodKind::Static {
            true => Expr::Method { name: hidden.sym, args },
            false => Expr::Call { callee: hidden.sym, args },
        };
        let generator = self.add(call, at);
        let value = self.call_with(class, &[generator], at);
        let id = self.open();
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &params, object, exprs, code.class.map(|_| code.kind));
        let function = &mut self.tree.functions[number as usize];
        (function.returns, function.header) = (returns, code.header);
        function.remarks.is_async_manager = true;
        Ok(())
    }

    /// The type that a class belongs to because of its methods, even if it doesn't say so.
    pub(super) fn base_by_methods(&mut self, first: u32) -> Option<(Name, ExprId)> {
        let methods = &self.tree.functions[first as usize..];
        let find = |name| methods.iter().find(|method| method.name.sym == name).map(|method| (method.name, method));
        let (kind, name, ty) = if let Some((name, method)) = find(Sym::AWAIT) {
            let result = method.returns?;
            match (self.tree[result], method.remarks.is_async) {
                (_, true) => (Waiting::Awaitable, name, result),
                (Expr::Item { index, .. }, false) => (Waiting::Awaitable, name, index),
                _ => return None,
            }
        } else {
            let (name, method) = find(Sym::ASYNC_NEXT).filter(|_| find(Sym::ASYNC_ITER).is_some())?;
            let result = method.returns?;
            match (self.tree[result], method.remarks.is_async) {
                (_, true) => (Waiting::AsyncIterator, name, result),
                (Expr::Item { index, .. }, false) => (Waiting::AsyncIterator, name, index),
                _ => return None,
            }
        };
        let class = self.waiting_class(kind);
        Some((Name { sym: class, at: name.at }, ty))
    }

    pub(super) fn is_async(&self) -> bool {
        self.in_function && self.waits.is_async
    }

    /// Notes a `return` with a value. The one of an asynchronous generator can't have any.
    pub(super) fn returns_value(&mut self) {
        self.waits.returns = true;
    }

    /// Reports `return value` next to `yield` in an `async def`.
    pub(super) fn check_async_generator(&self, body: StmtId) -> Result<()> {
        if !self.waits.is_async || !self.yields || !self.waits.returns {
            return Ok(());
        }
        let has_value = |stmt: &Stmt| matches!(stmt.kind, StmtKind::Return(Some(_)));
        let at = self.tree.stmts[body.0 as usize..].iter().position(has_value).map_or(body.0, |at| body.0 + at as u32);
        fail("a `return` next to `yield` in an `async def` can't have a value", self.tree.stmt_span(StmtId(at)), "")
    }

    fn needs_async(&self, name: &str, span: Span) -> Result<()> {
        if self.is_async() {
            return Ok(());
        }
        let problem = Diagnostic::new("E0102", format!("`{name}` only works inside an `async def`"), span, "");
        Err(Box::new(match self.in_function && self.lexer.snippet(self.header_start()) == "def" {
            true => problem.fix(
                "make the function around it one; whoever calls it needs an `await` then",
                vec![(self.header_start().before(), "async ".into())],
            ),
            false => problem.help("`asyncio.run(main())` runs an `async def main()` from the outside"),
        }))
    }

    /// The word `def` of the function around this point, unless that is a `lambda`.
    fn header_start(&self) -> Span {
        Span::new(self.waits.def, self.waits.def + 3)
    }

    /// The `async` before a `for` of a comprehension, if there is one.
    pub(super) fn starts_async_part(&mut self) -> Result<bool> {
        if self.is(Kind::Async) {
            self.needs_async("async for", Span::new(self.tok.lo, self.ahead.hi))?;
        }
        Ok(self.eat(Kind::Async))
    }

    /// Reports a `yield` in a comprehension, and a generator that would have to wait. What the first
    /// `for` goes over is computed outside of it.
    pub(super) fn check_pauses(&self, exprs: std::ops::Range<usize>, first: Span, gives: Gives) -> Result<()> {
        let pauses = exprs.filter_map(|index| match self.tree.exprs[index] {
            Expr::Pause { how, .. } => Some((how, self.tree.expr_spans[index])),
            _ => None,
        });
        let is_first = |span: Span| first.lo <= span.lo && span.hi <= first.hi;
        let is_own = |&(how, span): &(Pause, Span)| !is_first(span) || how == Pause::Items && span.lo == first.lo;
        for (how, span) in pauses.filter(is_own) {
            if matches!(how, Pause::Yield | Pause::From) {
                return fail("`yield` doesn't work inside a comprehension", span, "");
            }
            if matches!(gives, Gives::Each(_)) {
                let problem = Diagnostic::unsupported("a generator expression that has to wait is", span);
                return Err(Box::new(problem.help("`[...]` makes a list, which can wait for its items")));
            }
        }
        Ok(())
    }

    /// `await value`
    pub(super) fn awaited(&mut self) -> Result<ExprId> {
        self.needs_async("await", self.span())?;
        let word = self.advance();
        let value = self.primary()?;
        Ok(self.awaiting(value, word.lo))
    }

    /// The value that something gives once it is done.
    pub(super) fn awaiting(&mut self, value: ExprId, lo: u32) -> ExprId {
        self.add(Expr::Pause { how: Pause::Await, value }, lo)
    }

    /// The value of `a, b = await gather(...)`: each result can have a type of its own.
    pub(super) fn gather_apart(&mut self, value: ExprId) {
        let Expr::Pause { how: Pause::Await, value: call } = self.tree[value] else { return };
        let Expr::Call { callee, args } = self.tree[call] else { return };
        let is_plain = |arg: &Arg| arg.name.is_some() || !matches!(self.tree[arg.value], Expr::Spread(_));
        if !self.tree.args[args.range()].iter().all(is_plain) || !self.is_from(callee, "asyncio", "gather") {
            return;
        }
        let file = self.source.module("asyncio").expect("the function comes from there");
        let callee = self.of_library(file, "_gather_apart");
        self.tree.exprs[call.index()] = Expr::Call { callee, args };
    }

    /// The items of an `async for`.
    pub(super) fn async_items(&mut self, items: ExprId, lo: u32) -> ExprId {
        self.add(Expr::Pause { how: Pause::Items, value: items }, lo)
    }

    /// What is on the right side of an `=`, which can be a `yield` without parentheses.
    pub(super) fn right_side(&mut self) -> Result<ExprId> {
        if self.is(Kind::Yield) { self.yielded() } else { self.expression_list() }
    }

    /// `yield value` or `yield from items`, where somebody uses what that gives back.
    pub(super) fn yielded(&mut self) -> Result<ExprId> {
        self.can_yield()?;
        self.waits.listens = true;
        let word = self.advance();
        if self.ends_yield() {
            let value = self.add(Expr::NoneValue, word.lo);
            return Ok(self.add(Expr::Pause { how: Pause::Yield, value }, word.lo));
        }
        let (how, value) = match self.is(Kind::From) {
            true if self.waits.is_await => (Pause::Await, self.yields_from()?),
            true => (Pause::From, self.yields_from()?),
            false => (Pause::Yield, self.expression_list()?),
        };
        self.gives_loop_nothing(how, value)?;
        Ok(self.add(Expr::Pause { how, value }, word.lo))
    }

    /// `yield value`, or `yield from items`, which is a loop that does the same with each item.
    pub(super) fn yield_statement(&mut self) -> Result<()> {
        self.can_yield()?;
        let id = self.open();
        let word = self.advance();
        if !self.is(Kind::From) {
            let value = if self.ends_yield() { self.add(Expr::NoneValue, word.lo) } else { self.expression_list()? };
            self.gives_loop_nothing(Pause::Yield, value)?;
            self.close(id, StmtKind::Yield(value));
            return Ok(());
        }
        let items = self.yields_from()?;
        if self.waits.is_await {
            let value = self.awaiting(items, word.lo);
            self.close(id, StmtKind::Expr(value));
            return Ok(());
        }
        self.give_each(id, items, Span::new(word.lo, self.last));
        Ok(())
    }

    /// Reports a `yield value` in an `__await__`, which hands something to the event loop.
    fn gives_loop_nothing(&self, how: Pause, value: ExprId) -> Result<()> {
        if self.waits.is_await && how == Pause::Yield && !matches!(self.tree[value], Expr::NoneValue) {
            return unsupported("a `yield` with a value in an `__await__` is", self.tree.span(value));
        }
        Ok(())
    }

    fn can_yield(&mut self) -> Result<()> {
        if !self.in_function {
            return fail("`yield` only works inside a function", self.span(), "");
        }
        self.yields = true;
        Ok(())
    }

    fn ends_yield(&self) -> bool {
        matches!(self.tok.kind, Kind::Newline | Kind::End | Kind::Semicolon | Kind::CloseParen | Kind::Assign)
    }

    fn yields_from(&mut self) -> Result<ExprId> {
        if self.waits.is_async {
            let problem = Diagnostic::new("E0102", "`yield from` doesn't work in an `async def`", self.span(), "");
            return Err(Box::new(problem.help("use `async for item in items:` with a `yield item`")));
        }
        self.advance();
        self.expression()
    }

    /// `Generator[int, str, bool]`, `Coroutine[Any, Any, int]` and the like: the class of the
    /// library with the types that matter to it.
    pub(super) fn waiting_type(&mut self, kind: Waiting, object: ExprId, index: ExprId, lo: u32) -> ExprId {
        let parts = self.tree.each_type(index);
        let says_nothing = |this: &Self, ty: ExprId| matches!(this.tree[ty], Expr::NoneValue | Expr::Name(Sym::ANY));
        let parts = match (kind, &parts[..]) {
            (Waiting::Generator, [item, rest @ ..]) if rest.len() < 3 => {
                let mut all = vec![*item];
                for part in rest.iter().copied().map(Some).chain([None, None]).take(2) {
                    let part = part.filter(|&part| !says_nothing(self, part));
                    all.push(part.unwrap_or_else(|| self.add(Expr::NoneValue, lo)));
                }
                all
            }
            (Waiting::Coroutine, &[_, _, result]) => vec![result],
            (Waiting::AsyncGenerator, &[item]) => vec![item, self.add(Expr::NoneValue, lo)],
            (Waiting::AsyncGenerator, &[item, sent]) if says_nothing(self, sent) => {
                vec![item, self.add(Expr::NoneValue, lo)]
            }
            (_, parts) => parts.to_vec(),
        };
        let class = self.waiting_class(kind);
        self.tree.exprs[object.index()] = Expr::Name(class);
        let index = match parts[..] {
            [only] => only,
            _ => {
                let start = self.tree.items.len() as u32;
                self.tree.items.extend(&parts);
                self.add(Expr::Tuple(List { start, len: parts.len() as u32 }), lo)
            }
        };
        self.add(Expr::Item { object, index }, lo)
    }

    /// The class of the library that a type for code that waits stands for.
    pub(super) fn waiting_class(&mut self, kind: Waiting) -> Sym {
        let name = self.tree.symbols.known(kind.class());
        self.meaning_in(Source::FUNCTIONS, name)
    }
}

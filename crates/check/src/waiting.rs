//! Code that stops and goes on later: generators that somebody talks to, and coroutines.
//!
//! A call of such a function runs nothing of it. It makes an object of a class of the library,
//! which has types for all that goes in and comes out.

use crate::generators::{Iteration, Start};
use crate::walk::Checker;
use crate::{Ty, Types};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{Expr, ExprId, Function, Item, Param, Pause, Protocol, Sym, Tree, TypeParam};

/// The classes of the library whose objects are such code.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Waiting {
    Iterator,
    Generator,
    Coroutine,
    /// An `async def` with a `yield`.
    AsyncGenerator,
}

impl Waiting {
    const ALL: [Waiting; 4] = [Waiting::Iterator, Waiting::Generator, Waiting::Coroutine, Waiting::AsyncGenerator];

    fn name(self) -> &'static str {
        match self {
            Waiting::Iterator => "Iterator",
            Waiting::Generator => "Generator",
            Waiting::Coroutine => "Coroutine",
            Waiting::AsyncGenerator => "AsyncGenerator",
        }
    }
}

/// What goes into such an object and comes out of it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Waits {
    pub kind: Waiting,
    /// What it gives whenever it stops.
    pub item: Ty,
    /// What somebody can send it when it goes on.
    pub sent: Ty,
    /// What it returns in the end.
    pub result: Ty,
    /// What `yield` gives, which is something else than `item` if the event loop gets that.
    pub given: Ty,
}

impl Checker<'_, '_> {
    /// Finds the classes of the library for such objects, and what the program made of them.
    pub(crate) fn find_waiting(&mut self) {
        let tree = self.tree;
        let own = &tree.classes[..tree.prelude.classes as usize];
        let wait = own.iter().position(|class| tree.name(class.name) == "Wait");
        let wait = wait.map_or(Ty::None, |class| self.out.known.maybe_object(class as u16));
        for kind in Waiting::ALL {
            let class = own.iter().find(|class| tree.name(class.name) == kind.name());
            let Some(generic) = class.and_then(|class| class.generic) else { continue };
            self.waiting.push((kind, generic));
            for item in self.lessons.instances.of(generic) {
                let (Item::Class(class), Some(types)) = (item, self.lessons.instances.types(item)) else { continue };
                let waits = match (kind, types) {
                    (Waiting::Iterator, &[item]) => Waits { kind, item, sent: Ty::None, result: Ty::None, given: item },
                    (Waiting::Generator, &[item, sent, result]) => Waits { kind, item, sent, result, given: item },
                    (Waiting::Coroutine, &[result]) => Waits { kind, item: wait, sent: Ty::None, result, given: wait },
                    (Waiting::AsyncGenerator, &[given, sent]) => {
                        Waits { kind, item: wait, sent, result: Ty::None, given }
                    }
                    _ => continue,
                };
                self.out.known.waits.insert(class as u16, waits);
            }
        }
    }

    /// An `Iterator` that a value can be, if somebody asks for a `Generator`. Its objects don't know
    /// whether a function with a `yield` made them.
    pub(crate) fn may_generate(&self, ty: Ty, wanted: u16) -> Option<Ty> {
        let name = |class: u16| {
            let class = self.tree.classes[class as usize].name;
            self.source.is_built_in(self.tree.name_span(class)).then(|| self.tree.name(class))
        };
        let above = match name(wanted)? {
            "Generator" => "Iterator",
            "AsyncGenerator" => "AsyncIterator",
            _ => return None,
        };
        let is_it = |&ty: &Ty| match ty {
            Ty::Each(_) => above == "Iterator",
            _ => self.out.known.class_number(ty).is_some_and(|class| name(class) == Some(above)),
        };
        self.out.known.alternatives(ty).into_iter().find(is_it)
    }

    /// Something that gives an `int` in the end can stand where one is wanted that gives an `Any`.
    /// So the classes for that are below each other like what they give.
    pub(crate) fn note_wider_results(&mut self) {
        let tree = self.tree;
        let own = &tree.classes[..tree.prelude.classes as usize];
        let generics = own.iter().filter(|class| matches!(tree.name(class.name), "Awaitable" | "Coroutine"));
        for generic in generics.filter_map(|class| class.generic) {
            let instances = self.lessons.instances.of(generic).filter_map(|item| {
                let Item::Class(class) = item else { return None };
                Some((class as u16, *self.lessons.instances.types(item)?.first()?))
            });
            let instances: Vec<(u16, Ty)> = instances.filter(|instance| instance.1 != Ty::Unknown).collect();
            let known = &self.out.known;
            let below = |wider: Ty| {
                let narrower = instances.iter().filter(move |narrow| narrow.1 != wider && known.fits(narrow.1, wider));
                narrower.flat_map(|narrow| known.family(narrow.0)).collect::<Vec<u16>>()
            };
            let more: Vec<(u16, Vec<u16>)> = instances.iter().map(|&(class, gives)| (class, below(gives))).collect();
            for (class, more) in more {
                let below = &mut self.out.known.classes[class as usize].below;
                more.into_iter().filter(|&other| other != class).for_each(|other| {
                    if !below.contains(&other) {
                        below.push(other);
                    }
                });
            }
        }
    }

    /// Whether a class can have `None` for a type. What a generator is sent and what a task returns
    /// is often nothing. The same goes for a protocol whose methods return it as it is.
    pub(crate) fn can_give_nothing(&self, generic: u32) -> bool {
        let tree = self.tree;
        if let Item::Class(class) = tree.generics[generic as usize].item
            && tree.classes[class as usize].protocol != Protocol::No
            && self.only_returns(class, &tree.generics[generic as usize].params)
        {
            return true;
        }
        let own = &tree.classes[..tree.prelude.classes as usize];
        let mut above = own.iter().find(|class| class.generic == Some(generic));
        while let Some(class) = above {
            if self.waiting.iter().any(|waiting| Some(waiting.1) == class.generic)
                || matches!(tree.name(class.name), "Awaitable" | "AsyncIterable" | "AsyncContextManager")
            {
                return true;
            }
            above = class.base.and_then(|base| own.iter().find(|class| class.name.sym == base.sym));
        }
        false
    }

    /// Whether type parameters are nothing but the whole results of the methods of a class.
    fn only_returns(&self, class: u32, params: &[TypeParam]) -> bool {
        let tree = self.tree;
        let of = &tree.classes[class as usize];
        let mut methods = tree.functions[of.methods.0 as usize..of.methods.1 as usize].iter();
        let is_mentioned = |param: &Param| param.ty.is_some_and(|ty| tree.mentions(ty, params));
        !tree.params[of.fields.range()].iter().any(is_mentioned)
            && methods.all(|method| {
                let is_whole = |ty: ExprId| matches!(tree[ty], Expr::Name(_)) || !tree.mentions(ty, params);
                !tree.params(method).iter().any(is_mentioned) && method.returns.is_none_or(is_whole)
            })
    }

    /// The class of such an object. The next look has it if this one doesn't.
    pub(crate) fn waiting_with(&mut self, span: Span, kind: Waiting, types: Vec<Ty>) -> Ty {
        match self.waiting.iter().find(|class| class.0 == kind) {
            Some(&(_, generic)) => self.class_with(span, generic, types),
            None => Ty::Unknown,
        }
    }

    /// What a call of a function returns that says it returns this.
    pub(crate) fn returned_object(&mut self, function: &Function, returns: Option<Ty>) -> Option<Ty> {
        let span = self.tree.name_span(function.name);
        if let (true, None, Some(Ty::Each(_))) = (function.makes_manager(), function.returns, returns) {
            let item = self.out.known.item(returns?)?;
            return Some(self.manager_with(span, item));
        }
        if !function.remarks.is_async {
            return returns;
        }
        if function.yields {
            let returns = returns?;
            let given = match returns {
                // Nobody wrote a type down, so all that is known is what its `yield`s give.
                Ty::Each(_) if function.returns.is_none() => self.out.known.item(returns),
                _ => self.async_item(returns).filter(|_| self.waits(returns).is_none()),
            };
            return Some(
                given.map_or(returns, |given| self.waiting_with(span, Waiting::AsyncGenerator, vec![given, Ty::None])),
            );
        }
        Some(self.waiting_with(span, Waiting::Coroutine, vec![returns?]))
    }

    /// The object for `async with` that a function makes of its generator with these items.
    fn manager_with(&mut self, span: Span, item: Ty) -> Ty {
        let tree = self.tree;
        let own = &tree.classes[..tree.prelude.classes as usize];
        let class = own.iter().find(|class| tree.name(class.name) == "AsyncManager");
        class.and_then(|class| class.generic).map_or(Ty::Unknown, |of| self.class_with(span, of, vec![item]))
    }

    /// The type of the items that `AsyncIterator[...]` or `AsyncIterable[...]` stands for.
    fn async_item(&self, ty: Ty) -> Option<Ty> {
        let Ty::Class(class) = ty else { return None };
        let generic = self.tree.classes.get(class as usize).and_then(|class| class.generic);
        let name = generic.map(|_| self.tree.name(self.tree.classes[class as usize].name));
        let types = self.lessons.instances.types(Item::Class(class.into()))?;
        types.first().copied().filter(|_| matches!(name, Some("AsyncIterator" | "AsyncIterable")))
    }

    /// A generator that nobody can send anything, and that returns nothing, is as good as one
    /// that only gives items: a loop over it can have its code in it. That isn't so if it uses what
    /// a `yield` gives back.
    pub(crate) fn in_place_if_quiet(&mut self, function: &Function, returns: Ty) -> Ty {
        match self.waits(returns) {
            Some(Waits { kind: Waiting::Generator, item, sent: Ty::None, result: Ty::None, .. })
                if !function.remarks.is_async && !function.remarks.talks =>
            {
                self.out.known.each_of(item)
            }
            None if function.yields && function.remarks.talks => match self.out.known.item(returns) {
                Some(item) if matches!(returns, Ty::Each(_)) => {
                    self.waiting_with(self.tree.name_span(function.name), Waiting::Iterator, vec![item])
                }
                _ => returns,
            },
            _ => returns,
        }
    }

    /// Reports `return value` in a generator whose type has no place for that.
    pub(crate) fn returns_from_iterator(&mut self, value: ExprId) {
        let found = self.expr(value);
        let what = "a `return` with a value in a function that promises an `Iterator[...]` is";
        let problem = Diagnostic::unsupported(what, self.tree.span(value));
        let function = &self.tree.functions[self.current.expect("a `return` is in a function") as usize];
        let item = self.wanted_item().map(|item| self.out.known.name(item));
        self.report(match (function.returns, item) {
            (Some(declared), Some(item)) if self.out.known.is_complete(found) => {
                let ty = format!("Generator[{item}, None, {}]", self.out.known.name(found));
                let fix = "say what it returns; import `Generator` from `collections.abc`";
                problem.fix(fix, vec![(self.tree.span(declared), ty)])
            }
            _ => problem.help("`Generator[int, None, str]` gives numbers, and returns a text in the end"),
        });
    }

    /// What such an object is about.
    pub(crate) fn waits(&self, ty: Ty) -> Option<Waits> {
        let Ty::Class(class) = ty else { return None };
        self.out.known.waits.get(&class).copied()
    }

    /// The same for the current function, if a call of it makes one.
    pub(crate) fn own_waits(&self) -> Option<Waits> {
        let current = self.current?;
        let code = &self.tree.functions[current as usize];
        self.waits(self.out.signatures[current as usize].returns?).filter(|_| code.yields || code.remarks.is_async)
    }

    /// Whether the current function has a `yield`, and its type says nothing about a result.
    pub(crate) fn only_gives_items(&self) -> bool {
        let yields = self.current.is_some_and(|current| self.tree.functions[current as usize].yields);
        yields && self.own_waits().is_none_or(|waits| waits.kind == Waiting::Iterator)
    }

    /// What `return` has to give in the current function.
    pub(crate) fn promised(&self, returns: Ty) -> Ty {
        let code = self.current.map(|current| &self.tree.functions[current as usize]);
        match self.own_waits() {
            Some(waits) => waits.result,
            None if code.is_some_and(|code| code.remarks.is_async) => Ty::Unknown,
            None => returns,
        }
    }

    /// What `yield` has to give in the current function.
    pub(crate) fn wanted_item(&self) -> Option<Ty> {
        let returns = self.out.signatures[self.current? as usize].returns?;
        match returns {
            Ty::Each(_) => self.out.known.item(returns),
            _ => self.own_waits().map(|waits| waits.given),
        }
    }

    /// `yield value`, `yield from items` and `await value`, where somebody uses what comes back.
    pub(crate) fn pause(&mut self, id: ExprId, how: Pause, value: ExprId) -> Ty {
        self.forget_fleeting();
        self.note_pause(id);
        match how {
            Pause::Yield => {
                self.check_yield(value);
                match self.own_waits() {
                    Some(waits) if waits.kind != Waiting::Iterator => waits.sent,
                    _ if self.clues.is_some() => Ty::Unknown,
                    _ => self.nothing_sent(id),
                }
            }
            Pause::From => self.yield_from(id, value),
            Pause::Await => self.await_value(id, value),
            Pause::Items => match self.async_items(id, value) {
                Ty::Unknown => Ty::Unknown,
                item => self.out.known.each_of(item),
            },
        }
    }

    /// Reports a use of what `yield` gives back where that is always `None`.
    fn nothing_sent(&mut self, id: ExprId) -> Ty {
        let what = "using what `yield` gives back in a function that promises an `Iterator[...]` is";
        let problem = Diagnostic::unsupported(what, self.tree.span(id));
        self.report(problem.help("`Generator[int, str]` gives numbers, and its `send` takes texts"));
        Ty::Unknown
    }

    /// `yield from items`: gives all of them, and has the value that they return.
    fn yield_from(&mut self, id: ExprId, items: ExprId) -> Ty {
        let found = self.value(items);
        if let Some(waits) = self.waits(found) {
            self.goes_on(id, found);
            self.fits_item(items, waits.item);
            if let (Some(own), true) = (self.own_waits(), waits.kind == Waiting::Generator)
                && !self.out.known.fits(own.sent, waits.sent)
            {
                let known = &self.out.known;
                let title = format!("`{}` takes `{}`", known.name(found), known.name(waits.sent));
                let label = format!("but this generator can be sent `{}`", known.name(own.sent));
                self.report(Diagnostic::new("E0201", title, self.tree.span(items), label));
            }
            return waits.result;
        }
        let item = self.items(items);
        self.fits_item(items, item);
        if self.clues.is_some() { Ty::Unknown } else { Ty::None }
    }

    /// Reports items that the current function doesn't promise.
    fn fits_item(&mut self, items: ExprId, found: Ty) {
        if let (Some(current), true) = (self.current, self.clues.is_some()) {
            let each = self.out.known.each_of(found);
            self.note_result(&self.tree.functions[current as usize], each, self.tree.span(items));
        }
        let wanted = self.wanted_item().unwrap_or(Ty::Unknown);
        if !self.out.known.fits(found, wanted) {
            let known = &self.out.known;
            let title = format!("this has items of the type `{}`", known.name(found));
            let label = format!("the function promises `{}`", known.name(wanted));
            self.report(Diagnostic::new("E0201", title, self.tree.span(items), label));
        }
    }

    /// Reports a statement that makes a coroutine which nobody waits for.
    pub(crate) fn check_awaited(&mut self, id: ExprId, ty: Ty) {
        let is_call = matches!(self.tree[id], Expr::Call { .. } | Expr::Method { .. });
        if !is_call || !self.is_coroutine(ty) {
            return;
        }
        let text = self.source.snippet(self.tree.span(id));
        let title = "nobody waits for this coroutine, so its code never runs";
        let problem = Diagnostic::new("E0306", title, self.tree.span(id), "");
        self.report(match self.can_wait() {
            true => problem.fix("wait for it", vec![(self.tree.span(id).before(), "await ".into())]),
            false => problem.help(format!("`asyncio.run({text})` runs it from the outside")),
        });
    }

    fn is_coroutine(&self, ty: Ty) -> bool {
        self.waits(ty).is_some_and(|waits| waits.kind == Waiting::Coroutine)
    }

    /// Whether `await` works at this point.
    fn can_wait(&self) -> bool {
        self.current.is_some_and(|current| self.tree.functions[current as usize].remarks.is_async)
    }

    /// Says that an `await` is missing, if that is why a value has the wrong type.
    pub(crate) fn explain_await(&self, problem: Diagnostic) -> Diagnostic {
        let (tree, at) = (self.tree, problem.main.span);
        let is_about = problem.title.contains(" `Coroutine[") && !problem.title.starts_with("expected a `Coroutine[");
        if !is_about || problem.help.as_ref().is_some_and(|help| !help.edits.is_empty()) {
            return problem;
        }
        let is_near = |id: &ExprId| {
            let span = tree.span(*id);
            // An attribute is what stands after the dot.
            let is_inside = at.lo <= span.lo && span.hi <= at.hi;
            (is_inside || span.hi + 1 == at.lo) && self.is_coroutine(self.out.types[id.index()])
        };
        let near: Vec<ExprId> =
            (ExprId::PLACEHOLDER.index() + 1..tree.exprs.len()).map(ExprId::new).filter(is_near).collect();
        let call = near.iter().rfind(|&&id| matches!(tree[id], Expr::Call { .. } | Expr::Method { .. }));
        match (call, near.is_empty()) {
            (_, true) => problem,
            (Some(&call), _) if self.can_wait() => {
                let span = tree.span(call);
                let next = self.source.snippet(Span::new(span.hi, span.hi + 1));
                let edits = match next {
                    "." | "[" | "(" => vec![(span.before(), "(await ".into()), (span.after(), ")".into())],
                    _ => vec![(span.before(), "await ".into())],
                };
                problem.fix("`await` gives what it returns", edits)
            }
            _ => problem.help("`await` gives what a coroutine returns"),
        }
    }

    /// Says that an argument is a function whose result fits, and nobody has called it, or a list
    /// where each item should be an argument.
    pub(crate) fn explain_argument(&self, value: ExprId, problem: Diagnostic) -> Diagnostic {
        let known = &self.out.known;
        let ty = self.out.types[value.index()];
        if known.item(ty).is_some_and(|item| self.is_coroutine(item)) {
            return problem.fix("pass each item on its own", vec![(self.tree.span(value).before(), "*".into())]);
        }
        let returned = match known.class_number(ty) {
            Some(class) => known.callee(class).map(|callee| callee.returns),
            None => known.signed(ty).map(|signed| signed.returns),
        };
        match returned {
            Some(returned) if known.taken_count(ty) == 0 && self.is_coroutine(returned) => {
                problem.fix("call it", vec![(self.tree.span(value).after(), "()".into())])
            }
            _ => problem,
        }
    }

    /// `await value`
    fn await_value(&mut self, id: ExprId, value: ExprId) -> Ty {
        let found = self.value(value);
        if found == Ty::Unknown {
            return Ty::Unknown;
        }
        if let Some(result) = self.awaited_result(found) {
            self.waits_for(id, found);
            return result;
        }
        let title = format!("`await` can't wait for {}", self.a(found));
        let problem = Diagnostic::new("E0201", title, self.tree.span(value), "");
        self.report(match self.tree[value] {
            Expr::Call { .. } | Expr::Method { .. } => problem.help("only what an `async def` returns can wait"),
            _ => self.explain_argument(value, problem),
        });
        Ty::Unknown
    }

    /// Says how an `Iterator` gets a method that only a `Generator` has.
    pub(crate) fn only_for_generators(&self, span: Span, name: &str, ty: Ty) -> Option<Diagnostic> {
        let item = match self.waits(ty) {
            Some(waits) if waits.kind == Waiting::Iterator => waits.item,
            None if matches!(ty, Ty::Each(_)) => self.out.known.item(ty)?,
            _ => return None,
        };
        let types = match name {
            "send" => format!("{}, int", self.out.known.name(item)),
            "close" | "throw" => self.out.known.name(item),
            _ => return None,
        };
        let title = format!("{} has no attribute `{name}`", self.a(ty));
        let problem = Diagnostic::new("E0303", title, span, "");
        Some(
            problem
                .help(format!("a function with `yield` that promises a `Generator[{types}]` returns one that has it")),
        )
    }

    /// What `async for` gives that goes over a value.
    fn async_items(&mut self, id: ExprId, value: ExprId) -> Ty {
        let found = self.value(value);
        let (Ty::Class(class), Some((_, iter))) = (found, self.out.known.special(found, Sym::ASYNC_ITER)) else {
            if found != Ty::Unknown {
                self.no_async_items(value, found);
            }
            return Ty::Unknown;
        };
        self.note_calls(id, class, Sym::ASYNC_ITER, iter);
        let by = self.out.signatures[iter as usize].returns.unwrap_or(Ty::None);
        let next = self.out.known.special(by, Sym::ASYNC_NEXT);
        let (Ty::Class(by), Some((_, next))) = (by, next) else {
            if by != Ty::Unknown {
                let title = format!("`__aiter__` returns {}, which has no `__anext__`", self.a(by));
                let name = self.tree.functions[iter as usize].name;
                self.report(Diagnostic::new("E0201", title, self.tree.name_span(name), ""));
            }
            return Ty::Unknown;
        };
        self.out.iterators.insert(id, Iteration { start: Start::Method(class, Sym::ASYNC_ITER), by: Some(by) });
        for below in self.out.known.family(by).collect::<Vec<u16>>() {
            self.goes_on(id, Ty::Class(below));
        }
        if let Some(waits) = self.waits(Ty::Class(by)) {
            return waits.given;
        }
        // The loop handles the `StopAsyncIteration` at the end.
        self.tries += 1;
        self.note_calls(id, by, Sym::ASYNC_NEXT, next);
        let returns = self.out.signatures[next as usize].returns.unwrap_or(Ty::Unknown);
        self.waits_for(id, returns);
        self.tries -= 1;
        self.awaited_result(returns).unwrap_or(Ty::Unknown)
    }

    #[cold]
    fn no_async_items(&mut self, value: ExprId, found: Ty) {
        let title = format!("`async for` can't go over {}", self.a(found));
        let problem = Diagnostic::new("E0203", title, self.tree.span(value), "");
        let is_plain = self.out.known.item(found).is_some() || self.out.known.special(found, Sym::ITER).is_some();
        self.report(match is_plain {
            true => problem.help("a loop without `async` can"),
            false => problem.help("its class needs the methods `__aiter__` and `__anext__`"),
        });
    }

    /// What `await` gives for an object that can be waited for.
    pub(crate) fn awaited_result(&self, object: Ty) -> Option<Ty> {
        let Ty::Class(_) = object else { return None };
        match self.waits(object) {
            Some(waits) => (waits.kind == Waiting::Coroutine).then_some(waits.result),
            None => {
                let (_, method) = self.out.known.special(object, Sym::FINAL_VALUE)?;
                Some(self.out.signatures[method as usize].returns.unwrap_or(Ty::None))
            }
        }
    }

    /// Notes what waiting for an object calls. It can be a coroutine even if its type says less.
    fn waits_for(&mut self, id: ExprId, object: Ty) {
        let Ty::Class(class) = object else { return };
        let family: Vec<u16> = self.out.known.family(class).collect();
        for below in family {
            self.goes_on(id, Ty::Class(below));
            let Some(method) = self.out.known.own_await(self.tree, below) else { continue };
            self.note_calls(id, below, Sym::AWAIT, method);
            if let Some(gives) = self.out.signatures[method as usize].returns.filter(|&gives| gives != object) {
                self.waits_for(id, gives);
            }
        }
        for name in [Sym::MUST_WAIT, Sym::FINAL_VALUE] {
            if let Some((_, method)) = self.out.known.special(object, name) {
                self.note_calls(id, class, name, method);
            }
        }
    }

    /// Notes that an expression goes on with such an object.
    pub(crate) fn goes_on(&mut self, id: ExprId, object: Ty) {
        let Ty::Class(class) = object else { return };
        if self.waits(object).is_none() {
            return;
        }
        for name in [Sym::BEGIN, Sym::GO_ON, Sym::HAND_ON] {
            if let Some((_, method)) = self.out.known.special(object, name) {
                self.note_calls(id, class, name, method);
            }
        }
    }

    /// Notes all functions whose calls make such an object.
    pub(crate) fn keep_waiting(&mut self) {
        for (number, code) in self.tree.functions.iter().enumerate() {
            let returns = self.out.signatures[number].returns;
            if (code.yields || code.remarks.is_async)
                && let Some(Ty::Class(class)) = returns.filter(|&returns| self.waits(returns).is_some())
            {
                self.out.made.insert(class.into());
                self.out.kept_generators.push((number as u32, class));
            }
        }
    }
}

impl Types {
    /// The functions that run when nobody needs an object any more.
    pub(crate) fn run_at_ends(&self) -> impl Iterator<Item = u32> {
        (0..self.classes.len()).flat_map(|class| self.run_at_end_of(class as u16))
    }

    /// The same for the objects of one class.
    pub(crate) fn run_at_end_of(&self, class: u16) -> impl Iterator<Item = u32> {
        let names = [Sym::GIVE_UP, Sym::LET_GO, Sym::DEL];
        let methods = names.into_iter().filter_map(move |name| self.classes[class as usize].method(name));
        methods.chain(self.weak_end.filter(|_| self.weak.has(class.into())))
    }

    /// Whether others can see when an object of a class goes away.
    pub fn ends(&self, class: u16) -> bool {
        self.weak.has(class.into()) || self.classes[class as usize].method(Sym::DEL).is_some()
    }

    /// The `__await__` that the program has for this class, which isn't that of the library.
    pub fn own_await(&self, tree: &Tree, class: u16) -> Option<u32> {
        let is_own = |method: &u32| !Source::is_library(tree.functions[*method as usize].file as usize);
        self.classes[class as usize].method(Sym::AWAIT).filter(is_own)
    }

    /// Whether the objects of a class are code that stopped.
    pub fn is_waiting(&self, class: u16) -> bool {
        self.waits.contains_key(&class)
    }
}

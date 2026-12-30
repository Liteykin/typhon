//! Functions with `yield`, and objects that give one item after the other.
//!
//! What such a function returns only exists as long as a loop goes over it. So the compiler
//! can put its code right into that loop, and its values never need an object of their own.

use crate::kept::Why;
use crate::narrow::Fact;
use crate::walk::Checker;
use crate::{Ty, Types, Use};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use typhon_base::Diagnostic;
use typhon_syntax::{Builtin, Expr, ExprId, Function, StmtId, StmtKind, Sym, Tree};

/// How a loop goes over an object.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Iteration {
    pub start: Start,
    /// The class of what its `__iter__` returns, which has a `__next__`. For a generator, there
    /// is no such thing.
    pub by: Option<u16>,
}

/// What such a loop calls first.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start {
    /// `__iter__` of an object of this class, or `__reversed__` for `reversed(object)`.
    Method(u16, Sym),
    /// A function of the library, or one with a loop for each type of the value.
    By(u32),
}

/// The calls of generators by where they are, each with the functions that it can mean. The last
/// one was noted last.
#[derive(Default)]
pub(crate) struct Placed(BTreeMap<ExprId, Vec<u32>>);

impl Placed {
    pub fn add(&mut self, id: ExprId, function: u32) {
        let functions = self.0.entry(id).or_default();
        functions.retain(|&known| known != function);
        functions.push(function);
    }

    /// The function that a call means.
    pub fn of(&self, id: ExprId) -> Option<u32> {
        self.0.get(&id)?.last().copied()
    }

    pub fn all(&self) -> impl Iterator<Item = (ExprId, u32)> {
        self.0.iter().flat_map(|(&id, functions)| functions.iter().map(move |&function| (id, function)))
    }

    /// Those in a stretch of expressions.
    pub fn within(&self, exprs: Range<usize>) -> impl Iterator<Item = (ExprId, u32)> {
        // There is no expression with the number 0, but a function without code starts there.
        let start = exprs.start.max(1);
        let inside = self.0.range(ExprId::new(start)..ExprId::new(exprs.end.max(start)));
        inside.flat_map(|(&id, functions)| functions.iter().map(move |&function| (id, function)))
    }
}

/// What was there before a comprehension.
pub(crate) struct Around {
    pub facts: Vec<Fact>,
    pub tries: u32,
}

/// Whether a function is a generator with a `finally` or a `with`.
pub(crate) fn has_last(tree: &Tree, function: &Function) -> bool {
    let has_last =
        |at: u32| matches!(tree[StmtId(at)].kind, StmtKind::Try { last, .. } if last != tree[StmtId(at)].end);
    function.yields && (function.body.0.0..function.body.1.0).any(has_last)
}

impl Checker<'_, '_> {
    /// What a loop over an object gets, if its class has an `__iter__`.
    pub(crate) fn iterate(&mut self, id: ExprId, class: u16, iter: Sym) -> Option<Ty> {
        // It is a loop like one over `range(...)` itself.
        if self.out.known.range == Some(class) {
            return Some(Ty::Int);
        }
        let (_, function) = self.out.known.special(Ty::Class(class), iter)?;
        self.note_calls(id, class, iter, function);
        let returns = self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown);
        let (by, item) = match returns {
            Ty::Each(_) => {
                let kept = self.needs_one_generator(id, class, iter);
                (self.iterators_of(class, iter, kept), self.out.known.item(returns)?)
            }
            Ty::Class(by) => {
                let kept = self.needs_one_generator(id, class, iter).unwrap_or(by);
                let Some(by) = self.iterators_of(class, iter, Some(kept)) else { return Some(Ty::Unknown) };
                let returns = Ty::Class(by);
                let Some((_, next)) = self.out.known.special(returns, Sym::NEXT) else {
                    let name = self.tree.functions[function as usize].name;
                    let of = self.tree.symbols.name(iter);
                    let title = format!("`{of}` returns {}, which has no `__next__`", self.a(returns));
                    self.report(Diagnostic::new("E0201", title, self.tree.name_span(name), ""));
                    return Some(Ty::Unknown);
                };
                // The loop handles the `StopIteration` at the end.
                let raises = !self.is_iterator(by);
                if !raises {
                    self.needs_one_generator(id, class, iter);
                }
                self.tries += raises as u32;
                self.note_calls(id, by, Sym::NEXT, next);
                self.tries -= raises as u32;
                (Some(by), self.out.signatures[next as usize].returns.unwrap_or(Ty::Unknown))
            }
            Ty::Unknown => return Some(Ty::Unknown),
            _ => {
                let name = self.tree.functions[function as usize].name;
                let title = format!("`{}` has to return an iterator", self.tree.symbols.name(iter));
                let problem = Diagnostic::new("E0201", title, self.tree.name_span(name), "");
                self.report(problem.help("either `Iterator[...]`, or an object with a `__next__`"));
                return Some(Ty::Unknown);
            }
        };
        self.out.iterators.insert(id, Iteration { start: Start::Method(class, iter), by });
        Some(item)
    }

    /// The class of what all methods of a class and of those below it with this name return, if
    /// those that are generators make objects of the class `kept`. Without any object, there is
    /// none.
    fn iterators_of(&mut self, class: u16, name: Sym, kept: Option<u16>) -> Option<u16> {
        let functions = self.out.known.implementations(self.tree, class, name);
        let returned = |&function: &u32| match self.out.signatures[function as usize].returns {
            Some(Ty::Each(_)) | None => kept.map(Ty::Class),
            other => other,
        };
        let all: Vec<Ty> = functions.iter().filter_map(returned).collect();
        match self.union_of(&all) {
            Ty::Class(class) => Some(class),
            // The next look has a class for all of them.
            _ if functions.is_empty() => kept,
            _ => None,
        }
    }

    /// The code of a generator goes into the loop, so it has to be clear which one that is. If it
    /// isn't, all of them make an object, and this returns its class.
    pub(crate) fn needs_one_generator(&mut self, id: ExprId, class: u16, name: Sym) -> Option<u16> {
        let functions = self.out.known.implementations(self.tree, class, name);
        let signatures = &self.out.signatures;
        let is_each = |&function: &u32| Types::is_each(signatures[function as usize].returns);
        let generators: Vec<u32> = functions.iter().copied().filter(is_each).collect();
        let is_like = |&own: &u32| {
            let [own, only] = [own, functions[0]].map(|function| &signatures[function as usize]);
            own.returns == only.returns && own.params.iter().skip(1).eq(only.params.iter().skip(1))
        };
        let own = self.out.known.classes[class as usize].method(name);
        if generators.is_empty() || functions.len() == 1 && own.as_ref().is_some_and(is_like) {
            return None;
        }
        generators.into_iter().fold(None, |kept, function| self.keep(id, function, Why::Replaced).or(kept))
    }

    /// Whether a loop has to be told by a function or an object what comes next.
    pub(crate) fn gives_one_by_one(&self, id: ExprId) -> bool {
        if self.out.iterators.contains_key(&id) {
            return true;
        }
        let is_each = matches!(self.out.types[id.index()], Ty::Each(_));
        match self.tree[id] {
            Expr::Comprehension { .. } => is_each,
            Expr::Call { callee, args } if [Builtin::Iter, Builtin::Reversed].map(Sym::of).contains(&callee) => {
                self.tree.args[args.range()].first().is_some_and(|arg| self.gives_one_by_one(arg.value))
            }
            Expr::Call { callee, args } if callee == Sym::of(Builtin::Zip) => {
                self.tree.args[args.range()].iter().any(|arg| self.gives_one_by_one(arg.value))
            }
            Expr::Call { callee, .. } => is_each && callee.builtin().is_none(),
            Expr::Apply(_) => is_each,
            Expr::Attribute { object, .. } | Expr::Item { object, .. } => {
                is_each && matches!(self.out.types[object.index()], Ty::Class(_))
            }
            Expr::Method { args, .. } => {
                let object = self.tree.args[args.start as usize].value;
                is_each && matches!(self.out.types[object.index()], Ty::Class(_) | Ty::Type(_) | Ty::Super(_))
            }
            _ => false,
        }
    }

    /// Whether the loop over `items` has to tell a generator when it ends too early.
    pub(crate) fn is_held(&self, items: ExprId) -> bool {
        self.holds && self.gives_one_by_one(items)
    }

    /// `return items` in a function that returns an iterator.
    pub(crate) fn check_passed_on(&mut self, id: ExprId) {
        self.expr(id);
        let found = self.items(id);
        let current = self.current.expect("the parser only allows `return` in a function");
        let returns = self.out.signatures[current as usize].returns.unwrap_or(Ty::Unknown);
        self.returned = Some(returns);
        if self.clues.is_some() {
            let each = self.out.known.each_of(found);
            self.note_result(&self.tree.functions[current as usize], each, self.tree.span(id));
        }
        let wanted = self.out.known.item(returns).unwrap_or(Ty::Unknown);
        if found != wanted && found != Ty::Unknown && wanted != Ty::Unknown {
            let title = format!("this has items of the type `{}`", self.out.known.name(found));
            let declared = self.tree.functions[current as usize].returns.map(|ty| self.tree.span(ty));
            let promise = format!("the function promises `{}`", self.out.known.name(wanted));
            let problem = Diagnostic::new("E0201", title, self.tree.span(id), "");
            self.report(problem.also(declared.unwrap_or(self.tree.span(id)), promise));
        }
    }

    /// `next(items)` or `next(items, default)`
    pub(crate) fn next_item(&mut self, id: ExprId, items: ExprId, default: Option<ExprId>) -> Ty {
        let item = match self.out.types[items.index()] {
            ty @ Ty::Class(class) if let Some((_, next)) = self.out.known.special(ty, Sym::NEXT) => {
                // A default handles the `StopIteration`.
                self.tries += default.is_some() as u32;
                self.out.has_default |= default.is_some();
                self.note_calls(id, class, Sym::NEXT, next);
                self.tries -= default.is_some() as u32;
                self.out.signatures[next as usize].returns.unwrap_or(Ty::Unknown)
            }
            each @ Ty::Each(_) => {
                self.note_step(id);
                self.out.known.item(each).unwrap_or(Ty::Unknown)
            }
            Ty::Unknown => return Ty::Unknown,
            _ if self.clues.is_some() => {
                self.needs_iterator(items);
                return Ty::Unknown;
            }
            ty => {
                let title = format!("`next` needs an iterator, not {}", self.a(ty));
                self.report(Diagnostic::new("E0201", title, self.tree.span(items), ""));
                return Ty::Unknown;
            }
        };
        let Some(default) = default else {
            self.note_stop();
            return item;
        };
        let found = self.value(default);
        if self.out.known.fits(found, item) || found != Ty::None {
            self.fit(default, item, None);
            return item;
        }
        self.out.known.maybe(item)
    }

    /// Whether the function around this point says that it returns something to go over.
    pub(crate) fn gives_items(&self) -> bool {
        let signature = |function: u32| self.out.signatures[function as usize].returns;
        matches!(self.current.and_then(signature), Some(Ty::Each(_)))
    }

    /// `yield value`
    pub(crate) fn check_yield(&mut self, id: ExprId) {
        let (tree, current) = (self.tree, self.current.expect("the parser only allows `yield` in a function"));
        let found = self.value(id);
        if self.returned.is_none_or(|before| before == Ty::Unknown) {
            self.returned = Some(self.out.known.each_of(found));
        }
        let function = &tree.functions[current as usize];
        if self.clues.is_some() {
            let each = self.out.known.each_of(found);
            self.note_result(function, each, tree.span(id));
        }
        if let (Some(declared), Some(wanted)) = (function.returns, self.wanted_item()) {
            self.same(id, found, wanted, || (Some(declared), "the type of the items is declared here"));
        }
    }

    /// What is special about a function with a `yield`, once all of it was looked at.
    pub(crate) fn check_generator(&mut self, function: &Function) {
        let tree = self.tree;
        let current = self.current.expect("this is about a function");
        let before = if function.remarks.is_async { "Async" } else { "" };
        let found = self.returned.map(|ty| format!("{before}{}", self.out.known.name(ty)));
        let name = tree.name(function.name);
        match (function.returns, self.out.signatures[current as usize].returns) {
            (_, Some(Ty::Each(_) | Ty::Unknown)) => {}
            (_, Some(returns)) if self.waits(returns).is_some() => {}
            (Some(declared), Some(returns)) => {
                let title = format!("`{name}` has a `yield`, so it returns an `{before}Iterator[...]`");
                let label = format!("this is {}", self.a(returns));
                let problem = Diagnostic::new("E0201", title, tree.span(declared), label);
                self.report(match found {
                    Some(found) => problem.safe_fix("say what it gives", vec![(tree.span(declared), found)]),
                    None => problem,
                });
            }
            _ => {
                let problem = Diagnostic::new(
                    "E0204",
                    format!("`{name}` needs a return type"),
                    tree.name_span(function.name),
                    "",
                );
                self.report(match found {
                    Some(found) => problem.fix(
                        format!("it gives one value after the other; import `{before}Iterator` from `collections.abc`"),
                        vec![(function.header.after(), format!(" -> {found}"))],
                    ),
                    None => problem.help(format!("for example, `-> {before}Iterator[int]`")),
                });
            }
        }
        self.check_yields_in_tries(current, function);
        if function.remarks.is_manager {
            self.check_manager(current);
        }
    }

    /// When a loop ends early, Python raises `GeneratorExit` at the `yield`. Usually nobody can
    /// tell, but there are places where only the code of an object can go on after that.
    fn check_yields_in_tries(&mut self, current: u32, function: &Function) {
        if self.own_waits().is_some() {
            return;
        }
        let tree = self.tree;
        let (first, end) = function.body;
        let is_manager = function.remarks.is_manager;
        for at in first.0..end.0 {
            if is_manager {
                // Its `with` always tells it how the block ended.
            } else if let (StmtKind::Leave { .. }, Use::Class(class)) =
                (tree[StmtId(at)].kind, self.out.scope.get(Sym::GENERATOR_EXIT))
            {
                // The manager is told that way that a loop doesn't want more.
                self.out.made.insert(class.into());
            }
        }
        let Some(problem) = (first.0..end.0).find_map(|at| self.trouble_around_yield(StmtId(at), is_manager)) else {
            return;
        };
        if is_manager || !self.can_be_kept(current) {
            return self.report(problem);
        }
        self.lessons.is_new |= self.lessons.gives_objects.insert(current);
    }

    /// Says what is wrong with a `try` around a `yield`, if the loop over the generator can't do that.
    fn trouble_around_yield(&self, at: StmtId, is_manager: bool) -> Option<Diagnostic> {
        let tree = self.tree;
        let StmtKind::Try { handlers, other, last } = tree[at].kind else { return None };
        let yields = |from: StmtId, to: StmtId| {
            (from.0..to.0).map(StmtId).find(|&at| matches!(tree[at].kind, StmtKind::Yield(_)))
        };
        if let Some(inside) = yields(last, tree[at].end) {
            return Some(Diagnostic::unsupported("a `yield` in a `finally` is", tree.stmt_span(inside)));
        }
        if is_manager {
            let inside = yields(handlers, other)?;
            return Some(Diagnostic::unsupported("a `yield` in an `except` is", tree.stmt_span(inside)));
        }
        if let (true, Some(inside)) = (self.is_managed(last), yields(at, last)) {
            let what = "a `yield` inside of a `with` for a function with `@contextmanager` is";
            let problem = Diagnostic::unsupported(what, tree.stmt_span(inside));
            return Some(problem.help("a class with `__enter__` and `__exit__` works there"));
        }
        yields(at, handlers)?;
        let handler = tree.block(handlers, other).find(|&handler| self.takes_all(handler))?;
        let problem =
            Diagnostic::unsupported("an `except` for everything around a `yield` is", tree.stmt_span(handler));
        Some(problem.help("`except Exception:` takes all that can go wrong"))
    }

    /// Whether a handler also takes the `GeneratorExit` at the end of a generator.
    fn takes_all(&self, handler: StmtId) -> bool {
        let tree = self.tree;
        let StmtKind::Except { classes, .. } = tree[handler].kind else { return false };
        let is_exit = |&class: &ExprId| matches!(tree[class], Expr::Name(Sym::BASE_EXCEPTION | Sym::GENERATOR_EXIT));
        match classes.map(|classes| (classes, tree[classes])) {
            None => true,
            Some((_, Expr::Tuple(items))) => tree.items[items.range()].iter().any(is_exit),
            Some((class, _)) => is_exit(&class),
        }
    }

    /// The code of a generator becomes part of the loop over it, so it can't contain itself, and it
    /// can't be there too often.
    pub(crate) fn check_generators(&mut self) {
        let has_ends = self.keep_recursive();
        self.check_managers();
        self.keep_waiting();
        while has_ends && let Some((items, problem)) = self.first_with_copies() {
            let calls = self.generators_in(items);
            let kept: Vec<_> =
                calls.into_iter().filter_map(|(id, function)| self.keep(id, function, Why::Large)).collect();
            if kept.is_empty() {
                self.report(problem);
                break;
            }
        }
        self.link_kept();
        self.lessons.is_new |= self.needs_another_look();
    }
}

/// How often the body of a loop may be there. Loops inside of each other need some, but this
/// many would make the program large and slow to compile.
const MOST_COPIES: u64 = 500;

/// Counts how often the code of loops has to be there, because each `yield` gets its own copy.
struct Copies<'c, 'a> {
    tree: &'c Tree<'a>,
    calls: &'c Placed,
    /// The calls that make an object. All others are put in place.
    kept: &'c HashMap<ExprId, u16>,
    managed: &'c HashSet<ExprId>,
    /// How often each generator gives something.
    known: HashMap<u32, u64>,
    /// The loops whose code would be there too often.
    problems: Vec<(ExprId, Diagnostic)>,
}

impl Copies<'_, '_> {
    /// How many copies a loop over this needs.
    fn of_items(&mut self, items: ExprId) -> u64 {
        let (calls, kept) = (self.calls, self.kept);
        let inside = calls.within(self.tree.parts_of(items)).filter(|call| !kept.contains_key(&call.0));
        inside.fold(1, |copies, (_, function)| copies.saturating_mul(self.of_generator(function)))
    }

    fn of_generator(&mut self, function: u32) -> u64 {
        if let Some(&copies) = self.known.get(&function) {
            return copies;
        }
        let (start, end) = self.tree.functions[function as usize].body;
        let copies = self.of_code(start.0..end.0).max(1);
        self.known.insert(function, copies);
        copies
    }

    /// How many values this code gives, if nothing runs twice.
    fn of_code(&mut self, code: Range<u32>) -> u64 {
        let (mut given, mut loops) = (0u64, vec![]);
        let mut at = code.start;
        while at < code.end {
            let stmt = self.tree[StmtId(at)];
            while loops.last().is_some_and(|&(end, _)| end <= at) {
                loops.pop();
            }
            let around: u64 = loops.last().map_or(1, |&(_, copies)| copies);
            match stmt.kind {
                StmtKind::Def(_) => at = stmt.end.0 - 1,
                StmtKind::Assign { value, .. } if self.managed.contains(&value) => {
                    let copies = around.saturating_mul(self.of_items(value));
                    if copies > MOST_COPIES && around <= MOST_COPIES {
                        let what = "a `with` inside of so many loops that go over generators is";
                        self.problems.push((value, Diagnostic::unsupported(what, self.tree.span(value))));
                    }
                    loops.push((self.tree[self.tree.block_of(StmtId(at))].end.0, copies));
                }
                StmtKind::Yield(_) => given = given.saturating_add(around),
                StmtKind::Return(Some(value)) => {
                    given = given.saturating_add(around.saturating_mul(self.of_items(value)));
                }
                StmtKind::For { items, other, .. } => {
                    let copies = around.saturating_mul(self.of_items(items));
                    if copies > MOST_COPIES && around <= MOST_COPIES {
                        let what = "a loop inside of so many others that go over generators is";
                        let problem = Diagnostic::unsupported(what, self.tree.span(items));
                        self.problems.push((items, problem.help("go over a list instead: `list(...)`")));
                    }
                    loops.push((other.0, copies));
                }
                _ => {}
            }
            at += 1;
        }
        given
    }
}

impl Checker<'_, '_> {
    /// Finds a loop whose code would be there too often.
    fn first_with_copies(&self) -> Option<(ExprId, Diagnostic)> {
        if self.generator_calls.all().all(|(id, _)| self.out.kept.contains_key(&id)) {
            return None;
        }
        let mut copies = Copies {
            tree: self.tree,
            calls: &self.generator_calls,
            kept: &self.out.kept,
            managed: &self.managed,
            known: HashMap::default(),
            problems: vec![],
        };
        for function in &self.tree.functions {
            copies.of_code(function.body.0.0..function.body.1.0);
        }
        copies.of_code(0..self.tree.stmts.len() as u32);
        copies.problems.into_iter().next()
    }
}

impl Types {
    /// Whether a function gives its values one by one to a loop.
    pub fn is_each(ty: Option<Ty>) -> bool {
        matches!(ty, Some(Ty::Each(_)))
    }
}

//! Which exceptions can leave a function, and what catches them before that.

use crate::loops::{Given, Loops, keeps};
use std::collections::{HashMap, HashSet};
use typhon_base::{Source, Span};
use typhon_check::Ty;
use typhon_ir::{Failure, Function, Layout, Op, Place, Raises, Routine, Shape, Type, Val};
use typhon_lower::Program;
use typhon_syntax::{Expr, StmtId, StmtKind, Sym};

/// Why a program could stop at a place.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Cause {
    /// The index of a failure in [`Failure::ALL`].
    Fails(u8),
    /// A built-in exception.
    Named(&'static str),
    /// A built-in exception that a routine raises.
    By(Routine, &'static str),
    /// The program itself raises an exception of this class.
    Raised(u16),
}

impl From<Failure> for Cause {
    fn from(failure: Failure) -> Cause {
        Cause::Fails(failure as u8)
    }
}

/// The body of a `try`, and its handlers.
struct Guard {
    body: Span,
    handlers: Vec<Handler>,
}

struct Handler {
    classes: Vec<u16>,
    /// It ends with a plain `raise`, so the exceptions that it catches also go on.
    lets_through: bool,
}

pub struct Guards<'a> {
    program: &'a Program<'a, 'a>,
    guards: Vec<Guard>,
    /// The blocks of each `with` whose `__exit__` decides whether an exception goes on.
    decided: Vec<Span>,
    /// The classes of the exceptions that `raise` statements raise, by the places of the
    /// statements.
    raised: HashMap<Span, u16>,
    /// The `raise` statements in the parts of an `except*`, whose exceptions can end up in a group.
    grouped: HashSet<Span>,
    pub loops: Loops,
}

impl<'a> Guards<'a> {
    pub fn new(source: &Source, program: &'a Program<'a, 'a>) -> Guards<'a> {
        let (tree, checked) = (program.tree, program.checked);
        let loops = Loops::new(source, program);
        let (mut guards, mut decided, mut raised) = (vec![], vec![], HashMap::new());
        let (mut parts, mut grouped) = (HashSet::new(), HashSet::new());
        for (index, stmt) in tree.stmts.iter().enumerate() {
            let id = StmtId(index as u32);
            match stmt.kind {
                // This only collects exceptions, and raises them after the last part.
                StmtKind::Try { .. } if parts.contains(&id.0) => {}
                StmtKind::Try { handlers, other, .. } if handlers < other => {
                    let body = Span::new(tree.stmt_span(id).lo, tree.stmt_span(handlers).lo);
                    let handlers = match star_handlers(program, handlers) {
                        Some(all) => {
                            for &(_, part) in &all {
                                parts.insert(part.0);
                                grouped.extend(raises_in(program, part));
                            }
                            all.into_iter().map(|(handler, _)| handler).collect()
                        }
                        None => handlers_of(source, program, handlers, other),
                    };
                    guards.push(Guard { body, handlers });
                }
                StmtKind::Try { last, .. }
                    if let StmtKind::Leave { raised, .. } = tree[last].kind
                        && checked.ty(raised) == Ty::Bool =>
                {
                    decided.push(tree.stmt_span(id));
                }
                StmtKind::Assign { target, .. } if let Some(managed) = checked.managers.get(&target.sym) => {
                    // The function that manages the block can catch exceptions from it.
                    let around = tree.block_of(id);
                    let end = around.0 + 1..tree[around].end.0 - 1;
                    let spans = || end.clone().map(|at| tree.stmt_span(StmtId(at)));
                    let body = Span::new(tree.stmt_span(id).hi, spans().map(|span| span.hi).max().unwrap_or(0));
                    let all = handlers_around_yield(source, program, managed.function);
                    guards.extend(all.into_iter().map(|handlers| Guard { body, handlers }));
                }
                StmtKind::Raise { value: Some(value), .. } => {
                    if let Ty::Class(class) | Ty::Type(class) = checked.ty(value) {
                        let class = if source.is_built_in(tree.stmt_span(id)) {
                            // `sys.setrecursionlimit` only refuses a limit that is reached already.
                            let is_limit = tree.classes[class as usize].name.sym == Sym::RECURSION_ERROR;
                            again(program, &loops, class).filter(|_| !is_limit)
                        } else {
                            Some(class)
                        };
                        class.map(|class| raised.insert(tree.stmt_span(id), class));
                    }
                }
                StmtKind::Assert { .. } => {
                    program.exception("AssertionError").map(|class| raised.insert(tree.stmt_span(id), class));
                }
                _ => {}
            }
        }
        Guards { program, guards, decided, raised, grouped, loops }
    }

    /// Every way in which an operation can fail by itself.
    pub fn causes(&self, ir: &Function, v: Val) -> Vec<Cause> {
        // These only pass on an exception from somewhere else.
        if matches!(ir.op(v), Op::Check(_, Failure::Raised | Failure::Passed, _)) || self.hands_on(ir, v) {
            return vec![];
        }
        if let Some(known) = crate::effects::failures_of(ir, v) {
            return known.iter().map(|&failure| failure.into()).collect();
        }
        let Op::Runtime(routine, args) = ir.op(v) else { return vec![] };
        let args = ir.list(args);
        match routine {
            Routine::Fail => match ir.op(args[0]) {
                // Any call can be one too many.
                Op::Int(failure) if failure == Failure::TooDeep as i64 => vec![],
                Op::Int(failure) => vec![Cause::Fails(failure as u8)],
                _ => vec![],
            },
            Routine::Throw => {
                let span = ir.places[v.0 as usize].span;
                let group = self.grouped.contains(&span).then_some(Cause::Named("ExceptionGroup"));
                self.raised.get(&span).map(|&class| Cause::Raised(class)).into_iter().chain(group).collect()
            }
            // Only floats can be NaN.
            Routine::ListSort | Routine::ListSortBy | Routine::InOrder => {
                let keys = ir.ty(if routine == Routine::ListSortBy { args[1] } else { args[0] });
                let has_floats = holds_floats(self.program.layouts(), keys, &mut vec![]);
                if has_floats { vec![Failure::NanInOrder.into()] } else { vec![] }
            }
            // These only refuse numbers with more than 4,300 digits. Their formats were checked
            // before.
            Routine::PrintInt | Routine::FormatInt | Routine::FormatFloat | Routine::FormatText => vec![],
            // The same goes for indexes and counts of more than 64 bits, and for sizes that no
            // computer has.
            Routine::ListRepeat
            | Routine::TextRepeat
            | Routine::ListOpen
            | Routine::ListNew
            | Routine::ListZeros
            | Routine::TextPad
            | Routine::TextZeros
            | Routine::TextSplit
            | Routine::TextSplitLast
            | Routine::TextReplace => vec![],
            _ => match routine.raises() {
                Raises::One(name) => vec![Cause::By(routine, name)],
                Raises::Several(names) => names.iter().map(|name| Cause::By(routine, name)).collect(),
                Raises::Nothing | Raises::Anything => vec![],
            },
        }
    }

    /// The name of the exception, or `None` where only Typhon has to stop.
    pub fn exception(&self, cause: Cause) -> Option<String> {
        match cause {
            Cause::Fails(failure) => Failure::ALL[failure as usize].exception().map(str::to_string),
            Cause::Named(name) | Cause::By(_, name) => Some(name.to_string()),
            Cause::Raised(class) => {
                let tree = self.program.tree;
                Some(tree.name_of_class(tree.classes[class as usize].name).into_owned())
            }
        }
    }

    /// Whether an operation belongs to code that only tells another object about an exception.
    pub fn hands_on(&self, ir: &Function, v: Val) -> bool {
        let tree = self.program.tree;
        matches!(ir.op(v), Op::Call(callee, _)
            if tree.functions.get(callee as usize).is_some_and(|code| code.name.sym == Sym::HAND_ON))
            || places(ir, ir.places[v.0 as usize]).any(|place| self.loops.hands_on(place.span))
    }

    /// Whether something that starts in the library at `origin` can happen here.
    pub fn is_possible(&self, ir: &Function, v: Val, cause: Cause, origin: Span) -> bool {
        let Some(exception) = self.exception(cause) else { return true };
        let is_possible = |place: Place| self.loops.is_possible(self.program.tree, &exception, place.span, origin);
        places(ir, ir.places[v.0 as usize]).all(is_possible)
    }

    /// Whether this class is `SystemExit` or below it.
    pub fn ends_program(&self, class: u16) -> bool {
        self.class("SystemExit").is_some_and(|exit| self.program.checked.known.is_below(class, exit))
    }

    /// A built-in class, even if no code that can run needs it.
    fn class(&self, name: &str) -> Option<u16> {
        class_named(self.program, name)
    }

    /// Whether an exception from this place is certain to be caught before it leaves the function.
    pub fn catch(&self, ir: &Function, place: Place, cause: Cause) -> bool {
        self.leaving(ir, place, cause).is_none()
    }

    /// What leaves the function if this happens at this place, unless that is certain to be caught.
    pub fn leaving(&self, ir: &Function, place: Place, mut cause: Cause) -> Option<Cause> {
        let class = match cause {
            Cause::Fails(failure) => {
                let failure = Failure::ALL[failure as usize];
                failure.exception().filter(|_| failure.can_be_caught()).and_then(|name| self.class(name))
            }
            Cause::Named(name) | Cause::By(_, name) => self.class(name),
            Cause::Raised(class) => Some(class),
        };
        let Some(mut class) = class else { return Some(cause) };
        // Inlined code is in two functions, and both can catch its exceptions.
        for place in places(ir, place) {
            let here = |guard: &&Guard| is_in(place.span, guard.body);
            if self.guards.iter().filter(here).any(|guard| self.stops(guard, class)) {
                return None;
            }
            if self.is_replaced(ir.frames[place.frame as usize].function, class) {
                cause = Cause::Named("RuntimeError");
                class = self.class("RuntimeError")?;
            }
        }
        Some(cause)
    }

    /// Whether another exception comes out of a function instead of one of this class.
    fn is_replaced(&self, function: u32, class: u16) -> bool {
        let function = self.program.written(function);
        if !self.program.checked.stops.has(function) {
            return false;
        }
        let code = &self.program.tree.functions[function as usize];
        let is_below = |name| self.class(name).is_some_and(|stop| self.program.checked.known.is_below(class, stop));
        is_below("StopIteration") || code.yields && code.remarks.is_async && is_below("StopAsyncIteration")
    }

    /// Whether an `__exit__` around this place decides whether an exception goes on.
    pub fn might_catch(&self, ir: &Function, place: Place) -> bool {
        places(ir, place).any(|place| self.decided.iter().any(|&block| is_in(place.span, block)))
    }

    fn stops(&self, guard: &Guard, class: u16) -> bool {
        let known = &self.program.checked.known;
        for handler in &guard.handlers {
            if handler.classes.iter().any(|&wanted| known.is_below(class, wanted)) {
                return !handler.lets_through;
            }
            // The exception could still be one of these.
            if handler.lets_through && handler.classes.iter().any(|&wanted| known.is_below(wanted, class)) {
                return false;
            }
        }
        false
    }

    /// Whether a function is from the user's source and doesn't come with Python.
    pub fn is_written(&self, function: u32) -> bool {
        function >= self.program.tree.prelude.functions
    }
}

fn class_named(program: &Program, name: &str) -> Option<u16> {
    let tree = program.tree;
    let classes = &tree.classes[..tree.prelude.classes as usize];
    classes.iter().position(|class| tree.name(class.name) == name).map(|class| class as u16)
}

/// What the library says when it raises one of this class. It may only pass on what something
/// else raised, which is known from there.
fn again(program: &Program, loops: &Loops, class: u16) -> Option<u16> {
    let cancelled = class_named(program, "CancelledError");
    if Some(class) != cancelled && class_named(program, "BaseException") != Some(class) {
        return Some(class);
    }
    match loops.given {
        Given::Nothing => None,
        Given::Cancelled => cancelled,
        Given::Anything => Some(class),
    }
}

fn is_in(span: Span, block: Span) -> bool {
    block.lo <= span.lo && span.hi <= block.hi
}

/// This place, and the calls that lead there.
fn places(ir: &Function, place: Place) -> impl Iterator<Item = Place> {
    let above = |place: &Place| {
        let frame = ir.frames[place.frame as usize];
        frame.called.or(frame.untold)
    };
    std::iter::successors(Some(place), above)
}

/// The handlers of a `try`, from the first one to the end of the last one.
fn handlers_of(source: &Source, program: &Program, first: StmtId, end: StmtId) -> Vec<Handler> {
    let handler = |code: StmtId| Handler {
        classes: program.handled_by(code),
        lets_through: raises_again(program, StmtId(code.0 + 1), program.tree[code].end)
            || keeps(source, program.tree, code),
    };
    program.tree.block(first, end).map(handler).collect()
}

/// The parts of an `except*`, if that is what this handler is made for: for each of them what it
/// handles, and the `try` around its block. `syntax::parser::groups` shows the form.
fn star_handlers(program: &Program, handler: StmtId) -> Option<Vec<(Handler, StmtId)>> {
    let tree = program.tree;
    let next = |id: StmtId| StmtId(id.0 + 1);
    let mut inside = tree.block(next(handler), tree[handler].end);
    match tree[inside.next()?].kind {
        StmtKind::Assign { value, .. } if let Ty::Class(class) = program.checked.ty(value) => {
            crate::effects::is_for_groups(tree, class as u32).then_some(())?;
        }
        _ => return None,
    }
    let mut found = vec![];
    while let (Some(asks), Some(splits)) = (inside.next(), inside.next()) {
        let StmtKind::If { test, .. } = tree[next(asks)].kind else { break };
        let Expr::Call { args, .. } = tree[test] else { break };
        let StmtKind::Try { handlers, .. } = tree[next(splits)].kind else { break };
        let part = next(handlers);
        let StmtKind::Try { handlers: end, .. } = tree[part].kind else { break };
        let classes = program.classes_in(tree.args[args.range()][1].value);
        found.push((Handler { classes, lets_through: raises_again(program, next(part), end) }, part));
    }
    Some(found)
}

/// The `raise` statements for new exceptions in the block of a `try`, without those that have
/// another `try` around them.
fn raises_in(program: &Program, around: StmtId) -> Vec<Span> {
    let (tree, mut at) = (program.tree, StmtId(around.0 + 1));
    let mut found = vec![];
    while at < tree[around].end {
        match tree[at].kind {
            StmtKind::Try { .. } => {
                at = tree[at].end;
                continue;
            }
            StmtKind::Raise { value: Some(_), .. } => found.push(tree.stmt_span(at)),
            _ => {}
        }
        at.0 += 1;
    }
    found
}

/// The handlers for exceptions from the block of a `with` that this function manages. Its `yield`
/// can be inside of the block of another such `with`, too.
fn handlers_around_yield(source: &Source, program: &Program, function: u32) -> Vec<Vec<Handler>> {
    let tree = program.tree;
    let (first, end) = tree.functions[function as usize].body;
    let mut found = vec![];
    for id in (first.0..end.0).map(StmtId) {
        let yields = |from: StmtId, to: StmtId| {
            (from.0..to.0).any(|at| matches!(tree.stmts[at as usize].kind, StmtKind::Yield(_)))
        };
        match tree[id].kind {
            StmtKind::Try { handlers, other, .. } if yields(id, handlers) => {
                found.push(handlers_of(source, program, handlers, other));
            }
            StmtKind::Assign { target, .. } if let Some(managed) = program.checked.managers.get(&target.sym) => {
                let around = tree.block_of(id);
                if yields(around, tree[around].end) {
                    found.extend(handlers_around_yield(source, program, managed.function));
                }
            }
            _ => {}
        }
    }
    found
}

/// Whether there is a plain `raise` for the exception that is handled here.
fn raises_again(program: &Program, first: StmtId, end: StmtId) -> bool {
    let (tree, mut at) = (program.tree, first);
    while at < end {
        match tree[at].kind {
            StmtKind::Raise { value: None, .. } => return true,
            // In a nested handler, `raise` is about another exception.
            StmtKind::Except { .. } => at = tree[at].end,
            _ => at.0 += 1,
        }
    }
    false
}

/// Whether a value is a float, or contains one.
fn holds_floats(layouts: &[Layout], ty: Type, seen: &mut Vec<Shape>) -> bool {
    let (Type::Ref(shape) | Type::Value(shape)) = ty else { return ty == Type::Float };
    if seen.contains(&shape) {
        return false;
    }
    seen.push(shape);
    let mut any = |ty: Type| holds_floats(layouts, ty, seen);
    match &layouts[shape.0 as usize] {
        Layout::Text => false,
        Layout::List(item) | Layout::Row(item) | Layout::Set(item) | Layout::Maybe(item) => any(*item),
        Layout::Dict(key, value) => any(*key) || any(*value),
        Layout::Tuple(parts) | Layout::Union(_, parts) => parts.iter().any(|&part| any(part)),
        // An object of a derived class can be wherever one of this class can be.
        Layout::Class { root, .. } => layouts.iter().any(|other| match other {
            Layout::Class { root: same, fields, .. } if same == root => fields.iter().any(|&(_, ty)| any(ty)),
            _ => false,
        }),
    }
}

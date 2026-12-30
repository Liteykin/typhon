//! Exceptions in an event loop. It keeps the one that a task ends with, and raises it again for
//! whoever waits for that task. What only goes wrong without a loop can't happen inside of one.

use std::collections::HashSet;
use typhon_base::{Source, Span};
use typhon_lower::Program;
use typhon_syntax::{Expr, ExprId, Function, Pause, StmtId, StmtKind, Sym, Tree};

/// What the library can raise that nothing else in the program has raised before.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Given {
    Nothing,
    /// Some code cancels a task.
    Cancelled,
    /// Some code hands any exception to a generator or a future.
    Anything,
}

/// The functions of the library are known by the places of their code, which all copies share.
pub struct Loops {
    pub given: Given,
    /// `asyncio.run`
    runs: Vec<Span>,
    /// Whether code that runs in an event loop can call that again, or stop the loop.
    is_disturbed: bool,
    /// The methods that tell an object about an exception for the code that waits for it.
    hand_on: Vec<Span>,
    /// The functions that need an open event loop, if the program only has those of the library.
    needs_loop: Vec<Span>,
    /// Whether the program shuts down a queue.
    shuts_down: bool,
    /// `asyncio`, and the containers that it uses. It looks at them before it takes something out.
    itself: Option<Span>,
    containers: Vec<Span>,
    /// Every `await asyncio.sleep(...)` with a number that is written there.
    sleeps: HashSet<Span>,
}

impl Loops {
    pub fn new(source: &Source, program: &Program) -> Loops {
        let tree = program.tree;
        let hand_on = tree.functions.iter().filter(|code| code.name.sym == Sym::HAND_ON).map(|code| body(tree, code));
        let mut loops = Loops {
            given: Given::Nothing,
            runs: vec![],
            is_disturbed: false,
            hand_on: hand_on.collect(),
            needs_loop: vec![],
            shuts_down: false,
            itself: None,
            containers: vec![],
            sleeps: HashSet::new(),
        };
        let Some(asyncio) = source.module("asyncio") else {
            loops.given = given(source, tree);
            return loops;
        };
        let named = |names: &'static [&str]| {
            let is_it =
                |code: &Function| code.file as usize == asyncio && names.contains(&tree.symbols.name(code.name.sym));
            (0..).zip(&tree.functions).filter(move |(_, code)| is_it(code))
        };
        let runs = || named(&["run"]).filter(|(_, code)| code.class.is_none());
        let count = program.module() + 1;
        let is_async = |&caller: &u32| tree.functions.get(caller as usize).is_some_and(|code| code.remarks.is_async);
        let is_nested = runs().any(|(run, _)| crate::affects(program.checked, count, run).iter().any(is_async));
        loops.is_disturbed = is_nested || mentions(source, tree, &["stop"]).next().is_some();
        loops.runs = runs().map(|(_, code)| body(tree, code)).collect();
        loops.given = given(source, tree);
        loops.sleeps = sleeps(source, tree);
        loops.shuts_down = mentions(source, tree, &["shutdown"]).next().is_some();
        let file = |file: usize| Span::new(source.range(file).start as u32, source.range(file).end as u32);
        loops.itself = Some(file(asyncio));
        loops.containers =
            ["collections", "heapq"].into_iter().filter_map(|name| source.module(name)).map(file).collect();
        if mentions(source, tree, &["new_event_loop"]).next().is_none() {
            let needs_loop = named(&["get_running_loop", "get_event_loop", "_check"]);
            loops.needs_loop = needs_loop.map(|(_, code)| body(tree, code)).collect();
        }
        loops
    }

    /// Whether an exception with this name can come out of the code at `here`. The library raises
    /// it at `origin`.
    pub fn is_possible(&self, tree: &Tree, exception: &str, here: Span, origin: Span) -> bool {
        if is_in_any(&self.runs, here) {
            // A loop of its own is always in order.
            return match exception {
                "BaseException" | "CancelledError" => true,
                "RuntimeError" => self.is_disturbed,
                _ => false,
            };
        }
        let is_ruled_out = self.is_own(here) && is_in_any(&self.containers, origin)
            || is_in_any(&self.needs_loop, origin) && is_async(tree, here)
            || exception == "ValueError" && self.sleeps.contains(&here)
            || exception == "ValueError" && self.is_own(here) && !self.is_own(origin)
            || exception == "QueueShutDown" && !self.shuts_down;
        !is_ruled_out
    }

    /// Whether this is code of `asyncio`. It only makes an `ExceptionGroup` if there are exceptions.
    fn is_own(&self, place: Span) -> bool {
        is_in_any(self.itself.as_slice(), place)
    }

    /// Whether this code only runs other code that is known from where that goes on normally.
    pub fn hands_on(&self, here: Span) -> bool {
        is_in_any(&self.hand_on, here)
    }
}

fn body(tree: &Tree, code: &Function) -> Span {
    let last = tree.block(code.body.0, code.body.1).last();
    Span::new(code.header.hi, last.map_or(code.header.hi, |last| tree.stmt_span(last).hi))
}

fn is_in_any(bodies: &[Span], place: Span) -> bool {
    bodies.iter().any(|body| body.lo <= place.lo && place.hi <= body.hi)
}

/// Whether the innermost function around a place only runs in an event loop.
fn is_async(tree: &Tree, place: Span) -> bool {
    let around = tree.functions.iter().filter(|code| tree.is_in_body(code, place));
    around.max_by_key(|code| code.header.lo).is_some_and(|code| code.remarks.is_async)
}

/// The attributes, methods and functions with one of these names that the program itself uses.
fn mentions<'t>(source: &'t Source, tree: &'t Tree, names: &'t [&str]) -> impl Iterator<Item = &'t str> {
    tree.exprs.iter().zip(&tree.expr_spans).filter_map(move |(expr, &span)| {
        let (Expr::Method { name, .. }
        | Expr::Attribute { name, .. }
        | Expr::Call { callee: name, .. }
        | Expr::Name(name)) = *expr
        else {
            return None;
        };
        let name = tree.symbols.name(name);
        (names.contains(&name) && !source.is_built_in(span)).then_some(name)
    })
}

/// What the program itself asks for.
fn given(source: &Source, tree: &Tree) -> Given {
    let names = mentions(source, tree, &["cancel", "throw", "athrow", "set_exception"]);
    names.map(|name| if name == "cancel" { Given::Cancelled } else { Given::Anything }).max().unwrap_or(Given::Nothing)
}

fn sleeps(source: &Source, tree: &Tree) -> HashSet<Span> {
    let is_written = |id: ExprId| matches!(tree[id], Expr::Int(_) | Expr::Float(_));
    let sleeps = tree.exprs.iter().zip(&tree.expr_spans).filter(|(expr, span)| {
        let Expr::Pause { how: Pause::Await, value, .. } = expr else { return false };
        let Expr::Call { callee, args } = tree[*value] else { return false };
        tree.symbols.name(callee) == "sleep"
            && !source.is_built_in(**span)
            && tree.args[args.range()].first().is_some_and(|delay| is_written(delay.value))
    });
    sleeps.map(|(_, &span)| span).collect()
}

/// Whether this handler of the library keeps the exception for somebody else.
pub fn keeps(source: &Source, tree: &Tree, code: StmtId) -> bool {
    let is_fail = |call: ExprId| matches!(tree[call], Expr::Method { name, .. } if tree.symbols.name(name) == "_fail");
    source.is_built_in(tree.stmt_span(code))
        && (code.0..tree[code].end.0).any(|at| matches!(tree[StmtId(at)].kind, StmtKind::Expr(call) if is_fail(call)))
}

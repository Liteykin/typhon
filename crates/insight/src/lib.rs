//! Answers questions about a program: what a line costs, why, and what depends on what.
//!
//! Nothing here is an estimate. The costs are read off the machine code, and the reasons are those
//! for which the compiler kept or removed each check.

#![forbid(unsafe_code)]

mod certain;
mod costs;
pub mod effects;
mod loops;
mod raises;
mod strict;
mod uncaught;
pub mod words;

pub use certain::certain;
pub use strict::strict;

use std::collections::{BTreeMap, HashMap};
use typhon_base::{Source, Span};
use typhon_check::{Checked, Locals, Ty};
use typhon_ir::{Block, Fact, Function, Op, Place, Routine};
use typhon_native::Options;
use typhon_syntax::{Expr, Given, MethodKind, StmtKind, Tree};

/// An index in [`Source::files`], and a line in that file.
pub type Spot = (usize, usize);

/// Everything that the compiler knows about a program.
pub struct Insight {
    /// By line number, counted from 1. Lines without machine code and without reasons are left out.
    pub lines: BTreeMap<Spot, Line>,
    /// In the order of the source, with the module's own code last.
    pub functions: Vec<Definition>,
    /// Bytes of machine code.
    pub size: usize,
}

#[derive(Default)]
pub struct Line {
    /// Bytes of machine code, in all functions that contain this line.
    pub size: u32,
    /// The number of loops around it.
    pub depth: u32,
    pub reasons: Vec<Reason>,
}

/// Why a piece of code costs what it costs.
pub struct Reason {
    pub span: Span,
    pub kind: Kind,
    pub text: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Kind {
    /// Python has to check something here, and Typhon has proven that it can't go wrong.
    Proven,
    /// The check stays in the program.
    Checked,
    /// It takes longer than a few instructions.
    Slow,
}

pub struct Definition {
    pub name: String,
    pub spot: Spot,
    /// As it could be written in the source.
    pub signature: String,
    pub code: Code,
    /// The functions that it calls, and those that call it, as indexes in [`Insight::functions`].
    pub calls: Vec<u32>,
    pub callers: Vec<u32>,
    /// All functions that a change here can affect.
    pub affects: Vec<u32>,
    pub effects: effects::Effects,
    /// Every way in which it can end without returning.
    pub outcomes: Vec<effects::Outcome>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Code {
    /// It has this many bytes of machine code of its own.
    Own(u32),
    /// It was inlined into all of its callers.
    InPlace,
    /// Nothing calls it, so it isn't in the program.
    Unused,
}

/// Compiles the program, and collects what the compiler knows about it.
pub fn insight(source: &Source, program: &typhon_lower::Program) -> Insight {
    let (tree, checked) = (program.tree, program.checked);
    let native = typhon_native::compile(program, None, Options::default());
    let mut locals = Locals::new(&tree.symbols);
    let parts = parts(tree);

    let count = program.module() + 1;
    // The functions that only the runtime calls come after those from the source.
    let all = program.count();
    let mut used = vec![false; all as usize];
    program.reachable().iter().for_each(|&f| used[f as usize] = true);
    let mut found: HashMap<(Span, Kind), Vec<words::Case>> = HashMap::new();
    let mut functions = vec![];
    let mut lines: BTreeMap<Spot, Line> = BTreeMap::new();
    let line_of = |span: Span| (source.file_of(span.lo), source.line_at(source.before_types(span).lo).0);
    let guards = raises::Guards::new(source, program);

    for function in 0..all {
        let mut ir = program.function(function, &mut locals);
        let mut facts = vec![];
        typhon_ir::ranges(&mut ir, |fact| facts.push(fact));
        // Inlined code is judged where it is, because more is known there.
        if native.size_of(function).is_some() || !used[function as usize] {
            for fact in facts.into_iter().filter(|fact| !is_plain(&ir, fact)) {
                let kind = if fact.works == Some(true) { Kind::Proven } else { Kind::Checked };
                if let Some(span) = written(source, &ir, ir.places[fact.value.0 as usize]) {
                    found.entry((span, kind)).or_default().push(words::Case::from(&fact));
                }
            }
            for (span, text) in costs::costs(source, program, &ir) {
                let reasons = &mut lines.entry(line_of(span)).or_default().reasons;
                if !reasons.iter().any(|r| r.span == span && r.text == text) {
                    reasons.push(Reason { span, kind: Kind::Slow, text });
                }
            }
        }
        let around = Around::new(source, &ir);
        for block in ir.all_blocks().filter(|&block| ir.depth(block) > 0 && native.size_of(function).is_some()) {
            for v in ir.body(block) {
                if let Some(span) = written(source, &ir, ir.places[v.0 as usize]) {
                    let line = lines.entry(line_of(span)).or_default();
                    line.depth = line.depth.max(around.count(&ir, block, line_of(span)));
                }
            }
        }
        functions.push(ir);
    }
    for (function, op, size) in native.costs() {
        let ir = &functions[function as usize];
        if let Some(span) = written(source, ir, ir.places[op.0 as usize]) {
            lines.entry(line_of(span)).or_default().size += size;
        }
    }
    for ((span, kind), cases) in found {
        let text = words::explain(source, &parts, span, kind, &cases);
        lines.entry(line_of(span)).or_default().reasons.push(Reason { span, kind, text });
    }
    for line in lines.values_mut() {
        line.reasons.sort_by_key(|r| (r.span.lo, r.span.hi, r.kind));
    }
    lines.retain(|_, line| line.size > 0 || !line.reasons.is_empty());

    // The functions that come with Python aren't shown, so the indexes of all others move down.
    // Copies of generic functions come last.
    let hidden = tree.prelude.functions;
    let file = |function: u32| tree.functions.get(function as usize).map_or(Source::MAIN, |f| f.file as usize);
    let shown = |list: &[u32]| {
        let mut shown: Vec<u32> = vec![];
        for function in list.iter().filter(|&&f| !Source::is_library(file(f))).filter_map(|f| f.checked_sub(hidden)) {
            if !shown.contains(&function) {
                shown.push(function);
            }
        }
        shown
    };
    let effects = effects::effects(source, program, &guards, &functions);
    let definitions = effects.into_iter().enumerate().take(count as usize).skip(hidden as usize);
    let definitions = definitions.map(|(index, effects)| {
        let function = index as u32;
        let callers: Vec<u32> = (0..count).filter(|&f| checked.calls.calls(f).contains(&function)).collect();
        Definition {
            name: program.full_name(function),
            spot: tree.functions.get(index).map_or((Source::MAIN, 1), |f| line_of(tree.name_span(f.name))),
            signature: signature(tree, checked, function),
            code: match (native.size_of(function), used[index]) {
                (Some(size), _) => Code::Own(size),
                (None, true) => Code::InPlace,
                (None, false) => Code::Unused,
            },
            calls: shown(checked.calls.calls(function)),
            callers: shown(&callers),
            affects: shown(&affects(checked, count, function)),
            outcomes: effects.outcomes(&guards),
            effects,
        }
    });
    let functions = definitions.collect();
    Insight { lines, functions, size: native.size() }
}

/// The lines where the loops of a function start. A `while` tests its condition in each round, so
/// its own line is inside of the loop. The line of a `for` isn't, and neither is a line that only
/// needs a loop internally, such as `set(names)`.
struct Around(Vec<(Option<Spot>, bool)>);

impl Around {
    fn new(source: &Source, ir: &Function) -> Around {
        let line_of = |this: &typhon_ir::Loop| {
            let span = written(source, ir, ir.block(Block(this.end.0 - 1)).place)?;
            let spot = (source.file_of(span.lo), source.line_at(span.lo).0);
            let text = source.line_text(source.line_at(span.lo).1).trim_start();
            let word = text.split(|c: char| c != '_' && !c.is_alphanumeric()).next();
            Some((Some(spot), word == Some("while")))
        };
        Around(ir.loops.iter().map(|this| line_of(this).unwrap_or((None, false))).collect())
    }

    fn count(&self, ir: &Function, block: Block, line: Spot) -> u32 {
        let loops = ir.loops.iter().zip(&self.0);
        let around = loops.filter(|(this, _)| (this.header..this.end).contains(&block));
        around.filter(|(_, (start, tests))| *start != Some(line) || *tests).count() as u32
    }
}

/// Where the code of an operation is in the user's source. Code that comes with Python belongs to
/// the call that needs it.
fn written(source: &Source, ir: &Function, place: Place) -> Option<Span> {
    let mut at = Some(place);
    while let Some(place) = at {
        if !source.is_built_in(place.span) {
            return Some(source.before_types(place.span));
        }
        at = ir.frames[place.frame as usize].called;
    }
    None
}

/// Every function that calls this one, directly or through others.
fn affects(checked: &Checked, count: u32, function: u32) -> Vec<u32> {
    let mut found = vec![false; count as usize];
    let mut open = vec![function];
    while let Some(callee) = open.pop() {
        for caller in (0..count).filter(|&f| checked.calls.calls(f).contains(&callee)) {
            if !std::mem::replace(&mut found[caller as usize], true) {
                open.push(caller);
            }
        }
    }
    (0..count).filter(|&f| found[f as usize]).collect()
}

fn signature(tree: &Tree, checked: &Checked, function: u32) -> String {
    let Some(f) = tree.functions.get(function as usize) else { return "the module's own code".into() };
    let signature = &checked.signatures[function as usize];
    let types = &checked.known;
    let written = tree.params(f);
    let mut params = vec![];
    for (index, (p, &ty)) in written.iter().zip(&signature.params).enumerate() {
        let name = tree.name(p.name);
        let before = index.checked_sub(1).map(|index| written[index].given);
        if p.given == Given::ByName && !matches!(before, Some(Given::ByName | Given::Rest | Given::Parts)) {
            params.push("*".into());
        }
        params.push(match p.given {
            _ if index == 0 && f.class.is_some() && f.kind != MethodKind::Static => name.to_string(),
            Given::Others => format!("**{name}: {}", types.name(types.entry(ty).map_or(ty, |entry| entry.1))),
            Given::All => "*args, **kwargs".into(),
            Given::Parts => format!("*{name}: *{}", types.name(ty)),
            Given::Rest => format!("*{name}: {}", types.name(types.item(ty).unwrap_or(ty))),
            _ => format!("{name}: {}", types.name(ty)),
        });
        if p.given == Given::ByPlace && written.get(index + 1).is_none_or(|p| p.given != Given::ByPlace) {
            params.push("/".into());
        }
    }
    let returns = types.name(signature.returns.unwrap_or(Ty::None));
    format!("def {}({}) -> {returns}", tree.name(f.name), params.join(", "))
}

/// Whether the source itself already shows that nothing can go wrong, such as in `x ** 2.0`.
fn is_plain(ir: &Function, fact: &Fact) -> bool {
    match fact.op {
        Op::Bool(_) => true,
        Op::Runtime(Routine::PowerFloats, args) if fact.works == Some(true) => {
            ir.list(args).iter().any(|&side| matches!(ir.op(side), Op::Float(_)))
        }
        Op::Runtime(Routine::RoundTo, args) => matches!(ir.op(ir.list(args)[1]), Op::Int(0..)),
        _ => false,
    }
}

/// The operands of the operations in the source, by the place of the whole operation.
#[derive(Default)]
struct Parts {
    /// The two sides of an operation.
    sides: HashMap<Span, (Span, Span)>,
    /// The index and the list, or the key and the dictionary.
    items: HashMap<Span, (Span, Span)>,
}

fn parts(tree: &Tree) -> Parts {
    let mut parts = Parts::default();
    for (index, expr) in tree.exprs.iter().enumerate() {
        match *expr {
            Expr::Binary(_, left, right) => {
                parts.sides.insert(tree.expr_spans[index], (tree.span(left), tree.span(right)));
            }
            Expr::Item { object: list, index: item } => {
                parts.items.insert(tree.expr_spans[index], (tree.span(item), tree.span(list)));
            }
            _ => {}
        }
    }
    for (index, stmt) in tree.stmts.iter().enumerate() {
        let span = tree.stmt_spans[index];
        match stmt.kind {
            StmtKind::Update { target, value, .. } => {
                parts.sides.insert(span, (tree.name_span(target), tree.span(value)));
            }
            // `xs[i] += x` is both an operation and an item.
            StmtKind::Change { place, value, .. } => {
                parts.sides.insert(span, (tree.span(place), tree.span(value)));
                if let Some(&item) = parts.items.get(&tree.span(place)) {
                    parts.items.insert(span, item);
                }
            }
            _ => {}
        }
    }
    parts
}

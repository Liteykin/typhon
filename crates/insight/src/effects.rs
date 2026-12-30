//! What a function does besides returning a value: which variables it reads and sets, whether it
//! prints, and every way in which it can stop the program.

use crate::raises::{Cause, Guards};
use crate::written;
use std::collections::{BTreeMap, BTreeSet};
use typhon_base::{Source, Span};
use typhon_ir::{Binary, Failure, Function, Op, Routine, Unary, Val};
use typhon_syntax::Tree;

#[derive(Default, Clone)]
pub struct Effects {
    pub prints: bool,
    /// The names of the module variables that it reads or sets.
    pub reads: BTreeSet<String>,
    pub sets: BTreeSet<String>,
    /// Each failure that the function doesn't catch, and the places where it starts.
    causes: BTreeMap<Cause, BTreeSet<(u32, u32)>>,
}

/// One way in which a function can end without returning.
pub struct Outcome {
    /// The exception, or `None` where only Typhon has to stop.
    pub exception: Option<String>,
    /// The messages, where they are always the same.
    pub messages: Vec<&'static str>,
    /// Only set if there is no exception.
    pub stop: Option<Failure>,
    pub places: Vec<Span>,
}

impl Effects {
    /// Each failure that the function doesn't catch, and the places where it starts.
    pub fn causes(&self) -> impl Iterator<Item = (&Cause, &BTreeSet<(u32, u32)>)> {
        self.causes.iter()
    }

    /// Causes with the same exception are one outcome.
    pub fn outcomes(&self, guards: &Guards) -> Vec<Outcome> {
        let mut found: Vec<(Outcome, BTreeSet<(u32, u32)>)> = vec![];
        for (&cause, places) in &self.causes {
            let exception = guards.exception(cause);
            let failure = match cause {
                Cause::Fails(failure) => Some(Failure::ALL[failure as usize]),
                _ => None,
            };
            let stop = failure.filter(|_| exception.is_none());
            let messages = failure.map(Failure::message);
            match found.iter_mut().find(|(o, _)| o.exception == exception && o.stop == stop) {
                Some((outcome, all)) => {
                    outcome.messages.extend(messages);
                    all.extend(places);
                }
                None => {
                    let messages = messages.into_iter().collect();
                    found.push((Outcome { exception, messages, stop, places: vec![] }, places.clone()));
                }
            }
        }
        // In the order of the source.
        found.sort_by_key(|(_, places)| places.first().copied());
        let spans = |places: BTreeSet<(u32, u32)>| places.into_iter().map(|(lo, hi)| Span::new(lo, hi)).collect();
        found.into_iter().map(|(outcome, places)| Outcome { places: spans(places), ..outcome }).collect()
    }

    /// Adds the effects of a call, apart from the exceptions that are caught around it. `leaving` says
    /// what comes of an exception. `at` maps a place inside of the call to the one to blame, if it can
    /// happen there.
    fn add(
        &mut self,
        other: &Effects,
        leaving: impl Fn(Cause) -> Option<Cause>,
        at: impl Fn(Cause, (u32, u32)) -> Option<(u32, u32)>,
    ) -> bool {
        let size = |e: &Effects| {
            let places: usize = e.causes.values().map(BTreeSet::len).sum();
            places + e.reads.len() + e.sets.len() + e.prints as usize
        };
        let before = size(self);
        self.prints |= other.prints;
        self.reads.extend(other.reads.iter().cloned());
        self.sets.extend(other.sets.iter().cloned());
        for (cause, places) in other.causes.iter().filter_map(|(&cause, places)| Some((leaving(cause)?, places))) {
            let mut places = places.iter().filter_map(|&place| at(cause, place)).peekable();
            if places.peek().is_some() {
                self.causes.entry(cause).or_default().extend(places);
            }
        }
        size(self) > before
    }
}

/// What can go wrong when an operation runs, or `None` if only its routine can tell. This leaves
/// out what only happens to numbers with hundreds of digits, which `print` and `float` refuse, and
/// running out of memory.
pub fn failures_of(ir: &Function, v: Val) -> Option<&'static [Failure]> {
    let divisor_is_known = |b: Val| matches!(ir.op(b), Op::Int(value) if value != 0);
    Some(match ir.op(v) {
        // Any call can be one too many.
        Op::Check(_, Failure::TooDeep, _) => &[],
        Op::Check(_, failure, _) => {
            let index = Failure::ALL.iter().position(|f| *f == failure).unwrap_or(0);
            &Failure::ALL[index..=index]
        }
        Op::Binary(Binary::CheckedShl | Binary::CheckedShr, _, by) if matches!(ir.op(by), Op::Int(0..)) => &[],
        Op::Binary(Binary::CheckedShl | Binary::CheckedShr, ..) => &[Failure::NegativeShift],
        Op::Binary(Binary::CheckedFloorDiv | Binary::FloorDiv | Binary::Mod, _, b) => {
            if divisor_is_known(b) {
                &[]
            } else {
                &[Failure::DivideByZero]
            }
        }
        Op::Runtime(Routine::PowerInts, _) => &[],
        // Most powers have a known exponent, which rules out a lot.
        Op::Runtime(Routine::PowerFloats, args) => match ir.op(ir.list(args)[1]) {
            Op::Float(by) if by.fract() == 0.0 && by >= 0.0 => &[Failure::PowerTooLarge],
            Op::Float(by) if by.fract() == 0.0 => &[Failure::ZeroToNegativePower, Failure::PowerTooLarge],
            Op::Float(by) if by > 0.0 => &[Failure::PowerTooLarge, Failure::ComplexResult],
            _ => &[Failure::ZeroToNegativePower, Failure::PowerTooLarge, Failure::ComplexResult],
        },
        Op::Runtime(Routine::TextTabs, args) => match ir.op(ir.list(args)[1]) {
            Op::Int(size) if i32::try_from(size).is_ok() => &[],
            _ => &[Failure::IntTooLarge],
        },
        Op::Runtime(Routine::RoundTo, _) => &[Failure::RoundedTooLarge],
        Op::Unary(Unary::CheckedTruncate, _) => &[Failure::NanToInt, Failure::InfinityToInt],
        Op::Runtime(Routine::ListReplace, args) => match (ir.op(ir.list(args)[1]), ir.op(ir.list(args)[4])) {
            (_, Op::Int(1)) | (Op::Null, _) => &[],
            _ => &[Failure::SliceSize],
        },
        Op::Runtime(Routine::NotAsMany, _) => &[Failure::TooManyParts, Failure::TooFewParts],
        Op::Runtime(Routine::WrongCount, _) => &[Failure::OtherCount],
        Op::Runtime(Routine::MathDomain, _) => &[Failure::OutsideDomain],
        Op::Runtime(Routine::ListLast, _) => &[Failure::PopFromEmpty, Failure::PopOutOfRange],
        Op::Runtime(Routine::ListHasFloat, _) => &[Failure::NanInList],
        Op::Runtime(..) => return None,
        _ => &[],
    })
}

/// The effects of every function, including those of the functions that it calls.
pub fn effects(
    source: &Source,
    program: &typhon_lower::Program,
    guards: &Guards,
    functions: &[Function],
) -> Vec<Effects> {
    let owners = program.owners();
    // Private variables of the library aren't effects that a user could look up.
    let name = |global: u32| {
        let variable = program.checked.module.get(owners[global as usize] as usize)?;
        let name = program.tree.name(variable.name());
        match source.file_of(variable.first) {
            file if !Source::is_library(file) => Some(name.to_string()),
            file => (!name.starts_with('_')).then(|| format!("{}.{name}", source.files()[file].module)),
        }
    };
    let mut all: Vec<Effects> = functions
        .iter()
        .map(|ir| {
            let mut effects = Effects::default();
            // What is written into a text isn't printed.
            let mut is_text = false;
            for v in ir.all_blocks().flat_map(|block| ir.body(block)) {
                match ir.op(v) {
                    Op::Load(global) => effects.reads.extend(name(global)),
                    Op::Store(global, _) => {
                        effects.sets.extend(name(global).filter(|_| !source.is_built_in(ir.places[v.0 as usize].span)));
                    }
                    Op::Print(_) => effects.prints |= !is_text,
                    Op::Runtime(Routine::TextStart, _) => is_text = true,
                    Op::Runtime(Routine::TextEnd, _) => is_text = false,
                    Op::Runtime(routine, _) => {
                        use Routine::*;
                        effects.prints |= !is_text
                            && matches!(
                                routine,
                                PrintInt | PrintFloat | PrintBool | PrintText | PrintObject | PrintString | WordPrint
                            );
                    }
                    _ => {}
                }
                let place = ir.places[v.0 as usize];
                for cause in
                    guards.causes(ir, v).into_iter().filter(|&cause| !is_sound(source, program.tree, ir, v, cause))
                {
                    if let Some(cause) = guards.leaving(ir, place, cause) {
                        let span = written(source, ir, place).unwrap_or(place.span);
                        if source.is_built_in(place.span) && !guards.is_possible(ir, v, cause, place.span) {
                            continue;
                        }
                        effects.causes.entry(cause).or_default().insert((span.lo, span.hi));
                    }
                }
            }
            effects
        })
        .collect();
    // Callees come before their callers, and functions that call each other are in one group. What
    // the runtime calls and what resumes a generator isn't among them, so with such functions, one
    // round isn't enough.
    let others = program.module() + 1..program.count();
    let is_all = others.is_empty();
    let others = others.map(|function| vec![function]);
    let groups: Vec<Vec<u32>> = others.chain(program.checked.calls.all_groups(program.module())).collect();
    loop {
        let mut changed = false;
        for group in &groups {
            changed |= add_callees(source, program, guards, functions, &mut all, group);
        }
        if !changed || is_all {
            return all;
        }
    }
}

/// Adds the effects of all functions that a group calls. Returns whether that changed any.
fn add_callees(
    source: &Source,
    program: &typhon_lower::Program,
    guards: &Guards,
    functions: &[Function],
    all: &mut [Effects],
    group: &[u32],
) -> bool {
    let mut any = false;
    loop {
        let mut changed = false;
        for &function in group {
            let mut effects = std::mem::take(&mut all[function as usize]);
            let ir = &functions[function as usize];
            for v in ir.all_blocks().flat_map(|block| ir.body(block)).filter(|&v| !guards.hands_on(ir, v)) {
                let place = &ir.places[v.0 as usize];
                for (callee, is_recursive) in callees(program, ir, v, group) {
                    if is_recursive {
                        let places = effects.causes.entry(Failure::Recursion.into()).or_default();
                        changed |= places.insert((place.span.lo, place.span.hi));
                    }
                    if callee != function {
                        let other = std::mem::take(&mut all[callee as usize]);
                        // Code that comes with Python isn't in the user's source, but the call that
                        // needs it is.
                        let here = written(source, ir, *place).map(|span| (span.lo, span.hi));
                        let at = |cause, origin: (u32, u32)| {
                            let start = Span::new(origin.0, origin.1);
                            match source.is_built_in(start) {
                                true => guards.is_possible(ir, v, cause, start).then_some(here.unwrap_or(origin)),
                                false => Some(origin),
                            }
                        };
                        let leaving =
                            |cause| guards.leaving(ir, *place, cause).filter(|_| !is_ruled_out(program, ir, v, cause));
                        changed |= effects.add(&other, leaving, at);
                        all[callee as usize] = other;
                    }
                }
            }
            all[function as usize] = effects;
        }
        any |= changed;
        if !changed || group.len() == 1 {
            return any;
        }
    }
}

/// Whether the arguments of a call rule out an exception. A path that is written in the source
/// either contains a null character or doesn't.
pub fn is_ruled_out(program: &typhon_lower::Program, ir: &Function, v: Val, cause: Cause) -> bool {
    match (ir.op(v), cause) {
        (Op::Call(callee, args), Cause::By(Routine::FileOpen, "ValueError")) if is_open(program, callee) => {
            matches!(ir.op(ir.list(args)[0]), Op::Text(text) if !ir.texts[text as usize].contains('\0'))
        }
        // What an `except*` does in the background has no mistakes of the program in it.
        (Op::Call(callee, _), _) => {
            let class = program.tree.functions.get(callee as usize).and_then(|function| function.class);
            class.is_some_and(|class| is_for_groups(program.tree, class))
        }
        _ => false,
    }
}

/// Whether this is a class of the library that takes groups of exceptions apart for an `except*`.
pub fn is_for_groups(tree: &Tree, class: u32) -> bool {
    let class = &tree.classes[class as usize];
    class.file as usize == Source::FUNCTIONS && matches!(tree.name(class.name), "_Star" | "_Nodes")
}

/// Whether the library makes sure that this never happens. Where a function of a module can really
/// fail, the module has a message for it. Only the built-in functions pass on the failure of an
/// operator.
pub fn is_sound(source: &Source, tree: &Tree, ir: &Function, v: Val, cause: Cause) -> bool {
    use Failure::*;
    let place = ir.places[v.0 as usize];
    if !source.is_built_in(place.span) {
        return false;
    }
    if Source::is_everywhere(source.file_of(place.span.lo)) {
        let is_here = |f: &typhon_syntax::Function| f.class.is_some_and(|class| is_for_groups(tree, class));
        return tree.functions.iter().any(|f| is_here(f) && tree.is_in_body(f, place.span));
    }
    let own =
        [DivideByZero, NegativeShift, IndexOutOfRange, AssignOutOfRange, TextOutOfRange, PopFromEmpty, PopOutOfRange];
    match (ir.op(v), cause) {
        (Op::Check(.., Some(_)), _) => false,
        // A generator is resumed by a loop of the program, which can change everything.
        (_, Cause::Fails(failure)) if matches!(Failure::ALL[failure as usize], DictResized | SetResized) => {
            !tree.functions.iter().any(|f| f.yields && tree.is_in_body(f, place.span))
        }
        (_, Cause::Fails(failure)) => own.contains(&Failure::ALL[failure as usize]),
        (_, Cause::By(routine, _)) => routine == Routine::NoKey,
        _ => false,
    }
}

/// Whether this is Python's built-in `open`.
pub fn is_open(program: &typhon_lower::Program, function: u32) -> bool {
    let tree = program.tree;
    function < tree.prelude.functions && {
        let f = &tree.functions[function as usize];
        f.class.is_none() && tree.name(f.name) == "open" && tree.modules[f.file as usize] == "io"
    }
}

/// The functions that an operation calls, and whether each of them can lead back to the `group`.
pub fn callees(program: &typhon_lower::Program, ir: &Function, v: Val, group: &[u32]) -> Vec<(u32, bool)> {
    match ir.op(v) {
        Op::Call(callee, _) => {
            let is_same = |&function: &u32| program.written(function) == program.written(callee);
            vec![(callee, group.iter().any(is_same))]
        }
        Op::Runtime(routine, args) if routine.asks() => {
            let types = ir.list(args).iter().map(|&v| ir.ty(v));
            let hooks = program.hooks_of(routine, types).map(|hooked| hooked.function);
            hooks.map(|function| (function, program.recursive[function as usize])).collect()
        }
        _ => vec![],
    }
}

//! Finds operations that fail every time they run. Such a mistake needs no run to be found.
//!
//! A place only counts if every copy of its code fails. If a loop was unrolled for each of its
//! items, one copy could fail behind a test that the compiler can't follow.

use crate::effects::is_open;
use crate::parts;
use crate::raises::{Cause, Guards};
use std::collections::{HashMap, HashSet};
use typhon_abi::reading;
use typhon_base::{Diagnostic, Source, Span};
use typhon_check::Locals;
use typhon_ir::{
    Block, End, Fact, Failure, Function, GENERATOR, LAMBDA, Op, Order, Place, Range, Ranges, Routine, Val,
    endless_ranges,
};
use typhon_lower::Program;
use typhon_syntax::Tree;

/// A place in the source, followed by the calls that lead there, from the inside out.
type Trace = Vec<Span>;

/// What all copies of a test have in common.
type Copied = (Trace, Failure, Option<Order>);

/// Something that can fail, and whether it always does.
struct Test {
    at: Val,
    failure: Failure,
    /// An operation can have several tests, such as one for a lower and one for an upper limit.
    order: Option<Order>,
    fails: bool,
    /// For an index: its range, and that of the length of the list.
    index: Range,
    limit: Range,
}

/// Finds what fails every time. With `keeps`, the program keeps its functions for compiling it
/// later.
pub fn certain(source: &Source, program: &Program, keeps: bool) -> Vec<Diagnostic> {
    let tree = program.tree;
    let first = tree.prelude.functions;
    // The code of a pattern has no types yet, so its operations mean nothing. An enum without
    // members only has its methods for those below it, which have their own copies.
    let is_open = |function: u32| {
        let class = tree.functions.get(function as usize).and_then(|code| code.class);
        class.is_some_and(|class| tree.classes[class as usize].is_open)
    };
    let written = (first..program.count()).filter(|&function| !tree.is_pattern(function) && !is_open(function));
    let written: Vec<u32> = written.collect();
    let looks = typhon_native::for_each(program, &written, |locals, function| {
        let (ir, tests) = tests(program, locals, function, keeps);
        let itself = endless(&ir, function).map(|call| (program.name(function), ir.places[call.0 as usize].span));
        (tests.iter().any(|test| test.fails), itself)
    });
    let endless = looks.iter().filter_map(|look| look.1).map(|(name, span)| {
        let why = format!("`{name}` calls itself every time, so it never returns");
        Diagnostic::new("E0402", "this always raises `RecursionError`", span, why)
    });
    let mut problems: Vec<Diagnostic> = endless.collect();
    let (suspects, others): (Vec<_>, Vec<_>) = written.iter().zip(&looks).partition(|(_, look)| look.0);
    if suspects.is_empty() {
        return problems;
    }
    let mut locals = Locals::new(&tree.symbols);
    let guards = Guards::new(source, program);
    // The number of copies of each place, and how many of them fail.
    let mut copies: HashMap<Copied, (u32, u32)> = HashMap::new();
    let mut found = vec![];
    for (&function, _) in suspects {
        let (ir, tests) = tests(program, &mut locals, function, keeps);
        for test in tests {
            let place = ir.places[test.at.0 as usize];
            let trace = trace(source, &ir, place);
            // Routines raise their own exceptions, but those can be caught, too.
            let cause = test.failure.exception().map_or(test.failure.into(), Cause::Named);
            let is_sure = || trace.last().is_some_and(|&claim| is_sure(&ir, test.at, claim));
            let is_caught = || guards.catch(&ir, place, cause) || guards.might_catch(&ir, place);
            let fails = test.fails && !is_caught() && is_sure();
            let count = copies.entry((trace.clone(), test.failure, test.order)).or_default();
            *count = (count.0 + 1, count.1 + fails as u32);
            if fails && count.1 == 1 && !trace.is_empty() {
                let why = why(source, tree, &ir, &test, &trace);
                found.push((trace, (test.failure, test.order), why));
            }
        }
    }
    if !found.is_empty() {
        // The other functions only matter for what fails somewhere, and few programs get here.
        let all_of = |(trace, (failure, order), _): &(Trace, (Failure, Option<Order>), _)| {
            (1..=trace.len()).map(|inner| (trace[..inner].to_vec(), *failure, *order)).collect::<Vec<Copied>>()
        };
        let wanted: HashSet<Copied> = found.iter().flat_map(all_of).collect();
        let others: Vec<u32> = others.into_iter().map(|(&function, _)| function).collect();
        let more = typhon_native::for_each(program, &others, |locals, function| {
            let (ir, tests) = tests(program, locals, function, false);
            let copy = |test: &Test| (trace(source, &ir, ir.places[test.at.0 as usize]), test.failure, test.order);
            tests.iter().map(copy).filter(|copy| wanted.contains(copy)).collect::<Vec<_>>()
        });
        more.into_iter().flatten().for_each(|copy| copies.entry(copy).or_default().0 += 1);
    }
    let is_certain = |trace: &[Span], (failure, order): (Failure, Option<Order>)| {
        copies.get(&(trace.to_vec(), failure, order)).is_some_and(|&(all, failing)| all == failing)
    };
    // If a function fails for every caller, then no call is to blame.
    found.retain(|(trace, test, _)| {
        is_certain(trace, *test) && (1..trace.len()).all(|inner| !is_certain(&trace[..inner], *test))
    });
    // What comes after the first one in the same call never runs.
    let mut calls = HashSet::new();
    let is_call = |trace: &Trace| trace.len() > 1;
    found.retain(|(trace, (failure, _), _)| !is_call(trace) || calls.insert((trace.last().copied(), *failure)));
    problems.extend(found.into_iter().map(|(trace, (failure, _), why)| problem(&trace, failure, why)));
    problems.sort_by_key(|problem| (problem.main.span.lo, problem.main.span.hi));
    problems
}

fn problem(trace: &[Span], failure: Failure, (mut why, help): (String, Option<String>)) -> Diagnostic {
    let what = if trace.len() == 1 { "this" } else { "this call" };
    let (code, title) = match failure.exception() {
        Some(name) => ("E0402", format!("{what} always raises `{name}`")),
        // The library says what is missing.
        None if failure == Failure::NotYet => ("E0901", std::mem::take(&mut why)),
        None => ("E0901", failure.message().to_string()),
    };
    let problem = match trace {
        [place] => Diagnostic::new(code, title, *place, why),
        [inside, .., call] => Diagnostic::new(code, title, *call, "").also(*inside, why),
        [] => unreachable!("somebody wrote it"),
    };
    match help {
        Some(help) => problem.help(help),
        None => problem,
    }
}

/// Whether an operation runs whenever the expression around it does. Otherwise, a test inside of
/// the expression decides, such as one in a function that it calls.
fn is_sure(ir: &Function, at: Val, claim: Span) -> bool {
    let home = ir.home(at);
    // Follows the blocks after `from`, but not through `home` or the test, until one is found.
    let search = |from: Block, test: Block, is_found: &dyn Fn(Block) -> bool| {
        let (mut seen, mut open) = (vec![false; ir.blocks.len()], vec![from]);
        while let Some(block) = open.pop() {
            if is_found(block) {
                return true;
            }
            if block != test && block != home && !std::mem::replace(&mut seen[block.0 as usize], true) {
                open.extend(ir.block(block).end.targets().map(|target| target.block));
            }
        }
        false
    };
    let gets_there = |from: Block, test: Block| search(from, test, &|block| block == home);
    // `next(x for x in xs if x > 1)` has two ways to the end of its loop, and one out of it.
    let gets_past = |from: Block, test: Block| {
        search(from, test, &|block| block == test || block != home && matches!(ir.block(block).end, End::Return(_)))
    };
    // The loop of a generator is inside of the call that goes over it, although nothing calls that
    // loop.
    let is_inside =
        |test: Block| ir.trace_from(ir.block(test).place).any(|(_, span)| claim.lo <= span.lo && span.hi <= claim.hi);
    ir.all_blocks().filter(|&test| is_inside(test) && !gets_there(Block(0), test)).all(|test| {
        let End::Branch(_, yes, no) = ir.block(test).end else { return true };
        let sides = [yes.block, no.block];
        gets_there(sides[0], test) == gets_there(sides[1], test) && !sides.iter().any(|&side| gets_past(side, test))
    })
}

/// Everything in a function that Python tests, and what is known about it.
fn tests(program: &Program, locals: &mut Locals, function: u32, keeps: bool) -> (Function, Vec<Test>) {
    let mut ir = program.function(function, locals);
    if keeps {
        program.keep(function, ir.clone());
    }
    if ir.is_unused {
        return (ir, vec![]);
    }
    let mut found = vec![];
    // Ints can have any size here, because one beyond 64 bits doesn't end the function.
    let ranges = endless_ranges(&mut ir, &[], |fact: Fact| {
        // `TooBig` is about numbers that need more space, which isn't a mistake. `Raised` and
        // `Passed` only pass on a failure from somewhere else. With `NoObjects`, only one of
        // several classes may be abstract.
        if !matches!(fact.failure, Failure::TooBig | Failure::Raised | Failure::Passed | Failure::NoObjects) {
            let Fact { value: at, failure, op, works, left: index, right: limit, .. } = fact;
            let order = if let Op::Compare(order, ..) = op { Some(order) } else { None };
            found.push(Test { at, failure, order, fails: works == Some(false), index, limit });
        }
    });
    for at in ir.all_blocks().flat_map(|block| ir.body(block)) {
        if let Some((failure, fails)) = refuses(program, &ir, &ranges, at) {
            found.push(Test { at, failure, order: None, fails, index: Range::ALL, limit: Range::ALL });
        }
    }
    (ir, found)
}

/// The call with which a function calls itself, if there is no way around it.
fn endless(ir: &Function, function: u32) -> Option<Val> {
    let is_itself = |v: Val| matches!(ir.op(v), Op::Call(callee, _) if callee == function);
    // Any other exception could be the way in which the function ends.
    let is_plain = |v: Val| !ir.can_raise(v);
    let (mut seen, mut open, mut found) = (vec![false; ir.blocks.len()], vec![Block(0)], None);
    while let Some(block) = open.pop() {
        if std::mem::replace(&mut seen[block.0 as usize], true) {
            continue;
        }
        match ir.body(block).find(|&v| is_itself(v) || !is_plain(v)) {
            Some(v) if is_itself(v) => found = found.or(Some(v)),
            Some(_) => return None,
            None => match ir.block(block).end {
                // Something from outside can end a loop.
                End::Jump(to) if to.block <= block => return None,
                End::Branch(_, yes, no) if yes.block <= block || no.block <= block => return None,
                End::Jump(_) | End::Branch(..) => open.extend(ir.block(block).end.targets().map(|to| to.block)),
                End::Return(_) | End::Never | End::Open => return None,
            },
        }
    }
    found
}

/// Whether a routine rejects its arguments, if that is known.
fn refuses(program: &Program, ir: &Function, ranges: &Ranges, at: Val) -> Option<(Failure, bool)> {
    let text = |v: Val| if let Op::Text(text) = ir.op(v) { Some(ir.texts[text as usize].as_str()) } else { None };
    let number = |v: Val| Some(ranges.at(at, v)).filter(|range| range.lo == range.hi).map(|range| range.lo);
    let (routine, args) = match ir.op(at) {
        Op::Runtime(routine, args) => (routine, ir.list(args)),
        // The versions for bytes never get more than four arguments, and their mode is always valid.
        Op::Call(callee, args) if is_open(program, callee) && ir.list(args).len() > 4 => {
            return Some((Failure::WrongMode, reading::mode(text(ir.list(args)[1])?).is_err()));
        }
        _ => return None,
    };
    Some(match routine {
        Routine::TextToInt => match number(args[1])? {
            base @ (0 | 2..=36) => (Failure::NotANumber, reading::digits(plain(text(args[0])?)?, base).is_none()),
            _ => (Failure::WrongBase, true),
        },
        Routine::NotOneLetter => (Failure::NotACharacter, true),
        Routine::MathDomain => (Failure::OutsideDomain, true),
        Routine::TextToFloat => (Failure::NotAFloat, reading::float(plain(text(args[0])?)?).is_none()),
        _ => return None,
    })
}

/// Only ASCII, because the runtime also accepts the digits of other scripts.
fn plain(text: &str) -> Option<&str> {
    text.is_ascii().then_some(text)
}

/// The place of an operation and the calls around it, as far as they are in the program's own
/// source. What `map(lambda ...)` calls and the parts of a generator aren't calls in the source.
fn trace(source: &Source, ir: &Function, at: Place) -> Trace {
    let mut is_inside = false;
    let calls = ir.trace_from(at).filter(|&(function, span)| {
        let is_call = !source.is_built_in(span) && !is_inside;
        is_inside = is_call && matches!(function, GENERATOR | LAMBDA);
        is_call
    });
    calls.map(|(_, span)| span).collect()
}

/// The reason, and what helps.
fn why(source: &Source, tree: &Tree, ir: &Function, test: &Test, trace: &[Span]) -> (String, Option<String>) {
    use Failure::*;
    let args = match ir.op(test.at) {
        Op::Runtime(_, args) | Op::Call(_, args) => ir.list(args),
        _ => &[],
    };
    let text = |arg: usize| match args.get(arg).map(|&v| ir.op(v)) {
        Some(Op::Text(text)) => ir.texts[text as usize].as_str(),
        _ => "",
    };
    let number = |arg: usize| if let Some(Op::Int(n)) = args.get(arg).map(|&v| ir.op(v)) { n } else { 0 };
    let shown = |text: &str| format!("{text:?}");
    // The library has a message of its own.
    if let Op::Check(_, _, Some(message)) = ir.op(test.at) {
        return (ir.texts[message as usize].clone(), None);
    }
    // If a single call is to blame, others can succeed.
    let (always, here) = if trace.len() == 1 { ("always ", "here") } else { ("", "for this call") };
    let sides = parts(tree).sides.get(&trace[0]).copied();
    let name = |span: Span| source.snippet(span).split_whitespace().collect::<Vec<_>>().join(" ");
    let is_literal = |text: &str| text.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit());
    match test.failure {
        DivideByZero => match sides.map(|(_, right)| name(right)).filter(|right| !is_literal(right)) {
            Some(right) => (format!("`{right}` is {always}0 {here}"), None),
            None => ("this divides by zero".into(), None),
        },
        IndexOutOfRange | AssignOutOfRange | TextOutOfRange => {
            let (what, one, many) = match test.failure {
                TextOutOfRange => ("text", "character", "characters"),
                _ => ("list", "item", "items"),
            };
            let why = match (test.limit.lo, test.limit.hi) {
                (0, 0) => format!("the {what} is {always}empty {here}"),
                (1, 1) => format!("the {what} has only one {one} {here}"),
                (lo, hi) if lo == hi && test.index.hi < 0 => {
                    format!("the {what} has {lo} {many} {here}, so its lowest index is -{lo}")
                }
                (lo, hi) if lo == hi => format!("the {what} has {lo} {many} {here}, so its last index is {}", lo - 1),
                _ => format!("this is always outside of the {what}"),
            };
            (why, None)
        }
        PopFromEmpty | EmptyMinimum | EmptyMaximum => (format!("the list is {always}empty {here}"), None),
        GivenTwice => (format!("the dictionary {always}has a name that is also given on its own"), None),
        WrongNames => (format!("the names in the dictionary are {always}not those of the parameters"), None),
        NoneAttribute | NoneItems => (format!("this is {always}`None` {here}"), None),
        CharacterRange => ("characters have the numbers from 0 to 1114111".into(), None),
        NegativeShift => match sides.map(|(_, right)| name(right)).filter(|right| !is_literal(right)) {
            Some(right) => (format!("`{right}` is {always}below zero {here}"), None),
            None => ("a distance can't be below zero".into(), None),
        },
        NotANumber => {
            let is_float = reading::float(text(0)).is_some();
            let help = is_float.then(|| "`float` can read it".to_string());
            (format!("{} isn't a whole number", shown(text(0))), help)
        }
        OutsideDomain => match ir.op(args[0]) {
            Op::Float(value) => (format!("{}, got {value:?}", text(1)), None),
            _ => (text(1).to_string(), None),
        },
        NotAFloat => (format!("{} isn't a number", shown(text(0))), None),
        WrongBase => ("a base is 0 or between 2 and 36".into(), None),
        NotACharacter => {
            let count = args.first().map(|&v| ir.op(v));
            let why = "this needs exactly one character".to_string();
            (if let Some(Op::Int(count)) = count { format!("{why}, and the text has {count}") } else { why }, None)
        }
        NotOneFill => ("this fills up with exactly one character, and this text isn't one".into(), None),
        EmptySeparator => ("there is nothing to split at".into(), Some("`list(text)` gives all characters".into())),
        ZeroStep | ZeroSliceStep => ("a step of 0 never gets anywhere".into(), None),
        WrongMode if reading::mode(text(1)) == Err(None) => {
            let help = "leave these arguments out, or the `b`";
            ("a file with bytes has no encoding, `errors` or `newline`".into(), Some(help.into()))
        }
        WrongMode => {
            let help = "a mode is one of `r`, `w`, `a` or `x`, and `+` to read and write";
            (format!("{} isn't a mode", shown(text(1))), Some(help.into()))
        }
        DictResized | SetResized => {
            let help = "go over a copy, for example `for key in list(d):`";
            ("the loop goes over what changes here".into(), Some(help.into()))
        }
        OtherCount => {
            let lines: Vec<&str> = text(0).lines().collect();
            let count = number(1) as usize;
            let line = lines.get(count).or(lines.last()).copied().unwrap_or_default();
            (line.replace('#', &(count as i64 + number(2)).to_string()), None)
        }
        TooFewParts => {
            let least = if number(2) == 1 { "at least " } else { "" };
            (format!("this needs {least}{} items, and there are {}", number(1), number(0)), None)
        }
        failure if failure.exception().is_none() => (String::new(), None),
        failure => (failure.message().into(), None),
    }
}

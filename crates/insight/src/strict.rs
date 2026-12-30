//! Strict mode: whatever Python has to check must be proven before the program runs.
//!
//! Every function is judged by itself and not by its current calls, so a new call somewhere else
//! can't break it. What strict mode accepts has no hidden checks in `typhon build`. For exceptions,
//! the whole program counts, see [`crate::uncaught`].

use crate::raises::Guards;
use crate::uncaught::uncaught;
use crate::{Parts, effects, parts, words};
use std::collections::{HashMap, HashSet};
use typhon_base::{Diagnostic, Source, Span};
use typhon_check::{Kind, Ty, not_always_set};
use typhon_ir::{Block, Fact, Failure, Function, Op, Part, Place, Range, Type, Unary, Val, float_given};
use typhon_syntax::{Builtin, Expr, Param, StmtId, StmtKind, Sym, Tree};

pub fn strict(source: &Source, program: &typhon_lower::Program) -> Vec<Diagnostic> {
    let all: Vec<u32> = (0..program.count()).collect();
    let guards = Guards::new(source, program);
    let looks = typhon_native::for_each(program, &all, |locals, function| {
        let mut ir = program.function(function, locals);
        let problems = open(source, program, &guards, function, &ir);
        typhon_ir::ranges(&mut ir, |_| {});
        (ir, problems)
    });
    let (functions, problems): (Vec<Function>, Vec<_>) = looks.into_iter().unzip();
    let mut seen = HashSet::new();
    let problems = problems.into_iter().flatten().filter(|(span, _)| seen.insert(*span));
    let mut problems: Vec<Diagnostic> = problems.map(|(_, problem)| problem).collect();
    let effects = effects::effects(source, program, &guards, &functions);
    problems.extend(uncaught(source, program, &guards, &functions, &effects, &seen));
    problems.extend(shared_defaults(source, program, &guards));
    problems.sort_by_key(|p| (p.main.span.lo, p.main.span.hi));
    problems
}

/// Python evaluates a default only once, so all calls share a list there.
fn shared_defaults(source: &Source, program: &typhon_lower::Program, guards: &Guards) -> Vec<Diagnostic> {
    let (tree, mut problems) = (program.tree, vec![]);
    for function in (0..tree.functions.len() as u32).filter(|&function| guards.is_written(function)) {
        let f = &tree.functions[function as usize];
        if f.remarks.is_hidden {
            // The parser made it for a data class, with a new value for each object.
            continue;
        }
        for param in tree.params(f) {
            let (Some(default), Some(ty)) = (param.default, param.ty) else { continue };
            let what = match program.checked.ty(default) {
                // A tuple can't be changed. An empty one can stand for a list that is only read.
                ty if program.checked.known.kind(ty) == Some(Kind::Tuple) => continue,
                _ if source.snippet(tree.span(default)).starts_with('(') => continue,
                Ty::List(_) | Ty::Empty(Kind::List) => "list",
                Ty::Dict(_) | Ty::Empty(Kind::Dict) => "dictionary",
                Ty::Set(_) | Ty::Empty(Kind::Set) => "set",
                _ => continue,
            };
            let (span, name) = (tree.span(default), tree.name(param.name));
            let why = "Python makes it once, and not for every call";
            let problem = Diagnostic::new("E0404", format!("all calls share this {what}"), span, why);
            let text = format!("make a new one in every call that doesn't give `{name}`");
            problems.push(match first_line(source, tree, function) {
                Some((first, before)) => {
                    let end = tree.span(ty).hi;
                    let new = format!("if {name} is None:\n{before}    {name} = {}\n{before}", source.snippet(span));
                    let edits = [(Span::new(end, end), " | None".into()), (span, "None".into())];
                    problem.fix(text, [&edits[..], &[(Span::new(first, first), new)]].concat())
                }
                None => problem.help(text),
            });
        }
    }
    problems
}

/// Where the first statement of a function starts after its docstring, and the indentation of its
/// line. `None` if the function is on one line, where nothing can be inserted.
fn first_line<'s>(source: &'s Source, tree: &Tree, function: u32) -> Option<(u32, &'s str)> {
    let f = &tree.functions[function as usize];
    let is_text = |id: StmtId| matches!(tree[id].kind, StmtKind::Expr(e) if matches!(tree[e], Expr::Str(_)));
    let first = tree.block(f.body.0, f.body.1).find(|&id| !is_text(id)).map(|id| tree.stmt_span(id).lo)?;
    let line = source.line_at(first).1;
    let before = source.line_text(line).split(|c: char| !c.is_whitespace()).next().unwrap_or("");
    (line + before.len() == first as usize).then_some((first, before))
}

/// What isn't proven in a function.
fn open(
    source: &Source,
    program: &typhon_lower::Program,
    guards: &Guards,
    function: u32,
    ir: &Function,
) -> Vec<(Span, Diagnostic)> {
    if !guards.is_written(function) {
        return vec![];
    }
    let tree = program.tree;
    let mut found: HashMap<Span, Vec<Fact>> = HashMap::new();
    // Inlined code is judged in its own function. The code of a generator only exists as inlined
    // code.
    let is_own = |mut place: Place| loop {
        let frame = ir.frames[place.frame as usize];
        match frame.called {
            Some(called) if frame.function >= program.count() || program.is_generator(frame.function) => place = called,
            called => break called.is_none(),
        }
    };
    for fact in unproven(ir, &[]) {
        let place = ir.places[fact.value.0 as usize];
        if !is_own(place) {
            continue;
        }
        // A handler shows that the failure is expected.
        if !source.is_built_in(place.span) && !guards.catch(ir, place, fact.failure.into()) {
            found.entry(place.span).or_default().push(fact);
        }
    }
    if found.is_empty() {
        return vec![];
    }
    let parts = parts(tree);
    let mut found: Vec<_> = found.into_iter().collect();
    found.sort_by_key(|(span, _)| (span.lo, span.hi));
    let has_numbers = found.iter().any(|(_, facts)| is_about_numbers(&facts[0]));
    let mut limits = if has_numbers { limits(ir) } else { None };
    if limits.as_ref().is_some_and(|limits| !can_have_limits(tree, function, limits)) {
        limits = None;
    }
    let are_all = found.iter().all(|(_, facts)| is_about_numbers(&facts[0]));
    let is_limited = limits.is_some();
    let mut problems = vec![];
    for (span, facts) in found {
        let fact = &facts[0];
        if let (Failure::NotSet | Failure::NotSetHere, Some(&(name, first))) =
            (fact.failure, program.checked.unset.get(&span.lo))
        {
            problems.push((span, not_always_set(tree, name, first)));
            continue;
        }
        let is_number = is_about_numbers(fact);
        let cases: Vec<words::Case> = facts.iter().map(words::Case::from).collect();
        let (what, why) = words::doubt(source, &parts, span, &cases);
        let title = format!("this{}", what.strip_prefix("it").unwrap_or(&what));
        let problem = Diagnostic::new("E0401", title, span, why);
        let problem = match limits.take_if(|_| is_number) {
            // One line proves the whole function, so one problem offers it.
            None if is_number && is_limited => problem,
            Some(limits) => with_assert(source, tree, function, &limits, are_all, problem),
            None => help(source, tree, function, ir, &parts, span, fact, problem),
        };
        problems.push((span, problem));
    }
    problems
}

/// Whether strict mode asks for a proof that this can't happen.
///
/// The other failures are what a call is there to find out, such as whether a text is a number. For
/// those, it is enough that something catches them. Nothing can prove that a float from a list
/// isn't NaN, so failures that need a NaN are left to `typhon why`.
pub fn needs_proof(failure: Failure) -> bool {
    use Failure::*;
    matches!(
        failure,
        TooBig
            | DivideByZero
            | NegativeShift
            | IndexOutOfRange
            | AssignOutOfRange
            | TextOutOfRange
            | PopFromEmpty
            | PopOutOfRange
            | EmptyMinimum
            | EmptyMaximum
            | NoneAgain
            | NotSet
            | NotSetHere
            | NoAttribute
            | NanToInt
            | InfinityToInt
            | CharacterRange
            | EmptySum
            | OtherClass
            | OtherCast
            | OtherAny
            | OtherEqual
            | OtherLiteral
            | SameValue
            | OtherArgument
            | NotOwnClass
            | AmountBelowZero
            | ComplexResult
            | FractionResult
            | HalfCharacter
    )
}

/// Whether limits for numbers can prove it. The length of a list can't be limited that way.
fn is_about_numbers(fact: &Fact) -> bool {
    use Failure::*;
    let others = [
        PopFromEmpty,
        PopOutOfRange,
        EmptyMinimum,
        EmptyMaximum,
        NoneAgain,
        NotSet,
        NotSetHere,
        NoAttribute,
        EmptySum,
        OtherClass,
        OtherCast,
        OtherAny,
        OtherEqual,
        OtherLiteral,
        SameValue,
        OtherArgument,
        NotOwnClass,
    ];
    !others.contains(&fact.failure) && !matches!(fact.op, Op::Within(..))
}

/// Says what would prove it, if limits for the parameters can't.
#[allow(clippy::too_many_arguments)]
fn help(
    source: &Source,
    tree: &Tree,
    function: u32,
    ir: &Function,
    parts: &Parts,
    span: Span,
    fact: &Fact,
    problem: Diagnostic,
) -> Diagnostic {
    let text = |span: Span| source.snippet(span);
    let is_name = |text: &str| text.chars().all(|c| c.is_alphanumeric() || "_.".contains(c));
    let help: String = match (fact.op, fact.failure) {
        (_, Failure::PopFromEmpty | Failure::EmptyMinimum | Failure::EmptyMaximum) => {
            "test the list just before this, for example with `if xs:` or `assert len(xs) > 0`".into()
        }
        (_, Failure::EmptySum) if source.snippet(span).starts_with("sum(") && !text(span).contains(',') => {
            let end = Span::new(span.hi - 1, span.hi - 1);
            return problem.fix("start with a float", vec![(end, ", 0.0".into())]);
        }
        (_, Failure::EmptySum) => "start with a float: `sum(xs, 0.0)`".into(),
        (_, Failure::NoneAgain | Failure::OtherClass) => "read it into a variable, and test that".into(),
        (_, Failure::NotSet | Failure::NotSetHere) => {
            format!("give `{}` a value before this point on every path", text(span))
        }
        (_, Failure::NoAttribute) if words::is_name_of_function(text(span)) => {
            let (object, name) = text(span).rsplit_once('.').expect("it ends with that");
            format!("`getattr({object}, \"{name}\", \"\")` always gives a text")
        }
        (_, Failure::NoAttribute) => {
            format!("give `{}` a value on every path, such as `None`", text(span))
        }
        (_, Failure::OtherCast) => "test it with `isinstance` or `is not None` instead of `cast`".into(),
        (_, Failure::OtherAny) => "test it with `isinstance` first, or say what it is instead of `Any`".into(),
        (_, Failure::OtherEqual) => {
            "start the `__eq__` with `if not isinstance(other, ...): return NotImplemented`".into()
        }
        (_, Failure::OtherLiteral) => "end with an `else` or `case _` instead of the last test".into(),
        (_, Failure::SameValue) => "compare them with `==`, or test with `isinstance` first".into(),
        (_, Failure::OtherArgument) => "`str(...)` gives the text of an exception".into(),
        (_, Failure::NotOwnClass) => "`type(self)(...)` makes an object of the same class".into(),
        (Op::Within(index, length), _) => {
            // The index is below the length of one list, and is used for another one.
            let param = |length: Val| match ir.op(length) {
                Op::Part(Part::Length, list) => {
                    let place = ir.params(Block(0)).position(|p| p == list)?;
                    let params = tree.params(tree.functions.get(function as usize)?);
                    // Objects can be split into several parameters, and then the positions don't
                    // match.
                    let is_whole = ir.params(Block(0)).count() == params.len();
                    let param = params.get(place).filter(|_| is_whole)?;
                    let is_list = param.ty.is_some_and(|ty| text(tree.span(ty)).ends_with(']'));
                    is_list.then(|| tree.name(param.name))
                }
                _ => None,
            };
            let counter = ir.loops.iter().filter_map(|l| l.counter).find(|c| index_of(ir, index) == c.param);
            if let (Some(all), Some(counted)) = (param(length), counter.and_then(|c| param(c.high))) {
                return problem.help(format!("before the loop, `assert len({counted}) == len({all})` proves it"));
            }
            let number = |index: &str| index.replace('_', "").parse::<i64>().ok();
            match parts.items.get(&span).map(|&(index, list)| (text(index), text(list))) {
                Some((index, list)) if is_name(list) && number(index).is_some() => {
                    let least = number(index).map_or(0, |i| if i < 0 { -(i + 1) } else { i });
                    let least = words::number(least);
                    format!("test the length just before this, for example with `assert len({list}) > {least}`")
                }
                Some((index, list)) if is_name(index) && is_name(list) => {
                    format!("test it just before this, for example with `assert 0 <= {index} < len({list})`")
                }
                _ => "test the index just before this, for example with `assert 0 <= i < len(xs)`".into(),
            }
        }
        (Op::Compare(_, whole, _), Failure::DivideByZero) if fact.floats => {
            let divisor = parts.sides.get(&span).map(|&(_, right)| right);
            divisor.and_then(|divisor| not_zero(source, ir, whole, divisor)).unwrap_or_else(|| {
                "put what it divides by into a variable, and test that, for example with `assert size > 0.0`".into()
            })
        }
        (_, Failure::ComplexResult) => "test the base just before this, for example with `assert x >= 0.0`".into(),
        (Op::Unary(Unary::CheckedTruncate, _), _) => {
            "limit the float just before this, for example with `assert -1e9 <= x <= 1e9`".into()
        }
        _ => "limit the numbers just before this, with `assert` or `if`".into(),
    };
    problem.help(help)
}

/// What to write so that a division can't fail, if the divisor is a variable or calculated from a
/// single one.
fn not_zero(source: &Source, ir: &Function, whole: Val, divisor: Span) -> Option<String> {
    let is_in_name = |c: char| c.is_alphanumeric() || "_.".contains(c);
    let text = source.snippet(divisor);
    // All values from before the divisor are variables.
    let (mut open, mut before) = (vec![whole], vec![]);
    while let Some(v) = open.pop().filter(|_| before.len() < 2) {
        // An operation in an inlined function belongs to the call of that function.
        let place = |place: &Place| ir.frames[place.frame as usize].called;
        let place = std::iter::successors(Some(ir.places[v.0 as usize]), place).last();
        let span = place.map_or(divisor, |place| place.span);
        let is_inside = divisor.lo <= span.lo && span.hi <= divisor.hi;
        match ir.op(v) {
            Op::Float(_) => {}
            op @ (Op::Unary(..) | Op::Binary(..)) if is_inside => ir.uses(op, |v| open.push(v)),
            // The result of a call, or an item.
            op if is_inside && op != Op::Param => return None,
            _ if before.contains(&v) => {}
            _ => before.push(v),
        }
    }
    let &[variable] = &before[..] else { return None };
    // A name in front of a parenthesis is a function.
    let end = |(at, name): &(usize, &str)| text[at + name.len()..].starts_with('(');
    let starts = |name: &str| name.starts_with(|c: char| c.is_alphabetic() || c == '_');
    let names = text.split(|c| !is_in_name(c)).map(|name| (name.as_ptr() as usize - text.as_ptr() as usize, name));
    let mut names: Vec<&str> = names.filter(|name| starts(name.1) && !end(name)).map(|name| name.1).collect();
    names.dedup();
    let &[name] = &names[..] else { return None };
    let (_, limit) =
        (LIMITS.iter()).find(|limit| float_given(ir, whole, (variable, limit.0()), 8).is_float_not_zero())?;
    Some(format!("test it just before this, for example with `assert {}`", limit.replace('x', name)))
}

/// A range for floats, and how to write it for `x`.
type Limit = (fn() -> Range, &'static str);

/// The widest first.
const LIMITS: [Limit; 4] = [
    (|| Range::NOT_ZERO, "x != 0.0"),
    (|| Range::ABOVE_ZERO, "x > 0.0"),
    (|| Range::floats(1e-100, f64::INFINITY), "x >= 1e-100"),
    (|| Range::floats(1e-100, 1e100), "1e-100 <= x <= 1e100"),
];

/// The index as it was written. A negative one counts from the end.
fn index_of(ir: &Function, index: Val) -> Val {
    match ir.op(index) {
        Op::Select(_, _, plain) => plain,
        _ => index,
    }
}

/// The checks that stay if the parameters are in the `given` ranges.
fn unproven(ir: &Function, given: &[Range]) -> Vec<Fact> {
    let mut open = vec![];
    // The same steps as for `typhon build`, so both reach the same conclusions.
    let mut ir = ir.clone();
    typhon_ir::choose_loops(&mut ir);
    typhon_ir::ranges_given(&mut ir, given, |fact| {
        if fact.works != Some(true) && needs_proof(fact.failure) {
            open.push(fact);
        }
    });
    open
}

/// Round numbers for limits, the largest first.
fn powers() -> impl Iterator<Item = i64> {
    (1..=18).rev().map(|digits| 10_i64.pow(digits))
}

/// The widest limits for the parameters that prove everything in the function.
fn limits(ir: &Function) -> Option<Vec<Range>> {
    let types: Vec<Type> = ir.params(Block(0)).map(|p| ir.ty(p)).collect();
    let same = |float: Range, range: Range| -> Vec<Range> {
        let limit = |ty: &Type| match ty {
            Type::Int => range,
            Type::Float => float,
            _ => Range::ALL,
        };
        types.iter().map(limit).collect()
    };
    // Closer limits would exclude numbers that the function is meant for.
    let floats = &LIMITS[..if types.contains(&Type::Float) { 2 } else { 1 }];
    let proves = |given: &[Range]| !unproven(ir, given).iter().any(is_about_numbers);
    let ints = || powers().flat_map(|most| [-most, 0, 1].map(|least| Range::new(least, most)));
    let mut tries = floats.iter().flat_map(|float| ints().map(|range| same(float.0(), range)));
    let mut given = tries.find(|given| proves(given))?;
    // Not every parameter needs all of these limits, and some can have wider ones.
    for index in 0..given.len() {
        let most = given[index].hi;
        let (min, max) = (i64::MIN, i64::MAX);
        let wider = powers().take_while(|&wider| wider >= most);
        let wider = wider.flat_map(|m| [(min, m), (-m, max), (-m, m), (0, m), (1, m)]);
        let wider = [(min, max), (0, max), (1, max)].into_iter().chain(wider).map(|(lo, hi)| Range::new(lo, hi));
        let wider: Vec<Range> = match types[index] {
            Type::Float => [Range::ALL].into_iter().chain(LIMITS[..2].iter().map(|limit| limit.0())).collect(),
            _ => wider.collect(),
        };
        for range in wider {
            let old = std::mem::replace(&mut given[index], range);
            if proves(&given) {
                break;
            }
            given[index] = old;
        }
    }
    // If no limit is needed, everything was proven before.
    given.iter().any(|range| *range != Range::ALL).then_some(given)
}

/// Whether an `assert` can compare these parameters with numbers. A parameter of another type can
/// still be a number in the IR, such as an object with a single attribute, or a `T`.
fn can_have_limits(tree: &Tree, function: u32, limits: &[Range]) -> bool {
    let code = &tree.functions[function as usize];
    let is_number = |param: &Param| {
        let name = param.ty.map(|ty| tree[ty]);
        matches!(name, Some(Expr::Name(name)) if [Builtin::Int, Builtin::Float].map(Sym::of).contains(&name))
    };
    let all = tree.params(code);
    !code.remarks.is_overload
        && all.len() == limits.len()
        && all.iter().zip(limits).all(|(param, limit)| *limit == Range::ALL || is_number(param))
}

/// Offers the limits as an `assert` at the start of the function.
fn with_assert(
    source: &Source,
    tree: &Tree,
    function: u32,
    limits: &[Range],
    are_all: bool,
    problem: Diagnostic,
) -> Diagnostic {
    let f = &tree.functions[function as usize];
    let condition = |(param, range): (&Param, &Range)| {
        let name = tree.name(param.name);
        if let Some((_, limit)) = LIMITS.iter().find(|limit| limit.0() == *range) {
            return Some(limit.replace('x', name));
        }
        match (range.lo, range.hi) {
            (i64::MIN, i64::MAX) => None,
            (0, i64::MAX) => Some(format!("{name} >= 0")),
            (1, i64::MAX) => Some(format!("{name} > 0")),
            (lo, i64::MAX) => Some(format!("{name} >= {}", words::number(lo))),
            (i64::MIN, hi) => Some(format!("{name} <= {}", words::number(hi))),
            (lo, hi) => Some(format!("{} <= {name} <= {}", words::number(lo), words::number(hi))),
        }
    };
    let conditions: Vec<String> = tree.params(f).iter().zip(limits).filter_map(condition).collect();
    let assert = format!("assert {}", conditions.join(" and "));
    let text = match are_all {
        true => "with these limits, everything in this function is proven",
        false => "with these limits, all numbers in this function are proven",
    };
    let Some((first, before)) = first_line(source, tree, function) else {
        return problem.help(format!("{text}: `{assert}`"));
    };
    problem.fix(text, vec![(Span::new(first, first), format!("{assert}\n{before}"))])
}

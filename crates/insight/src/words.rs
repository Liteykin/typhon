//! Puts the compiler's reasons into words.

use crate::{Kind, Parts};
use typhon_base::{Source, Span};
use typhon_ir::{Binary, Fact, Failure, Op, Range, Unary};

/// What was known about the two sides of an operation in one of its copies.
pub struct Case {
    op: Op,
    left: Range,
    right: Range,
    floats: bool,
    failure: Failure,
}

impl From<&Fact> for Case {
    fn from(fact: &Fact) -> Case {
        Case { op: fact.op, left: fact.left, right: fact.right, floats: fact.floats, failure: fact.failure }
    }
}

/// Explains all cases of an operation at once.
pub(crate) fn explain(source: &Source, parts: &Parts, span: Span, kind: Kind, cases: &[Case]) -> String {
    let (first, sides) = (&cases[0], known(source, parts, span, cases, true));
    if kind != Kind::Proven {
        let (what, why) = doubt(source, parts, span, cases);
        let what = what.strip_prefix("it ").unwrap_or(&what);
        return match first.op {
            Op::Within(..) if !why.is_empty() => why,
            _ if why.is_empty() => what.into(),
            _ => format!("{what}: {why}"),
        };
    }
    let because = if sides.is_empty() { String::new() } else { format!(": {}", sides.join(" and ")) };
    let left = together(cases).0;
    // Such a limit can only come from the largest possible number of rounds of a loop.
    let far = |bound: i64| bound.unsigned_abs() >= 1 << 61 && bound != i64::MAX && bound != i64::MIN;
    let years = if far(left.lo) || far(left.hi) { ", even if a loop ran for years" } else { "" };
    match (first.op, first.failure) {
        (Op::Within(..), _) => match parts.items.get(&span) {
            Some(&(index, list)) => format!("{} is always inside of {}", name(source, index), name(source, list)),
            None => "always inside of the list".into(),
        },
        (_, Failure::NoneAgain | Failure::NoneFound) => "never `None` here".into(),
        (_, Failure::NotSet | Failure::NotSetHere | Failure::NoAttribute) => "always has a value here".into(),
        (_, Failure::PopFromEmpty | Failure::EmptyMinimum | Failure::EmptyMaximum) => {
            "the list is never empty here".into()
        }
        (Op::Binary(Binary::Ratio, ..), _) => {
            format!("one division, because both sides are exact as floats{because}")
        }
        (Op::Binary(Binary::CheckedFloorDiv | Binary::FloorDiv | Binary::Mod, ..), _) => {
            format!("nothing to check, and no need to round down{because}")
        }
        (_, Failure::DivideByZero) if first.floats => {
            let divisor = parts.sides.get(&span).map_or("the divisor".into(), |&(_, b)| name(source, b));
            match left.is_float_not_zero() && left.float_ends() == (f64::NEG_INFINITY, f64::INFINITY) {
                true => format!("never divides by zero, because {divisor} can't be zero here"),
                false => format!("never divides by zero{because}"),
            }
        }
        (_, Failure::DivideByZero) => format!("never divides by zero{because}"),
        (_, Failure::NegativeShift) => format!("the distance is never negative{because}"),
        (_, Failure::ComplexResult) => format!("never a complex number{because}"),
        (_, Failure::FractionResult) => format!("always an int{because}"),
        (_, Failure::CharacterRange) => format!("always a character{because}"),
        (Op::Unary(Unary::CheckedTruncate, _), _) => format!("one instruction, because it always fits{because}"),
        (_, Failure::TooBig) => format!("always fits in 64 bits{years}{because}"),
        _ => format!("this never fails{because}"),
    }
}

/// What could go wrong, as a sentence about "it", and what is known that doesn't rule it out.
pub(crate) fn doubt(source: &Source, parts: &Parts, span: Span, cases: &[Case]) -> (String, String) {
    let (first, sides) = (&cases[0], known(source, parts, span, cases, false));
    let what = match (first.op, first.failure) {
        (Op::Within(..), failure) => {
            let what = if failure == Failure::TextOutOfRange { "text" } else { "list" };
            let why = parts.items.get(&span).map(|&(index, list)| {
                let (index, list) = (name(source, index), name(source, list));
                format!("{index} could be outside of {list}")
            });
            return (format!("it could be outside of the {what}"), why.unwrap_or_default());
        }
        (_, Failure::NoneAgain) => {
            let why = "it was tested before, but something could have set it to `None` since then";
            return ("it could be `None` again".into(), why.into());
        }
        (_, Failure::NoneFound) => {
            return ("it could be `None`".into(), "nobody wrote down that it can't be".into());
        }
        (_, Failure::NotSet | Failure::NotSetHere) => {
            return ("it might not be set".into(), "not every path to this line gives it a value".into());
        }
        (_, Failure::NoAttribute) if is_name_of_function(source.snippet(span)) => {
            return ("it might not be there".into(), "it could be an object with a `__call__`".into());
        }
        (_, Failure::NoAttribute) => {
            let why = "not every path gives it a value, or a `del` takes it away";
            return ("it might not be there".into(), why.into());
        }
        (_, Failure::PopFromEmpty) => "it could have nothing to take, if the list is empty",
        (_, Failure::EmptyMinimum | Failure::EmptyMaximum) => "it could have no answer, if there are no items",
        (Op::Binary(Binary::Ratio, ..), Failure::TooBig) => {
            "it could need more than one division, if a side is larger than 2**53"
        }
        (_, Failure::DivideByZero) => "it could divide by zero",
        (_, Failure::NegativeShift) => "it could shift by a distance below zero",
        (_, Failure::CharacterRange) => "it could be no character",
        (_, Failure::NanToInt) => "it could be no number at all",
        (_, Failure::InfinityToInt) => "it could be infinite",
        (_, Failure::EmptySum) => "it could be the int 0, which is the sum of no floats in Python",
        (_, Failure::FractionResult) => "it could be a float, if the power is below zero",
        (_, Failure::ComplexResult) => "it could be a complex number, if the base is below zero",
        (_, Failure::TooBig) => "it could need more than 64 bits",
        (_, failure) if failure.exception().is_none() => {
            return ("it could stop the program".into(), failure.message().into());
        }
        (_, failure) => return ("it could fail".into(), failure.message().into()),
    };
    // Only the divisor can be zero.
    let is_divisor = first.failure == Failure::DivideByZero;
    let sides = if is_divisor { &sides[sides.len().saturating_sub(1)..] } else { &sides[..] };
    (what.into(), sides.join(" and "))
}

fn name(source: &Source, part: Span) -> String {
    format!("`{}`", source.snippet(part).split_whitespace().collect::<Vec<_>>().join(" "))
}

/// The ranges that hold in all cases.
fn together(cases: &[Case]) -> (Range, Range) {
    let both = cases.iter().map(|case| (case.left, case.right));
    both.reduce(|a, b| (a.0.or(b.0), a.1.or(b.1))).expect("there is a case")
}

/// What is known about each side that isn't always the same number. Only a proof has to be `exact`:
/// a limit that is one below the largest number doesn't help a reader.
fn known(source: &Source, parts: &Parts, span: Span, cases: &[Case], exact: bool) -> Vec<String> {
    let (first, (left, right)) = (&cases[0], together(cases));
    // `n ** 5` consists of multiplications, and the first one is about `n`.
    let is_power = |&(a, b): &(Span, Span)| source.snippet(Span::new(a.hi, b.lo.max(a.hi))).contains("**");
    let rounded = |range: Range| if exact { range } else { rounded(range) };
    if let (Op::Binary(..), Some(&(base, _))) = (first.op, parts.sides.get(&span).filter(|sides| is_power(sides))) {
        return vec![format!("{} {}", name(source, base), describe(rounded(first.left)))];
    }
    let say = |part: Span, range: Range| {
        let text = if first.floats { describe_floats(range) } else { describe(rounded(range)) };
        (range.lo != range.hi).then(|| format!("{} {text}", name(source, part)))
    };
    let sides: Vec<Option<String>> = match (parts.sides.get(&span), first.op) {
        // These checks are only about the right side.
        (Some(&(_, b)), Op::Compare(..)) => vec![say(b, left)],
        (Some(&(a, b)), _) => vec![say(a, left), say(b, right)],
        (None, _) => vec![],
    };
    let mut sides: Vec<String> = sides.into_iter().flatten().collect();
    // `n * n` has the same side twice.
    sides.dedup();
    sides
}

/// The same range without limits that are close to the largest or the smallest number.
fn rounded(range: Range) -> Range {
    let near = 1 << 10;
    let lo = if range.lo < i64::MIN + near { i64::MIN } else { range.lo };
    Range::new(lo, if range.hi > i64::MAX - near { i64::MAX } else { range.hi })
}

/// Like [`describe`], for the ends of a range of floats.
fn describe_floats(range: Range) -> String {
    let (lo, hi) = range.float_ends();
    let is_least = lo == 5e-324;
    match (lo == f64::NEG_INFINITY, hi == f64::INFINITY) {
        (true, true) => "can be any number".into(),
        (_, true) if is_least => "is above 0.0, without an upper limit".into(),
        (_, true) => format!("is at least {lo:?}, without an upper limit"),
        (true, _) => format!("is at most {hi:?}, without a lower limit"),
        _ if is_least => format!("is above 0.0 and at most {hi:?}"),
        _ => format!("is between {lo:?} and {hi:?}"),
    }
}

/// The range as text, like "is between 0 and 9".
fn describe(range: Range) -> String {
    match (range.lo, range.hi) {
        (i64::MIN, i64::MAX) => "can be any number".into(),
        (lo, i64::MAX) => format!("is at least {}, without an upper limit", number(lo)),
        (i64::MIN, hi) => format!("is at most {}, without a lower limit", number(hi)),
        (lo, hi) => format!("is between {} and {}", number(lo), number(hi)),
    }
}

/// Large numbers close to a power of two are easier to read as one.
pub fn number(value: i64) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let size = value.unsigned_abs();
    if size >= 1 << 20 {
        for (base, rest) in [(size, ""), (size + 1, " - 1"), (size - 1, " + 1")] {
            if base.is_power_of_two() && (rest.is_empty() || sign.is_empty()) {
                return format!("{sign}2**{}{rest}", base.trailing_zeros());
            }
        }
    }
    let digits = size.to_string();
    let mut out = String::from(sign);
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) && digits.len() > 4 {
            out.push('_');
        }
        out.push(digit);
    }
    out
}

/// Whether this is `value.__name__` or `value.__qualname__`, which only functions and classes have.
pub(crate) fn is_name_of_function(text: &str) -> bool {
    text.ends_with(".__name__") || text.ends_with(".__qualname__")
}

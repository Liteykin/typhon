//! `f(**options)` for a function whose parameters all have names of their own.

use crate::context::Context;
use crate::maps;
use crate::objects::Ref;
use crate::text::Text;
use alloc::{format, string::String, vec::Vec};
use typhon_abi::Failure;

/// Python doesn't compare longer names.
const LONGEST: usize = 40;

/// Fails if a dictionary has names that the call can't use, or lacks some that it needs. `about`
/// has the name of the function, the numbers of positional arguments that it takes if that is
/// limited, and a line for each parameter: its kind, and its name. With a `~`, the function takes
/// all other names too. The first parameters of some
/// kinds get the `count` items of a list of arguments.
pub fn names_fit(cx: &mut Context, options: Ref, about: Text, count: i64) {
    let names = maps::names(cx, options);
    if let Some(problem) = problem(&names.iter().map(|name| name.str()).collect::<Vec<&str>>(), about.str(), count) {
        cx.fail_with(Failure::WrongNames, problem);
    }
}

fn problem(names: &[&str], about: &str, count: i64) -> Option<String> {
    let mut lines = about.split('\n');
    let (function, takes) = (lines.next()?, lines.next()?);
    let mut left = count;
    let param = |line| {
        let (what, name) = str::split_at(line, 1);
        let is_in_list = matches!(what, "0" | "1") && left > 0;
        left -= 1;
        let what = match what {
            _ if is_in_list => "*",
            "0" => " ",
            "1" => "!",
            _ => what,
        };
        (what, name)
    };
    let params: Vec<(&str, &str)> = lines.map(param).collect();
    let problem = wrong_name(names, &params);
    let problem = problem.or_else(|| too_many(names, takes, &params, count));
    Some(format!("{function}() {}", problem.or_else(|| missing(names, &params))?))
}

fn wrong_name(names: &[&str], params: &[(&str, &str)]) -> Option<String> {
    names.iter().find_map(|name| match params.iter().find(|param| param.1 == *name && param.0 != "/") {
        Some(("*" | "+", _)) => Some(format!("got multiple values for argument '{name}'")),
        Some(_) => None,
        None if params.iter().any(|param| param.0 == "~") => None,
        None => {
            let only = params.iter().filter(|param| param.0 == "/" && names.contains(&param.1));
            let only: Vec<&str> = only.map(|param| param.1).collect();
            if !only.is_empty() {
                let only = only.join(", ");
                return Some(format!("got some positional-only arguments passed as keyword arguments: '{only}'"));
            }
            let near = closest(name, params.iter().filter(|param| param.0 != "/").map(|param| param.1));
            let near = near.map_or(String::new(), |near| format!(". Did you mean '{near}'?"));
            Some(format!("got an unexpected keyword argument '{name}'{near}"))
        }
    })
}

/// `takes` starts with the number of arguments before the list.
fn too_many(names: &[&str], takes: &str, params: &[(&str, &str)], count: i64) -> Option<String> {
    let (before, takes) = takes.split_once(' ')?;
    let given = before.parse::<i64>().ok()? + count;
    let most = takes.split(' ').filter_map(|word| word.parse::<i64>().ok()).max()?;
    if given <= most {
        return None;
    }
    let is_given = |param: &&(&str, &str)| match param.0 {
        "+" => true,
        "=" | "-" => names.contains(&param.1),
        _ => false,
    };
    let s = |count: i64| if count == 1 { "" } else { "s" };
    let more = match params.iter().filter(is_given).count() as i64 {
        0 if given == 1 => " was".into(),
        0 => " were".into(),
        more => format!(" positional argument{} (and {more} keyword-only argument{}) were", s(given), s(more)),
    };
    Some(format!("{takes} but {given}{more} given"))
}

fn missing(names: &[&str], params: &[(&str, &str)]) -> Option<String> {
    [("!", "positional"), ("=", "keyword-only")].into_iter().find_map(|(what, kind)| {
        let missing = params.iter().filter(|param| param.0 == what && !names.contains(&param.1));
        let missing: Vec<String> = missing.map(|param| format!("'{}'", param.1)).collect();
        let (last, others) = missing.split_last()?;
        let (count, comma) = (missing.len(), if others.len() > 1 { "," } else { "" });
        Some(match others {
            [] => format!("missing 1 required {kind} argument: {last}"),
            _ => format!("missing {count} required {kind} arguments: {}{comma} and {last}", others.join(", ")),
        })
    })
}

/// The name that was probably meant, chosen as in Python.
fn closest<'n>(name: &str, all: impl Iterator<Item = &'n str>) -> Option<&'n str> {
    let mut best: Option<(usize, &str)> = None;
    for other in all.filter(|other| *other != name) {
        let most = (name.len() + other.len() + 3) * 2 / 6;
        let most = best.map_or(most, |best| most.min(best.0 - 1));
        if let Some(steps) = distance(name.as_bytes(), other.as_bytes()).filter(|&steps| steps <= most) {
            if steps == 0 {
                return Some(other);
            }
            best = Some((steps, other));
        }
    }
    best.map(|best| best.1)
}

/// The size of the change: 1 for the case of a letter, and 2 for everything else.
fn distance(mut a: &[u8], mut b: &[u8]) -> Option<usize> {
    let same = a.iter().zip(b).take_while(|(a, b)| a == b).count();
    (a, b) = (&a[same..], &b[same..]);
    let same = a.iter().rev().zip(b.iter().rev()).take_while(|(a, b)| a == b).count();
    (a, b) = (&a[..a.len() - same], &b[..b.len() - same]);
    if a.len().max(b.len()) > LONGEST {
        return None;
    }
    let mut row: Vec<usize> = (0..=b.len()).map(|n| n * 2).collect();
    for (n, x) in a.iter().enumerate() {
        let mut before = core::mem::replace(&mut row[0], (n + 1) * 2);
        for (m, y) in b.iter().enumerate() {
            let change = if x == y { 0 } else { 2 - usize::from(x.eq_ignore_ascii_case(y)) };
            let steps = (before + change).min(row[m] + 2).min(row[m + 1] + 2);
            before = core::mem::replace(&mut row[m + 1], steps);
        }
    }
    row.last().copied()
}

#[test]
fn problems_are_those_of_python() {
    let about = "f\n0 takes 2 positional arguments\n1a\n1b\n=c\n-nonlin";
    let said = |names: &[&str], count: i64| problem(names, about, count).unwrap_or_default();
    assert_eq!(said(&["c", "a", "b"], 0), "");
    assert_eq!(said(&["c", "b"], 1), "");
    assert_eq!(said(&["c"], 0), "f() missing 2 required positional arguments: 'a' and 'b'");
    assert_eq!(said(&["a", "b"], 0), "f() missing 1 required keyword-only argument: 'c'");
    assert_eq!(said(&["nonlinn"], 0), "f() got an unexpected keyword argument 'nonlinn'. Did you mean 'nonlin'?");
    assert_eq!(said(&["other"], 0), "f() got an unexpected keyword argument 'other'");
    assert_eq!(said(&["a"], 1), "f() got multiple values for argument 'a'");
    assert_eq!(said(&[], 3), "f() takes 2 positional arguments but 3 were given");
    let others = |names: &[&str]| problem(names, "f\n\n!a\n~more", 0).unwrap_or_default();
    assert_eq!(others(&["a", "b"]), "");
    assert_eq!(others(&["b"]), "f() missing 1 required positional argument: 'a'");
    let more = "positional arguments (and 1 keyword-only argument) were given";
    assert_eq!(said(&["c"], 3), format!("f() takes 2 positional arguments but 3 {more}"));
}

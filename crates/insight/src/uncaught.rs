//! Strict mode for exceptions: none may end the program unless the source says so.
//!
//! In Python, a function may leave an exception to its callers. So this looks at the whole program:
//! an exception can pass through any number of calls if one of them catches it. An `assert` and
//! `sys.exit` say that the program should end, so they may end it.

use crate::effects::{Effects, callees, is_ruled_out, is_sound};
use crate::raises::{Cause, Guards};
use crate::strict::needs_proof;
use crate::{Parts, parts, written};
use std::collections::{BTreeMap, HashMap, HashSet};
use typhon_base::{Diagnostic, Source, Span};
use typhon_ir::{Failure, Function, Routine};
use typhon_lower::Program;

type Place = (u32, u32);

/// `known` are the places that already have a problem.
pub fn uncaught(
    source: &Source,
    program: &Program,
    guards: &Guards,
    functions: &[Function],
    effects: &[Effects],
    known: &HashSet<Span>,
) -> Vec<Diagnostic> {
    let module = program.module() as usize;
    // Where each exception starts, and where it leaves the program.
    let mut found: BTreeMap<Place, (Vec<Cause>, Span)> = BTreeMap::new();
    let ir = &functions[module];
    for v in ir.all_blocks().flat_map(|block| ir.body(block)) {
        let place = ir.places[v.0 as usize];
        let Some(here) = written(source, ir, place) else { continue };
        let last = ir.trace(v).map(|(_, span)| span).filter(|&span| !source.is_built_in(span)).last().unwrap_or(here);
        let mut add = |cause: Cause, origin: Place| {
            if let Some(cause) = guards.leaving(ir, place, cause).filter(|&cause| !is_decided(guards, cause)) {
                let causes = &mut found.entry(origin).or_insert((vec![], last)).0;
                if !causes.contains(&cause) {
                    causes.push(cause);
                }
            }
        };
        let causes = guards.causes(ir, v).into_iter().filter(|&cause| !is_sound(source, program.tree, ir, v, cause));
        causes.for_each(|cause| add(cause, (here.lo, here.hi)));
        for (callee, _) in callees(program, ir, v, &[]) {
            let effects = effects[callee as usize].causes();
            for (&cause, origins) in effects.filter(|(cause, _)| !is_ruled_out(program, ir, v, **cause)) {
                for &origin in origins {
                    let start = Span::new(origin.0, origin.1);
                    let is_hidden = source.is_built_in(start);
                    if !is_hidden || guards.is_possible(ir, v, cause, start) {
                        add(cause, if is_hidden { (here.lo, here.hi) } else { origin });
                    }
                }
            }
        }
    }
    let parts = parts(program.tree);
    let mut problems: Vec<Diagnostic> = vec![];
    // What a file does repeatedly is one problem.
    let mut files: HashMap<(Span, String), usize> = HashMap::new();
    for ((lo, hi), (mut causes, end)) in found {
        let span = Span::new(lo, hi);
        if known.contains(&span) {
            // Once there is a proof, these can't happen.
            causes.retain(|cause| !matches!(*cause, Cause::Fails(f) if needs_proof(Failure::ALL[f as usize])));
        }
        if causes.is_empty() || is_standard(source, span) {
            continue;
        }
        let mut names: Vec<String> = causes.iter().filter_map(|&cause| guards.exception(cause)).collect();
        names.sort();
        names.dedup();
        let title =
            format!("this could end the program with {}", names.iter().map(quoted).collect::<Vec<_>>().join(" or "));
        let is_file = causes.iter().any(|cause| matches!(cause, Cause::By(_, "OSError")));
        if let Some(&first) = files.get(&(end, title.clone())).filter(|_| is_file) {
            let problem = std::mem::replace(&mut problems[first], Diagnostic::new("", "", span, ""));
            problems[first] = problem.also(span, "the same goes for this");
            continue;
        }
        let (why, help) = why(source, &parts, span, causes[0], &names);
        let mut problem = Diagnostic::new("E0403", title.clone(), span, why);
        if end != span {
            problem = problem.also(end, "nothing catches it up to here");
        }
        if is_file {
            files.insert((end, title), problems.len());
        }
        problems.push(problem.help(help));
    }
    problems
}

fn quoted(name: &String) -> String {
    format!("`{name}`")
}

/// Whether the source says that the program should end there, or nothing can catch it.
fn is_decided(guards: &Guards, cause: Cause) -> bool {
    match cause {
        Cause::Fails(failure) => {
            let failure = Failure::ALL[failure as usize];
            failure == Failure::Assertion || !failure.can_be_caught()
        }
        Cause::By(Routine::NotTrue, _) => true,
        // These only happen to a file that was closed before, which is a mistake in the program.
        Cause::By(routine, "ValueError") => {
            use Routine::*;
            matches!(routine, FileWrite | FileFlush | FileClose | FileSeek | FileTell | FileNumber | FileIsTerminal)
        }
        Cause::Named(_) | Cause::By(..) => false,
        Cause::Raised(class) => guards.ends_program(class),
    }
}

/// Whether this only prints something. If its output is closed, there is no way left to report
/// that.
fn is_standard(source: &Source, span: Span) -> bool {
    let text = source.snippet(span);
    text.starts_with("print(") && ["file=sys.stderr", "file=sys.stdout", "file=stderr"].iter().any(|f| text.contains(f))
        || ["sys.stdout.", "sys.stderr."].iter().any(|start| text.starts_with(start))
}

/// The reason, and what helps. A proof is only suggested where the compiler can follow it.
fn why(source: &Source, parts: &Parts, span: Span, cause: Cause, names: &[String]) -> (String, String) {
    let name = |span: Span| source.snippet(span).split_whitespace().collect::<Vec<_>>().join(" ");
    let catch = match names {
        [name] => format!("catch it with `except {name}:`"),
        [a, b] => format!("catch both with `except ({a}, {b}):`"),
        names => format!("catch them with `except ({}):`", names.join(", ")),
    };
    let item = parts.items.get(&span).map(|&(key, map)| (name(key), name(map)));
    let (why, proof) = match cause {
        Cause::Raised(_) => {
            let help = "catch it where something can be done about it, or end the program with `sys.exit(message)`";
            return ("this is raised here".into(), help.into());
        }
        // Nothing else raises one that has only this name.
        Cause::Named("RuntimeError") => {
            let why = "a `StopIteration` from here becomes a `RuntimeError`";
            return (why.into(), "catch it right there, before it leaves the generator".into());
        }
        Cause::By(Routine::NoKey, _) => match item {
            Some((key, map)) => (
                format!("`{key}` might not be in `{map}`"),
                Some(format!("test it just before this with `if {key} in {map}:`, or use `{map}.get({key})`")),
            ),
            None => ("this key might not be there".into(), None),
        },
        Cause::By(Routine::MapTakeAny, _) => ("there might be nothing left to take".into(), None),
        Cause::By(Routine::TextToInt | Routine::WordOfText, _) => {
            ("this text might not be a whole number".into(), None)
        }
        Cause::By(Routine::TextToFloat, _) => ("this text might not be a number".into(), None),
        Cause::By(Routine::TextInput, _) => ("there might be no more input, or it isn't UTF-8".into(), None),
        Cause::By(Routine::FileOpen, "ValueError") => {
            ("no path can have a null character in it, and this one might".into(), None)
        }
        Cause::By(Routine::FileOpen | Routine::FileOpenWith, "OSError") => {
            ("the file might not be there, or not be allowed to be opened".into(), None)
        }
        Cause::By(Routine::FileRead | Routine::FileLine, _) => ("this might not be UTF-8".into(), None),
        Cause::By(_, "OSError") => ("the system can refuse this".into(), None),
        Cause::Fails(failure) => match Failure::ALL[failure as usize] {
            Failure::OutsideDomain => (
                "this could be a number that the function isn't defined for".into(),
                Some("test it just before this, for example with `if x >= 0.0:`".into()),
            ),
            Failure::TooManyParts | Failure::TooFewParts => {
                let help = "test the number of items just before this, for example with `if len(xs) == 2:`";
                ("this might be another number of items".into(), Some(help.into()))
            }
            Failure::OtherCount => {
                let help = "test the number of items just before this, for example with `if len(xs) == 2:`";
                ("this might be another number of arguments".into(), Some(help.into()))
            }
            Failure::EmptyMinimum | Failure::EmptyMaximum => {
                ("there might be nothing to choose from".into(), Some("`default=` says what the answer is then".into()))
            }
            Failure::NotInList | Failure::NothingToRemove => ("it might not be in the list".into(), None),
            Failure::PartNotFound => ("it might not be in the text".into(), Some("`find` gives -1 then".into())),
            Failure::EmptySeparator => (
                "the separator could be empty".into(),
                Some("test it just before this, for example with `if by:`".into()),
            ),
            Failure::PowerTooLarge => (
                "the result could be too large for a float".into(),
                Some("limit the base just before this, for example with `assert 0.0 <= x <= 1e6`".into()),
            ),
            Failure::ZeroToNegativePower => ("this could divide by zero".into(), None),
            Failure::WrongValue | Failure::BeyondRange => ("the function doesn't take every number".into(), None),
            failure if failure.message().is_empty() => ("this can fail".into(), None),
            failure => (failure.message().into(), None),
        },
        Cause::Named(_) | Cause::By(..) => ("this can fail".into(), None),
    };
    (why, proof.map_or(catch.clone(), |proof| format!("{proof}; or {catch}")))
}

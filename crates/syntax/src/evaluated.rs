//! The code in texts that `eval`, `exec` and `compile` get: `eval("x + 1")`.
//!
//! Python compiles such a text while the program runs. Here it is a part of the program, which the
//! parser reads in the place of the call. That needs a text that is known before the program runs:
//! one that is written out, or in a variable that is set only once.

use crate::symbols::Symbols;
use crate::texts::{Code, DEEPEST, Found, Reader, bindings, is_update};
use crate::timed::problem_of;
use crate::token::Kind;
use crate::variables::Owners;
use typhon_base::{Diagnostic, Evaluated, Piece, Source, Span};

const ALL: [&str; 3] = ["eval", "exec", "compile"];

/// A text with code, for [`Source::add_evaluated`].
pub struct EvaluatedText {
    pub text: String,
    pub call: Evaluated,
    pub pieces: Vec<Piece>,
}

/// Finds the code in texts of all files of the program.
pub fn evaluated(source: &Source) -> Vec<EvaluatedText> {
    let mut found = vec![];
    for file in (0..source.files().len()).filter(|&file| !Source::is_library(file)) {
        if !ALL.iter().any(|name| source.text_of(file).contains(name)) {
            continue;
        }
        let Some(reader) = Reader::new(source, file) else { continue };
        let owners = Owners::new(&reader);
        for at in 0..reader.words.len() {
            let is_part = at > 0 && matches!(reader.kind(at - 1), Some(Kind::Dot | Kind::Def));
            let is_call = reader.kind(at) == Some(Kind::Name) && reader.kind(at + 1) == Some(Kind::OpenParen);
            if is_call && !is_part && ALL.contains(&reader.text(at)) {
                found.extend(call(&reader, &owners, at));
            }
        }
    }
    found
}

/// What a call gets, if that is a text that is known.
fn call(reader: &Reader, owners: &Owners, at: usize) -> Option<EvaluatedText> {
    let arguments = reader.arguments(at + 1);
    let Found::Code(mut code) = reader.constant(arguments.first()?.clone(), DEEPEST) else { return None };
    let what = reader.text(at);
    if what == "compile" {
        code.compiled = reader.compiled(at);
    }
    let (file, mode) = code.compiled.take().unwrap_or_else(|| ("<string>".into(), what.into()));
    // `eval` takes the spaces before an expression away, but not `compile`.
    let spaces = if what == "eval" { code.text.len() - code.text.trim_start_matches([' ', '\t']).len() } else { 0 };
    let (text, places) = (code.text.split_off(spaces), code.places.split_off(spaces));
    let code = Code { text, places, compiled: None };

    let around = owners.function_at(at).map(|function| owners.variables(function));
    let given: Vec<&str> = arguments[1..].iter().map(|words| reader.text(words.start)).collect();
    let sees = match given[..] {
        [] | ["globals", "locals"] | [_, "locals"] => Sees::Everything,
        ["globals"] => Sees::Module,
        _ => Sees::Given,
    };
    let mut call = Evaluated {
        call: Span::new(reader.words[at].lo, reader.words[arguments.last()?.end].hi),
        name: file,
        file: 0,
        is_inner: around.is_some(),
        is_expression: mode == "eval",
        sets: vec![],
        reads_first: vec![],
        problem: None,
    };
    call.problem = problem_of(&code, true).map(Box::new);
    if call.problem.is_none() {
        call.problem = match what {
            // Nobody has to run it.
            "compile" => problem_alone(&code),
            _ => names(&code, around, sees, &mut call),
        };
    }
    let pieces = pieces(&code);
    Some(EvaluatedText { text: code.text + "\n", call, pieces })
}

/// What the parser says about the code if it reads nothing else.
fn problem_alone(code: &Code) -> Option<Box<Diagnostic>> {
    let source = Source::new("", format!("{}\n", code.text));
    let mut problems = crate::parse_partly(&source).1.into_iter();
    let mut found = problems.find(|problem| ["E0101", "E0102"].contains(&problem.code))?;
    let last = code.places.last().map_or(0, |last| last + 1);
    let place = |at: u32| code.places.get(at as usize).copied().unwrap_or(last);
    found.main.span = Span::new(place(found.main.span.lo), place(found.main.span.hi));
    found.others.clear();
    // A change of the text in its quotes could need a backslash.
    found.help = None;
    Some(Box::new(found))
}

/// The parts of a text that follow each other in the program, with the line of each.
fn pieces(code: &Code) -> Vec<Piece> {
    let (mut pieces, mut line, mut from) = (vec![], 1, 0);
    let bytes = code.text.as_bytes();
    while from < bytes.len() {
        let follows = |at: usize| bytes[at] != b'\n' && code.places.get(at + 1) == Some(&(code.places[at] + 1));
        let to = (from..bytes.len()).find(|&at| !follows(at)).map_or(bytes.len(), |at| at + 1);
        pieces.push(Piece { span: Span::new(from as u32, to as u32), place: code.places[from], line });
        line += (bytes[to - 1] == b'\n') as usize;
        from = to;
    }
    pieces
}

/// What the code in a text knows apart from Python's own names.
#[derive(Clone, Copy, PartialEq)]
enum Sees {
    /// The variables of the function around it, and those of the module.
    Everything,
    /// With `globals()`.
    Module,
    /// Only what is in the dictionaries.
    Given,
}

/// Finds which variables the code sets. In a function they belong to the code alone, and what it
/// reads before that is the variable of the function.
///
/// A function inside of the code sees neither of them, which Python only says when it is called.
fn names(code: &Code, around: Option<&[&str]>, sees: Sees, call: &mut Evaluated) -> Option<Box<Diagnostic>> {
    let source = Source::new("", format!("{}\n", code.text));
    let inside = Reader::new(&source, Source::MAIN)?;
    let (words, owners) = (&inside.words, Owners::new(&inside));
    let text = |at: usize| inside.text(at);
    let is_name = |at: usize| {
        let is_part = at > 0 && words[at - 1].kind == Kind::Dot;
        words[at].kind == Kind::Name && !is_part && words.get(at + 1).is_none_or(|next| next.kind != Kind::Assign)
    };
    let place = |at: usize| {
        let lo = code.places.get(words[at].lo as usize).copied().unwrap_or_default();
        Span::new(lo, code.places.get(words[at].hi as usize - 1).map_or(lo, |last| last + 1))
    };
    let set = bindings(words, 0..words.len());
    for binding in &set {
        let name = text(binding.name).to_string();
        if call.sets.contains(&name) {
            continue;
        }
        // `n += 1` and `n = n + 1` read it first.
        let first = (0..words.len()).find(|&at| is_name(at) && text(at) == name);
        let is_update = words.get(binding.name + 1).is_some_and(|next| is_update(next.kind));
        let reads_itself =
            binding.value.clone().is_some_and(|mut value| value.any(|at| is_name(at) && text(at) == name));
        if first.is_some_and(|first| first < binding.name) || reads_itself || is_update {
            call.reads_first.push(name.clone());
        }
        call.sets.push(name);
    }
    let of_function = around.filter(|_| sees != Sees::Given)?;
    let (at, title, problem) = match sees {
        Sees::Module => {
            let hidden =
                |&at: &usize| is_name(at) && of_function.contains(&text(at)) && !call.sets.contains(&text(at).into());
            let at = (0..words.len()).find(hidden)?;
            (at, format!("the code in this text doesn't see `{}`", text(at)), "this is a variable of the function")
        }
        _ => {
            let at = owners
                .used_inside()
                .find(|&at| call.sets.iter().any(|set| set == text(at)) || of_function.contains(&text(at)))?;
            (at, format!("`{}` isn't known in a function inside of this text", text(at)), "")
        }
    };
    let problem = Diagnostic::new("E0303", title, place(at), problem);
    Some(Box::new(match sees {
        Sees::Module => problem.help("`globals()` only has those of the module"),
        _ => problem.help(format!("give it `{}` as a parameter", text(at))),
    }))
}

/// Whether Python has something with this name everywhere.
pub fn is_everywhere(name: &str) -> bool {
    let mut symbols = Symbols::new(0);
    let sym = symbols.known(name);
    sym.is_shared() || crate::LATER.contains(&name)
}

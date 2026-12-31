//! The code in texts that `timeit` runs: `timeit("f(x)", setup="x = 5", globals=globals())`.
//!
//! Python compiles such a text while the program runs. Here it becomes a part of the program: a
//! function for each call that does the setup and then measures the statement. So it is checked,
//! compiled and optimized like everything else, and a mistake is found where it was written. That
//! needs a text that is known before the program runs: one that is written out, or in a variable
//! that is set only once.

use crate::examples::next_line;
use crate::texts::{Code, DEEPEST, Found, Reader, bindings, code, loops, scopes};
use crate::token::Kind;
use std::fmt::Write;
use typhon_base::{Diagnostic, Piece, Source, Span, Timed};

/// The class in `library/timeit.py` that these functions work with.
pub const RUN: &str = "_TimeitRun";

/// The function around the code that is measured.
pub const STATEMENT: &str = "_timeit_statement";

const HELP: &str = "use a function or a `lambda` instead of the text";

/// The file with a function for each call of `timeit` with a text, for [`Source::add_timed`].
#[derive(Default)]
pub struct TimedTexts {
    pub text: String,
    pub all: Vec<Timed>,
    pub pieces: Vec<Piece>,
}

/// Finds the code in texts of all files of the program. `None` if there is none.
pub fn timed(source: &Source) -> Option<TimedTexts> {
    let mut found = TimedTexts::default();
    for file in (0..source.files().len()).filter(|&file| !Source::is_library(file) && !source.is_made(file)) {
        if !source.text_of(file).contains("timeit") {
            continue;
        }
        let Some(reader) = Reader::new(source, file) else { continue };
        for (at, function) in reader.calls(&reader.names("timeit", &["timeit", "repeat", "Timer"])) {
            // How many arguments there are before `globals`.
            found.call(&reader, at, file, [4, 5, 3][function]);
        }
    }
    (!found.all.is_empty()).then_some(found)
}

impl TimedTexts {
    /// Writes the function for a call, if there is a text in it.
    fn call(&mut self, reader: &Reader, at: usize, file: usize, before_globals: usize) {
        let open = reader.open(at);
        let (mut statement, mut setup, mut sees) = (Found::Other, Found::Other, None);
        let (mut problem, mut has_statement) = (None, false);
        for (index, whole) in reader.arguments(open).into_iter().enumerate() {
            let is_named = reader.kind(whole.start + 1) == Some(Kind::Assign);
            let (name, value) = match is_named {
                true => (reader.text(whole.start), whole.start + 2..whole.end),
                false => (["stmt", "setup", "", "", ""].get(index).copied().unwrap_or_default(), whole),
            };
            let is_last = index == before_globals;
            match name {
                "stmt" => (statement, has_statement) = (reader.constant(value, DEEPEST), true),
                "setup" => setup = reader.constant(value, DEEPEST),
                _ if name == "globals" || !is_named && is_last => {
                    let words: Vec<&str> = value.clone().map(|at| reader.text(at)).collect();
                    match words[..] {
                        ["globals", "(", ")"] => sees = Some(file),
                        ["None"] => {}
                        _ => {
                            let span = reader.span(&value);
                            let what = "anything else than `globals()` for `globals` is";
                            let help = "write `globals=globals()`, and set what the code needs in the module";
                            problem = Some(Box::new(Diagnostic::unsupported(what, span).help(help)));
                        }
                    }
                }
                _ => {}
            }
        }
        for part in [&statement, &setup] {
            if let Found::Open(span) = part {
                let what = "a text with code that is only known while the program runs is";
                problem.get_or_insert(Box::new(Diagnostic::unsupported(what, *span).help(HELP)));
            }
        }
        let (mut statement, setup) = (code(statement), code(setup));
        if setup.is_some() && !has_statement {
            statement = Some(Code { text: "pass".into(), places: vec![reader.words[at].lo; 4], compiled: None });
        }
        if statement.is_none() && setup.is_none() && problem.is_none() {
            return;
        }
        let name = format!("_timeit_{}", self.all.len());
        let mut timed = Timed { call: reader.words[at].lo, name, start: self.text.len() as u32, sees, problem };
        for code in [&setup, &statement].into_iter().flatten() {
            if let Some(problem) = problem_of(code, sees.is_some()) {
                timed.problem.get_or_insert(Box::new(problem));
            }
        }
        if timed.problem.is_none() {
            self.write(&timed.name, statement.as_ref(), setup.as_ref());
        }
        self.all.push(timed);
    }

    /// Writes a function. Python puts as many spaces before each line of the setup and of the
    /// statement as there are here, also inside of texts that go over several lines.
    fn write(&mut self, name: &str, statement: Option<&Code>, setup: Option<&Code>) {
        let empty = Code { text: "pass".into(), ..Code::default() };
        // The template starts with an empty line, and the function follows on the next.
        let first = 3;
        let Some(statement) = statement else {
            // The statement is a function, which runs after this one.
            let _ = writeln!(self.text, "def {name}() -> None:");
            self.lines(setup.unwrap_or(&empty), 4, first);
            self.text += "    pass\n";
            return;
        };
        let setup = setup.unwrap_or(&empty);
        let _ = writeln!(self.text, "def {name}(_timeit_run: {RUN}) -> float:");
        self.lines(setup, 4, first);
        let _ = writeln!(self.text, "    def {STATEMENT}() -> None:");
        let shared = shared(setup, statement);
        if !shared.is_empty() {
            let _ = writeln!(self.text, "        nonlocal {}", shared.join(", "));
        }
        // The start of the time and the loop come between them.
        self.lines(statement, 8, first + setup.text.split('\n').count() + 2);
        let _ = writeln!(self.text, "        pass\n    return _timeit_run.rounds({STATEMENT})");
    }

    fn lines(&mut self, code: &Code, indent: usize, first: usize) {
        let mut at = 0;
        for (number, line) in code.text.split('\n').enumerate() {
            self.text.extend(std::iter::repeat_n(' ', indent));
            let start = self.text.len() as u32;
            self.text += line;
            let places = code.places.get(at..at + line.len()).unwrap_or_default();
            let mut from = 0;
            while from < places.len() {
                let follows = places[from..].windows(2).take_while(|two| two[1] == two[0] + 1).count();
                let to = from + follows + 1;
                let span = Span::new(start + from as u32, start + to as u32);
                self.pieces.push(Piece { span, place: places[from], line: first + number });
                from = to;
            }
            self.text.push('\n');
            at += line.len() + 1;
        }
    }
}

/// The variables that both the setup and the statement set, which are the same ones for Python.
fn shared(setup: &Code, statement: &Code) -> Vec<String> {
    let names = |code: &Code| {
        let source = Source::new("", format!("{}\n", code.text));
        let words = crate::words(&source, Source::MAIN).unwrap_or_default();
        let text = |at: usize| source.snippet(Span::new(words[at].lo, words[at].hi)).to_string();
        let all = bindings(&words, 0..words.len()).into_iter().map(|binding| text(binding.name));
        let mut names: Vec<String> = all.collect();
        let globals = (0..words.len()).filter(|&at| words[at].kind == Kind::Global);
        let globals: Vec<String> = globals.flat_map(|at| at + 1..next_line(&words, at)).map(text).collect();
        names.retain(|name| !globals.contains(name));
        names
    };
    let (before, mut found) = (names(setup), names(statement));
    found.retain(|name| before.contains(name));
    found.sort();
    found.dedup();
    found
}

/// What Python doesn't accept in such a text, although a function can have it.
///
/// Without `globals`, the code belongs to the module `timeit`, and so do these names.
pub fn problem_of(code: &Code, has_globals: bool) -> Option<Diagnostic> {
    let place = |from: usize, to: usize| {
        let at = |index: usize| code.places.get(index).copied();
        let lo = at(from).unwrap_or_default();
        Span::new(lo, at(to - 1).map_or(lo, |last| last + 1).max(lo))
    };
    let mut start = 0;
    for line in code.text.split('\n') {
        let rest = line.trim_start_matches([' ', '\t', '\x0c']);
        if !rest.is_empty() && !rest.starts_with('#') {
            if rest.len() < line.len() {
                let span = place(start, start + line.len() - rest.len());
                let problem = Diagnostic::new("E0102", "the code in this text starts with spaces", span, "");
                return Some(problem.help("Python wants its first line without any"));
            }
            break;
        }
        start += line.len() + 1;
    }
    let source = Source::new("", format!("{}\n", code.text));
    let words = crate::words(&source, Source::MAIN)?;
    let functions = scopes(&words);
    let loops = loops(&words);
    for (at, word) in words.iter().enumerate() {
        let text = code.text.get(word.lo as usize..word.hi as usize).unwrap_or_default();
        let is_attribute = at > 0 && words[at - 1].kind == Kind::Dot;
        if !has_globals && !is_attribute && matches!(text, "__name__" | "__file__" | "__doc__") {
            let what = format!("`{text}` in a text without `globals` is");
            let problem = Diagnostic::unsupported(&what, place(word.lo as usize, word.hi as usize));
            return Some(problem.help("add `globals=globals()` to the call"));
        }
        let title = match word.kind {
            Kind::Return | Kind::Yield if !functions.iter().any(|scope| scope.body.contains(&at)) => {
                "outside of a function"
            }
            Kind::Break | Kind::Continue if !loops.iter().any(|body| body.contains(&at)) => "outside of a loop",
            _ => continue,
        };
        let span = place(word.lo as usize, word.hi as usize);
        return Some(Diagnostic::new("E0102", format!("`{text}` is {title}"), span, ""));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functions that a program gets, without the first line.
    fn written(program: &str) -> TimedTexts {
        timed(&Source::new("main.py", format!("import timeit as T\nfrom timeit import repeat\n{program}")))
            .unwrap_or_default()
    }

    #[test]
    fn texts_become_functions() {
        let found = written("T.timeit('f(x)\\nx += 1', setup='x = 1')\n");
        let lines: Vec<&str> = found.text.lines().skip(1).collect();
        let wanted = [
            "    x = 1",
            "    def _timeit_statement() -> None:",
            "        nonlocal x",
            "        f(x)",
            "        x += 1",
            "        pass",
            "    return _timeit_run.rounds(_timeit_statement)",
        ];
        assert_eq!(lines, wanted);
        // Python has them in the lines 3, 6 and 7 of its own function.
        assert_eq!(found.pieces.iter().map(|piece| piece.line).collect::<Vec<_>>(), [3, 6, 7]);
    }

    #[test]
    fn only_what_is_known_is_code() {
        let is_code = |program: &str| written(program).all.first().map(|timed| timed.problem.is_none());
        for known in [
            "T.timeit('1')",
            "repeat(stmt='1' + ('2' \"3\"))",
            "x = 'f'\nT.timeit(f'{x}(1)')",
            "n = 3\nx = f'f({n})'\ndef g():\n    T.timeit(x)",
            "def g():\n    x: str = 'f'\n    for y in z: T.timeit(x)",
            "T.timeit(f, 'x = 1')",
        ] {
            assert_eq!(is_code(known), Some(true), "{known}");
        }
        for open in [
            "T.timeit(f'{x}(1)')",
            "x = 'f'\nx = 'g'\nT.timeit(x)",
            "x = 'f'\ndef g():\n    global x\n    x = 'g'\nT.timeit(x)",
            "for x in y:\n    T.timeit('a' + x)",
            "T.timeit('%d' % x)",
            "T.timeit('x', globals=locals())",
        ] {
            assert_eq!(is_code(open), Some(false), "{open}");
        }
        for other in ["T.timeit(f)", "T.timeit(lambda a, b='x': 1)", "def g(x):\n    T.timeit(x)", "x.timeit('1')"] {
            assert_eq!(is_code(other), None, "{other}");
        }
    }

    #[test]
    fn a_text_is_no_function() {
        let problem = |code: &str| written(&format!("T.timeit({code:?})")).all[0].problem.clone().map(|p| p.title);
        for right in ["for x in y:\n  break", "def f(): return 1", "\n# x\nx = 1\n", "while x: continue"] {
            assert_eq!(problem(right), None, "{right}");
        }
        for wrong in ["return 1", "if x:\n  break", " x = 1", "for x in y: pass\nbreak"] {
            assert!(problem(wrong).is_some(), "{wrong}");
        }
    }

    #[test]
    fn places_go_back_to_the_text() {
        let program = "T.timeit('a\\tb\\n' 'é\\x41c')";
        let source = Source::new("main.py", format!("import timeit as T\n{program}"));
        let found = timed(&source).unwrap();
        let at = |part: &str| source.text().find(part).unwrap() as u32;
        let places: Vec<(u32, u32)> =
            found.pieces.iter().map(|piece| (piece.place, piece.span.hi - piece.span.lo)).collect();
        assert_eq!(places, [(at("a\\t"), 2), (at("b\\n"), 1), (at("é"), 3), (at("c')"), 1)]);
    }
}

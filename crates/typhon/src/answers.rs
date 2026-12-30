//! The output of the commands, as text for people and as JSON for other programs.

use crate::codes::{self, CODES, Code};
use crate::typing::{self, Left, Note, Project};
use std::fmt::Write;
use typhon_base::render::{Style, underline};
use typhon_base::{Diagnostic, Json, Source, Span};
use typhon_check::What;
use typhon_insight::{Code as Machine, Definition, Insight, Kind, Line, Reason, Spot};
use typhon_ir::Failure;

/// The longest list that the text shows. JSON always has everything.
const SHOWN: usize = 12;

fn at(source: &Source, span: Span) -> Json {
    let span = source.written(span);
    let end = Span::new(span.hi, span.hi);
    let position = |span: Span| {
        let (line, start) = source.line_at(span.lo);
        let before = source.line_text(start).get(..span.lo as usize - start);
        (line, before.map_or(0, |text| text.chars().count()) + 1)
    };
    let ((line, column), (end_line, end_column)) = (position(span), position(end));
    Json::Object(vec![
        ("file", source.path_of(span).into()),
        ("line", line.into()),
        ("column", column.into()),
        ("end_line", end_line.into()),
        ("end_column", end_column.into()),
        ("text", source.snippet(span).into()),
    ])
}

/// The number of files, like "1 file" or "2 files".
pub fn files(count: usize) -> String {
    plural(count, "file")
}

/// What `typhon check --fix` did.
pub fn fixed(notes: &[Note], fixed: usize, left: &[Left], style: Style) -> String {
    let mut out = String::new();
    for (path, number) in typing::counts(notes) {
        let _ = writeln!(out, "{path}: {}", plural(number, "type"));
    }
    let mut guesses: Vec<&Note> = notes.iter().filter(|note| note.is_guess).collect();
    guesses.sort_by_key(|note| (&note.path, note.line));
    if !guesses.is_empty() {
        let title = if guesses.len() == 1 { "1 guess".into() } else { format!("{} guesses", guesses.len()) };
        let _ = writeln!(out, "\n{}, each with a comment to delete once it is right:", style.paint("1", &title));
    }
    let name = |note: &Note| match note.what {
        What::Result => format!("{}()", note.name),
        _ => note.name.clone(),
    };
    for note in guesses {
        let place = format!("{}:{}", note.path, note.line);
        let because = match &note.because {
            _ if note.is_by_name => "because of its name".to_string(),
            Some((path, line)) if *path == note.path => format!("because of line {line}"),
            Some((path, line)) => format!("because of {path}:{line}"),
            None => String::new(),
        };
        let _ = writeln!(out, "  {}  {}: {}  {because}", style.paint("1;34", &place), name(note), note.ty);
    }
    let unions: Vec<&Note> = notes.iter().filter(|note| !note.sides.is_empty()).collect();
    if !unions.is_empty() {
        let title = plural(unions.len(), "place");
        let _ = writeln!(
            out,
            "\n{} with values of several types, in case one of them is a mistake:",
            style.paint("1", &title)
        );
    }
    for note in unions {
        let at = |(path, line): &(String, usize)| match *path == note.path {
            true => format!("line {line}"),
            false => format!("{path}:{line}"),
        };
        let sides: Vec<String> = note.sides.iter().map(|(ty, place)| format!("`{ty}` in {}", at(place))).collect();
        let place = style.paint("1;34", &format!("{}:{}", note.path, note.line));
        let _ = writeln!(out, "  {place}  {}: {}  {}", name(note), note.ty, sides.join(", "));
    }
    if !out.is_empty() {
        out.push('\n');
    }
    let left: usize = left.iter().map(|(_, problems)| problems.len()).sum();
    out += &match (fixed, left) {
        (0, 0) if notes.is_empty() => "no problems\n".into(),
        (0, 0) => "no problems left\n".into(),
        (0, _) => format!("{} left that you have to decide about\n\n", plural(left, "problem")),
        (_, 0) => format!("{fixed} fixed, no problems left\n"),
        _ => format!("{fixed} fixed, {left} left that you have to decide about\n\n"),
    };
    out
}

/// The guesses that are still marked in the files.
pub fn guesses(source: &Source) -> String {
    let files = (0..source.files().len()).filter(|&file| !Source::is_library(file));
    let all = files.flat_map(|file| typing::guesses(source, file).map(move |(line, names)| (file, line, names)));
    let lines: String =
        all.map(|(file, line, names)| format!("  {}:{line}  {names}\n", source.files()[file].path)).collect();
    if lines.is_empty() { lines } else { format!("\nstill only guessed by `typhon check --fix`:\n{lines}") }
}

/// All problems of some programs.
pub fn problems(left: &[Left]) -> Json {
    let is_fine = left.iter().all(|(_, problems)| problems.is_empty());
    Json::Object(vec![("ok", is_fine.into()), ("problems", all_problems(left))])
}

/// The problems of a project, and what `--fix` did to it.
pub fn project(project: &Project, left: &[Left], fixed: Option<usize>) -> Json {
    let mut all = vec![("ok", project.is_done(left).into())];
    if let Some(fixed) = fixed {
        all.extend([("types", typing::notes_json(&project.notes)), ("fixed", fixed.into())]);
    }
    let skipped = Json::list(project.skipped.iter().map(String::as_str));
    all.extend([("problems", all_problems(left)), ("skipped", skipped)]);
    Json::Object(all)
}

fn all_problems(left: &[Left]) -> Json {
    Json::list(left.iter().flat_map(|(source, all)| all.iter().map(move |one| problem(source, one))))
}

/// Everything behind a message, with edits that a program can apply.
pub fn problem(source: &Source, problem: &Diagnostic) -> Json {
    let related = problem
        .others
        .iter()
        .map(|label| Json::Object(vec![("at", at(source, label.span)), ("says", label.text.as_str().into())]));
    let fix = problem.help.as_ref().map(|help| {
        let edits = help
            .edits
            .iter()
            .map(|(span, text)| Json::Object(vec![("at", at(source, *span)), ("replace_with", text.as_str().into())]));
        let (says, is_safe) = (help.text.as_str(), help.is_safe && !help.edits.is_empty());
        Json::Object(vec![("says", says.into()), ("safe", is_safe.into()), ("edits", Json::list(edits))])
    });
    Json::Object(vec![
        ("code", problem.code.into()),
        ("says", problem.title.as_str().into()),
        ("at", at(source, problem.main.span)),
        ("label", problem.main.text.as_str().into()),
        ("related", Json::list(related)),
        ("notes", Json::list(problem.notes.iter().map(String::as_str))),
        ("fix", fix.into()),
        ("rule", codes::find(problem.code).map(|code| code.why).into()),
    ])
}

pub fn code(code: &Code, style: Style) -> String {
    let show = |text: &str| {
        text.trim_end().lines().map(|line| format!("    {line}").trim_end().to_string() + "\n").collect::<String>()
    };
    format!(
        "{}\n\n{}\n\n{}\n\n{}\n{}\n\n{}",
        style.paint("1", &format!("{}: {}", code.code, code.title)),
        wrapped(code.why),
        style.paint("1;31", "This has the error:"),
        show(code.wrong),
        style.paint("1;32", "This doesn't:"),
        show(code.right),
    )
}

pub fn code_json(code: &Code) -> Json {
    Json::Object(vec![
        ("code", code.code.into()),
        ("title", code.title.into()),
        ("why", code.why.into()),
        ("wrong", code.wrong.into()),
        ("right", code.right.into()),
    ])
}

fn wrapped(text: &str) -> String {
    let mut out = String::new();
    let mut width = 0;
    for word in text.split(' ') {
        let len = word.chars().count();
        if width > 0 && width + 1 + len > 88 {
            out.push('\n');
            width = 0;
        } else if width > 0 {
            out.push(' ');
            width += 1;
        }
        out += word;
        width += len;
    }
    out
}

fn kind(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Proven => ("proven", "1;32"),
        Kind::Checked => ("checked", "1;33"),
        Kind::Slow => ("slow", "1;31"),
    }
}

fn plural(count: usize, what: &str) -> String {
    if count == 1 { format!("1 {what}") } else { format!("{count} {what}s") }
}

fn path(source: &Source, spot: Spot) -> &str {
    &source.files()[spot.0].path
}

/// What one line costs, and the reason for each part.
pub fn line(source: &Source, spot: Spot, line: Option<&Line>, style: Style) -> String {
    let ((file, number), path) = (spot, path(source, spot));
    let Some(line) = line else {
        return format!("{path}:{number} costs nothing: it became no machine code\n");
    };
    let place =
        if line.depth > 0 { format!(", inside {}", plural(line.depth as usize, "loop")) } else { String::new() };
    let mut out = format!("{path}:{number}{place}, {}\n", size(line.size as usize));
    reasons(&mut out, source, (file, number), &line.reasons.iter().collect::<Vec<_>>(), style);
    out
}

fn size(bytes: usize) -> String {
    if bytes == 0 { "no machine code".into() } else { format!("{} of machine code", plural(bytes, "byte")) }
}

/// The reasons for one line. Those for the same piece of code come together.
fn reasons(out: &mut String, source: &Source, (file, number): Spot, reasons: &[&Reason], style: Style) {
    let gutter = number.to_string().len() + 1;
    let bar = |mark: &str| style.paint("1;34", &format!("{mark:>gutter$} |"));
    if reasons.is_empty() {
        let text = source.written_text(file).lines().nth(number - 1).unwrap_or("").trim();
        let _ = writeln!(out, "{} {text}\n{} nothing here is checked or slow", bar(&number.to_string()), bar(""));
    }
    for (i, same) in reasons.chunk_by(|a, b| a.span == b.span).enumerate() {
        let (text, marks) = underline(source, same[0].span);
        if i == 0 {
            let _ = writeln!(out, "{} {text}", bar(&number.to_string()));
        }
        let _ = writeln!(out, "{} {}", bar(""), style.paint(kind(same[0].kind).1, &marks));
        for reason in same {
            let (word, color) = kind(reason.kind);
            let _ = writeln!(out, "{} {}: {}", bar(""), style.paint(color, word), reason.text);
        }
    }
}

/// The lines of a file that are worth a look. Those in the deepest loops come first.
pub fn file(source: &Source, insight: &Insight, style: Style) -> String {
    let count = |kind| insight.lines.values().flat_map(|l| &l.reasons).filter(|r| r.kind == kind).count();
    let (proven, checked) = (count(Kind::Proven), count(Kind::Checked));
    let checks = match proven + checked {
        0 => String::new(),
        all => format!(", {proven} of {} proven unnecessary", plural(all, "check")),
    };
    let mut out = format!("{}: {}{checks}\n", source.path(), size(insight.size));
    let mut worth: Vec<_> = insight
        .lines
        .iter()
        .filter(|(_, line)| line.depth > 0 && line.reasons.iter().any(|r| r.kind != Kind::Proven))
        .collect();
    worth.sort_by_key(|(spot, line)| (std::cmp::Reverse(line.depth), **spot));
    if worth.is_empty() {
        out += "\nNothing inside a loop is checked or slow.\n";
        return out;
    }
    for &(&spot, line) in worth.iter().take(SHOWN) {
        let loops = plural(line.depth as usize, "loop");
        let _ = writeln!(out, "\n{}:{}, inside {loops}", path(source, spot), spot.1);
        // What is proven costs nothing, so only a question about this very line shows it.
        let left: Vec<&Reason> = line.reasons.iter().filter(|reason| reason.kind != Kind::Proven).collect();
        reasons(&mut out, source, spot, &left, style);
    }
    if worth.len() > SHOWN {
        let _ = writeln!(out, "\n... and {} more; `--json` has them all", plural(worth.len() - SHOWN, "line"));
    }
    if worth.iter().any(|(_, line)| line.reasons.iter().any(|reason| reason.kind == Kind::Checked)) {
        let _ = writeln!(out, "\n`typhon check --strict {}` shows what would prove these checks", source.path());
    }
    out
}

pub fn line_json(source: &Source, spot: Spot, line: &Line) -> Json {
    let reasons = line.reasons.iter().map(|reason| {
        Json::Object(vec![
            ("kind", kind(reason.kind).0.into()),
            ("at", at(source, reason.span)),
            ("because", reason.text.as_str().into()),
        ])
    });
    Json::Object(vec![
        ("file", path(source, spot).into()),
        ("line", spot.1.into()),
        ("loops", line.depth.into()),
        ("bytes", line.size.into()),
        ("reasons", Json::list(reasons)),
    ])
}

/// One definition, and everything that depends on it.
pub fn definition(source: &Source, insight: &Insight, shown: &Definition, style: Style) -> String {
    let names = |list: &[u32]| {
        let names: Vec<&str> = list.iter().map(|&f| insight.functions[f as usize].name.as_str()).collect();
        let rest = names.len().saturating_sub(SHOWN);
        let start = names[..names.len() - rest].join(", ");
        if rest > 0 { format!("{start} and {rest} more") } else { start }
    };
    let mut out =
        format!("{}\n  --> {}:{}\n\n", style.paint("1", &shown.signature), path(source, shown.spot), shown.spot.1);
    let mut row = |name: &str, text: String| {
        if !text.is_empty() {
            let _ = writeln!(out, "{} {text}", style.paint("1;34", &format!("{name:>12}")));
        }
    };
    row(
        "code",
        match shown.code {
            Machine::Own(bytes) => plural(bytes as usize, "byte"),
            Machine::InPlace => "in place of every call".into(),
            Machine::Unused => "none, because nothing calls it".into(),
        },
    );
    row("calls", names(&shown.calls));
    row("called by", names(&shown.callers));
    // The direct callers are on the line above.
    if shown.affects.len() > shown.callers.len() {
        row("affects", names(&shown.affects));
    }
    let set = |names: &std::collections::BTreeSet<String>| names.iter().cloned().collect::<Vec<_>>().join(", ");
    row("reads", set(&shown.effects.reads));
    row("sets", set(&shown.effects.sets));
    row("prints", if shown.effects.prints { "yes".into() } else { String::new() });
    if shown.outcomes.is_empty() {
        row("can fail", "never, and that is proven".into());
    }
    for (i, outcome) in shown.outcomes.iter().enumerate() {
        let mut lines: Vec<usize> =
            outcome.places.iter().map(|&span| source.line_at(source.written(span).lo).0).collect();
        lines.dedup();
        let rest = lines.len().saturating_sub(SHOWN);
        let list: Vec<String> = lines[..lines.len() - rest].iter().map(usize::to_string).collect();
        let more = if rest > 0 { format!(" and {rest} more") } else { String::new() };
        let word = if lines.len() == 1 { "line" } else { "lines" };
        let places = format!("{word} {}{more}", list.join(", "));
        let text = match (&outcome.exception, outcome.stop) {
            (Some(name), _) => format!("{name}, {places}"),
            (None, stop) => format!("loud stop, {places}: {}", stop.map_or("", Failure::message)),
        };
        row(if i == 0 { "can fail" } else { "" }, text);
    }
    out
}

pub fn definition_json(source: &Source, insight: &Insight, shown: &Definition) -> Json {
    let names = |list: &[u32]| Json::list(list.iter().map(|&f| insight.functions[f as usize].name.as_str()));
    let failures = shown.outcomes.iter().map(|outcome| {
        Json::Object(vec![
            ("exception", outcome.exception.as_deref().into()),
            ("messages", Json::list(outcome.messages.iter().copied())),
            ("places", Json::list(outcome.places.iter().map(|&span| at(source, span)))),
        ])
    });
    let (code, bytes) = match shown.code {
        Machine::Own(bytes) => ("own", bytes),
        Machine::InPlace => ("in place of every call", 0),
        Machine::Unused => ("unused", 0),
    };
    Json::Object(vec![
        ("name", shown.name.as_str().into()),
        ("file", path(source, shown.spot).into()),
        ("line", shown.spot.1.into()),
        ("signature", shown.signature.as_str().into()),
        ("code", code.into()),
        ("bytes", bytes.into()),
        ("calls", names(&shown.calls)),
        ("called_by", names(&shown.callers)),
        ("affects", names(&shown.affects)),
        ("reads", Json::list(shown.effects.reads.iter().map(String::as_str))),
        ("sets", Json::list(shown.effects.sets.iter().map(String::as_str))),
        ("prints", shown.effects.prints.into()),
        ("can_fail", Json::list(failures)),
    ])
}

/// The names of all modules, in lines of limited length.
fn listed_modules() -> String {
    let names: Vec<String> = Source::library_modules().iter().map(|name| format!("`{name}`")).collect();
    wrapped(&names.join(", ")).lines().map(|line| format!("  {line}\n")).collect()
}

/// All rules on one page, for a reader or a language model that doesn't know Typhon.
pub fn guide(commands: &str) -> String {
    let mut out = String::from(
        "# Typhon in one page\n\n\
        Typhon compiles typed Python to native code. Every program for Typhon is also a\n\
        program for Python 3.15, with the same output. Where Typhon can't give Python's answer, it\n\
        stops and says so; it never gives another answer.\n\n\
        ## What you can write in this version\n\n\
        - `int`, `float`, `complex`, `bool`, `str`, `bytes`, `bytearray`, `memoryview`, `None`,\n\
        \x20 `range`, `slice`, and `list`, `dict`, `set`, `frozenset` and `tuple` of anything, also `tuple[T, ...]`,\n\
        \x20 `NamedTuple` and `TypedDict`\n\
        - Unions such as `int | str | None`. A test with `isinstance`, `is None` or `match` says which\n\
        \x20 type it is from there on. Also `Literal`, `Final`, `NewType` and `type Name = ...`\n\
        - `Any` and `object`. Where such a value is used as something else, the program tests it\n\
        - Functions with defaults, `*args`, `**kwargs`, `/` and `*`; functions inside of functions,\n\
        \x20 `lambda`, `Callable[[A], R]`, decorators and `@overload`\n\
        - Parameters that take any `Iterable[T]`, `Sequence[T]`, `Mapping[K, V]` or `Protocol`\n\
        - `if`, `while`, `for`, `match`, `:=`, `with`, comprehensions, slices, `a, *rest = values`\n\
        - f-strings, `%` and `.format` with written formats, and the usual methods of all types\n\
        - Classes with one base (and any number of `Protocol`s), `super`, `@property` with setters\n\
        \x20 and deleters, `cached_property`, `@classmethod`, `@staticmethod`, `@abstractmethod`,\n\
        \x20 `@dataclass`, enums, `__slots__`, and the special methods for operators, comparing, hashing,\n\
        \x20 printing, items, loops, calls, `with`, attributes such as `__getattr__`, and descriptors\n\
        - Generic functions and classes: `def first[T](xs: list[T]) -> T`, or with `TypeVar`\n\
        - `try`, `except`, `else`, `finally` and `raise ... from`, with Python's exceptions and your own\n\
        - Generators with `send`, `throw`, `close` and a result; `yield from`, `@contextmanager`\n\
        - `async def`, `await`, `async for` and `async with`; `asyncio` with its tasks, groups, time\n\
        \x20 limits, locks and queues\n\
        - Generator expressions, `zip`, `map` and the like right where a `for` or a call such as `sum`\n\
        \x20 goes over them\n\
        - `import` of your own files and folders; files with text or bytes\n\
        - These modules, without some rarely used parts:\n",
    );
    out += &listed_modules();
    out += "- Not yet: a second base class with code, threads, networks and processes in `asyncio`,\n\
        \x20 metaclasses, and all other modules. Each of them is an error (E0901) before the\n\
        \x20 program starts\n\
        \n\
        ## Rules on top of Python's\n\n\
        - Every parameter and every result has a type. `run` and `build` work out those that nobody\n\
        \x20 wrote, and start only if they find all of them. Types of variables are always worked out.\n\
        - A variable keeps one type. Start a sum of floats with `0.0`.\n\
        - An `int` doesn't turn into a `float` by itself. Write `2.0` or `float(n)`.\n\
        - Whole numbers have any size. Those that fit in 64 bits are as fast as in Rust.\n\
        - A value that can be `None` has to be tested before it is used.\n\
        - Attributes are created in `__init__` or declared in the class, and all of them get a value.\n\
        - Memory is given back right after the last use, and objects that own each other in a\n\
        \x20 circle are found from time to time. There is nothing to do.\n\n\
        ## Working with it\n\n";
    for line in commands.lines().filter(|line| line.starts_with("  typhon ")) {
        let (command, text) = line.trim().split_once("  ").unwrap_or((line.trim(), ""));
        let _ = writeln!(out, "- `{command}`: {}", text.trim());
    }
    out += "\nAdd `--json` to `check` and `why`. Each problem comes with its place, the rule behind it, related\n\
        places, and `fix.edits` that can be applied as they are.\n\n\
        Exit codes: 0 fine, 1 a Python exception, 2 errors in the code, 3 a loud stop.\n\n\
        ## Bringing code over that has no types\n\n\
        `typhon run app.py` looks at how the whole program uses each value, and works out the types\n\
        without touching the file. Where a value could be `None` and nothing tests that, the program\n\
        stops if it is.\n\n\
        `typhon check --fix app/` writes the types in. It also makes the changes that can't break\n\
        anything, such as `2.0` for `2` where a `float` belongs. The program still does the same in\n\
        Python, and from then on nothing about its types is left to chance.\n\n\
        - What is left are places where no single type fits, or where a value might be `None`. Each\n\
        \x20 comes with the lines that disagree. Change those, and run it again.\n\
        - `# typhon guessed: name` marks what nothing in the program proves, for example because nobody\n\
        \x20 calls the function. Check the type, then delete the comment.\n\
        - A value that really has several types gets a union such as `int | str`, and `sides` in the\n\
        \x20 `--json` has a line for each of them. If one of those lines is a mistake, correct it, take\n\
        \x20 the union out again, and run it once more.\n\
        - `--diff` instead of `--fix` shows the changes as a patch, and writes nothing. `--json` has\n\
        \x20 every type with the line that it comes from.\n\n\
        ## Making a program faster\n\n\
        Run `typhon why file.py`. It lists the checks and slow calls that are left inside loops, each\n\
        with what the compiler knows about the values. A check goes away once the compiler can see a\n\
        limit, for example from `if n > 1_000_000: ...` with a `return`, or an `assert n < 1_000_000`.\n\
        For a loop over the positions of two lists, `assert len(a) == len(b)` before it is enough.\n\n\
        `typhon check --strict file.py` accepts nothing that is left to luck: no unproven check, and no\n\
        exception that nobody catches. Each message has the test that is missing.\n\n\
        ## Loud stops\n\n";
    let stops = |failure: &&Failure| failure.exception().is_none() && **failure != Failure::TooBig;
    for failure in Failure::ALL.iter().filter(stops) {
        let message = match failure.message() {
            "" => "something in the library isn't supported yet; the message says what",
            message => message,
        };
        let _ = writeln!(out, "- {message}");
    }
    out += "\n## Error codes\n\n`typhon why <code>` shows an example of each.\n\n";
    for code in CODES {
        let _ = writeln!(out, "- {}: {}. {}", code.code, code.title, code.why);
    }
    out
}

//! The examples in docstrings, for `doctest.testmod()`.
//!
//! Python reads them while the program runs. Here they become a part of the program: a function
//! for each docstring that runs its examples one after the other. So they are checked, compiled
//! and optimized like everything else, and a mistake in one of them is found where it was
//! written. `library/doctest.py` compares what they print, and says what is wrong.

use crate::lexer::Lexer;
use crate::token::{Kind, Token};
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::Write;
use typhon_base::{Example, Source, Span};

/// The names in `library/doctest.py` that this code uses.
pub const NAMES: [&str; 3] = ["_doctest_examples", "_DocTestRun", "_doctest_show"];

/// The file with everything that `testmod` runs.
#[derive(Default)]
pub struct Examples {
    pub text: String,
    pub all: Vec<Example>,
}

/// Something with a name that can have a docstring.
struct Owner {
    /// Its name after the one of the module: `.Shape.area`.
    name: String,
    /// The first line of its definition, counted from 0.
    line: usize,
    text: Option<Token>,
}

/// A part of a docstring that starts with `>>>`.
#[derive(Debug, Default, PartialEq)]
struct Part {
    source: String,
    want: String,
    /// What the last lines of a traceback say, if it shows one.
    error: Option<String>,
    /// Flags that it sets, and flags that it clears.
    flags: [u32; 2],
    /// Its first line in the docstring, counted from 0, and how far it is indented there.
    line: usize,
}

const FLAGS: [&str; 11] = [
    "DONT_ACCEPT_TRUE_FOR_1",
    "DONT_ACCEPT_BLANKLINE",
    "NORMALIZE_WHITESPACE",
    "ELLIPSIS",
    "SKIP",
    "IGNORE_EXCEPTION_DETAIL",
    "REPORT_UDIFF",
    "REPORT_CDIFF",
    "REPORT_NDIFF",
    "REPORT_ONLY_FIRST_FAILURE",
    "FAIL_FAST",
];
const SKIP: u32 = 16;

/// All that `testmod` runs for the main file. If that has no call of it, there is nothing to run.
pub fn examples(source: &Source) -> Examples {
    let mut found = Examples::default();
    let mut run = String::new();
    let owners = if source.text().contains("testmod") { owners(source) } else { vec![] };
    let lexer = Lexer::new(source, Source::MAIN);
    for (number, owner) in owners.iter().enumerate() {
        let doc = owner.text.and_then(|token| Some((token, lexer.text_value(token).ok()?)));
        let parts = match &doc {
            Some((_, text)) => match parts(text, &owner.name) {
                Ok(parts) => parts,
                Err(problem) => {
                    // Python looks at all of them before it runs the first one.
                    run = format!("    raise ValueError({})\n", quoted(&problem));
                    found = Examples::default();
                    break;
                }
            },
            None => vec![],
        };
        let line = if doc.is_some() { line_of(source, owner.line) } else { 0 };
        let _ = writeln!(run, "    _doctest_run.test({}, {line})", quoted(&owner.name));
        if let Some((token, text)) = doc.filter(|_| !parts.is_empty()) {
            let _ = writeln!(run, "    _doctest_{number}(_doctest_run)");
            let _ = writeln!(found.text, "def _doctest_{number}(_doctest_run: _DocTestRun) -> None:");
            let lines = lines_in_file(source, token, &text);
            for (index, part) in parts.iter().enumerate() {
                let name = format!("<doctest __main__{}[{index}]>", owner.name);
                let others = &parts[index + 1..];
                found.add(part, name, &lines, if is_needed(part, others) { others.len() } else { 0 });
            }
        }
    }
    let _ = write!(
        found.text,
        "def _doctest_examples(_doctest_run: _DocTestRun) -> None:\n    _doctest_run.begin(__file__)  # _doctest_show\n{run}"
    );
    found
}

impl Examples {
    /// Writes the code for an example. `lines` says where each line of the docstring is, and
    /// `left` how many come after it, if one of those needs it.
    fn add(&mut self, part: &Part, name: String, lines: &[(u32, &str)], left: usize) {
        let [on, off] = part.flags;
        let texts = format!("{}, {}, {on}, {off}", quoted(&part.source), quoted(&part.want));
        if on & SKIP != 0 {
            let _ = writeln!(self.text, "    _doctest_run.skips({}, {texts})", part.line);
            return;
        }
        let _ = writeln!(self.text, "    _doctest_run.starts({}, {texts})\n    try:", part.line);
        let mut example = Example { name, lines: vec![], instead: None };
        if part.error.is_some() {
            let start = self.text.len() as u32 + 8;
            self.text += "        _doctest_run.is_ruled_out()\n";
            example.instead = Some(Span::new(start, self.text.len() as u32 - 1));
        }
        let mut quote = None;
        for (index, line) in part.source.lines().enumerate() {
            // What is inside of a text stays as it is.
            if quote.is_none() {
                self.text += "        ";
            }
            quote = after(line, quote);
            let start = self.text.len() as u32;
            self.text += line;
            let (at, whole) = lines.get(part.line + index).copied().unwrap_or_default();
            let place = if whole.ends_with(line) { at + (whole.len() - line.len()) as u32 } else { at };
            example.lines.push((Span::new(start, self.text.len() as u32), place));
            self.text.push('\n');
        }
        self.text += "    except BaseException as error:\n";
        self.text += &match &part.error {
            Some(error) => format!("        _doctest_run.raises(error, {})\n", quoted(error)),
            // The others may need what this one didn't set.
            None if left > 0 => format!("        _doctest_run.stops(error, {left})\n        return\n"),
            None => "        _doctest_run.fails(error)\n".to_string(),
        };
        self.text += "    else:\n        _doctest_run.ends()\n";
        self.all.push(example);
    }
}

/// The text as a string for the lexer.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out += "\\n",
            c if c.is_control() => _ = write!(out, "\\U{:08x}", c as u32),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The names in a line that can get a value there. `f(x=1)` gives none to `x`.
fn set_in<'a>(line: &'a str, names: &mut Vec<&'a str>) {
    let is_part = |c: char| c.is_alphanumeric() || c == '_';
    let words = |text: &'a str| text.split(move |c| !is_part(c)).filter(|word| !word.is_empty());
    let code = line.trim_start();
    let first = words(code).next().unwrap_or_default();
    let (mut depth, mut quote, bytes) = (0, None, code.as_bytes());
    for (at, &byte) in bytes.iter().enumerate() {
        match (quote, byte) {
            (None, b'"' | b'\'') => quote = Some(byte),
            (Some(open), _) if open == byte && bytes[at - 1] != b'\\' => quote = None,
            (Some(_), _) => {}
            (None, b'(' | b'[' | b'{') => depth += 1,
            (None, b')' | b']' | b'}') => depth -= 1,
            (None, b'#') => break,
            (None, b'=') if at > 0 && (depth == 0 || bytes[at - 1] == b':') => {
                let is_test = bytes.get(at + 1) == Some(&b'=') || b"=!<>".contains(&bytes[at - 1]);
                // `<<=` and `>>=` set something too.
                if !is_test || [b"<<", b">>"].iter().any(|two| bytes[..at].ends_with(*two)) {
                    names.extend(words(&code[..at]));
                }
            }
            _ => {}
        }
    }
    let rest = words(code).skip(1);
    match first {
        "def" | "class" => names.extend(rest.take(1)),
        "for" => names.extend(rest.take_while(|word| *word != "in")),
        "with" | "except" => names.extend(rest.skip_while(|word| *word != "as").skip(1)),
        "import" | "from" | "del" | "case" => names.extend(rest),
        _ => {}
    }
}

/// Whether one of the examples after this one mentions something that it sets.
fn is_needed(part: &Part, others: &[Part]) -> bool {
    let mut names = vec![];
    part.source.lines().for_each(|line| set_in(line, &mut names));
    let is_part = |c: char| c.is_alphanumeric() || c == '_';
    let needs = |part: &Part| part.source.split(|c| !is_part(c)).any(|word| names.contains(&word));
    !names.is_empty() && others.iter().any(needs)
}

/// The quotes around the end of a line, if a text goes on after it.
fn after(line: &str, mut quote: Option<&'static str>) -> Option<&'static str> {
    let mut rest = line;
    while !rest.is_empty() {
        let skipped = match quote {
            Some(end) if rest.starts_with(end) => {
                quote = None;
                end.len()
            }
            Some(_) if rest.starts_with('\\') => 1 + rest[1..].chars().next().map_or(0, char::len_utf8),
            None if rest.starts_with('#') => return None,
            None if let Some(start) =
                ["\"\"\"", "'''", "\"", "'"].into_iter().find(|start| rest.starts_with(start)) =>
            {
                quote = Some(start);
                start.len()
            }
            _ => rest.chars().next().map_or(1, char::len_utf8),
        };
        rest = &rest[skipped..];
    }
    // The others only go on after a `\`.
    quote.filter(|end| end.len() == 3 || line.ends_with('\\'))
}

/// Everything in the main file that `testmod` looks at, in its order.
fn owners(source: &Source) -> Vec<Owner> {
    let Some(words) = crate::words(source, Source::MAIN) else { return vec![] };
    let text = |token: Token| source.snippet(Span::new(token.lo, token.hi));
    let line = |token: Token| source.line_at(source.before_types(Span::new(token.lo, token.hi)).lo).0 - 1;
    let wrappers = wrappers(source, &words);
    let docstring = |at: usize| {
        let is_it = words.get(at).is_some_and(|word| word.kind == Kind::Str)
            && matches!(words.get(at + 1).map(|word| word.kind), None | Some(Kind::Newline | Kind::Semicolon));
        is_it.then(|| words[at])
    };
    let mut found: HashMap<String, Owner> = HashMap::new();
    let first = words.iter().position(|word| word.kind != Kind::Newline).unwrap_or(0);
    found.insert(String::new(), Owner { name: String::new(), line: 0, text: docstring(first) });
    // The definitions around this point: what their names start with, and the level of their
    // block. Nobody looks into functions.
    let mut around: Vec<(Option<String>, usize)> = vec![];
    let (mut at, mut level) = (0, 0);
    let (mut decorators, mut start): (Vec<[&str; 2]>, _) = (vec![], None);
    // The first line of the class that starts last.
    let mut bases = "";
    let has_annotations = !source.text().contains("from __future__ import annotations");
    while let Some(&word) = words.get(at) {
        match word.kind {
            Kind::Indent => level += 1,
            Kind::Dedent => {
                level -= 1;
                around.retain(|open| open.1 <= level);
            }
            Kind::Newline => {}
            Kind::At => {
                start.get_or_insert(line(word));
                let end = next_line(&words, at);
                let called = words[at..end].iter().position(|word| word.kind == Kind::OpenParen);
                let last = words[called.map_or(end, |open| at + open) - 1];
                let part = |from: u32, to: Token| source.snippet(Span::new(from, to.hi));
                decorators.push([part(words[at + 1].lo, last), part(last.hi, words[end - 1])]);
                at = end;
                continue;
            }
            _ => {
                let prefix = around.last().map_or(Some(String::new()), |open| open.0.clone());
                let word = if word.kind == Kind::Async { words[at + 1] } else { word };
                let name = words[at..].iter().find(|word| word.kind == Kind::Name).map(|&word| text(word));
                let end = next_line(&words, at);
                if let (Kind::Def | Kind::Class, Some(name)) = (word.kind, name) {
                    let body = header_end(&words, at);
                    let is_block = words.get(body).is_some_and(|word| word.kind == Kind::Newline);
                    let own = prefix.as_ref().map(|prefix| format!("{prefix}.{}", mangled(prefix, name)));
                    if let Some(own) = &own {
                        let is_hidden = decorators.iter().any(|[name, _]| wrappers.contains(name));
                        let doc = docstring(if is_block { body + 2 } else { body }).filter(|_| !is_hidden);
                        let owner = Owner { name: own.clone(), line: start.unwrap_or_else(|| line(word)), text: doc };
                        // A property is the same for all that it does.
                        let is_more =
                            decorators.iter().any(|[name, _]| name.ends_with(".setter") || name.ends_with(".deleter"));
                        if !is_more || !found.contains_key(own) {
                            found.insert(own.clone(), owner);
                        }
                        if word.kind == Kind::Class {
                            made_by_python(&decorators, own, &mut found);
                        }
                    }
                    if is_block {
                        around.push((own.filter(|_| word.kind == Kind::Class), level + 1));
                        bases = source.snippet(Span::new(word.lo, words[body].lo));
                        at = body;
                        (decorators, start) = (vec![], None);
                        continue;
                    }
                }
                let is_lambda = words.get(at + 1).is_some_and(|word| word.kind == Kind::Assign)
                    && words.get(at + 2).is_some_and(|word| word.kind == Kind::Lambda);
                let is_annotated = has_annotations
                    && word.kind == Kind::Name
                    && words.get(at + 1).is_some_and(|word| word.kind == Kind::Colon)
                    && !["NamedTuple", "TypedDict"].iter().any(|base| level > 0 && bases.contains(base));
                if let (true, Some(name), Some(prefix)) = (is_lambda || is_annotated, name, prefix) {
                    // Python keeps the types of variables in a function of its own.
                    let name = match (is_lambda, prefix.is_empty()) {
                        (true, _) => mangled(&prefix, name),
                        (false, true) => "__annotate__".into(),
                        (false, false) => "__annotate_func__".into(),
                    };
                    let name = format!("{prefix}.{name}");
                    found.insert(name.clone(), Owner { name, line: line(word), text: None });
                }
                (decorators, start) = (vec![], None);
                at = end;
                continue;
            }
        }
        at += 1;
    }
    let mut all: Vec<Owner> = found.into_values().collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// What Python calls `name` in the class at the end of `prefix`: `_Shape__area` for `__area`.
fn mangled<'a>(prefix: &str, name: &'a str) -> Cow<'a, str> {
    let class = prefix.rsplit('.').next().unwrap_or("");
    // An inner class with such a name has got its own by now: `_Shape__Part`.
    let class = class.trim_start_matches('_').rsplit("__").next().unwrap_or(class);
    if class.is_empty() || !name.starts_with("__") || name.ends_with("__") {
        return Cow::Borrowed(name);
    }
    Cow::Owned(format!("_{class}{name}"))
}

/// Where the line ends that goes on here: its [`Kind::Newline`], or the end of everything.
pub(crate) fn next_line(words: &[Token], at: usize) -> usize {
    words[at..].iter().position(|word| word.kind == Kind::Newline).map_or(words.len(), |end| at + end)
}

/// What comes after the `:` of a definition.
pub(crate) fn header_end(words: &[Token], from: usize) -> usize {
    let mut depth = 0;
    for (at, word) in words.iter().enumerate().skip(from) {
        match word.kind {
            Kind::OpenParen | Kind::OpenBracket | Kind::OpenBrace => depth += 1,
            Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace => depth -= 1,
            Kind::Colon if depth == 0 => return at + 1,
            _ => {}
        }
    }
    words.len()
}

/// The functions of a class that Python writes itself. They have no examples, but `testmod`
/// counts them.
fn made_by_python(decorators: &[[&str; 2]], class: &str, found: &mut HashMap<String, Owner>) {
    let is_it = |[name, _]: &&[&str; 2]| matches!(*name, "dataclass" | "dataclasses.dataclass");
    let Some([_, options]) = decorators.iter().find(is_it) else { return };
    let options: String = options.split_whitespace().collect();
    let is = |option: &str| options.contains(&format!("{option}=True"));
    let is_not = |option: &str| options.contains(&format!("{option}=False"));
    let names: [(bool, &[&str]); 6] = [
        (!is_not("init"), &["__init__"]),
        (!is_not("repr"), &["__repr__"]),
        (!is_not("eq"), &["__eq__"]),
        (is("order"), &["__lt__", "__le__", "__gt__", "__ge__"]),
        (is("frozen"), &["__setattr__", "__delattr__"]),
        (is("unsafe_hash") || is("frozen") && !is_not("eq"), &["__hash__"]),
    ];
    for name in names.iter().filter(|(is_there, _)| *is_there).flat_map(|(_, names)| *names) {
        let name = format!("{class}.{name}");
        found.entry(name.clone()).or_insert(Owner { name, line: 0, text: None });
    }
}

/// The decorators of this file that hide the docstring of what they are for, because they return
/// another function and don't use `functools.wraps`.
fn wrappers<'a>(source: &'a Source, words: &[Token]) -> Vec<&'a str> {
    let text = |token: Token| source.snippet(Span::new(token.lo, token.hi));
    let mut found = vec![];
    let (mut level, mut open) = (0, None);
    for (at, word) in words.iter().enumerate() {
        match word.kind {
            Kind::Indent => level += 1,
            Kind::Dedent => {
                level -= 1;
                if let Some((name, start, inner, _)) = open.filter(|_| level == 0) {
                    let body: &str = source.snippet(Span::new(start, word.lo));
                    if inner && !body.contains("wraps(") && !body.contains("update_wrapper(") {
                        found.push(name);
                    }
                    open = None;
                }
            }
            Kind::Def if level == 0 => {
                open = words.get(at + 1).map(|&name| (text(name), word.lo, false, ()));
            }
            Kind::Def => open = open.map(|(name, start, ..)| (name, start, true, ())),
            _ => {}
        }
    }
    found
}

/// Where Python looks for a docstring: the first line from a definition on that starts with a
/// quote, or has one after a `:`.
fn line_of(source: &Source, from: usize) -> usize {
    let is_quote = |rest: &str| {
        let rest = rest.trim_start();
        rest.trim_start_matches(|c: char| c == '_' || c.is_alphanumeric()).starts_with(['"', '\''])
    };
    let has_one = |line: &str| is_quote(line) || line.match_indices(':').any(|(at, _)| is_quote(&line[at + 1..]));
    source.text().lines().skip(from).position(has_one).map_or(from, |line| from + line)
}

/// For each line of a docstring: where it starts in the file, and what is there.
fn lines_in_file<'a>(source: &'a Source, token: Token, text: &str) -> Vec<(u32, &'a str)> {
    let whole = source.snippet(Span::new(token.lo, token.hi));
    let start = whole.find(['"', '\'']).unwrap_or(0);
    let is_long = ["\"\"\"", "'''"].iter().any(|quotes| whole[start..].starts_with(quotes));
    let size = if is_long && whole.len() >= start + 6 { 3 } else { 1 };
    let body = &whole[start + size..whole.len() - size];
    let mut at = token.lo + (start + size) as u32;
    let lines: Vec<(u32, &str)> = body
        .split('\n')
        .map(|line| {
            let start = at;
            at += line.len() as u32 + 1;
            (start, line.trim_end_matches('\r'))
        })
        .collect();
    if lines.len() == text.split('\n').count() { lines } else { vec![(token.lo, "")] }
}

/// Python takes away the indentation that all lines but the first one have.
fn cleaned(text: &str) -> String {
    let text = with_spaces(text);
    let (first, rest) = text.split_once('\n').map_or((&text[..], None), |(first, rest)| (first, Some(rest)));
    let first = first.trim_start_matches(' ');
    let Some(rest) = rest else { return first.to_string() };
    let indent = |line: &str| line.len() - line.trim_start_matches(' ').len();
    let margin = rest.split('\n').filter(|line| indent(line) < line.len()).map(indent).min().unwrap_or(0);
    let lines = rest.split('\n').map(|line| &line[margin.min(indent(line))..]);
    std::iter::once(first).chain(lines).collect::<Vec<&str>>().join("\n")
}

/// `text.expandtabs()`
fn with_spaces(text: &str) -> String {
    let (mut out, mut column) = (String::with_capacity(text.len()), 0);
    for c in text.chars() {
        match c {
            '\t' => {
                let size = 8 - column % 8;
                (0..size).for_each(|_| out.push(' '));
                column += size;
            }
            '\n' | '\r' => {
                out.push(c);
                column = 0;
            }
            _ => {
                out.push(c);
                column += 1;
            }
        }
    }
    out
}

/// All examples in a docstring, or what Python says if it can't read them.
fn parts(text: &str, owner: &str) -> Result<Vec<Part>, String> {
    let text = cleaned(text);
    let lines: Vec<&str> = text.split('\n').collect();
    let start_of = |line: &str| line.len() - line.trim_start_matches(' ').len();
    let starts = |line: &str, prompt: &str| line.trim_start_matches(' ').starts_with(prompt);
    let (mut found, mut at) = (vec![], 0);
    while at < lines.len() {
        if !starts(lines[at], ">>>") {
            at += 1;
            continue;
        }
        let (line, indent) = (at, start_of(lines[at]));
        at += 1;
        while at < lines.len() && starts(lines[at], "...") {
            at += 1;
        }
        let code = &lines[line..at];
        for (more, whole) in code.iter().enumerate() {
            if let Some(after) = whole.chars().nth(indent + 3).filter(|&c| c != ' ') {
                _ = after;
                let prompt: String = whole.chars().skip(indent).take(3).collect();
                return Err(format!(
                    "line {} of the docstring for __main__{owner} lacks blank after {prompt}: {}",
                    line + more + 1,
                    python_quoted(whole)
                ));
            }
        }
        let prefix = format!("{}.", " ".repeat(indent));
        inconsistent(&code[1..], &prefix, line, owner)?;
        let want = at;
        while at < lines.len() && start_of(lines[at]) < lines[at].len() && !starts(lines[at], ">>>") {
            at += 1;
        }
        let expected = &lines[want..at];
        inconsistent(expected, &" ".repeat(indent), want, owner)?;
        let without = |line: &&str, size: usize| line.chars().skip(size).collect::<String>() + "\n";
        let mut source: String = code.iter().map(|line| without(line, indent + 4)).collect();
        if source.ends_with("\n\n") {
            // Python joins the lines, so an empty one at the end adds nothing.
            source.pop();
        }
        let want: String = expected.iter().map(|line| without(line, indent)).collect();
        let flags = flags(&source, line, owner)?;
        let is_nothing = source.trim_start_matches(' ').starts_with(['#', '\n']) && source.lines().count() == 1;
        if is_nothing {
            continue;
        }
        found.push(Part { error: error(&want), source, want, flags, line });
    }
    Ok(found)
}

fn inconsistent(lines: &[&str], prefix: &str, first: usize, owner: &str) -> Result<(), String> {
    match lines.iter().position(|line| !line.is_empty() && !line.starts_with(prefix)) {
        Some(at) => Err(format!(
            "line {} of the docstring for __main__{owner} has inconsistent leading whitespace: {}",
            first + at + 1,
            python_quoted(lines[at])
        )),
        None => Ok(()),
    }
}

/// `repr(line)`, for a line without anything odd in it.
fn python_quoted(line: &str) -> String {
    let quote = if line.contains('\'') && !line.contains('"') { '"' } else { '\'' };
    let escaped = line.replace('\\', "\\\\").replace(quote, &format!("\\{quote}"));
    format!("{quote}{escaped}{quote}")
}

/// What a traceback says at its end, if this is one.
fn error(want: &str) -> Option<String> {
    let mut lines = want.split_inclusive('\n');
    let first = lines.next()?.trim_end();
    if !matches!(first, "Traceback (most recent call last):" | "Traceback (innermost last):") {
        return None;
    }
    let mut lines = lines.skip_while(|line| !line.starts_with(|c: char| c == '_' || c.is_alphanumeric())).peekable();
    lines.peek()?;
    Some(lines.collect())
}

/// What `# doctest: +ELLIPSIS` and the like say.
fn flags(source: &str, line: usize, owner: &str) -> Result<[u32; 2], String> {
    let mut all = [0; 2];
    for text in source.lines() {
        let directive = text.match_indices('#').find_map(|(at, _)| {
            let rest = text[at + 1..].trim_start().strip_prefix("doctest:")?;
            (!rest.contains(['"', '\''])).then_some(rest)
        });
        for option in directive.unwrap_or_default().replace(',', " ").split_whitespace() {
            let sign = option.chars().next().and_then(|sign| "+-".find(sign));
            let flag = FLAGS.iter().position(|flag| option.get(1..) == Some(flag));
            let (Some(sign), Some(flag)) = (sign, flag) else {
                let option = python_quoted(option);
                return Err(format!(
                    "line {} of the doctest for __main__{owner} has an invalid option: {option}",
                    line + 1
                ));
            };
            all[sign] |= 1 << flag;
            all[1 - sign] &= !(1 << flag);
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_end_where_python_ends_them() {
        let text = "Adds.\n\n    >>> add(1, 2)\n    3\n    >>> for x in y:\n    ...     x\n    1\n    2\n\n    more\n";
        let parts = parts(text, ".add").unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!((&parts[0].source[..], &parts[0].want[..], parts[0].line), ("add(1, 2)\n", "3\n", 2));
        assert_eq!((&parts[1].source[..], &parts[1].want[..]), ("for x in y:\n    x\n", "1\n2\n"));
    }

    #[test]
    fn a_traceback_ends_with_what_it_says() {
        let text = ">>> f()\nTraceback (most recent call last):\n    ...\nValueError: no\n  more\n";
        assert_eq!(parts(text, "").unwrap()[0].error.as_deref(), Some("ValueError: no\n  more\n"));
        assert_eq!(error("Traceback (most recent call last):\n    ...\n"), None);
    }

    #[test]
    fn only_some_examples_are_needed_later() {
        let is_needed = |first: &str, other: &str| {
            let all = parts(&format!(">>> {first}\n>>> {other}\n"), "").unwrap();
            is_needed(&all[0], &all[1..])
        };
        for source in ["x = 1", "a, x = 1, 2", "x <<= 1", "import x", "f(x := 3)", "x[0] += 1", "for x in y: 1"] {
            assert!(is_needed(source, "print(x)"), "{source}");
        }
        for source in ["f(x=1)", "x == 1", "x <= 1", "'x = b'", "print(x) # x = 1", "x.a", "for i in x: 1", "y = x"] {
            assert!(!is_needed(source, "print(x)"), "{source}");
        }
        assert!(!is_needed("x = 1", "print(y, xs)"));
    }

    #[test]
    fn texts_over_several_lines_are_seen() {
        assert_eq!(after("x = \"\"\"a", None), Some("\"\"\""));
        assert_eq!(after("b\"\"\" + 'c'", Some("\"\"\"")), None);
        assert_eq!(after("x = 'it\\'s' # \"\"\"", None), None);
    }
}

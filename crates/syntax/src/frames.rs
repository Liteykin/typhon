//! The lines of a traceback that show one place, exactly as Python draws them. It marks the
//! part of a line that failed: `~~~~^^^` under a call, an operator or an index, `^^^^` under
//! anything else, and nothing at all if that would be the whole line.

use crate::{Kind, Symbols, lexer::Lexer};
use std::collections::BTreeSet;
use std::fmt::Write;
use typhon_abi::marks::{self, Marks};
use typhon_base::{Source, Span};

/// What Python writes before each line of code and before its marks.
const MARGIN: &str = "    ";

/// A part of an entry: a line, and the marks under it.
pub struct Shown<'s> {
    /// What the line starts with, or all lines before it.
    pub before: String,
    pub code: &'s str,
    pub marks: Marks,
}

impl Shown<'_> {
    fn plain(line: String) -> Shown<'static> {
        Shown { before: line, code: "", marks: Marks::NONE }
    }
}

/// The entry for a place in a function. What led to one outside of any function comes first: the
/// imports in `imported`, which has one for each file.
pub fn entry(source: &Source, path: &dyn Fn(&str) -> String, imported: &[Span], function: &str, span: Span) -> String {
    let mut out = String::new();
    for Shown { before, code, marks } in shown(source, path, imported, function, span) {
        let _ = writeln!(out, "{before}{code}");
        if marks != Marks::NONE {
            out += MARGIN;
            marks.write(&mut out);
            out.push('\n');
        }
    }
    out
}

/// The parts of such an entry. The code belongs to the source, because many places can be in the
/// same long line.
pub fn shown<'s>(
    source: &'s Source,
    path: &dyn Fn(&str) -> String,
    imported: &[Span],
    function: &str,
    span: Span,
) -> Vec<Shown<'s>> {
    let span = source.before_types(span);
    let span = Span::new(start(source, span), span.hi);
    let of_code = |mut out: Vec<Shown<'s>>, path: &str, line: usize, function: &str| {
        let first = out.len();
        out.extend(marked(source, span));
        out[first].before.insert_str(0, &format!("  File \"{path}\", line {line}, in {function}\n"));
        out
    };
    if let Some((example, line)) = source.example_at(span.lo) {
        return of_code(vec![], &source.example(example).name, line + 1, "<module>");
    }
    if source.timed_file() == Some(source.file_of(span.lo)) {
        // Python has no text for these lines.
        let Some(piece) = source.piece_at(span.lo) else { return vec![] };
        let function = if function.starts_with("_timeit_") { "inner" } else { function };
        return vec![Shown::plain(format!("  File \"<timeit-src>\", line {}, in {function}", piece.line))];
    }
    if let Some(found) = source.evaluated_in(source.file_of(span.lo)) {
        let line = source.piece_at(span.lo).map_or(1, |piece| piece.line);
        if !found.is_inner && function != "<module>" {
            return vec![Shown::plain(format!("  File \"{}\", line {line}, in {function}", found.name))];
        }
        let mut call = shown(source, path, imported, function, found.call);
        call.push(Shown::plain(format!("  File \"{}\", line {line}, in <module>", found.name)));
        return call;
    }
    if source.examples() == Some(source.file_of(span.lo)) {
        // The code around the examples, which nobody wrote.
        return vec![];
    }
    let mut out = vec![];
    if let (Some(&import), "<module>") = (imported.get(source.file_of(span.lo)), function)
        && import != Span::default()
    {
        out = shown(source, path, imported, function, import);
    }
    of_code(out, &path(source.path_of(span)), source.line_at(span.lo).0, function)
}

/// The words of an expression, and for each how many brackets are around it. There are none if it
/// isn't only one.
fn words(source: &Source, span: Span) -> Vec<(Kind, Span, usize)> {
    let mut lexer = Lexer::new(source, source.file_of(span.lo));
    // As if there were parentheses around it.
    lexer.enter(span.lo, span.hi);
    let (mut symbols, mut depth, mut words) = (Symbols::new(0), 0, vec![]);
    loop {
        let word = lexer.next(&mut symbols);
        if word.kind == Kind::End || word.lo >= span.hi {
            return words;
        }
        if word.kind == Kind::Error {
            return vec![];
        }
        depth -= is_closing(word.kind) as usize;
        words.push((word.kind, Span::new(word.lo, word.hi), depth));
        depth +=
            matches!(word.kind, Kind::OpenParen | Kind::OpenBracket | Kind::OpenBrace | Kind::Format | Kind::Template)
                as usize;
    }
}

fn is_closing(kind: Kind) -> bool {
    matches!(kind, Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace | Kind::FormatEnd)
}

/// A method on a line of its own is where its call starts.
fn start(source: &Source, span: Span) -> u32 {
    if !source.snippet(span).contains('\n') {
        return span.lo;
    }
    let words = words(source, span);
    let line = |span: Span| source.line_at(span.lo).0;
    match part(&words) {
        Some((at, _)) if words[at].0 == Kind::OpenParen && at > 1 && words[at - 2].0 == Kind::Dot => {
            let name = words[at - 1].1;
            if line(name) == line(span) { span.lo } else { name.lo }
        }
        _ => span.lo,
    }
}

/// The words that say what an expression does: an operator, or everything from a bracket on.
fn part(words: &[(Kind, Span, usize)]) -> Option<(usize, usize)> {
    use Kind::*;
    let (mut best, mut ends) = (None, false);
    for (at, &(kind, _, depth)) in words.iter().enumerate() {
        if depth > 0 {
            continue;
        }
        let binds = match kind {
            True | False | NoneValue => {
                ends = true;
                continue;
            }
            // Other keywords make it a statement, or something without parts.
            Comma | Walrus | Assign | Colon | Less | LessEq | Greater | GreaterEq | EqEq | NotEq => return None,
            _ if (kind as u8) < Name as u8 => return None,
            Bar => 1,
            Caret => 2,
            Amp => 3,
            LessLess | GreaterGreater => 4,
            Plus | Minus if ends => 5,
            Star | Slash | SlashSlash | Percent | At => 6,
            Plus | Minus | Tilde => 7,
            StarStar => 8,
            _ => {
                ends = true;
                continue;
            }
        };
        ends = false;
        // `a ** -b`
        if binds == 7 && best.is_some() {
            continue;
        }
        // `a - b - c` ends with the last one, `a ** b ** c` starts with the first.
        if best.is_none_or(|(_, other)| binds < other || binds == other && binds < 7) {
            best = Some((at, binds));
        }
    }
    if let Some((at, binds)) = best {
        return (binds != 7).then_some((at, at + 1));
    }
    let last = words.last().filter(|word| matches!(word.0, CloseParen | CloseBracket))?;
    let open = words
        .iter()
        .rposition(|word| word.2 == 0 && matches!(word.0, OpenParen | OpenBracket) && word.1.lo < last.1.lo)?;
    (open > 0).then_some((open, words.len()))
}

/// Whether nothing stands out: `return f(...)` and `x = f(...)`.
fn is_plain(before: &str, after: &str, words: &[(Kind, Span, usize)]) -> bool {
    let Some((open, _)) = part(words).filter(|&(at, _)| words[at].0 == Kind::OpenParen) else { return false };
    let ends = after.is_empty() || after.starts_with(['#', ';']);
    let is_name = |text: &str| text.chars().all(|c| c.is_alphanumeric() || c == '_');
    let is_set = || before.strip_suffix('=').is_some_and(|name| is_name(name.trim_end()));
    ends && (before == "return" && open == 1 && words[0].0 == Kind::Name || is_set())
}

/// How wide a text is in a terminal.
fn width(text: &str) -> usize {
    let is_wide = |c: char| {
        matches!(c as u32, 0x1100..=0x115F | 0x2E80..=0x303E | 0x3041..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF
            | 0xFE30..=0xFE6F | 0xFF01..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1F64F | 0x1F680..=0x1F6FF
            | 0x1F900..=0x1F9FF | 0x20000..=0x3FFFD)
    };
    if text.is_ascii() { text.len() } else { text.chars().map(|c| 1 + is_wide(c) as usize).sum() }
}

/// The code at a place with its marks.
fn marked(source: &Source, span: Span) -> Vec<Shown<'_>> {
    let (first, last) = (source.line_at(span.lo).1, source.line_at(span.hi.max(span.lo + 1) - 1).1);
    let mut lines = vec![];
    let mut at = first;
    while at <= last {
        let line = source.line_text(at);
        lines.push((at, line));
        at += line.len() + 1;
    }
    // Python only takes away spaces and tabs, and only if all lines start with the same ones.
    let indent = |line: &'_ str| line.len() - line.trim_start_matches([' ', '\t']).len();
    let mut written = lines.iter().map(|&(_, line)| line).filter(|line| !line.trim().is_empty());
    let first_line = written.next().unwrap_or("");
    let margin = written.fold(indent(first_line), |margin, line| {
        let same = line.bytes().zip(first_line.bytes()).take_while(|(a, b)| a == b).count();
        margin.min(same)
    });
    let words = words(source, span);
    let part = part(&words);
    let (before, after) = (&lines[0].1[..span.lo as usize - first], lines[lines.len() - 1]);
    let after = &after.1[(span.hi as usize - after.0).min(after.1.len())..];
    let has_marks = !is_plain(before.trim(), after.trim(), &words)
        && (part.is_some() || !before.trim().is_empty() || !after.trim().is_empty());

    // Only the lines around the ends of each part are worth a look.
    let mut shown = BTreeSet::from([0, lines.len() - 1]);
    let part = part.map(|(from, to)| Span::new(words[from].1.lo, words[to - 1].1.hi));
    for end in part.iter().flat_map(|part| [part.lo, part.hi]) {
        let line = lines.iter().rposition(|(start, _)| *start <= end as usize).unwrap_or(0);
        shown.extend((line.saturating_sub(1)..=line + 1).filter(|&line| line < lines.len()));
    }
    let mut out = vec![];
    let mut done = 0;
    for number in shown {
        match number - done {
            0 | 1 => {}
            2 => show(&mut out, lines[number - 1], margin, span, part, has_marks),
            more => out.push(Shown::plain(format!("{MARGIN}...<{} lines>...", more - 1))),
        }
        show(&mut out, lines[number], margin, span, part, has_marks);
        done = number;
    }
    out
}

/// Adds one of the lines, and the marks under it.
fn show<'s>(
    out: &mut Vec<Shown<'s>>,
    line: (usize, &'s str),
    margin: usize,
    span: Span,
    part: Option<Span>,
    has_marks: bool,
) {
    let (start, line) = line;
    // Nothing is left of an empty line.
    let from = if line.trim().is_empty() { line.len() } else { margin };
    let mut shown = Shown { before: MARGIN.into(), code: &line[from..], marks: Marks::NONE };
    if !has_marks {
        return out.push(shown);
    }
    let first = (line.len() - line.trim_start().len()).max(from);
    let at = |place: u32| (place as usize).saturating_sub(start);
    let end = at(span.hi).clamp(from, line.len());
    let code = at(span.lo).max(first).min(end);
    // Without a part that stands out, all of it does.
    let (lo, hi) = part.map_or((code, end), |part| (at(part.lo).clamp(code, end), at(part.hi).clamp(code, end)));
    // Python counts the spaces before the code one by one, even wide ones.
    let spaces = if code == first { line[from..code].chars().count() } else { width(&line[from..code]) };
    let column = |place: usize| if place == code { spaces } else { width(&line[from..place]) };
    let counts = [spaces, column(lo) - spaces, column(hi) - column(lo), column(end) - column(hi)];
    // Python also writes a line for no marks at all, and there is no other form for very many.
    let own_line = match Marks::new(counts).filter(|&marks| marks != Marks::NONE) {
        Some(marks) => {
            shown.marks = marks;
            None
        }
        None => {
            let mut text = String::from(MARGIN);
            marks::write(counts, &mut text);
            Some(Shown::plain(text))
        }
    };
    out.push(shown);
    out.extend(own_line);
}

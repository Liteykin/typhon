//! Replaces calls of `namedtuple` with classes that have a typed line for each part.

use super::*;
use std::ops::Range;
use typhon_check::{FoundTuple, TypedPart};
use typhon_syntax::Body;

const INDENT: &str = "    ";
const MAKER: &str = "namedtuple";
/// The number of line ends around a class.
const SPACE: usize = 3;

/// The new text of one file, as edits of the old one.
struct Page<'s> {
    source: &'s Source,
    file: usize,
    header: Header,
    edits: Vec<(Span, String)>,
    /// The parts that got a line: the place of the edit, the number of lines after its start, and
    /// the note.
    placed: Vec<(Span, usize, Note)>,
    /// The number of calls that were replaced.
    calls: usize,
}

impl Project {
    /// Writes a class for each call whose parts all have types. Returns whether there was one.
    pub(super) fn write_tuples(&mut self, source: &Source, all: &[FoundTuple]) -> bool {
        let mut pages: Vec<Page> = vec![];
        for tuple in all {
            let file = source.file_of(tuple.class.lo);
            if !self.can_write(source, file) || has_long_line(source, tuple) {
                continue;
            }
            let index = pages.iter().position(|page| page.file == file).unwrap_or_else(|| {
                pages.push(Page::new(source, file));
                pages.len() - 1
            });
            pages[index].add(tuple);
        }
        for page in &mut pages {
            page.end();
            self.edit(source, page.edits.clone());
        }
        for page in &pages {
            self.notes.extend(page.notes());
        }
        !pages.is_empty()
    }
}

impl<'s> Page<'s> {
    fn new(source: &'s Source, file: usize) -> Page<'s> {
        let mut header = Header::new(source, file);
        header.needs("typing", "NamedTuple");
        Page { source, file, header, edits: vec![], placed: vec![], calls: 0 }
    }

    /// The rest of the text from a place on.
    fn after(&self, at: u32) -> &'s str {
        &self.source.padded()[at as usize..self.source.range(self.file).end]
    }

    fn before(&self, at: u32) -> &'s str {
        &self.source.padded()[self.source.range(self.file).start..at as usize]
    }

    fn end_of_line(&self, at: u32) -> u32 {
        let rest = self.after(at);
        at + rest.find('\n').unwrap_or(rest.len()) as u32
    }

    fn start_of_line(&self, at: u32) -> u32 {
        at - (self.before(at).len() - self.before(at).rfind('\n').map_or(0, |end| end + 1)) as u32
    }

    fn add(&mut self, tuple: &FoundTuple) {
        self.calls += 1;
        let lines: Vec<String> = tuple.parts.iter().map(|part| self.line(part)).collect();
        match &tuple.of.body {
            None => self.whole_class(tuple, &lines),
            Some(body) => self.with_body(tuple, body, &lines),
        }
    }

    /// The line for a part, like `prom: str = ""`.
    fn line(&mut self, part: &TypedPart) -> String {
        let ty = self.header.name(self.source, &part.found);
        let line = format!("{}: {ty}", self.source.snippet(part.found.name));
        match part.default.map(|default| self.source.snippet(default)) {
            // Without the parentheses of the call, the value needs its own.
            Some(value) if value.contains('\n') => format!("{line} = ({value})"),
            Some(value) => format!("{line} = {value}"),
            None => line,
        }
    }

    fn put(&mut self, tuple: &FoundTuple, place: Span, text: String, first: usize) {
        for (index, part) in tuple.parts.iter().enumerate() {
            let note = self.note(part);
            self.placed.push((place, first + index, note));
        }
        self.edits.push((place, text));
    }

    /// Replaces a call like `Move = namedtuple("Move", "i j")`.
    fn whole_class(&mut self, tuple: &FoundTuple, lines: &[String]) {
        let mut place = tuple.of.call;
        let (start, end) = (self.start_of_line(place.lo), self.end_of_line(place.hi));
        let above = self.before(start);
        let code = above.trim_end_matches('\n');
        let is_described = code.len() + 1 == above.len() && code.rsplit('\n').next().unwrap_or(code).starts_with('#');
        // The class before this one may have made room already.
        let begin = self.source.range(self.file).start + code.len();
        let has_room = self.edits.iter().any(|(span, text)| span.lo as usize == begin && text.trim().is_empty());
        let mut text = match start == place.lo {
            true if code.is_empty() || is_described || has_room => String::new(),
            true => "\n".repeat(SPACE.saturating_sub(above.len() - code.len())),
            // Something else comes first in this line.
            false => "\n".repeat(SPACE),
        };
        let first = text.len() + 1;
        text += &format!("class {}(NamedTuple):\n{INDENT}", self.source.snippet(tuple.class));
        text += &lines.join(&format!("\n{INDENT}"));
        let rest = self.after(place.hi);
        if let Some(next) = rest.trim_start_matches(' ').strip_prefix(';') {
            let next = next.trim_start_matches(' ');
            place.hi += (rest.len() - next.len()) as u32;
            if !next.starts_with('\n') {
                text += &"\n".repeat(SPACE);
            }
        }
        let below = self.after(end);
        let empty = below.len() - below.trim_start_matches('\n').len();
        if empty < below.len() && empty < SPACE {
            self.edits.push((Span::new(end, end), "\n".repeat(SPACE - empty)));
        }
        self.put(tuple, place, text, first);
    }

    /// Replaces a call like `class Move(namedtuple("Move", "i j")):`. The class can have methods.
    fn with_body(&mut self, tuple: &FoundTuple, body: &Body, lines: &[String]) {
        self.edits.push((tuple.of.call, "NamedTuple".into()));
        let end = self.end_of_line(tuple.of.call.hi);
        if body.first.lo < end {
            return self.with_short_body(tuple, body, lines);
        }
        let indent = self.after(self.start_of_line(body.first.lo));
        let indent = &indent[..indent.len() - indent.trim_start_matches([' ', '\t']).len()];
        let mut gone = vec![];
        for idle in &body.idle {
            let line = Span::new(self.start_of_line(idle.lo) - 1, self.end_of_line(idle.hi));
            if self.source.snippet(line).trim() == self.source.snippet(*idle).trim() {
                gone.push(line);
            }
        }
        let place = body.doc.map_or(end, |doc| self.end_of_line(doc.hi));
        // One empty line after the docstring, and one before the methods.
        let mut text = if body.doc.is_some() { "\n".to_string() } else { String::new() };
        let first = text.len() + 1;
        lines.iter().for_each(|line| text += &format!("\n{indent}{line}"));
        let mut next = place;
        while let Some(line) = gone.iter().find(|line| line.lo == next) {
            next = line.hi;
        }
        if body.has_more && self.after(next).lines().nth(1).is_some_and(|line| !line.trim().is_empty()) {
            text.push('\n');
        }
        self.edits.extend(gone.into_iter().map(|line| (line, String::new())));
        self.put(tuple, Span::new(place, place), text, first);
    }

    /// Replaces a call like `class Move(namedtuple("Move", "i j")): pass`.
    fn with_short_body(&mut self, tuple: &FoundTuple, body: &Body, lines: &[String]) {
        let mut text: String = lines.iter().map(|line| format!("\n{INDENT}{line}")).collect();
        let start = self.before(body.first.lo).trim_end_matches(' ').len() as u32;
        let start = self.source.range(self.file).start as u32 + start;
        let (mut place, mut first) = (Span::new(start, body.first.lo), 1);
        if let Some(doc) = body.doc {
            self.edits.push((place, format!("\n{INDENT}")));
            (place, first) = (doc.after(), 2);
            text.insert(0, '\n');
        } else if body.has_more {
            text += &format!("\n\n{INDENT}");
        }
        if let (Some(idle), false) = (body.idle.last(), body.has_more) {
            place.hi = idle.hi;
        }
        self.put(tuple, place, text, first);
    }

    /// Adds the imports, once all classes are written.
    fn end(&mut self) {
        let start = self.source.range(self.file).start;
        let header = std::mem::replace(&mut self.header, Header::new(self.source, self.file));
        let at = |at: usize| (start + at) as u32;
        let imports = header.edits().into_iter().map(|(place, text)| (Span::new(at(place), at(place)), text));
        let imports: Vec<(Span, String)> = imports.collect();
        if let Some(idle) = idle_import(self.source.text_of(self.file), self.calls) {
            let idle = Span::new(at(idle.start), at(idle.end));
            if imports.iter().all(|(span, _)| span.lo <= idle.lo || idle.hi <= span.lo) {
                self.edits.push((idle, String::new()));
            }
        }
        self.edits.extend(imports);
        self.edits.sort_by_key(|(span, _)| (span.lo, span.hi));
    }

    /// The line in the new text for a place in the old one, before the edit there.
    fn line_at(&self, place: Span) -> usize {
        let old = self.source.line_at(place.lo).0 as isize;
        let earlier = self.edits.iter().take_while(|(span, _)| (span.lo, span.hi) < (place.lo, place.hi));
        (old + earlier.map(|(span, text)| added_lines(self.source, *span, text)).sum::<isize>()) as usize
    }

    fn note(&self, part: &TypedPart) -> Note {
        let place = |span: Span| (self.source.path_of(span).to_string(), self.source.line_at(span.lo).0);
        let found = &part.found;
        let text = self.source.snippet(found.name);
        Note {
            path: self.source.path_of(found.name).to_string(),
            line: 0,
            what: found.what,
            name: text.to_string(),
            ty: found.ty.clone(),
            is_guess: found.is_guess,
            is_by_name: found.is_guess && found.because == Some(found.name),
            because: found.because.map(place),
            sides: found.sides.iter().map(|(ty, span)| (ty.clone(), place(*span))).collect(),
        }
    }

    fn notes(&self) -> impl Iterator<Item = Note> {
        self.placed.iter().map(|(place, more, note)| Note { line: self.line_at(*place) + more, ..note.clone() })
    }
}

/// Whether the class has several statements on its first line. These rare classes are left alone.
fn has_long_line(source: &Source, tuple: &FoundTuple) -> bool {
    let Some(body) = &tuple.of.body else { return false };
    let header = &source.padded()[tuple.of.call.lo as usize..];
    let line = header.lines().next().unwrap_or(header);
    body.first.lo < tuple.of.call.lo + line.len() as u32 && line.contains(';')
}

/// The number of lines that an edit adds.
pub(super) fn added_lines(source: &Source, span: Span, text: &str) -> isize {
    let count = |text: &str| text.matches('\n').count() as isize;
    count(text) - count(source.snippet(span))
}

/// The import of `namedtuple` in a file where only the replaced calls need it.
fn idle_import(text: &str, calls: usize) -> Option<Range<usize>> {
    const FROM: &str = "from collections import ";
    if text.matches(MAKER).count() != calls + 1 {
        return None;
    }
    let starts = std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1));
    let start = starts.into_iter().find(|&at| text[at..].starts_with(FROM))?;
    let line = text[start..].split_inclusive('\n').next()?;
    let names: Vec<&str> = line[FROM.len()..].trim_end().split(", ").collect();
    let place = names.iter().position(|&name| name == MAKER)?;
    if names.len() == 1 {
        return Some(start..start + line.len());
    }
    let at = start + FROM.len() + names[..place].iter().map(|name| name.len() + 2).sum::<usize>();
    Some(if place == 0 { at..at + MAKER.len() + 2 } else { at - 2..at + MAKER.len() })
}

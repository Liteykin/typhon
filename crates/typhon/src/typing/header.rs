//! The imports of a file, and those that new types need.

use std::collections::{BTreeMap, BTreeSet};
use typhon_base::Source;
use typhon_check::Found;

pub struct Header {
    text: String,
    /// The place of the first import, or of the first code if there is none.
    first: usize,
    /// The place after the last import, or the same as `first`.
    last: usize,
    /// Lines to insert before the first import.
    before: BTreeSet<String>,
    /// Imports that are only needed for types.
    guarded: BTreeSet<String>,
    /// The names for types, with what they stand for.
    names: Vec<(String, String)>,
}

/// An import that would get longer than this gets another line.
const LONGEST_LINE: usize = 88;
/// The generic types of `collections.abc` that can be the answer.
const ABSTRACT: [&str; 10] = [
    "AsyncGenerator",
    "AsyncIterator",
    "Awaitable",
    "Callable",
    "Collection",
    "Coroutine",
    "Generator",
    "Iterable",
    "Iterator",
    "Sequence",
];
const GUARD: &str = "if TYPE_CHECKING:\n";

impl Header {
    pub fn new(source: &Source, file: usize) -> Header {
        let text = source.text_of(file).to_string();
        let (mut at, mut remarks, mut first, mut last) = (0, 0, None, None);
        // What ends the text or the import that continues in the next line.
        let mut open: Option<&str> = None;
        for line in text.split_inclusive('\n') {
            let code = line.trim_end();
            let start = at;
            at += line.len();
            let place = if open == Some(")") { &mut last } else { &mut None };
            if let Some(end) = open {
                if code.contains(end) {
                    open = None;
                    match place {
                        Some(last) => *last = at,
                        None => remarks = at,
                    }
                }
                continue;
            }
            let quotes = ["\"\"\"", "'''"].into_iter().find(|quotes| code.starts_with(quotes));
            if code.starts_with("import ") || code.starts_with("from ") {
                if !code.starts_with("from __future__") {
                    first = first.or(Some(start));
                }
                last = Some(at);
                if code.contains('(') && !code.contains(')') {
                    open = Some(")");
                }
            } else if let (Some(quotes), None) = (quotes, last) {
                match code[quotes.len()..].contains(quotes) {
                    true => remarks = at,
                    false => open = Some(quotes),
                }
            } else if code.starts_with('#') && last.is_none() {
                remarks = at;
            } else if !code.is_empty() {
                break;
            }
        }
        // An empty line belongs between a docstring and the first import.
        let start = remarks + (remarks > 0 && text[remarks..].starts_with('\n')) as usize;
        let last = last.unwrap_or(start);
        let names = Header::names_for_types(&text);
        Header { first: first.unwrap_or(last), last, text, before: BTreeSet::new(), guarded: BTreeSet::new(), names }
    }

    /// Whether the file already has a name from one of these modules.
    fn has(&self, modules: &[&str], name: &str) -> bool {
        let mut lines = self.text.split('\n').map(str::trim);
        while let Some(line) = lines.next() {
            let Some((from, names)) = line.strip_prefix("from ").and_then(|line| line.split_once(" import ")) else {
                continue;
            };
            let mut names = names.split('#').next().unwrap_or_default().to_string();
            while names.contains('(') && !names.contains(')') || names.ends_with('\\') {
                let Some(more) = lines.next() else { break };
                names = names.trim_end_matches('\\').to_string() + more.split('#').next().unwrap_or(more);
            }
            if modules.contains(&from.trim()) && names.split([',', '(', ')']).any(|part| part.trim() == name) {
                return true;
            }
        }
        false
    }

    /// Makes sure that the file has a name from a module.
    pub fn needs(&mut self, module: &str, name: &str) {
        if !self.has(&[module], name) {
            self.before.insert(format!("from {module} import {name}\n"));
        }
    }

    /// The names that this file has for types with several parts, and what they stand for. A name
    /// for a plain type such as `float` is left out, because the type doesn't say where that name
    /// fits.
    fn names_for_types(text: &str) -> Vec<(String, String)> {
        let mut all: Vec<(String, String)> = vec![];
        for line in text.lines().filter(|line| !line.starts_with([' ', '\t', '#'])) {
            let Some((name, ty)) = line.split_once(" = ") else { continue };
            let name = name.strip_prefix("type ").unwrap_or(name);
            let name = name.strip_suffix(": TypeAlias").unwrap_or(name);
            all.push((name.trim().to_string(), ty.split('#').next().unwrap_or_default().trim().to_string()));
        }
        let count = |one: &dyn Fn(&(String, String)) -> bool| all.iter().filter(|&other| one(other)).count();
        let is_clear = |(name, ty): &(String, String)| {
            count(&|other| other.0 == *name) == 1 && count(&|other| other.1 == *ty) == 1
        };
        let is_name = |name: &str| name.chars().all(|c| c == '_' || c.is_alphanumeric());
        // An empty list isn't the one of `Callable[[], int]`.
        let has_parts = |ty: &str| !ty.starts_with('[') && (ty.contains(" | ") || ty.ends_with(']'));
        all.iter().filter(|one| is_name(&one.0) && has_parts(&one.1) && is_clear(one)).cloned().collect()
    }

    /// How to write a type in this file.
    pub fn name(&mut self, source: &Source, found: &Found) -> String {
        // Examples can use the names of the file that they are in.
        let here = Some(source.file_of(found.name.lo)).filter(|&file| source.examples() != Some(file));
        let here = here.unwrap_or(Source::MAIN);
        let mut ty = found.ty.clone();
        for (name, whole) in &self.names {
            ty = replaced(&ty, whole, name);
        }
        for name in ABSTRACT {
            if has_generic(&ty, name) && !self.has(&["collections.abc", "typing"], name) {
                self.before.insert(format!("from collections.abc import {name}\n"));
            }
        }
        if found.classes.is_empty() && matches!(&*ty, "Self" | "Self | None") && !self.has(&["typing"], "Self") {
            self.before.insert("from typing import Self\n".into());
        }
        if ty.starts_with("ClassVar[") && !self.has(&["typing"], "ClassVar") {
            self.before.insert("from typing import ClassVar\n".into());
        }
        if replaced(&ty, "Any", "") != ty {
            self.needs("typing", "Any");
        }
        for (class, file) in &found.classes {
            if *file == Source::IO {
                let name = if class.starts_with("Text") || class == "StringIO" { "TextIO" } else { "BinaryIO" };
                ty = replaced(&ty, class, name);
                if !self.has(&["typing"], name) {
                    self.before.insert(format!("from typing import {name}\n"));
                }
                continue;
            }
            if *file == Source::PRELUDE && class == "traceback" {
                ty = replaced(&ty, class, "TracebackType");
                self.needs("types", "TracebackType");
                continue;
            }
            // One of the file's own names may have replaced the class.
            let is_known = *file == Source::PRELUDE || Source::is_everywhere(*file) || class.starts_with('_');
            if *file == here || is_known || replaced(&ty, class, "") == ty {
                continue;
            }
            let module = match *file {
                Source::MAIN => source.main_module(),
                file => &source.files()[file].module,
            };
            // `from .shapes import Shape` can be the same.
            let short = module.rsplit('.').next().unwrap_or(module);
            let resolves = |dots| source.files()[here].resolve(dots, short).as_deref() == Some(module);
            let near = (1..4).find(|&dots| resolves(dots)).map(|dots| ".".repeat(dots) + short);
            if self.has(&[module, near.as_deref().unwrap_or(module)], class) {
                continue;
            }
            if self.text.lines().any(|line| line.trim_end() == format!("import {module}")) {
                ty = replaced(&ty, class, &format!("{module}.{class}"));
                continue;
            }
            if Source::is_library(*file) {
                self.before.insert(format!("from {module} import {class}\n"));
                continue;
            }
            // Python never runs these imports, so they can't change what the program does.
            self.guarded.insert(format!("    from {module} import {class}\n"));
        }
        ty
    }

    /// The additions to import lines that the file already has, by their place, and the lines that
    /// are new.
    fn imports_there(&self) -> (BTreeMap<usize, String>, BTreeSet<String>) {
        let mut there: BTreeMap<usize, String> = BTreeMap::new();
        let mut new = BTreeSet::new();
        let mut longer: BTreeMap<usize, usize> = BTreeMap::new();
        for line in &self.before {
            let (from, name) = line.trim_end().split_once(" import ").expect("written by this");
            let from = format!("{from} import ");
            let starts = std::iter::once(0).chain(self.text[..self.last].match_indices('\n').map(|(at, _)| at + 1));
            let place = starts.filter(|&at| self.text[at..].starts_with(&from)).find_map(|start| {
                let names = self.text[start + from.len()..].lines().next()?;
                let is_plain = names.split(", ").all(|name| name.chars().all(|c| c == '_' || c.is_alphanumeric()));
                let more = longer.entry(start).or_default();
                let is_short = from.len() + names.len() + *more + name.len() + 2 <= LONGEST_LINE;
                (is_plain && is_short).then(|| *more += name.len() + 2)?;
                let is_sorted = names.split(", ").is_sorted();
                let mut at = start + from.len();
                for other in names.split(", ") {
                    if is_sorted && *name < *other {
                        return Some((at, format!("{name}, ")));
                    }
                    at += other.len() + 2;
                }
                Some((at - 2, format!(", {name}")))
            });
            match place {
                Some((at, text)) => there.entry(at).or_default().push_str(&text),
                None => _ = new.insert(line.clone()),
            }
        }
        (there, new)
    }

    /// Everything that the types need, as lines of their own.
    pub fn lines(self) -> String {
        let guarded = String::from_iter(self.guarded);
        let guard = if guarded.is_empty() { "" } else { "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n" };
        String::from_iter(self.before) + guard + &guarded
    }

    /// The text to insert, and where.
    pub fn edits(mut self) -> Vec<(usize, String)> {
        let mut edits = vec![];
        // The empty lines that are missing before the code after this place. Functions and classes
        // get two of them.
        let space = |at: usize| {
            let code = self.text[at..].trim_start_matches('\n');
            let wanted = 1 + ["def ", "class ", "@"].iter().any(|word| code.starts_with(word)) as usize;
            "\n".repeat(wanted.saturating_sub(self.text.len() - at - code.len()))
        };
        let mut after = String::new();
        if !self.guarded.is_empty() {
            let lines = String::from_iter(std::mem::take(&mut self.guarded));
            match self.text.find(&format!("\n{GUARD}")) {
                Some(at) => edits.push((at + 1 + GUARD.len(), lines)),
                None => {
                    self.before.insert("from typing import TYPE_CHECKING\n".into());
                    after = format!("\n{GUARD}{lines}{}", space(self.last));
                }
            }
        }
        let (there, new) = self.imports_there();
        edits.extend(there);
        let mut before = String::from_iter(merged(new));
        if self.first == self.last {
            if !before.is_empty() && after.is_empty() {
                before += &space(self.first);
            }
            let is_after_text = self.first > 0 && !self.text[..self.first].ends_with("\n\n");
            if !before.is_empty() && is_after_text {
                before.insert(0, '\n');
            }
            before += &after;
        } else {
            edits.push((self.last, after));
        }
        edits.push((self.first, before));
        edits.retain(|(_, text)| !text.is_empty());
        edits
    }
}

/// Joins imports from the same module into one line.
fn merged(lines: BTreeSet<String>) -> Vec<String> {
    let mut all: Vec<String> = vec![];
    for line in lines {
        let (from, name) = line.trim_end().split_once(" import ").expect("written above");
        match all.last_mut().filter(|last| last.starts_with(&format!("{from} "))) {
            Some(last) => last.insert_str(last.len() - 1, &format!(", {name}")),
            None => all.push(line),
        }
    }
    all
}

/// Whether a type has `name[...]` in it.
fn has_generic(ty: &str, name: &str) -> bool {
    let is_part = |c: char| c == '_' || c.is_alphanumeric();
    ty.split_inclusive('[')
        .filter_map(|part| part.strip_suffix('['))
        .any(|part| part.strip_suffix(name).is_some_and(|before| !before.ends_with(is_part)))
}

/// Replaces whole words only.
fn replaced(text: &str, word: &str, with: &str) -> String {
    let is_part = |c: char| c == '_' || c == '.' || c.is_alphanumeric();
    let (mut out, mut rest) = (String::new(), text);
    while let Some(at) = rest.find(word) {
        let (before, after) = (&rest[..at], &rest[at + word.len()..]);
        let is_whole = !before.ends_with(is_part) && !after.starts_with(is_part);
        out = out + before + if is_whole { with } else { word };
        rest = after;
    }
    out + rest
}

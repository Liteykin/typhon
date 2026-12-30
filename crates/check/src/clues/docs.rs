//! What docstrings and type comments say. Somebody wrote it down, but nothing keeps it true, so
//! the code itself comes first.

use super::functions::slot_for;
use super::{Clues, Evidence, Slot};
use crate::{Ty, Types};
use std::collections::BTreeMap;
use typhon_base::{Source, Span};
use typhon_syntax::{ClassKind, Function, Tree};

impl Clues {
    /// Reads the text at the start of every function that has something without a type.
    pub(super) fn read_docs(&mut self, source: &Source, tree: &Tree) {
        let mut docs: BTreeMap<Slot, Evidence> = BTreeMap::new();
        for function in &tree.functions[tree.prelude.functions as usize..] {
            let mut note = |name: &str, ty: &str, at: Span| {
                let params = tree.params(function).iter().filter(|param| param.ty.is_none());
                let mut names = params.map(|param| param.name).filter(|&param| tree.name(param) == name);
                let name = if name.is_empty() { Some(function.name) } else { names.next() };
                if let (Some(name), Some(ty)) = (name, read(&mut self.types, ty)) {
                    docs.entry(slot_for(source, tree, name)).or_default().add(ty, at);
                }
            };
            read_comment(source, tree, function, &mut note);
            read_docstring(source, function, &mut note);
        }
        docs.retain(|slot, said| {
            let used = self.hints.get(slot).map_or(Some(Ty::Unknown), |hints| hints.all(&mut self.types));
            let said = said.all(&mut self.types);
            used.zip(said).is_some_and(|(used, said)| self.types.blend(used, said).is_some())
        });
        self.docs = Some(docs);
    }
}

/// What follows the `:` of a function, and where that is.
fn start_of_body<'a>(source: &'a Source, function: &Function) -> Option<(&'a str, usize)> {
    let text = source.padded();
    let header = function.header.hi as usize;
    // A result that is already there comes first.
    let start = header + text[header..].split('\n').next()?.find(':')? + 1;
    Some((&text[start..], start))
}

/// `# type: (int, str) -> bool`, on the line of the `def` or on the next one.
fn read_comment(source: &Source, tree: &Tree, function: &Function, note: &mut impl FnMut(&str, &str, Span)) {
    let Some((body, start)) = start_of_body(source, function) else { return };
    let mark = "# type: (";
    let lines = body.split_inclusive('\n').take(2);
    let Some(at) =
        lines.map(str::len).sum::<usize>().min(body.len()).checked_sub(1).and_then(|end| body[..end].find(mark))
    else {
        return;
    };
    if !body[..at].trim().is_empty() {
        return;
    }
    let line = body[at + mark.len()..].split('\n').next().unwrap_or_default();
    let Some((params, result)) = line.split_once(") ->") else { return };
    let span = Span::new((start + at) as u32, (start + at + mark.len()) as u32);
    let types = split(params);
    // `self` can be left out.
    let names = tree.params(function).iter().map(|param| tree.name(param.name)).collect::<Vec<_>>();
    for (name, ty) in names.iter().rev().zip(types.iter().rev()) {
        note(name, ty, span);
    }
    note("", result, span);
}

/// The styles of Sphinx, Google and NumPy.
fn read_docstring(source: &Source, function: &Function, note: &mut impl FnMut(&str, &str, Span)) {
    let Some((body, start)) = start_of_body(source, function) else { return };
    let from = body.find(|c: char| !c.is_whitespace()).unwrap_or(0);
    let from = from + body[from..].starts_with(['r', 'R']) as usize;
    let Some(quote) = ["\"\"\"", "'''"].into_iter().find(|quote| body[from..].starts_with(quote)) else { return };
    let from = from + quote.len();
    let Some(size) = body[from..].find(quote) else { return };
    let (mut at, mut before) = (start + from, "");
    for line in body[from..from + size].split_inclusive('\n') {
        let text = line.trim();
        let lo = at + line.len() - line.trim_start().len();
        let span = Span::new(lo as u32, (lo + text.len()) as u32);
        at += line.len();
        let after = std::mem::replace(&mut before, text);
        if let Some(field) = text.strip_prefix(':') {
            // `:param int size: ...`, `:type size: int`, `:rtype: int`
            let Some((what, rest)) = field.split_once(':') else { continue };
            match what.split_once(' ') {
                Some(("param", what)) if let Some((ty, name)) = what.rsplit_once(' ') => note(name, ty, span),
                Some(("type", name)) => note(name.trim(), rest, span),
                None if what == "rtype" => note("", rest, span),
                _ => {}
            }
        } else if let Some((name, ty)) = text.split_once(" : ") {
            // `size : int`
            note(name, ty, span);
        } else if let Some((name, rest)) = text.split_once(" (")
            && let Some((ty, _)) = rest.split_once("):")
        {
            // `size (int): ...`
            note(name, ty, span);
        } else if after == "Returns:" {
            // `int: ...`
            note("", text.split(": ").next().unwrap_or_default(), span);
        } else if text.starts_with("---") && after == "Returns" {
            before = "Returns:";
        }
    }
}

/// Splits at the commas that aren't inside of brackets.
fn split(text: &str) -> Vec<&str> {
    let mut open = 0;
    let parts = text.split(|c: char| {
        open += matches!(c, '[' | '(') as i32 - matches!(c, ']' | ')') as i32;
        c == ',' && open == 0
    });
    parts.map(str::trim).filter(|part| !part.is_empty()).collect()
}

/// The type that a text names, if that leaves nothing open.
fn read(types: &mut Types, text: &str) -> Option<Ty> {
    let text = text.trim().trim_end_matches('.').trim_matches('`');
    let text = text.strip_suffix(", optional").or(text.strip_suffix(",optional")).unwrap_or(text);
    let sure = text.strip_suffix(" or None").or(text.strip_suffix("| None")).or(text.strip_prefix("None or "));
    let inside = |name: &str| text.strip_prefix(name)?.strip_prefix('[')?.strip_suffix(']');
    if let Some(sure) = sure.or(inside("Optional")) {
        let sure = read(types, sure)?;
        return Some(types.maybe(sure));
    }
    if let Some(item) = inside("list").or(inside("List")).or(text.strip_prefix("list of ")) {
        let item = read(types, item)?;
        return Some(types.list_of(item));
    }
    if let Some(item) = inside("set").or(inside("Set")).or(text.strip_prefix("set of ")) {
        let item = read(types, item)?;
        return Some(types.set_of(item));
    }
    if let Some(inside) = inside("dict").or(inside("Dict")) {
        let &[key, value] = &split(inside)[..] else { return None };
        let (key, value) = (read(types, key)?, read(types, value)?);
        return Some(types.dict_of(key, value));
    }
    if let Some(inside) = inside("tuple").or(inside("Tuple")) {
        if let &[item, "..."] = &split(inside)[..] {
            let item = read(types, item)?;
            return Some(types.row_of(item));
        }
        let parts: Option<Vec<Ty>> = split(inside).into_iter().map(|part| read(types, part)).collect();
        return Some(types.tuple_of(parts?));
    }
    Some(match text {
        "int" | "integer" => Ty::Int,
        "str" | "string" => Ty::Str,
        "float" => Ty::Float,
        "bool" | "boolean" => Ty::Bool,
        _ => {
            let is_it = |class: &crate::types::Class| class.kind == ClassKind::Written && class.text == text;
            let mut all = types.classes.iter().enumerate().filter(|(_, class)| is_it(class));
            // Two files can have classes with the same name.
            let (Some((class, _)), None) = (all.next(), all.next()) else { return None };
            Ty::Class(class as u16)
        }
    })
}

//! What is known about texts before a program is parsed: the value of a string that is written
//! out, of several of them together, or of a variable that is set only once, to one of those.
//!
//! This only looks at the tokens, so it can miss something, but never takes a text for known that
//! isn't.

use crate::examples::{header_end, next_line};
use crate::lexer::Lexer;
use crate::token::{Kind, Token};
use std::ops::Range;
use typhon_base::{Source, Span};

/// How many variables with other variables in them are looked up for one text.
pub const DEEPEST: u32 = 8;

/// Code in a text, with the place of each of its bytes.
#[derive(Clone, Default)]
pub struct Code {
    pub text: String,
    pub places: Vec<u32>,
    /// The name and the mode that `compile` got, if it made this.
    pub compiled: Option<(String, String)>,
}

/// What an argument is.
pub enum Found {
    Code(Code),
    /// A whole number, which can be a part of a text.
    Number(String),
    /// A text that only the running program knows, because of this part.
    Open(Span),
    /// Maybe a function. The checker knows more.
    Other,
}

/// A function, by its tokens.
pub struct Scope {
    pub params: Range<usize>,
    pub body: Range<usize>,
}

/// Something that gives a name a value.
pub struct Binding {
    pub name: usize,
    /// Its value, if that is all that the statement does.
    pub value: Option<Range<usize>>,
}

/// What a file calls a module and some of its functions.
pub struct Names<'a> {
    /// The real names of the functions.
    all: Vec<&'static str>,
    modules: Vec<&'a str>,
    functions: Vec<(&'a str, usize)>,
}

impl Names<'_> {
    /// Adds those of another file.
    pub fn add(&mut self, other: Self) {
        self.modules.extend(other.modules);
        self.functions.extend(other.functions);
    }
}

/// The tokens of a file.
pub struct Reader<'a> {
    lexer: Lexer<'a>,
    pub words: Vec<Token>,
    scopes: Vec<Scope>,
}

impl<'a> Reader<'a> {
    /// Reads the tokens of a file. If that doesn't work, the parser says what is wrong with it.
    pub fn new(source: &'a Source, file: usize) -> Option<Self> {
        let words = crate::words(source, file)?;
        Some(Reader { lexer: Lexer::new(source, file), scopes: scopes(&words), words })
    }

    pub fn text(&self, at: usize) -> &'a str {
        self.lexer.text(self.words[at])
    }

    pub fn kind(&self, at: usize) -> Option<Kind> {
        self.words.get(at).map(|word| word.kind)
    }

    pub fn span(&self, words: &Range<usize>) -> Span {
        Span::new(self.words[words.start].lo, self.words[words.end - 1].hi)
    }

    /// What a module and some of its functions are called here.
    pub fn names(&self, module: &str, all: &[&'static str]) -> Names<'a> {
        let words = &self.words;
        let which = |name: usize| all.iter().position(|&function| function == self.text(name));
        // The names of the module and of its functions.
        let (mut modules, mut functions) = (vec![], vec![]);
        for at in 0..words.len() {
            let known_as = |name: usize| if self.kind(name + 1) == Some(Kind::As) { name + 2 } else { name };
            let starts = |at: usize| at == 0 || starts_statement(words, at);
            match words[at].kind {
                Kind::Import if starts(at) => {
                    let names = (at + 1..next_line(words, at)).filter(|&name| self.text(name) == module);
                    let names = names.filter(|&name| matches!(words[name - 1].kind, Kind::Import | Kind::Comma));
                    modules.extend(names.map(|name| self.text(known_as(name))));
                }
                Kind::From if starts(at) && self.kind(at + 2) == Some(Kind::Import) && self.text(at + 1) == module => {
                    for name in at + 3..next_line(words, at) {
                        if words[name - 1].kind != Kind::As
                            && let Some(which) = which(name)
                        {
                            functions.push((self.text(known_as(name)), which));
                        }
                    }
                }
                _ => {}
            }
        }
        Names { all: all.to_vec(), modules, functions }
    }

    /// Where functions with these names are called, and which of them each time.
    pub fn calls(&self, names: &Names) -> Vec<(usize, usize)> {
        let words = &self.words;
        let is_call = |at: usize| self.kind(at + 1) == Some(Kind::OpenParen);
        let mut found = vec![];
        for at in (0..words.len()).filter(|&at| words[at].kind == Kind::Name) {
            if at > 0 && matches!(words[at - 1].kind, Kind::Dot | Kind::Def) {
                continue;
            }
            if let Some(function) = names.functions.iter().find(|function| function.0 == self.text(at))
                && is_call(at)
            {
                found.push((at, function.1));
            } else if self.kind(at + 1) == Some(Kind::Dot)
                && is_call(at + 2)
                && names.modules.contains(&self.text(at))
                && let Some(which) = names.all.iter().position(|&function| function == self.text(at + 2))
            {
                found.push((at, which));
            }
        }
        found
    }

    /// Where the `(` of a call is that starts here.
    pub fn open(&self, call: usize) -> usize {
        call + if self.kind(call + 1) == Some(Kind::Dot) { 3 } else { 1 }
    }

    /// The tokens of each argument in these parentheses.
    pub fn arguments(&self, open: usize) -> Vec<Range<usize>> {
        let (mut all, mut depth, mut start) = (vec![], 0, open + 1);
        // How deep the `lambda` is whose parameters are read.
        let mut lambda = None;
        for (at, word) in self.words.iter().enumerate().skip(open) {
            let kind = word.kind;
            depth -= is_closing(kind) as i32;
            if depth == 0 && at > open || depth == 1 && kind == Kind::Comma && lambda.is_none() {
                all.extend(Some(start..at).filter(|words| !words.is_empty()));
                start = at + 1;
                if depth == 0 {
                    break;
                }
            }
            match kind {
                Kind::Lambda if depth == 1 => lambda = Some(depth),
                Kind::Colon if lambda == Some(depth) => lambda = None,
                _ => {}
            }
            depth += is_opening(kind) as i32;
        }
        all
    }

    /// What some tokens stand for, if that is known.
    pub fn constant(&self, words: Range<usize>, left: u32) -> Found {
        if words.is_empty() || left == 0 {
            return Found::Other;
        }
        let first = self.words[words.start].kind;
        if first == Kind::OpenParen && closing(&self.words, words.start) == words.end - 1 {
            return self.constant(words.start + 1..words.end - 1, left);
        }
        let parts = self.split(words.clone(), Kind::Plus);
        if parts.len() > 1 {
            let (mut whole, mut open, mut is_text) = (Code::default(), None, false);
            for part in parts {
                let span = self.span(&part);
                match self.constant(part, left) {
                    Found::Code(code) => {
                        is_text = true;
                        whole.add(code);
                    }
                    Found::Open(span) => return Found::Open(span),
                    _ => _ = open.get_or_insert(span),
                }
            }
            return match open {
                Some(span) if is_text => Found::Open(span),
                Some(_) => Found::Other,
                None => Found::Code(whole),
            };
        }
        match first {
            Kind::Name if words.len() == 1 => self.variable(words.start, left - 1),
            Kind::Int if words.len() == 1 => match self.lexer.int_value(self.words[words.start]) {
                Some(value) => Found::Number(value.to_string()),
                None => Found::Other,
            },
            Kind::Str | Kind::Format => self.strings(words, left),
            Kind::Name
                if self.compiled(words.start).is_some() && closing(&self.words, words.start + 1) == words.end - 1 =>
            {
                let text = self.arguments(words.start + 1).swap_remove(0);
                match self.constant(text, left - 1) {
                    Found::Code(code) => Found::Code(Code { compiled: self.compiled(words.start), ..code }),
                    _ => Found::Other,
                }
            }
            _ => Found::Other,
        }
    }

    /// The name and the mode of a call `compile(text, "name", "eval")` that starts here.
    pub fn compiled(&self, call: usize) -> Option<(String, String)> {
        let is_call = self.kind(call + 1) == Some(Kind::OpenParen) && self.text(call) == "compile";
        let all = if is_call { self.arguments(call + 1) } else { return None };
        let [_, name, mode] = &all[..] else { return None };
        let text = |words: &Range<usize>| code(self.constant(words.clone(), DEEPEST)).map(|code| code.text);
        Some((text(name)?, text(mode)?))
    }

    /// The parts of some tokens between tokens of a kind that isn't inside of brackets.
    fn split(&self, words: Range<usize>, by: Kind) -> Vec<Range<usize>> {
        let (mut parts, mut depth, mut start) = (vec![], 0, words.start);
        for at in words.clone() {
            let kind = self.words[at].kind;
            depth += is_opening(kind) as i32 - is_closing(kind) as i32;
            if depth == 0 && kind == by {
                parts.push(std::mem::replace(&mut start, at + 1)..at);
            }
        }
        parts.push(start..words.end);
        parts.retain(|part| !part.is_empty());
        parts
    }

    /// Strings side by side, some of them with values in them.
    fn strings(&self, words: Range<usize>, left: u32) -> Found {
        let mut whole = Code::default();
        let mut at = words.start;
        while at < words.end {
            let word = self.words[at];
            match word.kind {
                Kind::Str => {
                    let Ok(value) = self.lexer.text_value(word) else { return Found::Other };
                    let raw = self.lexer.text(word);
                    let start = raw.find(['"', '\'']).unwrap_or(0);
                    let is_raw = raw[..start].contains(['r', 'R']);
                    let quote = &raw[start..=start];
                    let size = if raw.len() >= start + 6 && raw[start..].starts_with(&quote.repeat(3)) { 3 } else { 1 };
                    let body = &raw[start + size..raw.len() - size];
                    whole.add(Code::of(&value, body, word.lo + (start + size) as u32, is_raw));
                }
                Kind::Format => {
                    let is_raw = self.lexer.text(word).contains(['r', 'R']);
                    let end = closing(&self.words, at);
                    while at + 1 < end {
                        at += 1;
                        let word = self.words[at];
                        if word.kind == Kind::Piece {
                            let Ok(value) = self.lexer.piece_value(word) else { return Found::Other };
                            whole.add(Code::of(&value, self.lexer.text(word), word.lo, is_raw));
                            continue;
                        }
                        let close = closing(&self.words, at);
                        let value = at + 1..close;
                        let known = if value.len() == 1 { self.constant(value.clone(), left) } else { Found::Other };
                        let text = match known {
                            Found::Code(code) => code.text,
                            Found::Number(text) => text,
                            _ => return Found::Open(self.span(&value)),
                        };
                        let places = vec![self.words[value.start].lo; text.len()];
                        whole.add(Code { text, places, compiled: None });
                        at = close;
                    }
                    at = end;
                }
                // `"..." % x` and `"...".format(x)`
                _ => return Found::Open(self.span(&words)),
            }
            at += 1;
        }
        Found::Code(whole)
    }

    /// The value of a variable, if it is set only once and that is known.
    fn variable(&self, at: usize, left: u32) -> Found {
        let name = self.text(at);
        let is_said = |word: usize| matches!(self.words[word].kind, Kind::Global | Kind::Nonlocal);
        let said = (0..self.words.len()).filter(|&word| is_said(word));
        let is_shared = said.flat_map(|word| word..next_line(&self.words, word)).any(|word| self.text(word) == name);
        let around = self.scopes.iter().rev().filter(|scope| scope.body.contains(&at));
        let mut all = around.map(|scope| (scope.params.clone(), scope.body.clone())).collect::<Vec<_>>();
        all.push((0..0, 0..self.words.len()));
        for (params, body) in all {
            if params.clone().any(|word| self.text(word) == name) {
                return Found::Other;
            }
            let mut found = bindings(&self.words, body);
            found.retain(|binding| self.text(binding.name) == name);
            match &found[..] {
                [] => continue,
                [Binding { value: Some(value), .. }] if !is_shared => return self.constant(value.clone(), left),
                several => {
                    let is_text = |binding: &Binding| match binding.value.clone() {
                        Some(value) => !matches!(self.constant(value, left), Found::Other | Found::Number(_)),
                        None => false,
                    };
                    let word = self.words[at];
                    let is_open = several.iter().any(is_text);
                    return if is_open { Found::Open(Span::new(word.lo, word.hi)) } else { Found::Other };
                }
            }
        }
        Found::Other
    }
}

impl Code {
    /// The value of a string whose text between the quotes is `raw`, which starts at `start`.
    fn of(value: &str, raw: &str, start: u32, is_raw: bool) -> Code {
        let bytes = raw.as_bytes();
        let (mut places, mut at) = (Vec::with_capacity(value.len()), 0);
        for letter in value.chars() {
            // A `\` at the end of a line takes the end away.
            while !is_raw && bytes[at..].starts_with(b"\\\n") {
                at += 2;
            }
            at += bytes[at..].starts_with(b"\r\n") as usize;
            places.extend(std::iter::repeat_n(start + at as u32, letter.len_utf8()));
            at += match bytes.get(at..at + 2) {
                Some(b"{{" | b"}}") if letter == '{' || letter == '}' => 2,
                Some([b'\\', kind]) if !is_raw => match kind {
                    b'x' => 4,
                    b'u' => 6,
                    b'U' => 10,
                    b'N' => raw[at..].find('}').map_or(2, |end| end + 1),
                    b'0'..=b'7' => 1 + bytes[at + 1..].iter().take(3).filter(|b| (b'0'..=b'7').contains(b)).count(),
                    b'\\' | b'\'' | b'"' | b'a' | b'b' | b'f' | b'n' | b'r' | b't' | b'v' => 2,
                    _ => 1,
                },
                _ => letter.len_utf8(),
            };
            at = at.min(bytes.len());
        }
        // The bytes of a letter that stands for itself follow each other.
        for at in 1..places.len() {
            let is_same = places[at] == places[at - 1] && !value.is_char_boundary(at);
            if is_same && !bytes[(places[at] - start) as usize..].starts_with(b"\\") {
                places[at] += 1;
            }
        }
        Code { text: value.to_string(), places, compiled: None }
    }

    fn add(&mut self, other: Code) {
        self.text += &other.text;
        self.places.extend(other.places);
    }
}

pub fn code(found: Found) -> Option<Code> {
    if let Found::Code(code) = found { Some(code) } else { None }
}

pub fn is_opening(kind: Kind) -> bool {
    matches!(kind, Kind::OpenParen | Kind::OpenBracket | Kind::OpenBrace | Kind::Format | Kind::Template)
}

pub fn is_closing(kind: Kind) -> bool {
    matches!(kind, Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace | Kind::FormatEnd)
}

/// The end of the brackets that open here.
pub fn closing(words: &[Token], open: usize) -> usize {
    let mut depth = 0;
    for (at, word) in words.iter().enumerate().skip(open) {
        depth += is_opening(word.kind) as i32 - is_closing(word.kind) as i32;
        if depth == 0 {
            return at;
        }
    }
    words.len()
}

pub fn starts_statement(words: &[Token], at: usize) -> bool {
    use Kind::{Colon, Dedent, Indent, Newline, Semicolon};
    at == 0 || matches!(words[at - 1].kind, Newline | Semicolon | Indent | Dedent | Colon)
}

/// Where the block ends that starts at `at`, right after its `:`.
pub fn end_of_block(words: &[Token], at: usize) -> usize {
    if words.get(at).is_none_or(|word| word.kind != Kind::Newline) {
        return next_line(words, at);
    }
    let mut level = 0;
    for (at, word) in words.iter().enumerate().skip(at) {
        level += (word.kind == Kind::Indent) as i32 - (word.kind == Kind::Dedent) as i32;
        if level == 0 && word.kind == Kind::Dedent {
            return at + 1;
        }
    }
    words.len()
}

/// All functions, the outer ones first.
pub fn scopes(words: &[Token]) -> Vec<Scope> {
    let starts = (0..words.len()).filter(|&at| words[at].kind == Kind::Def);
    let scope = |at: usize| {
        let body = header_end(words, at);
        Scope { params: at + 2..body, body: body..end_of_block(words, body) }
    };
    starts.map(scope).collect()
}

/// The bodies of all loops.
pub fn loops(words: &[Token]) -> Vec<Range<usize>> {
    let is_loop = |&at: &usize| matches!(words[at].kind, Kind::For | Kind::While) && starts_statement(words, at);
    let body = |at: usize| {
        let body = header_end(words, at);
        body..end_of_block(words, body)
    };
    (0..words.len()).filter(is_loop).map(body).collect()
}

/// Everything that gives a value to a variable of the function or the module with these tokens.
/// It can list a few names too many.
pub fn bindings(words: &[Token], within: Range<usize>) -> Vec<Binding> {
    let mut found = vec![];
    let mut add = |names: Vec<usize>, value: Option<Range<usize>>| {
        found.extend(names.into_iter().map(|name| Binding { name, value: value.clone() }));
    };
    let mut at = within.start;
    // Where the statement around this point starts, and how many brackets are open.
    let (mut start, mut depth) = (at, 0);
    while at < within.end {
        let kind = words[at].kind;
        // In `x: int = 1`, the type is still a part of the statement.
        let is_type = at == start + 2 && words[start].kind == Kind::Name && words[at - 1].kind == Kind::Colon;
        if depth == 0 && starts_statement(words, at) && !is_type {
            start = at;
        }
        let end = next_line(words, at).min(within.end);
        match kind {
            Kind::Def | Kind::Class if start == at => {
                add(vec![at + 1], None);
                at = end_of_block(words, header_end(words, at));
                continue;
            }
            Kind::Import if depth == 0 => {
                let is_first =
                    |&name: &usize| matches!(words[name - 1].kind, Kind::Import | Kind::Comma | Kind::OpenParen);
                let known_as = |name: usize| {
                    let end = (name..end).find(|&at| matches!(words[at].kind, Kind::Comma | Kind::CloseParen));
                    let end = end.unwrap_or(next_line(words, name));
                    if words.get(end - 2).is_some_and(|word| word.kind == Kind::As) { end - 1 } else { name }
                };
                let names = (at + 1..end).filter(|&name| words[name].kind == Kind::Name);
                add(names.filter(is_first).map(known_as).collect(), None);
                at = end;
                continue;
            }
            Kind::Walrus if at > 0 => add(vec![at - 1], None),
            // The defaults of its parameters look like assignments.
            Kind::Lambda => {
                at = header_end(words, at);
                continue;
            }
            Kind::For if start == at => {
                let to = (at..end).find(|&at| words[at].kind == Kind::In).unwrap_or(end);
                add(targets(words, at + 1..to), None);
            }
            Kind::As => {
                let is_end = |&at: &usize| matches!(words[at].kind, Kind::Comma | Kind::Colon | Kind::CloseParen);
                let to = (at..end).find(is_end).unwrap_or(end);
                add(targets(words, at + 1..to), None);
            }
            Kind::Del if start == at => add(targets(words, at + 1..end), None),
            // Nobody looks closer at the pattern of a `case`.
            Kind::Name if start == at && words[at].hi - words[at].lo == 4 => {
                let body = header_end(words, at);
                let next = words.get(at + 1).map(|word| word.kind);
                if body <= end && !matches!(next, Some(Kind::Colon | Kind::Assign)) {
                    add(targets(words, at + 1..body), None);
                }
            }
            Kind::Assign if depth == 0 => {
                let to = (at..end).find(|&at| words[at].kind == Kind::Semicolon).unwrap_or(end);
                // `a = b = value`, where the value can have arguments with names.
                let (mut value, mut inside) = (at + 1..to, 0);
                for (at, word) in words.iter().enumerate().take(to).skip(at) {
                    match word.kind {
                        Kind::Lambda => break,
                        Kind::Assign if inside == 0 => value.start = at + 1,
                        kind => inside += is_opening(kind) as i32 - is_closing(kind) as i32,
                    }
                }
                for part in (start..value.start).collect::<Vec<_>>().split(|&at| words[at].kind == Kind::Assign) {
                    let (Some(&first), Some(&to)) = (part.first(), part.last()) else { continue };
                    let is_name =
                        words[first].kind == Kind::Name && (first == to || words[first + 1].kind == Kind::Colon);
                    match is_name {
                        true => add(vec![first], Some(value.clone())),
                        false => add(targets(words, first..to + 1), None),
                    }
                }
                at = value.start;
                continue;
            }
            kind if depth == 0 && at == start + 1 && is_update(kind) => add(vec![start], None),
            _ => {}
        }
        depth += is_opening(kind) as i32 - is_closing(kind) as i32;
        at += 1;
    }
    found
}

pub fn is_update(kind: Kind) -> bool {
    use Kind::*;
    let signs = [PlusEq, MinusEq, StarEq, SlashEq, PercentEq, AmpEq, BarEq, CaretEq, AtEq];
    signs.contains(&kind) || matches!(kind, StarStarEq | SlashSlashEq | LessLessEq | GreaterGreaterEq)
}

/// The variables among some targets, and not those in `x[i]` and `x.y`.
fn targets(words: &[Token], within: Range<usize>) -> Vec<usize> {
    let (mut found, mut inside) = (vec![], 0);
    for at in within {
        let kind = words[at].kind;
        let is_index = matches!(kind, Kind::OpenBracket | Kind::OpenParen)
            && at > 0
            && matches!(words[at - 1].kind, Kind::Name | Kind::CloseBracket | Kind::CloseParen);
        if inside > 0 || is_index {
            inside += is_opening(kind) as i32 - is_closing(kind) as i32;
            continue;
        }
        let next = words.get(at + 1).map(|word| word.kind);
        let is_part = at > 0 && words[at - 1].kind == Kind::Dot;
        if kind == Kind::Name && !is_part && !matches!(next, Some(Kind::Dot | Kind::OpenBracket | Kind::OpenParen)) {
            found.push(at);
        }
    }
    found
}

//! `"%d of %s" % (a, b)` and `"{} of {}".format(a, b)`.
//!
//! If the format is written out, both are f-strings in other words, so the parser makes the
//! same out of them. The only difference is that all values are computed before the first of
//! them is written, except in `"%s of %r" % (a, b)`: Python makes an f-string out of that too.

use super::*;

/// The pieces of a format, and where to look for the next one in the source.
struct Pieces<'a> {
    all: Vec<ExprId>,
    text: String,
    literal: Span,
    source: &'a str,
    /// How much of the source belongs to earlier pieces.
    done: usize,
}

impl Pieces<'_> {
    /// The place of a part of the format in the source.
    fn place(&mut self, part: &str) -> Span {
        match self.source[self.done..].find(part) {
            Some(at) => {
                let lo = self.literal.lo + (self.done + at) as u32;
                self.done += at + part.len();
                Span::new(lo, lo + part.len() as u32)
            }
            // It has an escape in it.
            None => self.literal,
        }
    }
}

/// What the fields of a format get their values from.
#[derive(Clone, Copy)]
enum Given<'a> {
    Arguments(&'a [Arg]),
    Mapping(ExprId),
}

/// What `%` says about one value.
#[derive(Default)]
struct Place {
    name: Option<String>,
    flags: String,
    width: String,
    precision: Option<String>,
    kind: char,
}

fn wrong<T>(title: impl Into<String>, span: Span) -> Result<T> {
    Err(Box::new(Diagnostic::new("E0207", title, span, "")))
}

impl<'a> Parser<'a> {
    /// The text of an expression, if it is written out.
    fn written_out(&self, id: ExprId) -> Option<String> {
        let Expr::Str(text) = self.tree[id] else { return None };
        Some(self.tree.texts[text as usize].to_string())
    }

    fn add_at(&mut self, expr: Expr, span: Span) -> ExprId {
        let id = self.add(expr, span.lo);
        self.tree.expr_spans[id.index()] = span;
        id
    }

    fn text_at(&mut self, text: String, span: Span) -> ExprId {
        self.tree.texts.push(Cow::Owned(text));
        self.add_at(Expr::Str(self.tree.texts.len() as u32 - 1), span)
    }

    fn pieces_of(&self, literal: ExprId) -> Pieces<'a> {
        let literal = self.tree.span(literal);
        Pieces { all: vec![], text: String::new(), literal, source: self.lexer.snippet(literal), done: 0 }
    }

    /// Adds the text after the last value.
    fn end_text(&mut self, pieces: &mut Pieces) {
        if !pieces.text.is_empty() || pieces.all.is_empty() {
            let text = self.text_at(std::mem::take(&mut pieces.text), pieces.literal);
            pieces.all.push(text);
        }
    }

    /// Adds a value after the text before it.
    fn show(&mut self, pieces: &mut Pieces, span: Span, value: ExprId, how: Conversion, format: Option<ExprId>) {
        if !pieces.text.is_empty() {
            let text = self.text_at(std::mem::take(&mut pieces.text), pieces.literal);
            pieces.all.push(text);
        }
        pieces.all.push(self.add_at(Expr::Show { value, how, format }, span));
    }

    /// Everything together: the values, and then the pieces.
    fn fill(&mut self, values: &[ExprId], by: Filler, mut pieces: Pieces, lo: u32) -> ExprId {
        self.end_text(&mut pieces);
        let start = self.tree.items.len() as u32;
        self.tree.items.extend(values.iter().chain(&pieces.all));
        let items = List { start, len: (values.len() + pieces.all.len()) as u32 };
        self.add(Expr::Fill { items, values: values.len() as u32, by }, lo)
    }

    /// `left % right`, if the format on the left is written out.
    pub(super) fn percent(&mut self, left: ExprId, right: ExprId, lo: u32) -> Result<Option<ExprId>> {
        let Some(format) = self.written_out(left) else { return Ok(None) };
        let mut pieces = self.pieces_of(left);
        let count = places(&format).map(|place| place.takes()).sum();
        // The values are only known one by one if they are written out like that.
        let (mut values, is_whole) = match self.tree[right] {
            Expr::Tuple(list) => (self.tree.items[list.range()].to_vec(), false),
            _ => (vec![right], true),
        };
        let (mut is_named, mut only_texts) = (false, true);
        if values.iter().any(|&value| matches!(self.tree[value], Expr::Spread(_))) {
            return Ok(None);
        }
        if places(&format).any(|place| place.is_late()) {
            if !is_whole && count != values.len() {
                return wrong(wants(count, values.len()), self.tree.span(right));
            }
            self.has_any |= !Source::is_library(self.file);
            return Ok(None);
        }
        let mut used = 0;
        let mut rest = &format[..];
        while let Some(at) = rest.find('%') {
            pieces.text += &rest[..at];
            let (place, size) = read_place(&rest[at..]);
            let part = &rest[at..at + size];
            let span = pieces.place(part);
            rest = &rest[at + size..];
            if place.kind == '%' && size == 2 {
                pieces.text.push('%');
                continue;
            }
            let value = match &place.name {
                Some(name) => {
                    is_named = true;
                    match self.written_entry(right, name) {
                        Some(value) => value,
                        None => {
                            let index = self.text_at(name.clone(), span);
                            self.add_at(Expr::Item { object: right, index }, span)
                        }
                    }
                }
                None if is_whole => {
                    let (index, count) = (used as u16, count as u16);
                    self.add_at(Expr::Operand { of: right, index, count }, self.tree.span(right))
                }
                None if used < values.len() => values[used],
                None => return wrong(wants(count, values.len()), self.tree.span(right)),
            };
            used += 1;
            only_texts &= matches!(place.kind, 's' | 'r' | 'a');
            let Some((how, spec)) = place.spec() else {
                return wrong(format!("`{part}` isn't a valid format"), span);
            };
            let spec = (!spec.is_empty()).then(|| self.text_at(spec, span));
            self.show(&mut pieces, span, value, how, spec);
        }
        pieces.text += rest;
        if is_named && !is_whole {
            return wrong("a format with names wants a dictionary", self.tree.span(right));
        }
        if !is_named && used < values.len() {
            return wrong(wants(used, values.len()), self.tree.span(values[used]));
        }
        let entries = if is_named { self.written_entries(right) } else { None };
        if entries.is_some() || !is_whole {
            // Nothing needs all of them in one thing.
            self.tree.exprs[right.index()] = Expr::NoneValue;
        }
        if let Some(values) = entries {
            return Ok(Some(self.fill(&values, Filler::Arguments, pieces, lo)));
        }
        if only_texts && !is_whole {
            self.end_text(&mut pieces);
            let start = self.tree.items.len() as u32;
            self.tree.items.extend(&pieces.all);
            return Ok(Some(self.add(Expr::Join(List { start, len: pieces.all.len() as u32 }), lo)));
        }
        values.insert(0, left);
        Ok(Some(self.fill(&values, if is_whole { Filler::Whole } else { Filler::Parts }, pieces, lo)))
    }

    /// The value of a key in `{"key": value}`, so that each can have a type of its own.
    fn written_entry(&self, dict: ExprId, name: &str) -> Option<ExprId> {
        self.written_entries(dict)?;
        let Expr::Dict(items) = self.tree[dict] else { return None };
        let entries = self.tree.items[items.range()].chunks(2);
        entries.rev().find(|entry| self.written_out(entry[0]).as_deref() == Some(name)).map(|entry| entry[1])
    }

    /// All values of a dictionary that is written out, if its keys are texts.
    fn written_entries(&self, dict: ExprId) -> Option<Vec<ExprId>> {
        let Expr::Dict(items) = self.tree[dict] else { return None };
        let items = &self.tree.items[items.range()];
        let is_plain = |&id: &ExprId| matches!(self.tree[id], Expr::Str(_));
        items.iter().step_by(2).all(is_plain).then(|| items.iter().skip(1).step_by(2).copied().collect())
    }

    /// `object.format(...)`, if the format is written out. The arguments start with the object.
    pub(super) fn format_call(&mut self, args: List, lo: u32) -> Result<Option<ExprId>> {
        let args = self.tree.args[args.range()].to_vec();
        let (literal, args) = (args[0].value, &args[1..]);
        let is_open = args.iter().any(|arg| {
            matches!(self.tree[arg.value], Expr::Spread(_)) || arg.name.is_some_and(|name| name.sym == Sym::OTHERS)
        });
        let Some(format) = self.written_out(literal).filter(|_| !is_open) else {
            self.has_any |= !Source::is_library(self.file);
            return Ok(None);
        };
        let mut pieces = self.pieces_of(literal);
        self.fields(&format, Given::Arguments(args), &mut Some(0), &mut pieces)?;
        let values: Vec<ExprId> = args.iter().map(|arg| arg.value).collect();
        Ok(Some(self.fill(&values, Filler::Arguments, pieces, lo)))
    }

    /// `object.format_map(mapping)`, if the format is written out.
    pub(super) fn format_map(&mut self, args: List, lo: u32) -> Result<Option<ExprId>> {
        let args = self.tree.args[args.range()].to_vec();
        let ([literal, Arg { value: mapping, name: None }], Some(format)) =
            (&args[..], self.written_out(args[0].value))
        else {
            self.has_any |= !Source::is_library(self.file);
            return Ok(None);
        };
        let mut pieces = self.pieces_of(literal.value);
        self.fields(&format, Given::Mapping(*mapping), &mut Some(0), &mut pieces)?;
        Ok(Some(match self.written_entries(*mapping) {
            Some(values) => {
                // Nothing needs all of them in one thing.
                self.tree.exprs[mapping.index()] = Expr::NoneValue;
                self.fill(&values, Filler::Arguments, pieces, lo)
            }
            None => self.fill(&[*mapping], Filler::Arguments, pieces, lo),
        }))
    }

    /// The text of a format, and what is between its braces.
    fn fields(&mut self, format: &str, args: Given, next: &mut Option<usize>, pieces: &mut Pieces) -> Result<()> {
        let mut rest = format;
        while let Some(at) = rest.find(['{', '}']) {
            pieces.text += &rest[..at];
            let brace = &rest[at..at + 1];
            rest = &rest[at + 1..];
            if rest.starts_with(brace) {
                pieces.text += brace;
                rest = &rest[1..];
                continue;
            }
            let end = (brace == "{").then(|| end_of_field(rest)).flatten();
            let Some(end) = end else {
                return wrong(format!("this `{brace}` has no other half"), pieces.place(brace));
            };
            let field = &rest[..end];
            rest = &rest[end + 1..];
            let span = pieces.place(&format!("{{{field}}}"));
            let name_end = field.find(['!', ':']).unwrap_or(field.len());
            let value = self.field_value(&field[..name_end], args, next, span)?;
            let mut more = &field[name_end..];
            let mut how = Conversion::None;
            if let Some(after) = more.strip_prefix('!') {
                how = match after.as_bytes().first() {
                    Some(b'r') => Conversion::Repr,
                    Some(b's') => Conversion::Str,
                    Some(b'a') => Conversion::Ascii,
                    _ => return wrong("only `!r`, `!s` and `!a` can come after a `!` here", span),
                };
                more = &after[1..];
            }
            let spec = match more.strip_prefix(':') {
                Some("") | None if !more.is_empty() && more != ":" => {
                    return wrong(format!("`{more}` isn't valid here"), span);
                }
                Some("") | None => None,
                Some(spec) if spec.contains(['{', '}']) => {
                    let mut inner = Pieces { all: vec![], text: String::new(), literal: span, source: "", done: 0 };
                    self.fields(spec, args, next, &mut inner)?;
                    if !inner.text.is_empty() {
                        inner.all.push(self.text_at(inner.text, span));
                    }
                    let start = self.tree.items.len() as u32;
                    self.tree.items.extend(&inner.all);
                    Some(self.add_at(Expr::Join(List { start, len: inner.all.len() as u32 }), span))
                }
                Some(spec) => Some(self.text_at(spec.to_string(), span)),
            };
            self.show(pieces, span, value, how, spec);
        }
        pieces.text += rest;
        Ok(())
    }

    /// What a field stands for: `0`, `name`, `name.attribute`, `name[index]`, or the next one.
    fn field_value(&mut self, field: &str, args: Given, next: &mut Option<usize>, span: Span) -> Result<ExprId> {
        let end = field.find(['.', '[']).unwrap_or(field.len());
        let (name, rest) = field.split_at(end);
        let args = match args {
            Given::Arguments(args) => args,
            Given::Mapping(_) if name.bytes().all(|b| b.is_ascii_digit()) => {
                return wrong("`format_map` only takes places with names", span);
            }
            Given::Mapping(mapping) => {
                let value = self.written_entry(mapping, name);
                if value.is_none() && self.written_entries(mapping).is_some() {
                    return wrong(format!("there is no value for `{name}`"), span);
                }
                let value = value.unwrap_or_else(|| {
                    let index = self.text_at(name.to_string(), span);
                    self.add_at(Expr::Item { object: mapping, index }, span)
                });
                return self.field_parts(value, rest, span);
            }
        };
        let index = match (name, *next) {
            ("", Some(index)) => {
                *next = Some(index + 1);
                Some(index)
            }
            ("", None) => return wrong("either all places have a number, or none", span),
            _ if name.bytes().all(|b| b.is_ascii_digit()) => {
                if next.is_some_and(|next| next > 0) {
                    return wrong("either all places have a number, or none", span);
                }
                *next = None;
                name.parse().ok()
            }
            _ => args.iter().position(|arg| arg.name.is_some_and(|given| self.tree.name(given) == name)),
        };
        let is_named = !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit());
        let Some(index) = index.filter(|&at| args.get(at).is_some_and(|arg| arg.name.is_some() == is_named)) else {
            let title = match name {
                "" => "there is no value left for this place".to_string(),
                _ => format!("there is no value for `{name}`"),
            };
            return wrong(title, span);
        };
        self.field_parts(args[index].value, rest, span)
    }

    /// `.attribute` and `[index]` after what a field stands for.
    fn field_parts(&mut self, mut value: ExprId, mut rest: &str, span: Span) -> Result<ExprId> {
        while !rest.is_empty() {
            if let Some(after) = rest.strip_prefix('.') {
                let end = after.find(['.', '[']).unwrap_or(after.len());
                let source = self.lexer.snippet(span);
                let Some(at) = source.find(&after[..end]) else {
                    return unsupported("a name with an escape in it is", span);
                };
                let name = self.tree.symbols.known(&source[at..at + end]);
                value = self.add_at(Expr::Attribute { object: value, name }, span);
                rest = &after[end..];
            } else {
                let Some((key, after)) = rest[1..].split_once(']') else {
                    return wrong("this `[` has no other half", span);
                };
                let index = match key.parse() {
                    Ok(number) => self.add_at(Expr::Int(number), span),
                    Err(_) => self.text_at(key.to_string(), span),
                };
                value = self.add_at(Expr::Item { object: value, index }, span);
                rest = after;
            }
        }
        Ok(value)
    }
}

/// Where the brace is that ends a field, which can have others in its format.
fn end_of_field(text: &str) -> Option<usize> {
    let mut depth = 0;
    text.bytes().position(|byte| {
        match byte {
            b'{' => depth += 1,
            b'}' if depth == 0 => return true,
            b'}' => depth -= 1,
            _ => {}
        }
        false
    })
}

fn wants(places: usize, values: usize) -> String {
    let places = match places {
        0 => "no value".into(),
        1 => "1 value".into(),
        _ => format!("{places} values"),
    };
    format!("the format wants {places}, and gets {values}")
}

/// All places of a format with `%`.
fn places(format: &str) -> impl Iterator<Item = Place> {
    let mut rest = format;
    std::iter::from_fn(move || {
        rest = &rest[rest.find('%')?..];
        let (place, size) = read_place(rest);
        rest = &rest[size..];
        Some(place)
    })
}

/// Reads one place from its `%` on. Returns how long it is too.
fn read_place(text: &str) -> (Place, usize) {
    let mut place = Place::default();
    let mut rest = &text[1..];
    if let Some((name, after)) = rest.strip_prefix('(').and_then(|rest| rest.split_once(')')) {
        place.name = Some(name.to_string());
        rest = after;
    }
    let mut take = |set: fn(char) -> bool| {
        let end = rest.find(|c| !set(c)).unwrap_or(rest.len());
        let (part, after) = rest.split_at(end);
        rest = after;
        part.to_string()
    };
    place.flags = take(|c| "#0- +".contains(c));
    place.width = take(|c| c.is_ascii_digit() || c == '*');
    if !take(|c| c == '.').is_empty() {
        place.precision = Some(take(|c| c.is_ascii_digit() || c == '*'));
    }
    // These say how large a number is in C, and nothing in Python.
    take(|c| "hlL".contains(c));
    place.kind = rest.chars().next().unwrap_or('\0');
    rest = &rest[rest.chars().next().map_or(0, char::len_utf8)..];
    let size = text.len() - rest.len();
    (place, size)
}

impl Place {
    /// How many values it takes. Each `*` is one too.
    fn takes(&self) -> usize {
        let amounts = [Some(&self.width), self.precision.as_ref()];
        let stars = amounts.into_iter().flatten().filter(|amount| amount.contains('*')).count();
        stars + usize::from(self.kind != '%')
    }

    /// Whether an f-string can't do the same, so that the library does it while the program runs.
    fn is_late(&self) -> bool {
        let has_digits = self.precision.is_some() && matches!(self.kind, 'd' | 'i' | 'u' | 'x' | 'X' | 'o');
        self.takes() > 1 || self.kind == 'c' || has_digits
    }

    /// The same in the words of an f-string, if there is such a format.
    fn spec(&self) -> Option<(Conversion, String)> {
        let has = |flag: char| self.flags.contains(flag);
        let precision = self.precision.as_ref().map(|digits| if digits.is_empty() { "0" } else { digits });
        let is_wide = !self.width.is_empty();
        let mut spec = String::new();
        let mut add = |condition: bool, part: &str| spec.push_str(if condition { part } else { "" });
        let how = match self.kind {
            's' | 'r' | 'a' => {
                add(is_wide, if has('-') { "<" } else { ">" });
                add(is_wide, &self.width);
                match self.kind {
                    'r' => Conversion::Repr,
                    'a' => Conversion::Ascii,
                    _ => Conversion::Str,
                }
            }
            'd' | 'i' | 'u' | 'x' | 'X' | 'o' | 'e' | 'E' | 'f' | 'F' | 'g' | 'G' => {
                add(is_wide && has('-'), "<");
                add(has('+'), "+");
                add(has(' ') && !has('+'), " ");
                add(has('#') && !matches!(self.kind, 'd' | 'i' | 'u'), "#");
                add(is_wide && has('0') && !has('-'), "0");
                add(is_wide, &self.width);
                if matches!(self.kind, 'd' | 'i' | 'u') { Conversion::Whole } else { Conversion::Number }
            }
            _ => return None,
        };
        if let Some(digits) = precision {
            spec.push('.');
            spec += digits;
        }
        if !matches!(self.kind, 's' | 'r' | 'a' | 'd' | 'i' | 'u') {
            spec.push(self.kind);
        }
        Some((how, spec))
    }
}

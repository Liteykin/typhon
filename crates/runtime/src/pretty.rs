//! `pprint.pformat`, for everything that a program can print. It writes a value in one line if
//! there is room, and otherwise its parts below each other.

use crate::contents::{self, Wanted, compare};
use crate::objects::Ref;
use crate::text::{self, Text};
use crate::values::{Fields, Parts, Place, Value};
use crate::{Context, bytes, errors, sorting};
use alloc::{format, vec, vec::Vec};
use core::{cell::Cell, cmp::Ordering};
use typhon_abi::{Failure, Layout, Type, reading::is_space};

/// The bits of `how`, as `pprint.py` gives them.
const COMPACT: i64 = 1;
const IN_ORDER: i64 = 2;
/// The result only says something about the text: an `r` if Python can read it, and a `c` if a
/// value contains itself.
const ONLY_ASKED: i64 = 4;
/// Large numbers have an underscore after each three digits.
const UNDERSCORES: i64 = 8;

/// How deeply the parts of a value can be nested. Python can't go further either.
const DEEPEST: usize = 1000;

struct Printer<'t> {
    out: Vec<u8>,
    step: usize,
    width: i64,
    /// The level below which there is only `...`.
    depth: usize,
    how: i64,
    /// For each class: a space, the number of its shape, and `d` for a data class, `s` for a
    /// `SimpleNamespace`, `m` for a `MappingProxyType`, or `?` for one that Python takes apart,
    /// but this module doesn't.
    classes: &'t str,
    is_readable: Cell<bool>,
    is_circle: Cell<bool>,
}

/// The text for the only item of a list.
pub fn write(cx: &mut Context, list: Ref, step: i64, width: i64, depth: i64, how: i64, classes: Text) -> Ref {
    let depth = usize::try_from(depth).unwrap_or(usize::MAX);
    let (step, classes) = (step as usize, classes.str());
    let (is_readable, is_circle) = (Cell::new(true), Cell::new(false));
    let mut printer = Printer { out: vec![], step, width, depth, how, classes, is_readable, is_circle };
    let kept = cx.set_aside();
    let place = Parts::of(cx, list).next(cx).expect("it has one item");
    let is_done = printer.value(cx, place, 0, 0, 0).is_some();
    cx.take_up(kept);
    if !is_done {
        return Ref::NONE;
    }
    if how & ONLY_ASKED != 0 {
        printer.out = [(&printer.is_readable, b'r'), (&printer.is_circle, b'c')]
            .into_iter()
            .filter_map(|(is_it, letter)| is_it.get().then_some(letter))
            .collect();
    }
    text::of_bytes(cx, &printer.out)
}

/// The number of characters.
fn width_of(text: &[u8]) -> i64 {
    text.iter().filter(|&&byte| byte & 0xC0 != 0x80).count() as i64
}

/// The brackets around the parts of a value, if Python looks at each part.
fn brackets(layout: &Layout) -> Option<[&'static [u8]; 2]> {
    Some(match layout {
        layout if bytes::is_it(layout) => return None,
        Layout::List(_) => [b"[", b"]"],
        Layout::Tuple(_) | Layout::Row(_) => [b"(", b")"],
        Layout::Dict(..) => [b"{", b"}"],
        _ => return None,
    })
}

// The functions here return `None` after a failure, which is in the context.
impl Printer<'_> {
    fn value(&mut self, cx: &mut Context, place: Place, indent: usize, after: i64, level: usize) -> Option<()> {
        let object = match place.value(cx) {
            Some(Value::Object(object)) => object,
            _ => Ref::NONE,
        };
        let line = self.line(cx, place, level)?;
        if !object.is_none() && object.is_open() {
            self.out.extend(line);
            return Some(());
        }
        let fits = width_of(&line) <= self.width - indent as i64 - after;
        let parts = match place.value(cx) {
            Some(Value::Text(text)) if !fits => {
                self.text(cx, text.str(), indent, after, level + 1);
                return Some(());
            }
            Some(Value::Object(object)) if !fits => match bytes::in_object(cx, object) {
                Some((data, false)) => {
                    self.bytes(cx, data, indent, after, level + 1);
                    return Some(());
                }
                Some((data, true)) => {
                    self.out.extend(b"bytearray(");
                    self.bytes(cx, data, indent + 10, after + 1, level + 2);
                    self.out.push(b')');
                    return Some(());
                }
                None => Parts::of(cx, object),
            },
            Some(Value::Fields(fields)) if !fits => Parts::inside(cx, fields),
            _ => {
                self.out.extend(line);
                return Some(());
            }
        };
        if !object.is_none() {
            object.open();
        }
        let is_done = self.apart(cx, (place, parts), line, indent, after, level);
        if !object.is_none() {
            object.close();
        }
        is_done
    }

    /// Writes a value with its parts below each other, or `line` if it has none.
    fn apart(
        &mut self,
        cx: &mut Context,
        (place, parts): (Place, Parts),
        line: Vec<u8>,
        indent: usize,
        after: i64,
        level: usize,
    ) -> Option<()> {
        let layout = &parts.shape().layout;
        let form = if let Layout::Class { .. } = layout { self.form(parts.shape_number()) } else { b' ' };
        match layout {
            Layout::Class { .. } if form == b'?' => {
                cx.fail_with(Failure::NotYet, "breaking such an object into several lines is not supported yet".into());
                return None;
            }
            Layout::Class { name, fields, .. } if form == b'd' => {
                let name = errors::short(name);
                self.out.extend(name.as_bytes());
                self.out.push(b'(');
                let named = all(cx, parts).into_iter().zip(fields.iter().map(|field| field.0.as_str())).collect();
                self.fields(cx, named, indent + name.len() + 1, after, level + 1)?;
                self.out.push(b')');
            }
            Layout::Class { .. } if form == b'm' => {
                let items = first(cx, place);
                self.out.extend(b"mappingproxy(");
                self.value(cx, items, indent + 13, after + 1, level)?;
                self.out.push(b')');
            }
            Layout::Class { name, .. } if form == b's' => {
                let Some(Value::Object(items)) = first(cx, place).value(cx) else {
                    unreachable!("they are a dictionary")
                };
                let mut parts = Parts::of(cx, items);
                let mut named = vec![];
                while let (Some(key), Some(value)) = (parts.next(cx), parts.next(cx)) {
                    let Some(Value::Text(key)) = key.value(cx) else { unreachable!("it is a name") };
                    named.push((value, key.str()));
                }
                let name = errors::short(name);
                let name = if name == "SimpleNamespace" { "namespace" } else { name };
                self.out.extend(name.as_bytes());
                self.out.push(b'(');
                self.fields(cx, named, indent + name.len() + 1, after, level + 1)?;
                self.out.push(b')');
            }
            Layout::Dict(..) => {
                self.out.push(b'{');
                self.pad();
                self.entries(cx, parts, indent, after + 1, level + 1)?;
                self.out.push(b'}');
            }
            Layout::Set(_) => {
                let places = all(cx, parts);
                let places = sorted(cx, places)?;
                self.out.push(b'{');
                self.items(cx, places, indent, after + 1, level + 1)?;
                self.out.push(b'}');
            }
            _ if let Some([start, end]) = brackets(layout) => {
                let places = all(cx, parts);
                let end = if end == b")" && places.len() == 1 { b",)" } else { end };
                self.out.extend(start);
                self.items(cx, places, indent, after + end.len() as i64, level + 1)?;
                self.out.extend(end);
            }
            _ => self.out.extend(line),
        }
        Some(())
    }

    /// The last character of a class in `classes`, or a space if it isn't there.
    fn form(&self, shape: usize) -> u8 {
        let form = |class: &str| class.trim_end_matches(['d', 's', 'm', '?']).parse() == Ok(shape);
        self.classes.split(' ').find(|class| form(class)).map_or(b' ', |class| class.as_bytes()[class.len() - 1])
    }

    fn pad(&mut self) {
        self.out.resize(self.out.len() + self.step.saturating_sub(1), b' ');
    }

    fn new_line(&mut self, indent: usize) {
        self.out.push(b'\n');
        self.out.resize(self.out.len() + indent, b' ');
    }

    /// Writes the parts below each other, or with `compact` as many in a line as fit.
    fn items(&mut self, cx: &mut Context, places: Vec<Place>, indent: usize, after: i64, level: usize) -> Option<()> {
        let indent = indent + self.step;
        self.pad();
        let most = self.width - indent as i64 + 1;
        let (mut room, count) = (most, places.len());
        // Whether the next one starts a new line.
        let mut is_below = true;
        for (index, place) in places.into_iter().enumerate() {
            let is_last = index + 1 == count;
            let taken = if is_last { after } else { 0 };
            if self.how & COMPACT != 0 {
                let line = self.line(cx, place, level)?;
                let size = width_of(&line) + 2;
                room -= taken;
                if room < size {
                    (room, is_below) = (most - taken, true);
                }
                if room >= size {
                    if index > 0 && is_below {
                        self.out.push(b',');
                        self.new_line(indent);
                    } else if index > 0 {
                        self.out.extend(b", ");
                    }
                    (room, is_below) = (room - size, false);
                    self.out.extend(line);
                    continue;
                }
            }
            is_below = true;
            if index > 0 {
                self.out.push(b',');
                self.new_line(indent);
            }
            self.value(cx, place, indent, if is_last { after } else { 1 }, level)?;
        }
        Some(())
    }

    fn entries(&mut self, cx: &mut Context, parts: Parts, indent: usize, after: i64, level: usize) -> Option<()> {
        let indent = indent + self.step;
        let entries = self.entries_of(cx, parts)?;
        let count = entries.len();
        for (index, [key, value]) in entries.into_iter().enumerate() {
            let key = self.line(cx, key, level)?;
            self.out.extend(&key);
            self.out.extend(b": ");
            let is_last = index + 1 == count;
            let start = indent + width_of(&key) as usize + 2;
            self.value(cx, value, start, if is_last { after } else { 1 }, level)?;
            if !is_last {
                self.out.push(b',');
                self.new_line(indent);
            }
        }
        Some(())
    }

    /// Writes what an object has, with the names of that.
    fn fields(
        &mut self,
        cx: &mut Context,
        named: Vec<(Place, &str)>,
        indent: usize,
        after: i64,
        level: usize,
    ) -> Option<()> {
        let count = named.len();
        for (index, (place, name)) in named.into_iter().enumerate() {
            self.out.extend(name.as_bytes());
            self.out.push(b'=');
            let is_last = index + 1 == count;
            if let Some(Value::Object(object)) = place.value(cx)
                && object.is_open()
            {
                self.out.extend(b"...");
            } else {
                self.value(cx, place, indent + name.len() + 1, if is_last { after } else { 1 }, level)?;
            }
            if !is_last {
                self.out.push(b',');
                self.new_line(indent);
            }
        }
        Some(())
    }

    /// The keys and values of a dictionary, in the order in which they are written.
    fn entries_of<'p>(&self, cx: &mut Context, mut parts: Parts<'p>) -> Option<Vec<[Place<'p>; 2]>> {
        let mut all = vec![];
        while let (Some(key), Some(value)) = (parts.next(cx), parts.next(cx)) {
            all.push([key, value]);
        }
        if self.how & IN_ORDER == 0 {
            return Some(all);
        }
        let keys = all.iter().map(|entry| entry[0]).collect::<Vec<_>>();
        Some(order(cx, &keys)?.into_iter().map(|index| all[index as usize]).collect())
    }

    /// A value in one line. This can differ from `repr`, because dictionaries can be sorted.
    fn line(&self, cx: &mut Context, place: Place, level: usize) -> Option<Vec<u8>> {
        let parts = match place.value(cx) {
            None => return Some(b"None".to_vec()),
            Some(Value::Object(object)) => Parts::of(cx, object),
            Some(Value::Fields(fields)) => Parts::inside(cx, fields),
            Some(Value::Int(_)) if self.how & UNDERSCORES != 0 => {
                let digits = written(cx, place)?;
                return Some(with_underscores(&digits));
            }
            Some(_) => return written(cx, place),
        };
        let Some([start, end]) = brackets(&parts.shape().layout) else {
            let written = written(cx, place)?;
            self.is_readable.set(self.is_readable.get() && !written.starts_with(b"<"));
            return Some(written);
        };
        if level >= DEEPEST {
            let what = "pretty-printing a value with more than 1000 levels is not supported yet";
            cx.fail_with(Failure::NotYet, what.into());
            return None;
        }
        let mut line = start.to_vec();
        let mut count = 0;
        let (object, is_dict) = (parts.object(), parts.shape().is_dict());
        if !object.is_none() && !object.open() {
            self.is_readable.set(false);
            self.is_circle.set(true);
            let name = match start {
                b"[" => "list",
                b"(" => "tuple",
                _ => "dict",
            };
            return Some(format!("<Recursion on {name} with id={}>", object.address()).into_bytes());
        }
        let parts = if is_dict {
            self.entries_of(cx, parts).map(|entries| entries.into_iter().flatten().collect())
        } else {
            Some(all(cx, parts))
        };
        let is_cut = level >= self.depth && parts.as_ref().is_some_and(|parts| !parts.is_empty());
        if is_cut {
            self.is_readable.set(false);
            line.extend(b"...");
        }
        let is_done = parts.filter(|_| !is_cut).unwrap_or_default().into_iter().try_for_each(|part| {
            if count > 0 {
                line.extend(if is_dict && count % 2 == 1 { b": " } else { b", " });
            }
            count += 1;
            line.extend(self.line(cx, part, level + 1)?);
            Some(())
        });
        if !object.is_none() {
            object.close();
        }
        is_done?;
        if cx.failure().is_some() {
            return None;
        }
        line.extend(if end == b")" && (count == 1 || is_cut && self.is_single(cx, place)) { b",)" } else { end });
        Some(line)
    }

    fn is_single(&self, cx: &mut Context, place: Place) -> bool {
        match place.value(cx) {
            Some(Value::Object(object)) => Parts::of(cx, object).count() == 1,
            Some(Value::Fields(fields)) => Parts::inside(cx, fields).count() == 1,
            _ => false,
        }
    }

    /// Writes a text in pieces that Python joins again, each with whole words.
    fn text(&mut self, cx: &mut Context, text: &str, mut indent: usize, mut after: i64, level: usize) {
        if text.is_empty() {
            return self.out.extend(b"''");
        }
        let is_alone = level == 1;
        if is_alone {
            (indent, after) = (indent + 1, after + 1);
        }
        let room = self.width - indent as i64;
        let mut pieces = vec![];
        let mut rest = text;
        while !rest.is_empty() {
            let (line, others) = rest.split_at(line_end(rest));
            rest = others;
            let after = if rest.is_empty() { after } else { 0 };
            let whole = quoted(cx, line);
            if width_of(&whole) <= room - after {
                pieces.push(whole);
                continue;
            }
            let (mut start, mut end) = (0, 0);
            while end < line.len() {
                let next = end + word_end(&line[end..]);
                let after = if next == line.len() { after } else { 0 };
                if width_of(&quoted(cx, &line[start..next])) > room - after && end > start {
                    pieces.push(quoted(cx, &line[start..end]));
                    start = end;
                }
                end = next;
            }
            pieces.push(quoted(cx, &line[start..]));
        }
        self.pieces(pieces, indent, is_alone);
    }

    fn bytes(&mut self, cx: &mut Context, data: &[u8], mut indent: usize, mut after: i64, level: usize) {
        if data.len() <= 4 {
            return self.out.extend(bytes_written(cx, data));
        }
        let is_alone = level == 1;
        if is_alone {
            (indent, after) = (indent + 1, after + 1);
        }
        let mut room = self.width - indent as i64;
        let mut pieces = vec![];
        let (mut start, last) = (0, data.len() / 4 * 4);
        for at in (0..data.len()).step_by(4) {
            let next = data.len().min(at + 4);
            if at == last {
                room -= after;
            }
            if width_of(&bytes_written(cx, &data[start..next])) > room && at > start {
                pieces.push(bytes_written(cx, &data[start..at]));
                start = at;
            }
        }
        pieces.push(bytes_written(cx, &data[start..]));
        let has_brackets = is_alone;
        self.out.extend(has_brackets.then_some(b'('));
        self.below(pieces, indent);
        self.out.extend(has_brackets.then_some(b')'));
    }

    fn pieces(&mut self, pieces: Vec<Vec<u8>>, indent: usize, is_alone: bool) {
        let has_brackets = is_alone && pieces.len() > 1;
        self.out.extend(has_brackets.then_some(b'('));
        self.below(pieces, indent);
        self.out.extend(has_brackets.then_some(b')'));
    }

    fn below(&mut self, pieces: Vec<Vec<u8>>, indent: usize) {
        for (index, piece) in pieces.into_iter().enumerate() {
            if index > 0 {
                self.new_line(indent);
            }
            self.out.extend(piece);
        }
    }
}

/// The end of the first line of a text, including the line break.
fn line_end(text: &str) -> usize {
    let ends_line = |c: char| matches!(c, '\n'..='\r' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}');
    let Some(end) = text.find(ends_line) else { return text.len() };
    let rest = &text[end..];
    end + if rest.starts_with("\r\n") { 2 } else { rest.chars().next().map_or(0, char::len_utf8) }
}

/// The end of the first word of a text, including the space after it.
fn word_end(text: &str) -> usize {
    let word = text.find(is_space).unwrap_or(text.len());
    text[word..].find(|letter| !is_space(letter)).map_or(text.len(), |space| word + space)
}

/// The first attribute of an object that has its items there.
fn first<'p>(cx: &mut Context, place: Place<'p>) -> Place<'p> {
    let fields = match place.value(cx) {
        Some(Value::Object(object)) => Fields::of(cx, object),
        Some(Value::Fields(fields)) => Some(fields),
        _ => None,
    };
    fields.and_then(|fields| fields.first(cx)).expect("every object of the class has it")
}

fn all<'p>(cx: &mut Context, mut parts: Parts<'p>) -> Vec<Place<'p>> {
    core::iter::from_fn(|| parts.next(cx)).collect()
}

/// `-1234567` becomes `-1_234_567`.
fn with_underscores(number: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(number.len() + number.len() / 3);
    for (index, &letter) in number.iter().enumerate() {
        let left = number.len() - index;
        out.extend((index > 0 && left % 3 == 0 && number[index - 1] != b'-').then_some(b'_'));
        out.push(letter);
    }
    out
}

/// What `print` writes, or `None` if that fails.
fn written(cx: &mut Context, place: Place) -> Option<Vec<u8>> {
    let written = cx.printed(|cx| contents::print_place(cx, place));
    cx.failure().is_none().then_some(written)
}

fn quoted(cx: &mut Context, text: &str) -> Vec<u8> {
    cx.printed(|cx| crate::format::write_quoted(cx, text, false))
}

fn bytes_written(cx: &mut Context, data: &[u8]) -> Vec<u8> {
    cx.printed(|cx| bytes::write(cx, data))
}

fn sorted<'p>(cx: &mut Context, places: Vec<Place<'p>>) -> Option<Vec<Place<'p>>> {
    Some(order(cx, &places)?.into_iter().map(|index| places[index as usize]).collect())
}

/// Sorts keys as Python does. Keys that it can't compare are ordered by the names of their types.
fn order(cx: &mut Context, keys: &[Place]) -> Option<Vec<u32>> {
    let mut is_clear = true;
    let order = sorting::in_order(keys.len(), &mut |a, b| {
        let before = is_before(cx, keys[a as usize], keys[b as usize]);
        is_clear &= before.is_some();
        before.unwrap_or(false)
    });
    if !is_clear && cx.failure().is_none() {
        cx.fail_with(Failure::NotYet, "pretty-printing keys or items without an order is not supported yet".into());
    }
    is_clear.then_some(order)
}

fn is_before(cx: &mut Context, a: Place, b: Place) -> Option<bool> {
    let names = [a, b].map(|place| name_of(cx, place));
    let [x, y] = [names[0]?, names[1]?];
    let is_number = |name: &str| matches!(name, "int" | "float" | "bool");
    if x != y && !(is_number(x) && is_number(y)) {
        return Some(x < y);
    }
    if x == "NoneType" {
        return Some(false);
    }
    match compare(cx, a, b, Wanted::Less) {
        Ok(Some(order)) => Some(order == Ordering::Less),
        // NaN isn't less than anything.
        Ok(None) if is_number(x) => Some(false),
        _ => None,
    }
}

/// The name of a key's type, if it is a built-in one.
pub fn name_of(cx: &mut Context, place: Place) -> Option<&'static str> {
    let shape = match place.value(cx) {
        None => return Some("NoneType"),
        Some(Value::Float(_)) => return Some("float"),
        Some(Value::Bool(_)) => return Some("bool"),
        Some(Value::Int(_)) => return Some("int"),
        Some(Value::Text(_)) => return Some("str"),
        Some(Value::Object(object)) => object.shape_number(),
        Some(Value::Fields(fields)) => fields.shape_number(),
    };
    match &cx.shapes()[shape].layout {
        Layout::Row(Type::Byte) => Some("bytes"),
        Layout::Tuple(_) | Layout::Row(_) => Some("tuple"),
        _ => None,
    }
}

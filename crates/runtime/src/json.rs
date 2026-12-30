//! `json.dumps` and `json.loads`. The compiler makes sure that everything in a value can be
//! written, and passes the types that a text has to contain.
//!
//! Both work with values that are nested as deeply as memory allows, so nothing here is recursive.

use crate::contents::{Wanted, compare};
use crate::digits::write_whole;
use crate::floats::write_float;
use crate::hooks::{self, Plain};
use crate::lists::{self, List};
use crate::objects::{self, Ref};
use crate::text::{self, Text, characters};
use crate::values::{Fields, NewPlace, Opened, Parts, Place, Value};
use crate::word::{self, Whole, Word};
use crate::{Context, bytes, errors, exports, limbs, maps, sorting};
use alloc::{format, string::String, vec, vec::Vec};
use core::cmp::Ordering;
use typhon_abi::layout::FUNCTION;
use typhon_abi::{Failure, Layout, Shape, Type};

/// The bits of `how`, as `json.py` sets them.
const ONLY_ASCII: i64 = 1;
const ANY_FLOAT: i64 = 2;
const IN_ORDER: i64 = 4;
const IN_LINES: i64 = 8;

struct Writer<'t> {
    out: Vec<u8>,
    how: i64,
    indent: &'t str,
    /// The classes that can be written: for each one a space, the number of its shape, and `t` for
    /// a named tuple, `b` for a class below a built-in type, `e` for an enum with texts or numbers, `o` for one
    /// whose members have an order of their own, or `?` for one that isn't supported yet.
    classes: &'t str,
}

/// Writes the only item of a list as text.
pub fn write(cx: &mut Context, list: Ref, how: i64, indent: Text, comma: Text, colon: Text, classes: Text) -> Ref {
    let mut writer = Writer { out: vec![], how, indent: indent.str(), classes: classes.str() };
    let mut open: Vec<Parts> = vec![];
    let mut next = Parts::of(cx, list).next(cx);
    let result = loop {
        if let Some(place) = next {
            match writer.value(cx, place) {
                Ok(parts) => open.extend(parts),
                Err(problem) => break Err(problem),
            }
        }
        let depth = open.len();
        let Some(parts) = open.last_mut() else { break Ok(()) };
        let (index, is_dict) = (parts.given(), parts.shape().is_dict());
        next = parts.next(cx);
        let Some(place) = next else {
            if index > 0 {
                writer.line(depth - 1);
            }
            writer.out.push(if is_dict { b'}' } else { b']' });
            if !parts.object().is_none() {
                parts.object().close();
            }
            open.pop();
            continue;
        };
        if is_dict && index % 2 == 1 {
            writer.out.extend(colon.str().as_bytes());
            continue;
        }
        if index > 0 {
            writer.out.extend(comma.str().as_bytes());
        }
        writer.line(depth);
        if is_dict {
            if let Err(problem) = writer.key(cx, place) {
                break Err(problem);
            }
            next = None;
        }
    };
    open.iter().map(Parts::object).filter(|object| !object.is_none()).for_each(Ref::close);
    match result {
        Ok(()) => text::of_bytes(cx, &writer.out),
        Err((failure, message)) => {
            cx.fail_with(failure, message);
            Ref::NONE
        }
    }
}

type Problem = (Failure, String);

/// The name of the type of something that isn't a number or a text.
fn name_of(cx: &mut Context, shape: usize) -> &str {
    match &cx.shapes()[shape].layout {
        Layout::Class { shown: FUNCTION, .. } => "function",
        Layout::Class { name, .. } => errors::short(name),
        Layout::List(Type::Byte) => "bytearray",
        Layout::Row(Type::Byte) => "bytes",
        Layout::List(_) => "list",
        Layout::Dict(..) => "dict",
        Layout::Set(_) => "set",
        _ => "tuple",
    }
}

impl Writer<'_> {
    fn line(&mut self, depth: usize) {
        if self.how & IN_LINES != 0 {
            self.out.push(b'\n');
            (0..depth).for_each(|_| self.out.extend(self.indent.as_bytes()));
        }
    }

    /// Writes a value, or its start if it has parts.
    fn value<'p>(&mut self, cx: &mut Context, place: Place<'p>) -> Result<Option<Parts<'p>>, Problem> {
        let parts = match place.value(cx) {
            None => return self.plain(b"null"),
            Some(Value::Bool(value)) => return self.plain(if value { b"true" } else { b"false" }),
            Some(Value::Float(value)) => return self.float(value),
            Some(Value::Int(Whole::Plain(value))) => {
                self.out.extend((value < 0).then_some(b'-'));
                let mut digits = [0; 24];
                let size = write_whole(&mut digits, value.unsigned_abs());
                return self.plain(&digits[..size]);
            }
            Some(Value::Int(large)) => match large.digits(cx.most_digits()) {
                Some(digits) => return self.plain(digits.as_bytes()),
                None => return Err((Failure::TooManyDigits, cx.about_digits())),
            },
            Some(Value::Text(text)) => {
                self.text(text.str());
                return Ok(None);
            }
            Some(Value::Fields(fields)) => {
                if let Some(first) = self.based(cx, fields) {
                    return self.value(cx, first);
                }
                if self.is_member(fields) {
                    return self.member(cx, place, false);
                }
                self.look_at(cx, fields.shape_number())?;
                Parts::inside(cx, fields)
            }
            Some(Value::Object(object)) => {
                if let Some(fields) = Fields::of(cx, object) {
                    if let Some(first) = self.based(cx, fields) {
                        return self.value(cx, first);
                    }
                    if self.is_member(fields) {
                        return self.member(cx, place, false);
                    }
                }
                self.look_at(cx, object.shape_number())?;
                if !object.open() {
                    return Err((Failure::WrongMode, "Circular reference detected".into()));
                }
                Parts::of(cx, object)
            }
        };
        let is_dict = parts.shape().is_dict();
        self.out.push(if is_dict { b'{' } else { b'[' });
        Ok(Some(if is_dict && self.how & IN_ORDER != 0 { self.sorted(cx, parts)? } else { parts }))
    }

    fn plain<'s>(&mut self, text: &[u8]) -> Result<Option<Parts<'s>>, Problem> {
        self.out.extend(text);
        Ok(None)
    }

    fn float<'s>(&mut self, value: f64) -> Result<Option<Parts<'s>>, Problem> {
        let mut digits = [0; 40];
        let size = write_float(&mut digits, value);
        if value.is_finite() {
            return self.plain(&digits[..size]);
        }
        if self.how & ANY_FLOAT == 0 {
            let value = String::from_utf8_lossy(&digits[..size]);
            return Err((Failure::WrongMode, format!("Out of range float values are not JSON compliant: {value}")));
        }
        self.plain(if value.is_nan() { b"NaN" } else { [&b"Infinity"[..], b"-Infinity"][(value < 0.0) as usize] })
    }

    /// How a class can be written.
    fn form(&self, shape: usize) -> Option<&[u8]> {
        let mut form = [0; 24];
        let size = write_whole(&mut form, shape as u64);
        let number = &form[..size];
        self.classes.as_bytes().split(|&byte| byte == b' ').find_map(|class| {
            class.strip_prefix(number).filter(|rest| rest.first().is_some_and(|byte| !byte.is_ascii_digit()))
        })
    }

    /// What an object of a class below a built-in type stands for.
    fn based<'p>(&self, cx: &mut Context, fields: Fields<'p>) -> Option<Place<'p>> {
        self.form(fields.shape_number()).filter(|&form| form == b"b").and_then(|_| fields.first(cx))
    }

    /// The entries of a dictionary in the order of their keys.
    fn sorted<'p>(&self, cx: &mut Context, mut parts: Parts<'p>) -> Result<Parts<'p>, Problem> {
        let entries = parts.entries().to_vec();
        // What the members of enums among the keys stand for.
        let plain: Vec<Option<Plain>> = entries
            .iter()
            .map(|&entry| {
                let form = match parts.key(entry).value(cx) {
                    Some(Value::Object(object)) => {
                        Fields::of(cx, object).and_then(|fields| self.form(fields.shape_number()))
                    }
                    Some(Value::Fields(fields)) => self.form(fields.shape_number()),
                    _ => None,
                };
                if form == Some(b"e") { hooks::plain(cx, parts.key(entry)) } else { None }
            })
            .collect();
        let mut is_clear = true;
        let order = sorting::in_order(entries.len(), &mut |a, b| {
            let [a, b] = [a, b].map(|index| index as usize);
            let [a, b] = [a, b].map(|at| plain[at].as_ref().map_or_else(|| parts.key(entries[at]), Plain::place));
            let order = compare(cx, a, b, Wanted::Less);
            is_clear &= order.is_ok_and(|order| order.is_some());
            order == Ok(Some(Ordering::Less))
        });
        plain.into_iter().flatten().for_each(|plain| plain.drop(cx));
        parts.set_entries(order.into_iter().map(|index| entries[index as usize]).collect());
        match is_clear {
            true => Ok(parts),
            false => Err((Failure::NotYet, "sorting keys of several types, or NaN".into())),
        }
    }

    fn is_member(&self, fields: Fields) -> bool {
        matches!(self.form(fields.shape_number()), Some(b"e" | b"o"))
    }

    /// Writes the text or the number that a member of an enum is.
    fn member<'s>(&mut self, cx: &mut Context, place: Place, is_key: bool) -> Result<Option<Parts<'s>>, Problem> {
        let plain = hooks::plain(cx, place).expect("the compiler registers the function for that");
        if matches!(plain, Plain::Real(number) if !number.is_finite()) && self.how & ANY_FLOAT == 0 {
            return Err((
                Failure::NotYet,
                "a member that is no finite number, with `allow_nan=False`, is not supported yet".into(),
            ));
        }
        let result = match is_key {
            true => self.key(cx, plain.place()),
            false => self.value(cx, plain.place()).map(|parts| assert!(parts.is_none(), "it has no parts")),
        };
        plain.drop(cx);
        result.map(|()| None)
    }

    /// Fails for objects that have no form in JSON. The compiler has already checked this for all
    /// types except `Any`.
    fn look_at(&self, cx: &mut Context, shape: usize) -> Result<(), Problem> {
        match &cx.shapes()[shape].layout {
            Layout::Class { .. } => match self.form(shape) {
                Some(b"t") => return Ok(()),
                Some(b"?") => {
                    let message = format!("writing `{}` as JSON is not supported yet", name_of(cx, shape));
                    return Err((Failure::NotYet, message));
                }
                _ => {}
            },
            Layout::Set(_) => {}
            layout if bytes::is_it(layout) => {}
            _ => return Ok(()),
        }
        Err((Failure::WrongType, format!("Object of type {} is not JSON serializable", name_of(cx, shape))))
    }

    /// Writes a key, which is always a text in JSON, even for a number.
    fn key(&mut self, cx: &mut Context, place: Place) -> Result<(), Problem> {
        let fields = match place.value(cx) {
            Some(Value::Text(_)) => return self.value(cx, place).map(|_| ()),
            Some(Value::Object(object)) => Fields::of(cx, object).ok_or(object.shape_number()),
            Some(Value::Fields(fields)) => Ok(fields),
            _ => {
                self.out.push(b'"');
                self.value(cx, place)?;
                self.out.push(b'"');
                return Ok(());
            }
        };
        if let Ok(fields) = fields
            && let Some(first) = self.based(cx, fields)
        {
            return self.key(cx, first);
        }
        if let Ok(fields) = fields
            && self.is_member(fields)
        {
            return self.member(cx, place, true).map(|_| ());
        }
        let shape = fields.map_or_else(|shape| shape, Fields::shape_number);
        let message = format!("keys must be str, int, float, bool or None, not {}", name_of(cx, shape));
        Err((Failure::WrongType, message))
    }

    fn text(&mut self, text: &str) {
        let only_ascii = self.how & ONLY_ASCII != 0;
        self.out.push(b'"');
        let mut rest = text;
        let is_special = |&byte: &u8| byte < b' ' || byte == b'"' || byte == b'\\' || only_ascii && byte > b'~';
        while let Some(at) = rest.as_bytes().iter().position(is_special) {
            self.out.extend(&rest.as_bytes()[..at]);
            let letter = rest[at..].chars().next().expect("it was found there");
            rest = &rest[at + letter.len_utf8()..];
            let short = SHORT.iter().find(|short| short.1 == letter);
            if let Some(&(short, _)) = short {
                self.out.extend([b'\\', short]);
                continue;
            }
            for unit in letter.encode_utf16(&mut [0; 2]) {
                let digit = |place: u16| b"0123456789abcdef"[(*unit >> place & 15) as usize];
                self.out.extend([b'\\', b'u', digit(12), digit(8), digit(4), digit(0)]);
            }
        }
        self.out.extend(rest.as_bytes());
        self.out.push(b'"');
    }
}

/// The characters with a short escape sequence.
const SHORT: [(u8, char); 8] = [
    (b'"', '"'),
    (b'\\', '\\'),
    (b'n', '\n'),
    (b'r', '\r'),
    (b't', '\t'),
    (b'b', '\x08'),
    (b'f', '\x0c'),
    // Only for reading.
    (b'/', '/'),
];

/// Python's messages, in the order of `json.py`.
#[derive(Clone, Copy)]
enum Wrong {
    Value,
    Key,
    Colon,
    Comma,
    LastInObject,
    LastInList,
    Extra,
    Control,
    Unterminated,
    Escape,
    Number,
    Mark,
}

/// Why reading stops early.
enum Stop {
    /// The text isn't JSON at this byte.
    Wrong(Wrong, usize),
    /// The text has one kind of value, and the type needs another one.
    Other(&'static str, usize, usize),
    /// The same for a key that the type doesn't have, with the dictionary that it is in.
    Unknown(&'static str, usize, usize),
    /// A missing key, the type that needs it, and where that value ends.
    Missing(String, String, usize),
    Failure(Failure),
    Half(usize),
}

type Read<T> = Result<T, Stop>;

type Open = (Ref, usize, usize);

struct Reader<'t> {
    text: &'t str,
    at: usize,
    /// The type that the text must have: `i`, `f`, `b`, `s` and `n` for `None`, `[` before the type
    /// of the items, `{` before that of the values, and several types between parentheses. The
    /// brackets are followed by the number of their shape. `<7,1Movie;name:srating?f>` is a
    /// dictionary with known keys: its shape, how many of the keys it needs, its name, and the type
    /// of each key. `@12;` stands for the type that starts at index 12.
    wanted: &'t [u8],
    /// Whether a list or a dictionary has just begun.
    is_new: bool,
    /// Where the last key is, with its quotes.
    key: (usize, usize),
}

/// Reads a value, and adds it to a list. Returns -1, or the error in the text: 16 times the index
/// of the character, plus the number of the message.
pub fn read(cx: &mut Context, text: Text, list: Ref, wanted: Text) -> i64 {
    let mut reader = Reader { text: text.str(), at: 0, wanted: wanted.str().as_bytes(), is_new: false, key: (0, 0) };
    let place = |at: usize| characters(&text.str()[..at]);
    let line = |at: usize| {
        let before = &text.str()[..at];
        let start = before.rfind('\n').map_or(0, |end| end + 1);
        format!("line {} column {}", before.matches('\n').count() + 1, characters(&before[start..]) + 1)
    };
    match reader.all(cx, list) {
        Ok(()) => -1,
        Err(Stop::Wrong(wrong, at)) => (place(at) * 16 + wrong as usize) as i64,
        Err(Stop::Failure(failure)) => cx.fail(failure),
        Err(Stop::Half(at)) => {
            let message = format!("half of a surrogate pair in JSON (char {})", place(at));
            cx.fail_with(Failure::NotYet, message);
            0
        }
        Err(Stop::Other(found, at, wanted)) => {
            let wanted = named(reader.wanted, wanted);
            let message = format!("the JSON has {found} at {}, where its type has `{wanted}`", line(at));
            cx.fail_with(Failure::NotYet, message);
            0
        }
        Err(Stop::Unknown(found, at, wanted)) => {
            let wanted = named(reader.wanted, wanted);
            let key = &text.str()[reader.key.0 + 1..reader.key.1 - 1];
            let message =
                format!("the JSON has {found} at {} for `{key}`, a key that `{wanted}` doesn't have", line(at));
            cx.fail_with(Failure::NotYet, message);
            0
        }
        Err(Stop::Missing(key, of, at)) => {
            let message = format!("the JSON has no `{key}` at {}, and every `{of}` needs that", line(at));
            cx.fail_with(Failure::NotYet, message);
            0
        }
    }
}

/// The number that starts at an index, and where it ends.
fn digits(wanted: &[u8], mut at: usize) -> (usize, usize) {
    let mut number = 0;
    while let digit @ b'0'..=b'9' = wanted[at] {
        number = 10 * number + usize::from(digit - b'0');
        at += 1;
    }
    (number, at)
}

/// The index of a type, which can be written at `at` or referred to there with `@`.
fn meant(wanted: &[u8], at: usize) -> usize {
    if wanted[at] == b'@' { digits(wanted, at + 1).0 } else { at }
}

/// The start of a dictionary with known keys: how many keys it needs, its name, and the index of
/// the first key.
fn head(wanted: &[u8], at: usize) -> (usize, &str, usize) {
    let (needed, start) = digits(wanted, digits(wanted, at + 1).1 + 1);
    let end = start + until(&wanted[start..], b";");
    (needed, core::str::from_utf8(&wanted[start..end]).expect("the compiler wrote text"), end + 1)
}

fn until(text: &[u8], ends: &[u8]) -> usize {
    text.iter().position(|letter| ends.contains(letter)).expect("the compiler wrote an end")
}

/// The keys of such a dictionary: the name of each, whether it is needed, and the index of its
/// type.
fn keys_of(wanted: &[u8], at: usize) -> impl Iterator<Item = (&[u8], bool, usize)> {
    let mut at = head(wanted, at).2;
    core::iter::from_fn(move || {
        if wanted[at] == b'>' {
            return None;
        }
        let end = at + until(&wanted[at..], b":?");
        let key = (&wanted[at..end], wanted[end] == b':', end + 1);
        at = after(wanted, end + 1);
        Some(key)
    })
}

/// The name of a type in Python.
fn named(wanted: &[u8], at: usize) -> String {
    match wanted[at] {
        b'i' => "int".into(),
        b'f' => "float".into(),
        b'b' => "bool".into(),
        b's' => "str".into(),
        b'n' => "None".into(),
        b'[' => format!("list[{}]", named(wanted, digits(wanted, at + 1).1)),
        b'{' => format!("dict[str, {}]", named(wanted, digits(wanted, at + 1).1)),
        b'<' => head(wanted, at).1.into(),
        b'@' if wanted[meant(wanted, at)] == b'<' => named(wanted, meant(wanted, at)),
        b'@' => "...".into(),
        _ => {
            let (mut all, mut at) = (String::new(), at + 1);
            while wanted[at] != b')' {
                all += if all.is_empty() { "" } else { " | " };
                all += &named(wanted, at);
                at = after(wanted, at);
            }
            all
        }
    }
}

/// The index after the type that starts here.
fn after(wanted: &[u8], at: usize) -> usize {
    match wanted[at] {
        b'[' | b'{' => after(wanted, digits(wanted, at + 1).1),
        b'@' => digits(wanted, at + 1).1 + 1,
        b'<' => match keys_of(wanted, at).last() {
            Some((.., ty)) => after(wanted, ty) + 1,
            None => head(wanted, at).2 + 1,
        },
        b'(' => {
            let mut at = at + 1;
            while wanted[at] != b')' {
                at = after(wanted, at);
            }
            at + 1
        }
        _ => at + 1,
    }
}

/// The letter for a type, as in [`Reader::wanted`].
fn kind_of(cx: &mut Context, ty: Type) -> u8 {
    match ty {
        Type::Float => b'f',
        Type::Bool => b'b',
        Type::Ref(Shape(shape)) => match cx.shapes()[shape as usize].layout {
            Layout::Text => b's',
            Layout::Dict(..) => b'{',
            _ => b'[',
        },
        _ => b'i',
    }
}

/// Goes to the part of a new place that is for this kind of value, and marks it as the one in use.
/// For a list or a dictionary, `exact` is its type. Before that, everything there is 0, which is
/// `None`.
pub fn enter(cx: &mut Context, mut place: NewPlace, (kind, exact): (u8, Option<Type>)) -> NewPlace {
    loop {
        place = match place.open(cx) {
            Opened::Plain(place) => return place,
            Opened::Sure(place) => place,
            Opened::OneOf(union) => {
                let mut types = union.types(cx);
                let index = types.position(|ty| exact.map_or_else(|| kind_of(cx, ty) == kind, |exact| ty == exact));
                union.choose(cx, index.expect("the compiler gave the same types to both"))
            }
        };
    }
}

impl Reader<'_> {
    fn next(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    /// The next character that isn't a space.
    fn go_on(&mut self) -> Option<u8> {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.next() {
            self.at += 1;
        }
        self.next()
    }

    fn all(&mut self, cx: &mut Context, list: Ref) -> Read<()> {
        if self.text.starts_with('\u{feff}') {
            return Err(Stop::Wrong(Wrong::Mark, 0));
        }
        // The unfinished lists and dictionaries, the index of the type of each, and how many keys
        // it still needs.
        let mut open: Vec<Open> = vec![];
        self.go_on();
        let place = new_item(cx, list)?;
        self.value(cx, place, (0, false), &mut open)?;
        while let Some(&(object, wanted, missing)) = open.last() {
            let is_dict = self.wanted[wanted] != b'[';
            let (end, last) = if is_dict { (b'}', Wrong::LastInObject) } else { (b']', Wrong::LastInList) };
            let is_first = core::mem::take(&mut self.is_new);
            let mut next = self.go_on();
            if next == Some(end) {
                if missing > 0 {
                    return Err(self.missing(cx, object, wanted));
                }
                self.at += 1;
                open.pop();
                continue;
            }
            if !is_first {
                let comma = self.at;
                if next != Some(b',') {
                    return Err(Stop::Wrong(Wrong::Comma, comma));
                }
                self.at += 1;
                next = self.go_on();
                if next == Some(end) {
                    return Err(Stop::Wrong(last, comma));
                }
            }
            let (place, of) = match is_dict {
                true => {
                    let (place, of, is_needed) = self.key(cx, object, next, wanted)?;
                    if let Some(last) = open.last_mut() {
                        last.2 -= usize::from(is_needed);
                    }
                    (place, of)
                }
                false => (new_item(cx, object)?, (digits(self.wanted, wanted + 1).1, false)),
            };
            self.value(cx, place, of, &mut open)?;
        }
        match self.go_on() {
            Some(_) => Err(Stop::Wrong(Wrong::Extra, self.at)),
            None => Ok(()),
        }
    }

    /// The first key that a dictionary needs and doesn't have.
    #[cold]
    fn missing(&self, cx: &mut Context, object: Ref, wanted: usize) -> Stop {
        for (key, is_needed, _) in keys_of(self.wanted, wanted).filter(|key| key.1) {
            let key = core::str::from_utf8(key).expect("the compiler wrote text");
            let text = text::new(cx, &[key]);
            let place = exports::MapFindText(cx, object, text);
            objects::drop(cx, text);
            if is_needed && place < 0 {
                return Stop::Missing(key.into(), head(self.wanted, wanted).1.into(), self.at);
            }
        }
        unreachable!("it was counted")
    }

    /// Reads a key with its colon, and makes a place for its value. Returns the index of its type,
    /// whether the key is unknown, so the value can have any of several types, and whether the key
    /// was needed and missing before.
    fn key(
        &mut self,
        cx: &mut Context,
        object: Ref,
        next: Option<u8>,
        wanted: usize,
    ) -> Read<(NewPlace, (usize, bool), bool)> {
        if next != Some(b'"') {
            return Err(Stop::Wrong(Wrong::Key, self.at));
        }
        let start = self.at;
        let key = self.string(cx)?;
        self.key = (start, self.at);
        let (of, is_needed) = match self.wanted[wanted] {
            b'<' => {
                let text = Text::of(key);
                let known = keys_of(self.wanted, wanted).find(|known| known.0 == text.str().as_bytes());
                known.map_or(((wanted, true), false), |known| ((known.2, false), known.1))
            }
            _ => ((digits(self.wanted, wanted + 1).1, false), false),
        };
        let count = maps::length(cx, object);
        let place = exports::MapPlaceText(cx, object, key);
        objects::drop(cx, key);
        if let Some(failure) = cx.failure() {
            return Err(Stop::Failure(failure));
        }
        if self.go_on() != Some(b':') {
            return Err(Stop::Wrong(Wrong::Colon, self.at));
        }
        self.at += 1;
        self.go_on();
        let is_new = maps::length(cx, object) > count;
        Ok((maps::blank_value(cx, object, place as usize), of, is_needed && is_new))
    }

    /// Reads a value, or the start of a list or a dictionary.
    fn value(
        &mut self,
        cx: &mut Context,
        place: NewPlace,
        (wanted, is_unknown): (usize, bool),
        open: &mut Vec<Open>,
    ) -> Read<()> {
        let (start, rest) = (self.at, &self.text.as_bytes()[self.at..]);
        let words = [("null", b'n', 0.0), ("true", b'b', 1.0), ("false", b'b', 0.0)];
        let floats = [("NaN", b'f', f64::NAN), ("Infinity", b'f', f64::INFINITY), ("-Infinity", b'f', -f64::INFINITY)];
        let word = words.into_iter().chain(floats).find(|word| rest.starts_with(word.0.as_bytes()));
        let (kind, size) = match (word, rest.first()) {
            (Some((text, kind, _)), _) => (kind, text.len()),
            (_, Some(b'"')) => (b's', 0),
            (_, Some(&bracket @ (b'[' | b'{'))) => (bracket, 1),
            _ => match number(rest) {
                (0, _) => return Err(Stop::Wrong(Wrong::Value, start)),
                (size, is_float) => (if is_float { b'f' } else { b'i' }, size),
            },
        };
        let found = match is_unknown {
            // Python keeps an unknown key. Here, its value needs the type of one of the known keys.
            true => keys_of(self.wanted, wanted).find_map(|key| self.find(key.2, kind)),
            false => self.find(wanted, kind),
        };
        let Some(wanted) = found else {
            let found = match kind {
                b'n' => "null",
                b'b' => "a bool",
                b'f' => "a float",
                b'i' => "an int",
                b's' => "a string",
                b'[' => "an array",
                _ => "an object",
            };
            return Err(match is_unknown {
                true => Stop::Unknown(found, start, wanted),
                false => Stop::Other(found, start, wanted),
            });
        };
        self.at += size;
        if kind == b'n' {
            return Ok(());
        }
        let exact = match kind {
            b'[' | b'{' => Some(Type::Ref(Shape(digits(self.wanted, wanted + 1).0 as u16))),
            _ => None,
        };
        let place = enter(cx, place, (kind, exact));
        let written = &self.text[start..self.at];
        match kind {
            b's' => {
                let text = self.string(cx)?;
                assert!(place.put_object(cx, text), "its type says that this is a text");
            }
            b'b' => place.put_bool(written == "true"),
            b'f' => place.put_float(match word {
                Some((_, _, value)) => value,
                None => written.parse().expect("it was looked at"),
            }),
            b'i' => {
                let number = whole(cx, written)?;
                place.put_int(cx, number);
                word::drop(cx, number);
            }
            _ => {
                let Type::Ref(Shape(shape)) = place.ty() else { unreachable!("these are objects") };
                let new = match kind {
                    b'{' => maps::new(cx, shape as usize, 0),
                    _ => lists::with_room(cx, shape as usize, 0).map_or(Ref::NONE, List::object),
                };
                if new.is_none() {
                    return Err(Stop::Failure(Failure::OutOfMemory));
                }
                assert!(place.put_object(cx, new), "it was made for this type");
                self.is_new = true;
                let missing = if self.wanted[wanted] == b'<' { head(self.wanted, wanted).0 } else { 0 };
                open.push((new, wanted, missing));
            }
        }
        Ok(())
    }

    /// The index of the type for this kind of value among those that can be here.
    fn find(&self, wanted: usize, kind: u8) -> Option<usize> {
        let wanted = meant(self.wanted, wanted);
        match self.wanted[wanted] {
            b'(' => {
                let mut at = wanted + 1;
                while self.wanted[at] != b')' {
                    if let Some(found) = self.find(at, kind) {
                        return Some(found);
                    }
                    at = after(self.wanted, at);
                }
                None
            }
            b'<' if kind == b'{' => Some(wanted),
            letter => (letter == kind).then_some(wanted),
        }
    }

    fn string(&mut self, cx: &mut Context) -> Read<Ref> {
        let (text, bytes, start) = (self.text, self.text.as_bytes(), self.at);
        let mut from = start + 1;
        let mut changed = String::new();
        loop {
            let ends = |&byte: &u8| byte < b' ' || byte == b'"' || byte == b'\\';
            let Some(size) = bytes[from..].iter().position(ends) else {
                return Err(Stop::Wrong(Wrong::Unterminated, start));
            };
            let (part, at) = (&text[from..from + size], from + size);
            match bytes[at] {
                b'"' => {
                    self.at = at + 1;
                    return Ok(text::new(cx, &[&changed, part]));
                }
                b'\\' => {}
                _ => return Err(Stop::Wrong(Wrong::Control, at)),
            }
            changed += part;
            let Some(&letter) = bytes.get(at + 1) else {
                return Err(Stop::Wrong(Wrong::Unterminated, start));
            };
            if letter != b'u' {
                let Some(short) = SHORT.iter().find(|short| short.0 == letter) else {
                    return Err(Stop::Wrong(Wrong::Escape, at));
                };
                changed.push(short.1);
                from = at + 2;
                continue;
            }
            let unit = self.unit(at)?;
            from = at + 6;
            let low = |unit: u32| (0xDC00..0xE000).contains(&unit);
            let mut code = unit;
            if (0xD800..0xDC00).contains(&unit) && bytes[from..].starts_with(b"\\u") {
                let second = self.unit(from)?;
                if low(second) {
                    code = 0x10000 + ((unit - 0xD800) << 10) + (second - 0xDC00);
                    from += 6;
                }
            }
            changed.push(char::from_u32(code).ok_or(Stop::Half(at))?);
        }
    }

    /// The number in `\u12ab`.
    fn unit(&self, at: usize) -> Read<u32> {
        let digits = self.text.as_bytes().get(at + 2..at + 6);
        let value =
            |digits: &[u8]| digits.iter().try_fold(0, |all, &digit| Some(all * 16 + (digit as char).to_digit(16)?));
        digits.and_then(value).ok_or(Stop::Wrong(Wrong::Number, at + 1))
    }
}

/// The size of the number at the start of a text, or 0, and whether it is a float.
fn number(text: &[u8]) -> (usize, bool) {
    let digits = |at: usize| text[at.min(text.len())..].iter().take_while(|byte| byte.is_ascii_digit()).count();
    let start = text.starts_with(b"-") as usize;
    let mut size = match text.get(start) {
        Some(b'0') => start + 1,
        Some(b'1'..=b'9') => start + digits(start),
        _ => return (0, false),
    };
    let whole = size;
    if text.get(size) == Some(&b'.') && digits(size + 1) > 0 {
        size += 1 + digits(size + 1);
    }
    if let Some(b'e' | b'E') = text.get(size) {
        let sign = matches!(text.get(size + 1), Some(b'+' | b'-')) as usize;
        let count = digits(size + 1 + sign);
        size += if count > 0 { 1 + sign + count } else { 0 };
    }
    (size, size > whole)
}

/// The value of a written int.
fn whole(cx: &mut Context, written: &str) -> Read<Word> {
    let digits = written.strip_prefix('-').unwrap_or(written);
    match written.parse() {
        Ok(number) => Ok(word::new(cx, number)),
        // A text that isn't JSON raises another exception.
        Err(_) if digits.len() > cx.most_digits() => Err(Stop::Failure(Failure::NotCaught)),
        Err(_) => Ok(word::from_limbs(cx, &limbs::parse(digits.as_bytes(), 10), digits.len() < written.len())),
    }
}

/// A place for one more item at the end of a list.
fn new_item(cx: &mut Context, list: Ref) -> Read<NewPlace> {
    let list = List::of(cx, list).expect("its type says that it is one");
    lists::blank(cx, list).ok_or(Stop::Failure(Failure::OutOfMemory))
}

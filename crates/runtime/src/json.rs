//! `json.dumps` and `json.loads`. The compiler makes sure that everything in a value can be
//! written, and passes the types that a text has to contain.
//!
//! Both work with values that are nested as deeply as memory allows, so nothing here is recursive.

mod reading;
mod waiting;

pub use reading::{enter, parts, read};
pub use waiting::{Unfinished, ends, fails, goes_on, starts, take};

use crate::contents::{Wanted, compare};
use crate::digits::write_whole;
use crate::floats::write_float;
use crate::hooks::{self, Plain};
use crate::objects::Ref;
use crate::text::{self, Text};
use crate::values::{Fields, Parts, Place, Value};
use crate::word::Whole;
use crate::{Context, bytes, errors, maps, objects, sorting};
use alloc::{collections::BTreeSet, format, string::String, vec::Vec};
use core::cmp::Ordering;
use core::mem::take as taken;
use typhon_abi::layout::FUNCTION;
use typhon_abi::{Failure, Layout, Type};

/// The bits of `how`, as `json.py` sets them.
const ONLY_ASCII: i64 = 1;
const ANY_FLOAT: i64 = 2;
const IN_ORDER: i64 = 4;
const IN_LINES: i64 = 8;
const SKIP_KEYS: i64 = 16;
/// A value in itself is an endless recursion instead of a wrong value.
const ANY_CIRCLE: i64 = 32;
/// The program says what stands for an object that has no form in JSON.
const WAITS: i64 = 64;
const IN_PIECES: i64 = 128;

/// How deeply the program can replace what it gave for another object. Python's stack is used up
/// before that.
const DEEPEST: usize = 200_000;

/// What is written, except for the value.
#[derive(Clone, Copy)]
pub struct Style<'t> {
    how: i64,
    indent: &'t str,
    comma: &'t str,
    colon: &'t str,
    /// The classes that can be written: for each one a space, the number of its shape, and `t` for
    /// a named tuple, `b` for a class below a built-in type, `e` for an enum with texts or numbers,
    /// `o` for one whose members have an order of their own, `w` for one that only `JSONEncoder`
    /// writes, or `?` for one that isn't supported yet.
    classes: &'t str,
}

impl<'t> Style<'t> {
    pub fn new(how: i64, [indent, comma, colon, classes]: [&'t Text; 4]) -> Style<'t> {
        Style { how, indent: indent.str(), comma: comma.str(), colon: colon.str(), classes: classes.str() }
    }

    fn has(&self, option: i64) -> bool {
        self.how & option != 0
    }
}

/// Something that has begun, and isn't written completely.
enum Level<'p> {
    Inside {
        parts: Parts<'p>,
        /// The object that has these parts, or `None` for a value inside of another one.
        object: Ref,
        /// What the parts are in. It is another object if the program can change the first one.
        copy: Ref,
        is_first: bool,
    },
    /// An object that the program has replaced.
    Replaced(Ref),
}

/// The text up to now, and what is still open.
#[derive(Default)]
struct Written<'p> {
    out: Vec<u8>,
    /// Where the pieces end that Python's `iterencode` gives.
    cuts: Vec<usize>,
    open: Vec<Level<'p>>,
    /// How many of the levels have brackets.
    depth: usize,
    /// The addresses of the open objects, for a program that says what stands for others: it can
    /// also print them, which marks the objects themselves.
    marked: BTreeSet<usize>,
}

struct Writer<'t, 'p> {
    style: Style<'t>,
    written: Written<'p>,
}

/// Writes the only item of a list as text.
pub fn write(cx: &mut Context, list: Ref, how: i64, indent: Text, comma: Text, colon: Text, classes: Text) -> Ref {
    let style = Style::new(how, [&indent, &comma, &colon, &classes]);
    let mut writer = Writer { style, written: Written::default() };
    let place = Parts::of(cx, list).next(cx).expect("it has one item");
    let result = writer.all(cx, place);
    writer.written.close(cx, how);
    match result {
        Ok(_) => text::of_bytes(cx, &writer.written.out),
        Err((failure, message)) => {
            cx.unfinished().rest = writer.written.out;
            cx.fail_with(failure, message);
            Ref::NONE
        }
    }
}

/// What was written before the last failure.
pub fn rest(cx: &mut Context) -> Ref {
    let rest = taken(&mut cx.unfinished().rest);
    text::of_bytes(cx, &rest)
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

impl Written<'_> {
    /// Forgets what is open.
    fn close(&mut self, cx: &mut Context, how: i64) {
        while self.leave(cx, how) {}
    }

    /// Forgets the innermost level. Only a program that says what stands for others can change
    /// what is written, so only then the levels own their objects.
    fn leave(&mut self, cx: &mut Context, how: i64) -> bool {
        let (object, copy) = match self.open.pop() {
            Some(Level::Inside { object, copy, .. }) => (object, copy),
            Some(Level::Replaced(object)) => (object, Ref::NONE),
            None => return false,
        };
        if how & WAITS != 0 {
            self.marked.remove(&object.address());
            objects::drop(cx, object);
            objects::drop(cx, copy);
        } else if !object.is_none() {
            object.close();
        }
        true
    }

    fn cut(&mut self, style: &Style) {
        if style.has(IN_PIECES) {
            self.cuts.push(self.out.len());
        }
    }
}

impl<'p> Writer<'_, 'p> {
    /// Writes a value, and then everything that is still open. Returns the place of an object that
    /// the program has to replace.
    fn all(&mut self, cx: &mut Context, first: Place<'p>) -> Result<Option<Place<'p>>, Problem> {
        let mut next = Some(first);
        loop {
            if let Some(place) = next
                && let Some(waiting) = self.value(cx, place)?
            {
                return Ok(Some(waiting));
            }
            let Some(level) = self.written.open.last_mut() else { return Ok(None) };
            let Level::Inside { parts, .. } = level else {
                self.written.leave(cx, self.style.how);
                next = None;
                continue;
            };
            let is_dict = parts.shape().is_dict();
            next = parts.next(cx);
            let Some(place) = next else {
                self.end(cx, is_dict);
                continue;
            };
            if !is_dict {
                self.separate();
                continue;
            }
            next = parts.next(cx);
            if !self.key(cx, place)? {
                next = None;
            }
        }
    }

    /// Writes the end of a list or a dictionary.
    fn end(&mut self, cx: &mut Context, is_dict: bool) {
        self.written.depth -= 1;
        if let Some(Level::Inside { is_first: false, .. }) = self.written.open.last()
            && self.style.has(IN_LINES)
        {
            self.line();
            self.written.cut(&self.style);
        }
        self.written.out.push(if is_dict { b'}' } else { b']' });
        self.written.cut(&self.style);
        self.written.leave(cx, self.style.how);
    }

    /// Writes what comes before an item. Returns whether it is something.
    fn separate(&mut self) -> bool {
        let Some(Level::Inside { is_first, .. }) = self.written.open.last_mut() else { return false };
        let is_first = core::mem::replace(is_first, false);
        if !is_first {
            self.written.out.extend(self.style.comma.as_bytes());
        }
        self.line();
        !is_first || self.style.has(IN_LINES)
    }

    fn line(&mut self) {
        if self.style.has(IN_LINES) {
            self.written.out.push(b'\n');
            (0..self.written.depth).for_each(|_| self.written.out.extend(self.style.indent.as_bytes()));
        }
    }

    /// Writes a value, or its start if it has parts. Returns its place if it has no form in JSON.
    fn value(&mut self, cx: &mut Context, place: Place<'p>) -> Result<Option<Place<'p>>, Problem> {
        let (object, fields) = match place.value(cx) {
            Some(Value::Fields(fields)) => (Ref::NONE, Some(fields)),
            Some(Value::Object(object)) => (object, Fields::of(cx, object)),
            _ => {
                self.plain(cx, place)?;
                self.written.cut(&self.style);
                return Ok(None);
            }
        };
        if let Some(first) = fields.and_then(|fields| self.based(cx, fields)) {
            return Ok(self.value(cx, first)?.map(|_| place));
        }
        if fields.is_some_and(|fields| self.is_member(fields)) {
            self.member(cx, place, false)?;
            return Ok(None);
        }
        // In a list, what comes before such a value is a piece of its own.
        if let Some(Level::Inside { parts, .. }) = self.written.open.last()
            && !parts.shape().is_dict()
        {
            self.written.cut(&self.style);
        }
        let shape = fields.map_or_else(|| object.shape_number(), Fields::shape_number);
        if !self.has_form(cx, shape)? {
            if self.style.has(WAITS) {
                return Ok(Some(place));
            }
            let message = format!("Object of type {} is not JSON serializable", name_of(cx, shape));
            return Err((Failure::WrongType, message));
        }
        self.start(cx, object, fields).map(|()| None)
    }

    /// Writes the start of something with parts.
    fn start(&mut self, cx: &mut Context, object: Ref, fields: Option<Fields<'p>>) -> Result<(), Problem> {
        let mut copy = Ref::NONE;
        if self.style.has(WAITS) {
            copy = match fields {
                Some(fields) if object.is_none() => fields.copied(cx),
                _ if cx.shapes()[object.shape_number()].is_dict() => maps::copy(cx, object),
                _ => Ref::NONE,
            };
        }
        let parts = match fields {
            _ if !copy.is_none() => Parts::of(cx, copy),
            Some(fields) if object.is_none() => Parts::inside(cx, fields),
            _ => Parts::of(cx, object),
        };
        let is_dict = parts.shape().is_dict();
        if parts.count() == 0 {
            objects::drop(cx, copy);
            self.written.out.extend(if is_dict { b"{}" } else { b"[]" });
            self.written.cut(&self.style);
            return Ok(());
        }
        if let Err(problem) = self.mark(object) {
            objects::drop(cx, copy);
            return Err(problem);
        }
        if self.style.has(WAITS) && !object.is_none() {
            object.keep();
        }
        self.written.out.push(if is_dict { b'{' } else { b'[' });
        if is_dict {
            self.written.cut(&self.style);
        }
        self.written.depth += 1;
        self.written.open.push(Level::Inside { parts, object, copy, is_first: true });
        if is_dict && self.style.has(IN_ORDER) {
            self.sort(cx)?;
        }
        Ok(())
    }

    /// Notes that an object is being written, which fails if it already is.
    fn mark(&mut self, object: Ref) -> Result<(), Problem> {
        let is_new = match self.style.has(WAITS) {
            _ if object.is_none() => true,
            true => self.written.marked.insert(object.address()),
            false => object.open(),
        };
        is_new.then_some(()).ok_or_else(|| self.circle())
    }

    fn circle(&self) -> Problem {
        match self.style.has(ANY_CIRCLE) {
            true => (Failure::TooDeep, Failure::TooDeep.message().into()),
            false => (Failure::WrongMode, "Circular reference detected".into()),
        }
    }

    /// Writes something without parts.
    fn plain(&mut self, cx: &mut Context, place: Place) -> Result<(), Problem> {
        match place.value(cx) {
            None => self.written.out.extend(b"null"),
            Some(Value::Bool(value)) => self.written.out.extend(if value { &b"true"[..] } else { b"false" }),
            Some(Value::Float(value)) => return self.float(value),
            Some(Value::Int(Whole::Plain(value))) => {
                self.written.out.extend((value < 0).then_some(b'-'));
                let mut digits = [0; 24];
                let size = write_whole(&mut digits, value.unsigned_abs());
                self.written.out.extend(&digits[..size]);
            }
            Some(Value::Int(large)) => match large.digits(cx.most_digits()) {
                Some(digits) => self.written.out.extend(digits.as_bytes()),
                None => return Err((Failure::TooManyDigits, cx.about_digits())),
            },
            Some(Value::Text(text)) => self.text(text.str()),
            Some(Value::Fields(_) | Value::Object(_)) => unreachable!("these have parts"),
        }
        Ok(())
    }

    fn float(&mut self, value: f64) -> Result<(), Problem> {
        let mut digits = [0; 40];
        let size = write_float(&mut digits, value);
        if value.is_finite() {
            self.written.out.extend(&digits[..size]);
            return Ok(());
        }
        if !self.style.has(ANY_FLOAT) {
            let value = String::from_utf8_lossy(&digits[..size]);
            return Err((Failure::WrongMode, format!("Out of range float values are not JSON compliant: {value}")));
        }
        let word = if value.is_nan() { "NaN" } else { ["Infinity", "-Infinity"][(value < 0.0) as usize] };
        self.written.out.extend(word.as_bytes());
        Ok(())
    }

    /// How a class can be written.
    fn form(&self, shape: usize) -> Option<&[u8]> {
        form(self.style.classes, shape)
    }

    /// What an object of a class below a built-in type stands for.
    fn based(&self, cx: &mut Context, fields: Fields<'p>) -> Option<Place<'p>> {
        self.form(fields.shape_number()).filter(|&form| form == b"b").and_then(|_| fields.first(cx))
    }

    fn is_member(&self, fields: Fields) -> bool {
        matches!(self.form(fields.shape_number()), Some(b"e" | b"o"))
    }

    /// Writes the text or the number that a member of an enum is.
    fn member(&mut self, cx: &mut Context, place: Place, is_key: bool) -> Result<(), Problem> {
        let plain = hooks::plain(cx, place).expect("the compiler registers the function for that");
        let result = match (&plain, is_key) {
            (Plain::Real(number), _) if !number.is_finite() && !self.style.has(ANY_FLOAT) => {
                let what = "a member that is no finite number, with `allow_nan=False`, is not supported yet";
                Err((Failure::NotYet, what.into()))
            }
            (_, true) => self.key(cx, plain.place()).map(|_| ()),
            (_, false) => self.plain(cx, plain.place()).map(|()| self.written.cut(&self.style)),
        };
        plain.drop(cx);
        result
    }

    /// Whether a value with parts can be written. The compiler has already checked this for all types
    /// except `Any`.
    fn has_form(&self, cx: &mut Context, shape: usize) -> Result<bool, Problem> {
        Ok(match &cx.shapes()[shape].layout {
            Layout::Class { .. } => match self.form(shape) {
                Some(b"w") if self.style.has(WAITS) => false,
                Some(b"?" | b"w") => {
                    let message = format!("writing `{}` as JSON is not supported yet", name_of(cx, shape));
                    return Err((Failure::NotYet, message));
                }
                form => form == Some(b"t"),
            },
            Layout::Set(_) => false,
            layout => !bytes::is_it(layout),
        })
    }

    /// Writes a key and what comes around it. The key is always a text in JSON, even for a number.
    /// Returns `false` if it is left out.
    fn key(&mut self, cx: &mut Context, place: Place) -> Result<bool, Problem> {
        let (object, fields) = match place.value(cx) {
            Some(Value::Fields(fields)) => (Ref::NONE, Some(fields)),
            Some(Value::Object(object)) => (object, Fields::of(cx, object)),
            value => {
                let is_text = matches!(value, Some(Value::Text(_)));
                let start = self.written.out.len();
                if self.separate() {
                    self.written.cut(&self.style);
                }
                self.written.out.extend((!is_text).then_some(b'"'));
                if let Err(problem) = self.plain(cx, place) {
                    self.written.out.truncate(start);
                    self.written.cuts.retain(|&cut| cut <= start);
                    return Err(problem);
                }
                self.written.out.extend((!is_text).then_some(b'"'));
                self.written.cut(&self.style);
                self.written.out.extend(self.style.colon.as_bytes());
                self.written.cut(&self.style);
                return Ok(true);
            }
        };
        if let Some(first) = fields.and_then(|fields| self.based(cx, fields)) {
            return self.key(cx, first);
        }
        if fields.is_some_and(|fields| self.is_member(fields)) {
            self.member(cx, place, true)?;
            return Ok(true);
        }
        if self.style.has(SKIP_KEYS) {
            return Ok(false);
        }
        let shape = fields.map_or_else(|| object.shape_number(), Fields::shape_number);
        let message = format!("keys must be str, int, float, bool or None, not {}", name_of(cx, shape));
        Err((Failure::WrongType, message))
    }

    fn text(&mut self, text: &str) {
        let only_ascii = self.style.has(ONLY_ASCII);
        self.written.out.push(b'"');
        let mut rest = text;
        let is_special = |&byte: &u8| byte < b' ' || byte == b'"' || byte == b'\\' || only_ascii && byte > b'~';
        while let Some(at) = rest.as_bytes().iter().position(is_special) {
            self.written.out.extend(&rest.as_bytes()[..at]);
            let letter = rest[at..].chars().next().expect("it was found there");
            rest = &rest[at + letter.len_utf8()..];
            let short = SHORT.iter().find(|short| short.1 == letter);
            if let Some(&(short, _)) = short {
                self.written.out.extend([b'\\', short]);
                continue;
            }
            for unit in letter.encode_utf16(&mut [0; 2]) {
                let digit = |place: u16| b"0123456789abcdef"[(*unit >> place & 15) as usize];
                self.written.out.extend([b'\\', b'u', digit(12), digit(8), digit(4), digit(0)]);
            }
        }
        self.written.out.extend(rest.as_bytes());
        self.written.out.push(b'"');
    }

    /// Puts the entries of the innermost dictionary in the order of their keys.
    fn sort(&mut self, cx: &mut Context) -> Result<(), Problem> {
        let Some(Level::Inside { parts, .. }) = self.written.open.last_mut() else { return Ok(()) };
        let entries = parts.entries().to_vec();
        // What the members of enums among the keys stand for.
        let plain: Vec<Option<Plain>> = entries
            .iter()
            .map(|&entry| {
                let fields = match parts.key(entry).value(cx) {
                    Some(Value::Object(object)) => Fields::of(cx, object),
                    Some(Value::Fields(fields)) => Some(fields),
                    _ => None,
                };
                let is_plain =
                    fields.is_some_and(|fields| form(self.style.classes, fields.shape_number()) == Some(b"e"));
                if is_plain { hooks::plain(cx, parts.key(entry)) } else { None }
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
            true => Ok(()),
            false => Err((Failure::NotYet, "sorting keys of several types, or NaN".into())),
        }
    }
}

/// How a class can be written, from the text with all of them.
fn form(classes: &str, shape: usize) -> Option<&[u8]> {
    let mut form = [0; 24];
    let size = write_whole(&mut form, shape as u64);
    let number = &form[..size];
    classes.as_bytes().split(|&byte| byte == b' ').find_map(|class| {
        class.strip_prefix(number).filter(|rest| rest.first().is_some_and(|byte| !byte.is_ascii_digit()))
    })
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

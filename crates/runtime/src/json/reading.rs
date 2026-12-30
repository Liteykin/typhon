//! `json.loads`: reads into the types that the compiler asks for, or takes the text apart for a
//! program that makes its own objects from it.

use super::SHORT;
use crate::lists::{self, List};
use crate::objects::{self, Ref};
use crate::text::{self, Text, characters};
use crate::values::{NewPlace, Opened};
use crate::word::{self, Word};
use crate::{Context, exports, limbs, maps};
use alloc::{format, string::String, vec, vec::Vec};
use typhon_abi::{Failure, Layout, Shape, Type};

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
    /// Whether a string can't have control characters.
    is_strict: bool,
    /// Where the last key is, with its quotes.
    key: (usize, usize),
}

/// What a text consists of, by number, as `json.py` knows it. The ones that aren't here are the words
/// of [`WORDS`].
const INT: i64 = 6;
const FLOAT: i64 = 7;
const TEXT: i64 = 8;
const KEY: i64 = 9;
/// The brackets. The one that ends a list or a dictionary comes after the one that starts it.
const LIST: i64 = 10;
const DICT: i64 = 12;

/// The words that stand for a value, with the letter of its type.
const WORDS: [(&str, u8, f64); 6] = [
    ("null", b'n', 0.0),
    ("true", b'b', 1.0),
    ("false", b'b', 0.0),
    ("NaN", b'f', f64::NAN),
    ("Infinity", b'f', f64::INFINITY),
    ("-Infinity", b'f', -f64::INFINITY),
];

/// What [`parts`] returns instead of the number of a message if there is nothing wrong.
const NOTHING: i64 = 15;

/// Takes the value apart that starts at the character with an index: adds what it consists of to a
/// list, and the texts, the keys and the written numbers to another one. Returns 16 times the index
/// of the character where it ends, or where something is wrong, plus the number of the message.
pub fn parts(cx: &mut Context, text: Text, start: i64, is_strict: i64, kinds: List, texts: List) -> i64 {
    let text = text.str();
    let count = characters(text);
    let start = usize::try_from(start).unwrap_or(usize::MAX);
    let at =
        if start < count { text.char_indices().nth(start).map_or(text.len(), |found| found.0) } else { text.len() };
    let mut reader = Reader { text, at, wanted: b"", is_new: false, is_strict: is_strict != 0, key: (0, 0) };
    let place = |at: usize| if start > count { start } else { characters(&text[..at]) };
    match reader.parts(cx, kinds, texts) {
        Ok(()) => place(reader.at) as i64 * 16 + NOTHING,
        Err(Stop::Wrong(wrong, at)) => (place(at) * 16 + wrong as usize) as i64,
        Err(Stop::Failure(failure)) => cx.fail(failure),
        Err(Stop::Half(at)) => half(cx, place(at)),
        Err(Stop::Other(..) | Stop::Unknown(..) | Stop::Missing(..)) => unreachable!("there are no types here"),
    }
}

/// Python has texts with half of a pair, which aren't UTF-8.
fn half(cx: &mut Context, at: usize) -> i64 {
    cx.fail_with(Failure::NotYet, format!("half of a surrogate pair in JSON (char {at})"));
    0
}

/// Reads a value, and adds it to a list. Returns -1, or the error in the text: 16 times the index
/// of the character, plus the number of the message.
pub fn read(cx: &mut Context, text: Text, list: Ref, wanted: Text) -> i64 {
    let wanted = wanted.str().as_bytes();
    let mut reader = Reader { text: text.str(), at: 0, wanted, is_new: false, is_strict: true, key: (0, 0) };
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
        Err(Stop::Half(at)) => half(cx, place(at)),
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

    /// Adds everything that a value consists of to the two lists.
    fn parts(&mut self, cx: &mut Context, kinds: List, texts: List) -> Read<()> {
        // For each open bracket, whether it is one of a dictionary.
        let mut open: Vec<bool> = vec![];
        self.part(cx, (kinds, texts), &mut open)?;
        while let Some(&is_dict) = open.last() {
            let (kind, end) = if is_dict { (DICT, b'}') } else { (LIST, b']') };
            let is_first = core::mem::take(&mut self.is_new);
            let mut next = self.go_on();
            if next == Some(end) {
                self.at += 1;
                open.pop();
                note(cx, kinds, kind + 1)?;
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
                    let last = if is_dict { Wrong::LastInObject } else { Wrong::LastInList };
                    return Err(Stop::Wrong(last, comma));
                }
            }
            if is_dict {
                if next != Some(b'"') {
                    return Err(Stop::Wrong(Wrong::Key, self.at));
                }
                let key = self.string(cx)?;
                add(cx, (kinds, texts), KEY, key)?;
                if self.go_on() != Some(b':') {
                    return Err(Stop::Wrong(Wrong::Colon, self.at));
                }
                self.at += 1;
                self.go_on();
            }
            self.part(cx, (kinds, texts), &mut open)?;
        }
        Ok(())
    }

    /// Adds a value without parts, or the start of another one.
    fn part(&mut self, cx: &mut Context, to: (List, List), open: &mut Vec<bool>) -> Read<()> {
        let (start, rest) = (self.at, &self.text.as_bytes()[self.at..]);
        if let Some(word) = WORDS.iter().position(|word| rest.starts_with(word.0.as_bytes())) {
            self.at += WORDS[word].0.len();
            return note(cx, to.0, word as i64);
        }
        match rest.first() {
            Some(b'"') => {
                let text = self.string(cx)?;
                add(cx, to, TEXT, text)
            }
            Some(&bracket @ (b'[' | b'{')) => {
                self.at += 1;
                self.is_new = true;
                open.push(bracket == b'{');
                note(cx, to.0, if bracket == b'{' { DICT } else { LIST })
            }
            _ => match number(rest) {
                (0, _) => Err(Stop::Wrong(Wrong::Value, start)),
                (size, is_float) => {
                    self.at += size;
                    let written = text::new(cx, &[&self.text[start..self.at]]);
                    add(cx, to, if is_float { FLOAT } else { INT }, written)
                }
            },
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
        let word = WORDS.into_iter().find(|word| rest.starts_with(word.0.as_bytes()));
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
                _ if self.is_strict => return Err(Stop::Wrong(Wrong::Control, at)),
                _ => {
                    changed += &text[from..at + 1];
                    from = at + 1;
                    continue;
                }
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

fn note(cx: &mut Context, kinds: List, kind: i64) -> Read<()> {
    lists::push_int(cx, kinds, kind).then_some(()).ok_or(Stop::Failure(Failure::OutOfMemory))
}

/// Adds a text and what it is.
fn add(cx: &mut Context, (kinds, texts): (List, List), kind: i64, text: Ref) -> Read<()> {
    note(cx, kinds, kind)?;
    lists::push_text(cx, texts, Text::of(text)).then_some(()).ok_or(Stop::Failure(Failure::OutOfMemory))
}

/// A place for one more item at the end of a list.
fn new_item(cx: &mut Context, list: Ref) -> Read<NewPlace> {
    let list = List::of(cx, list).expect("its type says that it is one");
    lists::blank(cx, list).ok_or(Stop::Failure(Failure::OutOfMemory))
}

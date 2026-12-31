//! `reprlib.Repr`, which writes a value with only some of its parts, and only the start and the end
//! of long texts.

use crate::contents::{self, Wanted, compare};
use crate::objects::Ref;
use crate::text::{self, Text};
use crate::values::{Fields, Parts, Place, Value};
use crate::word::Whole;
use crate::{Context, bytes, errors, sorting};
use alloc::{vec, vec::Vec};
use core::cmp::Ordering;
use typhon_abi::{Failure, Layout};

/// The limits, in the order in which `reprlib.py` gives them. The first one is the level to start at.
const TUPLE: usize = 1;
const LIST: usize = 2;
const DICT: usize = 3;
const SET: usize = 4;
const FROZEN: usize = 5;
const DEQUE: usize = 6;
const TEXT: usize = 7;
const INT: usize = 8;
const OTHER: usize = 9;
const LEVEL: usize = 10;

struct Writer<'t> {
    limits: [i64; 11],
    fill: &'t str,
    /// What stands before each part for each level, if they are below each other.
    indent: Option<&'t str>,
}

/// The text for the only item of a list. The limits are numbers with spaces between them, and
/// `indent` starts with a letter if there is one.
pub fn write(cx: &mut Context, list: Ref, limits: Text, fill: Text, indent: Text) -> Ref {
    let mut numbers = limits.str().split(' ').map(|number| number.parse().expect("they are numbers"));
    let limits = core::array::from_fn(|_| numbers.next().expect("there is one for each kind"));
    let writer = Writer { limits, fill: fill.str(), indent: indent.str().get(1..) };
    let kept = cx.set_aside();
    let place = Parts::of(cx, list).next(cx).expect("it has one item");
    let out = writer.value(cx, place, limits[0]);
    cx.take_up(kept);
    match out {
        Some(out) => text::of_bytes(cx, &out),
        None => Ref::NONE,
    }
}

// The functions here return `None` after a failure, which is in the context.
impl Writer<'_> {
    fn value(&self, cx: &mut Context, place: Place, level: i64) -> Option<Vec<u8>> {
        let (parts, fields) = match place.value(cx) {
            Some(Value::Int(_)) => return Some(self.cut(written(cx, place)?, self.limits[INT])),
            Some(Value::Text(text)) => return Some(self.text(cx, text.str())),
            Some(Value::Object(object)) if bytes::in_object(cx, object).is_none() => {
                (Parts::of(cx, object), Fields::of(cx, object))
            }
            Some(Value::Fields(fields)) => (Parts::inside(cx, fields), Some(fields)),
            _ => return Some(self.cut(written(cx, place)?, self.limits[OTHER])),
        };
        match &parts.shape().layout {
            Layout::List(_) => self.items(cx, parts, level, LIST, ["[", "]"]),
            Layout::Tuple(_) | Layout::Row(_) => self.items(cx, parts, level, TUPLE, ["(", ")"]),
            Layout::Set(_) if parts.count() == 0 => Some(b"set()".to_vec()),
            Layout::Set(_) => self.items(cx, parts, level, SET, ["{", "}"]),
            Layout::Dict(..) => self.entries(cx, parts, level),
            Layout::Class { name, .. } => match errors::short(name) {
                "frozenset" => {
                    let items = fields.and_then(|fields| fields.first(cx)).and_then(|place| place.value(cx));
                    let Some(Value::Object(items)) = items else { unreachable!("they are in a set") };
                    let items = Parts::of(cx, items);
                    if items.count() == 0 {
                        return Some(b"frozenset()".to_vec());
                    }
                    self.items(cx, items, level, FROZEN, ["frozenset({", "})"])
                }
                "deque" => self.ring(cx, fields.expect("it has attributes"), level),
                "array" => {
                    let what = "shortening the text of a value with an `array` in it is not supported yet";
                    cx.fail_with(Failure::NotYet, what.into());
                    None
                }
                _ => Some(self.cut(written(cx, place)?, self.limits[OTHER])),
            },
            _ => Some(self.cut(written(cx, place)?, self.limits[OTHER])),
        }
    }

    fn items(&self, cx: &mut Context, mut parts: Parts, level: i64, kind: usize, ends: [&str; 2]) -> Option<Vec<u8>> {
        let places = core::iter::from_fn(|| parts.next(cx)).collect();
        self.places(cx, places, level, kind, ends)
    }

    /// The items of a `deque`, whose attributes start with its limit, the list with room for them
    /// and the numbers of the first one and the one after the last.
    fn ring(&self, cx: &mut Context, fields: Fields, level: i64) -> Option<Vec<u8>> {
        let mut attribute = |number| fields.attribute(cx, number).and_then(|place| place.value(cx));
        let Some(Value::Object(items)) = attribute(1) else { unreachable!("they are in a list") };
        let mut number = |at| match attribute(at) {
            Some(Value::Int(Whole::Plain(number))) => number,
            _ => unreachable!("it is a small number"),
        };
        let (start, stop) = (number(2), number(3));
        let mut items = Parts::of(cx, items);
        let places: Vec<Place> = core::iter::from_fn(|| items.next(cx)).collect();
        let places = (start..stop).map(|number| places[number as usize & (places.len() - 1)]).collect();
        self.places(cx, places, level, DEQUE, ["deque([", "])"])
    }

    fn places(
        &self,
        cx: &mut Context,
        mut places: Vec<Place>,
        level: i64,
        kind: usize,
        [start, end]: [&str; 2],
    ) -> Option<Vec<u8>> {
        let count = places.len();
        let mut out = start.as_bytes().to_vec();
        if level <= 0 && count > 0 {
            out.extend(self.fill.as_bytes());
        } else {
            if matches!(kind, SET | FROZEN) {
                places = sorted(cx, &places).into_iter().map(|index| places[index as usize]).collect();
            }
            let most = self.limits[kind] as usize;
            let mut pieces = vec![];
            for place in places.into_iter().take(most) {
                pieces.push(self.value(cx, place, level - 1)?);
            }
            self.join(&mut out, pieces, count > most, level);
            if count == 1 && kind == TUPLE && self.indent.is_none() {
                out.push(b',');
            }
        }
        out.extend(end.as_bytes());
        Some(out)
    }

    fn entries(&self, cx: &mut Context, mut parts: Parts, level: i64) -> Option<Vec<u8>> {
        let mut out = b"{".to_vec();
        let mut entries = vec![];
        while let (Some(key), Some(value)) = (parts.next(cx), parts.next(cx)) {
            entries.push([key, value]);
        }
        if level <= 0 && !entries.is_empty() {
            out.extend(self.fill.as_bytes());
        } else {
            let keys: Vec<Place> = entries.iter().map(|entry| entry[0]).collect();
            let most = self.limits[DICT] as usize;
            let mut pieces = vec![];
            for index in sorted(cx, &keys).into_iter().take(most) {
                let [key, value] = entries[index as usize];
                let mut piece = self.value(cx, key, level - 1)?;
                piece.extend(b": ");
                piece.extend(self.value(cx, value, level - 1)?);
                pieces.push(piece);
            }
            self.join(&mut out, pieces, entries.len() > most, level);
        }
        out.push(b'}');
        Some(out)
    }

    fn join(&self, out: &mut Vec<u8>, mut pieces: Vec<Vec<u8>>, is_cut: bool, level: i64) {
        pieces.extend(is_cut.then(|| self.fill.as_bytes().to_vec()));
        let new_line = |out: &mut Vec<u8>, indent: &str, count: i64| {
            out.push(b'\n');
            (0..count).for_each(|_| out.extend(indent.as_bytes()));
        };
        let depth = self.limits[LEVEL] - level + 1;
        let is_empty = pieces.is_empty();
        for (index, piece) in pieces.into_iter().enumerate() {
            match self.indent {
                Some(indent) => {
                    out.extend((index > 0).then_some(b','));
                    new_line(out, indent, depth);
                }
                None if index > 0 => out.extend(b", "),
                None => {}
            }
            out.extend(piece);
        }
        if let Some(indent) = self.indent.filter(|_| !is_empty) {
            out.push(b',');
            new_line(out, indent, depth - 1);
        }
    }

    fn text(&self, cx: &mut Context, text: &str) -> Vec<u8> {
        let most = self.limits[TEXT] as usize;
        let up_to = |count: usize| text.char_indices().nth(count).map_or(text.len(), |(at, _)| at);
        let whole = quoted(cx, &text[..up_to(most)]);
        if width_of(&whole) <= most {
            return whole;
        }
        let [start, end] = ends(most);
        let count = text.chars().count();
        let mut both = text.as_bytes()[..up_to(start)].to_vec();
        both.extend(&text.as_bytes()[up_to(count.saturating_sub(end))..]);
        let both = quoted(cx, core::str::from_utf8(&both).expect("both are whole letters"));
        self.without_middle(&both, most)
    }

    /// The start and the end of what is too long.
    fn cut(&self, text: Vec<u8>, most: i64) -> Vec<u8> {
        if width_of(&text) <= most as usize { text } else { self.without_middle(&text, most as usize) }
    }

    fn without_middle(&self, text: &[u8], most: usize) -> Vec<u8> {
        let text = core::str::from_utf8(text).expect("it was printed");
        let [start, end] = ends(most);
        let count = text.chars().count();
        let up_to = |count: usize| text.char_indices().nth(count).map_or(text.len(), |(at, _)| at);
        [&text[..up_to(start)], self.fill, &text[up_to(count.saturating_sub(end))..]].concat().into_bytes()
    }
}

/// How many letters are left at the start and at the end.
fn ends(most: usize) -> [usize; 2] {
    let start = most.saturating_sub(3) / 2;
    [start, most.saturating_sub(3 + start)]
}

fn width_of(text: &[u8]) -> usize {
    text.iter().filter(|&&byte| byte & 0xC0 != 0x80).count()
}

fn written(cx: &mut Context, place: Place) -> Option<Vec<u8>> {
    let written = cx.printed(|cx| contents::print_place(cx, place));
    cx.failure().is_none().then_some(written)
}

fn quoted(cx: &mut Context, text: &str) -> Vec<u8> {
    cx.printed(|cx| crate::format::write_quoted(cx, text, false))
}

/// The places in order, or as they are if Python can't compare some of them.
fn sorted(cx: &mut Context, places: &[Place]) -> Vec<u32> {
    let mut is_clear = true;
    let order = sorting::in_order(places.len(), &mut |a, b| {
        let (a, b) = (places[a as usize], places[b as usize]);
        is_clear = is_clear && cx.failure().is_none();
        match if is_clear { compare(cx, a, b, Wanted::Less) } else { Ok(None) } {
            Ok(Some(order)) => order == Ordering::Less,
            Ok(None) => {
                // NaN isn't less than anything.
                let is_number = |place: Place| matches!(place.value(cx), Some(Value::Float(_) | Value::Int(_)));
                is_clear &= [a, b].into_iter().all(is_number);
                false
            }
            Err(_) => {
                is_clear = false;
                false
            }
        }
    });
    cx.forget_failure();
    if is_clear { order } else { (0..places.len() as u32).collect() }
}

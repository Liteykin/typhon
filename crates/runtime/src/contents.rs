//! Prints and compares objects and values with everything inside of them.
//!
//! Objects can be nested as deeply as memory allows, so neither of these is recursive.

use crate::format::write_quoted;
use crate::hooks::{self, Answer};
use crate::objects::{self, Ref};
use crate::text;
use crate::values::{Parts, Place, Value};
use crate::word::Whole;
use crate::{Context, bytes, exports, keys, maps};
use alloc::{vec, vec::Vec};
use core::cmp::Ordering;
use core::mem::discriminant;
use typhon_abi::layout::{ADDRESS, Equality, FUNCTION};
use typhon_abi::{Failure, Layout};

/// The deepest nesting for comparing two objects. Objects in a cycle would never end.
const DEEPEST: usize = 1_000_000;

/// Text of up to 7 bytes that is written after a value.
const fn tail(text: &str) -> u64 {
    let (text, mut bytes, mut index) = (text.as_bytes(), [0; 8], 0);
    while index < text.len() {
        bytes[index] = text[index];
        index += 1;
    }
    bytes[7] = text.len() as u8;
    u64::from_le_bytes(bytes)
}

pub fn print(cx: &mut Context, object: Ref, after: u64) {
    let place = Place::object(&object);
    // Methods that show their objects can print, too. Their output comes before the object.
    if cx.has_hooks() && !cx.is_capturing() {
        let written = cx.printed(|cx| print_place(cx, place));
        cx.print_bytes(&written);
    } else {
        print_place(cx, place);
    }
    cx.print(after, |_| 0);
}

/// Prints an object with large ints. Python refuses to write ints with too many digits, and then
/// nothing is printed.
pub fn print_large(cx: &mut Context, object: Ref, after: u64, failure: usize) {
    let kept = cx.set_aside();
    let written = cx.printed(|cx| print_place(cx, Place::object(&object)));
    cx.take_up(kept);
    match cx.failure() {
        None => {
            cx.print_bytes(&written);
            cx.print(after, |_| 0);
        }
        Some(Failure::TooManyDigits) => cx.fail(Failure::ALL[failure]),
        Some(_) => {}
    }
}

/// Prints a value with everything inside of it.
pub fn print_place(cx: &mut Context, place: Place) {
    let mut open: Vec<Parts> = vec![];
    enter(cx, &mut open, place);
    while let Some(parts) = open.last_mut() {
        let (index, shape) = (parts.given(), parts.shape());
        let Some(place) = parts.next(cx) else {
            cx.print_bytes(match shape.layout {
                Layout::List(_) => b"]",
                Layout::Tuple(_) | Layout::Row(_) if index == 1 => b",)",
                Layout::Dict(..) | Layout::Set(_) => b"}",
                _ => b")",
            });
            if !parts.object().is_none() {
                parts.object().close();
            }
            open.pop();
            continue;
        };
        if index > 0 {
            cx.print_bytes(if shape.is_dict() && index % 2 == 1 { b": " } else { b", " });
        }
        if let Layout::Class { fields, .. } = &shape.layout {
            cx.print_bytes(fields[index].0.as_bytes());
            cx.print_bytes(b"=");
        }
        enter(cx, &mut open, place);
    }
}

/// Prints a value, or only its start if it has parts. The parts are left in `open`.
fn enter<'p>(cx: &mut Context, open: &mut Vec<Parts<'p>>, place: Place<'p>) {
    if cx.has_hooks()
        && let Some(place) = place.sure(cx)
        && let Some(text) = hooks::show(cx, place)
    {
        cx.print_bytes(text.str().as_bytes());
        return objects::drop(cx, text.object());
    }
    let parts = match place.value(cx) {
        None => return cx.print_bytes(b"None"),
        Some(Value::Float(value)) => return exports::PrintFloat(cx, value, tail("")),
        Some(Value::Bool(value)) => return exports::PrintBool(cx, value.into(), tail("")),
        Some(Value::Int(Whole::Plain(value))) => return exports::PrintInt(cx, value, tail("")),
        Some(Value::Int(Whole::Large(word))) => return exports::WordPrint(cx, word, tail("")),
        Some(Value::Text(text)) => return write_quoted(cx, text.str(), false),
        Some(Value::Fields(fields)) => Parts::inside(cx, fields),
        Some(Value::Object(object)) => {
            if let Some((data, is_array)) = bytes::in_object(cx, object) {
                cx.print_bytes(if is_array { b"bytearray(" } else { b"" });
                bytes::write(cx, data);
                return cx.print_bytes(if is_array { b")" } else { b"" });
            }
            Parts::of(cx, object)
        }
    };
    let object = parts.object();
    if let Layout::Class { name, shown: FUNCTION, .. } = &parts.shape().layout {
        // Many of them are a part of the program that nobody can write to.
        return write_address(cx, "function ", name, object.address());
    }
    let is_new = object.is_none() || object.open();
    match &parts.shape().layout {
        Layout::List(_) if !is_new => cx.print_bytes(b"[...]"),
        Layout::Tuple(_) | Layout::Row(_) if !is_new => cx.print_bytes(b"(...)"),
        Layout::Dict(..) if !is_new => cx.print_bytes(b"{...}"),
        _ if !is_new => cx.print_bytes(b"..."),
        Layout::Set(_) if parts.count() == 0 => {
            object.close();
            return cx.print_bytes(b"set()");
        }
        Layout::Dict(..) | Layout::Set(_) => cx.print_bytes(b"{"),
        Layout::List(_) => cx.print_bytes(b"["),
        Layout::Tuple(_) | Layout::Row(_) => cx.print_bytes(b"("),
        Layout::Class { name, shown: ADDRESS, .. } => {
            object.close();
            return write_address(cx, name, " object", object.address());
        }
        Layout::Class { name, .. } => {
            cx.print_bytes(name.as_bytes());
            cx.print_bytes(b"(");
        }
        Layout::Maybe(_) | Layout::Union(..) | Layout::Text => unreachable!("they have no parts to look at"),
    }
    if is_new {
        open.push(parts);
    }
}

/// `<Move object at 0x104f3a0>` or `<function move at 0x104f3a0>`
fn write_address(cx: &mut Context, first: &str, second: &str, address: usize) {
    for part in ["<", first, second, " at 0x"] {
        cx.print_bytes(part.as_bytes());
    }
    let digits = (usize::BITS - address.leading_zeros()).div_ceil(4).max(1);
    for place in (0..digits).rev() {
        cx.print_bytes(&[b"0123456789abcdef"[address >> (4 * place) & 15]]);
    }
    cx.print_bytes(b">");
}

pub fn equal(cx: &mut Context, a: Ref, b: Ref) -> i64 {
    match compare(cx, Place::object(&a), Place::object(&b), Wanted::Equality) {
        Ok(found) => (found == Some(Ordering::Equal)) as i64,
        Err(failure) => cx.fail(failure),
    }
}

/// Whether two objects are in this order, which is a `typhon_ir::Order` as a number.
pub fn in_order(cx: &mut Context, a: Ref, b: Ref, order: i64) -> i64 {
    let wanted = if order < 4 { Wanted::Less } else { Wanted::Greater };
    match compare(cx, Place::object(&a), Place::object(&b), wanted) {
        Ok(found) => found.is_some_and(|found| match order {
            2 => found.is_lt(),
            3 => found.is_le(),
            4 => found.is_gt(),
            _ => found.is_ge(),
        }) as i64,
        Err(failure) => cx.fail(failure),
    }
}

/// The question about two values.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    Equality,
    /// Whether the first value comes before the second one, or after it. Both give the order, but
    /// some objects only have a method for one of these questions.
    Less,
    Greater,
}

/// Compares two objects or values with everything inside of them. The result is `None` if they
/// differ, but neither of them comes first.
pub fn compare(cx: &mut Context, a: Place, b: Place, wanted: Wanted) -> Result<Option<Ordering>, Failure> {
    if wanted == Wanted::Equality
        && cx.large == 0
        && a.is_small()
        && b.is_small()
        && let Some(are_same) = keys::are_same(cx, a, b)
    {
        return Ok(are_same.then_some(Ordering::Equal));
    }
    compare_long(cx, a, b, wanted)
}

/// The same, one step after the other.
pub fn compare_long(cx: &mut Context, a: Place, b: Place, wanted: Wanted) -> Result<Option<Ordering>, Failure> {
    // In a list, Python treats an object as equal to itself, even NaN. Values don't have an
    // identity here, so if both sides have NaN at the same place, only another difference can give
    // an answer.
    let mut unclear = false;
    let mut open: Vec<(Parts, Parts)> = vec![];
    let (mut a, mut b, mut inside) = (a, b, false);
    loop {
        match step(cx, a, b, (inside, !open.is_empty()), wanted) {
            Step::Is(Some(Ordering::Equal)) => {}
            Step::Is(other) => return Ok(other),
            Step::Unclear if wanted != Wanted::Equality => return Err(Failure::NanInList),
            Step::Unclear => unclear = true,
            Step::Open(..) if open.len() >= DEEPEST => return Err(Failure::Recursion),
            Step::Open(a, b) => open.push((a, b)),
            Step::Fails(failure) => return Err(failure),
        }
        // The next pair of parts.
        loop {
            let Some((left, right)) = open.last_mut() else {
                return if unclear { Err(Failure::NanInList) } else { Ok(Some(Ordering::Equal)) };
            };
            inside = match left.shape().layout {
                // Python orders these like tuples, but compares each attribute by itself.
                Layout::Class { equality, .. } => {
                    wanted != Wanted::Equality || matches!(equality, Equality::Copies | Equality::Tuple)
                }
                _ => true,
            };
            match (left.next(cx), right.next(cx)) {
                (Some(x), Some(y)) if are_same_ints(x, y) => {}
                (Some(x), Some(y)) => {
                    (a, b) = (x, y);
                    break;
                }
                (None, None) => _ = open.pop(),
                (None, Some(_)) => return Ok(Some(Ordering::Less)),
                (Some(_), None) => return Ok(Some(Ordering::Greater)),
            }
        }
    }
}

/// Whether two parts are the same `int`, which is the quickest test.
fn are_same_ints(a: Place, b: Place) -> bool {
    a.plain_int().is_some_and(|a| b.plain_int() == Some(a))
}

enum Step<'s> {
    Is(Option<Ordering>),
    /// Both numbers are NaN.
    Unclear,
    Fails(Failure),
    /// The answer depends on their parts.
    Open(Parts<'s>, Parts<'s>),
}

/// A number of any type.
enum Number {
    Int(Whole),
    Float(f64),
}

impl Number {
    fn of(value: Value) -> Option<Number> {
        Some(match value {
            Value::Bool(value) => Number::Int(Whole::Plain(value.into())),
            Value::Int(value) => Number::Int(value),
            Value::Float(value) => Number::Float(value),
            _ => return None,
        })
    }
}

/// Compares a member of an enum or a named tuple with something of another type.
fn step_plain<'s>(cx: &mut Context, a: Place, b: Place, wanted: Wanted) -> Option<Step<'s>> {
    Some(match hooks::compared_plain(cx, a, b, wanted)? {
        Ok(order) => Step::Is(order),
        Err(Failure::NanInList) => Step::Unclear,
        Err(failure) => Step::Fails(failure),
    })
}

/// Compares two values as far as that is possible without looking at their parts.
fn step<'p>(cx: &mut Context, a: Place<'p>, b: Place<'p>, (inside, is_part): (bool, bool), wanted: Wanted) -> Step<'p> {
    if cx.has_hooks() {
        if let Some(step) = step_plain(cx, a, b, wanted) {
            return step;
        }
        // A search for an object finds the same object without calling its methods.
        match hooks::compared(cx, a, b, inside || !is_part, wanted, is_part) {
            Answer::Nobody => {}
            Answer::Is(order) => return Step::Is(order),
            Answer::Unclear => return Step::Unclear,
            Answer::Fails(failure) => return Step::Fails(failure),
        }
    }
    let (a, b) = match (a.value(cx), b.value(cx)) {
        (Some(a), Some(b)) => (a, b),
        (a, b) => return Step::Is((a.is_none() && b.is_none()).then_some(Ordering::Equal)),
    };
    let (x, mut y) = match (a, b) {
        (Value::Text(a), Value::Text(b)) if a == b => return Step::Is(Some(Ordering::Equal)),
        (Value::Text(a), Value::Text(b)) => return Step::Is(Some(text::order(a, b))),
        (Value::Object(a), Value::Object(b)) if a == b => return Step::Is(Some(Ordering::Equal)),
        (Value::Object(a), Value::Object(b)) => match (bytes::in_object(cx, a), bytes::in_object(cx, b)) {
            (Some((a, _)), Some((b, _))) => return Step::Is(Some(a.cmp(b))),
            (None, None) => (Parts::of(cx, a), Parts::of(cx, b)),
            _ => return Step::Is(None),
        },
        (Value::Object(a), Value::Fields(b)) => (Parts::of(cx, a), Parts::inside(cx, b)),
        (Value::Fields(a), Value::Object(b)) => (Parts::inside(cx, a), Parts::of(cx, b)),
        (Value::Fields(a), Value::Fields(b)) => (Parts::inside(cx, a), Parts::inside(cx, b)),
        _ => {
            let (Some(a), Some(b)) = (Number::of(a), Number::of(b)) else { return Step::Is(None) };
            return Step::Is(match (a, b) {
                (Number::Int(x), Number::Int(y)) => Some(x.order(y)),
                (Number::Int(x), Number::Float(y)) => x.order_of_float(cx, y),
                (Number::Float(x), Number::Int(y)) => y.order_of_float(cx, x).map(Ordering::reverse),
                (Number::Float(x), Number::Float(y)) if inside && x.is_nan() && y.is_nan() => return Step::Unclear,
                (Number::Float(x), Number::Float(y)) => x.partial_cmp(&y),
            });
        }
    };
    let (shape, other) = (x.shape(), y.shape());
    if !can_be_equal(&shape.layout, &other.layout) {
        return Step::Is(None);
    }
    if shape.keys.is_some() {
        return match maps::matches(cx, x.object(), y.object()) {
            Err(failure) => Step::Fails(failure),
            Ok(None) => Step::Is(None),
            Ok(Some(_)) if !shape.is_dict() => Step::Is(Some(Ordering::Equal)),
            Ok(Some(entries)) => {
                y.set_entries(entries);
                Step::Open(x, y)
            }
        };
    }
    if let Layout::Class { equality: Equality::Method(_), .. } = shape.layout {
        let is_same = keys::are_equal_functions(cx, x.object(), y.object());
        return Step::Is(is_same.then_some(Ordering::Equal));
    }
    let can_match = match shape.layout {
        // Without `__eq__`, an object is only equal to itself.
        Layout::Class { equality, .. } => {
            // An object of a derived class isn't equal either, unless both are tuples.
            let is_tuple = |layout: &Layout| matches!(layout, Layout::Class { equality: Equality::Tuple, .. });
            let same = x.object().is_none() || core::ptr::eq(shape, other);
            same && equality != Equality::Identity || is_tuple(&shape.layout) && is_tuple(&other.layout)
        }
        // Python looks at the items of two tuples even if one of them has more.
        Layout::List(_) => wanted != Wanted::Equality || x.count() == y.count(),
        _ => true,
    };
    if can_match { Step::Open(x, y) } else { Step::Is(None) }
}

/// Whether two objects are of the same kind. In a union, they don't have to be.
fn can_be_equal(a: &Layout, b: &Layout) -> bool {
    match (a, b) {
        (Layout::Tuple(_) | Layout::Row(_), Layout::Tuple(_) | Layout::Row(_)) => true,
        _ => discriminant(a) == discriminant(b),
    }
}

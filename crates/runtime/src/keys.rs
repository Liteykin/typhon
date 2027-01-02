//! Hashes and comparisons of values whose types alone say how both work.
//!
//! Most keys are tuples, named tuples and frozen data classes of numbers and texts, and no
//! method of the program has a say in them. What there is to do for such a class is found out
//! once. The same goes for whole lists and dictionaries that are compared. Everything else goes
//! the long way, which gives the same answers.

use crate::lists::List;
use crate::maps::{self, TupleHash, hash_float, hash_int, hash_of_bytes, hash_text};
use crate::objects::Ref;
use crate::text::{self, Text};
use crate::values::{Fields, IntegerFields, Part, Place, View};
use crate::{Context, bytes, hooks};
use alloc::vec::Vec;
use typhon_abi::layout::Equality;
use typhon_abi::{HASH_OF_NONE, Layout, Type};

/// How objects of a class, or values that look like them, are hashed and compared.
pub enum Way {
    /// Each one is only equal to itself.
    Itself,
    Integers(IntegerFields),
    /// By these parts, one after the other.
    Parts(Vec<(Part, bool)>),
    /// It is `None`, or what comes after the part that says so.
    Maybe(Part),
    /// One of these, each with the number that says that it is this one, or `None` without any.
    Either(Vec<(i64, Part)>),
    Bytes,
    /// By its items. Only a tuple has a hash.
    Items {
        is_tuple: bool,
    },
    /// By its keys and values.
    Entries,
    /// This needs a closer look.
    Long,
}

/// Objects can be nested deeper than this, but that is rare.
const DEEPEST: usize = 20;

fn way<'s>(cx: &mut Context, shape: usize) -> &'s Way {
    let known = &cx.shapes()[shape];
    known.way.get_or_init(|| find_way(cx, shape))
}

fn find_way(cx: &mut Context, number: usize) -> Way {
    let shape = &cx.shapes()[number];
    let count = match &shape.layout {
        _ if hooks::decides_about_keys(cx, number) => return Way::Long,
        layout if bytes::is_it(layout) => return Way::Bytes,
        Layout::Class { equality: Equality::Identity, .. } => return Way::Itself,
        Layout::Class { equality: Equality::Method(_), .. } => return Way::Long,
        Layout::Class { fields, shown, .. } if *shown as usize <= fields.len() => *shown as usize,
        Layout::Tuple(types) => types.len(),
        Layout::Maybe(_) => 2,
        Layout::Union(..) => {
            let members = Part::members(cx, number);
            return if members.iter().all(|(_, part)| is_known(part)) { Way::Either(members) } else { Way::Long };
        }
        layout @ (Layout::List(_) | Layout::Row(_)) => {
            return Way::Items { is_tuple: matches!(layout, Layout::Row(_)) };
        }
        Layout::Dict(..) => return Way::Entries,
        _ => return Way::Long,
    };
    let mut parts = Part::all(cx, number);
    parts.truncate(count);
    match (&shape.layout, &parts[..]) {
        _ if !parts.iter().all(is_known) => Way::Long,
        (Layout::Maybe(_), &[_, part]) => Way::Maybe(part),
        _ if let Some(fields) = IntegerFields::from_parts(&parts) => Way::Integers(fields),
        _ => Way::Parts(parts.into_iter().map(|part| (part, identity_field(cx, part.ty()))).collect()),
    }
}

/// Inspect the layouts directly. A recursive field can lead back to the class being classified.
fn identity_field(cx: &mut Context, ty: Type) -> bool {
    let Type::Ref(shape) = ty else { return false };
    let root_of = |layout: &Layout| if let Layout::Class { root, .. } = layout { Some(*root) } else { None };
    let Some(root) = root_of(&cx.shapes()[shape.0 as usize].layout) else { return false };
    (0..cx.shapes().len()).all(|other| {
        let layout = &cx.shapes()[other].layout;
        root_of(layout) != Some(root)
            || (!hooks::decides_about_keys(cx, other)
                && !bytes::is_it(layout)
                && matches!(layout, Layout::Class { equality: Equality::Identity, .. }))
    })
}

/// Numbers of any size and single bytes are never here.
fn is_known(part: &Part) -> bool {
    matches!(part.ty(), Type::Int | Type::Bool | Type::Float | Type::Ref(_) | Type::Value(_))
}

/// What the keys of a table are, if they are objects.
#[derive(Clone, Copy)]
pub enum Kind {
    /// Each one is only equal to itself.
    Itself,
    Bytes,
    Other,
}

pub fn kind(cx: &mut Context, key: Type) -> Kind {
    match key {
        Type::Ref(shape) if bytes::is_it(&cx.shapes()[shape.0 as usize].layout) => Kind::Bytes,
        _ if are_places(cx, key) => Kind::Itself,
        _ => Kind::Other,
    }
}

/// Whether all objects of a type are only equal to themselves, also those of the classes below.
fn are_places(cx: &mut Context, ty: Type) -> bool {
    let Type::Ref(shape) = ty else { return false };
    let root_of = |layout: &Layout| if let Layout::Class { root, .. } = layout { Some(*root) } else { None };
    let Some(root) = root_of(&cx.shapes()[shape.0 as usize].layout) else { return false };
    (0..cx.shapes().len())
        .all(|other| root_of(&cx.shapes()[other].layout) != Some(root) || matches!(way(cx, other), Way::Itself))
}

/// The hash of a key, or `None` if that isn't as easy. No int in it is a large one.
#[inline]
pub fn hash(cx: &mut Context, key: Place) -> Option<i64> {
    hash_below(cx, key, DEEPEST)
}

#[inline(always)]
fn hash_below(cx: &mut Context, key: Place, deepest: usize) -> Option<i64> {
    match key.view() {
        View::Int(value) => Some(hash_int(value)),
        View::Bool(value) => Some(value.into()),
        View::Float(value) => hash_float(value).ok(),
        View::Object(object) if object.is_none() => Some(HASH_OF_NONE),
        View::Object(object) if object.is_text() => Some(hash_text(cx.seed(), Text::of(object))),
        other => hash_parts(cx, other, deepest),
    }
}

fn hash_parts(cx: &mut Context, key: View, deepest: usize) -> Option<i64> {
    let (how, fields) = match key {
        View::Object(object) => {
            let shape = object.shape_number();
            match way(cx, shape) {
                Way::Itself => return Some(hash_of_place(object)),
                Way::Bytes => return bytes::in_object(cx, object).map(|(all, _)| hash_of_bytes(cx.seed(), all)),
                Way::Items { is_tuple: true } => {
                    let (items, deepest) = (List::of(cx, object)?.items(cx), deepest.checked_sub(1)?);
                    let mut hash = TupleHash::default();
                    for index in 0..items.count() {
                        hash.add(hash_below(cx, items.place(index), deepest)?);
                    }
                    return Some(hash.finish());
                }
                found => (found, Fields::of(cx, object)?),
            }
        }
        View::Fields(fields) => (way(cx, fields.shape_number()), fields),
        _ => return None,
    };
    let deepest = deepest.checked_sub(1)?;
    match how {
        Way::Integers(parts) => {
            let mut hash = TupleHash::default();
            for value in parts.read(fields) {
                hash.add(hash_int(value));
            }
            Some(hash.finish())
        }
        Way::Parts(parts) => {
            let mut hash = TupleHash::default();
            for &(part, identity) in parts {
                let field = fields.part(part);
                if identity && let View::Object(object) = field.view() {
                    hash.add(if object.is_none() { HASH_OF_NONE } else { hash_of_place(object) });
                } else {
                    hash.add(hash_below(cx, field, deepest)?);
                }
            }
            Some(hash.finish())
        }
        &Way::Maybe(part) if fields.is_there() => hash_below(cx, fields.part(part), deepest),
        Way::Maybe(_) => Some(HASH_OF_NONE),
        Way::Either(members) => match members.iter().find(|member| member.0 == fields.tag()) {
            Some(&(_, part)) => hash_below(cx, fields.part(part), deepest),
            None => Some(HASH_OF_NONE),
        },
        _ => None,
    }
}

/// The hash of an object that is only equal to itself.
pub fn hash_of_place(object: Ref) -> i64 {
    object.address() as i64 >> 4
}

/// The number that the classes of functions that mean the same have in common.
fn number_of_function(cx: &mut Context, function: Ref) -> Option<u16> {
    match cx.shapes()[function.shape_number()].layout {
        Layout::Class { equality: Equality::Method(number), .. } => Some(number),
        _ => None,
    }
}

/// The hash of a function that is the same one as others.
pub fn hash_of_function(cx: &mut Context, function: Ref) -> i64 {
    let number = number_of_function(cx, function).unwrap_or_default();
    let first = Part::all(cx, function.shape_number()).first().copied();
    match first.zip(Fields::of(cx, function)).map(|(first, fields)| fields.part(first).view()) {
        Some(View::Object(object)) if !object.is_none() && !object.is_text() => hash_of_place(object),
        _ => number.into(),
    }
}

/// Whether two functions are equal: the same one, or the same method of the same object.
pub fn are_equal_functions(cx: &mut Context, a: Ref, b: Ref) -> bool {
    if a == b {
        return true;
    }
    let number = number_of_function(cx, a);
    if number.is_none() || number != number_of_function(cx, b) {
        return false;
    }
    let (Some(x), Some(y)) = (Fields::of(cx, a), Fields::of(cx, b)) else { return false };
    let (parts, others) = (Part::all(cx, a.shape_number()), Part::all(cx, b.shape_number()));
    parts.len() == others.len()
        && parts.into_iter().zip(others).all(|(part, other)| match (x.part(part).view(), y.part(other).view()) {
            (View::Object(a), View::Object(b)) if a.is_none() || !a.is_text() => a == b,
            _ => are_same(cx, x.part(part), y.part(other)) == Some(true),
        })
}

/// `a is b` for two functions.
pub fn same_function(cx: &mut Context, a: Ref, b: Ref) -> i64 {
    let is_same = a == b
        || !a.is_none() && !b.is_none() && Part::all(cx, a.shape_number()).is_empty() && are_equal_functions(cx, a, b);
    is_same.into()
}

/// Whether two values of the same type are equal, or `None` if that isn't as easy. No int in them is
/// a large one.
#[inline]
pub fn are_same(cx: &mut Context, a: Place, b: Place) -> Option<bool> {
    are_same_below(cx, a, b, DEEPEST)
}

#[inline(always)]
fn are_same_below(cx: &mut Context, a: Place, b: Place, deepest: usize) -> Option<bool> {
    match (a.view(), b.view()) {
        (View::Int(a), View::Int(b)) => Some(a == b),
        (View::Bool(a), View::Bool(b)) => Some(a == b),
        // Python has its own ideas about NaN.
        (View::Float(a), View::Float(b)) => (!a.is_nan() && !b.is_nan()).then_some(a == b),
        (View::Object(a), View::Object(b)) if a.is_none() || b.is_none() => {
            if a == b {
                Some(true)
            } else {
                is_no_none(cx, if a.is_none() { b } else { a })
            }
        }
        (View::Object(a), View::Object(b)) if a.is_text() && b.is_text() => {
            Some(a == b || text::are_same(Text::of(a), Text::of(b)))
        }
        (x, y) => same_parts(cx, x, y, deepest),
    }
}

fn same_parts(cx: &mut Context, a: View, b: View, deepest: usize) -> Option<bool> {
    let (how, x, y) = match (a, b) {
        (View::Object(a), View::Object(b)) => {
            let shape = a.shape_number();
            if shape != b.shape_number() {
                return None;
            }
            match way(cx, shape) {
                // It depends on who asks whether a method decides about an object and itself.
                Way::Long => return None,
                _ if a == b => return Some(true),
                Way::Itself => return Some(false),
                Way::Bytes => return Some(bytes::in_object(cx, a)?.0 == bytes::in_object(cx, b)?.0),
                &Way::Items { is_tuple } => {
                    let (x, y) = (List::of(cx, a)?.items(cx), List::of(cx, b)?.items(cx));
                    let deepest = deepest.checked_sub(1)?;
                    // Python only looks at the lengths of lists before it looks at the items.
                    if x.count() != y.count() && !is_tuple {
                        return Some(false);
                    }
                    for index in 0..x.count().min(y.count()) {
                        if !are_same_below(cx, x.place(index), y.place(index), deepest)? {
                            return Some(false);
                        }
                    }
                    return Some(x.count() == y.count());
                }
                Way::Entries => return are_same_entries(cx, a, b, deepest.checked_sub(1)?),
                found => (found, Fields::of(cx, a)?, Fields::of(cx, b)?),
            }
        }
        (View::Fields(a), View::Fields(b)) if a.shape_number() == b.shape_number() => (way(cx, a.shape_number()), a, b),
        _ => return None,
    };
    let deepest = deepest.checked_sub(1)?;
    match how {
        Way::Integers(parts) => Some(parts.read(x).eq(parts.read(y))),
        Way::Parts(parts) => {
            for &(part, identity) in parts {
                let (a, b) = (x.part(part), y.part(part));
                let same = if identity && let (View::Object(a), View::Object(b)) = (a.view(), b.view()) {
                    a == b
                } else {
                    are_same_below(cx, a, b, deepest)?
                };
                if !same {
                    return Some(false);
                }
            }
            Some(true)
        }
        &Way::Maybe(part) if x.is_there() && y.is_there() => are_same_below(cx, x.part(part), y.part(part), deepest),
        &Way::Maybe(part) => match (x.is_there(), y.is_there()) {
            (false, false) => Some(true),
            (is_there, _) => match (if is_there { x } else { y }).part(part).view() {
                View::Object(object) if !object.is_none() => is_no_none(cx, object),
                View::Fields(fields) => (!matches!(way(cx, fields.shape_number()), Way::Long)).then_some(false),
                _ => Some(false),
            },
        },
        // Numbers of different types can be equal.
        Way::Either(members) if x.tag() == y.tag() => match members.iter().find(|member| member.0 == x.tag()) {
            Some(&(_, part)) => are_same_below(cx, x.part(part), y.part(part), deepest),
            None => Some(true),
        },
        _ => None,
    }
}

/// That an object isn't equal to `None`, or `None` if a method of the program has to say that.
fn is_no_none(cx: &mut Context, object: Ref) -> Option<bool> {
    let is_sure = object.is_text() || !matches!(way(cx, object.shape_number()), Way::Long);
    is_sure.then_some(false)
}

/// The same for two dictionaries, as long as their keys came in the same order.
fn are_same_entries(cx: &mut Context, a: Ref, b: Ref, deepest: usize) -> Option<bool> {
    if maps::length(cx, a) != maps::length(cx, b) {
        return Some(false);
    }
    let (x, y) = (maps::plain_entries(cx, a)?, maps::plain_entries(cx, b)?);
    for (x, y) in x.zip(y) {
        if !are_same_below(cx, x.0, y.0, deepest)? {
            return None;
        }
        if !are_same_below(cx, x.1, y.1, deepest)? {
            return Some(false);
        }
    }
    Some(true)
}

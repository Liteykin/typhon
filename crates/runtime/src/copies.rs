//! `copy.copy`, `copy.deepcopy`, and the conversion of tuples between types. The compiler makes
//! sure that objects to copy contain no files, which Python can't copy.

use crate::contents::{Wanted, compare};
use crate::lists::{self, List, no_memory};
use crate::objects::{self, Ref};
use crate::values::{Fields, NewPlace, Opened, Parts, Place, Union, Value, new_places};
use crate::{Context, bytes, maps, word};
use alloc::{collections::BTreeMap, vec};
use core::cmp::Ordering;
use typhon_abi::Type;
use typhon_abi::layout::{FUNCTION, Layout};

/// A new object like this one, with the same objects in it.
pub fn copy(cx: &mut Context, object: Ref) -> Ref {
    let new = with_same_parts(cx, object);
    if new.is_none() || new == object {
        return new;
    }
    let layout = &cx.shapes()[new.shape_number()].layout;
    if is_based(layout) || is_space(layout) { copy_first(cx, new) } else { new }
}

fn with_same_parts(cx: &mut Context, object: Ref) -> Ref {
    if object.is_none() {
        return object;
    }
    let shape = &cx.shapes()[object.shape_number()];
    match shape.layout {
        // These can't be changed, so a copy isn't needed.
        Layout::Text | Layout::Row(_) | Layout::Class { shown: FUNCTION, .. } => object.keep(),
        Layout::List(_) => copy_list(cx, object),
        Layout::Dict(..) | Layout::Set(_) => maps::copy(cx, object),
        _ => match Fields::of(cx, object) {
            Some(fields) => {
                let new = fields.copied(cx);
                cx.note_made(new);
                new
            }
            None => unreachable!("everything else was looked at"),
        },
    }
}

/// Whether an object is one of a class below a built-in type, which the library gives an attribute
/// with a list or the like.
pub fn is_based(layout: &Layout) -> bool {
    matches!(layout, Layout::Class { fields, .. } if fields.first().is_some_and(|field| field.0 == "__items__"))
}

/// Whether an object is a `SimpleNamespace`, which has its attributes in a dictionary.
fn is_space(layout: &Layout) -> bool {
    matches!(layout, Layout::Class { fields, .. } if fields.first().is_some_and(|field| field.0 == "__attributes__"))
}

/// Gives the copy of such an object a list or the like of its own.
fn copy_first(cx: &mut Context, new: Ref) -> Ref {
    let shape = &cx.shapes()[new.shape_number()];
    let (mut is_first, mut is_done) = (true, true);
    shape.replace_objects(new, |old| {
        if !core::mem::take(&mut is_first) || old.is_text() {
            return old;
        }
        let first = copy(cx, old);
        if first.is_none() {
            is_done = false;
            return old;
        }
        old.lose_one_of_more();
        first
    });
    if is_done {
        return new;
    }
    objects::drop(cx, new);
    Ref::NONE
}

/// A copy that also copies everything inside. An object that is there several times is only copied
/// once, so the copies share it in the same places.
pub fn deep_copy(cx: &mut Context, object: Ref) -> Ref {
    let mut known: BTreeMap<usize, Ref> = BTreeMap::new();
    let new = with_same_parts(cx, object);
    known.insert(object.address(), new);
    let mut open = vec![new];
    while let Some(object) = open.pop() {
        if object.is_none() {
            return no_memory(cx);
        }
        let shape = &cx.shapes()[object.shape_number()];
        shape.replace_objects(object, |old| {
            if old.is_text() {
                return old;
            }
            // The two owners are the old and the new object, so it can't be reached again.
            let is_shared = old.owners() != 2;
            let new = match known.get(&old.address()).filter(|_| is_shared) {
                Some(new) => new.keep(),
                None => {
                    let new = copy_inside(cx, old);
                    if new != old {
                        known.extend(is_shared.then_some((old.address(), new)));
                        open.push(new);
                    }
                    new
                }
            };
            old.lose_one_of_more();
            new
        });
    }
    new
}

fn copy_list(cx: &mut Context, object: Ref) -> Ref {
    let list = List::of(cx, object).expect("its shape says that it is one");
    lists::copy(cx, list, object.shape_number() as i64)
}

/// Copies an object inside of another one. Python makes a new tuple from the new parts, and adds
/// the items of a set to a new one.
fn copy_inside(cx: &mut Context, object: Ref) -> Ref {
    let shape = &cx.shapes()[object.shape_number()];
    match shape.layout {
        Layout::Row(_) if shape.has_links() => copy_list(cx, object),
        Layout::Set(_) => maps::again(cx, object),
        _ => with_same_parts(cx, object),
    }
}

/// What a converted tuple is needed for.
#[derive(Clone, Copy, PartialEq)]
enum Form {
    /// For finding an equal one, so numbers only have to be equal.
    Equal,
    /// For use as the other type.
    Same,
    /// The same, if `None` can't be where an object is.
    Sure,
}

const FORMS: [Form; 3] = [Form::Equal, Form::Same, Form::Sure];

/// Converts a tuple to the shape of another type, because each type of tuple has its own shape
/// here, while Python has one kind of tuple. Returns `None` if the tuple doesn't fit. An object of
/// a class only has to belong to the same family. `form` is an index in `FORMS`.
pub fn tuple_as(cx: &mut Context, tuple: Ref, shape: usize, form: i64) -> Ref {
    let parts = Parts::of(cx, tuple);
    let Some(new) = blank(cx, shape, parts.count()) else { return no_memory(cx) };
    let places = new_places(cx, new);
    if put_each(cx, parts, &places, FORMS[form as usize]) {
        return new;
    }
    objects::drop(cx, new);
    Ref::NONE
}

/// A new tuple that is all zeros.
fn blank(cx: &mut Context, shape: usize, length: usize) -> Option<Ref> {
    match cx.shapes()[shape].layout {
        Layout::Row(_) => lists::with_length(cx, shape, length).map(List::object),
        _ => Some(objects::new_empty(cx, shape)),
    }
}

/// Puts parts into places, one after the other. Returns `false` if their numbers differ.
fn put_each(cx: &mut Context, mut parts: Parts, places: &[NewPlace], form: Form) -> bool {
    parts.count() == places.len()
        && places.iter().all(|&place| parts.next(cx).is_some_and(|part| put(cx, part, place, form)))
}

/// Puts a value into an empty place that can have one of several types. Returns `false` if its own
/// type isn't one of them.
pub fn put_as_it_is(cx: &mut Context, from: Place, to: NewPlace) -> bool {
    put(cx, from, to, Form::Same)
}

/// Puts a value into an empty place of another type. Returns `false` if it doesn't fit.
fn put(cx: &mut Context, from: Place, to: NewPlace, form: Form) -> bool {
    let Some(from) = from.sure(cx) else {
        // The zeros at the place already mean `None`.
        let (Type::Ref(shape) | Type::Value(shape)) = to.ty() else { return false };
        return form != Form::Sure || matches!(cx.shapes()[shape.0 as usize].layout, Layout::Maybe(_));
    };
    match to.open(cx) {
        Opened::Plain(to) => put_plain(cx, from, to, form),
        Opened::Sure(to) => put(cx, from, to, form),
        Opened::OneOf(union) => put_one_of(cx, from, &union, form),
    }
}

fn put_one_of(cx: &mut Context, from: Place, union: &Union, form: Form) -> bool {
    let own = from.ty();
    if let Some(index) = union.types(cx).position(|ty| ty == own) {
        let to = union.choose(cx, index);
        return put(cx, from, to, form);
    }
    let (is_other, can_be_equal) = (is_tuple(cx, own), form == Form::Equal && is_number(own));
    union.types(cx).enumerate().any(|(index, ty)| {
        let can_be = if is_number(ty) { can_be_equal } else { is_other };
        can_be && {
            let to = union.choose(cx, index);
            put(cx, from, to, form)
        }
    })
}

fn put_plain(cx: &mut Context, from: Place, to: NewPlace, form: Form) -> bool {
    let (own, ty) = (from.ty(), to.ty());
    if is_number(ty) && own != ty {
        return form == Form::Equal && put_equal(cx, from, to);
    }
    let are_tuples = is_tuple(cx, ty) && is_tuple(cx, own);
    match (from.value(cx), ty) {
        (Some(Value::Fields(fields)), _) if are_tuples => {
            let parts = Parts::inside(cx, fields);
            put_tuple(cx, parts, to, form)
        }
        (Some(Value::Object(object)), _) if are_tuples => {
            let parts = Parts::of(cx, object);
            put_tuple(cx, parts, to, form)
        }
        (Some(Value::Object(object)), Type::Ref(_)) => put_owned(cx, object, to),
        (Some(Value::Text(text)), Type::Ref(_)) => put_owned(cx, text.object(), to),
        // A small object that can't be changed.
        _ => to.put_same(cx, from),
    }
}

/// Puts an object there, and makes the new tuple another owner of it.
fn put_owned(cx: &mut Context, object: Ref, to: NewPlace) -> bool {
    let is_it = to.put_object(cx, object);
    if is_it {
        object.keep();
    }
    is_it
}

fn put_tuple(cx: &mut Context, parts: Parts, to: NewPlace, form: Form) -> bool {
    let places = match to.ty() {
        Type::Ref(shape) => {
            let Some(new) = blank(cx, shape.0 as usize, parts.count()) else { return false };
            assert!(to.put_object(cx, new), "it was made for this type");
            new_places(cx, new)
        }
        _ => to.parts(cx),
    };
    put_each(cx, parts, &places, form)
}

/// Puts a number there as another kind of number, if both are equal.
fn put_equal(cx: &mut Context, from: Place, to: NewPlace) -> bool {
    let number = match from.value(cx) {
        Some(Value::Bool(value)) => value.into(),
        Some(Value::Float(value)) => value,
        Some(Value::Int(value)) => value.nearest(),
        _ => return false,
    };
    match to.ty() {
        Type::Int if !number.is_finite() => return false,
        Type::Int => {
            let whole = word::truncate(cx, number);
            to.put_int(cx, whole);
            word::drop(cx, whole);
        }
        Type::Float => to.put_float(number),
        _ => to.put_bool(number != 0.0),
    }
    // The place has the nearest number of its type, which can be a different one.
    compare(cx, from, to.place(), Wanted::Equality) == Ok(Some(Ordering::Equal))
}

fn is_number(ty: Type) -> bool {
    !matches!(ty, Type::Ref(_) | Type::Value(_))
}

fn is_tuple(cx: &mut Context, ty: Type) -> bool {
    let (Type::Ref(shape) | Type::Value(shape)) = ty else { return false };
    let layout = &cx.shapes()[shape.0 as usize].layout;
    matches!(layout, Layout::Tuple(_) | Layout::Row(_)) && !bytes::is_it(layout)
}

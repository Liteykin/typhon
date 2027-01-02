//! Values: where they are, and what is there.
//!
//! The layouts of a program say what its objects look like in memory. This module turns that into
//! types of Rust: a [`Place`] always has a value of its type, so code that has one can read it
//! without another check. The same goes for a [`NewPlace`] and what can be written there.

use crate::large::{self, Alone, is_address};
use crate::lists::Start;
use crate::objects::{self, Ref, Shape, make, start_of};
use crate::text::Text;
use crate::word::{Whole, Word};
use crate::{Context, exports, maps};
use alloc::{vec, vec::Vec};
use core::marker::PhantomData;
use core::ptr::null_mut;
use core::slice;
use typhon_abi::layout::{FIELDS, tag};
use typhon_abi::{Layout, Type};

/// The address of something, and the object around it, which says what its ints are.
#[derive(Clone, Copy)]
pub struct At<'p> {
    address: *const u8,
    object: Ref,
    stays: PhantomData<&'p ()>,
}

impl<'p> At<'p> {
    /// Something that isn't in an object. None of its ints is the address of a large one.
    pub fn plain<T>(value: &'p T) -> At<'p> {
        At::inside(Ref::NONE, (&raw const *value).cast())
    }

    /// The same, for ints of any size.
    pub fn alone(numbers: &'p [Alone]) -> At<'p> {
        At::inside(large::alone_object(), numbers.as_ptr().cast())
    }

    /// Something in an object.
    pub fn inside(object: Ref, address: *const u8) -> At<'p> {
        At { address, object, stays: PhantomData }
    }

    /// The first attribute of an object.
    pub fn fields(object: Ref) -> At<'p> {
        At::inside(object, object.fields())
    }

    pub fn address(self) -> *const u8 {
        self.address
    }

    pub fn object(self) -> Ref {
        self.object
    }

    /// Whether ints here can be the addresses of large ones.
    pub fn has_large(self) -> bool {
        !self.object.is_none() && self.object.has_large()
    }

    pub fn wrapping_add(self, count: usize) -> At<'p> {
        At { address: self.address.wrapping_add(count), ..self }
    }

    /// # Safety
    /// There must be something of this type.
    #[inline(always)]
    pub unsafe fn read<T: Copy>(self) -> T {
        // SAFETY: the caller promises this.
        unsafe { self.address.cast::<T>().read() }
    }

    /// This many bytes, and the object around them, as [`large::adopted`] expects them.
    ///
    /// # Safety
    /// There must be this many.
    pub unsafe fn bytes(self, size: usize) -> (Ref, &'p [u8]) {
        let bytes = match size {
            0 => &[],
            // SAFETY: the caller promises this.
            _ => unsafe { slice::from_raw_parts(self.address, size) },
        };
        (self.object, bytes)
    }

    /// # Safety
    /// There must be an int.
    #[inline(always)]
    pub unsafe fn whole(self) -> Whole {
        // SAFETY: the caller promises this. In an object with the flag, such an int is an address.
        unsafe {
            let number = self.read::<i64>();
            match is_address(number) && self.has_large() {
                true => Whole::Large(Word::at_address(number)),
                false => Whole::Plain(number),
            }
        }
    }
}

/// The address of a value, and its type.
#[derive(Clone, Copy)]
pub struct Place<'p> {
    ty: Type,
    at: At<'p>,
}

/// What is at a place, if it isn't `None`.
#[derive(Clone, Copy)]
pub enum Value<'p> {
    Bool(bool),
    Int(Whole),
    Float(f64),
    Text(Text),
    Object(Ref),
    /// An object without a header, inside of something else.
    Fields(Fields<'p>),
}

/// What is at a place, as far as its type alone tells. An object can be `None`.
pub enum View<'p> {
    Bool(bool),
    Int(i64),
    Float(f64),
    Object(Ref),
    Fields(Fields<'p>),
}

impl<'p> Place<'p> {
    /// # Safety
    /// There must be a value of this type.
    pub unsafe fn new(ty: Type, at: At<'p>) -> Place<'p> {
        Place { ty, at }
    }

    /// An object that is passed as a value, or `None`.
    pub fn object(object: &'p Ref) -> Place<'p> {
        Place { ty: Type::Object, at: At::plain(object) }
    }

    /// A number that is passed as a value.
    pub fn whole(number: &'p Alone) -> Place<'p> {
        Place { ty: Type::Int, at: At::alone(slice::from_ref(number)) }
    }

    /// The same for a `float`.
    pub fn real(number: &'p f64) -> Place<'p> {
        Place { ty: Type::Float, at: At::plain(number) }
    }

    pub fn ty(self) -> Type {
        self.ty
    }

    /// The same value without the part that says whether it is `None`, or which type of a union it
    /// has. Returns `None` if the value is `None`.
    pub fn sure(self, cx: &mut Context) -> Option<Place<'p>> {
        let Place { mut ty, mut at } = self;
        loop {
            // SAFETY: there is what the types say. A value that can be `None`, or have one of
            // several types, starts with the part that says so.
            unsafe {
                match ty {
                    Type::Value(shape) => {
                        let shape = &cx.shapes()[shape.0 as usize];
                        match shape.layout {
                            Layout::Maybe(_) if at.read::<u8>() == 0 => return None,
                            Layout::Maybe(inner) => (ty, at) = (inner, at.wrapping_add(8)),
                            Layout::Union(..) => {
                                let found = at.read::<i64>();
                                let &(of, place) = shape.members.iter().find(|(ty, _)| tag(*ty) == found)?;
                                (ty, at) = (of, at.wrapping_add(place));
                            }
                            _ => return Some(Place { ty, at }),
                        }
                    }
                    Type::Ref(_) => {
                        let object = at.read::<Ref>();
                        if object.is_none() {
                            return None;
                        }
                        let shape = object.shape_number();
                        let (Layout::Maybe(_) | Layout::Union(..)) = &cx.shapes()[shape].layout else {
                            return Some(Place { ty, at });
                        };
                        // Such a value was too large for registers, or a routine needed an object.
                        (ty, at) = (Type::Value(typhon_abi::Shape(shape as u16)), At::fields(object));
                    }
                    _ => return Some(Place { ty, at }),
                }
            }
        }
    }

    pub fn value(self, cx: &mut Context) -> Option<Value<'p>> {
        let Place { ty, at } = self.sure(cx)?;
        // SAFETY: a place has what its type says.
        Some(unsafe {
            match ty {
                Type::Bool => Value::Bool(at.read::<u8>() != 0),
                Type::Byte => Value::Int(Whole::Plain(at.read::<u8>().into())),
                Type::Float => Value::Float(at.read()),
                Type::Value(shape) => Value::Fields(Fields { shape: shape.0 as usize, at }),
                Type::Ref(_) => match at.read::<Ref>() {
                    text if text.is_text() => Value::Text(Text::of(text)),
                    object => Value::Object(object),
                },
                _ => Value::Int(at.whole()),
            }
        })
    }

    /// What is there, for those who know that no int around it is a large one.
    #[inline(always)]
    pub fn view(self) -> View<'p> {
        let Place { ty, at } = self;
        // SAFETY: a place has what its type says.
        unsafe {
            match ty {
                Type::Bool => View::Bool(at.read::<u8>() != 0),
                Type::Byte => View::Int(at.read::<u8>().into()),
                Type::Float => View::Float(at.read()),
                Type::Ref(_) => View::Object(at.read()),
                Type::Value(shape) => View::Fields(Fields { shape: shape.0 as usize, at }),
                _ => View::Int(at.read()),
            }
        }
    }

    /// Whether no int here is a large one, as long as there are none in objects.
    pub fn is_small(self) -> bool {
        !self.at.has_large()
    }

    /// The number, if this is an int and the object around it has no large ones.
    #[inline(always)]
    pub fn plain_int(self) -> Option<i64> {
        // SAFETY: a place has what its type says.
        (self.ty == Type::Int && !self.at.has_large()).then(|| unsafe { self.at.read() })
    }
}

/// The attributes of an object, which can also be a value inside of something else. Nothing here
/// looks at the header, because such a value has none.
#[derive(Clone, Copy)]
pub struct Fields<'p> {
    shape: usize,
    at: At<'p>,
}

/// One of the attributes of all objects of a shape: its type, and how far it is from the first one.
#[derive(Clone, Copy)]
pub struct Part {
    ty: Type,
    shape: u16,
    at: u32,
}

/// Consecutive integer fields at the start of one shape.
pub struct IntegerFields {
    shape: u16,
    count: usize,
}

impl IntegerFields {
    pub fn from_parts(parts: &[Part]) -> Option<Self> {
        let shape = parts.first()?.shape;
        let all = parts
            .iter()
            .enumerate()
            .all(|(i, part)| part.shape == shape && part.ty == Type::Int && part.at as usize == i * size_of::<i64>());
        all.then_some(Self { shape, count: parts.len() })
    }

    /// Like `Place::view`, this needs the caller to have ruled out large integers.
    pub fn read(&self, fields: Fields<'_>) -> impl Iterator<Item = i64> {
        assert_eq!(fields.shape, self.shape as usize);
        (0..self.count).map(move |i| {
            let at = fields.at.wrapping_add(i * size_of::<i64>());
            let place = Place { ty: Type::Int, at };
            let View::Int(value) = place.view() else { unreachable!("the part is an integer") };
            value
        })
    }
}

impl Part {
    pub fn all(cx: &mut Context, shape: usize) -> Vec<Part> {
        let (types, mut next) = (cx.shapes()[shape].layout.fields(), 0);
        let part = |ty| {
            let at = next;
            next += size_of_part(cx, ty) as u32;
            Part { ty, shape: shape as u16, at }
        };
        types.into_iter().map(part).collect()
    }

    /// Those that a value of a union can have, one of them at a time, each after the number that says
    /// that this is the one.
    pub fn members(cx: &mut Context, shape: usize) -> Vec<(i64, Part)> {
        let all = cx.shapes()[shape].members.iter();
        all.map(|&(ty, at)| (tag(ty), Part { ty, shape: shape as u16, at: at as u32 })).collect()
    }

    pub fn ty(&self) -> Type {
        self.ty
    }
}

impl<'p> Fields<'p> {
    /// The number that says which type a value of a union has.
    #[inline(always)]
    pub fn tag(self) -> i64 {
        // SAFETY: such a value starts with it, and all others have a first part that is as large.
        unsafe { self.at.read() }
    }

    /// One of the attributes.
    #[inline(always)]
    pub fn part(self, part: Part) -> Place<'p> {
        assert!(part.shape as usize == self.shape, "this is a part of something else");
        Place { ty: part.ty, at: self.at.wrapping_add(part.at as usize) }
    }

    /// Whether a value that can be `None` is something else.
    #[inline(always)]
    pub fn is_there(self) -> bool {
        // SAFETY: such a value starts with a part that says so, and all others have one too.
        unsafe { self.at.read::<u8>() != 0 }
    }

    /// The first attribute, which is what an object of a class below a built-in type stands for.
    pub fn first(self, cx: &mut Context) -> Option<Place<'p>> {
        self.attribute(cx, 0)
    }

    /// An attribute by its number, also one that isn't shown.
    pub fn attribute(self, cx: &mut Context, number: usize) -> Option<Place<'p>> {
        let Layout::Class { fields, .. } = &cx.shapes()[self.shape].layout else { return None };
        let ty = fields.get(number)?.1;
        let before = fields[..number].iter().map(|field| size_of_part(cx, field.1)).sum();
        Some(Place { ty, at: self.at.wrapping_add(before) })
    }

    /// The attributes of an object, if its type has some.
    pub fn of(cx: &mut Context, object: Ref) -> Option<Fields<'p>> {
        let shape = object.shape_number();
        let has_some = !cx.shapes()[shape].has_items() && !object.is_text();
        has_some.then(|| Fields { shape, at: At::fields(object) })
    }

    pub fn shape_number(self) -> usize {
        self.shape
    }

    /// Where the object starts, or would start.
    pub fn address(self) -> usize {
        self.at.address() as usize - FIELDS as usize
    }

    fn shape<'s>(self, cx: &mut Context) -> (&'s Shape, usize) {
        let shape = &cx.shapes()[self.shape];
        (shape, shape.size - FIELDS as usize)
    }

    /// Whether one of the ints is the address of a large one, or looks like it.
    pub fn looks_large(self, cx: &mut Context) -> bool {
        // SAFETY: the shape says where there are ints.
        self.shape(cx).0.ints().iter().any(|&at| is_address(unsafe { self.at.wrapping_add(at).read() }))
    }

    /// Whether another value has the same parts, bit by bit.
    pub fn is_same(self, cx: &mut Context, other: Fields) -> bool {
        let (shape, size) = self.shape(cx);
        self.shape == other.shape
            && (0..size).step_by(8).all(|at| {
                let (a, b) = (self.at.wrapping_add(at), other.at.wrapping_add(at));
                // SAFETY: both have a value of this size, and the shape says where its ints are.
                unsafe {
                    match shape.ints().contains(&at) {
                        true => a.whole().order(b.whole()).is_eq(),
                        false => a.read::<u64>() == b.read::<u64>(),
                    }
                }
            })
    }

    /// A new object with the same parts.
    pub fn copied(self, cx: &mut Context) -> Ref {
        let (shape, size) = self.shape(cx);
        // SAFETY: both have the same shape, which says how large they are, and where they have
        // objects. The new one isn't read before all of it is written.
        unsafe {
            let new = make(cx, self.shape);
            let to = new.fields().cast_mut();
            if cx.large != 0 {
                to.write_bytes(0, size);
            }
            let adopted = large::adopted(cx, new, self.at.bytes(size), (shape.ints(), size));
            let from = adopted.as_ref().map_or(self.at.address(), |adopted| adopted.as_ptr());
            to.copy_from_nonoverlapping(from, size);
            shape.all_places(new).for_each(|place| _ = place.read().keep());
            new
        }
    }
}

/// Goes through the parts of an object, or of a value inside of one.
pub struct Parts<'p> {
    /// `None` for a value.
    object: Ref,
    /// For a list, a dictionary or a set.
    items: Option<&'p Start>,
    shape: &'p Shape,
    shape_number: usize,
    /// Where the next attribute is.
    from: At<'p>,
    next: usize,
    /// For a dictionary or a set: the entries to go through.
    entries: Vec<usize>,
}

impl<'p> Parts<'p> {
    pub fn of(cx: &mut Context, object: Ref) -> Parts<'p> {
        let (shape_number, from) = (object.shape_number(), At::fields(object));
        let shape = &cx.shapes()[shape_number];
        let entries = if shape.keys.is_some() { maps::in_order(cx, object) } else { vec![] };
        Parts { object, items: start_of(cx, object), shape, shape_number, from, next: 0, entries }
    }

    pub fn inside(cx: &mut Context, fields: Fields<'p>) -> Parts<'p> {
        let Fields { shape: shape_number, at: from } = fields;
        let shape = fields.shape(cx).0;
        Parts { object: Ref::NONE, items: None, shape, shape_number, from, next: 0, entries: vec![] }
    }

    /// The object, or `None` for a value inside of one.
    pub fn object(&self) -> Ref {
        self.object
    }

    pub fn shape(&self) -> &'p Shape {
        self.shape
    }

    pub fn shape_number(&self) -> usize {
        self.shape_number
    }

    /// The number of parts.
    pub fn count(&self) -> usize {
        match &self.shape.layout {
            Layout::Class { fields, shown, .. } => fields.len().min(*shown as usize),
            Layout::Tuple(types) => types.len(),
            Layout::List(_) | Layout::Row(_) => self.length(),
            Layout::Set(_) => self.entries.len(),
            Layout::Dict(..) => 2 * self.entries.len(),
            _ => 0,
        }
    }

    /// The number of parts that were returned so far.
    pub fn given(&self) -> usize {
        self.next
    }

    /// The entries of a dictionary or a set that are still to come, if nothing was returned yet.
    pub fn entries(&self) -> &[usize] {
        &self.entries
    }

    /// Goes through other entries, or in another order.
    pub fn set_entries(&mut self, entries: Vec<usize>) {
        self.entries = entries;
    }

    /// The key of an entry. For a set, that is the whole entry.
    pub fn key(&self, entry: usize) -> Place<'p> {
        self.item(self.shape.key(), entry, 0)
    }

    /// The current number of items of a list.
    fn length(&self) -> usize {
        self.items.map_or(0, Start::length)
    }

    /// Something in an item of a list, or in an entry of a dictionary or a set.
    fn item(&self, ty: Type, index: usize, at: usize) -> Place<'p> {
        assert!(index < self.length(), "there are no more");
        let items = self.items.map_or(null_mut(), Start::items);
        Place { ty, at: At::inside(self.object, items.wrapping_add(index * self.shape.size + at)) }
    }

    #[inline]
    pub fn next(&mut self, cx: &mut Context) -> Option<Place<'p>> {
        let types = match &self.shape.layout {
            Layout::Class { fields, shown, .. } => fields.get(..*shown as usize)?.get(self.next).map(|field| field.1),
            Layout::Tuple(types) => types.get(self.next).copied(),
            _ => return self.next_item(),
        };
        let (ty, at) = (types?, self.from);
        self.next += 1;
        self.from = at.wrapping_add(size_of_part(cx, ty));
        Some(Place { ty, at })
    }

    /// The same for a list, a dictionary or a set.
    fn next_item(&mut self) -> Option<Place<'p>> {
        let index = self.next;
        let place = match &self.shape.layout {
            Layout::List(item) | Layout::Row(item) if index < self.length() => self.item(*item, index, 0),
            Layout::Set(item) => self.item(*item, *self.entries.get(index)?, 0),
            Layout::Dict(key, value) => {
                let entry = *self.entries.get(index / 2)?;
                match index % 2 {
                    0 => self.item(*key, entry, 0),
                    _ => self.item(*value, entry, self.shape.size_of_key()),
                }
            }
            _ => return None,
        };
        self.next += 1;
        Some(place)
    }
}

/// The size of a part that isn't an item of a list.
fn size_of_part(cx: &mut Context, ty: Type) -> usize {
    match ty {
        Type::Value(shape) => cx.shapes()[shape.0 as usize].size - FIELDS as usize,
        _ => 8,
    }
}

/// The place for a value, in an object that nothing else refers to yet. It has zeros at first,
/// which are a value of any type: 0, or `None`.
#[derive(Clone, Copy)]
pub struct NewPlace {
    ty: Type,
    at: *mut u8,
    object: Ref,
}

impl NewPlace {
    /// # Safety
    /// There must be room for a value of this type in the object, with nothing but zeros.
    pub unsafe fn new(ty: Type, at: *mut u8, object: Ref) -> NewPlace {
        NewPlace { ty, at, object }
    }

    /// The only place in a new object that can be `None` or have one of several types.
    fn whole(object: Ref) -> NewPlace {
        let shape = typhon_abi::Shape(object.shape_number() as u16);
        NewPlace { ty: Type::Value(shape), at: object.fields().cast_mut(), object }
    }

    pub fn ty(&self) -> Type {
        self.ty
    }

    /// The same place, for reading.
    pub fn place(&self) -> Place<'_> {
        Place { ty: self.ty, at: At::inside(self.object, self.at) }
    }

    /// # Safety
    /// The place must be for such a value.
    unsafe fn write<T>(&self, value: T) {
        // SAFETY: the caller promises this.
        unsafe { self.at.cast::<T>().write(value) }
    }

    /// Writes something that has no owner into a place of this type.
    fn put_plain<T: Copy>(&self, ty: Type, value: T) {
        assert_eq!(self.ty, ty, "this place is for something else");
        // SAFETY: the place is for such a value.
        unsafe { self.write(value) };
    }

    /// The word still belongs to the caller.
    pub fn put_int(&self, cx: &mut Context, value: Word) {
        let number = exports::WordSet(cx, self.object, value);
        self.put_plain(Type::Int, number);
    }

    pub fn put_float(&self, value: f64) {
        self.put_plain(Type::Float, value);
    }

    /// In a list, a `bool` has one byte, and otherwise there are zeros after it.
    pub fn put_bool(&self, value: bool) {
        self.put_plain(Type::Bool, value);
    }

    /// Moves an object there, without another owner. Returns whether it has the right type.
    pub fn put_object(&self, cx: &mut Context, object: Ref) -> bool {
        let Type::Ref(typhon_abi::Shape(shape)) = self.ty else { return false };
        let (shape, own) = (shape as usize, object.shape_number());
        let is_it = shape == own
            || match (&cx.shapes()[shape].layout, &cx.shapes()[own].layout) {
                (Layout::Class { root, .. }, Layout::Class { root: own, .. }) => root == own,
                _ => false,
            };
        if is_it {
            // SAFETY: this is a place for such an object.
            unsafe { self.write(object) };
        }
        is_it
    }

    /// Copies a value of the same type. Returns `false` if it has another one.
    pub fn put_same(&self, cx: &mut Context, from: Place) -> bool {
        if from.ty != self.ty {
            return false;
        }
        // SAFETY: there is such a value, and room for one.
        unsafe {
            match self.ty {
                Type::Ref(_) => self.write(from.at.read::<Ref>().keep()),
                Type::Value(_) => {
                    let mut from = from.at;
                    for to in self.parts(cx) {
                        let size = size_of_part(cx, to.ty);
                        to.put_same(cx, Place { ty: to.ty, at: from });
                        from = from.wrapping_add(size);
                    }
                }
                Type::Int => {
                    let adopted = large::adopted(cx, self.object, from.at.bytes(8), (&[0], 8));
                    let from = adopted.as_ref().map_or(from.at.address(), |adopted| adopted.as_ptr());
                    self.at.copy_from_nonoverlapping(from, 8);
                }
                Type::Bool | Type::Byte => self.write(from.at.read::<u8>()),
                _ => self.write(from.at.read::<u64>()),
            }
        }
        true
    }

    /// The places for the parts of a value that isn't a separate object.
    pub fn parts(&self, cx: &mut Context) -> Vec<NewPlace> {
        let Type::Value(shape) = self.ty else { return vec![] };
        fields(cx, shape.0 as usize, self.at, self.object)
    }

    /// Goes to the value inside of one that can also be `None`, or have one of several types. If
    /// that needs an object around it, this makes one.
    #[inline(always)]
    pub fn open(self, cx: &mut Context) -> Opened {
        let (Type::Value(shape) | Type::Ref(shape)) = self.ty else { return Opened::Plain(self) };
        match cx.shapes()[shape.0 as usize].layout {
            Layout::Maybe(_) | Layout::Union(..) => self.open_shape(cx, shape),
            _ => Opened::Plain(self),
        }
    }

    fn open_shape(self, cx: &mut Context, shape: typhon_abi::Shape) -> Opened {
        let NewPlace { at, object, .. } = match self.ty {
            Type::Ref(_) => {
                let around = objects::new_empty(cx, shape.0 as usize);
                // SAFETY: this is a place for such an object.
                unsafe { self.write(around) };
                NewPlace::whole(around)
            }
            _ => self,
        };
        match cx.shapes()[shape.0 as usize].layout {
            Layout::Maybe(ty) => {
                // SAFETY: a value that can be `None` starts with a part that says so.
                unsafe { at.cast::<i64>().write(1) };
                Opened::Sure(NewPlace { ty, at: at.wrapping_add(8), object })
            }
            _ => Opened::OneOf(Union { shape: shape.0 as usize, at, object }),
        }
    }

    /// Removes what is there.
    pub fn empty(&self, cx: &mut Context) {
        // SAFETY: there is a value of this type.
        unsafe {
            match self.ty {
                Type::Ref(_) => objects::drop(cx, self.at.cast::<Ref>().replace(Ref::NONE)),
                Type::Value(_) => self.parts(cx).iter().for_each(|part| part.empty(cx)),
                Type::Bool | Type::Byte => self.write(0_u8),
                _ => self.write(0_u64),
            }
        }
    }
}

/// The places for the attributes of an object, or for the parts of a value.
fn fields(cx: &mut Context, shape: usize, mut at: *mut u8, object: Ref) -> Vec<NewPlace> {
    let types = cx.shapes()[shape].layout.fields().into_iter();
    let place = |ty| {
        let place = NewPlace { ty, at, object };
        at = at.wrapping_add(size_of_part(cx, ty));
        place
    };
    types.map(place).collect()
}

/// What [`NewPlace::open`] found.
pub enum Opened {
    /// A place of any other type.
    Plain(NewPlace),
    Sure(NewPlace),
    OneOf(Union),
}

/// A value that can have one of several types, and has none so far.
pub struct Union {
    shape: usize,
    at: *mut u8,
    object: Ref,
}

impl Union {
    pub fn types(&self, cx: &mut Context) -> impl ExactSizeIterator<Item = Type> + use<> {
        cx.shapes()[self.shape].members.iter().map(|member| member.0)
    }

    /// Sets the type to the one at this index. If there was another one before, its value is
    /// dropped.
    pub fn choose(&self, cx: &mut Context, index: usize) -> NewPlace {
        let own = Type::Value(typhon_abi::Shape(self.shape as u16));
        let (ty, place) = cx.shapes()[self.shape].members[index];
        // SAFETY: a union starts with a part that says which type it has, or 0.
        unsafe {
            if self.at.cast::<i64>().read() != 0 {
                NewPlace { ty: own, at: self.at, object: self.object }.empty(cx);
            }
            self.at.cast::<i64>().write(tag(ty));
        }
        NewPlace { ty, at: self.at.wrapping_add(place), object: self.object }
    }
}

/// The places in a new tuple, or in a new list whose length is set.
pub fn new_places(cx: &mut Context, new: Ref) -> Vec<NewPlace> {
    let shape = &cx.shapes()[new.shape_number()];
    match (&shape.layout, start_of(cx, new)) {
        (&(Layout::Row(ty) | Layout::List(ty)), Some(list)) => {
            let place = |index| NewPlace { ty, at: list.items().wrapping_add(index * shape.size), object: new };
            (0..list.length()).map(place).collect()
        }
        _ => fields(cx, new.shape_number(), new.fields().cast_mut(), new),
    }
}

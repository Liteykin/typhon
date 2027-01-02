//! The operations of lists that are too long for compiled code.

use crate::contents::{Wanted, compare};
use crate::heap::Heap;
use crate::large;
use crate::objects::{Header, Ref, Shape, empty, lose, make};
use crate::room::Room;
use crate::text::{self, Text};
use crate::values::{At, NewPlace, Place, Value};
use crate::word::{self, Whole, Word};
use crate::{Context, bytes, exports};
use alloc::{format, string::String, vec, vec::Vec};
use core::cell::Cell;
use core::cmp::Ordering;
use core::marker::PhantomData;
use core::mem::offset_of;
use core::ptr::{null_mut, without_provenance_mut};
use core::slice;
use typhon_abi::{
    Failure, Layout, Type,
    layout::{MOST_ITEMS, PARTS},
};

/// A list, or a tuple of any length, which has the same layout. Compiled code only passes such
/// objects for it.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct List(Ref);

/// The start of a list in memory, and of a dictionary or a set. The offsets of the parts are in
/// [`PARTS`].
#[repr(C)]
pub struct Start {
    header: Header,
    items: Cell<*mut u8>,
    length: Cell<usize>,
    /// The number of items that fit in the memory.
    room: Cell<usize>,
}

const _: () = {
    assert!(offset_of!(Start, items) == PARTS[0] as usize);
    assert!(offset_of!(Start, length) == PARTS[1] as usize);
    assert!(offset_of!(Start, room) == PARTS[2] as usize);
};

/// The capacity of a list that grows for the first time.
const FIRST: usize = 4;

/// Where the items of a list seem to be while they are hidden. The address is never used, because
/// the length is 0.
const HIDDEN: *mut u8 = without_provenance_mut(16);

impl Start {
    /// An empty list with the header of a new object.
    pub fn new(header: Header) -> Start {
        Start { header, items: Cell::new(null_mut()), length: Cell::new(0), room: Cell::new(0) }
    }

    pub fn swap_headers(&mut self, other: &mut Start) {
        core::mem::swap(&mut self.header, &mut other.header);
    }

    fn set(&self, items: *mut u8, length: usize, room: usize) {
        self.items.set(items);
        self.length.set(length);
        self.room.set(room);
    }

    /// Swaps the items of two lists.
    fn swap(&self, other: &Start) {
        self.items.swap(&other.items);
        self.length.swap(&other.length);
        self.room.swap(&other.room);
    }

    pub fn items(&self) -> *mut u8 {
        self.items.get()
    }

    pub fn length(&self) -> usize {
        self.length.get()
    }

    /// Sets the number of items.
    ///
    /// # Safety
    /// All of them must have been written.
    pub unsafe fn set_length(&self, length: usize) {
        debug_assert!(length <= self.room(), "there is no room");
        self.length.set(length);
    }

    /// Removes all items from this index on, without dropping them.
    pub fn shorten(&self, length: usize) {
        assert!(length <= self.length(), "this is longer");
        self.length.set(length);
    }

    pub fn room(&self) -> usize {
        self.room.get()
    }

    /// Gives back the memory of the items, without dropping them.
    ///
    /// # Safety
    /// `size` must be the size of an item.
    pub unsafe fn give_items_back(&self, cx: &mut Context, size: usize) {
        if self.room() > 0 {
            // SAFETY: `reserve` got this much memory, and it isn't used any more.
            unsafe { cx.heap.give_back(self.items(), self.room() * size) };
        }
        self.set(null_mut(), 0, 0);
    }

    /// Makes room for this many items. Returns `false` if there isn't enough memory.
    fn reserve(&self, cx: &mut Context, size: usize, room: usize) -> bool {
        self.reserve_with(size, room, |old, new| {
            if old == 0 { cx.heap.try_get(new) } else { cx.heap.resize(self.items(), old, new) }
        })
    }

    /// The same for the entries of a dictionary or a set, see `Heap::replace`.
    ///
    /// # Safety
    /// `size` must be the size of an entry.
    pub unsafe fn reserve_entries(&self, cx: &mut Context, size: usize, room: usize) -> bool {
        self.reserve_with(size, room, |old, new| cx.heap.replace(self.items(), self.length() * size, old, new))
    }

    #[inline(always)]
    fn reserve_with(&self, size: usize, room: usize, resize: impl FnOnce(usize, usize) -> Option<*mut u8>) -> bool {
        if room <= self.room() {
            return true;
        }
        // The compiler relies on this limit.
        if room > MOST_ITEMS {
            return false;
        }
        // Small pieces of memory come in steps of 16 bytes.
        let room = match size {
            1 => room.next_multiple_of(16),
            8 => room.next_multiple_of(2),
            _ => {
                let spare = (room * size).wrapping_neg() % 16;
                if spare < size { room } else { room + spare / size }
            }
        };
        let Some(items) = resize(self.room() * size, room * size) else { return false };
        self.items.set(items);
        self.room.set(room);
        true
    }

    /// Makes room for one more item, if there is none.
    fn grow(&self, cx: &mut Context, size: usize) -> bool {
        self.length() < self.room() || self.reserve(cx, size, (2 * self.room()).max(FIRST))
    }

    /// Writes bytes behind the last item, where there must be room for them.
    fn put_behind(&self, size: usize, bytes: &[u8]) {
        let used = self.length() * size;
        assert!(used + bytes.len() <= self.room() * size, "there is no room");
        // SAFETY: there is room, and no reference to memory behind the items exists.
        unsafe { self.items().add(used).copy_from_nonoverlapping(bytes.as_ptr(), bytes.len()) };
    }

    /// Adds this many items that are all zeros. There must be room for them.
    fn add_zeros(&self, size: usize, count: usize) {
        let length = self.length();
        assert!(length + count <= self.room(), "there is no room");
        if count > 0 {
            // SAFETY: there is room, and no reference to memory behind the items exists.
            unsafe {
                self.items().add(length * size).write_bytes(0, count * size);
                self.set_length(length + count);
            }
        }
    }

    /// Replaces `count` items with these bytes, and moves the items after them. There must be room
    /// for all of it.
    fn splice(&self, size: usize, first: usize, count: usize, bytes: &[u8]) {
        let after = first + count;
        let (used, length) = (self.length() * size, self.length() - count + bytes.len() / size);
        assert!(after <= self.length() && length <= self.room(), "there is no room");
        if self.room() > 0 {
            // SAFETY: all of this is in the memory of the items, and the bytes are somewhere else.
            unsafe {
                let at = self.items().add(first * size);
                at.add(bytes.len()).copy_from(self.items().add(after * size), used - after * size);
                at.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
                self.set_length(length);
            }
        }
    }

    /// Adds copies of the items of another list or map, which can also be in the same object. There
    /// must be room for them.
    #[inline(always)]
    pub fn add(&self, cx: &mut Context, own: Ref, more: Items) {
        if more.count == 0 {
            return;
        }
        if own.shape_number() != more.owner.shape_number() {
            more.fit_into(cx, own);
        }
        match more.adopted(cx, own) {
            None => self.put_behind(more.shape.size, more.bytes),
            Some(adopted) => self.put_behind(more.shape.size, &adopted),
        }
        if more.shape.has_links() {
            more.keep();
        }
        self.length.update(|length| length + more.count);
    }
}

/// Some items next to each other, and their shape.
#[derive(Clone, Copy)]
pub struct Items<'l> {
    bytes: &'l [u8],
    count: usize,
    shape: &'l Shape,
    /// The object that contains them.
    owner: Ref,
}

impl<'l> Items<'l> {
    /// All items of a list, or all entries of a dictionary or a set.
    ///
    /// # Safety
    /// The shape must be that of the object, and `start` must be its start.
    pub unsafe fn of(shape: &'l Shape, start: &Start, owner: Ref) -> Items<'l> {
        let bytes = match start.length() {
            0 => &[],
            // SAFETY: the shape says how large each of them is.
            length => unsafe { slice::from_raw_parts(start.items(), length * shape.size) },
        };
        Items { bytes, count: start.length(), shape, owner }
    }

    pub fn count(self) -> usize {
        self.count
    }

    fn part(self, first: usize, count: usize) -> Items<'l> {
        Items { bytes: &self.bytes[first * self.shape.size..][..count * self.shape.size], count, ..self }
    }

    /// The place of one of the items.
    pub fn place(self, index: usize) -> Place<'l> {
        let at = At::inside(self.owner, self.part(index, 1).bytes.as_ptr());
        // SAFETY: the item is there, and the shape says which type it has.
        unsafe { Place::new(item(self.shape), at) }
    }

    /// The numbers and texts at the start of every item, and whether the items consist of nothing
    /// else.
    pub fn columns(self, cx: &mut Context) -> (Vec<Column<'l>>, bool) {
        let (mut columns, ty) = (vec![], item(self.shape));
        let is_all = self.add_columns(cx, ty, &mut 0, &mut columns);
        (columns, is_all)
    }

    fn add_columns(self, cx: &mut Context, ty: Type, at: &mut usize, out: &mut Vec<Column<'l>>) -> bool {
        out.push(match ty {
            Type::Int => Column::Ints(self.column(*at)),
            Type::Bool | Type::Byte => Column::Bytes(self.column(*at)),
            Type::Float => Column::Floats(self.column(*at)),
            Type::Text => Column::Texts(self.column(*at)),
            Type::Value(shape) => {
                let Layout::Tuple(types) = &cx.shapes()[shape.0 as usize].layout else { return false };
                return types.iter().all(|&ty| self.add_columns(cx, ty, at, out));
            }
            _ => return false,
        });
        *at += 8;
        true
    }

    fn column<T>(self, at: usize) -> Part<'l, T> {
        Part { items: self, at, count: self.count(), kind: PhantomData }
    }

    /// All objects in the items, without `None`.
    fn objects(self) -> impl Iterator<Item = Ref> {
        let links = self.shape.item_links();
        links.flat_map(move |link| {
            // SAFETY: the shape says that each item has an object or `None` there.
            let object = move |item: &[u8]| unsafe { item.as_ptr().add(link).cast::<Ref>().read() };
            self.bytes.chunks_exact(self.shape.size).map(object).filter(|object| !object.is_none())
        })
    }

    /// Makes sure that the items can also be in an object of another shape.
    #[cold]
    fn fit_into(self, cx: &mut Context, other: Ref) {
        assert!(cx.shapes()[other.shape_number()].takes_items_of(self.shape), "the items are something else");
    }

    /// Adds an owner to all objects in the items.
    fn keep(self) {
        self.objects().for_each(|object| _ = object.keep());
    }

    /// See [`large::adopted`].
    #[inline(always)]
    fn adopted(self, cx: &mut Context, to: Ref) -> Option<Vec<u8>> {
        if cx.large == 0 {
            return None;
        }
        // SAFETY: these are items of the owner.
        unsafe { large::adopted(cx, to, (self.owner, self.bytes), (self.shape.ints(), self.shape.size)) }
    }
}

/// A part that every item has, with its type.
pub enum Column<'l> {
    Ints(Part<'l, i64>),
    Bytes(Part<'l, u8>),
    Floats(Part<'l, f64>),
    Texts(Part<'l, Text>),
}

pub struct Part<'l, T> {
    items: Items<'l>,
    /// The offset of the part in each item.
    at: usize,
    count: usize,
    kind: PhantomData<T>,
}

impl<T: Copy> Part<'_, T> {
    #[inline(always)]
    pub fn get(&self, index: usize) -> T {
        assert!(index < self.count, "there are no more");
        // SAFETY: there is such an item, and it has something of this type there.
        unsafe { self.items.bytes.as_ptr().add(index * self.items.shape.size + self.at).cast::<T>().read() }
    }

    pub fn all(&self) -> impl Iterator<Item = T> {
        (0..self.count).map(|index| self.get(index))
    }
}

/// A type for which all bit patterns are valid.
trait Bits: Copy {}

impl Bits for u8 {}

impl Bits for u64 {}

impl List {
    /// The list that an object is, if it is one.
    pub fn of(cx: &mut Context, object: Ref) -> Option<List> {
        cx.shapes()[object.shape_number()].is_list().then_some(List(object))
    }

    pub fn object(self) -> Ref {
        self.0
    }

    fn start<'l>(self) -> &'l Start {
        // SAFETY: every list starts like this, and it has an owner while a routine runs.
        unsafe { &*(self.0.address() as *const Start) }
    }

    pub fn length(self) -> usize {
        self.start().length()
    }

    pub fn shape<'s>(self, cx: &mut Context) -> &'s Shape {
        &cx.shapes()[self.0.shape_number()]
    }

    pub fn item_type(self, cx: &mut Context) -> Type {
        item(self.shape(cx))
    }

    pub fn items<'l>(self, cx: &mut Context) -> Items<'l> {
        // SAFETY: this is its shape.
        unsafe { Items::of(self.shape(cx), self.start(), self.0) }
    }

    /// The items, if they are ints. In a list with large ones, some can be addresses.
    pub fn ints<'l>(self, cx: &mut Context) -> &'l [i64] {
        self.slice(cx, |ty| ty == Type::Int)
    }

    pub fn floats<'l>(self, cx: &mut Context) -> &'l [f64] {
        self.slice(cx, |ty| ty == Type::Float)
    }

    /// The items, if they are bytes or bools.
    pub fn bytes<'l>(self, cx: &mut Context) -> &'l [u8] {
        self.slice(cx, |ty| matches!(ty, Type::Byte | Type::Bool))
    }

    pub fn texts<'l>(self, cx: &mut Context) -> &'l [Text] {
        self.slice(cx, |ty| ty == Type::Text)
    }

    pub fn objects<'l>(self, cx: &mut Context) -> &'l [Ref] {
        self.slice(cx, |ty| matches!(ty, Type::Ref(_)))
    }

    /// The items as mutable ints or bits of floats.
    pub fn numbers_mut(self, cx: &mut Context) -> &mut [i64] {
        self.slice_mut(cx, |ty| matches!(ty, Type::Int | Type::Float))
    }

    pub fn bytes_mut(self, cx: &mut Context) -> &mut [u8] {
        self.slice_mut(cx, |ty| matches!(ty, Type::Byte | Type::Bool))
    }

    fn slice<'l, T>(self, cx: &mut Context, is_it: impl FnOnce(Type) -> bool) -> &'l [T] {
        assert!(is_it(self.item_type(cx)), "the items are something else");
        match self.length() {
            0 => &[],
            // SAFETY: the callers only ask for a type that these items have.
            length => unsafe { slice::from_raw_parts(self.start().items().cast(), length) },
        }
    }

    fn slice_mut<T>(self, cx: &mut Context, is_it: impl FnOnce(Type) -> bool) -> &mut [T] {
        // In a list with large ints, some of the numbers are addresses.
        assert!(is_it(self.item_type(cx)) && !self.0.has_large(), "the items are something else");
        match self.length() {
            0 => &mut [],
            // SAFETY: the callers only ask for a type that these items have. Nothing else accesses
            // them while the context is borrowed.
            length => unsafe { slice::from_raw_parts_mut(self.start().items().cast(), length) },
        }
    }

    /// The items as pieces of memory, for moving them around.
    #[inline(always)]
    fn memory<T: Bits>(self, cx: &mut Context) -> &mut [T] {
        let (size, piece) = (self.shape(cx).size, size_of::<T>());
        assert!(size.is_multiple_of(piece), "the items have another size");
        match self.length() {
            0 => &mut [],
            // SAFETY: this is their size, and nothing else accesses them while the context is
            // borrowed.
            length => unsafe { slice::from_raw_parts_mut(self.start().items().cast(), length * (size / piece)) },
        }
    }

    /// Adds an item, which must be of the type that the list has.
    #[inline(always)]
    fn push(self, cx: &mut Context, item: [u8; 8]) -> bool {
        let start = self.start();
        if !start.grow(cx, item.len()) {
            return false;
        }
        let length = start.length();
        // SAFETY: there is room for one more item, and no reference to that memory exists.
        unsafe { start.items().cast::<[u8; 8]>().add(length).write(item) };
        start.length.set(length + 1);
        true
    }

    /// Removes all items from this index on. They must not contain objects.
    pub fn cut(self, cx: &mut Context, length: usize) {
        assert!(length <= self.length() && !self.shape(cx).has_links(), "these can't simply go away");
        self.start().shorten(length);
    }
}

/// The type of the items.
fn item(shape: &Shape) -> Type {
    if let Layout::List(item) | Layout::Row(item) = shape.layout {
        item
    } else {
        unreachable!("compiled code only passes lists here")
    }
}

/// The position that an index means. Below zero, it counts from the end.
fn from_end(index: i64, length: usize) -> i64 {
    if index < 0 { index + length as i64 } else { index }
}

pub fn no_memory(cx: &mut Context) -> Ref {
    cx.fail::<()>(Failure::OutOfMemory);
    Ref::NONE
}

/// Refuses to make a single object of such a size, which a program can handle.
pub fn too_much(cx: &mut Context) -> Ref {
    cx.fail::<()>(Failure::TooMuchMemory);
    Ref::NONE
}

/// A new list without items, but with room for some.
#[inline]
pub fn with_room(cx: &mut Context, shape: usize, room: usize) -> Option<List> {
    // There is nothing to copy, so any piece of memory is as good as another.
    with_memory(cx, shape, room, Heap::try_get)
}

#[inline]
fn with_memory(
    cx: &mut Context,
    shape: usize,
    room: usize,
    get: impl FnOnce(&mut Heap, usize) -> Option<*mut u8>,
) -> Option<List> {
    let (is_list, size) = (cx.shapes()[shape].is_list(), cx.shapes()[shape].size);
    assert!(is_list, "this is the shape of something else");
    // SAFETY: a list only has the parts that are written right after this.
    let new = List(unsafe { make(cx, shape) });
    new.start().set(null_mut(), 0, 0);
    if room == 0 || new.start().reserve_with(size, room, |_, new| get(&mut cx.heap, new)) {
        return Some(new);
    }
    lose(cx, new.0);
    empty(cx);
    None
}

/// The same with this many items that are all zeros.
pub fn with_length(cx: &mut Context, shape: usize, length: usize) -> Option<List> {
    let new = with_memory(cx, shape, length, Heap::try_get_zeros)?;
    // SAFETY: there is room for so many, and all of it is zero.
    unsafe { new.start().set_length(length) };
    Some(new)
}

/// A new object with `length` bytes, all of which `write` has to write. If `write` returns `false`,
/// there is no object.
pub fn fill(
    cx: &mut Context,
    shape: usize,
    length: usize,
    write: impl FnOnce(&mut Context, &mut Room) -> bool,
) -> Option<Ref> {
    assert!(bytes::is_it(&cx.shapes()[shape].layout), "this is the shape of something else");
    let Some(new) = with_room(cx, shape, length) else { return Some(no_memory(cx)) };
    let room = match length {
        0 => &mut [][..],
        // SAFETY: there is room for this much, and nothing else accesses it.
        _ => unsafe { slice::from_raw_parts_mut(new.start().items().cast(), length) },
    };
    let mut room = Room::new(room);
    if write(cx, &mut room) && room.is_full() {
        // SAFETY: all of them were written.
        unsafe { new.start().set_length(length) };
        return Some(new.0);
    }
    lose(cx, new.0);
    None
}

/// A new list for compiled code, which writes the items itself.
///
/// # Safety
/// No item may be read before it is written.
pub unsafe fn new(cx: &mut Context, shape: usize, length: i64) -> Ref {
    // A length below zero stands for one of more than 63 bits.
    let length = usize::try_from(length).unwrap_or(usize::MAX);
    let Some(new) = with_room(cx, shape, length) else { return too_much(cx) };
    // SAFETY: the caller promises not to read them before they are written.
    unsafe { new.start().set_length(length) };
    new.0
}

/// A new list whose items are all zeros.
pub fn zeros(cx: &mut Context, shape: usize, length: i64) -> Ref {
    let length = usize::try_from(length).unwrap_or(usize::MAX);
    let Some(new) = with_length(cx, shape, length) else { return too_much(cx) };
    new.0
}

/// A list of texts that is filled one by one.
pub struct Texts(List);

impl Texts {
    pub fn new(cx: &mut Context, shape: usize, room: usize) -> Option<Texts> {
        let new = with_room(cx, shape, room)?;
        assert!(new.item_type(cx) == Type::Text, "this is a list of something else");
        Some(Texts(new))
    }

    /// Adds a text, which the list then owns. Returns `false` if there isn't enough memory.
    #[inline(always)]
    pub fn push(&mut self, cx: &mut Context, text: Text) -> bool {
        self.0.push(cx, text.object().address().to_ne_bytes())
    }

    pub fn list(&self) -> List {
        self.0
    }
}

/// Adds a text, which the list then owns.
pub fn push_text(cx: &mut Context, list: List, text: Text) -> bool {
    assert!(list.item_type(cx) == Type::Text, "this is a list of something else");
    Texts(list).push(cx, text)
}

pub fn push_int(cx: &mut Context, list: List, number: i64) -> bool {
    assert!(list.item_type(cx) == Type::Int && !list.0.has_large(), "this is a list of something else");
    list.push(cx, number.to_ne_bytes())
}

/// Makes room for one more item. Returns `false` if there isn't enough memory.
pub fn make_room(cx: &mut Context, list: List) -> bool {
    let size = list.shape(cx).size;
    list.start().grow(cx, size)
}

/// An empty place for one more item at the end of a list. `None` if there isn't enough memory.
#[inline(always)]
pub fn blank(cx: &mut Context, list: List) -> Option<NewPlace> {
    let (shape, start) = (list.shape(cx), list.start());
    if !start.grow(cx, shape.size) {
        return None;
    }
    let at = start.items().wrapping_add(start.length() * shape.size);
    start.add_zeros(shape.size, 1);
    // SAFETY: this is the item that was just added, and nothing is in it yet.
    Some(unsafe { NewPlace::new(item(shape), at, list.0) })
}

/// Changes the length of a list of ints or bytes, whose contents are undefined after that. Returns
/// `false` if there isn't enough memory.
pub fn resize(cx: &mut Context, list: List, length: usize) -> bool {
    let (shape, start) = (list.shape(cx), list.start());
    assert!(!shape.has_links() && !list.0.has_large(), "this is a list of something else");
    // What grows in steps doesn't move at each of them.
    let steps = if length > start.room() { start.room() + start.room() / 2 } else { 0 };
    if !start.reserve(cx, shape.size, length.max(steps)) {
        return false;
    }
    start.shorten(start.length().min(length));
    start.add_zeros(shape.size, length - start.length());
    true
}

pub fn grow(cx: &mut Context, list: List) {
    let size = list.shape(cx).size;
    if !list.start().reserve(cx, size, (2 * list.start().room()).max(FIRST)) {
        cx.fail(Failure::OutOfMemory)
    }
}

pub fn open_gap(cx: &mut Context, list: List, index: i64) -> i64 {
    let (size, start) = (list.shape(cx).size, list.start());
    if !start.grow(cx, size) {
        return cx.fail(Failure::OutOfMemory);
    }
    let length = start.length();
    let place = from_end(index, length).clamp(0, length as i64) as usize;
    // SAFETY: there is room for one more item, and the place is at most the length.
    unsafe {
        let gap = start.items().add(place * size);
        gap.add(size).copy_from(gap, (length - place) * size);
        start.set_length(length + 1);
    }
    place as i64
}

pub fn move_last(cx: &mut Context, list: List, index: i64) {
    let (shape, length) = (list.shape(cx), list.length());
    if length == 0 {
        if bytes::is_it(&shape.layout) {
            cx.fail_with(Failure::PopFromEmpty, "pop from empty bytearray".into());
        }
        return cx.fail(Failure::PopFromEmpty);
    }
    let place = from_end(index, length);
    if !(0..length as i64).contains(&place) {
        return cx.fail(Failure::PopOutOfRange);
    }
    list.memory::<u8>(cx)[place as usize * shape.size..].rotate_left(shape.size);
}

pub fn extend(cx: &mut Context, list: List, other: List) {
    let (size, start) = (list.shape(cx).size, list.start());
    let needed = start.length() + other.length();
    if needed > start.room() && !start.reserve(cx, size, needed.max(2 * start.room())) {
        return cx.fail(Failure::OutOfMemory);
    }
    // Both can be the same list, whose items may have moved.
    let more = other.items(cx);
    start.add(cx, list.0, more);
}

pub fn copy(cx: &mut Context, list: List, shape: i64) -> Ref {
    repeated(cx, list, 1, shape as usize).unwrap_or_else(|| no_memory(cx))
}

pub fn concat(cx: &mut Context, first: List, second: List) -> Ref {
    let (a, b, shape) = (first.items(cx), second.items(cx), first.0.shape_number());
    let Some(new) = with_room(cx, shape, a.count() + b.count()) else { return no_memory(cx) };
    new.start().add(cx, new.0, a);
    new.start().add(cx, new.0, b);
    new.0
}

pub fn repeat(cx: &mut Context, list: List, times: i64) -> Ref {
    repeated(cx, list, times, list.0.shape_number()).unwrap_or_else(|| too_much(cx))
}

fn repeated(cx: &mut Context, list: List, times: i64, new: usize) -> Option<Ref> {
    let items = list.items(cx);
    let times = if list.length() == 0 { 0 } else { times.max(0) as usize };
    let length = list.length().saturating_mul(times);
    if items.bytes.iter().all(|&byte| byte == 0) {
        return with_length(cx, new, length).map(List::object);
    }
    let new = with_room(cx, new, length)?;
    new.start().add(cx, new.0, items.part(0, length.min(items.count())));
    // What is there already is copied, so that there are few and large steps.
    while new.length() < length {
        let part = new.items(cx).part(0, new.length().min(length - new.length()));
        new.start().add(cx, new.0, part);
    }
    Some(new.0)
}

/// The number of items in a slice, and the first one. A bound below zero counts from the end.
pub fn slice_of(length: usize, start: i64, stop: i64, step: i64) -> (usize, usize) {
    let (low, high) = if step < 0 { (-1, length as i64 - 1) } else { (0, length as i64) };
    let [start, stop] = [start, stop].map(|at| from_end(at, length).clamp(low, high));
    let way = if step < 0 { start - stop } else { stop - start };
    if way <= 0 { (0, 0) } else { (((way as u64 - 1) / step.unsigned_abs()) as usize + 1, start as usize) }
}

pub fn slice(cx: &mut Context, list: List, start: i64, stop: i64, step: i64) -> Ref {
    let items = list.items(cx);
    let (count, first) = slice_of(list.length(), start, stop, step);
    let Some(new) = with_room(cx, list.0.shape_number(), count) else { return no_memory(cx) };
    if count == 0 {
        return new.0;
    }
    if step == 1 && !items.shape.has_links() && !list.0.has_large() {
        let bytes = items.part(first, count).bytes;
        // SAFETY: the new list has room for these plain items and no other owner.
        unsafe {
            text::copy(bytes, slice::from_raw_parts_mut(new.start().items().cast(), bytes.len()));
            new.start().set_length(count);
        }
        return new.0;
    }
    let mut add = |first: i64, count| new.start().add(cx, new.0, items.part(first as usize, count));
    match step {
        1 => add(first as i64, count),
        _ => (0..count as i64).for_each(|index| add(first as i64 + index * step, 1)),
    }
    new.0
}

/// Replaces a slice of a list with the items of `more`. If that is `None`, it only removes the
/// slice.
pub fn replace(cx: &mut Context, list: List, more: Ref, start: i64, stop: i64, step: i64) {
    // A list that is inserted into itself is copied first.
    let own = if more == list.0 { repeat(cx, list, 1) } else { Ref::NONE };
    let from = if own.is_none() { more } else { own };
    let new = match from.is_none() {
        true => None,
        false => List::of(cx, from),
    };
    let new = new.map_or(list.items(cx).part(0, 0), |new| new.items(cx));
    let adopted = new.adopted(cx, list.0);
    let new = Items { bytes: adopted.as_deref().unwrap_or(new.bytes), ..new };
    let done = list.replace(cx, new, more.is_none(), (start, stop, step));
    if !own.is_none() {
        lose(cx, own);
    }
    empty(cx);
    if let Err((failure, text)) = done {
        cx.fail_with(failure, text)
    }
}

impl List {
    /// Replaces items with new ones, or only removes them.
    fn replace(
        self,
        cx: &mut Context,
        new: Items,
        only_out: bool,
        (start, stop, step): (i64, i64, i64),
    ) -> Result<(), (Failure, String)> {
        let (size, added, old) = (self.shape(cx).size, new.count(), self.length());
        let (count, first) = slice_of(old, start, stop, step);
        if step != 1 && !only_out && added != count {
            let text = format!("attempt to assign sequence of size {added} to extended slice of size {count}");
            return Err((Failure::SliceSize, text));
        }
        let first = if count == 0 { from_end(start, old).clamp(0, old as i64) as usize } else { first };
        let places = (0..count as i64).map(|index| (first as i64 + index * step) as usize);
        let (length, room) = (old + added - count, self.start().room());
        if length > room && !self.start().reserve(cx, size, length.max(2 * room)) {
            return Err((Failure::OutOfMemory, String::new()));
        }
        let items = self.items(cx);
        if items.shape.has_links() {
            // Objects that are in both must not be freed in between.
            new.keep();
            // What is lost last goes away first. That is the end of a slice without a step, the lowest
            // place of one with a step that is removed, and else the start of the slice.
            let is_reversed = step > 1 || step < 0 && !only_out;
            for index in 0..count {
                let index = if is_reversed { count - 1 - index } else { index } as i64;
                let item = items.part((first as i64 + index * step) as usize, 1);
                item.objects().for_each(|object| _ = lose(cx, object));
            }
        }
        if step == 1 {
            self.start().splice(size, first, count, new.bytes);
        } else if only_out && count > 0 {
            // The items between the removed ones are moved together.
            let step = step.unsigned_abs() as usize;
            let low = places.clone().min().unwrap_or(0);
            let stays = |&place: &usize| place < low || (place - low) % step != 0 || (place - low) / step >= count;
            let items = self.memory::<u8>(cx);
            for (next, place) in (0..old).filter(stays).enumerate() {
                items.copy_within(place * size..(place + 1) * size, next * size);
            }
            self.start().shorten(length);
        } else {
            let items = self.memory::<u8>(cx);
            for (place, item) in places.zip(new.bytes.chunks_exact(size)) {
                items[place * size..][..size].copy_from_slice(item);
            }
        }
        Ok(())
    }
}

pub fn clear(cx: &mut Context, list: List) {
    if list.start().room() == 0 {
        return;
    }
    let items = list.items(cx);
    items.objects().for_each(|object| _ = lose(cx, object));
    // SAFETY: the shape is that of the list.
    unsafe { list.start().give_items_back(cx, items.shape.size) };
    if list.0.has_large() {
        large::forget(cx, list.0);
    }
    empty(cx);
}

pub fn reverse(cx: &mut Context, list: List) {
    match list.shape(cx).size {
        1 => list.memory::<u8>(cx).reverse(),
        8 => list.memory::<u64>(cx).reverse(),
        size => {
            let items = list.memory::<u8>(cx);
            let middle = items.len() / size / 2 * size;
            let (front, back) = items.split_at_mut(middle);
            front.chunks_exact_mut(size).zip(back.rchunks_exact_mut(size)).for_each(|(a, b)| a.swap_with_slice(b));
        }
    }
}

/// Changes the order of a list's items.
///
/// # Safety
/// The order must contain the index of each item exactly once.
pub unsafe fn arrange(cx: &mut Context, list: List, order: impl Iterator<Item = u32>) {
    let size = list.shape(cx).size;
    if size == 8 {
        let items = list.memory::<u64>(cx);
        let new: Vec<u64> = order.map(|place| items[place as usize]).collect();
        items.copy_from_slice(&new);
    } else {
        let items = list.memory::<u8>(cx);
        let mut new = Vec::with_capacity(items.len());
        order.for_each(|place| new.extend_from_slice(&items[place as usize * size..][..size]));
        items.copy_from_slice(&new);
    }
}

/// Moves the items into a new object, unless their memory is far larger than they are.
pub fn taken(cx: &mut Context, list: List, shape: usize) -> Ref {
    if list.start().room() > 2 * list.length() + 64 {
        let new = copy(cx, list, shape as i64);
        if !new.is_none() {
            clear(cx, list);
        }
        return new;
    }
    let Some(new) = with_room(cx, shape, 0) else { return no_memory(cx) };
    new.start().swap(list.start());
    new.0
}

pub fn hide(cx: &mut Context, list: List) -> Ref {
    let Some(new) = with_room(cx, list.0.shape_number(), 0) else { return no_memory(cx) };
    new.start().swap(list.start());
    list.start().set(HIDDEN, 0, 0);
    large::swap(cx, list.0, new.0);
    new.0
}

pub fn show(cx: &mut Context, list: List, hidden: List) -> bool {
    large::swap(cx, list.0, hidden.0);
    let is_same = list.start().items() == HIDDEN;
    list.start().swap(hidden.start());
    is_same
}

pub fn has_int(cx: &mut Context, list: List, wanted: i64, start: i64, stop: i64) -> i64 {
    if cx.large != 0 && list.0.has_large() {
        return has_whole(cx, list, Whole::Plain(wanted), start, stop);
    }
    match list.item_type(cx) {
        // Compiled code makes sure that this is less than 256 for bytes.
        Type::Bool | Type::Byte => place_of(list.bytes(cx), wanted as u8, start, stop),
        #[cfg(target_arch = "x86_64")]
        _ => place_of_int(list.ints(cx), wanted, start, stop),
        #[cfg(not(target_arch = "x86_64"))]
        _ => place_of(list.ints(cx), wanted, start, stop),
    }
}

pub fn has_word(cx: &mut Context, list: List, wanted: Word, start: i64, stop: i64) -> i64 {
    match word::fits(wanted) {
        Some(wanted) => exports::ListHasInt(cx, list, wanted, start, stop),
        None if list.0.has_large() => has_whole(cx, list, Whole::Large(wanted), start, stop),
        None => 0,
    }
}

/// The same for a list with large ints.
fn has_whole(cx: &mut Context, list: List, wanted: Whole, start: i64, stop: i64) -> i64 {
    let items = list.items(cx);
    let (count, first) = slice_of(items.count(), start, stop, 1);
    let is_it = |&place: &usize| match items.place(place).value(cx) {
        Some(Value::Int(item)) => item.order(wanted).is_eq(),
        _ => false,
    };
    (first..first + count).find(is_it).map_or(0, |place| place as i64 + 1)
}

pub fn has_float(cx: &mut Context, list: List, wanted: f64, start: i64, stop: i64) -> i64 {
    let items = list.floats(cx);
    let (count, first) = slice_of(items.len(), start, stop, 1);
    if wanted.is_nan() && items[first..first + count].iter().any(|x| x.is_nan()) {
        // Python also finds the same object, even if it isn't equal to itself.
        return cx.fail(Failure::NanInList);
    }
    place_of(items, wanted, start, stop)
}

/// Compare eight low halves with SSE2, then check the full integers in list order on a hit.
#[cfg(target_arch = "x86_64")]
fn place_of_int(items: &[i64], wanted: i64, start: i64, stop: i64) -> i64 {
    use core::arch::x86_64::*;
    let (count, first) = slice_of(items.len(), start, stop, 1);
    let mut left = &items[first..first + count];
    while let Some((block, rest)) = left.split_first_chunk::<8>() {
        // SAFETY: every x86-64 processor has SSE2. Each unaligned load reads two of the eight integers.
        let hit = unsafe {
            let at = block.as_ptr();
            let low = |i| {
                _mm_castps_si128(_mm_shuffle_ps::<0x88>(
                    _mm_loadu_ps(at.add(i).cast()),
                    _mm_loadu_ps(at.add(i + 2).cast()),
                ))
            };
            let target = _mm_set1_epi32(wanted as i32);
            let hits = _mm_or_si128(_mm_cmpeq_epi32(low(0), target), _mm_cmpeq_epi32(low(4), target));
            _mm_movemask_epi8(hits) != 0
        };
        if hit && block.contains(&wanted) {
            break;
        }
        left = rest;
    }
    left.iter().position(|&item| item == wanted).map_or(0, |i| (first + count - left.len() + i) as i64 + 1)
}

/// The index of an item between two places, plus one, or 0 if there is none.
fn place_of<T: PartialEq + Copy>(items: &[T], wanted: T, start: i64, stop: i64) -> i64 {
    let (count, first) = slice_of(items.len(), start, stop, 1);
    let items = &items[first..first + count];
    // Testing a whole block needs no jumps, so the processor compares many items at once.
    let has_it = |items: &[T]| items.iter().fold(false, |found, &item| found | (item == wanted));
    let start = 32 * items.as_chunks::<32>().0.iter().take_while(|block| !has_it(&block[..])).count();
    let start = start + 8 * items[start..].as_chunks::<8>().0.iter().take_while(|block| !has_it(&block[..])).count();
    let place = match items[start..].first_chunk::<8>() {
        // It is one of these. The last one that is found counts, and that is the first in the list.
        Some(block) => Some((0..8).rev().fold(0, |place, index| if block[index] == wanted { index } else { place })),
        None => items[start..].iter().position(|&item| item == wanted),
    };
    place.map_or(0, |place| (first + start + place) as i64 + 1)
}

pub fn has_object(cx: &mut Context, list: List, wanted: Ref, start: i64, stop: i64) -> i64 {
    let (items, mut unclear) = (list.items(cx), None);
    let (count, first) = slice_of(items.count(), start, stop, 1);
    for index in first..first + count {
        match compare(cx, items.place(index), Place::object(&wanted), Wanted::Equality) {
            // An item before this one may have been the same object.
            Ok(Some(Ordering::Equal)) if unclear.is_none() => return index as i64 + 1,
            Ok(_) => {}
            Err(failure @ Failure::NanInList) => unclear = Some(failure),
            Err(failure) => return cx.fail(failure),
        }
    }
    unclear.map_or(0, |failure| cx.fail(failure))
}

/// Adds the rounding errors at the end, like CPython since 3.12 (Neumaier, 1974).
pub fn sum(cx: &mut Context, list: List, start: f64) -> f64 {
    let (mut sum, mut lost) = (start, 0.0);
    for &item in list.floats(cx) {
        let next = sum + item;
        lost += if sum.abs() >= item.abs() { (sum - next) + item } else { (item - next) + sum };
        sum = next;
    }
    sum_end(cx, sum, lost)
}

pub fn sum_end(_: &mut Context, sum: f64, lost: f64) -> f64 {
    if lost != 0.0 && lost.is_finite() { sum + lost } else { sum }
}

pub fn not_as_many(cx: &mut Context, found: i64, wanted: i64, or_more: i64) {
    let (failure, amount) = match found > wanted {
        true => (Failure::TooManyParts, "too many"),
        false => (Failure::TooFewParts, "not enough"),
    };
    let least = if or_more != 0 { "at least " } else { "" };
    // This number stands for a generator that has more values than expected.
    let found = if found == i64::MAX { String::new() } else { format!(", got {found}") };
    cx.fail_with(failure, format!("{amount} values to unpack (expected {least}{wanted}{found})"));
}

/// Python also counts the arguments that came `before` the items.
pub fn wrong_count(cx: &mut Context, lines: Text, count: i64, before: i64) {
    let (mut line, mut left) = ("", count);
    for next in lines.str().split('\n') {
        line = next;
        if left == 0 {
            break;
        }
        left -= 1;
    }
    let message = match line.split_once('#') {
        Some((start, end)) => format!("{start}{}{end}", count + before),
        None => line.into(),
    };
    cx.fail_with(Failure::OtherCount, message);
}

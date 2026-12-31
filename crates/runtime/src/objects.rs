//! Objects: their layout in memory, and how they are freed.
//!
//! Every object counts its owners, and is freed right after the last one is gone. That misses
//! objects that own each other in a cycle. So whenever an object that can be in a cycle loses an
//! owner, but not the last one, it is noted. From time to time, the noted objects are searched for
//! cycles (Bacon and Rajan, 2001): without the owners that the objects are to each other, those
//! that have none left are only kept alive by their own cycle.

use crate::copies::is_based;
use crate::keys::{Kind, Way};
use crate::large;
use crate::lists::Start;
use crate::maps::Map;
use crate::text::Text;
use crate::{Context, exports, free_pieces, hooks};
use alloc::{vec, vec::Vec};
use core::cell::{Cell, OnceCell};
use core::ptr::null_mut;
use typhon_abi::layout::{self, Equality, NOTED, OWNERS, SHAPE};
use typhon_abi::{Hook, Layout, Type};

/// The start of everything that counts its owners: their number in the lowest 40 bits, then flags,
/// and the shape in the highest 16.
#[repr(C)]
pub struct Header(u64);

const OWNER: u64 = 1;
/// It has no owner any more, and only exists because it is noted.
const EMPTY: u64 = 1 << 41;
/// During the search for cycles: the owners among the objects around it were subtracted.
const GRAY: u64 = 1 << 42;
/// During the search for cycles: it had no other owners.
const WHITE: u64 = 1 << 43;
/// It is being printed.
const OPEN: u64 = 1 << 44;
/// Its owners aren't counted, because it is a part of the code or never freed.
const FOREVER: u64 = layout::FOREVER;
/// A file belongs to it, which has to be closed.
const HAS_FILE: u64 = 1 << 46;
/// It has ints that need more than 64 bits. See `large.rs`.
const HAS_LARGE: u64 = 1 << 47;

impl Header {
    /// The headers of a new text, and of one that is never freed.
    pub const TEXT: Header = Header((typhon_abi::Shape::TEXT.0 as u64) << SHAPE | OWNER);
    pub const TEXT_FOREVER: Header = Header(Header::TEXT.0 | FOREVER);
    /// See `large.rs`.
    pub const ALONE: Header = Header(FOREVER | HAS_LARGE);
}

/// The number of noted objects that starts a search for cycles. Debug builds search much more
/// often, to find mistakes in it.
const FEW: usize = if cfg!(debug_assertions) { 10 } else { 10_000 };

/// The address of an object that has an owner, or null for `None`. Compiled code only passes on
/// addresses that it got from the runtime.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ref(*mut Header);

impl Ref {
    pub const NONE: Ref = Ref(null_mut());

    /// # Safety
    /// `address` must be the address of an object, or 0.
    pub unsafe fn at(address: usize) -> Ref {
        Ref(address as *mut Header)
    }

    pub fn is_none(self) -> bool {
        self.0.is_null()
    }

    /// The start of a list for this new object, with its header.
    pub fn empty_list(mut self) -> Start {
        Start::new(Header(*self.header()))
    }

    fn header(&mut self) -> &mut u64 {
        debug_assert!(!self.is_none());
        // SAFETY: the object has an owner, or this module is freeing it. There is a single thread,
        // and no such reference is kept.
        unsafe { &mut (*self.0).0 }
    }

    fn has(mut self, flag: u64) -> bool {
        *self.header() & flag != 0
    }

    fn set(mut self, flag: u64) {
        *self.header() |= flag;
    }

    fn unset(mut self, flag: u64) {
        *self.header() &= !flag;
    }

    pub fn owners(mut self) -> u64 {
        *self.header() & OWNERS
    }

    pub fn shape_number(mut self) -> usize {
        (*self.header() >> SHAPE) as usize
    }

    /// Removes an owner, while the caller is another one that will drop the object later.
    pub fn lose_one_of_more(mut self) {
        if !self.has(FOREVER) {
            debug_assert!(self.owners() > 1, "the caller is one too");
            *self.header() -= OWNER;
        }
    }

    /// Adds an owner, if there is an object.
    pub fn keep(mut self) -> Ref {
        if !self.is_none() && !self.has(FOREVER) {
            *self.header() += OWNER;
        }
        self
    }

    /// Whether it is a part of the program itself, such as a text in quotes.
    pub fn is_forever(self) -> bool {
        self.has(FOREVER)
    }

    /// Whether the caller is the only owner, so it can change the object.
    pub fn has_one_owner(mut self) -> bool {
        *self.header() & (OWNERS | FOREVER) == OWNER
    }

    /// Notes that a file belongs to this object.
    pub fn hold(self) {
        self.set(HAS_FILE);
    }

    pub fn let_go(self) {
        self.unset(HAS_FILE);
    }

    /// Whether it has ints that need more than 64 bits.
    pub fn has_large(self) -> bool {
        self.has(HAS_LARGE)
    }

    pub fn get_large(self) {
        self.set(HAS_LARGE);
    }

    pub fn lose_large(self) {
        self.unset(HAS_LARGE);
    }

    /// Notes that this object is being printed. Returns `false` if it was already.
    pub fn open(self) -> bool {
        let is_new = !self.has(OPEN);
        self.set(OPEN);
        is_new
    }

    /// Whether it is being printed.
    pub fn is_open(self) -> bool {
        self.has(OPEN)
    }

    pub fn close(self) {
        self.unset(OPEN);
    }

    /// How many views there are of a `bytearray`, after a change of their number. Three are too
    /// many to count, so they never get fewer. No circle can have one in it, so the flags for
    /// those are free.
    pub fn count_views(mut self, change: i64) -> i64 {
        const MOST: u64 = (GRAY | WHITE) / GRAY;
        let was = (*self.header() / GRAY) & MOST;
        let now = if was == MOST { was } else { was.saturating_add_signed(change).min(MOST) };
        *self.header() += now * GRAY;
        *self.header() -= was * GRAY;
        now as i64
    }

    pub fn is_text(self) -> bool {
        self.shape_number() == typhon_abi::Shape::TEXT.0 as usize
    }

    pub fn address(self) -> usize {
        self.0 as usize
    }

    /// The address of the first attribute.
    pub fn fields(self) -> *const u8 {
        self.0.wrapping_byte_add(layout::FIELDS as usize).cast()
    }
}

/// A place in an object or in an item of a list that has the address of another object.
#[derive(Clone, Copy)]
pub struct Link {
    /// The offset from the start of the object or of the item.
    pub at: usize,
    pub shape: usize,
    /// Whether this can be a part of a cycle.
    pub in_circle: bool,
}

/// The properties of all objects of a class, or of all lists of a type.
pub struct Shape {
    pub layout: Layout,
    /// The size of an object, or of an item for a list.
    pub size: usize,
    pub links: Vec<Link>,
    /// How much memory a new object needs, without the items of a list.
    pub bytes: usize,
    /// Whether it is a list, or anything else that starts like one.
    has_items: bool,
    /// The offsets of the ints in an item, in an entry, or in the attributes of an object.
    ints: Vec<usize>,
    /// Whether an object can end up owning itself.
    pub in_circle: bool,
    /// For a union: each of its types, and the offset of its place in the value.
    pub members: Vec<(Type, usize)>,
    pub keys: Option<KeyType>,
    /// For sets whose order is the same in every run of CPython.
    is_exact: bool,
    /// Whether it is the root of a class with a `__hash__`.
    has_hash: bool,
    /// How its objects are hashed and compared, once that was needed.
    pub way: OnceCell<Way>,
    /// For a dictionary or a set: what its keys are, if they are objects, once that was needed.
    pub kind: OnceCell<Kind>,
    /// Whether its objects have something to do before they go away.
    has_end: bool,
    /// The same for the `__del__` of a class, once there is such an object.
    has_del: Cell<bool>,
    /// Whether there is nothing to do but to free an object.
    is_leaf: Cell<bool>,
    /// Whether it matters when an object goes away.
    is_watched: Cell<bool>,
    /// Where an item or the object has others, in the order in which Python lets go of them, and in
    /// how many tuples each one is. Only known if that matters.
    order: OnceCell<Vec<(usize, u32)>>,
}

/// The properties of the keys of a dictionary or a set.
#[derive(Clone, Copy)]
pub struct KeyType {
    ty: Type,
    size: usize,
}

impl Shape {
    pub fn is_list(&self) -> bool {
        matches!(self.layout, Layout::List(_) | Layout::Row(_))
    }

    pub fn is_dict(&self) -> bool {
        matches!(self.layout, Layout::Dict(..))
    }

    /// The offset in the context of the free pieces of memory for an object. `None` if it also
    /// gets other memory, or is too large.
    pub fn pieces(&self) -> Option<usize> {
        free_pieces(self.bytes).filter(|_| !self.has_items && !matches!(self.layout, Layout::Text))
    }

    /// The type of the keys.
    pub fn key(&self) -> Type {
        self.keys.map_or(Type::Int, |keys| keys.ty)
    }

    /// The size of the key in each entry.
    pub fn size_of_key(&self) -> usize {
        self.keys.map_or(0, |keys| keys.size)
    }

    #[inline(always)]
    pub fn is_exact(&self) -> bool {
        self.is_exact
    }

    /// The offsets of the ints in an item, in an entry, or in the attributes of an object.
    pub fn ints(&self) -> &[usize] {
        &self.ints
    }

    /// Whether it is a list, or anything else that starts like one.
    pub fn has_items(&self) -> bool {
        self.has_items
    }

    /// Whether the items or entries of an object of the other shape can also be in one of this
    /// shape: they have the same type, or both are objects, whose headers say what they are. Code
    /// for texts never looks at the header, so it needs the same type.
    pub fn takes_items_of(&self, other: &Shape) -> bool {
        let takes = |to: Type, from: Type| to == from || to.is_ref() && from.is_ref() && to != Type::Text;
        match (&self.layout, &other.layout) {
            (&(Layout::List(to) | Layout::Row(to)), &(Layout::List(from) | Layout::Row(from))) => takes(to, from),
            (&Layout::Set(to), &Layout::Set(from)) => takes(to, from),
            (&Layout::Dict(key, value), &Layout::Dict(k, v)) => takes(key, k) && takes(value, v),
            _ => false,
        }
    }

    /// The start of an object of this shape, if it is a list, a dictionary or a set.
    ///
    /// # Safety
    /// `object` must have this shape.
    unsafe fn start_of<'l>(&self, object: Ref) -> Option<&'l Start> {
        // SAFETY: the caller promises that the shape is right, and the object has an owner.
        self.has_items().then(|| unsafe { &*object.0.cast::<Start>() })
    }

    /// The offsets of the objects in an item of a list.
    pub fn item_links(&self) -> impl DoubleEndedIterator<Item = usize> {
        self.links.iter().map(|l| l.at)
    }

    /// The objects that `object` owns, without `None`: those that can be in a cycle with it, or
    /// the others.
    fn links(&self, object: Ref, which: bool) -> impl Iterator<Item = Ref> {
        let links = self.places(object, move |link| link.in_circle == which);
        // SAFETY: there is an object or `None` at each of these places.
        links.map(|place| unsafe { place.read() }).filter(|link| !link.is_none())
    }

    /// The first item and their number. An object without any is a single one.
    fn items_of(&self, object: Ref) -> (*mut u8, usize) {
        // SAFETY: this is the shape of the object.
        let start = unsafe { self.start_of(object) };
        start.map_or((object.0.cast(), 1), |list| (list.items(), list.length()))
    }

    /// The places in `object` that have the addresses of these objects.
    fn places(&self, object: Ref, is_wanted: impl Fn(&Link) -> bool) -> impl Iterator<Item = *mut Ref> {
        let (from, count) = self.items_of(object);
        let links = self.links.iter().filter(move |link| is_wanted(link));
        links.flat_map(move |link| (0..count).map(move |index| from.wrapping_add(index * self.size + link.at).cast()))
    }

    /// Hands over all objects that `object` owns. This is the fastest way to go over them.
    #[inline(always)]
    fn each_link(&self, object: Ref, mut each: impl FnMut(Ref)) {
        let (from, count) = self.items_of(object);
        for link in &self.links {
            for index in 0..count {
                // SAFETY: there is an object or `None` at this place.
                let link = unsafe { from.wrapping_add(link.at + index * self.size).cast::<Ref>().read() };
                if !link.is_none() {
                    each(link);
                }
            }
        }
    }

    /// Replaces each object in `object`, except for `None`.
    pub fn replace_objects(&self, object: Ref, mut other: impl FnMut(Ref) -> Ref) {
        for place in self.all_places(object) {
            // SAFETY: there is an object or `None` at each of these places, and the new one is of
            // the same kind.
            unsafe {
                let old = place.read();
                if !old.is_none() {
                    let new = other(old);
                    assert!(new.is_none() || new.shape_number() == old.shape_number(), "this is another kind");
                    place.write(new);
                }
            }
        }
    }

    /// All places in `object` that have the address of an object, or `None`.
    pub fn all_places(&self, object: Ref) -> impl Iterator<Item = *mut Ref> {
        self.places(object, |_| true)
    }

    pub fn has_links(&self) -> bool {
        !self.links.is_empty()
    }

    pub fn has_del(&self) -> bool {
        self.has_del.get()
    }
}

/// The shapes of a program's objects, and what is needed to free objects.
pub struct Objects {
    shapes: Vec<Shape>,
    /// The shape of `bytes`, once the runtime has made some.
    bytes: Option<usize>,
    noted: Vec<Ref>,
    /// How many objects can be noted before the next search for cycles.
    limit: usize,
    /// Objects without an owner, whose links still have to be followed.
    open: Vec<Ref>,
}

impl Objects {
    pub fn shapes(&self) -> &[Shape] {
        &self.shapes
    }

    pub fn new(layouts: Vec<Layout>) -> Objects {
        // The parts of an object or an item, and its size.
        let parts = |layout: &Layout| {
            let mut all = vec![];
            let types = layout.entry().unwrap_or_else(|| layout.fields());
            types.into_iter().for_each(|ty| layout::parts(&layouts, ty, &mut all));
            all
        };
        let size = |layout: &Layout| match (layout.entry(), &parts(layout)[..]) {
            (Some(_), [Type::Bool | Type::Byte]) => 1,
            (Some(_), parts) => 8 * parts.len(),
            (None, parts) => layout::FIELDS as usize + 8 * parts.len(),
        };
        let keys = |layout: &Layout| {
            let (Layout::Dict(ty, _) | Layout::Set(ty)) = *layout else { return None };
            let is_set = matches!(layout, Layout::Set(_));
            let size = if is_set { size(layout) } else { 8 * layout::width(&layouts, ty) as usize };
            Some(KeyType { ty, size })
        };
        let is_exact = |layout: &Layout| matches!(*layout, Layout::Set(ty) if has_fixed_hash(&|shape| &layouts[shape], &|_| false, ty));
        let exact: Vec<bool> = layouts.iter().map(is_exact).collect();
        let links = |layout: &Layout| -> Vec<Link> {
            let start = if layout.entry().is_some() { 0 } else { layout::FIELDS as usize };
            let link = |(index, ty)| match ty {
                Type::Ref(shape) => Some(Link { at: start + 8 * index, shape: shape.0 as usize, in_circle: false }),
                _ => None,
            };
            parts(layout).into_iter().enumerate().filter_map(link).collect()
        };
        let all: Vec<Vec<Link>> = layouts.iter().map(links).collect();
        // Classes with a common root are one kind, because they can be in the same places.
        let kind = |index: usize| match &layouts[index] {
            Layout::Class { root, .. } => root.0 as usize,
            _ => index,
        };
        let mut leads_to: Vec<Vec<usize>> = vec![vec![]; all.len()];
        for (index, links) in all.iter().enumerate() {
            let shape = |ty| if let Type::Ref(shape) = ty { Some(shape.0 as usize) } else { None };
            // A place that several types of a union share only has the union as its shape.
            let more = if let Layout::Union(_, types) = &layouts[index] { &types[..] } else { &[] };
            for to in links.iter().map(|l| l.shape).chain(more.iter().filter_map(|&ty| shape(ty))).map(kind) {
                if !leads_to[kind(index)].contains(&to) {
                    leads_to[kind(index)].push(to);
                }
            }
        }
        // For each kind, all kinds that its objects can lead to, including itself.
        let reach = |from: usize| {
            let mut found = vec![from];
            let mut next = 0;
            while let Some(&kind) = found.get(next) {
                leads_to[kind].iter().for_each(|&to| {
                    if !found.contains(&to) {
                        found.push(to);
                    }
                });
                next += 1;
            }
            found
        };
        let reach: Vec<Vec<usize>> =
            (0..all.len()).map(|index| if kind(index) == index { reach(index) } else { vec![] }).collect();
        let kinds: Vec<usize> = (0..all.len()).map(kind).collect();
        let sizes: Vec<(usize, Option<KeyType>)> = layouts.iter().map(|l| (size(l), keys(l))).collect();
        let members = |layout: &Layout| -> Vec<(Type, usize)> {
            let Layout::Union(own, types) = layout else { return vec![] };
            let fields = layout.fields();
            let place = |index| {
                let before = &fields[..layout::slot(*own, types, index)];
                8 * before.iter().map(|&ty| layout::width(&layouts, ty) as usize).sum::<usize>()
            };
            types.iter().enumerate().map(|(index, &ty)| (ty, place(index))).collect()
        };
        let mut members = layouts.iter().map(members).collect::<Vec<_>>().into_iter();
        let ints = |layout: &Layout| -> Vec<usize> {
            let parts = parts(layout).into_iter().enumerate();
            parts.filter(|(_, ty)| *ty == Type::Int).map(|(index, _)| 8 * index).collect()
        };
        let mut ints = layouts.iter().map(ints).collect::<Vec<_>>().into_iter();
        let shape = |(index, layout): (usize, Layout)| {
            let bytes = match layout {
                Layout::Dict(..) | Layout::Set(_) => size_of::<Map>(),
                Layout::List(_) | Layout::Row(_) => size_of::<Start>(),
                _ => sizes[index].0,
            };
            let in_circle = |link: &Link| Link { in_circle: reach[kinds[link.shape]].contains(&kinds[index]), ..*link };
            let links: Vec<Link> = all[index].iter().map(in_circle).collect();
            Shape {
                in_circle: links.iter().any(|l| l.in_circle),
                is_leaf: Cell::new(links.is_empty()),
                is_watched: Cell::new(false),
                order: OnceCell::new(),
                has_del: Cell::new(false),
                links,
                bytes,
                has_items: layout.entry().is_some(),
                ints: ints.next().expect("there is one for each"),
                members: members.next().expect("there is one for each"),
                size: sizes[index].0,
                keys: sizes[index].1,
                is_exact: exact[index],
                has_hash: false,
                way: OnceCell::new(),
                kind: OnceCell::new(),
                has_end: false,
                layout,
            }
        };
        let shapes = layouts.into_iter().enumerate().map(shape).collect();
        Objects { shapes, bytes: None, noted: vec![], limit: FEW, open: vec![] }
    }
}

/// Whether Python has the same hash for a value in every run. For texts it is random, and for other
/// objects it depends on their address.
fn has_fixed_hash<'l>(layout: &impl Fn(usize) -> &'l Layout, has_hook: &impl Fn(usize) -> bool, ty: Type) -> bool {
    // An object can contain others of its own class.
    let (mut open, mut seen) = (vec![ty], vec![]);
    while let Some(ty) = open.pop() {
        let (Type::Value(shape) | Type::Ref(shape)) = ty else { continue };
        let shape = shape.0 as usize;
        if has_hook(shape) || seen.contains(&shape) {
            continue;
        }
        seen.push(shape);
        match layout(shape) {
            Layout::Class { equality: Equality::Identity | Equality::Method(_), .. } => return false,
            of_it @ (Layout::Tuple(_) | Layout::Maybe(_) | Layout::Union(..) | Layout::Class { .. }) => {
                open.extend(of_it.contents())
            }
            // Bytes have the hash of a text.
            Layout::Row(item) if *item != Type::Byte => open.push(*item),
            _ => return false,
        }
    }
    true
}

/// Notes that the objects of a shape have a `__hash__`, whose result is the same in every run if
/// the program makes sure of that.
pub fn note_hash(cx: &mut Context, new: usize) {
    let shapes = &mut cx.objects().shapes;
    // The type of a set can name the root of its classes. Python hashes the objects of the
    // others below it by their address, so any order is right for them.
    let root = |shapes: &[Shape], shape: usize| match &shapes[shape].layout {
        Layout::Class { root, .. } => root.0 as usize,
        _ => shape,
    };
    let own = root(shapes, new);
    shapes[own].has_hash = true;
    for index in 0..shapes.len() {
        let Some(KeyType { ty, .. }) = shapes[index].keys else { continue };
        let has_hook = |shape| shapes[root(shapes, shape)].has_hash;
        let is_exact = matches!(shapes[index].layout, Layout::Set(_))
            && has_fixed_hash(&|shape| &shapes[shape].layout, &has_hook, ty);
        shapes[index].is_exact = is_exact;
    }
}

/// Notes that the objects of a shape have something to do before they go away.
pub fn note_end(cx: &mut Context, shape: usize) {
    let shape = &mut cx.objects().shapes[shape];
    shape.has_end = true;
    shape.is_watched.set(true);
}

/// Notes that objects of some classes have a `__del__`, so from here on, it matters when and in
/// which order all of them go away.
pub fn watch(cx: &mut Context) {
    let layouts: Vec<Layout> = cx.shapes().iter().map(|shape| shape.layout.clone()).collect();
    for shape in cx.shapes() {
        shape.is_leaf.set(false);
        shape.is_watched.set(true);
        let mut order = vec![];
        add_in_order(&layouts, &shape.layout, (0, 0), &mut order);
        let start = if shape.has_items { 0 } else { layout::FIELDS as usize };
        let places = order.into_iter().map(|(index, level)| (start + 8 * index, level));
        let _ = shape.order.set(places.filter(|&(at, _)| shape.links.iter().any(|link| link.at == at)).collect());
    }
}

/// Adds the places of all parts in the order in which Python lets go of them. A tuple starts with
/// the last one, and so does a generator with its variables, which have no names here. An object
/// without an address of its own counts like a tuple.
fn add_in_order(layouts: &[Layout], layout: &Layout, (mut at, level): (usize, u32), order: &mut Vec<(usize, u32)>) {
    let from = order.len();
    let mut starts = vec![];
    for ty in layout.entry().unwrap_or_else(|| layout.fields()) {
        starts.push(order.len() - from);
        let next = at + layout::width(layouts, ty) as usize;
        let inner = if let Type::Value(shape) = ty { Some(&layouts[shape.0 as usize]) } else { None };
        match inner {
            None | Some(Layout::Union(..)) => order.extend((at..next).map(|at| (at, level))),
            Some(inner @ Layout::Maybe(_)) => add_in_order(layouts, inner, (at, level), order),
            Some(inner) => add_in_order(layouts, inner, (at, level + 1), order),
        }
        at = next;
    }
    if is_based(layout) {
        // Python lets go of the attributes first.
        let end = starts.get(1).map_or(order.len(), |start| from + start);
        order[from..].rotate_left(end - from);
    }
    let first_variable = match layout {
        _ if starts.is_empty() => None,
        _ if layout.is_tuple() => Some(0),
        Layout::Class { fields, .. } => fields.iter().position(|(name, _)| name.is_empty()),
        _ => None,
    };
    if let Some(first) = first_variable {
        let own = order.split_off(from + starts[first]);
        let mut end = own.len();
        for start in starts[first..].iter().map(|start| start - starts[first]).rev() {
            order.extend(&own[start..end]);
            end = start;
        }
    }
}

/// The object at an address that the library got from that object, which is still there.
pub fn at_address(address: i64) -> Ref {
    // SAFETY: a weak reference forgets its address before the object goes away.
    unsafe { Ref::at(address as usize) }
}

pub fn note_del(cx: &mut Context, object: Ref) {
    cx.shapes()[object.shape_number()].has_del.set(true);
}

impl Objects {
    pub fn has_noted(&self) -> bool {
        !self.noted.is_empty()
    }
}

impl Context {
    pub(crate) fn objects(&mut self) -> &mut Objects {
        self.objects.as_mut().expect("a program with objects brings their shapes")
    }

    /// The table of shapes, which lives longer than any call of a routine.
    pub(crate) fn shapes<'s>(&mut self) -> &'s [Shape] {
        let shapes: *const [Shape] = &*self.objects().shapes;
        // SAFETY: the table isn't changed or freed while a program runs.
        unsafe { &*shapes }
    }

    /// The shape of `bytes`. The table is only searched for the first ones.
    pub(crate) fn shape_of_bytes(&mut self) -> usize {
        let Objects { shapes, bytes, .. } = self.objects();
        let is_it = |shape: &Shape| matches!(shape.layout, Layout::Row(Type::Byte));
        let find = || shapes.iter().position(is_it).expect("the type of the result is in the program");
        *bytes.get_or_insert_with(find)
    }
}

/// A new object with one owner. Everything else in it isn't initialized.
///
/// # Safety
/// Nothing may be read before it is written.
#[inline]
pub unsafe fn make(cx: &mut Context, number: usize) -> Ref {
    let size = cx.shapes()[number].bytes;
    let object = cx.heap.get(size);
    // SAFETY: the memory is new, and large enough for any object.
    unsafe {
        if cfg!(debug_assertions) {
            // This makes it visible when an attribute is read before it is set.
            object.write_bytes(0xDD, size);
        }
        object.cast::<Header>().write(Header((number as u64) << SHAPE | OWNER));
    }
    Ref(object.cast())
}

/// Implements the routine `Ready`.
pub fn ready(cx: &mut Context, number: usize) -> Ref {
    let size = cx.shapes()[number].bytes;
    Ref(cx.heap.ready(size).cast())
}

/// The start of an object, if it is a list, a dictionary or a set.
pub fn start_of<'l>(cx: &mut Context, object: Ref) -> Option<&'l Start> {
    // SAFETY: this is its shape.
    unsafe { cx.shapes()[object.shape_number()].start_of(object) }
}

/// A new object with nothing but zeros, so that it can be freed like any other.
pub fn new_empty(cx: &mut Context, shape: usize) -> Ref {
    // SAFETY: this writes all of it.
    let object = unsafe { make(cx, shape) };
    clean(cx, object);
    object
}

/// Gives a new list, dictionary or set another shape with the same layout in memory.
pub fn become_other(cx: &mut Context, mut object: Ref, shape: i64) {
    let (own, other) = (&cx.shapes()[object.shape_number()], &cx.shapes()[shape as usize]);
    assert!(other.takes_items_of(own), "this looks different in memory");
    let header = object.header();
    *header = *header & !(u64::MAX << SHAPE) | (shape as u64) << SHAPE;
}

/// Sets everything in an object to zero, so that it can be freed like any other.
pub fn clean(cx: &mut Context, object: Ref) {
    let shape = &cx.shapes()[object.shape_number()];
    // SAFETY: the shape says how large it is, and nothing in it has an owner yet.
    unsafe {
        match shape.start_of(object) {
            Some(list) => list.items().write_bytes(0, list.length() * shape.size),
            None => object.fields().cast_mut().write_bytes(0, shape.size - layout::FIELDS as usize),
        }
    }
}

pub fn keep(_: &mut Context, object: Ref) {
    object.keep();
}

/// Removes an owner from an object or `None`.
#[inline(always)]
pub fn drop(cx: &mut Context, object: Ref) {
    exports::Drop(cx, object);
}

/// Implements the routine `Drop`.
pub fn drop_object(cx: &mut Context, object: Ref) {
    if !object.is_none()
        && let Some(shape) = lose_here(cx, object)
    {
        take_apart(cx, shape, object);
        empty(cx);
    }
}

/// Implements the routine `Dropped`.
pub fn dropped(cx: &mut Context, mut object: Ref) {
    *object.header() += OWNER;
    drop_object(cx, object);
}

/// Removes an owner. Returns whether [`empty`] has to be called afterwards.
pub fn lose(cx: &mut Context, object: Ref) -> bool {
    if cx.ends.is_some() {
        cx.objects().open.push(object);
        return true;
    }
    let is_open = lose_here(cx, object).is_some();
    if is_open {
        cx.objects().open.push(object);
    }
    is_open
}

/// The same, but inlined, for places where this happens to many objects in a row. Returns the shape
/// of an object that has to be taken apart now.
#[inline(always)]
fn lose_here<'s>(cx: &mut Context, mut object: Ref) -> Option<&'s Shape> {
    let header = object.header();
    if *header & FOREVER != 0 {
        return None;
    }
    let rest = *header - OWNER;
    *header = rest;
    if rest == Header::TEXT.0 - OWNER {
        // Most objects are texts, which own nothing.
        give_text_back(cx, Text::of(object));
        return None;
    }
    let shape = &cx.shapes()[object.shape_number()];
    if rest & OWNERS != 0 {
        if shape.in_circle && !object.has(NOTED) {
            note(cx, object);
        }
        return None;
    }
    if shape.is_leaf.get() {
        give_back(cx, shape, object);
        return None;
    }
    Some(shape)
}

/// Notes an object that can be in a circle and has lost an owner.
fn note(cx: &mut Context, object: Ref) {
    object.set(NOTED);
    cx.objects().noted.push(object);
    let limit = cx.objects().limit;
    search_after(cx, limit);
}

/// Sets how many objects can be noted before the next search for cycles, and returns what it was.
fn search_after(cx: &mut Context, limit: usize) -> usize {
    let objects = cx.objects();
    let is_time = objects.noted.len() >= limit;
    let before = core::mem::replace(&mut objects.limit, limit);
    cx.wants_search = is_time.into();
    before
}

/// Frees all objects that have lost their last owner. What an object does when it goes away can use
/// the open ones, so they keep their last owner until it is their turn.
#[inline]
pub fn empty(cx: &mut Context) {
    while let Some(object) = cx.objects().open.pop() {
        if cx.ends.is_some() && lose_here(cx, object).is_none() {
            continue;
        }
        let shape = &cx.shapes()[object.shape_number()];
        take_apart(cx, shape, object);
    }
}

/// The same, but what was lost first goes away first.
pub fn empty_in_order(cx: &mut Context) {
    cx.objects().open.reverse();
    empty(cx);
}

/// Gives back an object without an owner, and then one that it owned alone, and so on. Any others
/// are open afterwards. This isn't done recursively, because a long chain of objects would use up
/// the stack.
fn take_apart(cx: &mut Context, shape: &Shape, object: Ref) {
    let mut next = Some((shape, object));
    while let Some((shape, object)) = next.take() {
        if shape.is_watched.get() && end(cx, shape, object) {
            return;
        }
        shape.each_link(object, |link| {
            if let Some(shape) = lose_here(cx, link)
                && let Some((_, other)) = next.replace((shape, link))
            {
                cx.objects().open.push(other);
            }
        });
        give_back(cx, shape, object);
    }
}

/// Lets an object without an owner do what it has to do before it goes away. Returns whether that is
/// all, either because it was taken apart or because it got a new owner.
#[cold]
fn end(cx: &mut Context, shape: &Shape, object: Ref) -> bool {
    if shape.has_end {
        tell_end(cx, &[object]);
    }
    let Some(end) = cx.ends.as_ref().map(|ends| ends.end) else { return false };
    if let Some(inside) = end(cx, object) {
        // The last one is the next.
        cx.objects().open.extend(inside.into_iter().rev());
        give_back(cx, shape, object);
    }
    true
}

/// Everything that an object owns, in the order in which Python looks at it, and in how many tuples
/// each one is.
pub fn inside_by_level(cx: &mut Context, object: Ref) -> Vec<(Ref, u32)> {
    let shape = &cx.shapes()[object.shape_number()];
    let (from, count) = shape.items_of(object);
    let starts_last = matches!(shape.layout, Layout::List(_) | Layout::Row(_));
    let order = shape.order.get().map_or(&[][..], |order| order);
    let mut all = vec![];
    for index in 0..count {
        let index = if starts_last { count - 1 - index } else { index };
        for &(at, level) in order {
            // SAFETY: there is an object or `None` at each of these places.
            let link = unsafe { from.wrapping_add(index * shape.size + at).cast::<Ref>().read() };
            all.extend((!link.is_none()).then_some((link, level)));
        }
    }
    all
}

pub fn inside(cx: &mut Context, object: Ref) -> Vec<Ref> {
    inside_by_level(cx, object).into_iter().map(|(link, _)| link).collect()
}

/// Tells objects without an owner that they go away.
fn tell_end(cx: &mut Context, all: &[Ref]) {
    hold_for(cx, all, |cx| all.iter().for_each(|&object| hooks::end(cx, object, Hook::End)));
}

/// Runs code of the program that looks at objects which may have no owner.
pub fn hold_for(cx: &mut Context, all: &[Ref], run: impl FnOnce(&mut Context)) {
    all.iter().for_each(|&(mut object)| *object.header() += OWNER);
    // What else goes away and the search for cycles have to wait.
    let open = core::mem::take(&mut cx.objects().open);
    let limit = search_after(cx, usize::MAX);
    run(cx);
    search_after(cx, limit);
    cx.objects().open = open;
    all.iter().for_each(|&(mut object)| *object.header() -= OWNER);
}

/// Gives the objects of a cycle back the owners that they are to each other, and notes them for the
/// next search.
pub fn note_again(cx: &mut Context, dead: &[Ref]) {
    let shapes = cx.shapes();
    for &object in dead {
        let links = shapes[object.shape_number()].links(object, true);
        links.filter(|link| !link.has(FOREVER)).for_each(|mut link| *link.header() += OWNER);
        note(cx, object);
    }
}

fn give_text_back(cx: &mut Context, text: Text) {
    text.forget(cx);
    // SAFETY: the address isn't used any more, and this is how much memory it got.
    unsafe { cx.heap.give_back(text.object().0.cast(), layout::BYTES as usize + text.room()) };
}

/// Frees the memory of an object without an owner.
#[inline]
fn give_back(cx: &mut Context, shape: &Shape, object: Ref) {
    let needs_care = object.has(HAS_FILE | HAS_LARGE | NOTED);
    if needs_care {
        let_go(cx, object);
    }
    if shape.has_items {
        // SAFETY: the shape says what this is, and how large its items are.
        unsafe {
            match shape.keys {
                Some(_) => (*object.0.cast::<Map>()).give_items_back(cx, shape.size),
                None => (*object.0.cast::<Start>()).give_items_back(cx, shape.size),
            }
        }
    }
    if needs_care && object.has(NOTED) {
        return;
    }
    if object.is_text() {
        return give_text_back(cx, Text::of(object));
    }
    // SAFETY: the address isn't used any more, and this is how much memory it got.
    unsafe { cx.heap.give_back(object.0.cast(), shape.bytes) };
}

/// Gives up what an object has outside of its own memory. If it is noted, that stays for now.
#[cold]
fn let_go(cx: &mut Context, object: Ref) {
    if object.has_large() {
        large::forget(cx, object);
    }
    if object.has(HAS_FILE)
        && let Some(gone) = cx.files.as_ref().map(|files| files.gone)
    {
        object.let_go();
        gone(cx, object);
    }
    if object.has(NOTED) {
        object.set(EMPTY);
    }
}

/// Looks for circles if many objects could be in one. This can run any code of the program.
#[inline(always)]
pub fn find_circles_if_many(cx: &mut Context) {
    if could_have_circles(cx) {
        find_circles(cx);
    }
}

/// Whether there are so many objects that could be in a circle that it is worth looking.
#[inline(always)]
pub fn could_have_circles(cx: &mut Context) -> bool {
    cx.wants_search != 0
}

/// The search is the first thing that such a routine does, and here there is nothing else.
pub fn found_circles(_: &mut Context) {}

pub fn collect(cx: &mut Context) {
    // What frees a cycle can leave the next one.
    while cx.objects().has_noted() {
        find_circles(cx);
    }
}

/// Frees all noted objects that only own each other.
#[cold]
pub fn find_circles(cx: &mut Context) {
    let shapes = cx.shapes();
    // Functions that own nothing are a part of the program, which is read-only.
    let around = |object: Ref| shapes[object.shape_number()].links(object, true).filter(|link| !link.has(FOREVER));
    let mut noted = core::mem::take(&mut cx.objects().noted);
    noted.retain(|&object| {
        object.unset(NOTED);
        if object.has(EMPTY) {
            give_back(cx, &shapes[object.shape_number()], object);
            return false;
        }
        true
    });

    // Subtract the owners that these objects, and all around them, are to each other.
    let (mut open, mut count) = (vec![], 0);
    for &start in &noted {
        if !start.has(GRAY) {
            start.set(GRAY);
            open.push(start);
        }
        while let Some(object) = open.pop() {
            count += 1;
            for mut link in around(object) {
                *link.header() -= OWNER;
                if !link.has(GRAY) {
                    link.set(GRAY);
                    open.push(link);
                }
            }
        }
    }
    // An object that still has an owner is alive, and so is everything that it leads to.
    let mut alive = vec![];
    for &start in &noted {
        open.push(start);
        while let Some(object) = open.pop() {
            if !object.has(GRAY) {
                continue;
            }
            if object.owners() == 0 {
                object.unset(GRAY);
                object.set(WHITE);
                open.extend(around(object));
                continue;
            }
            object.unset(GRAY);
            alive.push(object);
            while let Some(object) = alive.pop() {
                for mut link in around(object) {
                    *link.header() += OWNER;
                    if link.has(GRAY | WHITE) {
                        link.unset(GRAY | WHITE);
                        alive.push(link);
                    }
                }
            }
        }
    }
    // The rest is freed.
    let mut dead = vec![];
    for &start in &noted {
        open.push(start);
        while let Some(object) = open.pop() {
            if object.has(WHITE) {
                object.unset(WHITE);
                dead.push(object);
                open.extend(around(object));
            }
        }
    }
    if let Some(end_circle) = cx.ends.as_ref().map(|ends| ends.end_circle)
        && end_circle(cx, &dead)
    {
        return find_circles(cx);
    }
    if dead.iter().any(|object| shapes[object.shape_number()].has_end) {
        tell_end(cx, &dead);
    }
    for &object in &dead {
        // Those in the cycle don't count any more, but the object can own others too.
        shapes[object.shape_number()].links(object, false).for_each(|link| _ = lose(cx, link));
    }
    // If many objects are left, the next search only pays off after a while.
    count -= dead.len();
    for object in dead {
        give_back(cx, &shapes[object.shape_number()], object);
    }
    empty(cx);
    search_after(cx, if cfg!(debug_assertions) { FEW } else { FEW.max(count) });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lists::{blank, with_room};
    use alloc::boxed::Box;

    /// A list with lists, or an empty one.
    fn list(cx: &mut Context, items: &[Ref]) -> Ref {
        let list = with_room(cx, 1, items.len()).expect("there is enough memory");
        for &item in items {
            let place = blank(cx, list).expect("there is enough memory");
            assert!(place.put_object(cx, item), "it is a list");
        }
        list.object()
    }

    #[test]
    fn a_chain_is_freed_without_a_list() {
        let mut cx = Context::new();
        cx.objects = Some(Box::new(Objects::new(vec![Layout::Text, Layout::List(Type::Ref(typhon_abi::Shape(1)))])));
        let chain = (0..1000).fold(list(&mut cx, &[]), |inner, _| list(&mut cx, &[inner]));
        drop_object(&mut cx, chain);
        assert_eq!((cx.heap.used(), cx.objects().open.capacity()), (0, 0));
        // Only one of two can be the next.
        let parts = [list(&mut cx, &[]), list(&mut cx, &[])];
        let both = list(&mut cx, &parts);
        drop_object(&mut cx, both);
        assert!(cx.heap.used() == 0 && cx.objects().open.capacity() > 0);
    }
}

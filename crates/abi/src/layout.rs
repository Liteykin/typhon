//! How objects look in memory, for compiled code and for the runtime.

use crate::{Shape, Type};
use alloc::{string::String, vec, vec::Vec};

/// The attributes come after the header, 8 bytes each.
pub const FIELDS: u32 = 8;
/// The offsets of the parts of a list, a dictionary or a set, in the order of `typhon_ir::Part`.
pub const PARTS: [u32; 5] = [8, 16, 24, 32, 40];

/// The largest length of a list, a dictionary or a set. Even at one byte per item, no computer has
/// the memory for it, and it proves that a sum of numbers up to a million fits in 64 bits.
pub const MOST_ITEMS: usize = 1 << 43;

/// The offsets of the size of a text in bytes and of its capacity, 32 bits each. The number of
/// characters is where a list has its length.
pub const SIZE: u32 = 8;
pub const ROOM: u32 = 12;
/// The offset of the characters, in UTF-8.
pub const BYTES: u32 = 24;
/// A bit in the header of an object that is part of the code: its owners aren't counted.
pub const FOREVER: u64 = 1 << 45;
/// The bits in a header that count the owners.
pub const OWNERS: u64 = (1 << 40) - 1;
/// A bit in the header of an object that lost an owner and can be in a circle: its address is in the
/// list of noted objects.
pub const NOTED: u64 = 1 << 40;
/// Where the number of the shape starts in a header.
pub const SHAPE: i64 = 48;

/// The offsets of what the runtime needs from an exception, in the order of `builtins.py`: what
/// `str` gives, what `repr` writes between the parentheses or `None`, `__cause__`, `__context__`,
/// `__suppress_context__`, the place where it was raised, and all further places that it passed
/// through.
pub mod exception {
    pub const TEXT: u32 = 8;
    pub const ARGS: u32 = 16;
    pub const CAUSE: u32 = 24;
    pub const CONTEXT: u32 = 32;
    pub const IS_QUIET: u32 = 40;
    pub const PLACE: u32 = 48;
    pub const TRACE: u32 = 56;
    /// The shape of `BaseException`, which is the first class of every program with exceptions.
    pub const SHAPE: usize = 1;
    /// The number of these attributes. Some programs have more after them.
    pub const COUNT: usize = 7;
}

/// A text as a part of the code, where it never changes. It starts and ends at a multiple of 8, so
/// that reading the first 8 bytes of a shorter text gives zeros after its end.
pub fn literal(text: &str) -> Vec<u8> {
    let size = (text.len() as u32).to_le_bytes();
    let length = (text.chars().count() as u64).to_le_bytes();
    let header = (FOREVER | 1).to_le_bytes();
    let zeros = &[0; 8][..text.len().max(1).next_multiple_of(8) - text.len()];
    [&header[..], &size, &size, &length, text.as_bytes(), zeros].concat()
}

/// The only object of a shape without any parts, as a part of the code.
pub fn whole(shape: Shape) -> u64 {
    FOREVER | u64::from(shape.0) << SHAPE | 1
}

/// A value with more parts than this is on the heap, like any other object.
pub const MOST_PARTS: usize = 8;

/// The number of values that a function can hand over to its wide version. The context has one more
/// place after them, for a result.
pub const MOST_TAKEN: usize = 4096;

/// What the runtime has to know about a class or a kind of list.
#[derive(Clone, PartialEq, Debug)]
pub enum Layout {
    /// `print` and `==` only look at the first `shown` attributes. Where an object of this class is
    /// expected, there can be one of any other class with the same `root`.
    Class {
        name: String,
        root: Shape,
        equality: Equality,
        shown: u16,
        fields: Vec<(String, Type)>,
    },
    List(Type),
    /// A tuple of any length. Only its text and its hash differ from those of a list.
    Row(Type),
    /// The types of the keys and the values. Each entry has both, side by side.
    Dict(Type, Type),
    Set(Type),
    Tuple(Vec<Type>),
    /// A value that can be `None`. A bool before the value says whether it is there.
    Maybe(Type),
    /// A value of one of several types. It starts with the [`tag`] of its type, or 0 for `None`.
    /// The value itself is in the field that [`slot`] gives, and all other fields are empty. The
    /// shape is that of the union itself.
    Union(Shape, Vec<Type>),
    Text,
}

/// The number that stands for a type in a union. It is the same in all unions.
pub fn tag(ty: Type) -> i64 {
    ty.code() as i64 + 1
}

/// The fields that types with a single part share in a union, because a value only has one type at
/// a time: one for ints and bools, one for floats and one for objects. A field for objects of
/// several types has the type of the union itself.
fn shared(own: Shape, types: &[Type]) -> [Option<Type>; 3] {
    let mut all = [None; 3];
    for &ty in types {
        if let Some(kind) = kind(ty) {
            let several = [Type::Int, Type::Float, Type::Ref(own)][kind];
            all[kind] = Some(all[kind].map_or(ty, |other| if other == ty { ty } else { several }));
        }
    }
    all
}

/// The index of the shared field for a type, or `None` if the type has several parts, and so fields
/// of its own.
fn kind(ty: Type) -> Option<usize> {
    match ty {
        Type::Float => Some(1),
        Type::Ref(_) => Some(2),
        Type::Value(_) => None,
        _ => Some(0),
    }
}

/// The index in [`Layout::fields`] of a union where the values of the type with this index are.
pub fn slot(own: Shape, types: &[Type], index: usize) -> usize {
    let count = |shared: &[Option<Type>]| shared.iter().flatten().count();
    let shared = shared(own, types);
    let own = |types: &[Type]| types.iter().filter(|&&ty| kind(ty).is_none()).count();
    1 + kind(types[index]).map_or_else(|| count(&shared) + own(&types[..index]), |kind| count(&shared[..kind]))
}

/// The number of shown attributes that marks a function, for which `print` only tells what it is.
pub const FUNCTION: u16 = u16::MAX;

/// The number of shown attributes that marks an object for which Python only shows the address.
pub const ADDRESS: u16 = u16::MAX - 1;

/// The same for `SystemExit` and its subclasses, which end the program without a traceback.
pub const EXIT: u16 = u16::MAX - 2;

/// The highest number that marks a group of exceptions, whose traceback also shows what is inside.
const GROUP: u16 = u16::MAX - 3;
const MOST_BEFORE_GROUP: u16 = 1 << 10;

/// The same for a group whose exceptions are in the attribute with this number.
pub fn group_with(place: usize) -> u16 {
    assert!(place < MOST_BEFORE_GROUP.into(), "a class has fewer attributes");
    GROUP - place as u16
}

/// Which attribute has the exceptions of a group, if this marks one.
pub fn exceptions_of(shown: u16) -> Option<usize> {
    (GROUP - MOST_BEFORE_GROUP + 1..=GROUP).contains(&shown).then(|| (GROUP - shown).into())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Equality {
    /// Only an object itself is equal to it.
    Identity,
    /// Equal parts, as for a `@dataclass`.
    Parts,
    /// Equal parts. Only copies of the objects exist, so it isn't visible whether two are the same.
    Copies,
    /// Equal parts, whatever the classes are. A named tuple is equal to every tuple with its items.
    Tuple,
    /// The same method of the same object. Each place that mentions `a.go` or `len` has a class of
    /// its own, and those that mean the same have the same number here.
    Method(u16),
}

/// Adds the types of everything that a value consists of to `all`.
pub fn parts(layouts: &[Layout], ty: Type, all: &mut Vec<Type>) {
    let Type::Value(shape) = ty else { return all.push(ty) };
    match &layouts[shape.0 as usize] {
        Layout::Class { fields, .. } => fields.iter().for_each(|f| parts(layouts, f.1, all)),
        Layout::Tuple(types) => types.iter().for_each(|&ty| parts(layouts, ty, all)),
        Layout::Maybe(ty) => {
            all.push(Type::Bool);
            parts(layouts, *ty, all);
        }
        union @ Layout::Union(..) => union.fields().into_iter().for_each(|ty| parts(layouts, ty, all)),
        _ => unreachable!("these are always on the heap"),
    }
}

/// The number of parts of a value. Each takes 8 bytes in memory.
pub fn width(layouts: &[Layout], ty: Type) -> u32 {
    let of = |ty: &Type| width(layouts, *ty);
    let Type::Value(shape) = ty else { return 1 };
    match &layouts[shape.0 as usize] {
        Layout::Class { fields, .. } => fields.iter().map(|f| of(&f.1)).sum(),
        Layout::Tuple(types) => types.iter().map(of).sum(),
        Layout::Maybe(ty) => 1 + of(ty),
        union @ Layout::Union(..) => union.fields().iter().map(of).sum(),
        _ => unreachable!("these are always on the heap"),
    }
}

impl Layout {
    /// The types in each entry of a list, a dictionary or a set.
    pub fn entry(&self) -> Option<Vec<Type>> {
        match *self {
            Layout::List(item) | Layout::Row(item) | Layout::Set(item) => Some(vec![item]),
            Layout::Dict(key, value) => Some(vec![key, value]),
            _ => None,
        }
    }

    /// The types of the parts of an object, if their number is fixed.
    pub fn fields(&self) -> Vec<Type> {
        match self {
            Layout::Class { fields, .. } => fields.iter().map(|f| f.1).collect(),
            Layout::Tuple(types) => types.clone(),
            Layout::Maybe(ty) => vec![Type::Bool, *ty],
            Layout::Union(own, types) => {
                let apart = types.iter().copied().filter(|&ty| kind(ty).is_none());
                let shared = shared(*own, types).into_iter().flatten();
                core::iter::once(Type::Int).chain(shared).chain(apart).collect()
            }
            _ => vec![],
        }
    }

    /// The types of everything that can be directly inside.
    pub fn contents(&self) -> Vec<Type> {
        match self {
            Layout::Union(_, types) => types.clone(),
            _ => self.entry().unwrap_or_else(|| self.fields()),
        }
    }

    /// Whether this is a tuple in Python, with names or without.
    pub fn is_tuple(&self) -> bool {
        matches!(self, Layout::Tuple(_) | Layout::Class { equality: Equality::Tuple, .. })
    }

    /// All layouts of a program as bytes, which are stored along with its code.
    pub fn pack(all: &[Layout]) -> Vec<u8> {
        let mut out = vec![];
        let ty = |out: &mut Vec<u8>, ty: Type| {
            let (kind, shape) = match ty {
                Type::Float => (1, 0),
                Type::Bool => (2, 0),
                Type::Ref(Shape(shape)) => (3, shape),
                Type::Value(Shape(shape)) => (4, shape),
                Type::Byte => (5, 0),
                _ => (0, 0),
            };
            out.push(kind);
            out.extend(shape.to_le_bytes());
        };
        let text = |out: &mut Vec<u8>, text: &str| {
            out.extend((text.len() as u32).to_le_bytes());
            out.extend(text.as_bytes());
        };
        for layout in all {
            match layout {
                Layout::List(item) => {
                    out.push(0);
                    ty(&mut out, *item);
                }
                Layout::Class { name, root, equality, shown, fields } => {
                    out.push(match equality {
                        Equality::Identity => 3,
                        Equality::Parts => 4,
                        Equality::Copies => 5,
                        Equality::Tuple => 11,
                        Equality::Method(_) => 12,
                    });
                    out.extend(root.0.to_le_bytes());
                    out.extend(shown.to_le_bytes());
                    if let Equality::Method(number) = equality {
                        out.extend(number.to_le_bytes());
                    }
                    text(&mut out, name);
                    out.extend((fields.len() as u32).to_le_bytes());
                    for (name, of) in fields {
                        text(&mut out, name);
                        ty(&mut out, *of);
                    }
                }
                Layout::Tuple(types) | Layout::Union(_, types) => {
                    out.push(if let Layout::Union(..) = layout { 10 } else { 1 });
                    out.extend((types.len() as u32).to_le_bytes());
                    types.iter().for_each(|&of| ty(&mut out, of));
                }
                Layout::Maybe(of) => {
                    out.push(2);
                    ty(&mut out, *of);
                }
                Layout::Text => out.push(6),
                Layout::Dict(key, value) => {
                    out.push(7);
                    ty(&mut out, *key);
                    ty(&mut out, *value);
                }
                Layout::Set(key) => {
                    out.push(8);
                    ty(&mut out, *key);
                }
                Layout::Row(item) => {
                    out.push(9);
                    ty(&mut out, *item);
                }
            }
        }
        out
    }

    /// The opposite of [`Layout::pack`], or `None` if `pack` didn't make these bytes.
    pub fn unpack(mut bytes: &[u8]) -> Option<Vec<Layout>> {
        let mut all = vec![];
        while let Some((&kind, rest)) = bytes.split_first() {
            bytes = rest;
            all.push(match kind {
                0 => Layout::List(ty(&mut bytes)?),
                1 => Layout::Tuple((0..number(&mut bytes)?).map(|_| ty(&mut bytes)).collect::<Option<_>>()?),
                2 => Layout::Maybe(ty(&mut bytes)?),
                6 => Layout::Text,
                7 => Layout::Dict(ty(&mut bytes)?, ty(&mut bytes)?),
                8 => Layout::Set(ty(&mut bytes)?),
                9 => Layout::Row(ty(&mut bytes)?),
                10 => {
                    let types = (0..number(&mut bytes)?).map(|_| ty(&mut bytes)).collect::<Option<_>>()?;
                    Layout::Union(Shape(all.len() as u16), types)
                }
                _ => {
                    let &[a, b, c, d] = take(&mut bytes, 4)? else { return None };
                    let (root, shown) = (Shape(u16::from_le_bytes([a, b])), u16::from_le_bytes([c, d]));
                    let equality = match kind {
                        3 => Equality::Identity,
                        4 => Equality::Parts,
                        5 => Equality::Copies,
                        11 => Equality::Tuple,
                        _ => {
                            let &[a, b] = take(&mut bytes, 2)? else { return None };
                            Equality::Method(u16::from_le_bytes([a, b]))
                        }
                    };
                    let name = text(&mut bytes)?;
                    let fields = (0..number(&mut bytes)?).map(|_| Some((text(&mut bytes)?, ty(&mut bytes)?)));
                    let fields = fields.collect::<Option<_>>()?;
                    Layout::Class { name, root, equality, shown, fields }
                }
            });
        }
        Some(all)
    }
}

fn take<'b>(bytes: &mut &'b [u8], count: usize) -> Option<&'b [u8]> {
    let (taken, rest) = bytes.split_at_checked(count)?;
    *bytes = rest;
    Some(taken)
}

fn number(bytes: &mut &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(take(bytes, 4)?.try_into().ok()?))
}

fn text(bytes: &mut &[u8]) -> Option<String> {
    let size = number(bytes)? as usize;
    String::from_utf8(take(bytes, size)?.to_vec()).ok()
}

fn ty(bytes: &mut &[u8]) -> Option<Type> {
    let &[kind, low, high] = take(bytes, 3)? else { return None };
    Some(match kind {
        0 => Type::Int,
        1 => Type::Float,
        2 => Type::Bool,
        3 => Type::Ref(Shape(u16::from_le_bytes([low, high]))),
        4 => Type::Value(Shape(u16::from_le_bytes([low, high]))),
        5 => Type::Byte,
        _ => return None,
    })
}

#[test]
fn layouts_survive_packing() {
    use alloc::string::ToString;
    let fields = vec![("x".to_string(), Type::Float), ("next".to_string(), Type::Ref(Shape(1)))];
    let all = [
        Layout::Text,
        Layout::Class { name: "Node".into(), root: Shape(1), equality: Equality::Copies, shown: 1, fields },
        Layout::List(Type::Bool),
        Layout::Row(Type::Byte),
        Layout::Tuple(vec![Type::Int, Type::Value(Shape(0))]),
        Layout::Maybe(Type::Float),
        Layout::Dict(Type::Text, Type::Value(Shape(4))),
        Layout::Set(Type::Int),
        Layout::Row(Type::Text),
        Layout::Union(Shape(9), vec![Type::Int, Type::Text]),
    ];
    assert_eq!(Layout::unpack(&Layout::pack(&all)).as_deref(), Some(&all[..]));
    assert_eq!(Layout::unpack(&Layout::pack(&all)[2..]), None);
}

#[test]
fn types_in_a_union_share_places() {
    let (own, list, pair) = (Shape(1), Type::Ref(Shape(2)), Type::Value(Shape(3)));
    let types = vec![Type::Bool, pair, Type::Text, Type::Int, list, pair];
    let slots: Vec<usize> = (0..types.len()).map(|index| slot(own, &types, index)).collect();
    assert_eq!(slots, [1, 3, 2, 1, 2, 4]);
    assert_eq!(Layout::Union(own, types).fields(), [Type::Int, Type::Int, Type::Ref(own), pair, pair]);
    // The field for a single type of its kind has exactly that type.
    let types = vec![Type::Float, Type::Bool, Type::Text];
    assert_eq!(Layout::Union(own, types).fields(), [Type::Int, Type::Bool, Type::Float, Type::Text]);
}

//! The types that values can have.
//!
//! A type is four bytes. One that is made of others, such as `list[int]`, is a number in
//! a table, and the same type always gets the same number. So comparing two types never
//! has to look inside.

use crate::closures::{Callee, Signed};
use crate::clues::Mixes;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::ops::Deref;
use std::sync::Mutex;
use typhon_base::{Set, Source};
use typhon_syntax::{Builtin, ClassKind, Data, ExprId, Fit, Given, Like, MethodKind, Name, Param, Protocol, Sym, Tree};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Ty {
    Int,
    Float,
    Bool,
    None,
    Str,
    /// An object of a class.
    Class(u16),
    /// A list, or a tuple of any length, with items of a type from [`Types`].
    List(u16),
    /// Either `None` or a type from [`Types`].
    Maybe(u16),
    /// A tuple, with the types from [`Types`].
    Tuple(u16),
    /// A dictionary, with keys and values of types from [`Types`].
    Dict(u16),
    /// A set, with items of a type from [`Types`].
    Set(u16),
    /// A value of one of several types from [`Types`], which aren't all classes.
    Union(u16),
    /// Any function that takes and returns what is in [`Types`].
    Function(u16),
    /// A `lambda`, by its class, until its place says what the types of its parameters are.
    Lambda(u16),
    /// `[]`, `{}` or `set()`, whose type depends on where it goes.
    Empty(Kind),
    /// What a loop can go over, but nobody can keep, such as `range(...)`. It gives values
    /// of a type from [`Types`].
    Each(u16),
    /// A class itself. Only its methods and what its objects share can be used.
    Type(u16),
    /// `type[Name]`: a class that is only known while the program runs. It is this one, or one
    /// that is based on it.
    ClassOf(u16),
    /// `int` and the like, which `isinstance` can ask for.
    BuiltIn(Builtin),
    /// `super()` in a method of a class.
    Super(u16),
    /// `start:stop:step`, which only an index can be.
    Slice,
    /// `a and b` with different types. That is fine in a test, and an error as a value.
    Mixed,
    /// Something here was already reported, so stay quiet about it.
    Unknown,
}

/// What contains any number of values of the same type.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Kind {
    List,
    Dict,
    Set,
    /// `tuple[int, ...]` is a list that nobody can change.
    Tuple,
    /// The same as `tuple[int, ...]`, for numbers below 256.
    Bytes,
    /// `bytearray` is a `list[int]` for such numbers.
    ByteArray,
}

impl Kind {
    /// Whether its items have places.
    pub fn is_sequence(self) -> bool {
        matches!(self, Kind::List | Kind::Tuple | Kind::Bytes | Kind::ByteArray)
    }

    /// Whether its items can't become other ones.
    pub fn is_fixed(self) -> bool {
        matches!(self, Kind::Tuple | Kind::Bytes)
    }

    pub fn has_bytes(self) -> bool {
        matches!(self, Kind::Bytes | Kind::ByteArray)
    }
}

const _: () = assert!(size_of::<Ty>() == 4);

impl Ty {
    pub fn is_number(self) -> bool {
        matches!(self, Ty::Int | Ty::Float | Ty::Bool)
    }
}

/// An attribute that every object of a class has.
#[derive(Clone, Debug)]
pub struct Field {
    pub name: Name,
    /// `None` until its type is known.
    pub ty: Option<Ty>,
    /// Where its type is written.
    pub declared: Option<ExprId>,
    pub default: Option<ExprId>,
    /// If an object can be without it, where that says so.
    pub lack: Option<Lack>,
}

/// The hidden attribute that is true while another one is missing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lack {
    /// Its number.
    pub at: u32,
    /// Whether an object starts without the other one, and `__init__` may leave it like that.
    pub is_late: bool,
}

impl Field {
    /// The parameter of the class that sets it.
    pub fn as_param(&self) -> Param {
        Param { name: self.name, ty: self.declared, default: self.default, given: Given::ByPlaceOrName }
    }
}

#[derive(Debug)]
pub struct Class {
    pub name: Name,
    pub data: Option<Data>,
    pub base: Option<u16>,
    /// Its further bases, which add nothing to it.
    pub also: Vec<u16>,
    /// The class that this one stands for below other bases. Nobody but `super()` knows about it.
    pub copy_of: Option<u16>,
    /// The base that all objects have in common that can be in the same place.
    pub root: u16,
    /// For a class that stands for several others, those.
    pub of: Vec<u16>,
    /// The classes that have this one as a base, directly or not.
    pub below: Vec<u16>,
    /// For a protocol, Python's own types and the enums that have everything it names.
    pub built_in: Vec<Ty>,
    /// Its attributes. Those of its base come first, in the same order as there.
    pub fields: Vec<Field>,
    pub init: Option<u32>,
    /// Without an `__init__`, how many of its attributes are parameters.
    pub taken: Option<u16>,
    /// Its other methods. Each is a function. Those of its base come after its own.
    pub methods: Vec<(Sym, u32)>,
    /// The module variables with what all objects share. Those of its base come last.
    pub shared: Vec<(Sym, u32)>,
    /// How many of its attributes `==` and `print` look at. Only a data class has that, and
    /// every class that has one as a base.
    pub shown: Option<u16>,
    /// How many attributes after those aren't fields: `total = 0`, if an object sets its own.
    pub beside: u16,
    /// The number of the hidden attribute with a dictionary for all names that it doesn't mention.
    pub extras: Option<u32>,
    /// The attributes that are only declared, if it is there for several bases. Others set them.
    pub(crate) open: Vec<Sym>,
    /// The module variable that says since when the class exists.
    pub variable: u32,
    pub(crate) text: String,
    pub kind: ClassKind,
    /// The built-in type that its objects are too.
    pub like: Like,
    /// The built-in type that this class of the library is for, if others have it as their base.
    pub for_built_in: Option<Builtin>,
    /// Whether it is only there as the base of others.
    pub(crate) is_only_base: bool,
    /// Whether it is a class of the library that has `dict` as its base in Python.
    pub is_dictionary: bool,
    /// Whether `isinstance` with it asks for all of those.
    pub is_for_dictionaries: bool,
    /// Whether it only says what other classes have to have.
    pub protocol: Protocol,
    /// What its objects do if they are functions.
    pub(crate) callee: Option<Callee>,
}

/// What `object.name` can mean.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Member {
    /// An attribute, by its number.
    Field(u32),
    /// A function.
    Method(u32),
    /// A variable of the module.
    Shared(u32),
}

impl Class {
    pub fn is_data(&self) -> bool {
        self.data.is_some()
    }

    pub fn method(&self, name: Sym) -> Option<u32> {
        self.methods.iter().find(|m| m.0 == name).map(|m| m.1)
    }

    /// Whether `object.name(...)` makes an object like this one, with other attributes.
    pub fn replaces(&self, name: Sym) -> bool {
        let is_it = name == Sym::REPLACED || name == Sym::REPLACE && self.like == Like::Tuple;
        is_it && self.method(name).is_none()
    }

    /// The method that gives the number, the text or the tuple that an object is. Some classes of
    /// the library are a dictionary, or are equal to a set.
    pub fn plain(&self) -> Option<u32> {
        self.method(Sym::AS_PLAIN).or_else(|| self.method(Sym::VALUE).filter(|_| self.is_value()))
    }

    /// Whether its objects are the members of an enum that are numbers or texts too.
    pub fn is_value(&self) -> bool {
        matches!(self.like, Like::Int { .. } | Like::Text { .. } | Like::Float)
    }

    pub fn member(&self, name: Sym) -> Option<Member> {
        if matches!(self.kind, ClassKind::Function | ClassKind::Cell) {
            // What a function takes along is its own business.
            return None;
        }
        let field = self.fields.iter().position(|f| f.name.sym == name).map(|index| Member::Field(index as u32));
        let shared = || self.shared.iter().find(|s| s.0 == name).map(|s| Member::Shared(s.1));
        field.or_else(|| self.method(name).map(Member::Method)).or_else(shared)
    }

    /// The name of what says whether an object lacks an attribute, if one can.
    pub fn hidden(&self, index: usize) -> Option<Sym> {
        self.fields[index].lack.map(|lack| self.fields[lack.at as usize].name.sym)
    }

    /// Whether an attribute only says whether another one is there, or holds some without a place.
    pub fn is_hidden(&self, index: usize) -> bool {
        self.extras == Some(index as u32)
            || self.fields.iter().any(|field| field.lack.is_some_and(|lack| lack.at as usize == index))
    }

    /// The names of all attributes that its objects have.
    pub fn members(&self) -> impl Iterator<Item = Sym> {
        let seen = self.fields.iter().enumerate().filter(|(index, _)| !self.is_hidden(*index));
        let fields = seen.map(|(_, field)| field.name.sym);
        fields.chain(self.methods.iter().map(|method| method.0)).chain(self.shared.iter().map(|shared| shared.0))
    }

    /// Whether `==` compares its objects by what is in them.
    pub fn has_equality(&self) -> bool {
        self.shown.is_some() && self.data.is_none_or(|data| data.eq)
    }

    /// Whether two of its objects can be equal at all, by their attributes or a method.
    pub fn is_compared_by_value(&self) -> bool {
        self.has_equality() || self.method(Sym::EQ).is_some()
    }
}

/// `type Json = str | list[Json]`
pub(crate) struct Recursive {
    pub sym: Sym,
    pub ty: Ty,
    pub text: String,
    /// Whether this look at the program has found out what is in it.
    pub is_read: bool,
}

/// A `TypedDict`: a dictionary whose type knows what belongs to each key. While the program
/// runs, it is one like any other, whose values can have all of these types.
pub(crate) struct Record {
    pub name: Name,
    pub text: String,
    pub ty: Ty,
    pub keys: Vec<Key>,
    /// Whether this look at the program has found out what is in it, or is doing that now.
    pub is_read: bool,
}

#[derive(Clone)]
pub(crate) struct Key {
    pub name: Name,
    pub text: String,
    pub ty: Ty,
    /// How the class writes that type.
    pub written: Option<ExprId>,
    pub is_required: bool,
}

/// Everything that types refer to.
#[derive(Default)]
pub struct Types {
    pub classes: Vec<Class>,
    /// How many of them belong to the library, and whether those start with the exceptions that
    /// Python has built in.
    pub prelude: u16,
    pub has_exceptions: bool,
    pub(crate) lists: Numbered<(Ty, Kind)>,
    pub(crate) dicts: Numbered<(Ty, Ty)>,
    pub(crate) sets: Numbered<Ty>,
    pub(crate) maybes: Numbered<Ty>,
    pub(crate) tuples: Numbered<Vec<Ty>>,
    pub(crate) each: Numbered<Ty>,
    pub(crate) unions: Vec<Vec<Ty>>,
    /// What a loop over a value of a union gives, whichever of them it is.
    pub(crate) items_in: HashMap<u16, Ty>,
    /// What a loop over a tuple gives whose parts have different types.
    pub(crate) mixed_parts: HashMap<u16, Ty>,
    /// The classes of generators that are objects, and what they give.
    pub gives_items: HashMap<u16, Ty>,
    /// The classes of exceptions that got something else than texts as their arguments.
    pub(crate) other_arguments: HashSet<u16>,
    /// The class of a `range` that is a value, if the program has one.
    pub range: Option<u16>,
    /// The same for `slice`, `complex` and `memoryview`.
    pub slice: Option<u16>,
    pub complex: Option<u16>,
    pub view: Option<u16>,
    /// What stands for a class in a place that takes anything, if the program has that.
    pub held: Option<crate::HeldClass>,
    /// What stands for all classes of the program in the annotation `type`.
    pub any_class: Option<u16>,
    /// The classes of objects that a weak reference can lead to, and what the library does at their
    /// end.
    pub weak: Set,
    pub weak_end: Option<u32>,
    /// The classes of enums whose members `json` writes as their value.
    pub written: Set,
    /// The `__hash__` of each class whose objects have none.
    pub unhashed: Set,
    /// The classes whose objects are code that stopped, and what goes in and out of it.
    pub waits: HashMap<u16, crate::Waits>,
    /// The unions that contain themselves, and what the program calls them.
    pub(crate) recursive: Vec<Recursive>,
    pub(crate) records: Vec<Record>,
    pub(crate) functions: Vec<Signed>,
    /// Those functions behind a `P` that have more than parameters by place.
    pub(crate) odd: HashSet<u32>,
    /// For each of them, the classes of the functions that can be there.
    pub takers: Vec<Vec<u16>>,
    /// Which values became one of them. Every look at whether a type fits can add to that.
    pub(crate) flows: Mutex<HashSet<(Ty, u16)>>,
    /// Functions without types yet that can be in the same place.
    pub(crate) links: Vec<(u16, u16)>,
    /// While types are being found, the functions that can be in the same place. A value stays
    /// the one that it is then, whatever its place says.
    pub(crate) together: Option<Vec<(u16, u16)>>,
    /// The unions that can be made, if types are being found and nothing simpler worked.
    pub(crate) mixes: Option<Mixes>,
    /// Whether something gets numbers of different types.
    pub(crate) has_met_numbers: bool,
    /// While types are being found, what a loop over an object of each class gives.
    pub(crate) in_loops: HashMap<u16, Ty>,
    /// The classes whose attributes have other places in the objects of some classes below them.
    pub(crate) spread: Set,
    /// The classes that also have copies for other bases.
    pub(crate) copied: Set,
}

/// Types of one kind, where each has a number.
#[derive(Clone)]
pub(crate) struct Numbered<T> {
    all: Vec<T>,
    numbers: HashMap<T, u16>,
}

impl<T> Default for Numbered<T> {
    fn default() -> Numbered<T> {
        Numbered { all: vec![], numbers: HashMap::new() }
    }
}

impl<T: Clone + Eq + Hash> Numbered<T> {
    /// The number of a type, which is a new one if nobody has asked for it yet.
    fn number_of(&mut self, ty: T) -> u16 {
        *self.numbers.entry(ty).or_insert_with_key(|ty| {
            self.all.push(ty.clone());
            (self.all.len() - 1) as u16
        })
    }

    fn known(&self, ty: &T) -> Option<u16> {
        self.numbers.get(ty).copied()
    }

    /// Adds a type that isn't the same as any other, even if it looks like that.
    pub fn add_own(&mut self, ty: T) -> u16 {
        self.all.push(ty);
        (self.all.len() - 1) as u16
    }

    /// Finishes one that came from [`Numbered::add_own`].
    pub fn set_own(&mut self, number: u16, ty: T) {
        self.all[number as usize] = ty;
    }
}

impl<T> Deref for Numbered<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.all
    }
}

impl Types {
    /// What the name of a built-in type or function stands for. A few types are classes of the
    /// library.
    pub(crate) fn built_in(&self, builtin: Builtin) -> Ty {
        let class = self.range.filter(|_| builtin == Builtin::Range);
        class.map_or(Ty::BuiltIn(builtin), Ty::Type)
    }

    pub(crate) fn add_class(&mut self, class: &typhon_syntax::Class, text: &str, variable: u32) {
        let (file, plain) = (class.file as usize, text.split('[').next().unwrap_or(text));
        let is_only_base = Source::is_only_base(file, plain);
        self.classes.push(Class {
            name: class.name,
            data: class.data,
            protocol: class.protocol,
            base: None,
            also: vec![],
            copy_of: None,
            root: self.classes.len() as u16,
            of: vec![],
            below: vec![],
            built_in: vec![],
            fields: vec![],
            init: None,
            taken: None,
            methods: vec![],
            shared: vec![],
            shown: None,
            beside: 0,
            extras: None,
            open: vec![],
            variable,
            text: text.trim_start_matches(|c| c == '_' && is_only_base).to_string(),
            kind: ClassKind::Written,
            like: class.like,
            for_built_in: Builtin::ALL
                .iter()
                .copied()
                .find(|builtin| is_only_base && text.strip_prefix('_') == Some(builtin.name()))
                .or((is_only_base && text == "_row").then_some(Builtin::Tuple)),
            is_only_base,
            is_dictionary: Source::is_dictionary(file, plain),
            is_for_dictionaries: file == Source::ANY && plain == "_Entries",
            callee: None,
        });
    }

    /// A class, and all that have it as a base.
    pub fn family(&self, class: u16) -> impl Iterator<Item = u16> {
        std::iter::once(class).chain(self.classes[class as usize].below.iter().copied())
    }

    /// The base that all objects have in common that can be in the same place as one of a class.
    pub fn root(&self, class: u16) -> u16 {
        self.classes[class as usize].root
    }

    /// The class whose objects one of this class can be put in order with. Others can be in the
    /// same place somewhere, but not there.
    pub fn root_of_order(&self, class: u16) -> u16 {
        let root = self.root(class);
        if let Some(base) = self.built_in_base(class) {
            // The highest one with its own way to do it, or else the built-in type.
            let has_own = |&class: &u16| {
                [Sym::LT, Sym::GT].into_iter().any(|name| {
                    let method = self.classes[class as usize].method(name);
                    method.is_some() && method != self.classes[base as usize].method(name)
                })
            };
            let line = std::iter::successors(Some(class), |&class| self.classes[class as usize].base);
            return line.filter(has_own).last().unwrap_or(base);
        }
        let first = if self.classes[root as usize].of.is_empty() { root } else { self.first_base(class) };
        let has_order = |class: u16| {
            let class = &self.classes[class as usize];
            class.method(Sym::LT).or(class.method(Sym::GT)).is_some()
        };
        if first == root && has_order(first) || !has_order(class) {
            return first;
        }
        // The highest ones with a method for it. Two of them belong together if a class is below both.
        let highest = |class: u16| {
            let mut all: Vec<u16> = self.above(class).filter(|&above| has_order(above)).collect();
            let known = all.clone();
            all.retain(|&one| !known.iter().any(|&other| other != one && self.is_below(one, other)));
            all
        };
        let mut group = highest(class);
        let mut next = 0;
        while let Some(&one) = group.get(next) {
            for other in self.family(one).flat_map(highest) {
                if !group.contains(&other) {
                    group.push(other);
                }
            }
            next += 1;
        }
        if let [one] = group[..] { one } else { first }
    }

    /// The first base of a class, which has none itself.
    pub(crate) fn first_base(&self, class: u16) -> u16 {
        std::iter::successors(Some(class), |&c| self.classes[c as usize].base).last().unwrap_or(class)
    }

    /// Tells all bases of a class that are known so far that it is below them.
    pub(crate) fn note_below(&mut self, class: u16) {
        let bases = |of: &Class| of.base.iter().chain(&of.also).copied().collect::<Vec<u16>>();
        let mut open = bases(&self.classes[class as usize]);
        while let Some(above) = open.pop() {
            let above = &mut self.classes[above as usize];
            if above.below.last() != Some(&class) {
                above.below.push(class);
                open.extend(bases(above));
            }
        }
    }

    /// Whether a class is another one, or has it as a base.
    pub fn is_below(&self, class: u16, base: u16) -> bool {
        class == base || self.classes[base as usize].below.contains(&class)
    }

    /// The classes in `type[A] | type[B]`, apart from a `None`.
    pub fn classes_of(&self, ty: Ty) -> Option<Vec<u16>> {
        let class = |ty: Ty| if let Ty::ClassOf(class) = ty { Some(class) } else { None };
        self.alternatives(ty).into_iter().map(class).collect()
    }

    /// Whether to see an object of the class `old` as one of `new`, which it is too.
    pub fn says_more(&self, new: u16, old: u16) -> bool {
        // Without further bases, only a class below the old one is possible.
        self.is_below(new, old) || !self.is_below(old, new) && !self.below_both(new, old).is_empty()
    }

    /// The classes that have both of two others as a base, without those below one of them.
    pub(crate) fn below_both(&self, a: u16, b: u16) -> Vec<u16> {
        let has_more = |class: u16| self.above(class).any(|above| !self.classes[above as usize].also.is_empty());
        let mut all = self.classes[a as usize].below.clone();
        all.retain(|&class| self.classes[class as usize].kind != ClassKind::Union);
        all.retain(|&class| has_more(class) && self.is_below(class, b));
        all.iter().copied().filter(|&class| !all.iter().any(|&c| c != class && self.is_below(class, c))).collect()
    }

    /// A class and all above it, as they are written. The line of its first bases comes first.
    pub fn above(&self, class: u16) -> impl Iterator<Item = u16> {
        let base = |&class: &u16| self.classes[class as usize].base;
        let mut all: Vec<u16> = std::iter::successors(Some(class), base).collect();
        let mut at = 0;
        while let Some(&class) = all.get(at) {
            // A union and a protocol that it only fits aren't bases.
            let is_written = |also: &&u16| !self.classes[**also as usize].of.contains(&class);
            let also = match self.classes[class as usize].kind {
                ClassKind::Union => &[][..],
                _ => &self.classes[class as usize].also,
            };
            for &also in also.iter().filter(is_written) {
                let line = std::iter::successors(Some(also), base);
                let new: Vec<u16> = line.take_while(|class| !all.contains(class)).collect();
                all.extend(new);
            }
            at += 1;
        }
        let mut written: Vec<u16> = vec![];
        for class in all.into_iter().map(|class| self.as_written(class)) {
            if !written.contains(&class) {
                written.push(class);
            }
        }
        written.into_iter()
    }

    /// The method that gives what a class with a built-in type as its base has of that type.
    pub fn based(&self, class: u16) -> Option<u32> {
        self.classes[class as usize].method(Sym::BASED)
    }

    /// The class of the library that a class has as its base for a built-in type.
    pub(crate) fn built_in_base(&self, class: u16) -> Option<u16> {
        self.based(class)?;
        std::iter::successors(Some(class), |&class| self.classes[class as usize].base)
            .find(|&class| self.classes[class as usize].is_only_base)
    }

    /// Whether only making an object of a class can say what it is, as for one below `str`.
    pub fn is_fixed(&self, class: u16) -> bool {
        let Some(base) = self.built_in_base(class) else { return false };
        let base = &self.classes[base as usize];
        match base.for_built_in {
            Some(base) => !matches!(base, Builtin::List | Builtin::Dict | Builtin::Set | Builtin::ByteArray),
            None => base.text.starts_with("frozenset") || base.text == "complex",
        }
    }

    /// What a class stands for, if it is a copy for other bases.
    pub fn as_written(&self, class: u16) -> u16 {
        self.classes[class as usize].copy_of.unwrap_or(class)
    }

    /// The property that `super().name` reads in a method of a class.
    pub fn property_above(&self, class: u16, name: Sym) -> Option<u32> {
        self.classes[self.classes[class as usize].base? as usize].method(name)
    }

    /// Whether an attribute can have another place in each class below this one.
    pub fn is_spread(&self, class: u16) -> bool {
        let of = &self.classes[class as usize];
        of.kind == ClassKind::Union || of.protocol != Protocol::No || self.spread.has(class.into())
    }

    /// Finds out for which classes that is so because of others with several bases.
    pub(crate) fn find_spread(&mut self) {
        self.spread = Set::default();
        for (number, class) in self.classes.iter().enumerate() {
            let has_place = |(index, field): (usize, &Field), below: &Class| {
                below.fields.get(index).is_some_and(|other| other.name.sym == field.name.sym)
            };
            let is_same = |&below: &u16| {
                let below = &self.classes[below as usize];
                class.fields.iter().enumerate().all(|field| has_place(field, below))
            };
            if class.kind == ClassKind::Written && !class.below.iter().all(is_same) {
                self.spread.insert(number as u32);
            }
        }
    }

    /// The class in the line above another one, or itself, that has the code of a third one.
    pub fn in_line(&self, class: u16, wanted: u16) -> Option<u16> {
        let mut line = std::iter::successors(Some(class), |&c| self.classes[c as usize].base);
        line.find(|&c| c == wanted || self.classes[c as usize].copy_of == Some(wanted))
    }

    /// The class that both have as a base, or that is a base of the other. Nothing if there are
    /// two such bases that have nothing to do with each other.
    fn shared_base(&self, a: u16, b: u16) -> Option<u16> {
        let mut shared = self.above(a).filter(|&c| self.is_below(b, c));
        let first = shared.next()?;
        shared.all(|c| self.is_below(first, c)).then_some(first)
    }

    /// The functions that a call of a method can end up in, if the object is of this class
    /// or of one below.
    pub fn implementations(&self, tree: &Tree, class: u16, name: Sym) -> Vec<u32> {
        let mut found: Vec<u32> = vec![];
        for function in self.family(class).filter_map(|c| self.classes[c as usize].method(name)) {
            if !found.contains(&function) && !tree.functions[function as usize].remarks.is_abstract {
                found.push(function);
            }
        }
        found
    }

    /// The method that a loop over what an object gives goes into. That is the one of its class,
    /// unless that has no code, and only one class below has some.
    pub fn generator_for(&self, tree: &Tree, class: u16, name: Sym) -> Option<u32> {
        let own = self.classes[class as usize].method(name)?;
        if !tree.functions[own as usize].remarks.is_abstract {
            return Some(own);
        }
        let [only] = self.implementations(tree, class, name)[..] else { return Some(own) };
        Some(only)
    }

    /// The method of a class that nobody has written yet, if there is one.
    pub fn missing(&self, tree: &Tree, class: u16) -> Option<u32> {
        self.all_missing(tree, class).first().copied()
    }

    pub fn all_missing(&self, tree: &Tree, class: u16) -> Vec<u32> {
        let methods = self.classes[class as usize].methods.iter().map(|m| m.1);
        methods.filter(|&f| tree.functions[f as usize].remarks.is_abstract).collect()
    }

    /// Whether a built-in function is the name of a type too.
    pub fn is_type(builtin: Builtin) -> bool {
        use Builtin::*;
        matches!(builtin, Int | Float | Bool | Str | List | Tuple | Dict | Set | Bytes | ByteArray)
    }

    /// The class of an object that is there.
    pub fn class_number(&self, ty: Ty) -> Option<u16> {
        match self.sure(ty) {
            Ty::Class(class) => Some(class),
            // There is at most one, which can stand for several.
            Ty::Union(union) => self.unions[union as usize].iter().find_map(|&ty| match ty {
                Ty::Class(class) if !self.is_function(ty) => Some(class),
                _ => None,
            }),
            _ => None,
        }
    }

    /// The types of a value that can have the form that a pattern wants.
    pub fn fitting(&self, ty: Ty, how: Fit, parts: u16) -> Vec<Ty> {
        let can_fit = |&ty: &Ty| match (how, self.kind(ty), self.parts(ty)) {
            (Fit::Mapping, kind, _) => kind == Some(Kind::Dict),
            (_, Some(Kind::List | Kind::Tuple), _) => true,
            (_, Some(Kind::Bytes | Kind::ByteArray), _) => false,
            (Fit::Exactly, _, Some(found)) => found.len() == parts as usize,
            (Fit::AtLeast, _, Some(found)) => found.len() >= parts as usize,
            _ => false,
        };
        let mut all = self.choices(self.sure(ty));
        all.retain(can_fit);
        all
    }

    /// The method of a class that looks like this, and its name.
    pub fn method_called(&self, tree: &Tree, class: u16, name: &str) -> Option<(Sym, u32)> {
        self.classes[class as usize].methods.iter().copied().find(|m| tree.symbols.name(m.0) == name)
    }

    /// Whether every value of a type, except `None`, is one of a built-in type.
    pub fn is_built_in(&self, ty: Ty, builtin: Builtin) -> bool {
        let of = match self.opened(self.sure(ty)) {
            // A bool is an int too.
            Ty::Bool if builtin == Builtin::Int => return true,
            Ty::Function(_) | Ty::Lambda(_) | Ty::ClassOf(_) | Ty::Type(_) => Builtin::Callable,
            Ty::Class(class) if builtin == Builtin::Callable => {
                return self.classes[class as usize].method(Sym::CALL).is_some() || self.is_held(Ty::Class(class));
            }
            Ty::Int => Builtin::Int,
            Ty::Float => Builtin::Float,
            Ty::Bool => Builtin::Bool,
            Ty::Str => Builtin::Str,
            Ty::List(number) => match self.lists[number as usize].1 {
                Kind::List => Builtin::List,
                Kind::Bytes => Builtin::Bytes,
                Kind::ByteArray => Builtin::ByteArray,
                _ => Builtin::Tuple,
            },
            Ty::Tuple(_) => Builtin::Tuple,
            Ty::Dict(_) => Builtin::Dict,
            Ty::Set(_) => Builtin::Set,
            Ty::Class(class) => {
                let above = |&class: &u16| self.classes[class as usize].base;
                let mut all = std::iter::successors(Some(class), above).map(|class| &self.classes[class as usize]);
                return all.any(|class| match class.like {
                    Like::Nothing | Like::Dict => class.for_built_in == Some(builtin),
                    Like::Int { .. } => builtin == Builtin::Int,
                    Like::Text { .. } => builtin == Builtin::Str,
                    Like::Float => builtin == Builtin::Float,
                    Like::Tuple => builtin == Builtin::Tuple,
                });
            }
            _ => return false,
        };
        of == builtin
    }

    /// Whether `isinstance` with a class asks for all of [`Types::dictionaries`].
    pub(crate) fn is_for_dictionaries(&self, wanted: Ty) -> bool {
        matches!(wanted, Ty::Type(class) if self.classes[class as usize].is_for_dictionaries)
    }

    /// The classes of the library that have `dict` as their base in Python, but not here.
    pub(crate) fn dictionaries(&self) -> impl Iterator<Item = Ty> {
        let is_it = |(_, class): &(usize, &Class)| class.is_dictionary;
        self.classes.iter().enumerate().filter(is_it).map(|(number, _)| Ty::Type(number as u16))
    }

    /// Whether a method gets an object.
    pub fn takes_object(tree: &Tree, function: u32) -> bool {
        let code = &tree.functions[function as usize];
        code.class.is_some() && matches!(code.kind, MethodKind::Object | MethodKind::Property)
    }

    pub(crate) fn list_of(&mut self, item: Ty) -> Ty {
        self.sequence_of(item, Kind::List)
    }

    /// Whether this is a tuple of any length.
    pub(crate) fn is_row(&self, ty: Ty) -> bool {
        matches!(ty, Ty::List(number) if self.lists[number as usize].1 == Kind::Tuple)
    }

    /// `tuple[item, ...]`
    pub(crate) fn row_of(&mut self, item: Ty) -> Ty {
        self.sequence_of(item, Kind::Tuple)
    }

    pub(crate) fn bytes(&mut self) -> Ty {
        self.sequence_of(Ty::Int, Kind::Bytes)
    }

    /// Whether this is `bytes` or `bytearray`.
    pub fn has_bytes(&self, ty: Ty) -> bool {
        self.kind(ty).is_some_and(Kind::has_bytes)
    }

    /// What `type Nested = list[Nested]` stands for, which is only one thing. Inside of other
    /// types it keeps its name, because it would never end otherwise.
    pub fn opened(&self, ty: Ty) -> Ty {
        match ty {
            Ty::Union(number)
                if let [only] = self.unions[number as usize][..]
                    && self.anything(ty).is_none() =>
            {
                only
            }
            ty => ty,
        }
    }

    /// The other way round.
    fn closed(&self, ty: Ty) -> Ty {
        let is_it = |known: &&Recursive| self.opened(self.sure(known.ty)) == ty;
        self.recursive.iter().find(is_it).map_or(ty, |known| self.sure(known.ty))
    }

    pub(crate) fn sequence_of(&mut self, item: Ty, kind: Kind) -> Ty {
        let item = self.closed(item);
        if item == Ty::Unknown { item } else { Ty::List(self.lists.number_of((item, kind))) }
    }

    /// The type of a parameter, if its arguments have this one.
    pub(crate) fn kept_by(&mut self, given: Given, ty: Ty) -> Ty {
        match given {
            Given::Rest => self.row_of(ty),
            Given::Others => self.dict_of(Ty::Str, ty),
            _ => ty,
        }
    }

    pub(crate) fn dict_of(&mut self, key: Ty, value: Ty) -> Ty {
        let (key, value) = (self.closed(key), self.closed(value));
        // A loop over its items gets both, and one over a changed set gets a list.
        let pair = self.tuple_of(vec![key, value]);
        if pair == Ty::Unknown {
            return pair;
        }
        // One with the same entries that is a `TypedDict` has a type of its own.
        Ty::Dict(self.dicts.number_of((key, value)))
    }

    /// What is known about a dictionary, if it is a `TypedDict`.
    #[inline]
    pub fn is_record(&self, ty: Ty) -> bool {
        self.record(ty).is_some()
    }

    pub(crate) fn record(&self, ty: Ty) -> Option<&Record> {
        self.records.iter().find(|record| record.ty == ty)
    }

    pub(crate) fn set_of(&mut self, item: Ty) -> Ty {
        let item = self.closed(item);
        if item == Ty::Unknown { item } else { Ty::Set(self.sets.number_of(item)) }
    }

    /// The type of a place that keeps such a value. Where it is always `None`, there could be a text.
    pub(crate) fn kept_as(&mut self, ty: Ty) -> Ty {
        if ty == Ty::None { self.maybe(Ty::Str) } else { ty }
    }

    pub(crate) fn maybe(&mut self, ty: Ty) -> Ty {
        match ty {
            Ty::Maybe(_) | Ty::None | Ty::Unknown => ty,
            _ => {
                let ty = self.widened(ty);
                let ty = self.closed(ty);
                Ty::Maybe(self.maybes.number_of(ty))
            }
        }
    }

    /// `None`, or an object of a class that isn't a function. The class itself needs no look.
    pub(crate) fn maybe_object(&mut self, class: u16) -> Ty {
        Ty::Maybe(self.maybes.number_of(Ty::Class(class)))
    }

    /// The type for one of several others.
    pub(crate) fn union(&mut self, all: Vec<Ty>) -> Ty {
        let is_same = |other: &Vec<Ty>| other.len() == all.len() && all.iter().all(|ty| other.contains(ty));
        // What an `Any` can be right now says nothing about what it means.
        let is_open = |number: usize| self.anything(Ty::Union(number as u16)).is_some();
        let known = (0..self.unions.len()).find(|&number| is_same(&self.unions[number]) && !is_open(number));
        Ty::Union(known.unwrap_or_else(|| {
            self.unions.push(all);
            self.unions.len() - 1
        }) as u16)
    }

    pub(crate) fn tuple_of(&mut self, mut items: Vec<Ty>) -> Ty {
        items.iter_mut().for_each(|item| *item = self.closed(*item));
        if items.contains(&Ty::Unknown) { Ty::Unknown } else { Ty::Tuple(self.tuples.number_of(items)) }
    }

    /// The type for something whose items nobody knows, because there are none.
    pub(crate) fn settled(&mut self, ty: Ty) -> Ty {
        // A text can be a key too, like `None`.
        self.settled_next_to(ty, Ty::Str)
    }

    /// The same, where each `None` in it stands next to values of a type.
    pub(crate) fn settled_next_to(&mut self, ty: Ty, other: Ty) -> Ty {
        match ty {
            Ty::Empty(kind @ (Kind::List | Kind::Tuple)) => self.sequence_of(Ty::Int, kind),
            Ty::Empty(Kind::Dict) => self.dict_of(Ty::Int, Ty::Int),
            Ty::Empty(Kind::Set) => self.set_of(Ty::Int),
            Ty::None => self.maybe(other),
            Ty::List(number) => {
                let (item, kind) = self.lists[number as usize];
                let item = self.settled_next_to(item, other);
                self.sequence_of(item, kind)
            }
            Ty::Set(_) => {
                let item = self.item(ty).unwrap_or(Ty::Int);
                let item = self.settled_next_to(item, other);
                self.set_of(item)
            }
            Ty::Dict(_) if !self.is_record(ty) => {
                let (key, value) = self.entry(ty).unwrap_or((Ty::Int, Ty::Int));
                let (key, value) = (self.settled_next_to(key, other), self.settled(value));
                self.dict_of(key, value)
            }
            Ty::Tuple(_) => {
                let parts = self.parts(ty).unwrap_or_default().to_vec();
                let parts = parts.into_iter().map(|ty| self.settled_next_to(ty, other)).collect();
                self.tuple_of(parts)
            }
            ty => ty,
        }
    }

    /// What each item has to be that a list, a set or a dictionary is made of.
    pub(crate) fn item_to_make(&mut self, ty: Ty) -> Ty {
        match self.entry(ty) {
            Some((key, value)) => self.tuple_of(vec![key, value]),
            None => self.item(ty).unwrap_or(Ty::Unknown),
        }
    }

    /// `list[str]`, if the program has any.
    pub fn list_of_texts(&self) -> Option<Ty> {
        self.list_with(Ty::Str)
    }

    /// What gives values of a type, one by one.
    pub(crate) fn each_of(&mut self, item: Ty) -> Ty {
        let item = self.closed(item);
        if item == Ty::Unknown { Ty::Unknown } else { Ty::Each(self.each.number_of(item)) }
    }

    /// What a loop over a value gets: the items of a list, the keys of a dictionary, or
    /// what something else gives one by one.
    pub fn item(&self, list: Ty) -> Option<Ty> {
        match list {
            Ty::Dict(number) => Some(self.dicts[number as usize].0),
            Ty::Set(number) => Some(self.sets[number as usize]),
            Ty::List(number) => Some(self.lists[number as usize].0),
            Ty::Each(number) => Some(self.each[number as usize]),
            _ => None,
        }
    }

    /// The types of the keys and the values of a dictionary.
    pub fn entry(&self, dict: Ty) -> Option<(Ty, Ty)> {
        match dict {
            Ty::Dict(number) => Some(self.dicts[number as usize]),
            _ => None,
        }
    }

    /// The type of the value that belongs to a key, which may be written out.
    pub fn item_with(&self, dict: Ty, key: Option<&str>) -> Option<Ty> {
        match key.and_then(|text| self.key(dict, text)) {
            Some(key) => Some(key.ty),
            None => Some(self.entry(dict)?.1),
        }
    }

    /// Which kind of container a type is.
    pub fn kind(&self, ty: Ty) -> Option<Kind> {
        match ty {
            Ty::List(number) => Some(self.lists[number as usize].1),
            Ty::Dict(_) => Some(Kind::Dict),
            Ty::Set(_) => Some(Kind::Set),
            Ty::Empty(kind) => Some(kind),
            _ => None,
        }
    }

    /// Whether Python allows such values as keys, which needs a hash.
    /// `of` says which class a function belongs to.
    pub(crate) fn can_be_key(&self, ty: Ty, of: &dyn Fn(u32) -> Option<u32>) -> bool {
        self.can_be_key_in(ty, of, &mut vec![])
    }

    /// The same for something in objects of the `outer` classes, about which that is still open.
    pub(crate) fn can_be_key_in(&self, ty: Ty, of: &dyn Fn(u32) -> Option<u32>, outer: &mut Vec<u16>) -> bool {
        match ty {
            Ty::Class(number) => self.has_hash(number, of, outer),
            Ty::Maybe(_) => self.can_be_key_in(self.sure(ty), of, outer),
            Ty::Tuple(number) => self.tuples[number as usize].iter().all(|&ty| self.can_be_key_in(ty, of, outer)),
            // Without anything else in the way, it can.
            Ty::Union(_) if self.is_recursive(ty) => {
                let (mut open, mut seen) = (self.choices(ty), vec![ty]);
                while let Some(ty) = open.pop() {
                    match self.sure(ty) {
                        ty if seen.contains(&ty) => {}
                        ty @ Ty::Union(_) => {
                            seen.push(ty);
                            open.extend(self.choices(ty));
                        }
                        Ty::Tuple(number) => open.extend(&self.tuples[number as usize]),
                        ty if self.kind(ty) == Some(Kind::Tuple) => open.extend(self.item(ty)),
                        ty if !self.can_be_key_in(ty, of, outer) => return false,
                        _ => {}
                    }
                }
                true
            }
            Ty::Union(_) => self.choices(ty).iter().all(|&ty| self.can_be_key_in(ty, of, outer)),
            Ty::Function(_) | Ty::Lambda(_) => true,
            ty if self.kind(ty) == Some(Kind::Tuple) => {
                self.item(ty).is_none_or(|item| self.can_be_key_in(item, of, outer))
            }
            ty if self.kind(ty) == Some(Kind::Bytes) => true,
            ty => self.kind(ty).is_none(),
        }
    }

    /// Whether a type is a union that contains itself.
    pub(crate) fn is_recursive(&self, ty: Ty) -> bool {
        self.recursive.iter().any(|known| self.sure(known.ty) == ty)
    }

    /// The type of a list with such items, if the program has one.
    pub fn list_with(&self, item: Ty) -> Option<Ty> {
        self.lists.known(&(item, Kind::List)).map(Ty::List)
    }

    /// The types of what is in a tuple.
    pub fn parts(&self, tuple: Ty) -> Option<&[Ty]> {
        match tuple {
            Ty::Tuple(number) => Some(&self.tuples[number as usize]),
            _ => None,
        }
    }

    /// The type of everything in a tuple, if that is only one, or a base that all have.
    pub fn same_parts(&self, tuple: Ty) -> Option<Ty> {
        let (first, rest) = self.parts(tuple)?.split_first()?;
        rest.iter().try_fold(*first, |all, &ty| match (all, ty) {
            (Ty::Class(a), Ty::Class(b)) => Some(Ty::Class(self.shared_base(a, b)?)),
            (Ty::ClassOf(a), Ty::ClassOf(b)) => Some(Ty::ClassOf(self.shared_base(a, b)?)),
            _ => (all == ty).then_some(all),
        })
    }

    /// What a loop over a tuple gives.
    pub fn each_part(&self, tuple: Ty) -> Option<Ty> {
        let Ty::Tuple(number) = tuple else { return None };
        self.same_parts(tuple).or_else(|| self.mixed_parts.get(&number).copied())
    }

    /// Whether a value of type `found` can go where one of type `wanted` is expected. Nobody
    /// can change a tuple, so its parts only have to fit one by one.
    pub fn fits(&self, found: Ty, wanted: Ty) -> bool {
        match (found, wanted) {
            _ if found == wanted || found == Ty::Unknown || wanted == Ty::Unknown => true,
            (Ty::None, Ty::Maybe(_)) => true,
            (Ty::Class(class), Ty::Class(base)) => self.is_below(class, base) || self.can_meet(class, base),
            (Ty::ClassOf(class), Ty::ClassOf(base)) => self.is_below(class, base),
            (Ty::Class(class), Ty::Function(wanted)) => self.function_fits(class, wanted),
            (Ty::Function(found), Ty::Function(wanted)) => self.functions_fit(found, wanted),
            (Ty::Maybe(_), Ty::Maybe(_)) => self.fits(self.sure(found), self.sure(wanted)),
            (_, Ty::Maybe(_)) => self.fits(found, self.sure(wanted)),
            // Going through both could go on forever.
            (Ty::Union(_), Ty::Union(_)) if self.is_recursive(found) && self.is_recursive(wanted) => false,
            (Ty::Union(_), _) => self.choices(found).iter().all(|&ty| self.fits(ty, wanted)),
            (_, Ty::Union(_)) => self.choices(wanted).iter().any(|&ty| self.fits(found, ty)),
            (Ty::Tuple(a), Ty::Tuple(b)) => {
                let (a, b) = (&self.tuples[a as usize], &self.tuples[b as usize]);
                a.len() == b.len() && a.iter().zip(b).all(|(&a, &b)| self.fits(a, b))
            }
            (Ty::Tuple(parts), Ty::List(row)) if self.lists[row as usize].1 == Kind::Tuple => {
                self.tuples[parts as usize].iter().all(|&part| self.fits(part, self.lists[row as usize].0))
            }
            (Ty::List(a), Ty::List(b)) if [a, b].iter().all(|&row| self.lists[row as usize].1 == Kind::Tuple) => {
                self.fits(self.lists[a as usize].0, self.lists[b as usize].0)
            }
            _ => false,
        }
    }

    /// The type without the possibility of `None`.
    pub fn sure(&self, ty: Ty) -> Ty {
        match ty {
            Ty::Maybe(number) => self.maybes[number as usize],
            ty => ty,
        }
    }

    pub fn class(&self, ty: Ty) -> Option<&Class> {
        match ty {
            Ty::Class(number) => Some(&self.classes[number as usize]),
            _ => None,
        }
    }

    /// The type for values of both types, if there is one.
    pub(crate) fn join(&mut self, a: Ty, b: Ty) -> Option<Ty> {
        Some(match (a, b) {
            _ if a == b => a,
            (Ty::Mixed | Ty::Slice | Ty::Each(_) | Ty::Type(_) | Ty::BuiltIn(_) | Ty::Super(_), _) => {
                return None;
            }
            (_, Ty::Mixed | Ty::Slice | Ty::Each(_) | Ty::Type(_) | Ty::BuiltIn(_) | Ty::Super(_)) => {
                return None;
            }
            (Ty::Class(one), Ty::Class(other)) if !self.is_function(a) && !self.is_function(b) => {
                match self.shared_base(one, other).or_else(|| self.shared_base(other, one)) {
                    Some(base) => Ty::Class(base),
                    None => {
                        let count = self.taken_count(a).min(self.taken_count(b));
                        let (a, b) = (self.as_function(a, count)?, self.as_function(b, count)?);
                        self.join(a, b)?
                    }
                }
            }
            (Ty::ClassOf(one), Ty::ClassOf(other)) => {
                Ty::ClassOf(self.shared_base(one, other).or_else(|| self.shared_base(other, one))?)
            }
            (Ty::Class(a), Ty::Class(b)) if self.can_meet(a, b) => {
                self.together.iter_mut().for_each(|all| all.push((a, b)));
                Ty::Class(a.min(b))
            }
            (Ty::Class(_) | Ty::Function(_), Ty::Class(_) | Ty::Function(_)) => {
                // Parameters with a default count only where the other function has them too.
                let count = self.taken_count(a).min(self.taken_count(b));
                let mut general = |ty| {
                    let stays = self.together.is_some() && self.is_function(ty);
                    if stays { Some(ty) } else { self.as_function(ty, count) }
                };
                let (a, b) = (general(a)?, general(b)?);
                match (self.fits(a, b), self.fits(b, a)) {
                    (true, _) => b,
                    (_, true) => a,
                    _ => return None,
                }
            }
            (Ty::Lambda(one), Ty::Lambda(other)) => {
                self.links.push((one, other));
                a
            }
            (Ty::Lambda(_), all) | (all, Ty::Lambda(_)) if self.is_function(all) => self.widened(all),
            (Ty::None, ty) | (ty, Ty::None) => self.maybe(ty),
            (Ty::Maybe(_), _) | (_, Ty::Maybe(_)) => {
                let both = self.join(self.sure(a), self.sure(b))?;
                self.maybe(both)
            }
            (all @ Ty::Union(_), ty) | (ty, all @ Ty::Union(_)) if self.fits(ty, all) => all,
            (Ty::Empty(kind), all) | (all, Ty::Empty(kind)) if self.kind(all) == Some(kind) => all,
            (Ty::List(_), Ty::List(_))
                if self.kind(a) == self.kind(b) && (!self.is_complete(a) || !self.is_complete(b)) =>
            {
                let item = self.join(self.item(a)?, self.item(b)?)?;
                self.sequence_of(item, self.kind(a)?)
            }
            (Ty::Set(_), Ty::Set(_)) if !self.is_complete(a) || !self.is_complete(b) => {
                let item = self.join(self.item(a)?, self.item(b)?)?;
                self.set_of(item)
            }
            (Ty::Dict(_), Ty::Dict(_)) if !self.is_complete(a) || !self.is_complete(b) => {
                let (a, b) = (self.entry(a)?, self.entry(b)?);
                let (key, value) = (self.join(a.0, b.0)?, self.join(a.1, b.1)?);
                self.dict_of(key, value)
            }
            (Ty::Tuple(x), Ty::Tuple(y)) if self.tuples[x as usize].len() == self.tuples[y as usize].len() => {
                let (a, b) = (self.parts(a)?.to_vec(), self.parts(b)?.to_vec());
                let both: Option<Vec<Ty>> = a.into_iter().zip(b).map(|(a, b)| self.join(a, b)).collect();
                self.tuple_of(both?)
            }
            // Of different lengths, they only have in common what they contain.
            _ if [a, b].iter().all(|&ty| self.is_tuple(ty)) => {
                let (tuple, other) = if let Ty::Tuple(_) = a { (a, b) } else { (b, a) };
                let mut parts = self.parts(tuple)?.to_vec();
                match self.parts(other) {
                    Some(more) => parts.extend(more),
                    None => parts.extend(self.item(other)),
                }
                let all = parts.iter().skip(1).try_fold(*parts.first()?, |all, &part| self.join(all, part))?;
                let row = self.row_of(all);
                (self.item(other).is_none() || other == row).then_some(row)?
            }
            _ => return None,
        })
    }

    /// Whether a value is a tuple of any kind.
    pub fn is_tuple(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Tuple(_)) || self.kind(ty) == Some(Kind::Tuple)
    }

    /// The method that gives the number, the text or the tuple that an object is.
    pub fn plain_method(&self, class: u16) -> u32 {
        self.classes[class as usize].plain().expect("the parser adds it to those")
    }

    /// The method that gives what an object stands for, unless it already is one of the class that
    /// is wanted.
    pub fn method_for(&self, class: u16, wanted: Ty) -> Option<u32> {
        let is_one = matches!(wanted, Ty::Class(wanted) if self.is_below(class, wanted));
        if is_one { None } else { self.classes[class as usize].plain() }
    }

    /// Whether nothing about a type is left open.
    pub(crate) fn is_complete(&self, ty: Ty) -> bool {
        match ty {
            Ty::Class(_) | Ty::ClassOf(_) | Ty::Str | Ty::Function(_) => true,
            Ty::List(_) | Ty::Set(_) => self.item(ty).is_some_and(|item| self.is_complete(item)),
            Ty::Dict(_) => self.entry(ty).is_some_and(|(key, value)| self.is_complete(key) && self.is_complete(value)),
            Ty::Maybe(_) => self.is_complete(self.sure(ty)),
            Ty::Tuple(number) => self.tuples[number as usize].iter().all(|&ty| self.is_complete(ty)),
            Ty::Union(_) => self.is_recursive(ty) || self.choices(ty).iter().all(|&ty| self.is_complete(ty)),
            ty => ty.is_number(),
        }
    }

    /// Whether Python would print it the same way every time.
    pub(crate) fn is_printable(&self, ty: Ty) -> bool {
        match self.sure(ty) {
            Ty::Class(class) if self.family(class).all(|c| self.text_method(c, false).is_some()) => true,
            ty => self.without_text(ty).is_none(),
        }
    }

    /// A class in a value of which Python would only print the address.
    pub(crate) fn without_text(&self, ty: Ty) -> Option<u16> {
        let mut found = None;
        self.each_class(ty, |class| {
            if found.is_none() && self.classes[class as usize].shown.is_none() {
                found = Some(class);
            }
        });
        found
    }

    /// Whether there are more types than numbers for their shapes.
    pub(crate) fn is_too_large(&self) -> bool {
        let of_items = self.lists.len() + self.dicts.len() + self.sets.len();
        let others = self.tuples.len() + self.maybes.len() + self.unions.len();
        // Text and all functions together have a shape of their own.
        self.classes.len() + of_items + others + 2 > u16::MAX.into()
    }

    /// What the runtime knows about types: how an object looks in memory. Text comes
    /// first, then classes, lists, dictionaries, sets, tuples, everything that can be `None`,
    /// and unions.
    pub fn shape(&self, ty: Ty) -> Option<u16> {
        let lists = 1 + self.classes.len() as u16;
        let dicts = lists + self.lists.len() as u16;
        let sets = dicts + self.dicts.len() as u16;
        let tuples = sets + self.sets.len() as u16;
        let maybes = tuples + self.tuples.len() as u16;
        let unions = maybes + self.maybes.len() as u16;
        match ty {
            Ty::Str => Some(0),
            Ty::Class(number) => Some(1 + number),
            Ty::List(number) => Some(lists + number),
            Ty::Dict(number) => Some(dicts + number),
            Ty::Set(number) => Some(sets + number),
            Ty::Tuple(number) => Some(tuples + number),
            Ty::Maybe(number) => Some(maybes + number),
            Ty::Union(number) => Some(unions + number),
            // Only an object itself knows which function it is.
            Ty::Function(_) => Some(unions + self.unions.len() as u16),
            _ => None,
        }
    }

    /// The shape that stands for all objects that can be where one of a class is.
    pub fn root_shape(&self, class: u16) -> u16 {
        let is_function = self.classes[class as usize].kind == ClassKind::Function;
        let kind = if is_function { Ty::Function(0) } else { Ty::Class(self.root(class)) };
        self.shape(kind).expect("every class has one")
    }

    pub fn shapes(&self) -> impl Iterator<Item = Ty> {
        let all = |count: usize, ty: fn(u16) -> Ty| (0..count as u16).map(ty);
        let classes =
            std::iter::once(Ty::Str).chain(all(self.classes.len(), Ty::Class)).chain(all(self.lists.len(), Ty::List));
        let classes = classes.chain(all(self.dicts.len(), Ty::Dict)).chain(all(self.sets.len(), Ty::Set));
        let parts = classes.chain(all(self.tuples.len(), Ty::Tuple)).chain(all(self.maybes.len(), Ty::Maybe));
        let parts = parts.chain(all(self.unions.len(), Ty::Union));
        parts.chain(all(self.functions.len().min(1), Ty::Function))
    }

    /// Calls `each` for every class whose objects can be inside of a value.
    pub fn each_class(&self, ty: Ty, mut each: impl FnMut(u16)) {
        let (mut open, mut seen, mut unions) = (vec![ty], vec![], vec![]);
        while let Some(ty) = open.pop() {
            match ty {
                Ty::Class(number) if !seen.contains(&number) => {
                    seen.push(number);
                    each(number);
                    let class = &self.classes[number as usize];
                    open.extend(class.fields.iter().filter_map(|f| f.ty));
                    open.extend(class.below.iter().map(|&c| Ty::Class(c)));
                }
                Ty::Maybe(_) => open.push(self.sure(ty)),
                Ty::List(_) | Ty::Set(_) => open.extend(self.item(ty)),
                Ty::Dict(number) => open.extend(<[Ty; 2]>::from(self.dicts[number as usize])),
                Ty::Tuple(number) => open.extend(&self.tuples[number as usize]),
                Ty::Union(_) => self.open_union(ty, &mut unions, &mut open),
                Ty::Function(number) => {
                    open.extend(self.takers[number as usize].iter().map(|&class| Ty::Class(class)));
                }
                _ => {}
            }
        }
    }

    /// Whether objects of some class can be inside of a value.
    pub(crate) fn has_class(&self, ty: Ty) -> bool {
        let mut unions = vec![];
        self.has_class_in(ty, &mut unions)
    }

    fn has_class_in(&self, ty: Ty, unions: &mut Vec<Ty>) -> bool {
        match ty {
            Ty::Class(_) => true,
            Ty::Maybe(_) => self.has_class_in(self.sure(ty), unions),
            Ty::List(_) | Ty::Set(_) => self.item(ty).is_some_and(|item| self.has_class_in(item, unions)),
            Ty::Dict(number) => {
                let (key, value) = self.dicts[number as usize];
                self.has_class_in(key, unions) || self.has_class_in(value, unions)
            }
            Ty::Tuple(number) => self.tuples[number as usize].iter().any(|&part| self.has_class_in(part, unions)),
            Ty::Union(_) => {
                let mut open = vec![];
                self.open_union(ty, unions, &mut open);
                open.into_iter().any(|ty| self.has_class_in(ty, unions))
            }
            Ty::Function(number) => !self.takers[number as usize].is_empty(),
            _ => false,
        }
    }

    /// Whether an `Any` can be in a value, or an `object`, if both are given as `names`.
    pub(crate) fn reaches_any(&self, ty: Ty, names: &[Sym]) -> bool {
        let (mut open, mut unions) = (vec![ty], vec![]);
        while let Some(ty) = open.pop() {
            match ty {
                _ if self.recursive.is_empty() => return false,
                _ if self.anything(ty).is_some_and(|name| names.contains(&name)) => return true,
                Ty::Maybe(_) => open.push(self.sure(ty)),
                Ty::List(_) | Ty::Set(_) => open.extend(self.item(ty)),
                Ty::Dict(number) => open.extend(<[Ty; 2]>::from(self.dicts[number as usize])),
                Ty::Tuple(number) => open.extend(&self.tuples[number as usize]),
                Ty::Union(_) => self.open_union(ty, &mut unions, &mut open),
                _ => {}
            }
        }
        false
    }

    /// Goes on with the types of a union, if that didn't happen before.
    pub fn open_union(&self, union: Ty, seen: &mut Vec<Ty>, open: &mut Vec<Ty>) {
        if !seen.contains(&union) {
            seen.push(union);
            open.extend(self.choices(union));
        }
    }

    pub fn name(&self, ty: Ty) -> String {
        let is_it = |known: &&Recursive| known.ty == ty || known.is_anything() && self.sure(known.ty) == ty;
        if let Some(known) = self.recursive.iter().find(is_it) {
            return known.text.clone();
        }
        match ty {
            Ty::Int => "int".into(),
            Ty::Float => "float".into(),
            Ty::Bool => "bool".into(),
            Ty::None => "None".into(),
            Ty::Str => "str".into(),
            Ty::Class(number) => self.classes[number as usize].text.clone(),
            Ty::List(number) => match self.lists[number as usize] {
                (item, Kind::Tuple) => format!("tuple[{}, ...]", self.name(item)),
                (_, Kind::Bytes) => "bytes".into(),
                (_, Kind::ByteArray) => "bytearray".into(),
                (item, _) => format!("list[{}]", self.name(item)),
            },
            Ty::Maybe(_) => format!("{} | None", self.name(self.sure(ty))),
            Ty::Union(_) => {
                let names: Vec<String> = self.choices(ty).iter().map(|&ty| self.name(ty)).collect();
                names.join(" | ")
            }
            Ty::Tuple(number) => {
                let parts: Vec<String> = self.tuples[number as usize].iter().map(|&ty| self.name(ty)).collect();
                format!("tuple[{}]", parts.join(", "))
            }
            Ty::Dict(_) if let Some(record) = self.record(ty) => record.text.clone(),
            Ty::Dict(number) => {
                let (key, value) = self.dicts[number as usize];
                format!("dict[{}, {}]", self.name(key), self.name(value))
            }
            Ty::Set(_) => format!("set[{}]", self.item(ty).map_or_else(String::new, |item| self.name(item))),
            Ty::Empty(Kind::List) => "list[?]".into(),
            Ty::Empty(Kind::Tuple) => "tuple[?, ...]".into(),
            Ty::Empty(Kind::Dict) => "dict[?, ?]".into(),
            Ty::Empty(Kind::Set) => "set[?]".into(),
            Ty::Empty(Kind::Bytes | Kind::ByteArray) => "bytes".into(),
            Ty::Function(number) => {
                let Signed { params, returns, .. } = &self.functions[number as usize];
                let params: Vec<String> = params.iter().map(|&ty| self.name(ty)).collect();
                format!("Callable[[{}], {}]", params.join(", "), self.name(*returns))
            }
            Ty::Lambda(_) => "Callable[?]".into(),
            Ty::Each(number) => format!("Iterator[{}]", self.name(self.each[number as usize])),
            Ty::BuiltIn(builtin) => format!("type[{}]", builtin.name()),
            Ty::ClassOf(number) if self.any_class == Some(number) => "type".into(),
            Ty::Type(number) | Ty::ClassOf(number) | Ty::Super(number) => {
                format!("type[{}]", self.classes[number as usize].text)
            }
            Ty::Slice => "slice".into(),
            Ty::Mixed | Ty::Unknown => "?".into(),
        }
    }

    /// "an `int`", for messages.
    pub fn a(&self, ty: Ty) -> String {
        match ty {
            Ty::None => "`None`".into(),
            Ty::Empty(Kind::List) => "an empty list".into(),
            Ty::Empty(Kind::Tuple) => "an empty tuple".into(),
            Ty::Empty(Kind::Dict) => "an empty dictionary".into(),
            Ty::Empty(Kind::Set) => "an empty set".into(),
            Ty::Lambda(_) => "a function".into(),
            Ty::Type(_) | Ty::BuiltIn(_) | Ty::Super(_) => "a class".into(),
            _ => {
                let name = self.name(ty);
                let article = if name.starts_with(['a', 'e', 'i', 'o', 'A', 'E', 'I', 'O']) { "an" } else { "a" };
                format!("{article} `{name}`")
            }
        }
    }
}

/// What a list can do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ListMethod {
    Append,
    Clear,
    Copy,
    Count,
    Extend,
    Index,
    Insert,
    Pop,
    Remove,
    Reverse,
    Sort,
}

impl ListMethod {
    pub const ALL: [(&str, ListMethod); 11] = [
        ("append", ListMethod::Append),
        ("clear", ListMethod::Clear),
        ("copy", ListMethod::Copy),
        ("count", ListMethod::Count),
        ("extend", ListMethod::Extend),
        ("index", ListMethod::Index),
        ("insert", ListMethod::Insert),
        ("pop", ListMethod::Pop),
        ("remove", ListMethod::Remove),
        ("reverse", ListMethod::Reverse),
        ("sort", ListMethod::Sort),
    ];
    pub fn named(name: &str) -> Option<ListMethod> {
        ListMethod::ALL.iter().find(|m| m.0 == name).map(|m| m.1)
    }

    /// Those that a tuple has too.
    pub fn of_tuples(name: &str) -> Option<ListMethod> {
        ListMethod::named(name).filter(|method| matches!(method, ListMethod::Index | ListMethod::Count))
    }

    /// Whether the length of the list can be another one after it.
    pub fn resizes(self) -> bool {
        use ListMethod::*;
        !matches!(self, Copy | Count | Index | Reverse | Sort)
    }
}

#[test]
fn every_type_has_a_number_of_its_own() {
    let mut types = Types::default();
    let lists: Vec<Ty> = (0..300).map(|class| types.sequence_of(Ty::Class(class), Kind::List)).collect();
    assert_eq!(types.sequence_of(Ty::Class(7), Kind::List), lists[7]);
    assert_eq!(types.list_with(Ty::Class(299)), Some(lists[299]));
    assert_ne!(types.sequence_of(Ty::Class(7), Kind::Tuple), lists[7]);
    assert!(!types.is_too_large());
    (0..65_300).for_each(|class| _ = types.set_of(Ty::Class(class)));
    assert!(types.is_too_large());
}

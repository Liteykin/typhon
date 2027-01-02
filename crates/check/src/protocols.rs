//! `class Shape(Protocol)`: a type for every class that has the same attributes and methods.
//!
//! Nobody has to name it as a base, so a look at the program finds out which classes fit. For
//! the next one it is a base of them like any other, and calls go to the class of the object.

use crate::generics::Found;
use crate::maps::{DictMethod, SetMethod};
use crate::text::TextMethod;
use crate::types::{Kind, ListMethod, Member};
use crate::walk::Checker;
use crate::{Ty, Types};
use std::collections::HashMap;
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{
    Builtin, ClassKind, Expr, ExprId, Given, Item, MethodKind, Name, Param, Protocol, Sym, Tree, listed,
};

/// Which classes fit each protocol.
#[derive(Default)]
pub(crate) struct Protocols {
    pub all: Vec<(u16, Vec<u16>)>,
    /// What else gets to a place for one: values of Python's own types, and members of enums.
    pub others: HashMap<u16, Vec<Ty>>,
    /// Python's own types and the enums that have everything a protocol names.
    pub built_in: Vec<(u16, Vec<Ty>)>,
    pub is_new: bool,
    /// How often somebody has looked for them.
    pub looks: u32,
}

/// More would mean that what fits depends on what fits.
const MOST_LOOKS: u32 = 8;

/// What `Any` means.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Anything {
    /// Somebody still has to say what it is.
    Unclear,
    /// A bound allows whatever the methods of its types take.
    Fits,
}

/// Why a class doesn't fit a protocol.
pub(crate) enum Lack {
    /// It doesn't have something with this name.
    Nothing(Name),
    /// It has something else.
    Other(Name, Name),
    /// Its method takes or returns something else.
    Method(Box<Diagnostic>),
}

/// Whether a class of the library that lacks a special method lacks it in Python too.
fn is_certain(class: &str, name: &str) -> bool {
    const CERTAIN: &str = "\
        __abs__ __aenter__ __aexit__ __aiter__ __anext__ __await__ __bool__ __buffer__ __bytes__ __call__ \
        __complex__ __contains__ __delitem__ __enter__ __exit__ __float__ __fspath__ __getitem__ __hash__ \
        __index__ __int__ __iter__ __len__ __next__ __reversed__ __round__ __setitem__";
    let is_odd = matches!((class, name), ("Match", "__getitem__") | ("Future" | "Task", "__iter__"));
    CERTAIN.split(' ').any(|one| one == name) && !is_odd
}

/// Whether objects need a hash to fit a protocol.
pub(crate) fn wants_hash(tree: &Tree, protocol: u16) -> bool {
    let (from, to) = tree.classes[protocol as usize].methods;
    tree.functions[from as usize..to as usize].iter().any(|method| method.name.sym == Sym::HASH)
}

impl Types {
    /// Makes a protocol a base of the classes that fit. If it wants a hash, not all of those below
    /// them do: an `__eq__` takes that away.
    pub(crate) fn stand_for(&mut self, protocol: u16, of: &[u16], wants_hash: bool) {
        let family = |&class: &u16| self.family(class).take(if wants_hash { 1 } else { usize::MAX });
        let mut below: Vec<u16> = of.iter().flat_map(family).collect();
        below.extend(&self.classes[protocol as usize].below);
        below.sort_unstable();
        below.dedup();
        below.retain(|&class| class != protocol);
        for &class in of {
            self.classes[class as usize].also.push(protocol);
        }
        let known = &mut self.classes[protocol as usize];
        (known.of, known.below) = (of.to_vec(), below);
    }

    pub(crate) fn is_protocol(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Class(class) if self.classes[class as usize].protocol != Protocol::No)
    }
}

impl Checker<'_, '_> {
    /// A protocol with nothing but a `__call__` that takes everything by position is the same as a
    /// `Callable[...]`.
    pub(crate) fn as_callable(&mut self, id: ExprId, ty: Ty) -> Ty {
        let Ty::Class(class) = ty else { return ty };
        let (tree, of) = (self.tree, &self.tree.classes[class as usize]);
        if of.protocol != Protocol::No && self.anything == Anything::Unclear && self.asks_anything(class) {
            let what = format!("`{}`, which has an `Any`, as anything but a bound is", self.out.known.name(ty));
            self.report(Diagnostic::unsupported(&what, tree.span(id)));
            return Ty::Unknown;
        }
        if of.protocol == Protocol::No || of.base.is_some() || of.fields.len > 0 || of.shared.len > 0 {
            return ty;
        }
        let [call] = &tree.functions[of.methods.0 as usize..of.methods.1 as usize] else { return ty };
        let params = tree.params(call);
        let is_plain =
            |param: &Param| param.default.is_none() && matches!(param.given, Given::ByPlace | Given::ByPlaceOrName);
        if call.name.sym != Sym::CALL || !call.remarks.is_abstract || !params.iter().all(is_plain) {
            return ty;
        }

        let outside = (std::mem::take(&mut self.given), self.entered);
        self.enter_types(Item::Function(of.methods.0));
        let types: Option<Vec<Ty>> = params[1..].iter().map(|param| Some(self.annotation(param.ty?, false))).collect();
        let returns = call.returns.map(|ty| self.annotation(ty, true));
        (self.given, self.entered) = outside;
        match (types, returns) {
            (Some(types), Some(returns)) => self.out.known.function_of(types, returns),
            _ => Ty::Unknown,
        }
    }

    /// Whether a protocol has a method with an `Any`.
    fn asks_anything(&self, protocol: u16) -> bool {
        let (tree, (from, to)) = (self.tree, self.tree.classes[protocol as usize].methods);
        let is_any = |ty: ExprId| {
            tree.exprs[tree.first_of(ty)..=ty.index()].iter().any(|expr| matches!(expr, Expr::Name(Sym::ANY)))
        };
        tree.functions[from as usize..to as usize]
            .iter()
            .any(|method| tree.params(method).iter().filter_map(|param| param.ty).chain(method.returns).any(is_any))
    }

    /// Whether a type has everything that a protocol asks for as a bound. What is done with it
    /// is looked at for each type anyway.
    pub(crate) fn has_all_of(&mut self, ty: Ty, bound: Ty) -> bool {
        let Ty::Class(protocol) = bound else { return false };
        if !self.out.known.is_protocol(bound) || self.out.known.fits(ty, bound) {
            return false;
        }
        match ty {
            Ty::Class(class) => self.lacks_most(class, protocol).is_none(),
            _ => self.names_of(protocol).iter().all(|&name| self.is_built_in(ty, self.tree.name(name))),
        }
    }

    /// The type of a place for objects that fit a protocol, with everything else that gets there.
    pub(crate) fn with_others(&mut self, ty: Ty) -> Ty {
        let Ty::Class(protocol) = ty else { return ty };
        if self.anything == Anything::Fits {
            return ty;
        }
        let Some(mut all) = self.lessons.protocols.others.get(&protocol).cloned() else { return ty };
        // Without a class that fits, there are no objects of it.
        if !self.out.known.classes[protocol as usize].below.is_empty() {
            all.insert(0, ty);
        }
        self.union_of(&all)
    }

    /// Whether a value can stand for a protocol although no class of the program says so. Its place
    /// then takes such values from the next look on.
    pub(crate) fn stands_in(&mut self, id: ExprId, wanted: Ty) -> bool {
        let known = &self.out.known;
        let protocols: Vec<Ty> = known.alternatives(wanted).into_iter().filter(|&ty| known.is_protocol(ty)).collect();
        if protocols.is_empty() {
            return false;
        }
        let found = self.settle(id);
        let known = &self.out.known;
        if !known.is_complete(found) || matches!(found, Ty::Maybe(_)) && !matches!(wanted, Ty::Maybe(_)) {
            return false;
        }
        let odd = known.alternatives(found).into_iter().filter(|&ty| !known.fits(ty, wanted));
        for ty in odd.collect::<Vec<Ty>>() {
            let fits = |this: &mut Self, protocol| {
                let is_other = match ty {
                    Ty::Class(class) => this.tree.classes[class as usize].is_enum(),
                    _ => true,
                };
                is_other && this.has_all_of(ty, protocol) && this.returns_the_same(ty, protocol)
            };
            let Some(&Ty::Class(protocol)) = protocols.iter().find(|&&protocol| fits(self, protocol)) else {
                return false;
            };
            let others = self.lessons.protocols.others.entry(protocol).or_default();
            if !others.contains(&ty) {
                others.push(ty);
                self.lessons.is_new = true;
            }
        }
        true
    }

    /// Whether the methods of a built-in type return what a protocol says, as far as their names
    /// alone tell what they return.
    fn returns_the_same(&self, ty: Ty, protocol: Ty) -> bool {
        let (Ty::Class(class), false) = (protocol, matches!(ty, Ty::Class(_))) else { return true };
        let known = &self.out.known;
        let items_fit = |method: u32| {
            let returns = self.out.signatures[method as usize].returns;
            let wanted = returns.and_then(|returns| known.item(returns));
            wanted.is_none_or(|wanted| known.item(ty).is_none_or(|item| known.fits(item, wanted)))
        };
        self.out.known.classes[class as usize].methods.iter().all(|&(name, method)| {
            if let Sym::ITER | Sym::REVERSED = name {
                return items_fit(method);
            }
            let Some(returns) = returned_by(ty, name) else { return true };
            self.out.signatures[method as usize].returns.is_none_or(|wanted| self.out.known.fits(returns, wanted))
        })
    }

    /// The types with which a generic protocol fits a value, going by its methods.
    pub(crate) fn types_by_methods(&mut self, ty: Ty, protocol: u16) -> Option<Vec<Ty>> {
        let tree = self.tree;
        let class = &tree.classes[protocol as usize];
        let params = &tree.generics[class.generic.filter(|_| class.protocol != Protocol::No)? as usize].params;
        let mut found: Found = params.iter().map(|param| (param.name.sym, None)).collect();
        for method in class.methods.0..class.methods.1 {
            let code = &tree.functions[method as usize];
            let name = code.name.sym;
            let returns = if let Some((_, function)) = self.out.known.special(ty, name) {
                let signature = &self.out.signatures[function as usize];
                let (taken, returns) = (signature.params.clone(), signature.returns);
                for (param, taken) in tree.params(code).iter().zip(taken).skip(1) {
                    param.ty.into_iter().for_each(|wanted| self.find_in(wanted, taken, None, &mut found));
                }
                if code.remarks.is_async { returns.and_then(|ty| self.awaited_result(ty)) } else { returns }
            } else if let Some(own) = self.attribute_type(ty, name) {
                Some(own)
            } else if let Sym::ITER | Sym::REVERSED = name {
                self.out.known.item(ty).map(|item| self.out.known.each_of(item))
            } else {
                returned_by(ty, name)
            };
            if let (Some(wanted), Some(returns)) = (code.returns, returns) {
                self.find_in(wanted, returns, None, &mut found);
            }
        }
        for field in &tree.params[class.fields.range()] {
            if let (Some(wanted), Some(ty)) = (field.ty, self.attribute_type(ty, field.name.sym)) {
                self.find_in(wanted, ty, None, &mut found);
            }
        }
        found.into_iter().map(|found| found.1).collect()
    }

    /// The type of an attribute, if an object has it itself.
    fn attribute_type(&self, ty: Ty, name: Sym) -> Option<Ty> {
        let class = &self.out.known.classes[self.out.known.class_number(ty)? as usize];
        let Some(Member::Field(index)) = class.member(name) else { return None };
        class.fields[index as usize].ty
    }

    /// Whether Python's own types have a method with this name.
    pub(crate) fn is_built_in(&self, ty: Ty, name: &str) -> bool {
        let known = &self.out.known;
        let (kind, is_number, is_text) = (known.kind(ty), ty.is_number(), ty == Ty::Str);
        let is_row = known.is_tuple(ty);
        if let Ty::Union(_) = ty {
            // Each of them has to have it, and to be in order with all others.
            let is_order = matches!(name, "__lt__" | "__le__" | "__gt__" | "__ge__");
            return known.choices(ty).into_iter().all(|ty| self.is_built_in(ty, name))
                && (!is_order || self.have_order(ty, ty));
        }
        match name {
            _ if matches!(ty, Ty::Maybe(_) | Ty::None) || known.is_function(ty) => false,
            "__eq__" | "__ne__" | "__str__" | "__repr__" => true,
            "__hash__" => known.can_be_key(ty, &|_| None),
            "__lt__" | "__le__" | "__gt__" | "__ge__" => kind == Some(Kind::Set) || self.have_order(ty, ty),
            "__len__" | "__iter__" | "__contains__" => kind.is_some() || is_text || is_row,
            // A tuple and a text only have it through `Sequence`.
            "__reversed__" => kind.is_some_and(|kind| kind != Kind::Set) || is_text || is_row,
            "__getitem__" => kind.is_some_and(|kind| kind != Kind::Set) || is_text || is_row,
            "__setitem__" | "__delitem__" => matches!(kind, Some(Kind::List | Kind::Dict | Kind::ByteArray)),
            "__add__" | "__mul__" => is_number || is_text || is_row || kind.is_some_and(Kind::is_sequence),
            "__buffer__" => matches!(kind, Some(Kind::Bytes | Kind::ByteArray)),
            "__sub__" => is_number || kind == Some(Kind::Set),
            "__and__" | "__or__" | "__xor__" => matches!(ty, Ty::Int | Ty::Bool) || kind == Some(Kind::Set),
            "__index__" => matches!(ty, Ty::Int | Ty::Bool),
            "__mod__" => is_number || is_text,
            "__truediv__" | "__floordiv__" | "__pow__" | "__neg__" | "__pos__" | "__abs__" | "__int__"
            | "__float__" | "__round__" | "__bool__" => is_number,
            _ if is_text => TextMethod::named(name).is_some(),
            _ => match kind {
                Some(Kind::List) => ListMethod::named(name).is_some(),
                Some(Kind::Dict) => DictMethod::named(name).is_some(),
                Some(Kind::Set) => SetMethod::named(name).is_some(),
                Some(Kind::Tuple) => ListMethod::of_tuples(name).is_some(),
                Some(kind) => self.has_bytes_method(kind, name),
                None => is_row && ListMethod::of_tuples(name).is_some(),
            },
        }
    }

    /// `isinstance(value, Closer)` only asks for the names. That has to be the same as fitting.
    pub(crate) fn can_be_checked(&mut self, value: Ty, id: ExprId) {
        let tree = self.tree;
        if let Expr::Tuple(classes) = tree[id] {
            return tree.items[classes.range()].iter().for_each(|&class| self.can_be_checked(value, class));
        }
        if let Expr::Name(Sym::OBJECT) = tree[id] {
            let title = "everything is an `object`, so this is always `True`";
            return self.report(Diagnostic::new("E0203", title, tree.span(id), ""));
        }
        let Ty::Type(protocol) = self.out.types[id.index()] else { return };
        if self.counted_as(protocol).is_some() {
            return;
        }
        let (known, text) = (&self.out.known, self.out.known.name(Ty::Class(protocol)));
        match known.classes[protocol as usize].protocol {
            Protocol::No => return,
            Protocol::Checkable => {}
            Protocol::Plain => {
                let title = format!("`isinstance` only works for `{text}` with `@runtime_checkable`");
                let problem = Diagnostic::new("E0205", title, tree.span(id), "");
                let there = tree.name_span(tree.classes[protocol as usize].name);
                return self.report(problem.also(there, "write it above this class"));
            }
        }
        let odd = known.alternatives(known.sure(value)).into_iter().find_map(|ty| match ty {
            Ty::Class(class) => known.family(class).find(|&class| {
                known.classes[class as usize].protocol == Protocol::No
                    && known.classes[class as usize].kind == ClassKind::Written
                    && !known.is_below(class, protocol)
                    && self.lacks_name(class, protocol).is_none()
            }),
            _ => None,
        });
        let names = self.names_of(protocol);
        let nothing = listed::of_type("NoneType").unwrap_or_default();
        if matches!(value, Ty::None | Ty::Maybe(_)) && names.iter().all(|&name| nothing.contains(&self.tree.name(name)))
        {
            let what = format!("asking for `{text}`, which `None` is too, is");
            return self.report(Diagnostic::unsupported(&what, tree.span(id)));
        }
        // A class of the library may lack a special method that Python's has.
        let vague = known.alternatives(value).into_iter().find(|&ty| match ty {
            Ty::Class(class) if Source::is_library(self.source.file_of(tree.classes[class as usize].name.at)) => {
                let lack = self.lacks_name(class, protocol).map(|name| tree.name(name));
                let own = self.names_of_python(class);
                lack.is_some_and(|name| match own {
                    Some(own) => names.iter().all(|&name| own.contains(&tree.name(name))),
                    None => name.starts_with("__") && !is_certain(tree.name(tree.classes[class as usize].name), name),
                })
            }
            _ => false,
        });
        if let Some(ty) = vague {
            let what = format!("asking whether {} is a `{text}` is", self.a(ty));
            return self.report(Diagnostic::unsupported(&what, tree.span(id)));
        }
        if let Some(class) = odd {
            let class = known.name(Ty::Class(class));
            let what = format!("asking for `{text}`, whose names `{class}` has with other types, is");
            self.report(Diagnostic::unsupported(&what, tree.span(id)));
        }
    }

    /// Finds the classes that fit each protocol, for the next look.
    pub(crate) fn find_protocols(&mut self) {
        let count = self.out.known.classes.len() as u16;
        // Nothing is known yet about the methods of one without types for its type parameters.
        let is_protocol =
            |&class: &u16| self.out.known.classes[class as usize].protocol != Protocol::No && self.has_all_types(class);
        let protocols: Vec<u16> = (0..count).filter(is_protocol).collect();
        let with_enums = |&protocol: &u16| {
            let enums = (0..count).filter(|&class| self.tree.classes[class as usize].is_enum());
            let enums = enums.filter(|&class| self.has_names_of(class, protocol)).map(Ty::Type);
            (protocol, self.built_in_with(protocol).into_iter().map(Ty::BuiltIn).chain(enums).collect())
        };
        let built_in: Vec<_> = protocols.iter().map(with_enums).collect();
        self.lessons.is_new |= self.lessons.protocols.built_in != built_in;
        self.lessons.protocols.built_in = built_in;
        // Nothing has the type of one with an `Any`.
        let protocols: Vec<u16> = protocols.into_iter().filter(|&class| !self.asks_anything(class)).collect();
        if protocols.is_empty() || self.lessons.protocols.looks > MOST_LOOKS {
            return self.lessons.protocols.is_new = false;
        }
        let mut found: Vec<(u16, Vec<u16>)> = vec![];
        let before: Vec<Vec<u16>> =
            protocols.iter().map(|&class| self.out.known.classes[class as usize].below.clone()).collect();
        for &protocol in &protocols {
            let fits = |&class: &u16| self.can_fit(class, protocol) && self.has_names_of(class, protocol);
            let of: Vec<u16> = (0..count).filter(fits).collect();
            // Nobody calls the methods of what only `isinstance` asks for.
            let is_called = self.counted_as(protocol).is_none();
            for &(name, wanted) in
                self.out.known.classes[protocol as usize].methods.clone().iter().filter(|_| is_called)
            {
                for &class in &of {
                    if let Some(Member::Method(own)) = self.out.known.classes[class as usize].member(name) {
                        self.learn_returned(wanted, own);
                    }
                }
            }
            found.push((protocol, of));
        }
        // What fits can depend on what else fits, so everything does until something is wrong.
        loop {
            for (protocol, of) in &found {
                self.out.known.stand_for(*protocol, of, wants_hash(self.tree, *protocol));
            }
            let mut is_done = true;
            for (protocol, of) in &mut found {
                let count = of.len();
                let is_open = self.counted_as(*protocol).is_none();
                of.retain(|&class| !is_open || self.lacks(class, *protocol).is_none());
                is_done &= of.len() == count;
            }
            for (protocol, below) in protocols.iter().zip(&before) {
                self.out.known.classes[*protocol as usize].below.clone_from(below);
            }
            if is_done {
                break;
            }
        }
        let known = &mut self.lessons.protocols;
        known.is_new = known.all != found;
        known.looks += 1;
        known.all = found;
    }

    /// The name of a class like `Mapping`, which only `isinstance` asks for. What its methods
    /// return makes no difference.
    pub(crate) fn counted_as(&self, protocol: u16) -> Option<&str> {
        let name = self.out.known.classes[protocol as usize].name;
        let is_it = self.source.module("builtins.protocols") == Some(self.source.file_of(name.at));
        Some(self.tree.name(name)).filter(|name| is_it && !name.starts_with("Supports"))
    }

    /// What usually passes a test for such a class, and has a type for whatever is in it.
    pub(crate) fn usual_for_test(&self, class: u16) -> Option<Ty> {
        match self.counted_as(class)? {
            "Mapping" | "MutableMapping" => Some(Ty::BuiltIn(Builtin::Dict)),
            "Sequence" | "MutableSequence" | "Iterable" | "Collection" => Some(Ty::BuiltIn(Builtin::List)),
            _ => None,
        }
    }

    /// Whether `isinstance` takes an object of a class for one that fits a protocol.
    fn has_names_of(&self, class: u16, protocol: u16) -> bool {
        match self.counted_as(protocol) {
            Some(name) => self.counts_as(class, protocol, name),
            None => self.lacks_name(class, protocol).is_none(),
        }
    }

    /// Whether an object of a class is one of these. Python has a list for some of them.
    fn counts_as(&self, class: u16, protocol: u16, name: &str) -> bool {
        if !name.ends_with("View") && !self.names_of(protocol).is_empty() {
            return self.lacks_name(class, protocol).is_none();
        }
        let (tree, known) = (self.tree, &self.out.known);
        let is_abstract = |&above: &u16| {
            let class = tree.classes[above as usize].name;
            tree.name(class) == name && self.source.module("builtins.abstract") == Some(self.source.file_of(class.at))
        };
        let is_listed = |&above: &u16| {
            let class = tree.classes[above as usize].name;
            let text = tree.name(class).trim_start_matches('_');
            let listed = match name {
                "Sequence" => "deque range memoryview array UserList UserString",
                "MutableSequence" => "deque array UserList",
                "Mapping" => "OrderedDict defaultdict Counter ChainMap UserDict Environ frozendict mappingproxy",
                "MutableMapping" => "OrderedDict defaultdict Counter ChainMap UserDict Environ",
                "Set" => "frozenset dict_keys dict_items odict_keys odict_items KeysView ItemsView",
                "MappingView" => {
                    "dict_keys dict_items dict_values odict_keys odict_items odict_values KeysView ItemsView ValuesView"
                }
                "KeysView" => "dict_keys odict_keys KeysView",
                "ItemsView" => "dict_items odict_items ItemsView",
                "ValuesView" => "dict_values ValuesView",
                _ => "",
            };
            self.source.is_built_in(tree.name_span(class)) && listed.split(' ').any(|other| other == text)
        };
        known.above(class).any(|above| is_abstract(&above) || is_listed(&above))
    }

    /// Whether a class can be one of those that fit. One with the protocol as a base always does.
    fn can_fit(&self, class: u16, protocol: u16) -> bool {
        let known = &self.out.known;
        let is_made_from = known.above(class).any(|c| c == protocol);
        let is_enum = self.tree.classes[class as usize].is_enum();
        let own = &known.classes[class as usize];
        // Nobody makes objects of the library's class for a built-in type, only of those below.
        own.kind == ClassKind::Written && !own.is_only_base && self.has_all_types(class) && !is_made_from && !is_enum
    }

    /// Whether a class has no type parameters, or something stands for each of them.
    fn has_all_types(&self, class: u16) -> bool {
        self.tree.classes[class as usize].generic.is_none()
            || self.lessons.instances.types(Item::Class(class.into())).is_some()
    }

    /// The names that a class needs to fit a protocol.
    fn names_of(&self, protocol: u16) -> Vec<Name> {
        let (of, code) = (&self.out.known.classes[protocol as usize], &self.tree.classes[protocol as usize]);
        if code.generic.is_some() && of.methods.is_empty() && of.fields.is_empty() {
            // Nobody has given it any types.
            return self.tree.functions[code.methods.0 as usize..code.methods.1 as usize]
                .iter()
                .map(|f| f.name)
                .collect();
        }
        let methods = of.methods.iter().map(|method| self.tree.functions[method.1 as usize].name);
        methods.chain(of.fields.iter().map(|field| field.name)).collect()
    }

    /// Python's own types that have all of these names. That is what `isinstance` asks for.
    fn built_in_with(&self, protocol: u16) -> Vec<Builtin> {
        use Builtin::*;
        match self.counted_as(protocol) {
            Some("Sequence") => return vec![Str, Bytes, ByteArray, List, Tuple],
            Some("MutableSequence") => return vec![ByteArray, List],
            Some("Mapping" | "MutableMapping") => return vec![Dict],
            Some("Set" | "MutableSet") => return vec![Set],
            Some("MappingView" | "KeysView" | "ItemsView" | "ValuesView") => return vec![],
            Some("Reversible") => return vec![Str, Bytes, ByteArray, List, Tuple, Dict],
            _ => {}
        }
        let names: Vec<&str> = self.names_of(protocol).into_iter().map(|name| self.tree.name(name)).collect();
        let has_all = |builtin: &Builtin| {
            let own = listed::of_type(builtin.name()).unwrap_or_default();
            // What can change says that it has no hash.
            let can_change = matches!(builtin, List | Dict | Set | ByteArray);
            names.iter().all(|name| match *name {
                "__call__" => *builtin == Callable,
                "__hash__" => !can_change,
                name if *builtin == Callable => listed::OBJECT.split(' ').any(|own| own == name),
                name => own.contains(&name),
            })
        };
        [Int, Float, Str, Bytes, ByteArray, List, Tuple, Dict, Set, Callable].into_iter().filter(has_all).collect()
    }

    /// One of them that a class doesn't have.
    pub(crate) fn lacks_name(&self, class: u16, protocol: u16) -> Option<Name> {
        let known = &self.out.known;
        let (is_enum, class) = (self.tree.classes[class as usize].is_enum(), &known.classes[class as usize]);
        // Every object has a hash, unless something else makes it equal to others.
        let is_missing = |name: &Name| match name.sym {
            Sym::HASH if class.method(Sym::HASH).is_some_and(|hash| known.unhashed.has(hash)) => true,
            Sym::HASH if is_enum && class.method(Sym::EQ).is_some() => class.method(Sym::HASH).is_none(),
            Sym::HASH if class.has_equality() => !class.data.is_some_and(|data| data.frozen),
            Sym::HASH if class.method(Sym::EQ).is_none() && class.protocol == Protocol::No => false,
            name => class.member(name).is_none(),
        };
        self.names_of(protocol).into_iter().find(is_missing)
    }

    /// Why a class doesn't fit a protocol, apart from that it doesn't.
    fn lacks_most(&mut self, class: u16, protocol: u16) -> Option<Lack> {
        let known = &mut self.out.known.classes[protocol as usize];
        let below = known.below.clone();
        known.below.push(class);
        known.below.sort_unstable();
        let lack = self.lacks(class, protocol);
        self.out.known.classes[protocol as usize].below = below;
        lack
    }

    /// Why a class doesn't fit a protocol, if it doesn't.
    pub(crate) fn lacks(&self, class: u16, protocol: u16) -> Option<Lack> {
        if let Some(name) = self.lacks_name(class, protocol) {
            return Some(Lack::Nothing(name));
        }
        if self.is_only_names(protocol) {
            return None;
        }
        let (tree, known) = (self.tree, &self.out.known);
        let (class, protocol) = (&known.classes[class as usize], &known.classes[protocol as usize]);
        let name_of = |member: Member| match member {
            Member::Field(index) => class.fields[index as usize].name,
            Member::Method(function) => tree.functions[function as usize].name,
            Member::Shared(_) => class.name,
        };
        for field in &protocol.fields {
            let member = class.member(field.name.sym).expect("it has all names");
            if !matches!(member, Member::Field(index) if class.fields[index as usize].ty == field.ty) {
                return Some(Lack::Other(field.name, name_of(member)));
            }
        }
        for &(name, wanted) in &protocol.methods {
            // Every object has some methods, although no class of the program says so.
            let Some(member) = class.member(name) else { continue };
            let code = &tree.functions[wanted as usize];
            let is_property = code.kind == MethodKind::Property;
            match member {
                Member::Method(found) => {
                    if let Some(problem) = self.cant_replace(wanted, found) {
                        return Some(Lack::Method(Box::new(problem)));
                    }
                }
                // Whoever only reads something doesn't notice whether a method runs.
                Member::Field(index)
                    if is_property
                        && self.out.signatures[wanted as usize].returns == class.fields[index as usize].ty => {}
                _ => return Some(Lack::Other(code.name, name_of(member))),
            }
        }
        None
    }

    /// Whether this is what `isinstance` asks for with `Reversible` and the like. Python only
    /// looks at the names there.
    fn is_only_names(&self, protocol: u16) -> bool {
        let name = self.tree.classes[protocol as usize].name;
        Some(self.source.file_of(name.at)) == self.source.module("builtins.protocols")
            && self.source.snippet(self.tree.name_span(name)).starts_with('_')
    }

    /// The same for a value of a built-in type.
    fn why_not_built_in(&self, problem: Diagnostic, found: Ty, protocol: Ty) -> Diagnostic {
        let Ty::Class(class) = protocol else { return problem };
        let lack = self.names_of(class).into_iter().find(|&name| !self.is_built_in(found, self.tree.name(name)));
        match lack {
            Some(name) => {
                let label = format!("{} has no `{}`", self.a(found), self.tree.name(name));
                problem.also(self.tree.name_span(name), label)
            }
            None => problem,
        }
    }

    /// Says why a value doesn't fit a protocol.
    #[cold]
    pub(crate) fn why_not(&mut self, problem: Diagnostic, found: Ty, wanted: Ty) -> Diagnostic {
        let known = &self.out.known;
        let (Ty::Class(protocol), true) = (known.sure(wanted), known.is_protocol(known.sure(wanted))) else {
            return problem;
        };
        let lack = match known.sure(found) {
            Ty::Class(class) if !known.is_function(found) => self.lacks_most(class, protocol),
            _ => None,
        };
        let (tree, known) = (self.tree, &self.out.known);
        let (Ty::Class(class), false) = (known.sure(found), known.is_function(found)) else {
            if known.sure(found) == Ty::None {
                return problem;
            }
            let what = match known.is_function(known.sure(found)) {
                true => {
                    "a function can only stand for a protocol with one `__call__` that takes everything by position"
                }
                false => return self.why_not_built_in(problem, known.sure(found), Ty::Class(protocol)),
            };
            return problem.note(format!("in this version, {what}"));
        };
        let text = known.name(Ty::Class(class));
        match lack.or_else(|| self.lacks(class, protocol)) {
            None => problem,
            Some(Lack::Nothing(name)) => {
                problem.also(tree.name_span(name), format!("`{text}` has no `{}`", tree.name(name)))
            }
            Some(Lack::Other(wanted, has)) => problem
                .also(tree.name_span(wanted), "this is what it needs")
                .also(tree.name_span(has), format!("this isn't the same in `{text}`")),
            Some(Lack::Method(why)) => {
                let label = if why.main.text.is_empty() { String::new() } else { format!(": {}", why.main.text) };
                problem.also(why.main.span, format!("{}{label}", why.title))
            }
        }
    }
}

/// What a method of a built-in type returns, if its name alone says so.
fn returned_by(ty: Ty, name: Sym) -> Option<Ty> {
    Some(match name {
        Sym::LEN | Sym::HASH | Sym::INT | Sym::INDEX | Sym::TRUNC | Sym::FLOOR | Sym::CEIL => Ty::Int,
        Sym::FLOAT => Ty::Float,
        Sym::BOOL | Sym::CONTAINS => Ty::Bool,
        Sym::STR | Sym::REPR | Sym::FORMAT => Ty::Str,
        Sym::ABS | Sym::NEG | Sym::POS if ty == Ty::Bool => Ty::Int,
        Sym::ABS | Sym::NEG | Sym::POS => ty,
        _ => return None,
    })
}

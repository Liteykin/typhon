//! What objects can do without the special method for it, because Python makes do with others: a
//! loop counts through `__getitem__`, `in` looks at what a loop gives, and `dict(...)` asks for the
//! `keys`. The library has a function for each of these.

use crate::generators::{Iteration, Start};
use crate::split::Act;
use crate::walk::Checker;
use crate::{Kind, Plain, Ty};
use typhon_base::{Kept, Part, Source};
use typhon_syntax::{Builtin, CompareOp, ExprId, Item, Sym};

impl Checker<'_, '_> {
    /// What a loop gives that starts at `__getitem__(0)`.
    pub(crate) fn item_by_place(&self, ty: Ty) -> Option<Ty> {
        self.item_at(ty, Ty::Int)
    }

    /// What `object[index]` gives for an object.
    pub(crate) fn item_at(&self, ty: Ty, index: Ty) -> Option<Ty> {
        let (_, first) = self.out.known.special(ty, Sym::GET_ITEM)?;
        let signature = &self.out.signatures[self.version_for(first, Sym::GET_ITEM, index).0 as usize];
        let is_taken = signature.params.get(1).is_some_and(|&wanted| self.out.known.fits(index, wanted));
        is_taken.then(|| signature.returns.unwrap_or(Ty::Unknown))
    }

    /// Lets a loop count through an object, forwards or backwards. Returns what it gives.
    pub(crate) fn iterate_by_place(&mut self, id: ExprId, ty: Ty, is_back: bool) -> Option<Ty> {
        if is_back && self.out.known.special(ty, Sym::LEN).is_none() {
            return None;
        }
        let item = self.item_by_place(ty)?;
        if self.clues.is_some() {
            return Some(item);
        }
        let name = if is_back { "_each_back" } else { "_each_by_place" };
        if let Some(function) = self.library_for(id, name, vec![ty, item])? {
            self.note_call(id, function);
            self.out.iterators.insert(id, Iteration { start: Start::By(function), by: None });
        }
        Some(item)
    }

    /// `item in object` without a `__contains__`. Returns whether this is one.
    pub(crate) fn look_through(&mut self, id: ExprId, op: CompareOp, left: ExprId, right: ExprId) -> bool {
        let (ty, known) = (self.out.types[right.index()], &self.out.known);
        let is_other = matches!(ty, Ty::Class(class) if known.range != Some(class)) && self.plain_type(ty) == ty;
        if !is_other || known.special(ty, Sym::CONTAINS).is_some() || self.clues.is_some() {
            return false;
        }
        let Some(item) = self.item_by_type(ty) else { return false };
        let found = self.settle(left);
        if [found, item].contains(&Ty::Unknown) {
            return true;
        }
        if !self.can_be_equal(found, item) {
            self.fit(left, item, None);
            return true;
        }
        let name = if op == CompareOp::In { "_is_among" } else { "_is_not_among" };
        match self.library_for(id, name, vec![found, ty]) {
            Some(function) => function.map(|function| self.becomes_exact_call(id, function, &[left, right])),
            None => {
                if matches!(ty, Ty::Class(class) if self.is_iterator(class)) {
                    self.source.keep(Kept { at: 0, what: Part::Class });
                }
                return false;
            }
        };
        true
    }

    /// The types of the keys and of the values, if `dict(...)` can ask an object for them.
    pub(crate) fn entry_by_keys(&self, ty: Ty) -> Option<(Ty, Ty)> {
        let Ty::Class(class) = ty else { return None };
        let methods = &self.out.known.classes[class as usize].methods;
        let keys = methods.iter().find(|method| self.tree.symbols.name(method.0) == "keys")?.1;
        let key = match self.out.signatures[keys as usize].returns {
            Some(keys) if keys != Ty::Unknown => self.item_by_type(keys)?,
            _ => Ty::Unknown,
        };
        Some((key, self.item_at(ty, key)?))
    }

    /// `dict(value)` for an object with `keys`, or for a value with one of several types.
    pub(crate) fn dict_by_keys(&mut self, id: ExprId, value: ExprId) -> Option<Ty> {
        let ty = self.out.types[value.index()];
        let Some((key, item)) = self.entry_by_keys(ty) else {
            return self.split(id, Act::Call(Builtin::Dict), value, &[value], Checker::can_be_dict);
        };
        if [key, item].contains(&Ty::Unknown) {
            return Some(Ty::Unknown);
        }
        if let Some(function) = self.library_for(id, "_dict_of", vec![ty, key, item])? {
            self.becomes_exact_call(id, function, &[value]);
        }
        Some(self.out.known.dict_of(key, item))
    }

    /// `update(value)` for such an object.
    pub(crate) fn update_by_keys(&mut self, id: ExprId, dict: ExprId, value: ExprId) -> Option<()> {
        let ty = self.out.types[value.index()];
        let found = self.entry_by_keys(ty)?;
        let wanted = self.out.known.entry(self.out.types[dict.index()])?;
        if [found.0, found.1, wanted.0, wanted.1].contains(&Ty::Unknown) {
            return Some(());
        }
        if !self.out.known.fits(found.0, wanted.0) || !self.out.known.fits(found.1, wanted.1) {
            return None;
        }
        if let Some(function) = self.library_for(id, "_update_by_keys", vec![ty, wanted.0, wanted.1])? {
            self.becomes_exact_call(id, function, &[dict, value]);
        }
        Some(())
    }

    /// Makes a dictionary of such an object right where it is, such as for `{**value}`.
    pub(crate) fn as_dict(&mut self, id: ExprId) -> Option<Ty> {
        let ty = self.out.types[id.index()];
        let (function, dict) = match self.entry_by_keys(ty) {
            Some((key, item)) if [key, item].contains(&Ty::Unknown) => return Some(Ty::Unknown),
            Some((key, item)) => {
                let function = self.library_for(id, "_dict_of", vec![ty, key, item])?;
                (function, self.out.known.dict_of(key, item))
            }
            None => self.function_to_split(id, Act::Call(Builtin::Dict), id, &[id], Checker::can_be_mapping)?,
        };
        let Some(function) = function.filter(|_| dict != Ty::Unknown) else { return Some(Ty::Unknown) };
        self.note_call(id, function);
        self.out.plain.insert(id, (Plain::By(function), ty));
        self.out.types[id.index()] = dict;
        Some(dict)
    }

    fn can_be_mapping(&self, ty: Ty) -> bool {
        self.out.known.kind(self.plain_type(ty)) == Some(Kind::Dict)
            || self.entry_by_keys(ty).is_some()
            || matches!(ty, Ty::Class(class) if self.own_dict(class).is_some())
    }

    fn can_be_dict(&self, ty: Ty) -> bool {
        let is_pair = |item: Ty| self.out.known.parts(item).is_some_and(|parts| parts.len() == 2);
        self.can_be_mapping(ty) || self.item_by_type(ty).is_some_and(is_pair)
    }

    /// The function of the library with this name for certain types. The outer `None` means that
    /// nobody read it, the inner one that the next look has it.
    pub(crate) fn library_for(&mut self, id: ExprId, name: &str, types: Vec<Ty>) -> Option<Option<u32>> {
        let function = self.library_function(name, Source::FUNCTIONS)?;
        let generic = self.tree.functions[function as usize].generic.expect("it works for all types");
        Some(self.instance(self.tree.span(id), generic, types).map(|item| match item {
            Item::Function(function) => function,
            Item::Class(_) => unreachable!("it is made of a function"),
        }))
    }
}

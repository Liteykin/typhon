//! Which `__eq__` has a say in whether an object is equal to a stranger, which is something of another
//! kind or of a class that has nothing to do with its own.

use crate::Program;
use typhon_check::Ty;
use typhon_ir::{Type, kind};
use typhon_syntax::Sym;

impl Program<'_, '_> {
    /// Whether an `__eq__` has a say in what something of this type is equal to.
    pub(crate) fn has_own_equals(&self, ty: Type) -> bool {
        self.class_behind(ty).is_some_and(|class| self.checked.known.family(class).any(|c| self.asks_about_others(c)))
    }

    /// Whether the `__eq__` of a class has a test for something that isn't an object, or no test.
    pub(crate) fn asks_about_others(&self, class: u16) -> bool {
        self.answer_for_others(class).is_some()
    }

    /// Whether an object of a class can be equal to something that isn't an object, if its `__eq__`
    /// has a say in that. `None` leaves it to what the object stands for.
    pub(crate) fn answer_for_others(&self, class: u16) -> Option<bool> {
        let (known, checked) = (&self.checked.known, self.checked);
        let is_other = |ty: &Ty| !matches!(ty, Ty::Class(_));
        let has_plain = known.classes[class as usize].plain().is_some();
        let method = known.classes[class as usize].method(Sym::EQ)?;
        let can_be = {
            let takes_other = |&method: &u32| {
                let takes = checked.signatures[method as usize].params.get(1);
                takes.is_some_and(|&ty| known.alternatives(ty).iter().any(is_other))
            };
            // A class with a plain value can have one from the library, which only takes that.
            let versions = checked.equalities.get(&method).into_iter().flatten();
            let is_open = checked.unsure.contains(&method);
            is_open || [&method].into_iter().chain(versions).any(takes_other)
        };
        match has_plain {
            true if !self.is_written(method) => None,
            // Its own class is all that it is equal to.
            true if !can_be && !checked.declines.contains_key(&method) => Some(false),
            _ => can_be.then_some(true),
        }
    }

    /// The kinds of strangers that an `__eq__` can't answer for, with [`kind::ASKED`] if it gets `None`
    /// in place of any other.
    pub(crate) fn kinds_refused(&self, method: u32) -> u8 {
        let checked = self.checked;
        let class = self.tree.functions[method as usize].class;
        // Nobody knows that for what stands for a number, a text or a tuple.
        let has_plain = class.is_some_and(|class| checked.known.classes[class as usize].plain().is_some());
        let Some(stranger) = checked.strangers.get(&method).filter(|_| !has_plain) else {
            return if checked.unsure.contains(&method) { kind::ALL } else { 0 };
        };
        match (stranger.is_refused, stranger.is_like_none && self.takes_none(method)) {
            (true, _) => stranger.open,
            (false, true) => stranger.open | kind::ASKED,
            (false, false) => kind::ALL,
        }
    }

    pub(crate) fn takes_none(&self, method: u32) -> bool {
        let takes = self.checked.signatures[method as usize].params.get(1);
        takes.is_some_and(|&ty| self.checked.known.fits(Ty::None, ty))
    }

    /// What the hook `Others` of a class answers. Without one, its `__eq__` gets `None` in place of
    /// everything.
    pub(crate) fn kinds_for_runtime(&self, class: u16) -> Option<u8> {
        let checked = self.checked;
        let code = &checked.known.classes[class as usize];
        let method = code.method(Sym::EQ)?;
        let kinds = match (code.plain().is_some(), self.answer_for_others(class)) {
            (true, None) => return None,
            (true, Some(true)) => kind::ALL,
            (true, Some(false)) => 0,
            (false, _) => self.kinds_refused(method),
        };
        // Nobody else would say more after a no.
        let is_alone = checked.unsure.is_empty() && checked.equalities.is_empty();
        let is_final = !self.leaves_strangers(method) && !is_alone;
        (kinds != kind::ASKED || is_final).then_some(if is_final { kinds | kind::FINAL } else { kinds })
    }

    /// The class of all objects of a type, or one above it.
    pub(crate) fn class_behind(&self, ty: Type) -> Option<u16> {
        let (Type::Ref(shape) | Type::Value(shape)) = ty else { return None };
        self.class_with(shape)
    }

    /// What something of this type is for an `__eq__` that has no version for it.
    pub(crate) fn kind_of(&self, ty: Type) -> u8 {
        let own = match ty {
            Type::Bool => kind::BOOL,
            Type::Int => kind::INT,
            Type::Float => kind::FLOAT,
            Type::Text => kind::TEXT,
            _ if self.class_behind(ty).is_some() => kind::OBJECT,
            _ => kind::GROUP,
        };
        self.plain_types(ty).into_iter().fold(own, |kinds, ty| kinds | self.kind_of(ty))
    }

    /// Whether a no of an `__eq__` leaves the question to the other side: it can return
    /// `NotImplemented`, or it is one of the library, where Python's do that.
    pub(crate) fn leaves_strangers(&self, method: u32) -> bool {
        let file = self.tree.functions[method as usize].file as usize;
        self.checked.declines.contains_key(&method) || typhon_base::Source::is_library(file)
    }

    /// Whether a comparison can ask a method that leaves the other object to that one's own class.
    pub(crate) fn meets_foreign(&self, name: Sym, sides: [Ty; 2]) -> bool {
        let known = &self.checked.known;
        let [Some(a), Some(b)] = sides.map(|ty| known.class_number(ty)) else { return false };
        let can_leave = |(own, other): (u16, u16)| {
            let mut methods = known.family(own).filter_map(|class| known.classes[class as usize].method(name));
            methods.any(|method| {
                let Some(class) = self.tree.functions[method as usize].class.map(|class| class as u16) else {
                    return false;
                };
                let is_related = |other: u16| known.is_below(other, class) || known.is_below(class, other);
                !self.checked.declines.contains_key(&method)
                    && self.leaves_strangers(method)
                    && !known.family(other).all(is_related)
            })
        };
        [(a, b), (b, a)].into_iter().any(can_leave)
    }

    /// The versions of the `__eq__` of a class for objects that have nothing to do with it, and the
    /// class that each one takes.
    pub(crate) fn foreign_versions(&self, class: u16) -> Vec<(u32, u16)> {
        let (known, checked) = (&self.checked.known, self.checked);
        let Some(method) = known.classes[class as usize].method(Sym::EQ) else { return vec![] };
        let is_foreign = |&other: &u16| known.root(other) != known.root(class) && self.made(other).next().is_some();
        let classes = |&version: &u32| {
            let takes = checked.signatures[version as usize].params.get(1).copied().unwrap_or(Ty::Unknown);
            let all = known.choices(known.sure(takes)).into_iter().filter_map(|ty| known.class_number(ty));
            all.filter(is_foreign).map(|class| (version, class)).collect::<Vec<_>>()
        };
        let others = checked.equalities.get(&method).into_iter().flatten();
        [&method].into_iter().chain(others).flat_map(classes).collect()
    }

    /// The classes of two objects that have nothing to do with each other, if one of them can still
    /// say that they are equal.
    pub(crate) fn related_strangers(&self, types: [Type; 2]) -> Option<[u16; 2]> {
        let known = &self.checked.known;
        let [a, b] = [self.class_behind(types[0])?, self.class_behind(types[1])?];
        if known.root(a) == known.root(b) {
            return None;
        }
        let knows = |own: u16, other: u16| {
            let is_other = |version: (u32, u16)| known.root(version.1) == known.root(other);
            known.family(own).any(|class| self.foreign_versions(class).into_iter().any(is_other))
        };
        let has_say = types.iter().any(|&ty| self.has_own_equals(ty)) && !self.has_plain(a) && !self.has_plain(b);
        (has_say || knows(a, b) || knows(b, a)).then_some([a, b])
    }

    /// Whether an object of a class can stand for a number, a text or something else.
    pub(crate) fn has_plain(&self, class: u16) -> bool {
        let known = &self.checked.known;
        known.family(class).any(|class| known.classes[class as usize].plain().is_some())
    }

    /// Whether all objects of a type stand for a number, a text or something else.
    pub(crate) fn is_always_plain(&self, ty: Type) -> bool {
        let known = &self.checked.known;
        let is_plain = |class: u16| known.classes[class as usize].plain().is_some();
        self.class_behind(ty).is_some_and(|class| known.family(class).all(is_plain))
    }

    /// The classes below the one of a type whose `__eq__` tells an object from what it stands for.
    pub(crate) fn telling_objects(&self, ty: Type) -> Option<(u16, Vec<u16>)> {
        let known = &self.checked.known;
        let is_exact = |class: &u16| {
            let method = known.classes[*class as usize].method(Sym::EQ);
            method.and_then(|method| self.checked.strangers.get(&method)).is_some_and(|stranger| stranger.is_exact)
        };
        let class = self.class_behind(ty)?;
        let all: Vec<u16> = known.family(class).filter(is_exact).collect();
        (!all.is_empty()).then_some((class, all))
    }
}

//! `object` and `Any`: places that take whatever comes.
//!
//! In a program that is all there, only some types ever get to such a place. So both are unions
//! like any other, and the checker finds out what is in them: each look adds what the one
//! before it saw. They have a name, because they can be inside of themselves: a `list[Any]` is
//! something that an `Any` can be.
//!
//! What can be done with an `object` is what every object can do. Somebody who wants more has to
//! find out first what it is. An `Any` can also be used as if it had the right type. Python
//! believes that, and here it is tested while the program runs.

use crate::dynamic::Cast;
use crate::types::Recursive;
use crate::walk::Checker;
use crate::{Kind, Ty, Types, lessons};
use typhon_base::Diagnostic;
use typhon_syntax::{Builtin, Expr, ExprId, Sym};

impl Types {
    /// Whether a type is `object` or `Any`, and which.
    #[inline]
    pub(crate) fn anything(&self, ty: Ty) -> Option<Sym> {
        if self.recursive.is_empty() {
            return None;
        }
        let ty = self.sure(ty);
        let is_it = |known: &&Recursive| known.is_anything() && self.sure(known.ty) == ty;
        self.recursive.iter().find(is_it).map(|known| known.sym)
    }
}

impl Recursive {
    pub(crate) fn is_anything(&self) -> bool {
        matches!(self.sym, Sym::ANY | Sym::OBJECT)
    }
}

impl Checker<'_, '_> {
    /// The type for `object` or `Any`, with everything in it that is known up to now.
    pub(crate) fn whatever(&mut self, name: Sym) -> Ty {
        let known = &mut self.out.known;
        let place = known.recursive.iter().position(|known| known.sym == name).unwrap_or_else(|| {
            known.unions.push(vec![]);
            let union = Ty::Union(known.unions.len() as u16 - 1);
            let text = if name == Sym::ANY { "Any" } else { "object" };
            let ty = known.maybe(union);
            known.recursive.push(Recursive { sym: name, ty, text: text.into(), is_read: false });
            known.recursive.len() - 1
        });
        let ty = known.recursive[place].ty;
        if std::mem::replace(&mut known.recursive[place].is_read, true) {
            return ty;
        }
        let mut all = self.lessons.anything.get(&name).cloned().unwrap_or_default();
        if all.is_empty() {
            all.push(Ty::Int);
        }
        self.learn_parts(name, ty, &all);
        let all = self.union_of(&all);
        let known = &mut self.out.known;
        if let (Ty::Union(union), true) = (known.sure(ty), all != Ty::Unknown) {
            known.unions[union as usize] = known.choices(known.sure(all));
        }
        ty
    }

    /// If a place for anything can have a `tuple[Any, ...]`, any other tuple is one as well as soon
    /// as each of its parts can be there.
    fn learn_parts(&mut self, name: Sym, whole: Ty, all: &[Ty]) {
        let known = &self.out.known;
        let row = |ty: Ty| known.item(ty).filter(|_| known.kind(ty) == Some(Kind::Tuple));
        if !all.iter().any(|&ty| row(ty) == Some(whole)) {
            return;
        }
        let rows = all.iter().filter_map(|&ty| row(ty)).filter(|&item| item != whole);
        let parts = all.iter().flat_map(|&ty| known.parts(ty).unwrap_or_default()).copied().chain(rows);
        let parts: Vec<Ty> =
            parts.filter(|&ty| known.shows_class(ty).is_none()).flat_map(|ty| known.alternatives(ty)).collect();
        parts.into_iter().for_each(|ty| self.learn_anything(name, ty));
    }

    /// Notes that such a place can have a value of some type.
    pub(crate) fn learn_anything(&mut self, name: Sym, ty: Ty) {
        if matches!(ty, Ty::None | Ty::Unknown) || lessons::becomes_function(ty) {
            return;
        }
        // Each look makes a larger type if an `Any` gets a tuple with values that are an `Any`
        // themselves. While types are being found, nothing would ever stop that.
        if self.clues.is_some() && self.out.known.seems_endless(ty) {
            return;
        }
        let all = self.lessons.anything.entry(name).or_default();
        if !all.contains(&ty) {
            all.push(ty);
            self.lessons.is_new = true;
            let holds_itself = matches!(ty, Ty::Tuple(_)) && self.out.known.reaches_any(ty, &[name]);
            if holds_itself || name == Sym::ANY && self.plain_type(ty) != ty {
                // So an `Any` is always more than the numbers, texts and tuples in it.
                let whole = self.whatever(name);
                let list = self.out.known.list_of(whole);
                self.learn_anything(name, list);
            }
        }
    }

    /// The same for what a method returns if the one that it stands for gives an `object`.
    pub(crate) fn learn_returned(&mut self, old: u32, new: u32) {
        let returns = |function: u32| self.out.signatures.get(function as usize).and_then(|s| s.returns);
        if let (Some(wanted), Some(found)) = (returns(old), returns(new))
            && let Some(name) = self.out.known.anything(wanted)
            && !self.out.known.fits(found, wanted)
        {
            self.learn_anything(name, found);
        }
    }

    /// The same for the classes that `isinstance` asks for. Without that, code for a type that
    /// never gets there would have nothing to work with.
    pub(crate) fn learn_tested(&mut self, ty: Ty, classes: ExprId) {
        let Some(name) = self.out.known.anything(ty) else { return };
        let whole = self.whatever(name);
        for class in self.named_classes(classes) {
            let class = match class {
                Ty::Type(class) => self.usual_for_test(class).unwrap_or(Ty::Type(class)),
                class => class,
            };
            let is_counted = matches!(class, Ty::Type(class) if self.counted_as(class).is_some());
            if is_counted || self.out.known.is_for_dictionaries(class) {
                continue;
            }
            let known = &mut self.out.known;
            let ty = match class {
                Ty::Type(class) if self.tree.classes[class as usize].generic.is_none() => Ty::Class(class),
                Ty::BuiltIn(Builtin::Int) => Ty::Int,
                Ty::BuiltIn(Builtin::Float) => Ty::Float,
                Ty::BuiltIn(Builtin::Bool) => Ty::Bool,
                Ty::BuiltIn(Builtin::Str) => Ty::Str,
                Ty::BuiltIn(Builtin::Bytes) => known.bytes(),
                Ty::BuiltIn(Builtin::ByteArray) => known.sequence_of(Ty::Int, Kind::ByteArray),
                Ty::BuiltIn(Builtin::List) => known.list_of(whole),
                Ty::BuiltIn(Builtin::Tuple) => known.row_of(whole),
                Ty::BuiltIn(Builtin::Dict) => known.dict_of(Ty::Str, whole),
                _ => continue,
            };
            self.lessons.is_early |= name == Sym::ANY && !self.out.known.fits(ty, whole);
            self.learn_anything(name, ty);
        }
    }

    /// Puts a value in a place for `object` or `Any`. A list that is written out there is a
    /// `list[Any]`, so that anything can be added to it later, and the same goes for others.
    pub(crate) fn adopt_as_anything(&mut self, id: ExprId, wanted: Ty, name: Sym) -> Option<(ExprId, Ty)> {
        if let Expr::IfElse { then, other, .. } = self.tree[id]
            && self.only_side(id).is_none()
        {
            let odd = self.adopt(then, wanted).or_else(|| self.adopt(other, wanted));
            if odd.is_none() {
                self.out.types[id.index()] = wanted;
            }
            return odd;
        }
        // Different types are fine here, for this value and for both sides of an `or`.
        let sides = match self.tree[id] {
            Expr::And(items) | Expr::Or(items) => &self.tree.items[items.range()],
            _ => &[],
        };
        self.mixes.retain(|mix| mix.0 != id && !sides.contains(&mix.0));
        self.hold(id);
        let found = self.out.types[id.index()];
        if found == Ty::Unknown || self.out.known.anything(found) == Some(name) {
            return None;
        }
        if found == Ty::None {
            self.out.types[id.index()] = wanted;
            return None;
        }
        let known = &mut self.out.known;
        let whole = known.maybe(wanted);
        let kind = if known.is_tuple(found) { Some(Kind::Tuple) } else { known.kind(found) };
        let is_empty = matches!(self.tree[id], Expr::Dict(items) if items.len == 0) || matches!(found, Ty::Empty(_));
        if let Some(kind) = kind.filter(|_| self.is_display(id) || is_empty) {
            let known = &mut self.out.known;
            let own = match (kind, known.entry(found)) {
                (Kind::List | Kind::Tuple, _) => known.sequence_of(whole, kind),
                (Kind::Dict, _) if is_empty => known.dict_of(Ty::Str, whole),
                (_, Some((key, _))) => {
                    let key = known.settled(key);
                    known.dict_of(key, whole)
                }
                _ => known.settled(found),
            };
            self.learn_anything(name, own);
            return if own == found { None } else { self.adopt(id, own).map(|_| (id, wanted)) };
        }
        if name == Sym::ANY {
            self.adopt_unclear_lambda(id, whole);
        }
        let found = self.settle(id);
        if self.out.known.shows_class(found).is_some() {
            let what = format!("{} in an `{}` is", self.a(found), self.out.known.name(wanted));
            let problem = Diagnostic::unsupported(&what, self.tree.span(id));
            self.report(problem.help("a new one works, whose items get to it one by one"));
            return None;
        }
        for ty in self.out.known.alternatives(found) {
            self.learn_anything(name, ty);
        }
        None
    }

    /// Notes which functions in an `Any` can get to a place for functions of a certain type.
    pub(crate) fn note_functions(&mut self, found: Ty, wanted: Ty) {
        let wanted = self.out.known.alternatives(wanted).into_iter();
        self.taken_out.extend(wanted.filter(|ty| matches!(ty, Ty::Function(_))).map(|wanted| (found, wanted)));
    }

    /// Looks at these once the types of all functions are known.
    pub(crate) fn find_taken_out(&mut self) {
        let known = &self.out.known;
        for (found, wanted) in std::mem::take(&mut self.taken_out) {
            // Asking whether a function fits is what remembers it.
            known.alternatives(found).into_iter().for_each(|ty| _ = known.fits(ty, wanted));
        }
    }

    /// Takes an `Any` for something with a certain type, which is tested when the code runs.
    pub(crate) fn adopt_any(&mut self, id: ExprId, wanted: Ty) {
        if wanted == Ty::Unknown {
            return;
        }
        for ty in self.out.known.alternatives(wanted) {
            match (ty, self.out.known.held) {
                (Ty::ClassOf(_), Some(held)) => self.learn_anything(Sym::ANY, Ty::Class(held.class)),
                (Ty::ClassOf(_), None) => return self.lacks_held(id),
                _ => self.learn_anything(Sym::ANY, ty),
            }
        }
        let found = self.out.types[id.index()];
        self.note_functions(found, wanted);
        for class in self.out.stand_ins(found, wanted) {
            if self.own_instead(class).is_none() {
                self.note_use(id, self.out.known.plain_method(class));
                self.out.taken_plain.insert(class);
                self.handed.push(class);
            }
        }
        self.out.casts.insert(id, Cast { found, other: None });
        self.out.types[id.index()] = wanted;
    }
}

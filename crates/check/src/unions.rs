//! `Circle | Square` and `int | str`: values that can have one of several types.
//!
//! For several classes there is one more, which nobody wrote. It is a base of all of them, so
//! an object stays an address, and whatever works for the objects of a base works for a union
//! too. Everything else says itself which of its types it has.

use crate::dynamic::Need;
use crate::protocols::wants_hash;
use crate::types::{Field, Recursive};
use crate::walk::Checker;
use crate::{Class, Kind, Member, Ty, Types};
use std::collections::HashMap;
use typhon_base::{Diagnostic, Span, listed};
use typhon_syntax::{Arg, BinaryOp, Builtin, ClassKind, Expr, ExprId, Fit, MethodKind, Name, Protocol, Sym, Tree};

/// The classes that stand for several others.
#[derive(Clone, Default)]
pub(crate) struct Unions {
    all: Vec<(u16, Vec<u16>)>,
    /// What the next look at the program needs.
    wanted: Vec<Vec<u16>>,
}

impl Unions {
    /// The first class of those that a class stands for.
    pub fn first_of(&self, class: u16) -> Option<u16> {
        self.all.iter().find(|union| union.0 == class).map(|union| union.1[0])
    }

    pub fn is_new(&self) -> bool {
        !self.wanted.is_empty()
    }

    pub fn apply(&mut self, tree: &mut Tree) {
        for classes in std::mem::take(&mut self.wanted) {
            self.all.push((tree.stand_for(&classes), classes));
        }
    }

    /// The one for these classes, which are in the order of their numbers.
    pub fn find(&mut self, classes: &[u16]) -> Option<u16> {
        let known = self.all.iter().find(|union| union.1 == classes).map(|union| union.0);
        if known.is_none() && !self.wanted.iter().any(|wanted| wanted == classes) {
            self.wanted.push(classes.to_vec());
        }
        known
    }

    /// Takes over what others want. Returns whether there is something.
    pub fn order(&mut self, others: &mut Unions) -> bool {
        let is_known = |classes: &Vec<u16>| self.all.iter().any(|union| union.1 == *classes);
        others.wanted.retain(|classes| !is_known(classes) && !self.wanted.contains(classes));
        let is_new = others.is_new();
        self.wanted.append(&mut others.wanted);
        is_new
    }
}

impl Types {
    /// What a value of a type can be, without `None`. For most types, that is only the type.
    pub fn choices(&self, ty: Ty) -> Vec<Ty> {
        match ty {
            Ty::Union(number) => self.unions[number as usize].clone(),
            ty => vec![ty],
        }
    }

    /// The same, with each class of a union on its own.
    pub fn alternatives(&self, ty: Ty) -> Vec<Ty> {
        let mut all = vec![];
        for ty in self.choices(self.sure(ty)) {
            match ty {
                Ty::Class(class) if self.classes[class as usize].kind == ClassKind::Union => {
                    all.extend(self.classes[class as usize].of.iter().map(|&class| Ty::Class(class)));
                }
                ty => all.push(ty),
            }
        }
        all
    }

    /// Whether a value can have both types, if one of them is a union.
    pub fn can_overlap(&self, a: Ty, b: Ty) -> bool {
        let (all, others) = (self.alternatives(a), self.alternatives(b));
        let is_shared = |&a: &Ty| others.iter().any(|&b| self.fits(a, b) || self.fits(b, a));
        let is_maybe = |ty: Ty| matches!(ty, Ty::Maybe(_));
        [a, b].iter().any(|&ty| self.is_union(self.sure(ty)))
            && (is_maybe(a) && is_maybe(b) || all.iter().any(is_shared))
    }

    pub(crate) fn is_complex(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Class(class) if self.complex == Some(class))
    }

    pub(crate) fn is_view(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Class(class) if self.view == Some(class))
    }

    /// Whether a type is a union of any kind.
    pub(crate) fn is_union(&self, ty: Ty) -> bool {
        match ty {
            Ty::Union(_) => true,
            Ty::Class(class) => self.classes[class as usize].kind == ClassKind::Union,
            _ => false,
        }
    }

    /// Whether something is a list, a tuple, a dictionary or a set.
    pub(crate) fn is_container(&self, ty: Ty) -> bool {
        self.kind(ty).is_some() || self.parts(ty).is_some()
    }

    /// What a loop over a value of a union gives.
    pub fn item_in(&self, ty: Ty) -> Option<Ty> {
        if let Ty::Union(number) = self.sure(ty) { self.items_in.get(&number).copied() } else { None }
    }

    /// Whether `value[...]` works.
    pub(crate) fn has_items(&self, ty: Ty) -> bool {
        ty == Ty::Str || self.is_container(ty) && self.kind(ty) != Some(Kind::Set)
    }

    /// The types of a number, or of a union that has nothing but numbers.
    pub(crate) fn numbers_in(&self, ty: Ty) -> Option<Vec<Ty>> {
        let all = self.choices(ty);
        all.iter().all(|ty| ty.is_number()).then_some(all)
    }

    /// The number of an attribute of a union in one of its classes, or in one below that.
    pub fn field_in(&self, union: u16, index: u32, class: u16) -> u32 {
        self.known_field_in(union, index, class).expect("all of them have it")
    }

    /// The same if it isn't certain yet that all of them have it.
    pub(crate) fn known_field_in(&self, union: u16, index: u32, class: u16) -> Option<u32> {
        let name = self.classes[union as usize].fields[index as usize].name.sym;
        let place = self.classes[class as usize].fields.iter().position(|field| field.name.sym == name);
        place.map(|place| place as u32)
    }

    /// The same for all of them, with one class for each place in a line of bases.
    pub fn places_of(&self, class: u16, index: u32) -> Vec<(u16, u32)> {
        let is_whole = |c: &u16| {
            let c = &self.classes[*c as usize];
            c.kind != ClassKind::Union && c.protocol == Protocol::No
        };
        let all: Vec<u16> = self.family(class).filter(is_whole).collect();
        // A class has them where its base has them, if that is one of these too.
        let is_first = |&&c: &&u16| self.classes[c as usize].base.is_none_or(|base| !all.contains(&base));
        all.iter().filter(is_first).map(|&c| (c, self.field_in(class, index, c))).collect()
    }

    /// What `isinstance` asks for with a class. For a protocol, that includes all types with the same names.
    pub fn with_built_in(&self, wanted: Ty) -> Vec<Ty> {
        let mut all = vec![wanted];
        if self.is_for_dictionaries(wanted) {
            all.extend(self.dictionaries());
        }
        if let Ty::Type(class) = wanted {
            all.extend(self.classes[class as usize].built_in.iter().map(|&builtin| Ty::BuiltIn(builtin)));
        }
        all
    }

    /// The type that a value has as a part of a union, if it can be one.
    pub(crate) fn choice(&self, union: Ty, found: Ty) -> Option<Ty> {
        let all = self.choices(union);
        let is_class = |ty: Ty| matches!(ty, Ty::Class(_)) && !self.is_function(ty);
        if all.contains(&found) || is_class(found) && self.fits(found, union) {
            return Some(found);
        }
        let mut same = all.iter().filter(|&&ty| self.kind(ty).is_some() && self.kind(ty) == self.kind(found));
        match (all.iter().find(|&&ty| self.fits(found, ty)), same.next(), same.next()) {
            (Some(&ty), ..) | (None, Some(&ty), None) => Some(ty),
            // An empty list can be any of them.
            (None, Some(&ty), _) if matches!(found, Ty::Empty(_)) => Some(ty),
            _ => all.into_iter().find(|&ty| self.could_be(found, ty)),
        }
    }

    /// Whether something that is written out could have this type, if every part of it takes
    /// the one that its place has.
    fn could_be(&self, found: Ty, wanted: Ty) -> bool {
        if self.fits(found, wanted) {
            return true;
        }
        if self.is_recursive(found) {
            return false;
        }
        let all = |parts: &[Ty], wanted: Ty| parts.iter().all(|&part| self.could_be(part, wanted));
        match (found, wanted) {
            (Ty::Maybe(_), Ty::Maybe(_)) => self.could_be(self.sure(found), self.sure(wanted)),
            (_, Ty::Maybe(_)) => self.could_be(found, self.sure(wanted)),
            (Ty::Union(_), _) => all(&self.choices(found), wanted),
            (_, Ty::Union(_)) => self.choices(wanted).iter().any(|&ty| self.could_be(found, ty)),
            (Ty::Dict(_), Ty::Dict(_)) => {
                let (found, wanted) = (self.entry(found), self.entry(wanted));
                found.zip(wanted).is_some_and(|(a, b)| self.could_be(a.0, b.0) && self.could_be(a.1, b.1))
            }
            (Ty::Tuple(_), Ty::Tuple(_)) => {
                let (found, wanted) = (self.parts(found).unwrap_or_default(), self.parts(wanted).unwrap_or_default());
                found.len() == wanted.len() && found.iter().zip(wanted).all(|(&a, &b)| self.could_be(a, b))
            }
            (Ty::Tuple(_), Ty::List(_)) if self.kind(wanted) == Some(Kind::Tuple) => {
                self.item(wanted).is_some_and(|item| all(self.parts(found).unwrap_or_default(), item))
            }
            (Ty::Empty(kind), _) => self.kind(wanted) == Some(kind),
            _ if self.kind(found).is_some() && self.kind(found) == self.kind(wanted) => {
                self.item(found).zip(self.item(wanted)).is_some_and(|(found, wanted)| self.could_be(found, wanted))
            }
            _ => false,
        }
    }

    /// Whether a type says more about a value than another one, which it has too.
    pub(crate) fn is_narrower(&self, new: Ty, old: Ty) -> bool {
        match (new, old) {
            (Ty::Class(new), Ty::Class(old)) => self.says_more(new, old),
            // The library asked for something that this can't be, so nobody gets there.
            (Ty::Class(new), Ty::Union(_)) if self.classes[new as usize].is_for_dictionaries => true,
            (_, Ty::Union(_)) => new != old && self.fits(new, old),
            _ => false,
        }
    }

    /// What is left of a type after a test for some classes: those that pass it, or those that don't.
    pub(crate) fn split(&self, ty: Ty, wanted: &[Ty], holds: bool) -> Vec<Ty> {
        let mut left = vec![];
        // Nobody makes objects of the library's class for a built-in type, only of those below.
        let is_only_base = |class: u16| self.classes[class as usize].is_only_base;
        let mut all = self.alternatives(ty);
        while let Some(at) = all.iter().position(|ty| matches!(*ty, Ty::Class(class) if is_only_base(class))) {
            let Ty::Class(base) = all.remove(at) else { break };
            let below = self.family(base).filter(|&class| self.classes[class as usize].base == Some(base));
            let below: Vec<Ty> = below.map(Ty::Class).filter(|ty| !all.contains(ty)).collect();
            all.extend(below);
        }
        for ty in all {
            let passes = |&wanted: &Ty| match (ty, wanted) {
                // A class can fit a protocol although one below it doesn't.
                (Ty::Class(is), Ty::Type(wanted)) if !holds && self.is_protocol(Ty::Class(wanted)) => {
                    self.family(is).all(|class| self.is_below(class, wanted))
                }
                (Ty::Class(is), Ty::Type(wanted)) => self.is_below(is, wanted),
                (_, Ty::BuiltIn(builtin)) => self.is_built_in(ty, builtin),
                _ => ty == wanted,
            };
            if wanted.iter().any(passes) {
                left.extend(holds.then_some(ty));
                continue;
            }
            if !holds {
                left.push(ty);
                continue;
            }
            for &wanted in wanted {
                match (ty, wanted) {
                    (Ty::Class(is), Ty::Type(wanted)) if self.is_below(wanted, is) => left.push(Ty::Class(wanted)),
                    (Ty::Class(is), Ty::Type(wanted)) => {
                        let both = self.below_both(wanted, is);
                        // It has what both of them have.
                        left.extend(both.into_iter().map(Ty::Class));
                    }
                    // Some of the classes below can be a tuple, for example.
                    (Ty::Class(is), Ty::BuiltIn(builtin)) => {
                        let like = |&class: &u16| self.is_built_in(Ty::Class(class), builtin);
                        let below = self.family(is).filter(like).filter(|&class| !is_only_base(class));
                        let is_first = |&class: &u16| {
                            let base = self.classes[class as usize].base;
                            base.is_none_or(|base| !like(&base) || is_only_base(base))
                        };
                        left.extend(below.filter(is_first).map(Ty::Class));
                    }
                    _ => {}
                }
            }
        }
        left
    }
}

impl Checker<'_, '_> {
    /// The type of what can have any of these.
    pub(crate) fn union_of(&mut self, types: &[Ty]) -> Ty {
        let known = &self.out.known;
        if types.contains(&Ty::Unknown) {
            return Ty::Unknown;
        }
        if let Some(&whole) = types.iter().find(|&&ty| known.anything(ty).is_some()) {
            // The others are among what it can be.
            let name = known.anything(whole).expect("it was just found");
            let others: Vec<Ty> =
                types.iter().filter(|&&ty| ty != whole).flat_map(|&ty| known.alternatives(ty)).collect();
            others.into_iter().for_each(|ty| self.learn_anything(name, ty));
            return self.out.known.maybe(whole);
        }
        let can_be_none = types.iter().any(|&ty| matches!(ty, Ty::None | Ty::Maybe(_)));
        let all = types.iter().filter(|&&ty| ty != Ty::None).flat_map(|&ty| known.alternatives(ty));
        let (mut classes, mut others, mut place) = (vec![], vec![], None);
        // The members of an enum are numbers, unless it has a base. The tree knows best what stands
        // for a function: an `Any` can be needed before the types of functions are.
        let is_object = |class: u16| {
            let of = &self.tree.classes[class as usize];
            of.kind != ClassKind::Function && (of.members == 0 || known.classes[class as usize].base.is_some())
        };
        for ty in all {
            match ty {
                Ty::Class(class) if is_object(class) => {
                    place = place.or(Some(others.len()));
                    classes.push(class);
                }
                ty if others.contains(&ty) => {}
                ty => others.push(ty),
            }
        }
        classes.sort_unstable();
        classes.dedup();
        let is_part = |&class: &u16| classes.iter().any(|&other| other != class && known.is_below(class, other));
        let classes: Vec<u16> = classes.iter().copied().filter(|class| !is_part(class)).collect();
        // A tuple can be a tuple of any length too. Of two types that fit each other, one stays.
        let mut all = others;
        for at in (0..all.len()).rev() {
            let ty = all[at];
            if all.iter().any(|&other| other != ty && known.fits(ty, other)) {
                all.remove(at);
            }
        }
        if let Some(place) = place {
            let class = match classes[..] {
                [class] => class,
                _ => match self.lessons.unions.find(&classes) {
                    Some(class) => class,
                    None => return Ty::Unknown,
                },
            };
            all.insert(place.min(all.len()), Ty::Class(class));
        }
        let ty = match all[..] {
            [] => return if can_be_none { Ty::None } else { Ty::Unknown },
            [ty] => ty,
            _ => self.out.known.union(all),
        };
        if can_be_none { self.out.known.maybe(ty) } else { ty }
    }

    /// What a loop over a value gives that can be any of several lists, texts or the like.
    pub(crate) fn items_of_each(&mut self, ty: Ty) -> Option<Ty> {
        let Ty::Union(number) = ty else { return None };
        let known = &self.out.known;
        let item = |&ty: &Ty| if ty == Ty::Str { Some(ty) } else { known.item(ty) };
        let all: Vec<Ty> = known.choices(ty).iter().map(item).collect::<Option<_>>()?;
        let item = self.union_of(&all);
        self.out.known.items_in.insert(number, item);
        Some(item)
    }

    /// The type of `value[index]` for such a value.
    pub(crate) fn item_of_each(&mut self, ty: Ty, index: ExprId) -> Option<Ty> {
        let (Ty::Union(_), at) = (ty, self.out.types[index.index()]) else { return None };
        let known = &self.out.known;
        let all = known.choices(ty);
        if self.out.is_slice(self.tree, index) {
            let has_places = |&ty: &Ty| ty == Ty::Str || known.kind(ty).is_some_and(Kind::is_sequence);
            return all.iter().all(has_places).then_some(ty);
        }
        let item = |&ty: &Ty| match known.entry(ty) {
            Some((key, _)) if !known.fits(at, key) && !known.is_any(at) => None,
            Some(_) => known.item_with(ty, self.key_text(index)),
            None if !matches!(at, Ty::Int | Ty::Bool) => None,
            None if ty == Ty::Str => Some(ty),
            None if let Some(parts) = known.parts(ty) => {
                let place = self.tree.literal_int(index)?;
                parts.get(usize::try_from(if place < 0 { place + parts.len() as i64 } else { place }).ok()?).copied()
            }
            None => known.item(ty).filter(|_| known.kind(ty).is_some_and(Kind::is_sequence)),
        };
        let items: Vec<Ty> = all.iter().map(item).collect::<Option<_>>()?;
        if self.all_have(ty, index) {
            self.out.sure_keys.insert(index);
        }
        let all = items;
        self.need(index, Need::Key);
        Some(self.union_of(&all))
    }

    /// Whether `value in whole` can be true for a value like that on its right side.
    pub(crate) fn can_be_in_each(&self, value: Ty, whole: Ty) -> bool {
        let known = &self.out.known;
        let all = known.choices(whole);
        let can_be = |ty: Ty| known.item(ty).is_some_and(|item| self.can_be_equal(value, item));
        matches!(whole, Ty::Union(_))
            && all.iter().all(|&ty| if ty == Ty::Str { value == ty } else { known.item(ty).is_some() })
            && all.iter().any(|&ty| ty == Ty::Str || can_be(ty))
    }

    /// What `type Json = str | list[Json]` stands for. The union is there before its types are,
    /// because these need it.
    pub(crate) fn recursive(&mut self, name: Name, value: ExprId) -> Ty {
        let known = &mut self.out.known;
        let place = known.recursive.iter().position(|known| known.sym == name.sym);
        if let Some(place) = place.filter(|&place| known.recursive[place].is_read) {
            return known.recursive[place].ty;
        }
        let Some(can_be_none) = self.tree.is_none_one_of(value, &mut vec![name.sym]) else {
            let text = self.tree.name(name);
            let title = format!("`{text}` is one of the types that it stands for itself");
            let problem = Diagnostic::new("E0201", title, self.tree.span(value), "");
            self.report(problem.help(format!("something has to be around it, such as `list[{text}]`")));
            return Ty::Unknown;
        };
        let place = place.unwrap_or_else(|| {
            known.unions.push(vec![]);
            let ty = Ty::Union(known.unions.len() as u16 - 1);
            let ty = if can_be_none { known.maybe(ty) } else { ty };
            known.recursive.push(Recursive {
                sym: name.sym,
                ty,
                text: self.tree.name(name).to_string(),
                is_read: true,
            });
            known.recursive.len() - 1
        });
        known.recursive[place].is_read = true;
        let ty = known.recursive[place].ty;
        let found = self.annotation(value, false);
        let known = &mut self.out.known;
        if let Ty::Union(union) = known.sure(ty) {
            known.unions[union as usize] = known.choices(known.sure(found));
        }
        ty
    }

    /// Makes every class that stands for others a base of them.
    pub(crate) fn name_unions(&mut self) {
        let known = &mut self.out.known;
        for class in 0..known.classes.len() {
            known.classes[class].root = known.first_base(class as u16);
        }
        let several = known.classes.iter().enumerate().filter(|(_, class)| !class.also.is_empty());
        let several = several.map(|(number, class)| (number as u16, class.also.clone()));
        let several: Vec<(u16, Vec<u16>)> = several.collect();
        for (protocol, of) in &self.lessons.protocols.all {
            known.stand_for(*protocol, of, wants_hash(self.tree, *protocol));
        }
        for (protocol, all) in &self.lessons.protocols.built_in {
            known.classes[*protocol as usize].built_in.clone_from(all);
        }
        let all = &self.lessons.unions.all;
        for (class, of) in all {
            let mut below: Vec<u16> = of.iter().flat_map(|&class| known.family(class)).collect();
            below.sort_unstable();
            below.dedup();
            let names: Vec<&str> = of.iter().map(|&class| known.classes[class as usize].text.as_str()).collect();
            let text = names.join(" | ");
            let new = &mut known.classes[*class as usize];
            (new.kind, new.of, new.below, new.text) = (ClassKind::Union, of.clone(), below, text);
        }
        // Some have a base in common, or stand for a part of another one.
        let mut bases: Vec<Vec<u16>> = (0..known.classes.len() as u16).map(|class| vec![class]).collect();
        for (number, class) in known.classes.iter().enumerate() {
            class.below.iter().for_each(|&below| bases[below as usize].push(number as u16));
        }
        for (class, of) in all {
            let is_above = |other: &u16| other != class && of.iter().all(|&part| bases[part as usize].contains(other));
            let mut above: Vec<u16> = bases[of[0] as usize].iter().copied().filter(is_above).collect();
            above.sort_unstable();
            above.dedup();
            for &above in &above {
                known.classes[above as usize].below.push(*class);
            }
            for &part in of {
                known.classes[part as usize].also.push(*class);
            }
            known.classes[*class as usize].also = above;
        }
        // Whatever can be in the same place needs one base for all of it.
        let mut groups: Vec<Vec<u16>> = vec![];
        let protocols = self.lessons.protocols.all.iter().filter(|(_, of)| !of.is_empty());
        for (class, of) in all.iter().chain(protocols).chain(&several) {
            let itself = (known.classes[*class as usize].kind != ClassKind::Union).then_some(class);
            let mut group: Vec<u16> = of.iter().chain(itself).map(|&class| known.first_base(class)).collect();
            groups.retain(|other| {
                let is_apart = !other.iter().any(|class| group.contains(class));
                if !is_apart {
                    group.extend(other);
                }
                is_apart
            });
            group.sort_unstable();
            group.dedup();
            groups.push(group);
        }
        let mut roots: HashMap<u16, u16> = HashMap::new();
        for group in groups {
            let known = &self.out.known;
            let covers = |&&above: &&u16| group.iter().all(|&class| known.is_below(class, above));
            let root = match group.iter().find(covers) {
                Some(&root) => Some(root),
                None => self.lessons.unions.find(&group),
            };
            roots.extend(root.into_iter().flat_map(|root| group.iter().map(move |&class| (class, root))));
        }
        let known = &mut self.out.known;
        for class in 0..known.classes.len() {
            // A protocol stands for others too, but is a class of its own.
            let is_union = known.classes[class].kind == ClassKind::Union;
            let first = known.classes[class].of.first().filter(|_| is_union).copied().unwrap_or(class as u16);
            if let Some(&root) = roots.get(&known.first_base(first)) {
                known.classes[class].root = root;
            }
        }
    }

    /// Finds out what all classes of a union have in common.
    pub(crate) fn fill_unions(&mut self) {
        for (class, of) in self.lessons.unions.all.clone() {
            let known = &self.out.known;
            let parts: Vec<_> = of.iter().map(|&class| &known.classes[class as usize]).collect();
            let (first, others) = parts.split_first().expect("it stands for several");
            let in_common = |field: &&Field| {
                let same = |other: &Field| other.name.sym == field.name.sym && other.ty == field.ty;
                field.ty.is_some() && others.iter().all(|class| class.fields.iter().any(same))
            };
            // Each class says for itself whether its objects can lack one.
            let fields = first.fields.iter().filter(in_common).map(|field| Field { lack: None, ..field.clone() });
            let fields: Vec<Field> = fields.collect();
            let variable = |name: Sym, of: &[(Sym, u32)]| of.iter().find(|shared| shared.0 == name).map(|s| s.1);
            let of_all = |&&(name, _): &&(Sym, u32)| others.iter().all(|c| variable(name, &c.shared).is_some());
            let shared: Vec<(Sym, u32)> = first.shared.iter().filter(of_all).copied().collect();
            let mut methods: Vec<(Sym, u32)> = vec![];
            for &(name, method) in &first.methods {
                let all: Option<Vec<u32>> = others.iter().map(|class| class.method(name)).collect();
                let Some(mut all) = all else { continue };
                all.insert(0, method);
                // One of them has to be good enough for whoever knows only that.
                let stands = |&old: &u32| all.iter().all(|&new| new == old || self.cant_replace(old, new).is_none());
                let found = if self.clues.is_some() { Some(method) } else { all.iter().copied().find(stands) };
                methods.extend(found.map(|method| (name, method)));
            }
            // A property of one of them can be a plain attribute of another one.
            for &(name, method) in parts.iter().flat_map(|class| &class.methods) {
                let ty = self.out.signatures[method as usize].returns;
                let is_same = |class: &&Class| match class.member(name) {
                    Some(Member::Field(index)) => class.fields[index as usize].ty == ty,
                    Some(Member::Method(other)) => {
                        let kind = self.tree.functions[other as usize].kind;
                        kind == MethodKind::Property && self.out.signatures[other as usize].returns == ty
                    }
                    _ => false,
                };
                if self.tree.functions[method as usize].kind == MethodKind::Property
                    && methods.iter().all(|method| method.0 != name)
                    && parts.iter().all(is_same)
                {
                    methods.push((name, method));
                }
            }
            let is_shown = parts.iter().all(|class| class.shown.is_some());
            let known = &mut self.out.known.classes[class as usize];
            (known.fields, known.methods, known.shared) = (fields, methods, shared);
            known.shown = is_shown.then_some(0);
        }
    }

    /// The classes that the second argument of `isinstance` stands for.
    pub(crate) fn tested_classes(&self, classes: ExprId) -> Vec<Ty> {
        self.named_classes(classes).into_iter().flat_map(|class| self.out.known.with_built_in(class)).collect()
    }

    /// The classes that are written there.
    pub(crate) fn named_classes(&self, classes: ExprId) -> Vec<Ty> {
        let tree = self.tree;
        let all = match tree[classes] {
            Expr::Tuple(items) => &tree.items[items.range()],
            _ => &[classes],
        };
        let picked = |id: ExprId| match self.out.types[id.index()] {
            Ty::ClassOf(class) if id.index() < self.next => Some(Ty::Type(class)),
            _ => None,
        };
        let class = |&id: &ExprId| match tree[id] {
            Expr::Name(name) => match self.out.scope.get(name) {
                crate::Use::Class(class) => Some(Ty::Type(class)),
                crate::Use::Builtin(builtin) => Some(self.out.known.built_in(builtin)),
                _ => self.class_given(name).or_else(|| picked(id)),
            },
            _ => picked(id),
        };
        let others = self.out.asked_too.get(&classes).into_iter().flatten().copied();
        if let Expr::Fits { how: Fit::Mapping, .. } = tree[classes] {
            return [Ty::BuiltIn(Builtin::Dict)].into_iter().chain(others).collect();
        }
        all.iter().filter_map(class).chain(others).collect()
    }

    /// Whether all values of a type have an attribute or a method with this name.
    pub(crate) fn has_member(&self, ty: Ty, name: Sym) -> bool {
        match ty {
            _ if self.out.known.is_held(ty) => self.is_in_held(name, true),
            Ty::Class(class) => self.out.known.classes[class as usize].member(name).is_some(),
            _ => self.has_method(ty, self.tree.symbols.name(name)),
        }
    }

    /// Why an attribute can't be used without knowing which class of a union an object has.
    #[cold]
    pub(crate) fn not_in_all(&mut self, object: ExprId, name: Sym, ty: Ty) {
        if self.changes_held(object, name, ty) {
            return;
        }
        let known = &self.out.known;
        let text = self.tree.symbols.name(name);
        let all = known.alternatives(ty);
        let (with, without): (Vec<Ty>, Vec<Ty>) = all.iter().partition(|&&ty| self.has_member(ty, name));
        let name_all = |all: &[Ty], word: &str| {
            let names: Vec<String> = all.iter().map(|&ty| format!("`{}`", known.name(ty))).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            listed(&names, word)
        };
        let span = self.member_span(object, name);
        let value = self.source.snippet(self.tree.span(object));
        if let (Ty::Union(_), []) = (known.sure(ty), &without[..]) {
            let what = format!("`{text}` of a value that can be {} is", name_all(&all, "or"));
            let problem = Diagnostic::unsupported(&what, span);
            let problem = self.ask_first(problem, object, with[0]);
            return self.report(problem);
        }
        let title = match (&with[..], &without[..]) {
            ([], _) => format!("{} has no attribute `{text}`", known.a(ty)),
            (_, []) => format!("`{text}` isn't the same for {}", name_all(&all, "and")),
            (_, [one]) => format!("`{value}` can be {}, which has no `{text}`", known.a(*one)),
            _ => format!("`{value}` can be {}, which have no `{text}`", name_all(&without, "and")),
        };
        let problem = Diagnostic::new("E0303", title, span, "");
        let problem = match with[..] {
            [ty, ..] => self.ask_first(problem, object, ty),
            [] => problem,
        };
        self.report(problem);
    }

    /// Says how to find out that a value has one of its types.
    fn ask_first(&self, problem: Diagnostic, value: ExprId, wanted: Ty) -> Diagnostic {
        let known = &self.out.known;
        if !matches!(self.tree[value], Expr::Name(_) | Expr::Attribute { .. }) {
            return problem.help("give it a name, then ask with `isinstance` what it is");
        }
        if known.is_record(wanted) {
            return problem.help("the test of a key can say what it is, such as `if value[\"kind\"] == \"circle\":`");
        }
        let class = match wanted {
            Ty::Class(class) => known.classes[class as usize].text.clone(),
            ty => known.kind(ty).map_or_else(|| known.name(ty), |kind| kind_name(kind).to_string()),
        };
        let value = self.source.snippet(self.tree.span(value));
        problem.help(format!("find out what it is first, for example with `if isinstance({value}, {class}):`"))
    }

    /// Reports that a value might have a type that doesn't work here, if others of a union do.
    #[cold]
    pub(crate) fn might_be_other(&mut self, id: ExprId, ty: Ty, works: impl Fn(&Types, Ty) -> bool) -> bool {
        let known = &self.out.known;
        if !known.is_union(known.sure(ty)) {
            return false;
        }
        let (good, bad): (Vec<Ty>, Vec<Ty>) = known.alternatives(ty).iter().partition(|&&ty| works(known, ty));
        if good.is_empty() || bad.is_empty() {
            return false;
        }
        let names: Vec<String> = bad.iter().map(|&ty| known.a(ty)).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let (span, names) = (self.tree.span(id), listed(&names, "or"));
        let title = match self.tree[id] {
            Expr::Name(_) | Expr::Attribute { .. } => {
                format!("`{}` might be {names} here", self.source.snippet(span))
            }
            _ => format!("this might be {names}"),
        };
        let problem = self.since_the_test(id, Diagnostic::new("E0206", title, span, ""));
        let problem = self.ask_first(problem, id, good[0]);
        self.report(problem);
        // Once is enough.
        self.know(id, Some(Ty::Unknown));
        self.out.types[id.index()] = Ty::Unknown;
        true
    }

    /// What `a op b` gives, if both are numbers, and at least one of them can be of several types.
    pub(crate) fn mixed_arithmetic(
        &mut self,
        op: BinaryOp,
        (l, left): (Ty, Span),
        (r, right): (Ty, Span),
        power: ExprId,
    ) -> Option<Ty> {
        let (all_left, all_right) = (self.out.known.numbers_in(l)?, self.out.known.numbers_in(r)?);
        let is_of_bits = matches!(op, BinaryOp::And | BinaryOp::Or | BinaryOp::Xor | BinaryOp::Shl | BinaryOp::Shr);
        for (all, span) in [(&all_left, left), (&all_right, right)] {
            if is_of_bits && all.contains(&Ty::Float) {
                let title = format!("`{}` only works on whole numbers", op.symbol());
                self.report(Diagnostic::new("E0203", title, span, "this can be a `float`"));
                return Some(Ty::Unknown);
            }
        }
        let mut all = vec![];
        for &l in &all_left {
            all.extend(all_right.iter().map(|&r| self.arithmetic(op, (l, left), (r, right), power)));
        }
        Some(self.union_of(&all))
    }

    /// Whether every object that a call can be about has the names of its arguments.
    pub(crate) fn check_names_of_all(&mut self, function: u32, all: &[u32], args: &[Arg]) {
        let tree = self.tree;
        let place = |function: u32, name: Sym| {
            let params = tree.params(&tree.functions[function as usize]);
            params.iter().position(|param| tree.symbols.look_same(param.name.sym, name))
        };
        for name in args.iter().filter_map(|arg| arg.name) {
            let wanted = place(function, name.sym);
            if let Some(&other) = all.iter().find(|&&other| place(other, name.sym) != wanted) {
                let title = format!(
                    "not every `{}` has the parameter `{}`",
                    tree.name(tree.functions[function as usize].name),
                    tree.name(name)
                );
                let problem = Diagnostic::new("E0205", title, tree.name_span(name), "");
                let there = tree.name_span(tree.functions[other as usize].name);
                return self.report(problem.also(there, "this one doesn't").help("leave the name out"));
            }
        }
    }
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::List => Builtin::List.name(),
        Kind::Dict => Builtin::Dict.name(),
        Kind::Set => Builtin::Set.name(),
        Kind::Tuple => Builtin::Tuple.name(),
        Kind::Bytes => Builtin::Bytes.name(),
        Kind::ByteArray => Builtin::ByteArray.name(),
    }
}

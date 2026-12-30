//! Which values `pickle` can write and read.

use crate::Ty;
use crate::walk::Checker;
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{ClassKind, Like};

/// The methods with which a class says itself what is in its pickles.
const OWN: [&str; 7] =
    ["__reduce__", "__reduce_ex__", "__getstate__", "__setstate__", "__getnewargs__", "__getnewargs_ex__", "__new__"];

impl Checker<'_, '_> {
    /// `pickle.dumps(value)`: what a program writes is what an `Any` gets when it reads.
    pub(crate) fn learn_pickled(&mut self, ty: Ty) {
        for ty in self.out.known.alternatives(ty) {
            if !matches!(ty, Ty::None | Ty::Unknown) && !self.lessons.pickled.contains(&ty) {
                self.lessons.pickled.push(ty);
                self.lessons.is_new = true;
            }
        }
    }

    /// `pickle.loads(data)`, for a place with this type. If the program writes no pickles itself,
    /// they have what JSON has too, and tuples and bytes.
    pub(crate) fn learn_from_pickle(&mut self, ty: Ty, function: Option<u32>) {
        let names = self.anything_inside(ty);
        // The next look can give this place another type, and a version for a type that no call
        // has any more says nothing.
        let module = self.tree.functions.len() as u32;
        let is_called = |function: u32| self.out.calls.groups(module).iter().flatten().any(|&f| f == function);
        let will_change = self.lessons.is_new || self.lessons.instances.is_new();
        if names.is_empty() || will_change || !function.is_none_or(is_called) {
            return;
        }
        for name in names {
            for ty in self.lessons.pickled.clone() {
                self.learn_anything(name, ty);
            }
            if self.lessons.pickled.is_empty() {
                let whole = self.whatever(name);
                let known = &mut self.out.known;
                let nested = [known.list_of(whole), known.dict_of(Ty::Str, whole), known.row_of(whole), known.bytes()];
                [Ty::Int, Ty::Float, Ty::Bool, Ty::Str]
                    .iter()
                    .chain(&nested)
                    .for_each(|&ty| self.learn_anything(name, ty));
            }
        }
    }

    /// `pickle.loads(data)` makes objects of all classes that the value for its place can have inside,
    /// even if nothing else in the program does.
    pub(crate) fn makes_pickled(&mut self, ty: Ty) {
        for ty in self.inside_pickle(ty) {
            if let Ty::Class(class) = ty
                && self.out.known.missing(self.tree, class).is_none()
            {
                self.out.made.insert(class.into());
            }
        }
    }

    /// Looks at everything that such a value can have inside.
    pub(crate) fn check_pickled(&mut self, ty: Ty, span: Span) {
        for ty in self.inside_pickle(ty) {
            let (what, help) = match ty {
                Ty::Class(class) if !self.can_be_pickled(class) => (
                    format!("{} in a pickle is", self.a(ty)),
                    "that works for objects of your own classes without methods such as `__reduce__`, for lists, \
                     tuples, dictionaries, sets, texts, bytes, numbers, bools and `None`",
                ),
                Ty::Function(_) => {
                    ("a function in a pickle is".into(), "keep its name there, and look the function up by that")
                }
                _ => continue,
            };
            return self.report(Diagnostic::unsupported(&what, span).help(help));
        }
    }

    /// The types of everything that is in such a value, with each class that an object there can have.
    fn inside_pickle(&self, ty: Ty) -> Vec<Ty> {
        let known = &self.out.known;
        let (mut open, mut unions, mut classes, mut all) = (vec![ty], vec![], vec![], vec![]);
        while let Some(ty) = open.pop() {
            match ty {
                // The runtime looks at what is there.
                Ty::Maybe(_) | Ty::Union(_) if known.anything(ty).is_some() => {}
                Ty::Maybe(_) | Ty::Union(_) => known.open_union(known.sure(ty), &mut unions, &mut open),
                Ty::List(_) | Ty::Set(_) => open.extend(known.item(ty)),
                Ty::Tuple(_) => open.extend(known.parts(ty).into_iter().flatten()),
                Ty::Dict(_) => open.extend(known.entry(ty).map(<[Ty; 2]>::from).into_iter().flatten()),
                Ty::Class(class) if !classes.contains(&class) => {
                    let family = known.alternatives(ty).into_iter().filter_map(|ty| known.class_number(ty));
                    for class in family.flat_map(|class| known.family(class)) {
                        if !classes.contains(&class) {
                            classes.push(class);
                            all.push(Ty::Class(class));
                            open.extend(known.classes[class as usize].fields.iter().filter_map(|field| field.ty));
                        }
                    }
                }
                Ty::Function(_) => all.push(ty),
                _ => {}
            }
        }
        all
    }

    /// Whether the objects of a class are nothing but their attributes, or a `frozenset`.
    fn can_be_pickled(&self, class: u16) -> bool {
        let (known, code) = (&self.out.known, &self.tree.classes[class as usize]);
        let data = &known.classes[class as usize];
        if Source::is_library(code.file as usize) {
            return self.tree.name(code.name) == "frozenset";
        }
        let has_own = data.methods.iter().any(|&(name, _)| OWN.contains(&self.tree.symbols.name(name)));
        // A named tuple has some too, but they aren't in a pickle.
        let has_slots = code.like != Like::Tuple && self.has_slots(class);
        code.kind == ClassKind::Written
            && code.members == 0
            && matches!(code.like, Like::Nothing | Like::Tuple)
            && !has_own
            && !has_slots
            && !known.is_exception(class)
    }
}

//! Which functions get values of types that don't go together, and from which calls. With a
//! type parameter, they can be right for all of them.

use super::*;
use typhon_syntax::{ClassKind, StandsFor};

/// A call of something that the program defines.
pub struct Call {
    /// The name in the call.
    pub at: Span,
    /// The name of the function or the class, where it is defined.
    pub of: Span,
    /// The types of what it gets, if all of them are known.
    pub types: Option<Vec<String>>,
    /// Which of these don't need anybody else to say what they are, as `None` and a `lambda` do.
    pub says: Vec<bool>,
}

/// Something that no single type fits.
pub struct Varied {
    pub name: Span,
    /// Whether what it is made with decides the types. If not, any call can be different.
    pub by_arguments: bool,
}

impl Checker<'_, '_> {
    /// A call of the function or the class whose name is at `of`.
    pub(crate) fn note_site(&mut self, id: ExprId, of: Name) {
        if let Some(clues) = &mut self.clues {
            clues.sites.push((id, of.at));
        }
    }

    /// Everything that is called by its name.
    pub(super) fn calls(&mut self, clues: &Clues, types: &[Ty]) -> Vec<Call> {
        let given = clues.sites.iter().flat_map(|&(id, _)| match self.tree[id] {
            Expr::Call { args, .. } | Expr::Method { args, .. } => &self.tree.args[args.range()],
            _ => &[],
        });
        let given: HashSet<Ty> = given.map(|arg| types[arg.value.index()]).collect();
        let mixed: HashSet<Ty> = given.into_iter().filter(|&ty| self.is_mixed_function(clues, ty)).collect();
        let class_of = |of: Slot| {
            let init = self.tree.functions.iter().find(|function| function.name.at == of)?;
            let is_init = init.name.sym == Sym::DUNDER_INIT;
            init.class.filter(|_| is_init).map(|class| self.tree.classes[class as usize].name)
        };
        let mut calls: Vec<Call> = vec![];
        for &(id, of) in &clues.sites {
            let args = match self.tree[id] {
                Expr::Call { args, .. } => &self.tree.args[args.range()],
                Expr::Method { args, .. } => &self.tree.args[args.range()][1..],
                _ => continue,
            };
            // A class is called by its own name, and not by that of its `__init__`.
            let class = class_of(of);
            if class.is_some() && !matches!(self.tree[id], Expr::Call { .. }) {
                continue;
            }
            let of = name_at(self.source, class.map_or(of, |name| name.at));
            let types = args.iter().map(|arg| types[arg.value.index()]);
            let is_lambda = |ty: Ty| {
                let Ty::Class(class) = ty else { return false };
                let class = self.tree.classes.get(class as usize).filter(|class| class.kind == ClassKind::Function);
                let code = class.map(|class| self.tree.functions[class.methods.0 as usize]);
                code.and_then(|code| code.inner).is_some_and(|inner| inner.is_lambda)
            };
            let says = types.clone().map(|ty| ty != Ty::None && !is_lambda(ty)).collect();
            let is_known = types.clone().all(|ty| self.out.known.is_complete(ty) || matches!(ty, Ty::None));
            // Functions that meet somewhere look the same, even if one of them doesn't belong there.
            let name = |ty: Ty| match ty {
                Ty::Class(class) if mixed.contains(&ty) => format!("function {class}"),
                _ => self.out.known.name(ty),
            };
            let types = is_known.then(|| types.map(name).collect());
            calls.push(Call { at: self.callee_span(id), of, types, says });
        }
        calls.sort_by_key(|call| call.at.lo);
        calls.dedup_by_key(|call| call.at.lo);
        calls
    }

    /// Whether a parameter gets both `int` and `float`. That has an answer, but not the best one.
    pub(super) fn is_mixed(&mut self, clues: &Clues, slot: Slot) -> bool {
        let slots = clues.same.get(&clues.root(slot)).map_or(&[][..], |slots| slots);
        let seen = slots.iter().filter_map(|slot| clues.facts.get(slot)).flat_map(|facts| &facts.seen);
        let mut all = Ty::Unknown;
        let mut is_mixed = false;
        for &(ty, _) in seen {
            let Some((both, fits)) = self.out.known.blend(all, ty) else { return true };
            (all, is_mixed) = (both, is_mixed || !fits);
        }
        is_mixed
    }

    /// Whether a parameter needs more than one type. The functions that it gets can be the reason.
    pub(super) fn is_varied(&mut self, clues: &Clues, slot: Slot) -> bool {
        if self.is_mixed(clues, slot) {
            return true;
        }
        let slots = clues.same.get(&clues.root(slot)).into_iter().flatten();
        let seen = slots.filter_map(|slot| clues.facts.get(slot)).flat_map(|facts| &facts.seen);
        let types: Vec<Ty> = seen.map(|seen| self.out.known.sure(seen.0)).collect();
        types.into_iter().any(|ty| self.is_mixed_function(clues, ty))
    }

    /// Whether this is a function that would need several types for a parameter or its result.
    fn is_mixed_function(&mut self, clues: &Clues, ty: Ty) -> bool {
        let tree = self.tree;
        let Ty::Class(class) = ty else { return false };
        let class = tree.classes.get(class as usize).filter(|class| class.kind == ClassKind::Function);
        let Some(function) = class.map(|class| &tree.functions[class.methods.0 as usize]) else { return false };
        let names = tree.params(function).iter().map(|param| param.name).chain([function.name]);
        let slots: Vec<Slot> = names.map(|name| self.slot_named(name)).collect();
        slots.into_iter().any(|slot| self.is_mixed(clues, slot))
    }

    /// The types of everything inside of generic code. That is looked at once for each set of
    /// types, so an `int` in one of them and a `str` in the next can be the same `T`.
    pub(super) fn generic_types(&mut self, clues: &Clues) -> HashMap<Slot, Generic> {
        let mut all = HashMap::default();
        for (&root, slots) in clues.same.iter().filter(|_| !clues.generics.is_empty()) {
            let mut sets: Vec<(&TypesGiven, Ty, Ty)> = vec![];
            let mut fits = slots.iter().all(|&slot| clues.is_generic(slot));
            for (given, evidence) in slots.iter().filter_map(|slot| clues.given.get(slot)).flatten() {
                fits &= !given.is_empty();
                let first = evidence.seen.first().map_or(Ty::Unknown, |first| first.0);
                let before = sets.iter().position(|set| set.0 == given);
                let here = evidence.all(&mut self.out.known);
                let whole = here.and_then(|ty| match before {
                    Some(at) => Some(self.out.known.blend(sets[at].2, ty)?.0),
                    None => Some(ty),
                });
                match (whole, before) {
                    (Some(whole), Some(at)) => sets[at].2 = whole,
                    (Some(whole), None) => sets.push((given, first, whole)),
                    (None, _) => fits = false,
                }
            }
            if !fits || sets.is_empty() {
                continue;
            }
            let mut texts = vec![];
            for &(given, first, whole) in &sets {
                let whole = if clues.is_needed(root) { self.out.known.sure(whole) } else { whole };
                let Ok(ty) = self.as_written(clues, whole, 0) else { continue };
                if !self.out.known.is_complete(ty) {
                    continue;
                }
                self.given = given.clone();
                let is_plain = first == whole && self.out.known.is_complete(first);
                texts.push((ty, self.out.known.name(ty), self.written_name(ty), is_plain));
            }
            self.given.clear();
            let Some((ty, plain, written, _)) = texts.first().cloned() else { continue };
            let is_plain = texts.iter().all(|text| text.3);
            // The `R` of a decorator is for the function that it gets, and not for its options.
            let is_option = clues.params.contains(&root) && self.is_in_decorator(root);
            let is_same = texts.iter().all(|text| text.1 == plain);
            let text = if is_same && (texts.len() > 1 || is_option) {
                Some(plain.clone())
            } else {
                texts.iter().all(|text| text.2 == written).then(|| written.clone())
            };
            let is_guess = sets.len() == 1 && plain != written && !is_option;
            all.insert(root, Generic { ty, text, is_guess, is_plain });
        }
        all
    }

    /// Whether a place is in a function with a `**P`.
    fn is_in_decorator(&self, slot: Slot) -> bool {
        let is_around = |place: Span| place.lo < slot && slot < place.hi;
        let mut all = self
            .tree
            .generics
            .iter()
            .filter(|generic| generic.params.iter().any(|param| param.stands_for == StandsFor::Params));
        all.any(|generic| is_around(self.tree.span_of(generic)))
    }

    /// The types that meet at one place, for each place that no single type fits.
    pub(super) fn mixed(&mut self, clues: &Clues) -> Vec<Vec<String>> {
        let mut slots: Vec<Slot> = clues.same.keys().copied().collect();
        slots.sort_unstable();
        let mut all = vec![];
        for slot in slots {
            if self.is_mixed(clues, slot) {
                let seen = clues.same.get(&slot).into_iter().flatten().filter_map(|slot| clues.facts.get(slot));
                all.push(seen.flat_map(|facts| &facts.seen).map(|seen| self.out.known.name(seen.0)).collect());
            }
        }
        all
    }

    /// The functions and classes that these are, in the order of the text.
    pub(super) fn varied(&self, functions: &[u32]) -> Vec<Varied> {
        let mut all: Vec<Varied> = vec![];
        for &number in functions {
            let function = &self.tree.functions[number as usize];
            let is_init = function.name.sym == Sym::DUNDER_INIT;
            if let Some(class) = function.class {
                let name = self.tree.name_span(self.tree.classes[class as usize].name);
                match all.iter_mut().find(|other| other.name == name) {
                    Some(class) => class.by_arguments &= is_init,
                    None => all.push(Varied { name, by_arguments: is_init }),
                }
            }
            if !is_init {
                all.push(Varied { name: self.tree.name_span(function.name), by_arguments: true });
            }
        }
        all.sort_by_key(|one| one.name.lo);
        all
    }
}

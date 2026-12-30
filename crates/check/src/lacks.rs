//! Attributes that an object can lack: not every path through `__init__` sets them, only another
//! method does, or a `del` takes them away. An object with such an attribute has a hidden one
//! too, which is true while the other one is missing, and every read looks at that first.

use crate::above::Above;
use crate::types::{Field, Lack, Member};
use crate::walk::Checker;
use crate::{Ty, Types};
use std::collections::{HashMap, HashSet};
use typhon_base::{Diagnostic, Span};
use typhon_syntax::{ClassKind, Expr, ExprId, MethodKind, Name, Protocol, Stmt, StmtKind, Sym, Tree};

/// The hidden attribute that belongs to another one.
struct Hidden {
    name: Name,
    /// What it is before `__init__` runs, which is true if nothing certainly sets the other one.
    starts: ExprId,
}

/// What the looks at a program found out about such attributes, by the first class that has them.
#[derive(Default)]
pub(crate) struct Lacks {
    hidden: HashMap<(usize, Sym), Hidden>,
    /// Those that start without a value.
    late: HashSet<(usize, Sym)>,
    /// Those of them that `__init__` doesn't mention, with one place that sets each.
    outside: HashMap<(usize, Sym), Span>,
    /// What this look found, with a place for its problems.
    found: Vec<(usize, Sym, Span)>,
}

impl Lacks {
    /// Adds what the hidden attributes need to the tree.
    pub fn apply(&mut self, tree: &mut Tree) {
        for (class, name, span) in std::mem::take(&mut self.found) {
            let is_late = self.late.contains(&(class, name));
            if let Some(hidden) = self.hidden.get(&(class, name)) {
                tree.exprs[hidden.starts.index()] = Expr::Bool(is_late);
                continue;
            }
            let kept = tree.kept.iter().find(|kept| kept.1 == name).map(|kept| kept.2);
            let sym = kept.unwrap_or_else(|| tree.symbols.fresh(tree.symbols.name(name)));
            let starts = tree.add_made(Expr::Bool(is_late), span);
            self.hidden.insert((class, name), Hidden { name: Name { sym, at: span.lo }, starts });
        }
    }
}

impl Types {
    /// Where an object of `class` says that it lacks an attribute, which has a number in a class
    /// above it or in one that stands for several.
    pub fn lack_in(&self, whole: u16, index: u32, class: u16) -> Option<Lack> {
        let known = &self.classes[whole as usize];
        if whole == class || !self.is_spread(whole) {
            return known.fields[index as usize].lack;
        }
        self.classes[class as usize].fields[self.known_field_in(whole, index, class)? as usize].lack
    }

    /// The classes of the objects with this type that can lack an attribute.
    fn able_to_lack(&self, class: u16, index: u32) -> impl Iterator<Item = u16> {
        // Where all have it in the same place, what the class itself says is true for each of them.
        let is_never = !self.is_spread(class) && self.lack_in(class, index, class).is_none();
        let parts = (!is_never).then(|| self.family(class));
        parts.into_iter().flatten().filter(move |&part| self.lack_in(class, index, part).is_some())
    }

    /// Whether some object with this type can lack an attribute.
    pub fn can_lack(&self, class: u16, index: u32) -> bool {
        self.able_to_lack(class, index).next().is_some()
    }

    /// Whether reading the attribute of some object with this type can fail. An object without its
    /// own one still shows the one of its class.
    pub fn can_miss(&self, class: u16, index: u32) -> bool {
        self.able_to_lack(class, index).any(|part| self.value_in(class, index, part).is_none())
    }

    /// What a class has for the objects without their own attribute, by its number in a class
    /// above it.
    pub fn value_in(&self, whole: u16, index: u32, class: u16) -> Option<ExprId> {
        let index = if whole == class { index } else { self.known_field_in(whole, index, class)? };
        self.classes[class as usize].fields[index as usize].default
    }

    /// Whether the methods that a data class gets read an attribute.
    pub fn is_shown(&self, class: u16, index: u32) -> bool {
        let known = &self.classes[class as usize];
        known.data.is_some() && known.shown.is_some_and(|shown| index < u32::from(shown))
    }

    /// The first class above this one that has an attribute.
    pub fn first_with(&self, class: u16, name: Sym) -> u16 {
        let has_it = |&class: &u16| self.classes[class as usize].fields.iter().any(|field| field.name.sym == name);
        let above = std::iter::successors(Some(class), |&at| self.classes[at as usize].base.filter(has_it));
        above.last().unwrap_or(class)
    }
}

impl Checker<'_, '_> {
    /// Notes that objects with this type can lack an attribute, or that they start without it.
    pub(crate) fn note_lack(&mut self, class: u16, name: Sym, is_late: bool) {
        let known = &self.out.known;
        let is_whole = |&class: &u16| {
            let class = &known.classes[class as usize];
            class.kind != ClassKind::Union && class.protocol == Protocol::No
        };
        let parts: Vec<u16> = match known.is_spread(class) {
            true => known.family(class).filter(is_whole).collect(),
            false => vec![class],
        };
        for part in parts {
            let first = usize::from(self.out.known.first_with(part, name));
            let field = self.out.known.classes[first].fields.iter().find(|field| field.name.sym == name);
            let Some(field) = field else { continue };
            let lacks = &mut self.lessons.lacks;
            let is_known = lacks.hidden.contains_key(&(first, name));
            let is_new = !is_known || is_late && !lacks.late.contains(&(first, name));
            if is_late {
                lacks.late.insert((first, name));
            }
            if is_new {
                lacks.found.push((first, name, self.tree.name_span(field.name)));
                self.lessons.is_new = true;
            }
        }
    }

    /// Notes that a method gives its object an attribute that `__init__` doesn't, or that anybody
    /// sets one that `__slots__` names. Returns whether this is such a place.
    pub(crate) fn note_outside(&mut self, object: ExprId, name: Sym, class: u16) -> bool {
        let sets = matches!(
            self.tree[self.at].kind,
            StmtKind::Put { .. } | StmtKind::PutSame { .. } | StmtKind::PutTyped { .. }
        );
        let slot = self.bases_of(class).find(|&class| self.is_slot(class, name));
        let of = match slot {
            Some(of) => of,
            None if self.is_own_object(object, class) || self.is_made_here(object, class) => class,
            None => return false,
        };
        if !sets || !self.can_have_more(of, name) {
            return false;
        }
        let (key, span) = ((usize::from(of), name), self.member_span(object, name));
        let lacks = &mut self.lessons.lacks;
        if lacks.outside.insert(key, span).is_none() {
            lacks.late.insert(key);
            lacks.found.push((key.0, name, span));
            self.lessons.is_new = true;
        }
        true
    }

    /// Whether this is the object that a method of this class belongs to.
    pub(crate) fn is_own_object(&self, object: ExprId, class: u16) -> bool {
        let Some(function) = self.current else { return false };
        let code = &self.tree.functions[function as usize];
        let own = self.tree.params(code).first().map(|param| param.name.sym);
        code.class == Some(class.into())
            && code.inner.is_none()
            && code.kind == MethodKind::Object
            && matches!(self.tree[object], Expr::Name(sym) if Some(sym) == own)
    }

    /// Whether objects of a class can get an attribute that the class doesn't mention.
    fn can_have_more(&self, class: u16, name: Sym) -> bool {
        let known = &self.out.known.classes[class as usize];
        let is_frozen = known.data.is_some_and(|data| data.frozen) && !self.is_hidden_code();
        known.kind == ClassKind::Written
            && known.protocol == Protocol::No
            && known.like == typhon_syntax::Like::Nothing
            && !is_frozen
            && self.has_place_for(class, name)
            && !self.source.is_built_in(self.tree.name_span(known.name))
    }

    /// Notes the attributes where each `@cached_property` of a class keeps its value.
    pub(crate) fn note_kept(&mut self, class: usize) {
        let tree = self.tree;
        let methods = tree.classes[class].methods;
        for &(property, name, _) in &tree.kept {
            let known = &self.out.known.classes[class];
            let has_it = known.fields.iter().any(|field| field.name.sym == name);
            let is_it = |f: &u32| {
                let code = &tree.functions[*f as usize];
                code.name.sym == property && code.remarks.is_hidden
            };
            let Some(function) = (methods.0..methods.1).find(is_it).filter(|_| !has_it) else { continue };
            let (key, span) = ((class, name), tree.name_span(tree.functions[function as usize].name));
            let lacks = &mut self.lessons.lacks;
            if lacks.outside.insert(key, span).is_none() {
                lacks.late.insert(key);
                lacks.found.push((class, name, span));
                self.lessons.is_new = true;
            }
        }
    }

    /// The names that something else than the `__init__` of a class sets.
    pub(crate) fn names_outside(&self, class: usize) -> Vec<Sym> {
        let mut all: Vec<(u32, Sym)> = vec![];
        let of_class = self.lessons.lacks.outside.iter().filter(|(of, _)| of.0 == class);
        all.extend(of_class.map(|(of, span)| (span.lo, of.1)));
        // Each look has to find them in the same order.
        all.sort_unstable_by_key(|of| of.0);
        all.into_iter().map(|of| of.1).collect()
    }

    /// An attribute that no method of its class sets, only others do.
    pub(crate) fn add_slot(&mut self, class: usize, name: Sym) {
        if self.out.known.classes[class].fields.iter().any(|field| field.name.sym == name) {
            return;
        }
        let at = self.lessons.lacks.outside[&(class, name)].lo;
        let below: Vec<usize> = self.out.known.family(class as u16).map(usize::from).collect();
        let ty = match self.clues.is_some() {
            true => self.untyped_field(at, None),
            // An object of a class below can be the first one that gets it.
            false => below.iter().find_map(|&class| self.lessons.fields.get(&(class, name)).copied()),
        };
        let name = Name { sym: name, at };
        self.out.known.classes[class].fields.push(Field { name, ty, declared: None, default: None, lack: None });
    }

    /// Adds the hidden attributes of a class after all others.
    pub(crate) fn add_hidden(&mut self, class: usize) {
        let count = self.out.known.classes[class].fields.len();
        for at in 0..count {
            let known = &self.out.known.classes[class];
            let key = (class, known.fields[at].name.sym);
            let Some(hidden) = self.lessons.lacks.hidden.get(&key).filter(|_| known.fields[at].lack.is_none()) else {
                continue;
            };
            let is_late = self.lessons.lacks.late.contains(&key);
            let place = known.fields.len() as u32;
            let (name, starts) = (hidden.name, hidden.starts);
            self.out.types[starts.index()] = Ty::Bool;
            let known = &mut self.out.known.classes[class];
            known.fields.push(Field { name, ty: Some(Ty::Bool), declared: None, default: Some(starts), lack: None });
            known.fields[at].lack = Some(Lack { at: place, is_late });
            known.beside += u16::from(known.data.is_some());
        }
    }

    /// Whether `__init__` or a method that it called may have set an attribute, even if not every
    /// path did.
    pub(crate) fn may_be_set(&self, index: usize) -> bool {
        self.lets_out
            || self.flow.in_loop()
            || self.building.as_ref().is_some_and(|building| building.sets[index].0 > 0)
    }

    /// Whether any statement sets an attribute with this name.
    pub(crate) fn is_set_somewhere(&self, name: Sym) -> bool {
        let sets = |stmt: &Stmt| match stmt.kind {
            StmtKind::Put { place, .. }
            | StmtKind::PutSame { place, .. }
            | StmtKind::PutTyped { place, value: Some(_), .. } => {
                matches!(self.tree[place], Expr::Attribute { name: other, .. } if other == name)
            }
            _ => false,
        };
        self.tree.stmts.iter().any(sets)
    }

    /// Whether any statement can delete an attribute with this name.
    pub(crate) fn is_deleted_somewhere(&self, name: Sym) -> bool {
        let (tree, text) = (self.tree, self.tree.symbols.name(name));
        let deletes = |stmt: &Stmt| matches!(stmt.kind, StmtKind::Delete(place) if matches!(tree[place], Expr::Attribute { name: other, .. } if other == name));
        let is_named = |expr: &Expr| match *expr {
            Expr::Call { callee, args } if tree.symbols.name(callee) == "delattr" && args.len == 2 => {
                self.possible_names(tree.args[args.start as usize + 1].value).can_be(text)
            }
            _ => false,
        };
        tree.stmts.iter().any(deletes) || tree.exprs.iter().any(is_named)
    }

    /// Whether an attribute has a value in the class, which an object without its own one shows.
    pub(crate) fn has_class_value(&self, class: u16, index: u32) -> bool {
        self.out.known.classes[class as usize].fields[index as usize].default.is_some()
    }

    /// The same as [`Types::is_shown`] for one of the classes that another one stands for.
    pub(crate) fn is_shown_in(&self, whole: u16, index: u32, class: u16) -> bool {
        let known = &self.out.known;
        if known.classes[whole as usize].protocol != Protocol::No && whole == class {
            return false;
        }
        known.is_shown(class, known.field_in(whole, index, class))
    }

    /// Reports a pattern with an attribute that the object can lack. It doesn't fit then.
    pub(crate) fn check_pattern(&mut self, id: ExprId, object: ExprId, name: Sym) {
        let span = self.tree.span(id);
        // Everywhere else, the object is only the first part of what is written there.
        if span == self.tree.span(object) && !self.source.is_built_in(span) && !self.is_hidden_code() {
            let what = format!("a pattern with `{}`, which objects can lack, is", self.tree.symbols.name(name));
            let problem = Diagnostic::unsupported(&what, span);
            self.report(problem.help("`hasattr` tells whether an object has an attribute"));
        }
    }

    /// `del object.name`
    pub(crate) fn delete_attribute(&mut self, place: ExprId, object: ExprId, name: Sym) {
        if self.delete_by_hook(place, object, name) {
            return;
        }
        self.forget_place(place);
        self.note_set(place, true);
        let (span, text) = (self.tree.span(place), self.tree.symbols.name(name));
        let class = match self.out.types[object.index()] {
            Ty::Class(class) => class,
            Ty::Type(_) | Ty::ClassOf(_) => {
                return self.report(Diagnostic::unsupported("`del` for an attribute of a class is", span));
            }
            _ => return,
        };
        match self.out.known.classes[class as usize].member(name) {
            Some(Member::Field(at)) if self.out.known.family(class).any(|part| self.is_shown_in(class, at, part)) => {
                let what = format!("deleting `{text}` of a data class is");
                let problem = Diagnostic::unsupported(&what, span);
                self.report(problem.help("a type like `int | None` and the value `None` say that nothing is there"));
            }
            Some(Member::Field(at)) => self.note_lack(class, name, self.has_class_value(class, at)),
            Some(Member::Method(_)) if let Some(deleter) = self.deleter(class, name) => {
                self.lessons.above.push((place, Above::Method(deleter)));
                self.lessons.as_calls.push(self.at);
                self.lessons.is_new = true;
            }
            Some(Member::Method(function)) if self.tree.functions[function as usize].kind == MethodKind::Property => {}
            Some(_) => {
                let title = format!("`{text}` belongs to the class, so an object can't delete it");
                self.report(Diagnostic::new("E0203", title, span, "this always raises `AttributeError`"));
            }
            None => {}
        }
    }
}

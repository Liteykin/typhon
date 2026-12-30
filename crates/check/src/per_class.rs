//! What classes share until one of them gets its own. `Small.limit = 2` says nothing about the
//! base of `Small`, but from then on everything below `Small` finds the new value.

use crate::scope::{Use, Variable};
use crate::types::Member;
use crate::walk::Checker;
use std::collections::HashSet;
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Expr, ExprId, Item, Like, MethodKind, Param, StmtKind, Sym, Tree};

/// The variable of one class for an attribute that its base has.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub class: u16,
    /// The variable where the attribute is defined. It decides the type.
    pub root: u32,
    /// Has a value once something sets the attribute of this class.
    pub variable: u32,
}

/// What classes keep for themselves.
#[derive(Default, Debug)]
pub struct PerClass {
    pub places: Vec<Place>,
    /// Variables that only some classes may set, so whoever reads them has to look.
    pub open: HashSet<u32>,
}

impl PerClass {
    /// The variable of exactly this class.
    pub fn place(&self, class: u16, root: u32) -> Option<u32> {
        self.places.iter().find(|place| place.class == class && place.root == root).map(|place| place.variable)
    }
}

/// The attributes that code sets on classes: the place, the class and the name.
fn sets(tree: &Tree) -> impl Iterator<Item = (ExprId, ExprId, Sym)> {
    tree.stmts.iter().filter_map(|stmt| match stmt.kind {
        StmtKind::Put { place, .. }
        | StmtKind::PutSame { place, .. }
        | StmtKind::PutTyped { place, .. }
        | StmtKind::Change { place, .. } => match tree[place] {
            Expr::Attribute { object, name } => Some((place, object, name)),
            _ => None,
        },
        _ => None,
    })
}

impl Checker<'_, '_> {
    /// Tells the attributes that code sets on objects from those that it sets on classes.
    pub(crate) fn find_set_attributes(&mut self) {
        let tree = self.tree;
        let written: Vec<_> = self.lessons.written.numbers().map(|f| tree.functions[f as usize].exprs).collect();
        for (place, object, name) in sets(tree) {
            // What the library sets says nothing about the classes of the program.
            let is_written = || written.iter().any(|exprs| (exprs.0..exprs.1).contains(&(place.index() as u32)));
            let is_library = Source::is_library(self.source.file_of(tree.span(place).lo)) && !is_written();
            match self.is_class(place, object) {
                true => self.set_in_classes.insert(name),
                false => self.set_in_objects.insert((is_library, name)),
            };
        }
    }

    fn is_class(&self, place: ExprId, object: ExprId) -> bool {
        match self.tree[object] {
            Expr::Name(sym) => self.class_method_with(place, sym).is_some() || self.named_class(sym).is_some(),
            _ => self.typed_value(object).is_some(),
        }
    }

    fn named_class(&self, sym: Sym) -> Option<u16> {
        if let Use::Class(class) = self.out.scope.get(sym) { Some(class) } else { None }
    }

    /// The class whose class method has this expression, and gets its class by this name.
    fn class_method_with(&self, place: ExprId, own: Sym) -> Option<u16> {
        self.method_with(place, own, |kind| kind == MethodKind::Class)
    }

    fn method_with(&self, place: ExprId, own: Sym, is_right: impl Fn(MethodKind) -> bool) -> Option<u16> {
        let tree = self.tree;
        let methods = tree.functions.iter().filter(|code| code.class.is_some() && is_right(code.kind));
        let mut around = methods.filter(|code| (code.exprs.0..code.exprs.1).contains(&(place.index() as u32)));
        around
            .find(|code| tree.params(code).first().is_some_and(|param| param.name.sym == own))?
            .class
            .map(|c| c as u16)
    }

    /// An attribute that a class only declares belongs to the classes if nothing but classes set it.
    pub(crate) fn belongs_to_class(&self, index: usize, param: &Param) -> bool {
        let class = &self.tree.classes[index];
        let is_plain = class.data.is_none() && class.like == Like::Nothing && param.default.is_none();
        let name = param.name.sym;
        let is_library = Source::is_library(self.source.file_of(class.name.at));
        is_plain && self.set_in_classes.contains(&name) && !self.set_in_objects.contains(&(is_library, name))
    }

    /// `name: str` in a class whose `name` only classes set.
    pub(crate) fn declare_for_classes(&mut self, index: usize, param: &Param) {
        let variable = self.hide(param.name);
        let ty = Some(self.parameter(param, true));
        let known = &mut self.variables[variable as usize];
        *known = Variable { ty, declared: true, written: param.ty, shared: true, outer: true, ..known.clone() };
        self.out.per_class.open.insert(variable);
        self.out.known.classes[index].shared.insert(0, (param.name.sym, variable));
    }

    /// Gives every class whose attributes code sets a place for them.
    pub(crate) fn find_places(&mut self) {
        let tree = self.tree;
        let (mut certain, mut found) = (HashSet::new(), vec![]);
        for (place, object, name) in sets(tree).filter(|set| self.set_in_classes.contains(&set.2)) {
            if !self.is_class(place, object) {
                continue;
            }
            let (class, is_one) = match tree[object] {
                Expr::Name(sym) => match self.class_method_with(place, sym) {
                    Some(class) => (Some(class), false),
                    None => (self.named_class(sym), true),
                },
                _ => (self.object_of_method(place, object), false),
            };
            let classes: Vec<u16> = match class {
                Some(class) if is_one => vec![class],
                Some(class) => self.out.known.family(class).collect(),
                None => (tree.prelude.classes as u16..tree.classes.len() as u16).collect(),
            };
            for class in classes {
                let Some(Member::Shared(root)) = self.out.known.classes[class as usize].member(name) else { continue };
                if !self.declares(class, name) {
                    found.push((class, root, name));
                } else if is_one {
                    certain.insert(root);
                } else if self.starts_empty(root) {
                    self.out.per_class.open.insert(root);
                }
            }
        }
        for (class, root, name) in found {
            if self.out.per_class.place(class, root).is_some() || self.is_copy(Item::Class(class.into())) {
                continue;
            }
            if self.starts_empty(root) && !certain.contains(&root) {
                self.out.per_class.open.insert(root);
            }
            let at = self.variables[root as usize].first;
            let variable = self.hide(typhon_syntax::Name { sym: name, at });
            let known = &mut self.variables[variable as usize];
            (known.shared, known.outer) = (true, true);
            self.out.per_class.places.push(Place { class, root, variable });
        }
    }

    /// The class of `self` in `type(self)`, if that is what this is.
    fn object_of_method(&self, place: ExprId, object: ExprId) -> Option<u16> {
        let Expr::Name(own) = self.tree[self.typed_value(object)?] else { return None };
        self.method_with(place, own, |kind| matches!(kind, MethodKind::Object | MethodKind::Property))
    }

    /// Whether a class itself has this attribute, rather than one of its bases.
    pub(crate) fn declares(&self, class: u16, name: Sym) -> bool {
        let known = &self.out.known;
        let of = |class: u16| known.classes[class as usize].member(name);
        known.classes[class as usize].base.is_none_or(|base| of(base) != of(class))
    }

    /// Whether the class where a variable comes from gives it no value.
    fn starts_empty(&self, root: u32) -> bool {
        let is_it = |target: Sym| self.out.scope.get(target) == Use::Global(root);
        self.tree.shared.iter().any(|one| one.value == ExprId::PLACEHOLDER && is_it(one.target.sym))
    }

    /// Whether setting an attribute of this class leaves its bases alone.
    pub(crate) fn has_own_place(&self, class: u16, name: Sym) -> bool {
        match self.out.known.classes[class as usize].member(name) {
            Some(Member::Shared(root)) => self.declares(class, name) || self.out.per_class.place(class, root).is_some(),
            _ => true,
        }
    }

    pub(crate) fn no_own_place(&mut self, id: ExprId, class: u16, name: Sym) {
        let what = "setting this attribute only for some classes is";
        let problem = Diagnostic::unsupported(what, self.tree.span(id));
        let known = &self.out.known;
        let bases = std::iter::successors(Some(class), |&class| known.classes[class as usize].base);
        let first = bases.filter(|&class| self.declares(class, name)).last().unwrap_or(class);
        let (first, name) = (known.name(crate::Ty::Class(first)), self.tree.symbols.name(name));
        self.report(problem.help(format!("`{first}.{name}` is the one that all of them share")));
    }

    /// The places of a class have the same type as what its base has.
    pub(crate) fn type_places(&mut self) {
        for at in 0..self.out.per_class.places.len() {
            let place = self.out.per_class.places[at];
            self.out.module[place.variable as usize].ty = self.out.module[place.root as usize].ty;
            self.out.module[place.variable as usize].loose = Some(crate::Ty::Unknown);
        }
        for &open in &self.out.per_class.open {
            self.out.module[open as usize].loose = Some(crate::Ty::Unknown);
        }
    }
}

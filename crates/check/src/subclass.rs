//! `issubclass`: what is below what in Python.

use crate::Ty;
use crate::types::Types;
use crate::walk::Checker;
use typhon_base::Diagnostic;
use typhon_syntax::{Arg, Builtin, Expr, ExprId, Protocol};

impl Checker<'_, '_> {
    /// The classes that the second argument of `issubclass` names.
    fn bases_asked_for(&self, base: ExprId) -> Vec<ExprId> {
        match self.tree[base] {
            Expr::Tuple(items) => self.tree.items[items.range()].to_vec(),
            _ => vec![base],
        }
    }

    /// The answer of `issubclass(kind, base)`, if it is the same whenever that runs.
    pub(crate) fn known_subclass(&self, kind: ExprId, base: ExprId) -> Option<bool> {
        let kind = self.named_type(kind)?;
        for base in self.bases_asked_for(base) {
            if self.is_object_itself(base) || self.is_subclass(kind, self.named_type(base)?)? {
                return Some(true);
            }
        }
        Some(false)
    }

    /// The class or the built-in type that a name stands for everywhere.
    fn named_type(&self, id: ExprId) -> Option<Ty> {
        let Expr::Name(_) = self.tree[id] else { return None };
        self.named_classes(id).first().copied().filter(|ty| matches!(ty, Ty::Type(_) | Ty::BuiltIn(_)))
    }

    /// Whether Python has a class below another one, or is the same one. Nothing if that isn't
    /// known here.
    fn is_subclass(&self, kind: Ty, base: Ty) -> Option<bool> {
        let known = &self.out.known;
        let is_protocol = |class: u16| self.tree.classes[class as usize].protocol != Protocol::No;
        match (kind, base) {
            (Ty::BuiltIn(kind), Ty::BuiltIn(base)) => {
                let are_types = Types::is_type(kind) && Types::is_type(base);
                are_types.then_some(kind == base || (kind, base) == (Builtin::Bool, Builtin::Int))
            }
            (Ty::BuiltIn(kind), Ty::Type(base)) => (Types::is_type(kind) && !is_protocol(base)).then_some(false),
            (Ty::Type(kind), _) if self.lacks_base(Ty::Class(kind)) => None,
            (Ty::Type(kind), Ty::BuiltIn(base)) if Types::is_type(base) => {
                Some(known.is_built_in(Ty::Class(kind), base) || base == Builtin::Dict && self.is_below_dict(kind))
            }
            (Ty::Type(kind), Ty::Type(base)) if !is_protocol(base) => {
                let written = |class: u16| (known.as_written(class), self.tree.classes[class as usize].generic);
                let (base, generic) = written(base);
                let is_it = |above: u16| {
                    let (above, other) = written(above);
                    above == base || generic.is_some() && other == generic
                };
                let plain = known.class_number(self.plain_type(Ty::Class(kind)));
                Some(known.above(kind).chain(plain.into_iter().flat_map(|plain| known.above(plain))).any(is_it))
            }
            _ => None,
        }
    }

    /// `issubclass(kind, classes)`, where only the running program knows what `kind` or the
    /// class in `classes` is.
    pub(crate) fn is_below_class(&mut self, id: ExprId, args: &[Arg]) -> Ty {
        let (kind, base) = (args[0].value, args[1].value);
        if let Some(ty) = self.is_held_subclass(id, kind, base) {
            return ty;
        }
        let (found, whole) = (self.out.types[kind.index()], self.out.types[base.index()]);
        self.out.asked_too.remove(&base);
        if self.out.known.is_plain_value(whole) && !matches!(self.tree[base], Expr::Tuple(_)) {
            let title = "the second argument of `issubclass` has to be a class";
            self.report(Diagnostic::new("E0205", title, self.tree.span(base), ""));
            return Ty::Bool;
        }
        let is_plain = |class: u16| {
            let code = &self.tree.classes[class as usize];
            code.generic.is_none() && code.protocol == Protocol::No
        };
        let answer = match (found, whole) {
            (Ty::Unknown, _) | (_, Ty::Unknown) => return Ty::Bool,
            (Ty::Type(kind) | Ty::ClassOf(kind), Ty::ClassOf(base)) if is_plain(kind) && is_plain(base) => Some(vec![]),
            (Ty::Type(kind) | Ty::ClassOf(kind), _) => self.all_below(kind, base),
            _ => None,
        };
        match answer {
            Some(all) if all.is_empty() => {}
            Some(all) => {
                self.out.asked_too.insert(base, all);
            }
            None => {
                let problem = Diagnostic::unsupported("`issubclass` with these is", self.tree.span(id));
                let help = "it works for the names of classes, and for values that have a type like `type[Name]`";
                self.report(problem.help(help));
            }
        }
        Ty::Bool
    }

    /// The class and those below it for which `issubclass` is true.
    fn all_below(&self, kind: u16, base: ExprId) -> Option<Vec<Ty>> {
        let mut found = vec![];
        for class in self.out.known.family(kind).filter(|&class| !self.tree.is_only_base(class.into())) {
            for base in self.bases_asked_for(base) {
                if self.is_object_itself(base) || self.is_subclass(Ty::Type(class), self.named_type(base)?)? {
                    found.push(Ty::Type(class));
                    break;
                }
            }
        }
        Some(found)
    }
}

//! Exceptions whose arguments can look different by the time somebody looks at them.
//!
//! Python makes the text of an exception from its arguments whenever it is shown. For numbers,
//! texts and the like it is the same when the exception is made, which needs less code.

use crate::walk::Checker;
use crate::{Kind, Ty, Types};
use std::cell::Cell;
use typhon_base::Diagnostic;
use typhon_syntax::{Arg, Expr, ExprId, Sym, Tree};

impl Types {
    /// The attribute that says whether an exception still has to make its text, if there is one.
    pub fn place_of_open(&self, tree: &Tree) -> Option<u32> {
        self.rare_field(tree, "_shows_later")
    }

    /// Whether the text of such an exception is always made at once, since its attributes come
    /// from there.
    pub fn has_parts_in_text(&self, tree: &Tree, class: u16) -> bool {
        [Sym::OS_ERROR, Sym::UNICODE_ERROR, Sym::SYSTEM_EXIT].iter().any(|&base| self.is_based_on(tree, class, base))
    }
}

impl Checker<'_, '_> {
    /// The message of an `assert`, which its exception gets.
    pub(crate) fn failed_assertion(&mut self, message: ExprId) {
        self.raises_with(Sym::ASSERTION_ERROR, message);
    }

    /// Notes that the text of a key can be needed, for the `KeyError` if it isn't there.
    pub(crate) fn can_lack_key(&mut self, id: ExprId, key: Ty) {
        self.ask_part(id, key, Sym::REPR, true);
        let known = &self.out.known;
        let has_none = Cell::new(known.is_function(key));
        let is_silent = |class: u16, is_own: bool| !is_own && known.classes[class as usize].shown.is_none();
        let each = |class, is_own| has_none.set(has_none.get() || is_silent(class, is_own));
        known.each_shown(key, Sym::REPR, each, |_| has_none.set(true));
        if !has_none.get() && self.can_look_different(id) {
            self.out.open_keys.insert(id);
            self.raises_with(Sym::KEY_ERROR, id);
        } else {
            self.out.open_keys.remove(&id);
        }
    }

    /// Notes that a built-in exception can get this value, and that somebody can catch it.
    fn raises_with(&mut self, name: Sym, value: ExprId) {
        let classes = &self.tree.classes[..self.tree.prelude.classes as usize];
        let class = classes.iter().position(|class| class.name.sym == name);
        if let Some(class) = class.filter(|_| self.out.known.has_exceptions) {
            let args = [Arg { name: None, value }];
            self.shown_arguments(&args);
            self.kept_arguments(class as u16, &args);
            self.shown_later(value, class as u16, &args);
        }
    }

    /// Makes sure that an exception can show its arguments later, if that makes a difference.
    pub(crate) fn shown_later(&mut self, id: ExprId, class: u16, args: &[Arg]) {
        let is_library = self.source.is_built_in(self.tree.span(id));
        let known = &self.out.known;
        if is_library || known.place_of_open(self.tree).is_some() || known.has_parts_in_text(self.tree, class) {
            return;
        }
        if args.iter().any(|arg| self.can_look_different(arg.value)) {
            // The library can do it, once the program is read again.
            self.source.need_arguments();
            self.report(Diagnostic::unsupported("an exception with such arguments is", self.tree.span(id)));
        }
    }

    fn can_look_different(&self, id: ExprId) -> bool {
        match self.tree[id] {
            // Nobody else has these.
            Expr::List(items) | Expr::Tuple(items) | Expr::Set(items) | Expr::Dict(items) => {
                self.tree.items[items.range()].iter().any(|&item| self.can_look_different(item))
            }
            _ => self.can_look_new(self.out.ty(id)),
        }
    }

    /// Whether what a value of this type looks like can change.
    fn can_look_new(&self, ty: Ty) -> bool {
        let known = &self.out.known;
        let (mut open, mut unions, mut seen) = (vec![ty], vec![], vec![]);
        while let Some(ty) = open.pop() {
            match known.sure(ty) {
                Ty::Dict(_) | Ty::Set(_) => return true,
                ty @ Ty::List(_) if !known.kind(ty).is_some_and(Kind::is_fixed) => return true,
                ty @ Ty::List(_) => open.extend(known.item(ty)),
                ty @ Ty::Union(_) => known.open_union(ty, &mut unions, &mut open),
                Ty::Class(class) => {
                    for class in known.family(class) {
                        if seen.contains(&class) {
                            continue;
                        }
                        seen.push(class);
                        match self.parts_shown(class) {
                            Some(parts) => open.extend(parts),
                            None => return true,
                        }
                    }
                }
                ty => open.extend(known.parts(ty).unwrap_or_default()),
            }
        }
        false
    }

    /// What says how an object looks that never changes itself.
    fn parts_shown(&self, class: u16) -> Option<Vec<Ty>> {
        let known = &self.out.known;
        let written = &self.tree.classes[known.as_written(class) as usize];
        let code = &known.classes[class as usize];
        let fields = || code.fields.iter().filter_map(|field| field.ty);
        if self.source.is_built_in(self.tree.name_span(written.name)) {
            // What such a class keeps in a list is only for itself.
            let inside =
                |ty: Ty| known.entry(ty).map_or(vec![known.item(ty).unwrap_or(ty)], |(key, item)| vec![key, item]);
            return match known.is_exception(class) {
                true => Some(vec![]),
                false => code.method(Sym::HASH).map(|_| fields().flat_map(inside).collect()),
            };
        }
        let is_usual = |name: Sym| {
            code.method(name).is_none_or(|function| {
                let function = &self.tree.functions[function as usize];
                function.remarks.is_hidden || self.source.is_built_in(self.tree.name_span(function.name))
            })
        };
        if !is_usual(Sym::STR) || !is_usual(Sym::REPR) {
            return None;
        }
        let is_fixed = known.is_exception(class) || written.members > 0 || code.data.is_some_and(|data| data.frozen);
        is_fixed.then(|| if known.is_exception(class) { vec![] } else { fields().collect() })
    }
}

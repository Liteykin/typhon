//! Classes with `__slots__`. Their objects only have the attributes that it names.

use crate::types::Member;
use crate::walk::Checker;
use typhon_base::Diagnostic;
use typhon_syntax::{Expr, ExprId, Sym};

impl Checker<'_, '_> {
    /// Whether the objects of a class can have an attribute with this name, as far as `__slots__`
    /// says something about it.
    pub(crate) fn has_place_for(&self, class: u16, name: Sym) -> bool {
        self.has_place(class, self.tree.symbols.name(name))
    }

    /// Whether the `__slots__` of this class names an attribute.
    pub(crate) fn is_slot(&self, class: u16, name: Sym) -> bool {
        let text = self.tree.symbols.name(name);
        self.slots(class).is_some_and(|slots| slots.contains(&text))
    }

    /// Whether they can have attributes with any name.
    pub(crate) fn has_dictionary(&self, class: u16) -> bool {
        self.has_place(class, "__dict__")
    }

    fn has_place(&self, class: u16, text: &str) -> bool {
        // One class without `__slots__` is enough for a dictionary.
        self.bases_of(class).any(|class| {
            let known = &self.out.known.classes[class as usize];
            let is_empty = known.fields.is_empty() && self.source.is_built_in(self.tree.name_span(known.name));
            !is_empty
                && self.slots(class).is_none_or(|slots| slots.iter().any(|slot| [text, "__dict__"].contains(slot)))
        })
    }

    /// The names in the `__slots__` of a class, if it has that and they are written there.
    pub(crate) fn slots(&self, class: u16) -> Option<Vec<&str>> {
        let (tree, code) = (self.tree, &self.tree.classes[class as usize]);
        if code.data.is_some_and(|data| data.slots) {
            let fields = &self.out.known.classes[class as usize].fields;
            return Some(fields.iter().map(|field| tree.name(field.name)).collect());
        }
        let mut shared = tree.shared[code.shared.range()].iter();
        let value = shared.find(|one| tree.name(one.name) == "__slots__")?.value;
        let text = |id: &ExprId| match tree[*id] {
            Expr::Str(text) => Some(&*tree.texts[text as usize]),
            _ => None,
        };
        match tree[value] {
            Expr::Tuple(items) | Expr::List(items) | Expr::Set(items) => {
                tree.items[items.range()].iter().map(text).collect()
            }
            Expr::Dict(items) => tree.items[items.range()].iter().step_by(2).map(text).collect(),
            _ => text(&value).map(|only| vec![only]),
        }
    }

    /// Reports an attribute that `__slots__` has no name for. Returns whether there was one.
    pub(crate) fn check_slots(&mut self, place: ExprId, class: u16, name: Sym) -> bool {
        let is_method = matches!(self.out.known.classes[class as usize].member(name), Some(Member::Method(_)));
        if is_method || self.has_place_for(class, name) {
            return false;
        }
        let known = &self.out.known.classes[class as usize];
        let (of, text) = (self.tree.name(known.name), self.tree.symbols.name(name));
        let (title, label, help) = match self.is_behind(name) {
            true => (
                format!("an object of `{of}` has no place to keep `{text}`"),
                "this always raises `TypeError`",
                "add `__dict__` to its `__slots__`",
            ),
            false => (
                format!("`__slots__` of `{of}` has no `{text}`"),
                "this always raises `AttributeError`",
                "add the name there",
            ),
        };
        let problem = Diagnostic::new("E0303", title, self.tree.span(place), label);
        self.report(problem.also(self.tree.name_span(known.name), "defined here").help(help));
        true
    }
}

//! What a class does when another one is based on it (`__init_subclass__`), and `super` with
//! arguments.

use super::{Parser, Result, fail};
use typhon_base::Source;

use crate::tree::*;
use crate::{Builtin, Sym};

/// A named value next to the bases of a class, as in `class Circle(Shape, sides=0):`.
pub(super) struct Given {
    pub name: Name,
    pub value: ExprId,
    /// The first expression of the value.
    pub from: u32,
}

impl Parser<'_> {
    /// Whether a class has a method from one of its bases.
    pub(super) fn bases_have(&self, class: u32, first: Option<Name>, method: Sym) -> bool {
        let tree = &self.tree;
        let others = tree.more_bases.iter().filter(|other| other.0 == class).map(|other| other.1);
        first.into_iter().chain(others).any(|base| self.class_has(base.sym, class as usize, method))
    }

    /// The same for a class and its bases. Only the first ones count, because a wrong program can
    /// have a class that is its own base.
    fn class_has(&self, class: Sym, first: usize, method: Sym) -> bool {
        let tree = &self.tree;
        let known = &tree.classes[..first.min(tree.classes.len())];
        let Some(number) = known.iter().rposition(|known| known.name.sym == class) else { return false };
        let known = &tree.classes[number];
        let own = &tree.functions[known.methods.0 as usize..known.methods.1 as usize];
        own.iter().any(|code| code.class == Some(number as u32) && code.name.sym == method)
            || self.bases_have(number as u32, known.base, method)
    }

    /// Remembers `Name[index]`, which can ask a class.
    pub(super) fn note_class_item(&mut self, item: ExprId, object: ExprId) {
        let is_asked = !self.in_type && matches!(self.tree[object], Expr::Name(_));
        if is_asked && self.source.text_of(self.file).contains("__class_getitem__") {
            self.class_items.push(item);
        }
    }

    /// `Name[index]` calls `Name.__class_getitem__(index)`, now that all classes are known.
    pub(super) fn class_items(&mut self) {
        for item in std::mem::take(&mut self.class_items) {
            let Expr::Item { object, index } = self.tree[item] else { continue };
            if matches!(self.tree[object], Expr::Name(class) if self.class_has(class, usize::MAX, Sym::CLASS_GETITEM)) {
                let start = self.tree.args.len() as u32;
                self.tree.args.extend([object, index].map(|value| Arg { name: None, value }));
                self.tree.exprs[item.index()] = Expr::Method { name: Sym::CLASS_GETITEM, args: List { start, len: 2 } };
            }
        }
    }

    /// Computes the options of a class before its body.
    pub(super) fn keep_options(&mut self, options: &mut [Given]) -> Result<()> {
        for option in options {
            option.value = self.kept_default(option.name, None, option.value, option.from)?;
        }
        Ok(())
    }

    /// Calls `value.__set_name__(class, name)` for the values of a class that was just made. The
    /// checker takes out the calls for those that have no such method.
    pub(super) fn tell_values(&mut self, class: u32, at: u32) {
        if self.in_library || !self.has_set_name {
            return;
        }
        let Class { name: owner, shared, .. } = self.tree.classes[class as usize];
        let mut all: Vec<(Name, Name)> = vec![];
        for shared in &self.tree.shared[shared.range()] {
            let is_object = shared.value != ExprId::PLACEHOLDER && self.can_be_object(shared.value);
            if shared.is_default || !is_object {
                continue;
            }
            match all.iter_mut().find(|known| known.0.sym == shared.name.sym) {
                Some(known) => known.1 = shared.target,
                None => all.push((shared.name, shared.target)),
            }
        }
        for (name, target) in all {
            let id = self.open();
            self.tree.stmt_spans[id.0 as usize].lo = at;
            let text = self.tree.full_name_in(owner, name.sym).into_owned();
            let text = self.tree.keep_text(text);
            let args = [Expr::Name(target.sym), Expr::Name(owner.sym), Expr::Str(text)];
            let args = args.map(|arg| Arg { name: None, value: self.add(arg, at) });
            let start = self.tree.args.len() as u32;
            self.tree.args.extend(args);
            let call = self.add(Expr::Method { name: Sym::SET_NAME, args: List { start, len: 3 } }, at);
            self.tree.set_names.push(call);
            self.close(id, StmtKind::Expr(call));
        }
    }

    /// Whether a value can be an object of a class of the program.
    fn can_be_object(&self, value: ExprId) -> bool {
        match self.tree[value] {
            Expr::Call { callee, .. } => callee.builtin().is_none(),
            Expr::Method { .. } | Expr::Apply(_) | Expr::Name(_) | Expr::Attribute { .. } | Expr::Item { .. } => true,
            _ => false,
        }
    }

    /// Calls the `__init_subclass__` of the bases with a class that was just made.
    pub(super) fn tell_bases(&mut self, class: u32, at: u32, options: &[Given]) -> Result<()> {
        let Class { name, base, .. } = self.tree.classes[class as usize];
        if !self.bases_have(class, base, Sym::INIT_SUBCLASS) {
            let Some(&Given { name: option, .. }) = options.first() else { return Ok(()) };
            let title = format!("no base of `{}` takes `{}`", self.tree.name(name), self.tree.name(option));
            let help = "a base can take it in a method `__init_subclass__`";
            return fail(title, self.tree.name_span(option), help);
        }
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = at;
        let itself = [self.add(Expr::Name(name.sym), at), self.add(Expr::Name(name.sym), at)];
        let object = self.call_with(Sym::of(Builtin::Super), &itself, at);
        let values: Vec<ExprId> = options.iter().map(|option| self.value_again(option.value)).collect();
        let start = self.tree.args.len() as u32;
        self.tree.args.push(Arg { name: None, value: object });
        let given = options.iter().zip(values).map(|(option, value)| Arg { name: Some(option.name), value });
        self.tree.args.extend(given);
        let args = List { start, len: options.len() as u32 + 1 };
        let call = self.add(Expr::Method { name: Sym::INIT_SUBCLASS, args }, at);
        self.close(id, StmtKind::Expr(call));
        Ok(())
    }

    /// `super(Name, self)` in a method of this class is a longer way to write `super()`.
    pub(super) fn short_super(&mut self, args: List) -> List {
        let [Arg { name: None, value: class }, Arg { name: None, value: object }] = self.tree.args[args.range()] else {
            return args;
        };
        let is_name = |id: ExprId, sym: Option<Sym>| matches!(self.tree[id], Expr::Name(name) if Some(name) == sym);
        let own = self.own_object.filter(|_| !self.in_inner).map(|own| own.name);
        if !is_name(class, self.class_name) || !is_name(object, own) {
            return args;
        }
        self.tree.exprs[class.index()] = Expr::NoneValue;
        self.tree.exprs[object.index()] = Expr::NoneValue;
        List { len: 0, ..args }
    }

    /// `super().__init_subclass__(...)` where no base has one, so that it comes from `object`.
    pub(super) fn init_subclass_of_object(&mut self, object: ExprId, args: List, lo: u32) -> Result<Option<ExprId>> {
        let is_super = matches!(self.tree[object], Expr::Call { callee, args } if callee == Sym::of(Builtin::Super) && args.len == 0);
        let (Some(class), Some(own), true) = (self.class, self.own_object, is_super) else { return Ok(None) };
        if self.bases_have(class, self.base, Sym::INIT_SUBCLASS) {
            return Ok(None);
        }
        self.library_file(Source::FUNCTIONS)?;
        let callee = self.of_library(Source::FUNCTIONS, "_init_subclass");
        let itself = self.add(Expr::Name(own.name), lo);
        let name = self.add(Expr::Attribute { object: itself, name: Sym::DUNDER_NAME }, lo);
        self.tree.exprs[object.index()] = Expr::NoneValue;
        self.tree.args[args.start as usize].value = name;
        Ok(Some(self.add(Expr::Call { callee, args }, lo)))
    }
}

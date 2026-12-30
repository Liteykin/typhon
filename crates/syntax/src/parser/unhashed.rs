//! Classes without a hash. Python takes it away with `__hash__ = None`, and from a class that has
//! its own `__eq__` and no `__hash__`. Whoever only knows a base of it can still ask.

use super::*;

impl Parser<'_> {
    /// `__hash__ = None` in the body of a class, from the value on.
    pub(super) fn takes_hash(&mut self, name: Name, ty: Option<ExprId>) -> Result<bool> {
        let is_end = matches!(self.ahead.kind, Kind::Newline | Kind::Semicolon | Kind::End);
        let is_none = |ty: ExprId| matches!(self.tree[ty], Expr::NoneValue);
        if name.sym != Sym::HASH || !self.is(Kind::NoneValue) || !is_end || !ty.is_none_or(is_none) {
            return Ok(false);
        }
        self.advance();
        self.unhashed = true;
        self.end_of_member()?;
        Ok(true)
    }

    /// Adds a `__hash__` that raises what Python does. `first` is the first method of the class, and
    /// `is_changing` tells that it is a data class whose objects are equal but can change.
    pub(super) fn end_hash(&mut self, class: Name, first: u32, has_base: bool, is_changing: bool) -> Result<()> {
        let own = &self.tree.functions[first as usize..];
        let has = |name: Sym| own.iter().any(|function| function.class == self.class && function.name.sym == name);
        let is_lost = has_base && (has(Sym::EQ) || is_changing);
        if !(std::mem::take(&mut self.unhashed) || is_lost) || has(Sym::HASH) || self.in_library || self.in_protocol {
            return Ok(());
        }
        self.write_no_hash(class, self.tree.name_of_class(class).to_string())
    }

    /// The first type among these whose values have no hash, because they can change.
    pub(super) fn without_hash(&self, mut types: impl Iterator<Item = ExprId>) -> Option<&'static str> {
        types.find_map(|ty| {
            let name = if let Expr::Item { object, .. } = self.tree[ty] { object } else { ty };
            let Expr::Name(name) = self.tree[name] else { return None };
            [Builtin::List, Builtin::Dict, Builtin::Set, Builtin::ByteArray]
                .into_iter()
                .find(|&builtin| name == Sym::of(builtin))
                .map(Builtin::name)
        })
    }

    /// A `__hash__` that raises what Python does for a value of the type `what`.
    pub(super) fn write_no_hash(&mut self, class: Name, what: String) -> Result<()> {
        self.need_prelude()?;
        let at = class.at;
        let made = self.start_made(Sym::HASH, at);
        let itself = Name { sym: self.tree.symbols.fresh("self"), at };
        let param = Param { name: itself, ty: None, default: None, given: Given::ByPlaceOrName };
        let returns = self.add(Expr::Name(Sym::of(Builtin::Int)), at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let text = self.text(format!("unhashable type: '{what}'").into(), at);
        let error = self.call_with(Sym::TYPE_ERROR, &[text], at);
        self.close(id, StmtKind::Raise { value: Some(error), cause: None });
        self.tree.stmt_spans[id.0 as usize] = self.tree.name_span(class);
        let number = made.number as usize;
        self.end_made(made, &[param], returns, exprs, Some(MethodKind::Object));
        self.tree.functions[number].remarks.is_unhashed = true;
        Ok(())
    }
}

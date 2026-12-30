//! The class of `None`: `NoneType` from `types`, `type(None)`, and `int | None` in `isinstance`.
//!
//! `isinstance(x, (int, NoneType))` is `x is None or isinstance(x, int)`, so nothing after the
//! parser has to know that class.

use super::*;

impl Parser<'_> {
    /// Reads the test for a call of `isinstance` whose classes have the one of `None` among them,
    /// or another one that `None` belongs to, as `has_none` says.
    pub(super) fn none_or_instance(&mut self, args: List, mut has_none: bool, lo: u32) -> Result<Option<ExprId>> {
        let [Arg { value, name: None }, Arg { value: classes, name: None }] = self.tree.args[args.range()] else {
            return Ok(None);
        };
        let mut others = vec![];
        if !self.split_classes(classes, &mut others, &mut has_none) || !has_none {
            return Ok(None);
        }
        if let Expr::NoneValue = self.tree[value] {
            others.clear();
        }
        let span = self.tree.span(value);
        let others: Vec<(Expr, Span)> = others.iter().map(|&id| (self.tree[id], self.tree.span(id))).collect();
        // The classes come again after the first test.
        let first = self.tree.first_of(classes);
        self.tree.exprs.truncate(first);
        self.tree.expr_spans.truncate(first);
        // Something that is computed here gets a name for the second test.
        let kept = (!others.is_empty() && !self.is_path(value)).then(|| self.named_here(value));
        let none = self.add(Expr::NoneValue, span.lo);
        let is_none = self.add(Expr::Compare(CompareOp::Is, kept.map_or(value, |kept| kept.0), none), lo);
        if others.is_empty() {
            return Ok(Some(is_none));
        }
        let again = match kept {
            Some((_, name)) => self.add(Expr::Name(name), span.lo),
            None => self.path_again(value),
        };
        let from = self.items.len();
        for (class, span) in others {
            let id = self.add(class, span.lo);
            self.tree.expr_spans[id.index()] = span;
            self.items.push(id);
        }
        let mut class = self.items[from];
        if self.items.len() - from > 1 {
            let all = finish(from, &mut self.items, &mut self.tree.items);
            class = self.add(Expr::Tuple(all), span.hi);
        }
        self.items.truncate(from);
        let test = self.call_with(Sym::of(Builtin::IsInstance), &[again, class], lo);
        self.guard((again, test), is_none, false);
        self.items.extend([is_none, test]);
        let tests = finish(from, &mut self.items, &mut self.tree.items);
        Ok(Some(self.add(Expr::Or(tests), lo)))
    }

    /// `(value := ...)` with a name that nobody else uses. Returns that and the name.
    fn named_here(&mut self, value: ExprId) -> (ExprId, Sym) {
        let span = self.tree.span(value);
        let target = Name { sym: self.tree.symbols.fresh("value"), at: span.lo };
        let id = self.add(Expr::SetName { target, value }, span.lo);
        self.tree.named.push(id);
        let around = self.open();
        self.close(around, StmtKind::Named { target, value });
        self.tree.stmt_spans[around.0 as usize] = span;
        (id, target.sym)
    }

    /// Finds the classes in `(int, NoneType)` or `int | None`. Returns whether all are names.
    fn split_classes(&self, id: ExprId, others: &mut Vec<ExprId>, has_none: &mut bool) -> bool {
        match self.tree[id] {
            Expr::Tuple(items) => {
                self.tree.items[items.range()].iter().all(|&item| self.split_classes(item, others, has_none))
            }
            Expr::Binary(BinaryOp::Or, left, right) => [left, right].iter().all(|&side| {
                let is_none = matches!(self.tree[side], Expr::NoneValue);
                *has_none |= is_none;
                is_none || self.split_classes(side, others, has_none)
            }),
            _ if self.is_class_of_none(id) => {
                *has_none = true;
                true
            }
            Expr::Name(_) => {
                others.push(id);
                true
            }
            _ => false,
        }
    }

    /// Whether this is `NoneType` or `type(None)`.
    fn is_class_of_none(&self, id: ExprId) -> bool {
        match self.tree[id] {
            Expr::Name(name) => self.helper(name) == Some(Helper::Nothing),
            Expr::Call { callee: Sym::TYPE, args } => {
                matches!(self.tree.args[args.range()], [Arg { value, name: None }] if matches!(self.tree[value], Expr::NoneValue))
            }
            _ => false,
        }
    }

    /// Reads a name, or attributes of one, for the second time.
    fn path_again(&mut self, path: ExprId) -> ExprId {
        let span = self.tree.span(path);
        let expr = match self.tree[path] {
            Expr::Attribute { object, name } => {
                self.read_twice.push((name, span));
                Expr::Attribute { object: self.path_again(object), name }
            }
            expr => expr,
        };
        let id = self.add(expr, span.lo);
        self.tree.expr_spans[id.index()] = span;
        id
    }

    /// An attribute that is read twice can't be a property, which could do something each time.
    pub(super) fn check_read_twice(&self) -> Result<()> {
        for &(name, span) in &self.read_twice {
            if self.tree.functions.iter().any(|f| f.kind == MethodKind::Property && f.name.sym == name) {
                let what = "asking whether a property is `None` with `isinstance` is";
                return Err(Box::new(Diagnostic::unsupported(what, span).help("give its value a name first")));
            }
        }
        Ok(())
    }
}

//! `WeakMethod(object.method)`, which keeps the object and the method apart. The object can go away,
//! so what the library gets is the object itself and a function that finds the method again.

use super::*;

impl Parser<'_> {
    /// The arguments of a call, changed if it is one of `WeakMethod`.
    pub(super) fn weak_call(&mut self, callee: Token, args: List) -> Result<List> {
        if self.in_library || !self.is_from(callee.sym, "weakref", "WeakMethod") {
            return Ok(args);
        }
        let given = self.tree.args[args.range()].to_vec();
        let method = given.first().filter(|arg| arg.name.is_none_or(|name| self.tree.name(name) == "meth"));
        let Some(&Arg { value: method, .. }) = method else { return Ok(args) };
        let Expr::Attribute { object, name } = self.tree[method] else {
            let problem = Diagnostic::unsupported("a weak reference to this is", self.tree.span(method));
            return Err(Box::new(problem.help("write `WeakMethod(object.method)`")));
        };
        self.tree.exprs[method.index()] = Expr::Skip(ExprId::new(method.index() + 1));
        let at = self.tree.expr_spans[method.index()];
        let read = self.small_function(
            |this, params| {
                let name = Name { sym: this.tree.symbols.fresh("object"), at: at.lo };
                params.push(Param { name, ty: None, default: None, given: Given::ByPlace });
                Ok(())
            },
            |this, params| {
                let object = this.add(Expr::Name(params[1].name.sym), at.lo);
                let method = this.add(Expr::Attribute { object, name }, at.lo);
                this.tree.expr_spans[method.index()] = at;
                this.tree.weak_methods.push(method);
                Ok(method)
            },
        )?;
        let text = self.tree.symbols.name(name);
        let text = self.text(Cow::Borrowed(text), at.lo);
        let named = |this: &mut Self, name: &'static str| Name { sym: this.tree.symbols.known(name), at: callee.lo };
        let start = self.tree.args.len() as u32;
        self.tree.args.push(Arg { value: object, ..given[0] });
        self.tree.args.extend(&given[1..]);
        for (name, value) in [("read", read), ("name", text)] {
            let name = Some(named(self, name));
            self.tree.args.push(Arg { name, value });
        }
        Ok(List { start, len: args.len + 2 })
    }
}

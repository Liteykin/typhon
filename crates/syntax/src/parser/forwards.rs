//! `@above` for a method. Its code becomes a function `f` of the module, and what the decorator
//! makes of that is a variable `v`. The class gets a method that nobody wrote: `def f(self, a):
//! return v(self, a)`. So classes below can replace it like any other. If the decorator makes a
//! descriptor, the class has just that: `f = above(f)`.

use super::*;

/// What is left to do after the class: `v = above(f)`.
pub(super) struct Forwarded {
    pub target: Name,
    pub function: Name,
    pub wrappers: Vec<Span>,
}

impl Parser<'_> {
    /// Moves the method with this number out of its class.
    pub(super) fn forward(&mut self, number: u32, wrappers: Vec<Span>) -> Result<()> {
        let code = self.tree.functions[number as usize];
        let is_first = matches!(code.name.sym, Sym::DUNDER_INIT | Sym::EXIT) || code.remarks.is_abstract;
        if is_first || code.generic.is_some() || code.yields || matches!(code.kind, MethodKind::Class) {
            return unsupported("a decorator for this kind of method is", wrappers[0]);
        }
        if !self.type_params.is_empty() {
            return unsupported("a decorator in a generic class is", wrappers[0]);
        }
        let at = code.name.at;
        let mut params = self.tree.params(&code).to_vec();
        let [function, target] = self.leaves_class(&code, number, wrappers[0])?;
        if self.makes_descriptor(wrappers[0]) {
            return self.has_descriptor(code.name, (function, target), &wrappers);
        }

        let made = self.start_made(code.name.sym, at);
        let exprs = self.tree.exprs.len() as u32;
        let list = self.passes_params(&mut params, at);
        let value = self.add(Expr::Call { callee: target.sym, args: list }, at);
        let id = self.open();
        self.close(id, StmtKind::Return(Some(value)));
        let number_of_made = made.number;
        self.end_made(made, &params, value, exprs, Some(code.kind));
        let method = &mut self.tree.functions[number_of_made as usize];
        (method.returns, method.header) = (code.returns, code.header);
        method.remarks = Remarks { is_hidden: true, forwards: Some(number), ..code.remarks };
        self.tree.forwarding.push(code.name);
        self.forwarded.push(Forwarded { target, function, wrappers });
        Ok(())
    }

    /// Makes a function of the module out of a method. Returns names for it and for what its
    /// decorators make of it.
    fn leaves_class(&mut self, code: &Function, number: u32, above: Span) -> Result<[Name; 2]> {
        let Some(class) = self.class_name else { unreachable!("only methods get here") };
        let names = [(); 2].map(|()| self.tree.symbols.fresh(self.tree.name(code.name)));
        if code.kind != MethodKind::Static {
            let Some(object) = self.tree.params(code).first().filter(|object| object.ty.is_none()).copied() else {
                return unsupported("a decorator for a method like this is", above);
            };
            let ty = Some(self.add(Expr::Name(class), object.name.at));
            self.tree.params[code.params.start as usize].ty = ty;
        }
        let [function, target] = names.map(|sym| Name { sym, at: code.name.at });
        let moved = &mut self.tree.functions[number as usize];
        (moved.name, moved.class, moved.kind) = (function, None, MethodKind::Object);
        Ok([function, target])
    }

    /// Whether a decorator is a class whose objects are descriptors.
    fn makes_descriptor(&mut self, above: Span) -> bool {
        let after = (self.tok, self.ahead, self.last);
        let place = self.lexer.enter(above.lo, above.hi);
        self.refill();
        let module = self.files[self.file].modules.get(&self.tok.sym).copied().filter(|_| self.ahead.kind == Kind::Dot);
        let name = match module {
            Some(file) => {
                self.advance();
                self.advance();
                self.meaning_in(file, self.tok.sym)
            }
            None => self.meaning(self.tok.sym),
        };
        self.lexer.leave(place);
        (self.tok, self.ahead, self.last) = after;
        let class_of = |name: Sym| self.tree.classes.iter().rfind(|class| class.name.sym == name);
        std::iter::successors(class_of(name), |class| class_of(class.base?.sym)).any(|class| {
            let methods = &self.tree.functions[class.methods.0 as usize..class.methods.1 as usize];
            methods.iter().any(|code| code.class.is_some() && code.name.sym == Sym::GET)
        })
    }

    /// Gives the class what the decorators made as a value that all of its objects share.
    fn has_descriptor(&mut self, name: Name, (function, target): (Name, Name), wrappers: &[Span]) -> Result<()> {
        let from = self.tree.exprs.len() as u32;
        let value = self.wrapped(target, function, wrappers)?;
        self.tree.shared.push(Shared { is_default: false, name, target, ty: None, value, is_tuple: false, from });
        self.show_variable(name.sym, target.sym);
        Ok(())
    }

    /// The arguments of a function that passes on all that it gets. Its parameters get symbols of
    /// their own.
    pub(super) fn passes_params(&mut self, params: &mut [Param], at: u32) -> List {
        let mut args = vec![];
        for param in params {
            param.name.sym = self.tree.symbols.fresh(self.tree.name(param.name));
            let mut value = self.add(Expr::Name(param.name.sym), at);
            if param.given == Given::Rest {
                value = self.add(Expr::Spread(value), at);
            }
            let name = match param.given {
                Given::ByName => Some(param.name),
                Given::Others => Some(Name { sym: Sym::OTHERS, at }),
                _ => None,
            };
            args.push(Arg { name, value });
        }
        let list = List { start: self.tree.args.len() as u32, len: args.len() as u32 };
        self.tree.args.extend(args);
        list
    }

    /// Applies the decorators, now that the class is there.
    pub(super) fn end_forwarded(&mut self) -> Result<()> {
        for Forwarded { target, function, wrappers } in std::mem::take(&mut self.forwarded) {
            self.wrapped(target, function, &wrappers)?;
        }
        Ok(())
    }
}

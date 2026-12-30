//! `print_exception(type(error), error, trace)` and the like. The class says nothing that the
//! exception doesn't, so the functions for these only get the other two.

use super::*;

/// The functions of `traceback` that take an exception, and those for three parts of one.
const FUNCTIONS: [(&str, &str); 2] = [("format_exception", "_format_of_three"), ("print_exception", "_print_of_three")];

impl<'a> Parser<'a> {
    /// A call of one of these functions, with what it means.
    pub(super) fn traced_call(&mut self, callee: Token, mut args: List) -> Result<(Token, List)> {
        if self.in_library || args.len == 0 {
            return Ok((callee, args));
        }
        let written = self.tree.symbols.name(callee.sym);
        let Some(&(name, other)) = FUNCTIONS.iter().find(|(name, _)| *name == written) else {
            return Ok((callee, args));
        };
        let Some(file) = self.source.module("traceback").filter(|_| self.is_from(callee.sym, "traceback", name)) else {
            return Ok((callee, args));
        };
        let first = self.tree.args[args.start as usize];
        if let Expr::Spread(value) = self.tree[first.value]
            && let Expr::Call { callee: info, args: List { len: 0, .. } } = self.tree[value]
            && self.is_from(info, "sys", "exc_info")
        {
            let system = self.source.module("sys").expect("its function was found there");
            self.need_part("exception")?;
            let exception = self.of_library(system, "exception");
            self.tree.exprs[value.index()] = Expr::Call { callee: exception, args: List { start: 0, len: 0 } };
            self.tree.args[args.start as usize].value = value;
            return Ok((callee, args));
        }
        let is_part = |arg: &Arg| arg.name.is_none_or(|name| ["value", "tb"].contains(&self.tree.name(name)));
        if first.name.is_some() || !self.tree.args[args.range()][1..].iter().any(is_part) {
            return Ok((callee, args));
        }
        let class = match self.tree[first.value] {
            Expr::Call { callee: Sym::TYPE, args } if args.len == 1 => self.tree.args[args.start as usize].value,
            Expr::Attribute { object, name } if name == Sym::DUNDER_CLASS => object,
            _ => first.value,
        };
        if !matches!(self.tree[class], Expr::Name(_) | Expr::NoneValue) {
            let problem = Diagnostic::unsupported("this as the class of an exception is", self.tree.span(first.value));
            return Err(Box::new(problem.help(format!("`{name}(error)` shows an exception with everything it has"))));
        }
        self.need_part(other)?;
        args = List { start: args.start + 1, len: args.len - 1 };
        Ok((Token { sym: self.of_library(file, other), ..callee }, args))
    }

    /// Makes sure that a part of the library is read that no text mentions.
    fn need_part(&mut self, name: &'static str) -> Result<()> {
        let used = Used::Part(name);
        if self.used.contains(&used) { Ok(()) } else { self.need_used(used) }
    }
}

//! `zip(*rows)`, which turns rows into columns.
//!
//! How many there are is only known when it runs, so this is a function of the library instead of
//! Python's `zip`. For `a, b = zip(*pairs)`, it is another one, since the columns of pairs can
//! have different types.

use super::*;

impl<'a> Parser<'a> {
    /// Turns a call of `zip` with nothing but `*rows` into one for the library.
    pub(super) fn zip_of_rows(&mut self, callee: Token, args: List) -> Result<Option<Expr>> {
        let [Arg { name: None, value }] = self.tree.args[args.range()] else { return Ok(None) };
        let Expr::Spread(rows) = self.tree[value] else { return Ok(None) };
        if self.in_library || !self.is_pythons(callee) {
            return Ok(None);
        }
        self.library_file(Source::FUNCTIONS)?;
        self.tree.exprs[value.index()] = Expr::Skip(ExprId::new(value.index() + 1));
        self.tree.args[args.start as usize].value = rows;
        Ok(Some(Expr::Call { callee: self.of_library(Source::FUNCTIONS, "_zip_rows"), args }))
    }

    /// Turns `zip(..., strict=True)` into a call of the library. Without it, Python stops at the
    /// end of the shortest one, which is what `strict=False` says too.
    pub(super) fn strict_zip(&mut self, callee: Token, args: List) -> Result<Option<Expr>> {
        let is_strict = |arg: &Arg| arg.name.is_some_and(|name| self.tree.symbols.name(name.sym) == "strict");
        let Some((&Arg { value, .. }, others)) =
            self.tree.args[args.range()].split_last().filter(|(last, _)| is_strict(last))
        else {
            return Ok(None);
        };
        let Expr::Bool(is_on) = self.tree[value] else {
            let what = "`strict` with anything but `True` or `False` is";
            return Err(Diagnostic::unsupported(what, self.tree.span(value)).into());
        };
        let count = others.len();
        if self.in_library || !self.is_pythons(callee) {
            return Ok(None);
        }
        let args = List { len: args.len - 1, ..args };
        self.tree.exprs[value.index()] = Expr::Skip(ExprId::new(value.index() + 1));
        if !is_on || count < 2 {
            let rows = if is_on { None } else { self.zip_of_rows(callee, args)? };
            return Ok(rows.or(Some(Expr::Call { callee: callee.sym, args })));
        }
        self.library_file(Source::FUNCTIONS)?;
        Ok(Some(Expr::Call { callee: self.of_library(Source::FUNCTIONS, "_zip_strict"), args }))
    }

    /// The value of `a, b = zip(*pairs)` and `a, b = map(list, zip(*pairs))`.
    pub(super) fn unzip(&mut self, value: ExprId) {
        let (call, name) = match self.tree[value] {
            Expr::Comprehension { each, test: None, item, .. } => match (self.tree[each], self.tree[item]) {
                (Expr::Each { items, .. }, Expr::Call { callee, .. }) if callee == Sym::of(Builtin::List) => {
                    (items, "_unzip_lists")
                }
                _ => return,
            },
            _ => (value, "_unzip"),
        };
        let Expr::Call { callee, args } = self.tree[call] else { return };
        if self.tree.symbols.name(callee) != "zip" || callee != self.of_library(Source::FUNCTIONS, "_zip_rows") {
            return;
        }
        let callee = self.of_library(Source::FUNCTIONS, name);
        if call != value {
            // The `*` comes right after the rows, and nobody needs anything from there on.
            let rows = self.tree.args[args.start as usize].value;
            self.tree.exprs[rows.index() + 1] = Expr::Skip(value);
        }
        self.tree.exprs[value.index()] = Expr::Call { callee, args };
    }

    pub(super) fn of_library(&mut self, file: usize, name: &'a str) -> Sym {
        let name = self.tree.symbols.known(name);
        self.meaning_in(file, name)
    }
}

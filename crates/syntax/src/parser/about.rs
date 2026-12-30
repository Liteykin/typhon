//! What a program asks its classes, functions and modules about themselves: `f.__name__`,
//! `C.__doc__` and `module.__file__`.

use super::*;
use crate::about::{Detail, without_margin};
use crate::texts::Reader;
use crate::variables::Owners;

/// A function that nobody has used yet, because its `def` just ended.
#[derive(Clone, Copy)]
pub(super) struct LastFunction {
    pub name: Name,
    pub number: u32,
    /// The statement that gives a variable the function, if it is one inside of other code.
    pub made: Option<StmtId>,
    /// The variables that have what it got from another function.
    pub given: [Option<Name>; 4],
    /// The next statement.
    pub next: StmtId,
}

impl Parser<'_> {
    /// Keeps the text that a class or a function starts with, for its `__doc__`. `first` is the
    /// first statement in it.
    pub(super) fn note_doc(&mut self, name: Name, first: StmtId) {
        if self.in_library {
            return;
        }
        if let Some(&Stmt { kind: StmtKind::Expr(value), .. }) = self.tree.stmts.get(first.0 as usize)
            && let Expr::Str(text) = self.tree[value]
            && self.is_written_out(value)
        {
            self.tree.docs.push((name, text));
        }
    }

    /// Whether a text stands there as it is. `f"..."` and `__file__` are none.
    fn is_written_out(&self, text: ExprId) -> bool {
        let start = self.source.snippet(self.tree.span(text)).trim_start_matches(['(', ' ', '\t', '\r', '\n']);
        let prefix = start.split(['"', '\'']).next().unwrap_or_default();
        prefix.len() < 2 && prefix.chars().all(|letter| "rRuU".contains(letter))
    }

    /// `@wraps(object)`: what the function gets from the other one. `id` is the statement for the
    /// first of them.
    pub(super) fn names_of_wrapped(&mut self, id: StmtId, object: ExprId, lo: u32) -> Result<[Option<Name>; 4]> {
        let mut id = Some(id);
        let mut names = [None; 4];
        for (what, name) in Detail::ALL.into_iter().zip(&mut names) {
            if what != Detail::Name && !self.mentions(self.tree.symbols.name(what.sym())) {
                continue;
            }
            let id = id.take().unwrap_or_else(|| self.open());
            // Each of them needs an expression of its own.
            let object = if what == Detail::Name { object } else { self.same_again(object, lo)? };
            let value = self.add(Expr::Attribute { object, name: what.sym() }, lo);
            let text = self.tree.symbols.name(what.sym());
            let target = Name { sym: self.tree.symbols.fresh(text), at: lo };
            self.close(id, StmtKind::Assign { target, value });
            *name = Some(target);
        }
        Ok(names)
    }

    /// The same name again.
    fn same_again(&mut self, object: ExprId, lo: u32) -> Result<ExprId> {
        match self.tree[object] {
            Expr::Name(sym) => Ok(self.add(Expr::Name(sym), lo)),
            _ => unsupported(
                "`__doc__`, `__module__` or `__qualname__` next to a `wraps` like this is",
                self.tree.span(object),
            ),
        }
    }

    /// Gives the variable of an inner function its value.
    pub(super) fn set_function(&mut self, name: Name, value: ExprId, header: Span) -> StmtId {
        self.tree.expr_spans[value.index()] = self.tree.name_span(name);
        let set = self.open();
        self.close(set, StmtKind::Assign { target: name, value });
        self.tree.stmt_spans[set.0 as usize] = header;
        set
    }

    /// Whether `place = value` is `function.__name__ = value` or the like right after the `def`.
    pub(super) fn sets_detail(&self, place: ExprId) -> Option<Detail> {
        let Expr::Attribute { object, name } = self.tree[place] else { return None };
        let what = Detail::named(name)?;
        let last = self.last_function.filter(|last| last.next == self.next_stmt())?;
        matches!(self.tree[object], Expr::Name(sym) if sym == last.name.sym).then_some(what)
    }

    /// `function.__name__ = value` right after the `def`. That works like `@wraps`: a variable has
    /// the value, and an inner function is only made after it.
    pub(super) fn set_detail(&mut self, place: ExprId, what: Detail, lo: u32) -> Result<()> {
        let mut last = self.last_function.take().expect("it was just there");
        for id in self.tree.first_of(place)..=place.index() {
            self.tree.exprs[id] = Expr::NoneValue;
        }
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = lo;
        self.advance();
        let ty = self.type_of_detail(what, lo);
        let from = self.tree.exprs.len();
        let value = self.right_side()?;
        let is_itself = |expr: &Expr| matches!(*expr, Expr::Name(sym) if sym == last.name.sym);
        if self.is(Kind::Assign) || self.tree.exprs[from..].iter().any(is_itself) {
            let what = format!("setting `{}` of a function like this is", self.tree.symbols.name(what.sym()));
            return unsupported(&what, Span::new(lo, self.last));
        }
        let text = self.tree.symbols.name(what.sym());
        let target = Name { sym: self.tree.symbols.fresh(text), at: lo };
        self.close(id, StmtKind::Declare { target, ty, value: Some(value) });
        last.given[what as usize] = Some(target);
        let renamed = match last.made {
            None => Some(target.sym),
            Some(_) => Some(self.tree.symbols.fresh(text)),
        };
        self.tree.functions[last.number as usize].remarks.renamed[what as usize] = renamed;
        if let Some(made) = last.made {
            let header = self.tree.stmt_spans[made.0 as usize];
            self.tree.stmts[made.0 as usize].kind = StmtKind::Pass;
            let start = self.add(Expr::Skip(ExprId::PLACEHOLDER), lo);
            let defaults = self.defaults.len();
            for name in last.given.into_iter().flatten() {
                self.take_along_value(name);
            }
            let value = self.closure(start, last.number, defaults);
            last.made = Some(self.set_function(last.name, value, header));
        }
        last.next = self.next_stmt();
        self.last_function = Some(last);
        Ok(())
    }

    /// `str`, or `str | None` for a `__doc__`.
    fn type_of_detail(&mut self, what: Detail, at: u32) -> ExprId {
        let text = self.add(Expr::Name(Sym::of(Builtin::Str)), at);
        if what != Detail::Doc {
            return text;
        }
        let none = self.add(Expr::NoneValue, at);
        self.add(Expr::Binary(BinaryOp::Or, text, none), at)
    }

    /// Lets the function that is made next keep the value of a variable.
    pub(super) fn take_along_value(&mut self, name: Name) {
        let from = ExprId::new(self.tree.exprs.len());
        let value = self.add(Expr::Name(name.sym), name.at);
        self.defaults.extend([from, value]);
    }

    /// What is known about the class of a value, if `object` is `type(value)`.
    pub(super) fn about_type(&mut self, object: ExprId, what: Detail, lo: u32) -> Option<ExprId> {
        let Expr::Call { callee: Sym::TYPE, args: List { start, len: 1 } } = self.tree[object] else { return None };
        let callee = Sym::of(Builtin::Named);
        if what == Detail::Name {
            self.tree.exprs[object.index()] = Expr::Call { callee, args: List { start, len: 1 } };
            self.tree.expr_spans[object.index()].hi = self.last;
            return Some(object);
        }
        let value = self.tree.args[start as usize].value;
        self.tree.exprs[object.index()] = what.as_number();
        Some(self.call_with(callee, &[value, object], lo))
    }

    /// `__class__` in a method: the class that it is written in.
    pub(super) fn class_around(&mut self, name: Token) -> Result<Option<ExprId>> {
        let Some(class) = self.class_name.filter(|_| self.in_function && !self.in_library) else { return Ok(None) };
        let text = self.tree.symbols.name(class);
        if let Some(reader) = Reader::new(self.source, self.file) {
            let at = reader.words.partition_point(|word| word.lo < name.lo);
            if Owners::new(&reader).has_own(at, text) {
                let what = format!("`__class__` in a function that has a variable `{text}` is");
                return unsupported(&what, Span::new(name.lo, name.hi));
            }
        }
        Ok(Some(self.add(Expr::Name(class), name.lo)))
    }

    /// `module.__name__`, `module.__doc__` and `module.__file__`
    pub(super) fn about_module(&mut self, name: Token) -> Result<Option<ExprId>> {
        let what = self.ahead.sym;
        if !self.is(Kind::Dot)
            || self.ahead.kind != Kind::Name
            || !matches!(what, Sym::DUNDER_NAME | Sym::DUNDER_DOC | Sym::DUNDER_FILE)
        {
            return Ok(None);
        }
        let known = &self.files[self.file];
        let Some(&file) = known.modules.get(&name.sym).filter(|_| !known.hidden.contains(&name.sym)) else {
            return Ok(None);
        };
        self.advance();
        self.advance();
        if Source::is_library(file) && what != Sym::DUNDER_NAME {
            let what = format!("`{}` of a module of Python is", self.tree.symbols.name(what));
            return unsupported(&what, Span::new(name.lo, self.last));
        }
        self.about_file(file, what, name.lo).map(Some)
    }

    /// `__name__`, `__file__` or the `__doc__` of a file: the text at its start.
    pub(super) fn about_file(&mut self, file: usize, name: Sym, lo: u32) -> Result<ExprId> {
        let text = match name {
            Sym::DUNDER_NAME => match &self.source.files()[file].module[..] {
                "" => "__main__".into(),
                "os.path" => "posixpath".into(),
                module => module.into(),
            },
            Sym::DUNDER_FILE => self.source.full_path(file),
            _ => {
                let mut lexer = Lexer::new(self.source, file);
                let mut token = lexer.next(&mut self.tree.symbols);
                let mut text = Cow::Borrowed("");
                if token.kind != Kind::Str {
                    return Ok(self.add(Expr::NoneValue, lo));
                }
                while token.kind == Kind::Str {
                    append(&mut text, lexer.text_value(token)?);
                    token = lexer.next(&mut self.tree.symbols);
                }
                without_margin(&text)
            }
        };
        self.tree.texts.push(text.into());
        Ok(self.add(Expr::Str(self.tree.texts.len() as u32 - 1), lo))
    }
}

//! `except*`, as ordinary statements and an object of the library that remembers what is left.
//!
//! ```python
//! except BaseException as error:
//!     star = _Star(error)
//!     while star.goes_on():                       # these are there for each `except*`
//!         if isinstance(star.error(), ValueError):
//!             star.takes()
//!     if star.splits():
//!         try:
//!             if star.is_alone:
//!                 raise _anew(star.errors())
//!             raise _again(star.errors())
//!         except ExceptionGroup as group:         # or both with `part` and `BaseExceptionGroup`
//!             try:
//!                 ...
//!             except BaseException as error:
//!                 star.adds(error)
//!     if star.ends():
//!         raise _again(star.result)
//! ```
//!
//! So a handler sees its part of the group as the exception that it handles, like any other.

use super::{Parser, Result, fail, unsupported};
use crate::token::Kind;
use crate::tree::{Class, Expr, ExprId, Given, Name, Param, StmtId, StmtKind};
use crate::{Builtin, Sym};
use typhon_base::{Diagnostic, Source, Span};

/// Where all of this comes from.
const FILE: usize = Source::FUNCTIONS;

impl Parser<'_> {
    /// All handlers of a `try` with `except*`.
    pub(super) fn star_handlers(&mut self) -> Result<()> {
        self.library_file(FILE)?;
        let at = self.span();
        let handler = self.open();
        let any = self.name_at(Sym::BASE_EXCEPTION, at);
        let error = Name { sym: self.tree.symbols.fresh("the exception"), at: at.lo };
        let star = Name { sym: self.tree.symbols.fresh("the rest"), at: at.lo };
        let id = self.open();
        let value = self.name_at(error.sym, at);
        let value = self.library_call("_Star", value, at);
        self.close_at(id, StmtKind::Assign { target: star, value }, at);
        let mut are_errors = true;
        while self.is(Kind::Except) {
            if self.ahead.kind != Kind::Star {
                return fail("a `try` has either `except` or `except*`", self.span(), "the ones above have a `*`");
            }
            are_errors &= self.star_handler(star)?;
        }
        if are_errors {
            // Then it leaves exits alone, and also works around a `yield`.
            self.tree.exprs[any.index()] = Expr::Name(Sym::EXCEPTION);
        }
        let id = self.open();
        let test = self.ask(star, "ends", None, at);
        let result = self.of_star(star, "result", at);
        self.raise_as_it_is("_again", result, at);
        self.close_at(id, StmtKind::If { test, other: self.next_stmt() }, at);
        self.close_at(handler, StmtKind::Except { classes: Some(any), name: Some(error) }, at);
        Ok(())
    }

    /// `except* ValueError as group:` and its block. Returns whether it is surely only for what
    /// `except Exception` handles too.
    fn star_handler(&mut self, star: Name) -> Result<bool> {
        let word = self.advance();
        let at = Span::new(word.lo, self.advance().hi);
        if self.is(Kind::Colon) {
            return fail("`except*` needs the class of an exception", at, "");
        }
        let (id, from) = (self.open(), self.tree.exprs.len() as u32);
        let test = self.ask(star, "goes_on", None, at);
        let inner = self.open();
        let error = self.ask(star, "error", None, at);
        let lo = self.tok.lo;
        let classes = self.expression_list()?;
        let span = Span::new(lo, self.last);
        let are_errors = self.check_star_classes(classes, span)?;
        let is_it = self.call_with(Sym::of(Builtin::IsInstance), &[error, classes], lo);
        let done = self.open();
        let takes = self.ask(star, "takes", None, at);
        self.close_at(done, StmtKind::Expr(takes), at);
        self.close_at(inner, StmtKind::If { test: is_it, other: self.next_stmt() }, span);
        self.close_at(id, StmtKind::While { from, test, other: self.next_stmt() }, at);

        let id = self.open();
        let test = self.ask(star, "splits", None, at);
        let around = self.open();
        let alone = self.open();
        let is_alone = self.of_star(star, "is_alone", at);
        // What is no `Exception` can't be in an `ExceptionGroup`.
        let (part, class) = if are_errors { ("errors", "ExceptionGroup") } else { ("part", "BaseExceptionGroup") };
        let error = self.ask(star, part, None, at);
        let anew = self.raise_as_it_is("_anew", error, at);
        self.close_at(alone, StmtKind::If { test: is_alone, other: self.next_stmt() }, at);
        let error = self.ask(star, part, None, at);
        self.raise_as_it_is("_again", error, at);
        let handlers = self.next_stmt();
        let handler = self.open();
        let group = self.of_library(FILE, class);
        let group = self.name_at(group, at);
        let mut name = None;
        if self.eat(Kind::As) {
            let outer = self.name("a name for the group")?;
            let inner = self.tree.symbols.fresh(self.tree.name(outer));
            self.renamed.push((outer.sym, inner));
            name = Some(Name { sym: inner, at: outer.at });
        }
        self.star_block(star, at)?;
        self.renamed.truncate(self.renamed.len() - name.is_some() as usize);
        // This is where Python says that a group around a single exception comes from.
        self.tree.stmt_spans[anew.0 as usize].hi = self.last;
        self.close_at(handler, StmtKind::Except { classes: Some(group), name }, at);
        let end = self.next_stmt();
        self.close_at(around, StmtKind::Try { handlers, other: end, last: end }, at);
        self.close_at(id, StmtKind::If { test, other: end }, at);
        Ok(are_errors)
    }

    /// The block of an `except*`. What it raises is kept for later.
    fn star_block(&mut self, star: Name, at: Span) -> Result<()> {
        let id = self.open();
        let outer = (self.no_return, self.no_break, self.in_star);
        (self.no_return, self.no_break, self.in_star) = (true, true, true);
        self.block("except*")?;
        (self.no_return, self.no_break, self.in_star) = outer;
        let handlers = self.next_stmt();
        let handler = self.open();
        let any = self.name_at(Sym::BASE_EXCEPTION, at);
        let error = Name { sym: self.tree.symbols.fresh("the exception"), at: at.lo };
        let kept = self.open();
        let adds = self.ask(star, "adds", Some(error), at);
        self.close_at(kept, StmtKind::Expr(adds), at);
        self.close_at(handler, StmtKind::Except { classes: Some(any), name: Some(error) }, at);
        let end = self.next_stmt();
        self.close_at(id, StmtKind::Try { handlers, other: end, last: end }, at);
        Ok(())
    }

    /// `except*` takes groups apart, so a group can't be a class that it looks for.
    fn check_star_classes(&self, classes: ExprId, span: Span) -> Result<bool> {
        let mut are_errors = true;
        let one = [classes];
        let all = if let Expr::Tuple(items) = self.tree[classes] { &self.tree.items[items.range()] } else { &one };
        for &class in all {
            match self.tree[class] {
                Expr::Name(sym) if self.tree.symbols.name(sym).ends_with("ExceptionGroup") => {
                    let title = "`except*` looks into groups, so it can't handle a group itself";
                    let problem = Diagnostic::new("E0102", title, self.tree.span(class), "");
                    return Err(Box::new(problem.help("use `except` for that")));
                }
                Expr::Name(sym) => are_errors &= self.is_error(sym, self.tree.classes.len()),
                Expr::Attribute { name, .. } => {
                    let same = |class: &&Class| self.tree.symbols.look_same(class.name.sym, name);
                    let mut all = self.tree.classes.iter().filter(same).peekable();
                    are_errors &= all.peek().is_some() && all.all(|class| self.is_error(class.name.sym, usize::MAX));
                }
                _ => return unsupported("anything but classes after `except*` is", span),
            }
        }
        Ok(are_errors)
    }

    /// Whether this is the name of `Exception` or a class below it, among those before `end`.
    fn is_error(&self, name: Sym, end: usize) -> bool {
        const OTHERS: [Sym; 4] = [Sym::BASE_EXCEPTION, Sym::KEYBOARD_INTERRUPT, Sym::GENERATOR_EXIT, Sym::SYSTEM_EXIT];
        let known = &self.tree.classes[..end.min(self.tree.classes.len())];
        match known.iter().rposition(|class| class.name.sym == name) {
            _ if name.is_exception() => !OTHERS.contains(&name),
            Some(at) => {
                let others = self.tree.more_bases.iter().filter(|other| other.0 as usize == at).map(|other| other.1);
                known[at].base.into_iter().chain(others).any(|base| self.is_error(base.sym, at))
            }
            None => false,
        }
    }

    pub(super) fn close_at(&mut self, id: StmtId, kind: StmtKind, at: Span) {
        self.close(id, kind);
        self.tree.stmt_spans[id.0 as usize] = at;
    }

    fn put_at(&mut self, id: ExprId, at: Span) -> ExprId {
        self.tree.expr_spans[id.index()] = at;
        id
    }

    fn name_at(&mut self, sym: Sym, at: Span) -> ExprId {
        let id = self.add(Expr::Name(sym), at.lo);
        self.put_at(id, at)
    }

    /// `star.name`
    fn of_star(&mut self, star: Name, name: &'static str, at: Span) -> ExprId {
        let object = self.name_at(star.sym, at);
        let name = self.tree.symbols.known(name);
        let id = self.add(Expr::Attribute { object, name }, at.lo);
        self.put_at(id, at)
    }

    /// `star.name()` or `star.name(value)`
    fn ask(&mut self, star: Name, name: &'static str, value: Option<Name>, at: Span) -> ExprId {
        let name = self.tree.symbols.known(name);
        self.ask_with(star, name, value.as_slice(), at)
    }

    fn ask_with(&mut self, object: Name, name: Sym, values: &[Name], at: Span) -> ExprId {
        let object = self.name_at(object.sym, at);
        let values: Vec<ExprId> = values.iter().map(|value| self.name_at(value.sym, at)).collect();
        let id = self.method(object, name, &values);
        self.put_at(id, at)
    }

    fn library_call(&mut self, name: &'static str, value: ExprId, at: Span) -> ExprId {
        let callee = self.of_library(FILE, name);
        let id = self.call_with(callee, &[value], at.lo);
        self.put_at(id, at)
    }

    /// Whether this is the name of a class whose objects are groups of exceptions. Only the
    /// classes before `end` can be meant.
    fn is_group(&self, name: Sym, end: usize) -> bool {
        let tree = &self.tree;
        let own = tree.prelude.classes as usize;
        let known = tree.classes.get(own..end).unwrap_or_default();
        match known.iter().rposition(|class| class.name.sym == name) {
            Some(at) => self.has_group((own + at) as u32, known[at].base),
            None => matches!(tree.symbols.name(name), "ExceptionGroup" | "BaseExceptionGroup"),
        }
    }

    fn has_group(&self, class: u32, first: Option<Name>) -> bool {
        let others = self.tree.more_bases.iter().filter(|other| other.0 == class).map(|other| other.1);
        first.into_iter().chain(others).any(|base| self.is_group(base.sym, class as usize))
    }

    /// Starts the `__init__` of a group with `self._start_group(message, exceptions)`.
    pub(super) fn start_group(&mut self, name: Name, params: &[Param]) -> Result<()> {
        let Some(class) = self.class.filter(|_| name.sym == Sym::DUNDER_INIT && !self.in_library) else {
            return Ok(());
        };
        if !self.has_group(class, self.base) {
            return Ok(());
        }
        let takes = |param: &Param| matches!(param.given, Given::ByPlace | Given::ByPlaceOrName);
        let [own, message, exceptions, ..] = params.iter().take_while(|param| takes(param)).collect::<Vec<_>>()[..]
        else {
            let what = "an `__init__` for a group that doesn't take its message and its exceptions one by one is";
            let problem = Diagnostic::unsupported(what, self.tree.name_span(name));
            let help = "for example, `def __init__(self, message: str, exceptions: Sequence[Exception]) -> None:`";
            return Err(Box::new(problem.help(help)));
        };
        let (own, message, exceptions) = (own.name, message.name, exceptions.name);
        let at = self.tree.name_span(name);
        let id = self.open();
        let start = self.ask_with(own, Sym::START_GROUP, &[message, exceptions], at);
        self.close_at(id, StmtKind::Expr(start), at);
        Ok(())
    }

    /// `raise _again(error)`
    fn raise_as_it_is(&mut self, how: &'static str, error: ExprId, at: Span) -> StmtId {
        let id = self.open();
        let value = Some(self.library_call(how, error, at));
        self.close_at(id, StmtKind::Raise { value, cause: None }, at);
        id
    }
}

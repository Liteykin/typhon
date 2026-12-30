//! `with` for a function with `@contextmanager`.
//!
//! Such a function is a generator with one `yield`, and that is where the block of the `with`
//! runs. So the compiler can put the block right there: an exception from it meets the `try`s
//! of the generator, and nothing has to be kept in an object.

use crate::Ty;
use crate::walk::Checker;
use typhon_base::Diagnostic;
use typhon_syntax::{Expr, ExprId, StmtId, StmtKind, Sym};

/// What a `with` gets from such a function.
#[derive(Clone, Copy, Debug)]
pub struct Managed {
    pub function: u32,
    /// What the name after `as` stands for.
    pub item: Ty,
    /// Whether the code after the `with` can run although its block raised an exception.
    pub swallows: bool,
}

impl Checker<'_, '_> {
    /// Notes what `with value:` does if a generator manages it. `target` is the hidden variable
    /// for the manager.
    pub(crate) fn manage(&mut self, target: typhon_syntax::Name, value: ExprId, enter: StmtId) -> bool {
        let Ty::Each(_) = self.out.types[value.index()] else { return false };
        let enters = |id: ExprId| match self.tree[id] {
            Expr::Method { name: Sym::ENTER, args } => {
                matches!(self.tree[self.tree.args[args.start as usize].value], Expr::Name(name) if name == target.sym)
            }
            _ => false,
        };
        let is_with = self.tree.stmts.get(enter.0 as usize).is_some_and(|stmt| match stmt.kind {
            StmtKind::Expr(id) | StmtKind::Assign { value: id, .. } => enters(id),
            _ => false,
        });
        if !is_with {
            return false;
        }
        let Some(function) = self.generator_calls.iter().rev().find(|call| call.0 == value).map(|call| call.1) else {
            return false;
        };
        let code = &self.tree.functions[function as usize];
        if !code.remarks.is_manager {
            let title = format!("`with` doesn't work for {}", self.a(self.out.types[value.index()]));
            let problem = Diagnostic::new("E0203", title, self.tree.span(value), "");
            self.report(problem.help(format!(
                "with `@contextmanager` from `contextlib` above `def {}`, it does",
                self.tree.name(code.name)
            )));
            self.out.types[value.index()] = Ty::Unknown;
            self.set(target, Ty::Unknown, None);
            return true;
        }
        self.managed.insert(value);
        let item = self.out.known.item(self.out.types[value.index()]).unwrap_or(Ty::Unknown);
        let swallows = self.lessons.swallows.contains(&function);
        self.out.managers.insert(target.sym, Managed { function, item, swallows });
        // Nobody reads it if there is nothing in it.
        self.set(target, if item == Ty::None { Ty::Bool } else { item }, None);
        true
    }

    /// A function with `@contextmanager` that isn't a generator.
    #[cold]
    pub(crate) fn no_yield(&mut self, function: &typhon_syntax::Function) -> Option<Ty> {
        let title = format!("`{}` has `@contextmanager`, but no `yield`", self.tree.name(function.name));
        let problem = Diagnostic::new("E0203", title, self.tree.name_span(function.name), "");
        self.report(problem.help("the block of a `with` runs where the `yield` is"));
        Some(Ty::Unknown)
    }

    /// Reports a `with` for something that isn't made for it.
    #[cold]
    pub(crate) fn no_manager(&mut self, object: ExprId, name: Sym, ty: Ty) {
        let (word, other, others_enter, needed) = match name {
            Sym::ENTER => ("with", "async with", Sym::ASYNC_ENTER, "`__enter__` and `__exit__`"),
            Sym::ASYNC_ENTER => ("async with", "with", Sym::ENTER, "`__aenter__` and `__aexit__`"),
            // The one that goes in has been reported.
            _ => return,
        };
        let title = format!("`{word}` doesn't work for {}", self.a(ty));
        // The `with` of a decorator is in the library.
        let own = self.out.known.class_number(ty).map(|class| self.tree.classes[class as usize].name);
        let span = match own.filter(|_| self.source.is_built_in(self.tree.span(object))) {
            Some(own) => self.tree.name_span(own),
            None => self.tree.span(object),
        };
        let problem = Diagnostic::new("E0203", title, span, "");
        let has_other = self.out.known.special(ty, others_enter).is_some();
        self.report(problem.help(match has_other {
            true => format!("this one is made for `{other}`"),
            false => format!("its class needs the methods {needed}"),
        }));
    }

    /// What `manager.__enter__()` and `manager.__exit__(error)` return, if a generator does it.
    pub(crate) fn managed(&self, object: ExprId, name: Sym) -> Option<Ty> {
        let Expr::Name(manager) = self.tree[object] else { return None };
        let managed = self.out.managers.get(&manager)?;
        match name {
            Sym::ENTER => Some(managed.item),
            Sym::EXIT if managed.swallows => Some(Ty::Bool),
            Sym::EXIT => Some(Ty::None),
            _ => None,
        }
    }

    /// Whether a generator manages the `with` that ends with this statement.
    pub(crate) fn is_managed(&self, last: StmtId) -> bool {
        !self.out.managers.is_empty()
            && match self.tree.stmts.get(last.0 as usize).map(|stmt| stmt.kind) {
                Some(StmtKind::Leave { left, .. }) => match self.tree[left] {
                    Expr::Method { args, .. } => self.managed(self.tree.args[args.start as usize].value, Sym::EXIT),
                    _ => None,
                }
                .is_some(),
                _ => false,
            }
    }

    /// Whether these statements have a `yield`.
    pub(crate) fn yields(&self, first: StmtId, end: StmtId) -> Option<StmtId> {
        (first.0..end.0).map(StmtId).find(|&at| matches!(self.tree[at].kind, StmtKind::Yield(_)))
    }

    /// Whether the generator that is being looked at is for a `with`.
    pub(crate) fn is_manager(&self) -> bool {
        self.current.is_some_and(|function| self.tree.functions[function as usize].remarks.is_manager)
    }

    /// Notes that an exception from the block can end here, if its `yield` is in this body.
    pub(crate) fn note_end_of_exceptions(&mut self, body: (StmtId, StmtId), handler: StmtId, goes_on: bool) {
        if !self.is_manager() || self.yields(body.0, body.1).is_none() {
            return;
        }
        let leaves =
            |at: u32| matches!(self.tree[StmtId(at)].kind, StmtKind::Return(_) | StmtKind::Break | StmtKind::Continue);
        self.swallows |= goes_on || (handler.0..self.tree[handler].end.0).any(leaves);
    }

    /// What is special about a function with `@contextmanager`, once all of it was looked at.
    pub(crate) fn check_manager(&mut self, function: u32) {
        if std::mem::take(&mut self.swallows) {
            self.lessons.is_new |= self.lessons.swallows.insert(function);
        }
    }

    /// Such a function only makes sense in a `with`.
    pub(crate) fn check_managers(&mut self) {
        let is_manager = |function: u32| self.tree.functions[function as usize].remarks.is_manager;
        let mut others: Vec<(ExprId, u32)> = self.generator_calls.clone();
        others.retain(|(id, function)| is_manager(*function) && !self.managed.contains(id));
        others.sort_unstable();
        others.dedup();
        for (id, function) in others {
            let name = self.tree.name(self.tree.functions[function as usize].name);
            let problem = Diagnostic::unsupported(
                &format!("anything but `with {name}(...):` for a function with `@contextmanager` is"),
                self.tree.span(id),
            );
            self.report(problem);
        }
    }
}

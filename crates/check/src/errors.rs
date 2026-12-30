//! Exceptions: what can be raised and handled, and what a `try` means for variables.

use crate::dynamic::Need;
use crate::flow::Exit;
use crate::walk::Checker;
use crate::{Ty, Types, Use, Variable};
use std::collections::{HashMap, HashSet};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{Arg, Builtin, Class, ClassKind, Expr, ExprId, Name, StmtId, StmtKind, Sym, Tree};

/// Whether every exception has something with this special name, which programs can ask for.
pub(crate) fn is_of_errors(name: &str) -> bool {
    matches!(name, "__cause__" | "__context__" | "__suppress_context__" | "__traceback__" | "__notes__")
}

impl Types {
    /// `BaseException`, the first class of the prelude.
    pub const EXCEPTION: u16 = 0;

    /// Whether objects of a class can be raised.
    pub fn is_exception(&self, class: u16) -> bool {
        self.has_exceptions && self.is_below(class, Types::EXCEPTION)
    }

    /// Whether an `__init__` calls the one of its base, so that this says what the text is.
    pub fn passes_text(&self, tree: &Tree, init: u32) -> bool {
        let code = &tree.functions[init as usize];
        let base = code.class.and_then(|class| self.classes[class as usize].base);
        let is_call = |expr: &Expr| match *expr {
            Expr::Method { name: Sym::DUNDER_INIT, args } => match tree[tree.args[args.start as usize].value] {
                // The next one can belong to a class that is no exception.
                Expr::Call { callee, .. } if callee == Sym::of(Builtin::Super) => {
                    let next = base.and_then(|base| self.classes[base as usize].init);
                    let is_first = |next: u32| self.classes[Types::EXCEPTION as usize].init == Some(next);
                    next.is_none_or(|next| next == init || is_first(next) || self.passes_text(tree, next))
                }
                Expr::Name(name) => {
                    let mut above = code.class.into_iter().flat_map(|class| self.above(class as u16));
                    above.any(|one| {
                        let written = &tree.classes[self.as_written(one) as usize];
                        written.name.sym == name && self.is_exception(self.as_written(one))
                    })
                }
                _ => true,
            },
            _ => false,
        };
        tree.exprs[code.exprs.0 as usize..code.exprs.1 as usize].iter().any(is_call)
    }

    /// Whether `object.name` is what Python calls the `args` of an exception, unless its class has
    /// something else with that name.
    fn is_error_args(&self, tree: &Tree, ty: Ty, name: Sym) -> bool {
        let Ty::Class(class) = ty else { return false };
        let own = |class: u16| self.classes[class as usize].member(name);
        tree.symbols.name(name) == "args"
            && self.is_exception(class)
            && own(class) == own(Types::EXCEPTION)
            && !self.is_group(tree, class)
    }

    /// Whether the exceptions that such a place can have only got texts as their arguments.
    pub fn has_text_arguments(&self, tree: &Tree, ty: Ty, name: Sym) -> bool {
        let Ty::Class(class) = ty else { return false };
        let is_near = |&other: &u16| self.is_below(class, other) || self.is_below(other, class);
        self.is_error_args(tree, ty, name)
            && !self.other_arguments.iter().any(is_near)
            && !self.is_based_on(tree, class, Sym::UNICODE_ERROR)
    }

    /// Whether the exceptions of a program can keep what they got, for those who ask for it.
    pub fn place_of_arguments(&self, tree: &Tree) -> Option<u32> {
        self.rare_field(tree, "_arguments")
    }

    /// An attribute of all exceptions that only some programs have.
    pub(crate) fn rare_field(&self, tree: &Tree, name: &str) -> Option<u32> {
        let fields = &self.classes.first().filter(|_| self.has_exceptions)?.fields;
        fields.iter().position(|field| tree.symbols.name(field.name.sym) == name).map(|index| index as u32)
    }

    /// Whether this is `OSError` or a class below it, which show a number and a path in their way.
    pub fn is_os_error(&self, tree: &Tree, class: u16) -> bool {
        self.is_based_on(tree, class, Sym::OS_ERROR)
    }

    /// Whether this is an exception of Python with a certain name, or a class below it.
    pub(crate) fn is_based_on(&self, tree: &Tree, class: u16, name: Sym) -> bool {
        let known = &tree.classes[..tree.prelude.classes as usize];
        let base = known.iter().position(|class| class.name.sym == name);
        base.is_some_and(|base| self.is_below(class, base as u16))
    }

    /// Whether a class still has the `__init__` of all exceptions, which takes anything.
    pub fn takes_anything(&self, class: u16) -> bool {
        self.is_exception(class) && self.classes[class as usize].init == self.classes[Types::EXCEPTION as usize].init
    }
}

impl<'t> Checker<'t, '_> {
    /// The parts of a `try`: where each of them starts, and its end.
    pub(crate) fn try_statement(&mut self, body: StmtId, [handlers, other, last, end]: [StmtId; 4]) {
        let (mark, before) = (self.flow.mark(), self.flow.reachable);
        let facts = self.flow.facts.clone();
        // An exception can come at any point, so whatever the body changes may be done or not.
        self.forget_changes(body, handlers);
        self.forget_called_until(handlers);
        let anywhere = std::mem::replace(&mut self.flow.facts, facts);
        self.tries += 1;
        self.block(body, handlers);
        self.tries -= 1;
        let done = self.flow.leave(mark, handlers);
        let after = self.next;
        let mut exits: Vec<Exit> = vec![];
        let has_last = last != end;
        self.tries += has_last as u32;
        let mut above = vec![];
        for handler in self.tree.block(handlers, other) {
            self.check_reached(handler, &mut above);
            (self.flow.reachable, self.flow.facts) = (before, anywhere.clone());
            self.at = handler;
            self.handler(handler);
            let exit = self.flow.leave(mark, self.tree[handler].end);
            self.note_end_of_exceptions((body, handlers), handler, exit.is_some());
            exits.push(exit);
        }
        self.flow.resume(done, other);
        self.block(other, last);
        self.tries -= has_last as u32;
        exits.into_iter().for_each(|exit| self.flow.join(mark, exit, last));
        self.shows_any();
        if !has_last {
            return;
        }
        // The `finally` also runs on the way out, so it can't count on anything from above.
        let exit = self.flow.leave(mark, last);
        (self.flow.reachable, self.flow.facts) = (before, anywhere);
        self.forget_changes(handlers, last);
        self.forget_called_in(after..self.next);
        let before_last = self.next;
        self.block(last, end);
        let sets = self.flow.leave(mark, end);
        self.flow.resume(exit, end);
        if let StmtKind::Leave { raised, .. } = self.tree[last].kind
            && !matches!(self.out.types[raised.index()], Ty::None | Ty::Unknown)
        {
            self.note_end_of_exceptions((body, handlers), last, true);
            // The manager can end an exception, and then the code after the `with` runs anyway.
            return self.flow.join(mark, sets, end);
        }
        self.forget_changes(last, end);
        self.forget_called_in(before_last..self.next);
        match sets {
            Some((sets, _)) => sets.into_iter().for_each(|variable| self.flow.set(variable, end)),
            None => self.flow.reachable = false,
        }
    }

    /// Whether an `except` can ever run after those above it, whose classes are in `above`.
    fn check_reached(&mut self, handler: StmtId, above: &mut Vec<(u16, ExprId)>) {
        let (tree, known) = (self.tree, &self.out.known);
        let StmtKind::Except { classes: Some(id), .. } = tree[handler].kind else { return };
        let ids = tree.handled(id);
        let class_of = |&id: &ExprId| match tree[id] {
            Expr::Name(sym) => match self.out.scope.get(sym) {
                Use::Class(class) => Some((class, id)),
                _ => None,
            },
            _ => None,
        };
        let here: Vec<_> = ids.iter().filter_map(class_of).collect();
        let handles = |&(class, _): &(u16, ExprId)| above.iter().find(|(wanted, _)| known.is_below(class, *wanted));
        let all: Option<Vec<_>> = here.iter().map(handles).collect();
        if let Some(all) = all.filter(|all| all.len() == ids.len()) {
            let mut problem = Diagnostic::new("E0102", "this `except` is never reached", tree.span(id), "");
            let mut help = "remove it, or let one of them handle something else";
            for (&(mine, _), &(other, first)) in here.iter().zip(all) {
                let reason = if mine == other {
                    "this one already handles it".to_string()
                } else {
                    help = "the first `except` that fits is the one that runs, so put this one above it";
                    let one = known.a(Ty::Class(other));
                    format!("every `{}` is also {one}, so this one handles it", known.name(Ty::Class(mine)))
                };
                problem = problem.also(tree.span(first), reason);
            }
            self.report(problem.help(help));
        }
        above.extend(here);
    }

    fn handler(&mut self, id: StmtId) {
        let StmtKind::Except { classes, name } = self.tree[id].kind else {
            unreachable!("only handlers come after the body");
        };
        let ty = classes.map_or(Ty::Class(Types::EXCEPTION), |classes| self.handled(classes, name.is_some()));
        if let Some(name) = name {
            self.check_unique(name);
            self.check_around(id, name);
            self.set(name, ty, None);
        }
        self.handlers += 1;
        self.block(StmtId(id.0 + 1), self.tree[id].end);
        self.handlers -= 1;
    }

    /// The type for all objects of the classes after `except`. With a name, it matters which ones
    /// those are.
    fn handled(&mut self, id: ExprId, is_named: bool) -> Ty {
        let tree = self.tree;
        let classes = tree.handled(id);
        if let Expr::Name(sym) = tree[id]
            && classes.first() != Some(&id)
        {
            self.expr(id);
            // The name can be a parameter here, and somewhere else a variable.
            let place = match self.locals.resolve(&self.out.scope, sym) {
                Use::Global(number) if self.current.is_some() => Some(self.out.module[number as usize].name()),
                Use::Local(number) | Use::Global(number) => Some(self.variables[number as usize].name()),
                _ => None,
            };
            if place.map(|place| place.at) != tree.only_set(sym).map(|(place, _)| place.at) {
                self.report(only_while_running(tree.span(id)));
                return Ty::Unknown;
            }
        }
        let all: Vec<Ty> = classes.iter().filter_map(|&class| self.handled_class(class)).collect();
        self.skip_to(id.index() + 1);
        let join = |a: Ty, &b: &Ty| self.out.known.join(a, b).expect("all have the same root");
        let Some((&first, others)) = all.split_first() else { return Ty::Unknown };
        let base = others.iter().fold(first, join);
        if is_named && !all.contains(&base) {
            let any = self.union_of(&all);
            return if any == Ty::Unknown { base } else { any };
        }
        base
    }

    fn handled_class(&mut self, id: ExprId) -> Option<Ty> {
        let (tree, span) = (self.tree, self.tree.span(id));
        let sym = match tree[id] {
            Expr::Name(sym) => sym,
            Expr::Attribute { .. } | Expr::Call { .. } | Expr::Method { .. } | Expr::Item { .. } => {
                self.report(only_while_running(span));
                return None;
            }
            _ => {
                let title = "only a class or several in parentheses can follow `except`";
                self.report(Diagnostic::new("E0201", title, span, ""));
                return None;
            }
        };
        let class = match self.locals.resolve(&self.out.scope, sym) {
            Use::Class(class) => class,
            Use::Nothing => {
                self.undefined(Name { sym, at: span.lo });
                return None;
            }
            Use::Local(_) | Use::Global(_) => {
                self.report(only_while_running(span));
                return None;
            }
            _ => {
                let title = format!("`{}` isn't a class", tree.symbols.name(sym));
                self.report(Diagnostic::new("E0201", title, span, ""));
                return None;
            }
        };
        if !self.out.known.is_exception(class) {
            let title = format!("`{}` can't be raised, so there is nothing to handle", tree.symbols.name(sym));
            let problem = Diagnostic::new("E0201", title, span, "");
            let defined = tree.name_span(self.out.known.classes[class as usize].name);
            self.report(problem.also(defined, "`Exception` isn't its base"));
            return None;
        }
        self.out.counts_calls |= sym == Sym::RECURSION_ERROR;
        let variable = self.out.known.classes[class as usize].variable;
        if !self.exists(variable) {
            self.undefined(Name { sym, at: span.lo });
        }
        Some(Ty::Class(class))
    }

    /// The name of an exception is gone after its block. That would also take a variable of the
    /// same name away.
    fn check_unique(&mut self, name: Name) {
        let text = self.tree.name(name);
        let other = match self.current {
            Some(_) => {
                let is_same = |v: &&Variable| self.tree.name(v.name()) == text && self.is_at_risk(v);
                let is_it = |v: &&Variable| is_same(v) && !self.kept_defaults().contains(&v.sym);
                self.variables.iter().find(is_it).map(|v| ("variable", v.name()))
            }
            None => self.outside.get_or_init(|| self.all_at_risk()).get(text).copied(),
        };
        let Some((kind, other)) = other else { return };
        let what = format!("an exception with the name of a {kind}, `{text}`, is");
        let problem = Diagnostic::unsupported(&what, self.tree.name_span(name));
        let problem = problem.also(self.tree.name_span(other), format!("the {kind}"));
        let help = format!("give one of them another name, because the {kind} would be gone after the `except`");
        self.report(problem.help(help));
    }

    /// Whether a handler takes this variable away if its exception has the same name.
    fn is_at_risk(&self, v: &Variable) -> bool {
        // Each `_` that nothing reads is a variable of its own.
        let is_named = !v.hidden && self.tree.symbols.name(v.sym) != "_";
        is_named && !self.caught.has(v.sym.0) && !Source::is_library(self.source.file_of(v.first))
    }

    /// A default that isn't constant is in a variable with the name of its parameter.
    fn kept_defaults(&self) -> HashSet<Sym> {
        let defaults = self.tree.shared.iter().filter(|shared| shared.is_default);
        defaults.map(|shared| shared.target.sym).collect()
    }

    /// What a handler outside of functions takes away if its exception has the same name.
    fn all_at_risk(&self) -> HashMap<&'t str, (&'static str, Name)> {
        let (tree, defaults) = (self.tree, self.kept_defaults());
        let variables = self.variables.iter().filter(|v| self.is_at_risk(v) && !defaults.contains(&v.sym));
        let functions = tree.functions.iter().filter(|f| f.class.is_none()).map(|f| ("function", f.name));
        // `log.error` as a value has a class with the name of the method, and what a function takes
        // along has one with the name of the variable.
        let is_named = |class: &&Class| !matches!(class.kind, ClassKind::Function | ClassKind::Cell);
        let classes = tree.classes.iter().filter(is_named);
        let others = functions.chain(classes.map(|class| ("class", class.name)));
        let others = others.filter(|other| !Source::is_library(self.source.file_of(other.1.at)));
        let mut names = HashMap::new();
        for other in variables.map(|v| ("variable", v.name())).chain(others) {
            names.entry(tree.name(other.1)).or_insert(other);
        }
        names
    }

    /// The name of an exception is local in its whole function. So nothing there can mean what has
    /// the same name outside.
    pub(crate) fn check_outside(&mut self, function: u32) {
        let (tree, code) = (self.tree, &self.tree.functions[function as usize]);
        if self.caught.is_empty() || Source::is_library(code.file as usize) {
            return;
        }
        let caught = self.variables.iter().map(Variable::name).filter(|name| self.caught.has(name.sym.0));
        let caught: Vec<Name> = caught.collect();
        if caught.is_empty() {
            return;
        }
        let exprs = || (code.exprs.0 as usize..code.exprs.1 as usize).map(ExprId::new);
        let is_item = |sym| exprs().any(|id| matches!(tree[id], Expr::Each { target, .. } if target.sym == sym));
        for id in exprs() {
            let Some(sym) = tree[id].reads() else { continue };
            let is_same = |name: &&Name| name.sym != sym && tree.name(**name) == tree.symbols.name(sym);
            let Some(&name) = caught.iter().find(is_same) else { continue };
            // `struct.error` starts with another name.
            let start = tree.name_span(Name { sym, at: tree.span(id).lo });
            if self.source.snippet(start) != tree.name(name) {
                continue;
            }
            let is_outside =
                !matches!(self.locals.resolve(&self.out.scope, sym), Use::Local(_) | Use::Nothing) && !is_item(sym);
            if is_outside && self.functions_around(id).next() == Some(function) {
                let title = format!("`{}` only exists inside of its `except`", tree.name(name));
                let label = "the `except` makes it a local variable of the whole function";
                let problem = Diagnostic::new("E0303", title, start, label);
                return self.report(problem.also(tree.name_span(name), "").help("give the exception another name"));
            }
        }
    }

    /// Python has one variable for all exceptions with the same name. So after a handler inside of
    /// another one, the outer name is gone as well.
    fn check_around(&mut self, handler: StmtId, name: Name) {
        let (tree, text) = (self.tree, self.tree.name(name));
        let (mut again, mut left) = (name.at, self.handlers);
        let mut above = (0..handler.0).rev().map(StmtId).filter(|&at| tree[at].end > handler);
        while left > 0
            && let Some(at) = above.next()
        {
            let outer = match tree[at].kind {
                StmtKind::While { .. } | StmtKind::For { .. } => {
                    // The next round comes back to what is above.
                    again = tree.stmt_span(at).lo;
                    continue;
                }
                StmtKind::Except { name: outer, .. } => {
                    left -= 1;
                    outer.filter(|&outer| tree.name(outer) == text)
                }
                _ => continue,
            };
            let Some(outer) = outer else { continue };
            let reads = self.reads.get_or_init(|| {
                let mut reads: HashMap<Sym, Vec<ExprId>> = HashMap::new();
                for id in (1..tree.exprs.len()).map(ExprId::new) {
                    if let Some(sym) = tree[id].reads() {
                        reads.entry(sym).or_default().push(id);
                    }
                }
                reads
            });
            // A function can run later.
            let is_later =
                |&&id: &&ExprId| tree.span(id).lo > again || self.functions_around(id).next() != self.current;
            let Some(&read) = reads.get(&outer.sym).and_then(|reads| reads.iter().find(is_later)) else { return };
            let read = tree.span(read);
            let what = format!("an exception with the name of another one that is still needed, `{text}`, is");
            let problem = Diagnostic::unsupported(&what, tree.name_span(name)).also(read, "this can be the other one");
            let help = "give one of them another name, because Python forgets both after this `except`";
            return self.report(problem.help(help));
        }
    }

    /// `raise value from cause`
    pub(crate) fn raise(&mut self, value: Option<ExprId>, cause: Option<ExprId>) {
        let function = self.current.map(|function| &self.tree.functions[function as usize]);
        let name = value.map(|value| match self.tree[value] {
            Expr::Call { callee, .. } => Expr::Name(callee),
            other => other,
        });
        if let (Some(Expr::Name(Sym::STOP_ITERATION)), true) = (name, function.is_some_and(|f| f.yields)) {
            let span = self.tree.stmt_span(self.at);
            let title = "`StopIteration` in a generator is a `RuntimeError` in Python";
            let problem = Diagnostic::new("E0201", title, span, "");
            self.report(problem.fix("to end it, return", vec![(span, "return".into())]));
        }
        match value {
            Some(value) => self.raised(value, Need::Raised, "raised"),
            None if self.handlers == 0 => {
                let what = "`raise` on its own outside of an `except` is";
                self.report(Diagnostic::unsupported(what, self.tree.stmt_span(self.at)));
            }
            None => {}
        }
        if let Some(cause) = cause {
            match self.tree[cause] {
                Expr::NoneValue => _ = self.expr(cause),
                _ => self.raised(cause, Need::Cause, "the cause of another one"),
            }
        }
        self.flow.reachable = false;
    }

    /// Reports something that the program raises as an `Any`, where that is no exception.
    pub(crate) fn not_raised(&mut self, id: ExprId, found: Ty) {
        let span = self.tree.span(id);
        if self.out.known.held.is_some() {
            let problem = Diagnostic::unsupported("raising a class in an `Any` is", span);
            return self.report(problem.help("call it, so that there is an object of it"));
        }
        let label = format!("this is {}, and no exception gets there", self.a(found));
        self.report(Diagnostic::new("E0201", "only an exception can be raised", span, &label));
    }

    /// An exception, or a class of which one is made.
    fn raised(&mut self, id: ExprId, need: Need, what: &str) {
        self.expr(id);
        self.need(id, need);
        let ty = self.out.types[id.index()];
        let class = match ty {
            _ if self.out.known.is_held(ty) => return self.not_raised(id, ty),
            Ty::Class(class) | Ty::Type(class) if self.out.known.is_exception(class) => class,
            Ty::Union(_) if self.out.known.fits(ty, Ty::Class(Types::EXCEPTION)) => Types::EXCEPTION,
            Ty::Unknown => return,
            Ty::Maybe(_) if self.out.known.class_number(ty).is_some_and(|c| self.out.known.is_exception(c)) => {
                return self.might_be_none(id);
            }
            _ => {
                let title = format!("only an exception can be {what}");
                let found = match ty {
                    Ty::Type(class) => format!("`{}` isn't one", self.out.known.name(Ty::Class(class))),
                    ty => format!("this is {}", self.a(ty)),
                };
                let problem = Diagnostic::new("E0201", title, self.tree.span(id), found);
                return self.report(match ty {
                    Ty::Class(_) | Ty::Type(_) => problem.help("its class needs `Exception` as a base"),
                    Ty::Str => {
                        let edits = vec![
                            (self.tree.span(id).before(), "Exception(".into()),
                            (self.tree.span(id).after(), ")".into()),
                        ];
                        problem.fix("make one with this text", edits)
                    }
                    _ => problem,
                });
            }
        };
        if let Ty::Type(_) = ty {
            self.construct(id, class, &[]);
        }
        if self.can_be_stop(class) {
            self.note_stop();
        }
        // Its text is printed if nothing handles it.
        self.can_show(id, Ty::Class(class), false);
    }

    /// If no handler fits, or if the program asks for its last line, the text of any exception can
    /// be printed.
    pub(crate) fn shows_any(&mut self) {
        let methods = match self.texts_of_exceptions.take() {
            Some(methods) => methods,
            None => self.out.known.implementations(self.tree, Types::EXCEPTION, Sym::STR),
        };
        methods.iter().for_each(|&method| self.note_call(ExprId::new(1), method));
        self.texts_of_exceptions = Some(methods);
    }

    /// The arguments of an exception without an `__init__` of its own. All of them end up in
    /// its text.
    pub(crate) fn exception_arguments(&mut self, id: ExprId, class: u16, args: &[Arg]) {
        let tree = self.tree;
        for arg in args {
            if let Some(name) = arg.name {
                let title = format!("`{}` takes no named arguments", self.out.known.name(Ty::Class(class)));
                self.report(Diagnostic::new("E0205", title, tree.name_span(name), ""));
            }
            self.value(arg.value);
            self.hint_likely(arg.value, Ty::Str);
            self.settle(arg.value);
        }
        self.shown_arguments(args);
        self.kept_arguments(class, args);
        self.shown_later(id, class, args);
        if args.len() > 1 && self.out.known.is_os_error(tree, class) {
            let types: Vec<Ty> = args.iter().map(|arg| self.out.types[arg.value.index()]).collect();
            // The library knows for which numbers there is no other class.
            let is_outside = !self.source.is_built_in(tree.span(id));
            if tree.classes[class as usize].name.sym == Sym::OS_ERROR && is_outside {
                let problem = Diagnostic::unsupported("an error number for `OSError` itself is", tree.span(id));
                self.report(problem.help("the class for this number works, such as `FileNotFoundError`"));
            } else if !matches!(types[..], [Ty::Int, Ty::Str] | [Ty::Int, Ty::Str, Ty::Str | Ty::Class(_)])
                && !types.contains(&Ty::Unknown)
            {
                let problem = Diagnostic::unsupported("an `OSError` with these arguments is", tree.span(id));
                self.report(problem.help("a number, a text and a path work"));
            }
        }
    }

    /// `TracebackType(...)`, which only the library calls.
    pub(crate) fn made_traceback(&mut self, id: ExprId, class: u16) -> Option<Ty> {
        let name = &self.tree.classes[class as usize].name;
        let is_built_in = |span| self.source.is_built_in(span);
        if self.tree.name(*name) != "traceback" || !is_built_in(self.tree.name_span(*name)) {
            return None;
        }
        let span = self.tree.span(id);
        if is_built_in(span) {
            return None;
        }
        let problem = Diagnostic::unsupported("making a `TracebackType` is", span);
        self.report(problem.help("`__traceback__` of an exception that was raised is one"));
        Some(Ty::Class(class))
    }

    /// `UnicodeDecodeError(...)` and the like, whose texts a function of the library makes.
    pub(crate) fn unicode_error(&mut self, id: ExprId, class: u16) -> Option<Ty> {
        let base = self.unicode_base(class).filter(|_| !self.source.is_built_in(self.tree.span(id)))?;
        if base.0 != class {
            let title = format!("making an error based on `{}` is", self.out.known.name(Ty::Class(base.0)));
            self.report(Diagnostic::unsupported(&title, self.tree.span(id)));
            return Some(Ty::Class(class));
        }
        self.becomes_library_call(id, base.1, Source::BYTES)
    }

    /// `error.object` of such an error, which a function of the library finds.
    pub(crate) fn object_of_error(&mut self, id: ExprId, error: ExprId, ty: Ty) -> Option<Ty> {
        let Ty::Class(class) = ty else { return None };
        let function = match self.unicode_base(class)?.1 {
            "_decode_error" => "_decode_object",
            "_encode_error" => "_encode_object",
            _ => "_translate_object",
        };
        self.becomes_library_call_with(id, function, Source::BYTES, &[error])
    }

    /// The class with such a text that a class is or is based on, and the function for it.
    pub(crate) fn unicode_base(&self, class: u16) -> Option<(u16, &'static str)> {
        let mut next = Some(class);
        while let Some(class) = next {
            match self.tree.classes[self.out.known.as_written(class) as usize].name.sym {
                Sym::UNICODE_DECODE_ERROR => return Some((class, "_decode_error")),
                Sym::UNICODE_ENCODE_ERROR => return Some((class, "_encode_error")),
                Sym::UNICODE_TRANSLATE_ERROR => return Some((class, "_translate_error")),
                _ => next = self.out.known.classes[class as usize].base,
            }
        }
        None
    }

    /// The text of an exception contains its arguments.
    pub(crate) fn shown_arguments(&mut self, args: &[Arg]) {
        for arg in args {
            let ty = self.out.ty(arg.value);
            if ty != Ty::Unknown {
                self.can_show(arg.value, ty, args.len() > 1);
                self.can_show(arg.value, ty, true);
            }
        }
    }

    /// Notes what an exception keeps for its `args`, if the program asks for those.
    pub(crate) fn kept_arguments(&mut self, class: u16, args: &[Arg]) {
        if self.out.known.place_of_arguments(self.tree).is_none() {
            return;
        }
        for arg in args.iter().filter(|arg| arg.name.is_none()) {
            let ty = self.out.ty(arg.value);
            // The library makes such errors for programs that never see one.
            let is_library = self.source.is_built_in(self.tree.span(arg.value));
            let is_rare = is_library && self.out.known.is_based_on(self.tree, class, Sym::UNICODE_ERROR);
            if !matches!(ty, Ty::Str | Ty::Unknown) && !is_rare {
                self.note_other_arguments(class);
            }
            self.out.known.alternatives(ty).into_iter().for_each(|ty| self.learn_anything(Sym::ANY, ty));
        }
    }

    /// Notes that a program sets the `args` of an exception, which can be anything.
    pub(crate) fn set_arguments(&mut self, place: ExprId, class: u16, name: Sym) {
        if !self.out.known.is_error_args(self.tree, Ty::Class(class), name) {
            return;
        }
        if self.out.known.has_parts_in_text(self.tree, class) {
            let what = format!("changing the `args` of {} is", self.a(Ty::Class(class)));
            let problem = Diagnostic::unsupported(&what, self.tree.span(place));
            self.report(problem.help("make a new exception with these arguments"));
            return;
        }
        self.note_other_arguments(class);
    }

    pub(crate) fn note_other_arguments(&mut self, class: u16) {
        self.lessons.is_new |= self.out.known.other_arguments.insert(class);
    }

    /// Notes which exceptions of the runtime have something else than a text in their `args`.
    pub(crate) fn note_own_arguments(&mut self) {
        let known = &self.out.known;
        if known.place_of_arguments(self.tree).is_none() {
            return;
        }
        let has_other_keys =
            known.dicts.iter().map(|dict| dict.0).chain(known.sets.iter().copied()).any(|key| key != Ty::Str);
        let has_files = self.tree.classes.iter().any(|class| self.tree.name(class.name) == "UnsupportedOperation");
        for (name, can_be) in [(Sym::KEY_ERROR, has_other_keys), (Sym::OS_ERROR, has_files)] {
            let class = self.tree.classes[..self.tree.prelude.classes as usize].iter().position(|c| c.name.sym == name);
            if let Some(class) = class.filter(|_| can_be) {
                self.note_other_arguments(class as u16);
            }
        }
    }

    /// Whether an attribute is one that every exception has in Python, or a class of the library.
    /// Then this was reported.
    pub(crate) fn is_later(&mut self, object: ExprId, name: Sym, ty: Ty) -> bool {
        let text = self.tree.symbols.name(name);
        let (Ty::Class(class) | Ty::Type(class)) = ty else { return false };
        let own = &self.tree.classes[class as usize];
        let of = self.tree.name(own.name);
        let article = if of.starts_with(['A', 'E', 'I', 'O']) { "an" } else { "a" };
        let what = if own.name.sym == Sym::STOP_ITERATION && text == "value" {
            "`value` of a `StopIteration` is".to_string()
        } else if self.source.is_later(own.file as usize, &format!("{of}.{text}")) {
            format!("`{text}` of {article} `{of}` is")
        } else {
            return false;
        };
        let mut problem = Diagnostic::unsupported(&what, self.member_span(object, name));
        if of == "Struct" {
            problem = problem.help("a variable can only have a `Struct` if every `Struct` has the same format");
        } else if text == "value" {
            problem = problem.help("`result = yield from ...` gives what a generator returns");
        }
        self.report(problem);
        true
    }
}

/// Reports an `except` with something that isn't the name of a class.
#[cold]
fn only_while_running(span: Span) -> Diagnostic {
    let what = "handling exceptions whose class is only known while running is";
    Diagnostic::unsupported(what, span).help("write the names of the classes there, several in parentheses")
}

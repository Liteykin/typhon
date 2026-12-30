//! `__new__`, which makes the object that `__init__` fills in, or finds one that is there already.

use crate::walk::Checker;
use crate::{Ty, Use};
use typhon_base::Diagnostic;
use typhon_syntax::{Arg, ClassKind, Expr, ExprId, StmtId, StmtKind, Sym};

impl Checker<'_, '_> {
    /// Whether this is `object` itself, whose `__new__` makes any object.
    pub(crate) fn is_object_itself(&self, id: ExprId) -> bool {
        let is_built_in = || match self.locals.resolve(&self.out.scope, Sym::OBJECT) {
            Use::Class(class) => self.source.is_built_in(self.tree.name_span(self.tree.classes[class as usize].name)),
            found => matches!(found, Use::Nothing),
        };
        matches!(self.tree[id], Expr::Name(Sym::OBJECT)) && is_built_in()
    }

    /// `object.__new__(cls)`, `super().__new__(cls, ...)` and `Name.__new__(cls, ...)`. The search
    /// for the method starts with the class `above`.
    pub(crate) fn make_empty(&mut self, id: ExprId, above: Option<u16>, args: &[Arg]) -> Ty {
        let (tree, span) = (self.tree, self.tree.span(id));
        let Some((&Arg { value: own, name: None }, rest)) = args.split_first() else {
            let title = "`__new__` needs the class of the new object";
            self.report(Diagnostic::new("E0205", title, span, "this always raises `TypeError`"));
            return Ty::Unknown;
        };
        let class = match self.value(own) {
            Ty::Type(class) | Ty::ClassOf(class) => class,
            ty => {
                if ty != Ty::Unknown {
                    let title = format!("`__new__` needs the class of the new object, not {}", self.a(ty));
                    self.report(Diagnostic::new("E0201", title, tree.span(own), ""));
                }
                return Ty::Unknown;
            }
        };
        let known = &self.out.known;
        if let Some(above) = above.filter(|&above| !known.is_below(class, above)) {
            let [name, above] = [class, above].map(|class| known.name(Ty::Class(class)));
            let title = format!("the `__new__` of `{above}` can't make a `{name}`");
            self.report(Diagnostic::new("E0201", title, tree.span(own), "this always raises `TypeError`"));
            return Ty::Unknown;
        }
        let family: Vec<u16> = match self.out.types[own.index()] {
            Ty::Type(class) => vec![class],
            _ => known.family(class).collect(),
        };
        let above = above.and_then(|above| known.classes[above as usize].method(Sym::NEW));
        if !self.goes_to_init(id, own) {
            self.can_be_seen_empty(id, &family);
        }
        if let Some(function) = above {
            self.note_call(id, function);
            self.arguments(id, function, rest, 1);
            return self.result_of(function, class);
        }
        if let Some(extra) = rest.first() {
            rest.iter().for_each(|arg| _ = self.value(arg.value));
            let title = "the `__new__` of `object` only takes the class";
            let problem = Diagnostic::new("E0205", title, tree.span(extra.value), "this always raises `TypeError`");
            self.report(problem.help("leave it out: `__init__` gets all arguments anyway"));
            return Ty::Unknown;
        }
        if !self.can_be_empty(class) {
            let what = format!("making a `{}` with `__new__` is", self.out.known.name(Ty::Class(class)));
            self.report(Diagnostic::unsupported(&what, span));
            return Ty::Unknown;
        }
        self.out.addresses.extend(&family);
        family.iter().for_each(|&class| self.out.made.insert(class.into()));
        Ty::Class(class)
    }

    /// Whether an object that a `__new__` makes only goes to whoever called that, so that
    /// `__init__` is the first to see it.
    fn goes_to_init(&self, id: ExprId, class: ExprId) -> bool {
        let tree = self.tree;
        let Some(code) = self.current.map(|function| &tree.functions[function as usize]) else { return false };
        let own = tree.params(code).first().map(|param| param.name.sym);
        if code.name.sym != Sym::NEW || !matches!(tree[class], Expr::Name(sym) if Some(sym) == own) {
            return false;
        }
        let body = || (code.body.0.0..code.body.1.0).map(|at| tree[StmtId(at)].kind);
        if body().filter_map(StmtKind::sets).any(|(target, _)| Some(target.sym) == own) {
            return false;
        }
        let returned = |id: ExprId| body().any(|stmt| matches!(stmt, StmtKind::Return(Some(value)) if value == id));
        match tree[self.at].kind {
            StmtKind::Return(Some(value)) => value == id,
            StmtKind::Assign { target, value } if value == id => {
                let mut all = (code.exprs.0..code.exprs.1).map(|at| ExprId::new(at as usize));
                all.all(|at| !matches!(tree[at], Expr::Name(sym) if sym == target.sym) || returned(at))
            }
            _ => false,
        }
    }

    /// Notes that somebody can have an object of these classes before anything is in it.
    fn can_be_seen_empty(&mut self, id: ExprId, family: &[u16]) {
        for &class in family {
            let fields = &self.out.known.classes[class as usize].fields;
            let without: Vec<Sym> = fields.iter().filter(|f| f.default.is_none()).map(|f| f.name.sym).collect();
            let mut made = fields.iter().filter_map(|field| field.default);
            if made.any(|default| matches!(self.tree[default], Expr::Call { .. })) {
                let what = "keeping an object from `__new__` whose class has a `default_factory` is";
                self.report(Diagnostic::unsupported(what, self.tree.span(id)));
            }
            without.into_iter().for_each(|name| self.note_lack(class, name, true));
        }
    }

    /// Whether this is an object that a `__new__` just made: all in the `__new__` of its class, and
    /// what a variable gets from one elsewhere.
    pub(crate) fn is_made_here(&self, object: ExprId, class: u16) -> bool {
        let code =
            self.current.map(|function| &self.tree.functions[function as usize]).filter(|f| f.name.sym == Sym::NEW);
        let own = code.and_then(|code| code.class);
        own.is_some_and(|own| self.out.known.is_below(class, own as u16)) || self.is_from_new(self.current, object)
    }

    /// Whether this is a variable of a function, or of the module, that only gets new objects.
    pub(crate) fn is_from_new(&self, function: Option<u32>, object: ExprId) -> bool {
        let tree = self.tree;
        let Expr::Name(sym) = tree[object] else { return false };
        let body = function.map_or(0..tree.stmts.len() as u32, |function| {
            let (from, end) = tree.functions[function as usize].body;
            from.0..end.0
        });
        let sets = body.filter_map(|at| tree[StmtId(at)].kind.sets()).filter(|(target, _)| target.sym == sym);
        let mut values = sets.map(|(_, value)| value).peekable();
        let is_made = |id: ExprId| matches!(tree[id], Expr::Method { name: Sym::NEW, .. });
        values.peek().is_some() && values.all(|value| value.is_some_and(is_made))
    }

    /// Whether an object of a class can start without anything in it.
    fn can_be_empty(&self, class: u16) -> bool {
        let code = &self.tree.classes[class as usize];
        code.kind == ClassKind::Written && code.members == 0 && !self.out.known.is_exception(class)
    }

    /// Checks how a `__new__` is defined.
    pub(crate) fn new_method(&mut self, function: u32) {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let class = code.class.expect("it is a method") as u16;
        let result = self.out.signatures[function as usize].returns;
        let can_be_more = match result {
            Some(Ty::Maybe(_) | Ty::Union(_)) => {
                self.out.known.choices(result.expect("it is there")).iter().any(|ty| matches!(ty, Ty::Class(_)))
            }
            _ => false,
        };
        let what = if !self.can_be_empty(class) {
            format!("a `__new__` for `{}` is", self.out.known.name(Ty::Class(class)))
        } else if can_be_more {
            "a `__new__` that can give back something else is".to_string()
        } else {
            return;
        };
        self.report(Diagnostic::unsupported(&what, tree.name_span(code.name)));
    }

    /// `Name(...)` for a class with a `__new__`, which gets the same arguments as `__init__`.
    pub(crate) fn construct_by_new(&mut self, id: ExprId, class: u16, new: u32, args: &[Arg]) -> Ty {
        let known = &self.out.known.classes[class as usize];
        // It can be called for an object that is filled in already.
        self.distrusted.extend(known.init);
        let has_init = known.init.is_some() || known.taken.is_some();
        self.note_call(id, new);
        let before = self.problems.len();
        if has_init {
            self.fill_new(id, class, args);
            let is_once = |arg: &&Arg| matches!(self.out.types[arg.value.index()], Ty::Each(_));
            if let Some(arg) = args.iter().find(is_once) {
                let what = "a generator for both `__new__` and `__init__` is";
                self.report(Diagnostic::unsupported(what, self.tree.span(arg.value)));
            }
        }
        if self.problems.len() == before {
            self.arguments(id, new, args, 1);
        }
        let result = self.out.signatures[new as usize].returns.unwrap_or(Ty::Unknown);
        let Ty::Class(found) = result else { return result };
        if self.gives_new(new, 0) {
            self.out.gives_new.insert(new);
            return Ty::Class(class);
        }
        let ty = if self.out.known.is_below(class, found) { class } else { found };
        // Python calls the `__init__` of whatever class the object has.
        let init = |checker: &Self, class: u16| checker.out.known.classes[class as usize].init;
        let below: Vec<u16> = self.out.known.family(ty).filter(|&c| self.out.known.is_below(c, class)).collect();
        for part in below {
            if part == class || init(self, part) == init(self, class) {
                continue;
            }
            self.distrusted.extend(init(self, part));
            let before = self.problems.len();
            self.fill_new(id, part, args);
            if self.problems.len() > before {
                self.problems.truncate(before);
                self.out.no_init.insert((id, part));
            }
        }
        Ty::Class(ty)
    }

    /// Whether everything that a `__new__` gives back is a new object of exactly the class that it
    /// gets.
    fn gives_new(&self, function: u32, depth: u32) -> bool {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let Some(own) = tree.params(code).first().map(|param| param.name.sym).filter(|_| depth < 8) else {
            return false;
        };
        let body = || (code.body.0.0..code.body.1.0).map(|at| tree[StmtId(at)].kind);
        let is_made = |id: ExprId| {
            let Expr::Method { name: Sym::NEW, args } = tree[id] else { return false };
            let [object, class, ..] = tree.args[args.range()] else { return false };
            let above = match self.out.types[object.value.index()] {
                Ty::Super(class) => self.out.known.classes[class as usize].base,
                Ty::Type(class) => Some(class),
                _ => None,
            };
            let above = above.and_then(|above| self.out.known.classes[above as usize].method(Sym::NEW));
            matches!(tree[class.value], Expr::Name(sym) if sym == own)
                && above.is_none_or(|above| self.gives_new(above, depth + 1))
        };
        let mut sets = body().filter_map(StmtKind::sets);
        if sets.any(|(target, _)| target.sym == own) {
            return false;
        }
        body().all(|stmt| match stmt {
            StmtKind::Return(Some(value)) => match tree[value] {
                Expr::Name(sym) => {
                    let mut sets = body().filter_map(StmtKind::sets).filter(|(target, _)| target.sym == sym).peekable();
                    sets.peek().is_some() && sets.all(|(_, value)| value.is_some_and(is_made))
                }
                _ => is_made(value),
            },
            StmtKind::Return(None) => false,
            _ => true,
        })
    }
}

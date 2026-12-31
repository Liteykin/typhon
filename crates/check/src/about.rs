//! `f.__name__`, `C.__doc__` and the like: what Python knows about each class and function.

use crate::walk::Checker;
use crate::{Checked, Kind, Member, Ty, Types, Use};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{Builtin, ClassKind, Detail, Expr, ExprId, Fact, MethodKind, Name, StmtKind, Sym, Tree, listed};

/// What classes have besides, if they are written in a program.
const OF_CLASSES: &str = "__annotations__ __dict__ __firstlineno__ __match_args__ __static_attributes__ __weakref__";

/// Whose name and text a function has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    Function(u32),
    Class(u16),
    /// A method of an object of this class, which can have another one of a class below.
    Method(u16, Sym),
    /// An object of this class, which has a `__call__`.
    Object(u16),
    /// `len`
    BuiltIn(Builtin),
    /// `"a".upper`
    Part(Builtin, Sym),
    /// `operator.add`
    Operator(&'static str),
}

impl Origin {
    /// What is known about it. A class below can have another answer for a method.
    pub fn about(self, tree: &Tree, checked: &Checked, what: Detail) -> Fact {
        let text = |text: &str| Fact::Text(text.into());
        match (self, what) {
            (Origin::Function(function), _) => tree.about_function(function, what),
            (Origin::Object(class), Detail::Name | Detail::Qualified) => {
                what.missing_in(&tree.name_of_class(tree.classes[class as usize].name))
            }
            (Origin::Class(class) | Origin::Object(class), _) => tree.about_class(&tree.classes[class as usize], what),
            (Origin::Method(class, name), _) => match checked.known.classes[class as usize].method(name) {
                Some(function) => tree.about_function(function, what),
                None => Fact::Unknown,
            },
            (Origin::BuiltIn(_) | Origin::Part(..), Detail::Doc) => Fact::Unknown,
            (Origin::BuiltIn(builtin), Detail::Name | Detail::Qualified) => text(builtin.name()),
            (Origin::BuiltIn(_), Detail::Module) => text("builtins"),
            (Origin::Part(_, name), Detail::Name) => text(tree.symbols.name(name)),
            (Origin::Part(of, name), Detail::Qualified) => {
                Fact::Text(format!("{}.{}", of.name(), tree.symbols.name(name)))
            }
            (Origin::Part(..), Detail::Module) => Fact::Unknown,
            (Origin::Operator(name), Detail::Name | Detail::Qualified) => text(name),
            (Origin::Operator(_), Detail::Module) => text("_operator"),
            (Origin::Operator(_), Detail::Doc) => Fact::Unknown,
        }
    }
}

impl Checked {
    /// What a function that is a value was made of, by the class of that.
    pub fn origin(&self, tree: &Tree, class: u16) -> Option<Origin> {
        if tree.classes[class as usize].kind != ClassKind::Function {
            return Some(Origin::Object(class));
        }
        let number = tree.classes[class as usize].methods.0;
        let code = &tree.functions[number as usize];
        if let Some(name) = code.remarks.operator {
            return Some(Origin::Operator(name));
        }
        if !code.remarks.is_hidden || !code.inner.is_some_and(|inner| inner.is_alone) {
            return Some(Origin::Function(number));
        }
        // It only calls what stands in the place of a value.
        let StmtKind::Return(Some(call)) = tree[code.body.0].kind else { return None };
        match tree[call] {
            Expr::Method { name, args } => {
                self.origin_of_method(self.types[tree.args[args.start as usize].value.index()], name)
            }
            Expr::Call { callee, .. } => match self.scope.get(callee) {
                Use::Class(class) => Some(Origin::Class(class)),
                Use::Function(function) => Some(Origin::Function(function)),
                Use::Builtin(builtin) => Some(Origin::BuiltIn(builtin)),
                _ => None,
            },
            _ => None,
        }
    }

    /// Where an object of the library keeps the function that it stands for, such as one that
    /// `lru_cache` makes.
    pub fn wrapped(&self, tree: &Tree, class: u16) -> Option<u32> {
        let is_library = Source::is_library(tree.classes[class as usize].file as usize);
        let mut fields = self.known.classes[class as usize].fields.iter().filter(|_| is_library);
        fields.position(|field| tree.name(field.name) == "__wrapped__").map(|place| place as u32)
    }

    fn origin_of_method(&self, of: Ty, name: Sym) -> Option<Origin> {
        match of {
            Ty::Class(class) => Some(Origin::Method(class, name)),
            Ty::Type(class) => self.known.classes[class as usize].method(name).map(Origin::Function),
            Ty::BuiltIn(builtin) => Some(Origin::Part(builtin, name)),
            _ => self.known.builtin_of(of).map(|builtin| Origin::Part(builtin, name)),
        }
    }
}

impl Checker<'_, '_> {
    /// Whether the next step only asks what Python knows about this function, as in `f.__doc__`.
    /// Then it doesn't have to be a value.
    pub(crate) fn is_only_asked(&self, id: ExprId) -> bool {
        let is_it = |expr: &Expr| matches!(*expr, Expr::Attribute { object, name } if object == id && Detail::named(name).is_some());
        match &self.tree.exprs[id.index() + 1..] {
            // `getattr(f, "__doc__")`, which is an attribute from the second look on.
            [Expr::Str(_), next, ..] | [next, ..] => is_it(next),
            _ => false,
        }
    }

    /// The type of the `f` in `f.__doc__`, if that is the name of a function.
    pub(crate) fn asked_function(&mut self, id: ExprId, name: Name) -> Option<Ty> {
        let Use::Function(function) = self.locals.resolve(&self.out.scope, name.sym) else { return None };
        self.check_defined(name, function);
        Some(self.keep_origin(id, Origin::Function(function)))
    }

    /// The same for `object.name`, if that is a method.
    pub(crate) fn asked_method(&mut self, id: ExprId, object: ExprId, name: Sym) -> Option<Ty> {
        let of = self.out.types[object.index()];
        let origin = match of {
            Ty::Class(class) | Ty::ClassOf(class) | Ty::Type(class) => {
                let function = self.out.known.classes[class as usize].method(name)?;
                match (self.code_of(function).kind == MethodKind::Property, of) {
                    (true, Ty::Class(_)) => return None,
                    (_, Ty::Class(_) | Ty::ClassOf(_)) => Origin::Method(class, name),
                    _ => Origin::Function(function),
                }
            }
            _ => {
                self.is_method(object, name)?;
                self.out.origin_of_method(of, name)?
            }
        };
        Some(self.keep_origin(id, origin))
    }

    fn keep_origin(&mut self, id: ExprId, origin: Origin) -> Ty {
        self.out.details.insert(id, (Some(origin), Ty::Str));
        Ty::Mixed
    }

    /// The type of `object.__name__` and the others, if that isn't an attribute like all others.
    pub(crate) fn detail(&mut self, object: ExprId, what: Detail) -> Option<Ty> {
        let (of, span) = (self.out.types[object.index()], self.member_span(object, what.sym()));
        let origin = self.out.details.get(&object).and_then(|detail| detail.0);
        let ty = match of {
            _ if let Some(origin) = origin => {
                let facts = self.facts_of_origin(origin, what);
                self.type_of_facts(&facts, what, "this function", span)
            }
            Ty::Type(class) => {
                let class = &self.tree.classes[class as usize];
                let (fact, name) = (self.tree.about_class(class, what), self.tree.name(class.name));
                if fact == Fact::Own {
                    return None;
                }
                self.type_of_facts(&[fact], what, &format!("`{name}`"), span)
            }
            Ty::ClassOf(class) => {
                let facts = self.facts_of_family(class, what);
                self.type_of_facts(&facts, what, "a class", span)
            }
            Ty::BuiltIn(builtin) => {
                let fact = Origin::BuiltIn(builtin).about(self.tree, &self.out, what);
                self.type_of_facts(&[fact], what, &format!("`{}`", builtin.name()), span)
            }
            Ty::Maybe(_) => return None,
            _ if self.out.known.is_function(of) => {
                self.settle(object);
                if what == Detail::Doc { self.doc_of_value(object) } else { Ty::Str }
            }
            Ty::Class(class) if self.out.wrapped(self.tree, class).is_some() => {
                if what == Detail::Doc {
                    self.out.known.maybe(Ty::Str)
                } else {
                    Ty::Str
                }
            }
            Ty::Class(class) if matches!(what, Detail::Module | Detail::Doc) => {
                let facts = self.facts_of_object(class, what)?;
                let name = format!("a `{}`", self.tree.name(self.tree.classes[class as usize].name));
                self.type_of_facts(&facts, what, &name, span)
            }
            _ => return None,
        };
        self.out.details.insert(object, (origin, ty));
        Some(ty)
    }

    /// What to say about an attribute that Python itself gives a class, a function or an object, if
    /// this is one.
    pub(crate) fn is_of_python(&self, name: &str, ty: Ty, span: Span) -> Option<Diagnostic> {
        let has_it = |names: &str| names.split(' ').any(|known| known == name);
        let is_set = matches!(self.tree[self.at].kind,
            StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } if self.tree.span(place).hi == span.hi);
        let (is_one, help) = match ty {
            _ if self.out.known.is_function(ty) && is_set && Detail::in_text(name).is_some() => (
                true,
                "it works right after the `def`, if no default has to be computed, and `@functools.wraps(other)` does it as well",
            ),
            _ if self.out.known.is_function(ty) => {
                let is_one = has_it(listed::FUNCTION) || has_it("__func__ __self__ __wrapped__");
                (is_one, "`__name__`, `__qualname__`, `__module__` and `__doc__` work")
            }
            Ty::Type(_) | Ty::ClassOf(_) if is_set && Detail::in_text(name).is_some() => {
                (true, "write it into the class, as its name or as the text at its start")
            }
            Ty::Type(_) | Ty::ClassOf(_) => {
                let is_one = has_it(listed::TYPE) || has_it(listed::OBJECT) || has_it(OF_CLASSES);
                (is_one, "`__name__`, `__qualname__`, `__module__` and `__doc__` work")
            }
            _ => (has_it(listed::OBJECT), ""),
        };
        let problem = Diagnostic::unsupported(
            &format!("{} `{name}` of {} is", if is_set { "setting" } else { "reading" }, self.a(ty)),
            span,
        );
        is_one.then(|| if help.is_empty() { problem } else { problem.help(help) })
    }

    /// The type of `type(value).__doc__` and the others.
    pub(crate) fn detail_of_type(&mut self, id: ExprId, value: ExprId, what: Detail) -> Ty {
        let mut facts = vec![];
        for ty in self.out.known.alternatives(self.out.types[value.index()]) {
            match ty {
                Ty::Class(class) if !self.out.known.is_function(ty) => facts.extend(self.facts_of_family(class, what)),
                _ if what == Detail::Doc => facts.push(Fact::Unknown),
                _ => facts.push(Fact::Text(String::new())),
            }
        }
        let ty = self.type_of_facts(&facts, what, "this type", self.tree.span(id));
        self.out.details.insert(value, (None, ty));
        ty
    }

    /// What `getattr(value, "__doc__")` and the others can give, apart from an attribute like all
    /// others.
    pub(crate) fn type_of_detail(&mut self, object: Ty, what: Detail) -> Option<Ty> {
        let known = &self.out.known;
        let has_it = |ty: Ty| match ty {
            Ty::Class(class) => {
                known.is_function(ty)
                    || matches!(what, Detail::Module | Detail::Doc)
                    || self.out.wrapped(self.tree, class).is_some()
            }
            Ty::Function(_) | Ty::Type(_) | Ty::ClassOf(_) => true,
            _ => false,
        };
        let is_there = known.alternatives(object).into_iter().any(has_it);
        let ty = if what == Detail::Doc { self.out.known.maybe(Ty::Str) } else { Ty::Str };
        is_there.then_some(ty)
    }

    /// `f.__doc__` for a function that is a value.
    fn doc_of_value(&mut self, object: ExprId) -> Ty {
        if let Ty::Class(class) = self.out.types[object.index()]
            && self.out.known.classes[class as usize].kind == ClassKind::Function
        {
            let function = self.tree.classes[class as usize].methods.0;
            let remarks = &self.code_of(function).remarks;
            let has_text = matches!(self.tree.about_function(function, Detail::Doc), Fact::Text(_));
            if has_text && !remarks.is_hidden && remarks.renamed == [None; 4] {
                return Ty::Str;
            }
        }
        self.out.known.maybe(Ty::Str)
    }

    /// `x.__doc__` and `x.__module__`: an object has what its class has. None if it finds that like
    /// any other attribute.
    fn facts_of_object(&self, class: u16, what: Detail) -> Option<Vec<Fact>> {
        let known = &self.out.known;
        if known.is_any(Ty::Class(class)) || known.has(class, Sym::GET_ATTRIBUTE) {
            return None;
        }
        let fields = known.family(class).filter_map(|class| match known.classes[class as usize].member(what.sym()) {
            Some(Member::Field(at)) => Some((class, at)),
            _ => None,
        });
        let fields: Vec<(u16, u32)> = fields.collect();
        if !fields.is_empty() {
            // An object below doesn't have the one of its class like any other attribute.
            let is_mixed = fields.iter().any(|&(class, at)| self.has_class_value(class, at));
            return is_mixed.then(|| vec![Fact::Own]);
        }
        let facts = self.facts_of_family(class, what);
        (facts != [Fact::Own]).then_some(facts)
    }

    fn facts_of_family(&self, class: u16, what: Detail) -> Vec<Fact> {
        let is_written = |&class: &u16| self.out.known.classes[class as usize].kind == ClassKind::Written;
        let family = self.out.known.family(class).filter(is_written);
        let about = |class: u16| self.tree.about_class(&self.tree.classes[class as usize], what);
        let mut facts: Vec<Fact> = family.map(about).collect();
        facts.dedup();
        facts
    }

    fn facts_of_origin(&self, origin: Origin, what: Detail) -> Vec<Fact> {
        if let Origin::Function(function) = origin
            && self.code_of(function).remarks.renamed[what as usize].is_some()
        {
            // Another function decides.
            return vec![Fact::Text(String::new()), Fact::Nothing];
        }
        let Origin::Method(class, name) = origin else { return vec![origin.about(self.tree, &self.out, what)] };
        let family = self.out.known.family(class);
        family.map(|class| Origin::Method(class, name).about(self.tree, &self.out, what)).collect()
    }

    /// The type of whatever one of these answers gives. If only some are missing, the program
    /// stops where it needs one of them.
    fn type_of_facts(&mut self, facts: &[Fact], what: Detail, of: &str, span: Span) -> Ty {
        let name = self.tree.symbols.name(what.sym());
        if facts.contains(&Fact::Own) {
            let title = format!("`{name}` of {of} where the body of a class sets it is");
            let help = "a text at the start of the class works, and so does an attribute with another name";
            self.report(Diagnostic::unsupported(&title, span).help(help));
            return Ty::Unknown;
        }
        if facts.iter().all(|fact| *fact == Fact::Unknown) {
            let help = match what {
                Detail::Doc => "it works for classes and functions of the program that start with a text",
                Detail::Name => "it works for most classes and functions",
                _ => "it works for classes and functions of the program, and `__name__` works for all",
            };
            self.report(Diagnostic::unsupported(&format!("`{name}` of {of} is"), span).help(help));
            return Ty::Unknown;
        }
        let is_nothing = |fact: &Fact| *fact == Fact::Nothing;
        match (facts.iter().any(is_nothing), facts.iter().all(is_nothing)) {
            (_, true) => Ty::None,
            (true, false) if what == Detail::Doc => self.out.known.maybe(Ty::Str),
            _ => Ty::Str,
        }
    }
}

impl Types {
    /// The type of Python that a value has, if that has a name.
    pub(crate) fn builtin_of(&self, ty: Ty) -> Option<Builtin> {
        Some(match (ty, self.kind(ty)) {
            (Ty::Int, _) => Builtin::Int,
            (Ty::Bool, _) => Builtin::Bool,
            (Ty::Float, _) => Builtin::Float,
            (Ty::Str, _) => Builtin::Str,
            (Ty::Tuple(_), _) | (_, Some(Kind::Tuple)) => Builtin::Tuple,
            (_, Some(Kind::List)) => Builtin::List,
            (_, Some(Kind::Dict)) => Builtin::Dict,
            (_, Some(Kind::Set)) => Builtin::Set,
            (_, Some(Kind::Bytes)) => Builtin::Bytes,
            (_, Some(Kind::ByteArray)) => Builtin::ByteArray,
            _ => return None,
        })
    }
}

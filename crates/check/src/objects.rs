//! Classes and lists: which attributes there are, and what can be done with an object.

use crate::based::type_outside;
use crate::changes::changes_items;
use crate::clues::is_open;
use crate::dynamic::Need;
use crate::generators::Around;
use crate::narrow::Step;
use crate::text::TextMethod;
use crate::types::{Class, Field, ListMethod, Member};
use crate::walk::Checker;
use crate::{DictMethod, Kind, Place, SetMethod, Ty, Types, Use};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{
    Act, Arg, BinaryOp, Builtin, Detail, Expr, ExprId, Gives, Left, List, MethodKind, Name, StmtId, StmtKind, Sym, Way,
};

impl<'t> Checker<'t, '_> {
    /// Where a name after a dot stands.
    pub(crate) fn member_span(&self, object: ExprId, name: Sym) -> Span {
        let whole = self.tree.span(object);
        self.written_member(object, name).unwrap_or(whole)
    }

    /// The same, or `None` if the program doesn't say `object.name` there.
    fn written_member(&self, object: ExprId, name: Sym) -> Option<Span> {
        let text = self.tree.symbols.name(name);
        let from = self.tree.span(object).hi as usize;
        let end = self.source.range(self.source.file_of(from as u32)).end;
        let mut rest = &self.source.padded()[from..end];
        let mut dots = 0;
        loop {
            rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || matches!(c, ')' | '\\'));
            match rest.as_bytes().first()? {
                b'#' => rest = &rest[rest.find('\n')?..],
                b'.' if dots == 0 => (rest, dots) = (&rest[1..], 1),
                _ => break,
            }
        }
        let at = (end - rest.len()) as u32;
        (dots == 1 && rest.starts_with(text)).then(|| Span::new(at, at + text.len() as u32))
    }

    /// Finds the attribute that `object.name` refers to.
    pub(crate) fn field(&mut self, object: ExprId, name: Sym) -> Option<(usize, usize)> {
        self.presume_object(object);
        let ty = self.settle(object);
        let text = self.tree.symbols.name(name);
        let Ty::Class(number) = ty else {
            match ty {
                Ty::Unknown => {}
                Ty::Maybe(_) | Ty::None => self.might_be_none(object),
                _ => self.no_attribute(object, name, ty),
            }
            return None;
        };
        match self.out.known.classes[number as usize].member(name) {
            Some(Member::Field(index)) => return Some((number as usize, index as usize)),
            // `del` has its own words for that.
            Some(_) if matches!(self.tree[self.at].kind, StmtKind::Delete(_)) => {}
            Some(_) => {
                let what = format!("setting the method `{text}` is");
                self.report(Diagnostic::unsupported(&what, self.member_span(object, name)));
            }
            None => self.no_attribute(object, name, ty),
        }
        None
    }

    /// Whether `object.name` is a method that nobody calls here, and what it needs for that.
    pub(crate) fn is_method(&self, object: ExprId, name: Sym) -> Option<Left> {
        let text = self.tree.symbols.name(name);
        let of = self.out.types[object.index()];
        let kind = match of {
            Ty::BuiltIn(Builtin::List) => Some(Kind::List),
            Ty::BuiltIn(Builtin::Tuple) => Some(Kind::Tuple),
            Ty::BuiltIn(Builtin::Dict) => Some(Kind::Dict),
            Ty::BuiltIn(Builtin::Set) => Some(Kind::Set),
            Ty::BuiltIn(Builtin::Bytes) => Some(Kind::Bytes),
            Ty::BuiltIn(Builtin::ByteArray) => Some(Kind::ByteArray),
            _ => self.out.known.kind(of),
        };
        match (of, kind) {
            (Ty::Class(class) | Ty::Type(class), _) => {
                let Some(Member::Method(function)) = self.out.known.classes[class as usize].member(name) else {
                    return None;
                };
                match self.tree.functions[function as usize].kind {
                    MethodKind::Property => None,
                    MethodKind::Static | MethodKind::Class if matches!(of, Ty::Type(_)) => Some(Left::Owner),
                    _ if matches!(of, Ty::Type(_)) => Some(Left::Class),
                    _ => Some(Left::Object),
                }
            }
            (Ty::BuiltIn(_), Some(kind)) => self.kind_has_method(kind, text).then_some(Left::Type),
            (Ty::BuiltIn(Builtin::Str), _) => TextMethod::named(text).map(|_| Left::Type),
            _ => self.has_method(of, text).then_some(Left::Object),
        }
    }

    /// Whether a value of a built-in type has a method.
    pub(crate) fn has_method(&self, ty: Ty, name: &str) -> bool {
        match self.out.known.kind(ty) {
            Some(kind) => self.kind_has_method(kind, name),
            None => ty == Ty::Str && TextMethod::named(name).is_some(),
        }
    }

    /// Whether everything of a kind has a method.
    fn kind_has_method(&self, kind: Kind, name: &str) -> bool {
        match kind {
            Kind::List => ListMethod::named(name).is_some(),
            Kind::Tuple => ListMethod::of_tuples(name).is_some(),
            Kind::Dict => DictMethod::named(name).is_some(),
            Kind::Set => SetMethod::named(name).is_some(),
            Kind::Bytes | Kind::ByteArray => self.has_bytes_method(kind, name),
        }
    }

    /// The class with this name inside of the class of an object, or of one of its bases.
    pub(crate) fn nested_class(&self, ty: Ty, name: Sym) -> Option<String> {
        let tree = self.tree;
        let class = self.out.known.class_number(ty).filter(|_| !tree.nested.is_empty())?;
        let mut around = self.out.known.above(class);
        let inside = |class: u16| {
            let class = tree.classes[class as usize].name.sym;
            tree.nested.iter().find(|nested| nested.around == class && nested.name == name)
        };
        around.find_map(inside).map(|nested| tree.name_of_class(nested.class).into_owned())
    }

    #[cold]
    pub(crate) fn no_attribute(&mut self, object: ExprId, name: Sym, ty: Ty) {
        if self.changes_held(object, name, ty) {
            return;
        }
        let (span, text) = (self.member_span(object, name), self.tree.symbols.name(name));
        if self.is_later(object, name, ty) || self.is_argument(name, ty) {
            return;
        }
        if self.out.known.is_union(ty) {
            return self.not_in_all(object, name, ty);
        }
        if let Some(problem) = self.is_of_python(text, ty, span) {
            return self.report(problem);
        }
        let is_manager = matches!(name, Sym::ENTER | Sym::EXIT | Sym::ASYNC_ENTER | Sym::ASYNC_EXIT);
        if is_manager && self.written_member(object, name).is_none() {
            return self.no_manager(object, name, ty);
        }
        if let Some(problem) = self.only_for_generators(span, text, ty) {
            return self.report(problem);
        }
        if self.out.known.is_function(ty) && !text.starts_with("__") {
            let problem = Diagnostic::unsupported("an attribute of a function is", span);
            return self.report(problem.help("a class with a method `__call__` can have both"));
        }
        if let Ty::Class(class) = ty
            && self.tree.members[self.tree.classes[class as usize].names.range()].iter().any(|m| m.0.sym == name)
        {
            let whole = format!("{}.{text}", self.out.known.name(ty));
            let problem = Diagnostic::unsupported("reaching a member of an enum through another one is", span);
            let help = format!("`{whole}` is the same");
            let whole_span = self.tree.span(object).to(span);
            return self.report(match self.tree[object] {
                Expr::Name(_) => problem.fix(help, vec![(whole_span, whole)]),
                _ => problem.help(help),
            });
        }
        if let Some(whole) = self.nested_class(ty, name) {
            let whole_span = self.tree.span(object).to(span);
            let problem = Diagnostic::unsupported("reaching a class through an object is", span);
            let help = format!("`{whole}` is the same class");
            let is_name = matches!(self.tree[object], Expr::Name(_));
            return self.report(if is_name {
                problem.fix(help, vec![(whole_span, whole)])
            } else {
                problem.help(help)
            });
        }
        let members = match ty {
            Ty::Type(class) => &self.tree.members[self.tree.classes[class as usize].names.range()],
            _ => &[],
        };
        if self.has_missing(ty, name) {
            let title = format!("{} has no `{text}`, because what is in it has no order", self.a(ty));
            let problem = Diagnostic::new("E0203", title, span, "");
            return self.report(problem.help("give the class of that a `__lt__`"));
        }
        let title = match members.is_empty() {
            true => format!("{} has no attribute `{text}`", self.a(ty)),
            false => format!("`{}` has no member `{text}`", self.source.snippet(self.tree.span(object))),
        };
        let mut problem = Diagnostic::new("E0303", title, span, "");
        let mut known: Vec<&str> = vec![];
        let class = match ty {
            Ty::Class(class) | Ty::Type(class) | Ty::ClassOf(class) => Some(&self.out.known.classes[class as usize]),
            _ => None,
        };
        // The library has some for itself.
        let is_open = |&&(name, function): &&(Sym, u32)| {
            let span = self.tree.name_span(self.tree.functions[function as usize].name);
            !(self.tree.symbols.name(name).starts_with('_') && self.source.is_built_in(span))
        };
        if let Some(class) = class {
            problem = problem.also(self.tree.name_span(class.name), "defined here");
            known = class
                .fields
                .iter()
                .map(|f| f.name)
                .filter(|name| !self.source.is_built_in(self.tree.name_span(*name)))
                .map(|name| name.sym)
                .chain(class.methods.iter().filter(is_open).chain(&class.shared).map(|m| m.0))
                .chain(members.iter().map(|member| member.0.sym))
                .map(|s| self.tree.symbols.name(s))
                .collect();
            // The parser only read what the program mentions.
            let mut next = Some(class);
            while let Some(class) = next {
                let name = self.tree.name_span(class.name);
                if self.source.is_built_in(name) {
                    known.extend(typhon_syntax::methods_of_class(self.source, name));
                }
                next = class.base.map(|base| &self.out.known.classes[base as usize]);
            }
        } else if self.out.known.kind(ty) == Some(Kind::Tuple) {
            if let Some(method) = ListMethod::named(text).filter(|_| ListMethod::of_tuples(text).is_none()) {
                let problem = |what: &str| Diagnostic::new("E0203", format!("{what} a tuple"), span, "");
                return self.report(match method {
                    ListMethod::Copy => problem("nobody needs a copy of"),
                    _ => problem("nobody can change").help("make a new one, or use a `list`"),
                });
            }
            known = vec!["count", "index"];
        } else if self.out.known.has_bytes(ty) {
            if self.out.known.kind(ty) == Some(Kind::Bytes) && ListMethod::of_bytes(text).is_some() {
                let problem = Diagnostic::new("E0203", "nobody can change `bytes`", span, "");
                return self.report(problem.help("a `bytearray` can change"));
            }
            known = typhon_syntax::methods_of_bytes().collect();
            if self.out.known.kind(ty) == Some(Kind::ByteArray) {
                known.extend(ListMethod::ALL.iter().map(|m| m.0).filter(|name| ListMethod::of_bytes(name).is_some()));
            }
        } else if matches!(ty, Ty::List(_)) {
            known = ListMethod::ALL.iter().map(|m| m.0).collect();
        } else if let Ty::Dict(_) = ty {
            known = DictMethod::ALL.iter().map(|m| m.0).collect();
        } else if let Ty::Set(_) = ty {
            known = SetMethod::ALL.iter().map(|m| m.0).collect();
        } else if ty == Ty::Str {
            known = TextMethod::ALL.iter().map(|m| m.name).collect();
        }
        if self.out.known.is_function(ty) {
            known = Detail::ALL.iter().map(|what| self.tree.symbols.name(what.sym())).collect();
        } else if matches!(text, "__name__" | "__qualname__") {
            return self.report(problem.help(format!("its class has one: `type(...).{text}`")));
        }
        self.report(match self.closest(text, known.into_iter()) {
            Some(near) => problem.fix(format!("did you mean `{near}`?"), vec![(span, near.to_string())]),
            None if matches!(ty, Ty::Class(class) if self.out.known.is_exception(class)) => {
                problem.help("`str(...)` gives the text of an exception")
            }
            None if matches!(ty, Ty::Class(class) if self.tree.classes[class as usize].members == 0) => {
                problem.help("attributes are created in `__init__` or declared in the class")
            }
            None => problem,
        });
    }

    /// The same as [`Checker::presume`] for the object of an attribute, a method or an item. In an
    /// example and in a program without types, it needs no test for `None` before that. If the
    /// object is missing after all, this fails with Python's own exception.
    fn presume_object(&mut self, object: ExprId) {
        self.presume(object);
        if let ty @ Ty::Maybe(_) = self.out.types[object.index()]
            && self.source.presumes(self.tree.span(object).lo)
        {
            self.out.types[object.index()] = self.out.known.sure(ty);
            self.out.presumed.insert(object);
        }
    }

    #[cold]
    pub(crate) fn might_be_none(&mut self, id: ExprId) {
        if self.clues.is_some() {
            return self.note_needed(id);
        }
        let span = self.tree.span(id);
        let text = self.source.snippet(span);
        // Once is enough. The code after it only runs if it isn't.
        let found = self.out.types[id.index()];
        self.know(id, None);
        self.out.types[id.index()] = Ty::Unknown;
        let is_path = self.path(id).is_some() || matches!(self.tree[id], Expr::Attribute { .. });
        let title = if is_path { format!("`{text}` might be `None` here") } else { "this might be `None`".to_string() };
        let mut problem = Diagnostic::new("E0206", title, span, "");
        if let Some((first, ty)) = self.origin(id).filter(|origin| origin.0 != span) {
            problem = problem.also(first, format!("this is {}", self.a(ty)));
        }
        self.report(if is_path {
            let test = format!("test it first, for example with `if {text} is not None:`");
            let help = format!("{test}, or say that it always is there");
            match self.assertion(id).filter(|_| found != Ty::None) {
                Some(edit) if self.waits_for_none() => problem.fix(help, vec![edit]),
                Some(edit) => problem.safe_fix(help, vec![edit]),
                None => problem.help(test),
            }
        } else {
            problem.help("give it a name, then test that with `is not None`")
        });
    }

    /// Whether the program could catch what Python raises when it uses `None`. An `assert` fails with
    /// another exception.
    fn waits_for_none(&self) -> bool {
        let catches = |file: usize| {
            let text = self.source.text_of(file);
            ["AttributeError", "TypeError"].iter().any(|name| text.contains(name))
        };
        (0..self.source.files().len()).filter(|&file| !Source::is_library(file)).any(catches)
    }

    /// Where a variable or an attribute got a type that has `None` in it, and which.
    fn origin(&self, id: ExprId) -> Option<(Span, Ty)> {
        let (name, ty) = match self.tree[id] {
            Expr::Name(sym) => {
                let variable = match self.locals.resolve(&self.out.scope, sym) {
                    Use::Global(number) if self.current.is_some() => &self.out.module[number as usize],
                    Use::Local(number) | Use::Global(number) => &self.variables[number as usize],
                    _ => return None,
                };
                (variable.name(), variable.ty?)
            }
            Expr::Attribute { object, name } => {
                let class = self.out.known.class(self.out.types[object.index()])?;
                let field = class.fields.iter().find(|field| field.name.sym == name)?;
                (field.name, field.ty?)
            }
            _ => return None,
        };
        matches!(ty, Ty::Maybe(_)).then(|| (self.tree.name_span(name), ty))
    }

    /// Whether a class of the library keeps something under a name that has another value in Python.
    /// Then this was reported.
    fn is_only_inside(&mut self, id: ExprId, object: ExprId, name: Sym, of: Ty) -> bool {
        let (Ty::Class(class) | Ty::Type(class)) = of else { return false };
        if self.source.is_built_in(self.tree.span(id)) {
            return false;
        }
        let known = &self.out.known;
        let has = |class: u16| {
            let class = &known.classes[class as usize];
            class.fields.iter().any(|field| field.name.sym == name) || class.method(name).is_some()
        };
        // A class below can have what the one above lacks.
        let is_it = |&above: &u16| {
            Source::is_library(self.tree.classes[above as usize].file as usize) && has(above) == has(class)
        };
        let above: Vec<u16> = known.above(class).filter(is_it).collect();
        above.into_iter().any(|class| self.is_later(object, name, Ty::Class(class)))
    }

    pub(crate) fn attribute(&mut self, id: ExprId, object: ExprId, name: Sym) -> Ty {
        self.presume_object(object);
        self.need(object, Need::Member(name, false));
        if let Ty::Super(class) = self.out.types[object.index()] {
            return self.read_above(id, object, (class, name));
        }
        if let Some(what) = Detail::named(name)
            && let Some(ty) = self.detail(object, what)
        {
            return ty;
        }
        if let Some(ty) = self.read_by_hook(id, object, name) {
            return ty;
        }
        if self.is_only_asked(id)
            && let Some(ty) = self.asked_method(id, object, name)
        {
            return ty;
        }
        if self.has_different(object, name)
            && let Some(ty) = self.ask_all(id, object, name, None)
        {
            return ty;
        }
        if let Some(left) = self.is_method(object, name) {
            if self.is_new(object) {
                self.let_out(self.tree.span(object));
            }
            return self.callable(id, left);
        }
        let of = self.out.types[object.index()];
        if self.is_only_inside(id, object, name, of) {
            return Ty::Unknown;
        }
        if let Some(field) = self.tree.typed_field
            && self.tree.symbols.name(name) == "type"
            && self.is_field_of_data(of)
            && !self.source.is_built_in(self.tree.span(id))
        {
            self.report_type_of_field(id, field);
            return Ty::Str;
        }
        if let Some(ty) = self.shared(id, object, name) {
            return ty;
        }
        if self.out.known.has_text_arguments(self.tree, of, name) {
            return self.out.known.row_of(Ty::Str);
        }
        if self.clues.is_some() && is_open(self.out.types[object.index()]) {
            self.hint_member(object, self.tree.symbols.name(name));
        }
        match (of, self.tree.symbols.name(name)) {
            (Ty::Int | Ty::Bool, "real" | "imag" | "numerator" | "denominator") => return Ty::Int,
            (Ty::Float, "real" | "imag") => return Ty::Float,
            _ => {}
        }
        if name == Sym::OBJECT
            && let Some(ty) = self.object_of_error(id, object, of)
        {
            return ty;
        }
        let Some((class, index)) = self.field(object, name) else { return Ty::Unknown };
        if self.is_new(object) {
            let variable = self.building.as_ref().map_or(0, |b| b.first) + index as u32;
            if !self.flow.has(variable) && self.may_be_set(index) {
                self.note_lack(class as u16, name, true);
            } else if !self.flow.has(variable)
                && !std::mem::replace(&mut self.variables[variable as usize].reported, true)
            {
                let text = self.tree.symbols.name(name);
                let title = format!("`self.{text}` might not be set here");
                let problem = Diagnostic::new("E0301", title, self.tree.span(id), "");
                self.report(problem.help(format!("give `self.{text}` a value before this point on every path")));
            }
        }
        if self.out.known.can_miss(class as u16, index as u32) {
            self.check_pattern(id, object, name);
        }
        let declared = self.out.known.classes[class].fields[index].ty.unwrap_or(Ty::Unknown);
        self.narrowed(id, declared)
    }

    /// Whether this is what `fields` says about one field of a data class.
    fn is_field_of_data(&self, ty: Ty) -> bool {
        let Ty::Class(class) = ty else { return false };
        let name = self.out.known.classes[class as usize].name;
        self.tree.name(name).trim_end() == "Field"
            && self.source.files()[self.source.file_of(name.at)].module == "dataclasses"
    }

    #[cold]
    fn report_type_of_field(&mut self, id: ExprId, field: Name) {
        let problem = Diagnostic::unsupported("the `type` of a field that is no text is", self.tree.span(id));
        let problem = problem.also(self.tree.name_span(field), "this field has a type that is no text");
        self.report(problem.help("`from __future__ import annotations` makes a text of each type"));
    }

    /// The type of `object.name`, if that is a property or belongs to the class.
    pub(crate) fn shared(&mut self, id: ExprId, object: ExprId, name: Sym) -> Option<Ty> {
        let (class, is_class) = match self.out.types[object.index()] {
            Ty::Class(class) | Ty::ClassOf(class) => (class, false),
            Ty::Type(class) => (class, true),
            Ty::Super(class) => match self.part_of_base(id, object, name, class) {
                Some(ty) => return Some(ty),
                None => (class, true),
            },
            _ => return None,
        };
        let is_open = matches!(self.out.types[object.index()], Ty::ClassOf(_));
        let member = self.out.known.classes[class as usize].member(name);
        match member {
            Some(Member::Method(_) | Member::Field(_)) if is_open => {
                let what = format!("`{}` of a class that is only known while running is", self.tree.symbols.name(name));
                self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
                Some(Ty::Unknown)
            }
            None if is_open => {
                let (span, ty) = (self.tree.span(object), self.out.types[object.index()]);
                let mut found = self.finds_member(id, Some(object), ty);
                if found.is_none() && !self.lacks_member(ty, name) {
                    found = self.goes_into_enum(span, ty);
                }
                if found.is_some() {
                    return found;
                }
                self.no_attribute(object, name, Ty::ClassOf(class));
                Some(Ty::Unknown)
            }
            Some(Member::Method(function))
                if !is_class && self.tree.functions[function as usize].kind == MethodKind::Property =>
            {
                if self.is_new(object) {
                    self.set_new(self.tree.span(id), class, name, "property");
                }
                self.note_calls(id, class, name, function);
                self.needs_one_generator(id, class, name);
                let returns = self.result_of(function, class);
                // Whether it still gives that is tested when the program runs.
                Some(self.narrowed(id, returns))
            }
            Some(Member::Shared(variable)) => {
                let family: Vec<u16> = if is_class { vec![class] } else { self.out.known.family(class).collect() };
                for class in family {
                    if let Some(Member::Shared(number)) = self.out.known.classes[class as usize].member(name)
                        && self.current.is_some()
                    {
                        if !self.out.never_set.contains(&number) && !self.out.per_class.open.contains(&number) {
                            self.note_read(number);
                        }
                        self.out.module[number as usize].shared = true;
                    }
                }
                let is_below = |checker: &Self| {
                    let mut below =
                        checker.out.known.family(class).map(|c| checker.out.known.classes[c as usize].member(name));
                    let is_set = |number: u32| !checker.out.never_set.contains(&number);
                    below.any(|member| matches!(member, Some(Member::Shared(number)) if is_set(number)))
                };
                if !(self.out.never_set.contains(&variable) && !is_class && is_below(self)) && !self.exists(variable) {
                    let title = format!("`{}` isn't set yet", self.source.snippet(self.tree.span(id)));
                    self.report(Diagnostic::new("E0301", title, self.tree.span(id), ""));
                }
                let ty = self.shared_type(variable);
                Some(self.narrowed(id, ty))
            }
            _ if is_class => {
                match member {
                    Some(Member::Field(at)) if self.reads_default(id, class, (at, name)) => {}
                    Some(member) => {
                        let what = match member {
                            Member::Method(_) => "a property itself, without an object, is",
                            _ => "reading the default of an attribute from its class is",
                        };
                        self.report(Diagnostic::unsupported(what, self.tree.span(id)));
                    }
                    None => self.no_attribute(object, name, Ty::Type(class)),
                }
                Some(Ty::Unknown)
            }
            _ => None,
        }
    }

    /// The type of what all objects of a class share.
    pub(crate) fn shared_type(&self, variable: u32) -> Ty {
        let all = if self.current.is_some() { &self.out.module } else { &self.variables };
        all[variable as usize].ty.unwrap_or(Ty::Unknown)
    }

    fn can_change_items(&mut self, place: ExprId, object: ExprId) {
        let whole = self.out.types[object.index()];
        let kind = self.out.known.kind(whole);
        if let Ty::Union(_) = whole {
            let can_change =
                |known: &Types, ty: Ty| known.kind(ty).is_some_and(|kind| !kind.is_fixed()) && ty != Ty::Str;
            if !self.is_inside(object) && !self.might_be_other(object, whole, can_change) {
                let all = self.out.known.choices(whole);
                if !can_change(&self.out.known, all[0]) {
                    let title = format!("nobody can change {}", self.a(whole));
                    self.report(Diagnostic::new("E0203", title, self.tree.span(place), "").help("make a new one"));
                }
            }
        } else if matches!(whole, Ty::Tuple(_) | Ty::Str) || kind.is_some_and(Kind::is_fixed) {
            let (what, help) = match whole {
                Ty::Str => ("a text", "make a new one"),
                _ if kind == Some(Kind::Bytes) => ("`bytes`", "a `bytearray` can change"),
                _ => ("a tuple", "make a new one"),
            };
            let title = format!("nobody can change {what}");
            self.report(Diagnostic::new("E0203", title, self.tree.span(place), "").help(help));
        }
    }

    /// Checks what stands left of `=`, and gives it the type that it can hold.
    pub(crate) fn place(&mut self, id: ExprId) {
        // The last step isn't a read, so it is looked at here.
        self.walk(id.index());
        if let Expr::Item { object, .. } = self.tree[id]
            && self.is_based(self.out.types[object.index()])
        {
            let is_delete = matches!(self.tree[self.at].kind, StmtKind::Delete(_));
            self.plain_for(object, &[if is_delete { Sym::DELETE_ITEM } else { Sym::SET_ITEM }]);
        }
        let ty = match self.tree[id] {
            Expr::Attribute { object, name }
                if matches!(self.out.types[object.index()], Ty::Type(_) | Ty::ClassOf(_)) =>
            {
                let is_new = matches!(self.tree[self.at].kind, StmtKind::Put { .. } | StmtKind::PutSame { .. });
                let ty = match self.class_variable(object, name).filter(|_| is_new) {
                    Some(variable) => self.shared_type(variable),
                    None => {
                        let ty = self.shared(id, object, name).unwrap_or(Ty::Unknown);
                        let is_whole = matches!(self.tree[self.at].kind, StmtKind::Change { .. });
                        // What a test has shown doesn't say what else fits there.
                        self.shared_member(object, name).filter(|_| !is_whole).map_or(ty, |v| self.shared_type(v))
                    }
                };
                self.place_of_class(id, object, name);
                ty
            }
            // The function that sets it finds out what the object has.
            Expr::Attribute { .. } if self.is_only_own(id, false) => Ty::Unknown,
            Expr::Item { object, .. } if self.owner_of(object).is_some() => Ty::Unknown,
            Expr::Attribute { object, name } => {
                let is_hooked = self.sets_by_hook(id);
                if !is_hooked {
                    self.can_change(id, object, name);
                }
                let setter = self.setter(id);
                let is_outside = self.class_of(object).is_some_and(|class| {
                    self.out.known.classes[class].member(name).is_none()
                        && self.note_outside(object, name, class as u16)
                });
                if is_hooked && !self.is_field(id) {
                    // Only the method of the class says what this does.
                    self.out.types[id.index()] = Ty::Unknown;
                    self.next = id.index() + 1;
                    return;
                }
                let is_wrong = self.class_of(object).is_some_and(|class| self.check_slots(id, class as u16, name));
                let is_open = setter.is_none() && !is_outside && !is_wrong;
                let field = if is_open { self.field(object, name) } else { None };
                setter.map(|setter| self.set_type(setter.2)).unwrap_or_else(|| {
                    field.map_or(Ty::Unknown, |(c, f)| self.out.known.classes[c].fields[f].ty.unwrap_or(Ty::Unknown))
                })
            }
            // The first item that is set tells what the dictionary contains.
            Expr::Item { object, .. } if self.out.types[object.index()] == Ty::Empty(Kind::Dict) => Ty::Unknown,
            Expr::Item { object, .. } if self.asks_library(object) => self.out.types[object.index()],
            Expr::Item { object, index } if self.has_object(self.out.types[object.index()], &Act::Put) => {
                self.value(index);
                Ty::Unknown
            }
            Expr::Item { object, index } if let Ty::Class(_) = self.out.types[object.index()] => {
                // The method for it is found once there is a value.
                self.value(index);
                Ty::Unknown
            }
            Expr::Item { object, index } => {
                if self.has_any(index)
                    && let Some((key, _)) = self.out.known.entry(self.out.types[object.index()])
                    && !matches!(self.tree[self.at].kind, StmtKind::Delete(_))
                {
                    // It has to be one of its keys to be a new one.
                    self.fit(index, key, None);
                }
                let ty = self.item(object, index);
                self.sets_known_key(object, index);
                self.can_change_items(id, object);
                ty
            }
            _ => unreachable!("the parser only allows attributes and items"),
        };
        self.out.types[id.index()] = ty;
        self.next = id.index() + 1;
    }

    /// The variable of `Class.name`.
    fn class_variable(&self, class: ExprId, name: Sym) -> Option<u32> {
        self.shared_member(class, name).filter(|_| matches!(self.out.types[class.index()], Ty::Type(_)))
    }

    /// The same for `cls.name`, which nobody knows the class of.
    fn shared_member(&self, class: ExprId, name: Sym) -> Option<u32> {
        let (Ty::Type(class) | Ty::ClassOf(class)) = self.out.types[class.index()] else { return None };
        match self.out.known.classes[class as usize].member(name)? {
            Member::Shared(variable) => Some(variable),
            _ => None,
        }
    }

    /// Notes that code sets what all objects of a class share.
    fn place_of_class(&mut self, id: ExprId, object: ExprId, name: Sym) {
        if let Ty::ClassOf(class) = self.out.types[object.index()] {
            let family: Vec<u16> = self.out.known.family(class).collect();
            // Nothing is of a class that only exists as a part of others.
            let is_part = |class: u16| self.out.known.classes[class as usize].copy_of.is_some();
            let is_known = family.iter().all(|&class| is_part(class) || self.has_own_place(class, name));
            if !is_known {
                self.no_own_place(id, class, name);
            }
            for &class in &family {
                if let Some(Member::Shared(root)) = self.out.known.classes[class as usize].member(name) {
                    self.is_set_anywhere(root);
                }
            }
            if !is_known || family.len() == 1 {
                self.out.types[object.index()] = Ty::Type(class);
            }
        } else if let Ty::Type(class) = self.out.types[object.index()]
            && !self.has_own_place(class, name)
        {
            self.no_own_place(id, class, name);
        }
        if let Some(variable) = self.class_variable(object, name) {
            self.is_set_anywhere(variable);
        }
    }

    fn is_set_anywhere(&mut self, variable: u32) {
        let all = if self.current.is_some() { &mut self.out.module } else { &mut self.variables };
        (all[variable as usize].shared, all[variable as usize].outer) = (true, true);
    }

    /// Reports setting an attribute of a frozen class, or a property.
    fn can_change(&mut self, id: ExprId, object: ExprId, name: Sym) {
        let is_delete = matches!(self.tree[self.at].kind, StmtKind::Delete(_));
        if !is_delete && self.sets_argument(id) {
            return;
        }
        let Some(class) = self.out.known.class(self.out.types[object.index()]) else { return };
        let (text, span) = (self.tree.symbols.name(name), self.tree.span(id));
        let is_hidden = self.is_hidden_code();
        let is_delete = matches!(self.tree[self.at].kind, StmtKind::Delete(_));
        let can_be_done = || match self.out.known.class_number(self.out.types[object.index()]) {
            Some(class) if is_delete => self.deleter(class, name).is_some(),
            _ => self.setter(id).is_some(),
        };
        let what = if is_delete { "delete" } else { "set" };
        let problem = match class.member(name) {
            _ if is_delete && self.is_parsed(self.out.types[object.index()]) => {
                let what = "deleting an attribute of what a parser gives is";
                Diagnostic::unsupported(what, span).help("`vars(args).pop(\"name\")` works")
            }
            Some(Member::Field(index))
                if let Some(frozen) = self.frozen_for(class, name)
                    && !is_hidden
                    && !self.is_raw(id)
                    && !self.is_extra(object, index) =>
            {
                let class_name = self.tree.name_of_class(frozen);
                let title = format!("`{class_name}` is frozen, so nobody can {what} `{text}`");
                Diagnostic::new("E0203", title, span, "").also(self.tree.name_span(frozen), "defined here")
            }
            Some(Member::Method(function))
                if self.tree.functions[function as usize].kind == MethodKind::Property && !can_be_done() =>
            {
                let title = format!("`{text}` is a property, so nobody can {what} it");
                let first = self.tree.name_span(self.tree.functions[function as usize].name);
                if !is_delete && text == "args" && self.source.is_built_in(first) {
                    // Few programs do it, so the library is only then read with the method for it.
                    self.source.need_arguments();
                }
                Diagnostic::new("E0203", title, span, "").also(first, "defined here")
            }
            _ => return,
        };
        self.out.types[object.index()] = Ty::Unknown;
        self.report(problem);
    }

    /// The class, the name and the first of the methods that set this attribute, if it is a property.
    pub(crate) fn setter(&self, place: ExprId) -> Option<(u16, Sym, u32)> {
        let Expr::Attribute { object, name } = self.tree[place] else { return None };
        let setter = self.tree.setter(name)?;
        let Ty::Class(class) = self.out.types[object.index()] else { return None };
        let known = &self.out.known.classes[class as usize];
        let Some(Member::Method(_)) = known.member(name) else { return None };
        Some((class, setter, known.method(setter)?))
    }

    /// The name of the methods that delete an attribute, if it is a property that has them.
    pub(crate) fn deleter(&self, class: u16, name: Sym) -> Option<Sym> {
        let known = &self.out.known.classes[class as usize];
        self.tree
            .deleter(name)
            .filter(|&deleter| matches!(known.member(name), Some(Member::Method(_))) && known.method(deleter).is_some())
    }

    /// What a setter takes.
    fn set_type(&self, setter: u32) -> Ty {
        self.out.signatures[setter as usize].params.get(1).copied().unwrap_or(Ty::Unknown)
    }

    /// Whether an attribute is one that a class below a `NamedTuple` adds to the parts of it.
    fn is_extra(&self, object: ExprId, index: u32) -> bool {
        let ty = self.out.types[object.index()];
        let parts = self.is_named_tuple(ty).then(|| self.out.known.parts(self.plain_type(ty)));
        parts.flatten().is_some_and(|parts| index as usize >= parts.len())
    }

    /// The name of the class because of which nobody can change this attribute.
    fn frozen_for(&self, class: &Class, name: Sym) -> Option<Name> {
        let classes = &self.out.known.classes;
        let is_frozen = |class: &Class| class.data.is_some_and(|data| data.frozen);
        if is_frozen(class) || class.of.iter().any(|&part| is_frozen(&classes[part as usize])) {
            return Some(class.name);
        }
        let number = classes.iter().position(|known| known.name == class.name)?;
        let fields = self.frozen_fields(number as u16);
        fields.iter().find(|field| field.0 == name).map(|field| classes[field.1 as usize].name)
    }

    /// Checks all targets of `a = b.c = d[0] = value`. They stand before the value.
    pub(crate) fn places(&mut self, first: StmtId) {
        for index in first.0 as usize..self.tree.stmts.len() {
            match self.tree.stmts[index].kind {
                StmtKind::Put { place, .. } if index == first.0 as usize => self.place(place),
                StmtKind::PutSame { place, .. } => self.place(place),
                StmtKind::Assign { .. } if index == first.0 as usize => {}
                StmtKind::AssignSame { .. } => {}
                _ => return,
            }
        }
    }

    /// Sets an attribute or an item to a value.
    pub(crate) fn put(&mut self, place: ExprId, value: ExprId) {
        if self.put_own(place, value) {
            return;
        }
        if self.sets_by_hook(place) {
            return self.put_by_hook(place, value);
        }
        self.put_plain(place, value);
        self.note_set(place, false);
    }

    pub(crate) fn put_plain(&mut self, place: ExprId, value: ExprId) {
        let found = self.value(value);
        self.learn_argument(place, found);
        self.check_zone(place);
        if self.any_store(place, Some(value), value) || self.clues.is_some() && self.put_untyped(place, value) {
            return;
        }
        if let Expr::Item { object, index } = self.tree[place]
            && self.any_change_inside(object, index, Some(value))
        {
            return;
        }
        if let Expr::Item { object, index } = self.tree[place]
            && self.out.types[object.index()] == Ty::Empty(Kind::Dict)
        {
            let key = self.value(index);
            let dict = self.out.known.dict_of(key, found);
            self.decide(object, dict);
            self.settle(object);
            return;
        }
        if let Expr::Item { object, index } = self.tree[place]
            && let ty @ Ty::Class(_) = self.out.types[object.index()]
        {
            if self.special_call(value, ty, Sym::SET_ITEM, &[index, value]).is_none() {
                self.no_items(object, ty, Sym::SET_ITEM);
            }
            return;
        }
        if let Expr::Item { object, index } = self.tree[place]
            && let Some((key, _)) = self.out.known.entry(self.out.types[object.index()])
        {
            // More can be looked for than can be in there.
            self.fit(index, key, None);
        }
        if let Some((class, name, _)) = self.setter(place) {
            self.special_call(value, Ty::Class(class), name, &[value]);
            if let Expr::Attribute { object, name: property } = self.tree[place] {
                self.set_arguments(place, class, property);
                self.forget(Step::Attribute(property));
                if self.is_new(object) {
                    self.set_new(self.tree.span(place), class, name, "setter");
                }
            }
            return;
        }
        let wanted = self.out.types[place.index()];
        if let Expr::Attribute { object, name } = self.tree[place]
            && self.current.is_none()
            && let Some(variable) = self.class_variable(object, name)
            && matches!(self.out.types[object.index()], Ty::Type(class) if self.declares(class, name))
        {
            self.flow.set(variable, self.after());
        }
        let found = match self.tree[place] {
            Expr::Item { index, .. } if self.out.is_slice(self.tree, index) && self.is_based(found) => {
                self.plain_for(value, &[Sym::ITER])
            }
            Expr::Item { index, .. } if self.out.is_slice(self.tree, index) => {
                self.members_instead(value).unwrap_or(found)
            }
            _ => found,
        };
        if let Expr::Item { index, .. } = self.tree[place]
            && self.out.is_slice(self.tree, index)
            && self.out.known.has_bytes(wanted)
            && self.out.known.item(found) == Some(Ty::Int)
        {
            // `data[:2] = b"ab"`
            return;
        }
        if let (Expr::Item { index, .. }, Ty::List(_)) = (self.tree[place], wanted)
            && self.out.is_slice(self.tree, index)
            && found != wanted
            && self.replaces_part(value, found, wanted)
        {
            return;
        }
        let found = if wanted == Ty::Unknown { self.unmix(found) } else { found };
        let mut because = None;
        if let Expr::Attribute { object, name } = self.tree[place]
            && let Some(class) = self.class_of(object)
            && let Some(index) = self.out.known.classes[class].fields.iter().position(|f| f.name.sym == name)
        {
            let field = &self.out.known.classes[class].fields[index];
            if let Some(declared) = field.declared {
                if found != wanted {
                    self.learn_form(declared, found);
                }
                if self.tree.has_literals {
                    self.check_literals(value, declared, "declared here");
                }
            }
            let field = &self.out.known.classes[class].fields[index];
            because = Some((self.tree.name_span(field.name), "this decides its type"));
            if field.ty.is_none() && found != Ty::Unknown {
                // Its type couldn't be seen at first, and now it is known.
                let found = self.out.known.widened(found);
                self.out.known.classes[class].fields[index].ty = Some(found);
                if self.out.known.is_complete(found) && !self.out.known.has_lambda(found) {
                    self.lessons.is_new |= self.lessons.fields.insert((class, name), found).is_none();
                } else {
                    self.needs_type(place, found);
                }
            }
            if self.is_new(object) && !self.sets_by_hook(place) {
                self.set_field(index, place);
            }
        }
        if let Expr::Item { object, index } = self.tree[place] {
            self.check_part(self.out.types[object.index()], index, value);
        }
        // A call can still say what a `lambda` takes. If there is none, the end of this look decides.
        let is_open = wanted == Ty::Unknown && matches!(found, Ty::Lambda(_));
        if is_open || self.fit(value, wanted, because) {
            self.changed(place, wanted, self.in_its_place(value, found));
            if let Expr::Item { object, index } = self.tree[place]
                && let Ty::Union(_) = self.out.types[object.index()]
                && wanted != Ty::Unknown
            {
                self.fits_each(object, index, value);
            }
        }
    }

    /// `list[:2] = value` for something else that has items of the right type.
    fn replaces_part(&mut self, value: ExprId, found: Ty, wanted: Ty) -> bool {
        if self.out.known.has_bytes(wanted) && self.out.known.is_view(found) {
            self.wants_bytes_of_view(value);
            return true;
        }
        let item = self.out.known.item(wanted).unwrap_or(Ty::Unknown);
        let known = &self.out.known;
        let found = match found {
            Ty::Tuple(_) | Ty::Empty(Kind::Tuple) => self.as_items(value, item),
            // `(None,) * 3`
            Ty::List(_) if known.is_tuple(found) && known.item(found) == Some(Ty::None) => self.as_items(value, item),
            _ => found,
        };
        let known = &self.out.known;
        let items = match found {
            Ty::Str => vec![Ty::Str],
            Ty::Class(class) if known.range == Some(class) => vec![Ty::Int],
            Ty::Tuple(_) => known.parts(found).unwrap_or_default().to_vec(),
            Ty::List(_) if known.is_tuple(found) => known.item(found).into_iter().collect(),
            _ => return false,
        };
        if !items.iter().all(|&ty| known.fits(ty, item)) {
            let title = format!("this needs items of type `{}`", known.name(item));
            self.report(Diagnostic::new("E0201", title, self.tree.span(value), format!("this is {}", self.a(found))));
        }
        true
    }

    /// Gives the parts of a tuple the type of the items that they become. In `(None, 1)`, that says
    /// what isn't there.
    fn as_items(&mut self, tuple: ExprId, item: Ty) -> Ty {
        let known = &mut self.out.known;
        let count = known.parts(self.out.types[tuple.index()]).map_or(0, <[Ty]>::len);
        let (same, row) = (known.tuple_of(vec![item; count]), known.row_of(item));
        if count == 0 || self.adopt(tuple, same).is_some() || self.out.types[tuple.index()] != same {
            self.adopt(tuple, row);
        }
        self.out.types[tuple.index()]
    }

    fn only_shows_attributes(&mut self, span: Span) {
        let what = "changing the attributes of an object through their dictionary is";
        let problem = Diagnostic::unsupported(what, span);
        self.report(problem.help("`setattr` works with a name that is written there"));
    }

    pub(crate) fn no_items(&mut self, object: ExprId, ty: Ty, name: Sym) {
        if self.goes_into_enum(self.tree.span(object), ty).is_some() {
            return;
        }
        if self.is_attributes(ty) {
            return self.only_shows_attributes(self.tree.span(object));
        }
        let title = format!("{} has no `{}`", self.a(ty), self.tree.symbols.name(name));
        self.report(Diagnostic::new("E0203", title, self.tree.span(object), ""));
    }

    fn class_of(&self, object: ExprId) -> Option<usize> {
        match self.out.types[object.index()] {
            Ty::Class(number) => Some(number as usize),
            _ => None,
        }
    }

    /// What an attribute is from here on, and that it has a value now.
    pub(crate) fn set_attribute(&mut self, object: ExprId, index: usize, place: ExprId, (wanted, found): (Ty, Ty)) {
        if self.is_new(object) {
            self.set_field(index, place);
        }
        self.changed(place, wanted, found);
    }

    /// Notes that `__init__` sets an attribute.
    fn set_field(&mut self, index: usize, place: ExprId) {
        let after = self.after();
        let in_loop = self.flow.in_loop();
        let Some(building) = &mut self.building else { return };
        let (count, at) = &mut building.sets[index];
        *count += 1;
        *at = (!in_loop).then_some(place);
        let variable = building.first + index as u32;
        self.flow.set(variable, after);
    }

    /// Updates what is known after an attribute or an item got a new value.
    fn changed(&mut self, place: ExprId, wanted: Ty, found: Ty) {
        self.forget_place(place);
        if let Some(class) = self.learned(wanted, found)
            && let Some(path) = self.path(place)
        {
            self.add_fact(path, class);
        }
    }

    #[cold]
    fn needs_type(&mut self, place: ExprId, found: Ty) {
        if self.out.known.has_lambda(found) {
            // Its own problem says more.
            return;
        }
        let span = self.tree.span(place);
        let problem = Diagnostic::new("E0204", format!("`{}` needs a type", self.source.snippet(span)), span, "");
        let help = "write it down where the attribute is first set, such as `self.items: list[int] = []`";
        self.report(problem.help(help));
    }

    /// `self.name: ty = value`
    pub(crate) fn put_typed(&mut self, place: ExprId, ty: ExprId, value: Option<ExprId>) {
        self.place(place);
        self.skip_to(ty.index() + 1);
        let Expr::Attribute { object, .. } = self.tree[place] else { return };
        let is_first = |field: &Field| field.declared == Some(ty);
        let is_first = self.class_of(object).is_some_and(|c| self.out.known.classes[c].fields.iter().any(is_first));
        let is_hidden = self.current.is_some_and(|f| self.tree.functions[f as usize].remarks.is_hidden);
        if !is_first && !is_hidden && !self.is_new(object) && self.out.types[object.index()] != Ty::Unknown {
            let title = "an attribute is only declared in `__init__`";
            self.report(Diagnostic::new("E0202", title, self.tree.span(place), "").help("leave out the type here"));
        }
        if let Some(value) = value {
            self.expr(value);
            self.put(place, value);
        }
    }

    /// `place op= value`
    pub(crate) fn change(&mut self, place: ExprId, op: BinaryOp, value: ExprId) {
        self.walk(place.index());
        if !self.sets_by_hook(place) {
            self.change_plain(place, op, value);
            // Reading it may have shown which class an `Any` has.
            if self.sets_by_hook(place) && self.changes_space(place) {
                return self.change_by_hook(place);
            }
            self.needs_one_place(place, op);
            return self.note_set(place, false);
        }
        if self.is_field(place) || self.changes_descriptor(place) || self.changes_space(place) {
            self.change_plain(place, op, value);
            return self.change_by_hook(place);
        }
        self.expr(value);
        let text = self.source.snippet(self.tree.span(place));
        let what = format!("`{}=` for an attribute that the class doesn't mention is", op.symbol());
        let problem = Diagnostic::unsupported(&what, self.tree.span(place));
        self.report(problem.help(format!("write `{text} = {text} {} ...` instead", op.symbol())));
    }

    /// Reports `place op= value` for objects of several classes that keep the attribute in
    /// different ways.
    fn needs_one_place(&mut self, place: ExprId, op: BinaryOp) {
        let Expr::Attribute { object, name } = self.tree[place] else { return };
        let Ty::Class(class) = self.out.types[object.index()] else { return };
        let is_there = self.out.known.classes[class as usize].member(name).is_some();
        let is_asked = self.out.gets.contains_key(&place) && self.out.sets.contains_key(&place);
        if !is_there && !is_asked && self.out.types[place.index()] != Ty::Unknown {
            let what = format!("`{}=` for an attribute of several classes is", op.symbol());
            let problem = Diagnostic::unsupported(&what, self.tree.span(place));
            let object = self.source.snippet(self.tree.span(object));
            self.report(problem.help(format!("find out what `{object}` is first, for example with `isinstance`")));
        }
    }

    fn change_plain(&mut self, place: ExprId, op: BinaryOp, value: ExprId) {
        self.walk(place.index());
        let left = match self.tree[place] {
            Expr::Item { object, index } if self.asks_library(object) => self.any_place(place, object, index),
            Expr::Item { object, index } if let Some(ty) = self.split_place(place, object, index) => ty,
            _ => self.expr(place),
        };
        if self.clues.is_some() {
            self.expr(value);
            return self.change_untyped(place, op, value);
        }
        if let Expr::Item { object, index } = self.tree[place]
            && !self.out.helpers.contains_key(&Place::Whole(place))
        {
            self.sets_known_key(object, index);
            self.can_change_items(place, object);
            if self.out.is_slice(self.tree, index) {
                let what = format!("`{}=` on a slice is", op.symbol());
                self.report(Diagnostic::unsupported(&what, self.tree.span(place)));
            } else if let ty @ Ty::Union(_) = self.out.types[object.index()] {
                let what = format!("`{}=` on an item of {} is", op.symbol(), self.a(ty));
                let problem = Diagnostic::unsupported(&what, self.tree.span(place));
                let text = self.source.snippet(self.tree.span(place));
                self.report(problem.help(format!("write `{text} = {text} {} ...` instead", op.symbol())));
                self.out.types[place.index()] = Ty::Unknown;
                self.expr(value);
                return;
            }
        }
        if let Expr::Attribute { object, name } = self.tree[place] {
            self.can_change(place, object, name);
            if let Ty::Type(_) | Ty::ClassOf(_) = self.out.types[object.index()] {
                self.place_of_class(place, object, name);
            }
        }
        self.expr(value);
        let mut declared = left;
        if let Some((class, name, function)) = self.setter(place) {
            self.note_calls(value, class, name, function);
            declared = self.set_type(function);
            if left != Ty::Unknown && declared != Ty::Unknown && !self.out.known.fits(left, declared) {
                return self.becomes(place, declared, left);
            }
        }
        let right = self.more_or_value(op, left, value);
        if self.any_change(op, (left, declared), value).is_some() {
            if !self.any_store(place, None, value) {
                self.store_changed(place, value);
            }
            return;
        }
        if let Some(ty) = self.special_change(op, left, value, right) {
            if ty != Ty::Unknown && !self.out.known.fits(ty, declared) {
                self.becomes(place, left, ty);
            }
            self.store_changed(place, value);
            return;
        }
        if !self.store_changed(place, value) {
            return;
        }
        if left == Ty::Str {
            self.text_operation(place, op, (left, place), (right, value));
            return;
        }
        if matches!(left, Ty::List(_) | Ty::Dict(_) | Ty::Set(_) | Ty::Maybe(_)) {
            let span = self.tree.span(place);
            return self.update_object(span, op, (left, span), value);
        }
        let declared = match self.tree[place] {
            Expr::Attribute { object, name } if self.changes_descriptor(place) => {
                let class = self.out.known.class_number(self.out.types[object.index()]);
                class.and_then(|class| self.taken_by_descriptor(class, name)).unwrap_or(left)
            }
            Expr::Attribute { object, name } if self.class_of(object).is_some() && self.setter(place).is_none() => {
                self.field(object, name).and_then(|(c, f)| self.out.known.classes[c].fields[f].ty).unwrap_or(left)
            }
            Expr::Item { .. } => self.expected(place).unwrap_or(declared),
            _ => declared,
        };
        let ty = self.operation(self.tree.stmt_span(self.at), op, (left, place), (right, value), value);
        if ty != Ty::Unknown && left != Ty::Unknown && !self.out.known.fits(ty, declared) {
            self.becomes(place, left, ty);
        } else if left != declared {
            self.changed(place, declared, ty);
        }
    }

    /// The second half of `object[index] op= value` for an object that has its own way to do
    /// that. Returns whether there is no problem.
    fn store_changed(&mut self, place: ExprId, value: ExprId) -> bool {
        if self.split_store(place, None, value) {
            return true;
        }
        let Expr::Item { object, index } = self.tree[place] else { return true };
        let ty @ Ty::Class(_) = self.out.types[object.index()] else { return true };
        let is_there = self.special_call(value, ty, Sym::SET_ITEM, &[index]).is_some();
        if !is_there {
            self.no_items(object, ty, Sym::SET_ITEM);
        }
        is_there
    }

    fn becomes(&mut self, place: ExprId, left: Ty, ty: Ty) {
        let text = self.source.snippet(self.tree.span(place));
        let title = format!("`{text}` is {}, so it can't become {}", self.a(left), self.a(ty));
        let problem =
            Diagnostic::new("E0202", title, self.tree.stmt_span(self.at), format!("this makes it {}", self.a(ty)));
        let is_counted = |object: ExprId| self.out.known.name(self.out.types[object.index()]).starts_with("Counter[");
        self.report(match self.tree[place] {
            Expr::Item { object, .. } if ty == Ty::Float && is_counted(object) => {
                problem.help("a `Counter` only counts in whole numbers, but a `defaultdict(float)` adds up any")
            }
            _ => problem,
        });
    }

    /// The type of `object[index]`.
    pub(crate) fn item(&mut self, object: ExprId, index: ExprId) -> Ty {
        self.presume_object(object);
        let (list, at) = (self.settle(object), self.value(index));
        if self.clues.is_some() && self.note_open_item(object, index, None) && list == Ty::Unknown {
            return self.item_of_open(object).unwrap_or(Ty::Unknown);
        }
        let list = match list {
            // `object[index] += 1` does both.
            Ty::Class(_) if self.is_changed_item(object) => {
                self.plain_for(object, &[Sym::GET_ITEM, Sym::SET_ITEM, Sym::MISSING_ITEM])
            }
            Ty::Class(_) => self.plain_for(object, &[Sym::GET_ITEM, Sym::MISSING_ITEM]),
            _ => list,
        };
        let at = match (list, at) {
            (Ty::List(_) | Ty::Tuple(_) | Ty::Str, Ty::Class(_)) => {
                self.plain(index);
                self.whole(index)
            }
            (Ty::List(_) | Ty::Tuple(_) | Ty::Str, Ty::Union(_)) => self.whole(index),
            _ => at,
        };
        if matches!(list, Ty::List(_) | Ty::Tuple(_) | Ty::Str) && self.out.is_slice(self.tree, index) {
            return self.slice((object, list), index);
        }
        if let Some(ty) = self.special_call(index, list, Sym::GET_ITEM, &[index]) {
            return ty;
        }
        match list {
            Ty::List(_) | Ty::Str => {}
            Ty::Dict(_) => return self.item_of_dict(list, index),
            Ty::Tuple(_) if let Some(place) = self.tree.literal_int(index) => {
                return self.part_of_tuple(list, place, index);
            }
            Ty::Tuple(_) if self.out.known.parts(list).is_some_and(|parts| !parts.is_empty()) => {}
            Ty::Unknown => return Ty::Unknown,
            Ty::Maybe(_) | Ty::None => {
                self.might_be_none(object);
                return Ty::Unknown;
            }
            _ if self.only_some_have(object, index) => return Ty::Unknown,
            _ if let Some(item) = self.item_of_each(list, index) => return item,
            _ if self.might_be_other(object, list, Types::has_items) => return Ty::Unknown,
            Ty::Union(_) if self.out.known.choices(list).iter().any(|&ty| self.out.known.has_items(ty)) => {
                let what = format!("an item of {} is", self.a(list));
                self.report(Diagnostic::unsupported(&what, self.tree.span(object)));
                return Ty::Unknown;
            }
            _ if let Some(ty) = self.goes_into_enum(self.tree.span(object), list) => return ty,
            _ => {
                let title = format!("{} has no items", self.a(list));
                self.report(Diagnostic::new("E0203", title, self.tree.span(object), ""));
                return Ty::Unknown;
            }
        }
        if self.might_be_slice(index, at) {
            return Ty::Unknown;
        }
        if !matches!(at, Ty::Int | Ty::Bool | Ty::Unknown) {
            let what = match self.out.known.kind(list) {
                _ if list == Ty::Str => "text",
                _ if self.out.known.is_tuple(list) => "a tuple",
                Some(Kind::Bytes) => "`bytes`",
                Some(Kind::ByteArray) => "a `bytearray`",
                _ => "a list",
            };
            let title = format!("{what} is indexed with a whole number, not {}", self.a(at));
            self.report(Diagnostic::new("E0203", title, self.tree.span(index), ""));
        }
        match list {
            Ty::Str => Ty::Str,
            Ty::Tuple(_) => self.any_part(object, list),
            _ => self.out.known.item(list).unwrap_or(Ty::Unknown),
        }
    }

    /// The type of a part of a tuple if nobody knows which one it is.
    fn any_part(&mut self, id: ExprId, tuple: Ty) -> Ty {
        let Ty::Tuple(number) = tuple else { return Ty::Unknown };
        let part = self.out.known.same_parts(tuple).or_else(|| self.common_part(id, tuple));
        let part = part.unwrap_or_else(|| {
            let parts = self.out.known.parts(tuple).unwrap_or_default().to_vec();
            let part = self.union_of(&parts);
            self.out.known.mixed_parts.insert(number, part);
            part
        });
        // Loops go over a list with the same parts, and a table of numbers is one, too.
        self.out.known.list_of(part);
        part
    }

    /// Some of the items of a list, or some of the parts of a tuple.
    fn slice(&mut self, (object, whole): (ExprId, Ty), id: ExprId) -> Ty {
        let Some(parts) = self.out.known.parts(whole).map(<[Ty]>::to_vec) else { return whole };
        match self.tree.slice_of(id, parts.len()) {
            Some(places) => self.out.known.tuple_of(places.into_iter().map(|place| parts[place]).collect()),
            // Nobody knows how many there will be.
            None => self.as_row(object, whole, "a slice of a tuple whose parts have different types is"),
        }
    }

    /// Reports an index that is a `slice` or a number, and nobody knows which one.
    fn might_be_slice(&mut self, index: ExprId, ty: Ty) -> bool {
        let known = &self.out.known;
        let is_slice = |ty: Ty| matches!(ty, Ty::Class(class) if known.slice == Some(class));
        if !matches!(ty, Ty::Union(_)) || !known.choices(ty).iter().any(|&ty| is_slice(ty)) {
            return false;
        }
        let problem = Diagnostic::unsupported("an index that can also be a `slice` is", self.tree.span(index));
        self.report(problem.help("find out which one it is first, with `isinstance(..., slice)`"));
        true
    }

    /// An object gets `1:3` between the brackets as a `slice`.
    pub(crate) fn slice_as_value(&mut self, index: ExprId) {
        let Expr::Slice(bounds) = self.tree[index] else { return };
        let Some(class) = self.out.known.slice else { return };
        self.out.types[index.index()] = Ty::Class(class);
        if self.clues.is_none() {
            let (name, bounds) = (self.tree.classes[class as usize].name.sym, &self.tree.items[bounds.range()]);
            self.becomes_call_with(index, name, bounds);
            self.out.types[index.index()] = Ty::Unknown;
        }
    }

    /// The parts of a tuple have types of their own.
    fn part_of_tuple(&mut self, tuple: Ty, at: i64, index: ExprId) -> Ty {
        let parts = self.out.known.parts(tuple).unwrap_or_default();
        let count = parts.len() as i64;
        if let Some(&ty) = parts.get(if at < 0 { at + count } else { at } as usize) {
            return ty;
        }
        let title = format!("a tuple with {count} parts has no part {at}");
        self.report(Diagnostic::new("E0203", title, self.tree.span(index), "").note("the first one is number 0"));
        Ty::Unknown
    }

    /// A part of something that is taken apart, as in `a, b = value`.
    pub(crate) fn part(&mut self, id: ExprId, of: ExprId, index: u16, count: u16) -> Ty {
        if let Some(item) = self.part_of_items(of) {
            return item;
        }
        self.presume(of);
        self.plain_tuple(of);
        let ty = self.settle(of);
        let found = match (ty, self.out.known.parts(ty)) {
            (Ty::Unknown, _) => return Ty::Unknown,
            (_, Some(parts)) if parts.len() == count as usize => return parts[index as usize],
            (_, Some(parts)) => parts.len(),
            (Ty::List(_), _) => return self.out.known.item(ty).unwrap_or(Ty::Unknown),
            (Ty::Maybe(_), _) => {
                self.might_be_none(of);
                return Ty::Unknown;
            }
            (Ty::Union(_), _) if let Some(parts) = self.part_of_each(ty, index, count) => {
                return self.union_of(&parts);
            }
            _ => {
                self.value(of);
                if !self.might_be_other(of, ty, Types::is_container) && self.out.types[of.index()] != Ty::Unknown {
                    let is_possible = self.out.known.choices(ty).iter().any(|&ty| self.out.known.is_container(ty));
                    self.report(if is_possible {
                        let what = format!("taking {} apart is", self.a(ty));
                        Diagnostic::unsupported(&what, self.tree.span(of))
                            .help("find out which of them it is first, for example with `match`")
                    } else {
                        let title = format!("{} can't be taken apart", self.a(ty));
                        Diagnostic::new("E0203", title, self.tree.span(of), "")
                    });
                    self.out.types[of.index()] = Ty::Unknown;
                }
                return Ty::Unknown;
            }
        };
        // Once is enough for all parts.
        self.out.types[of.index()] = Ty::Unknown;
        let title = format!("this has {found} parts, but {count} names wait for them");
        let problem = Diagnostic::new("E0201", title, self.tree.span(of), format!("this is {}", self.a(ty)));
        self.report(problem.also(self.tree.span(id), "the first name"));
        Ty::Unknown
    }

    /// The type of each part of something that isn't a list, but that a loop can go over.
    fn part_of_items(&mut self, of: ExprId) -> Option<Ty> {
        if let Some(&list) = self.out.apart.get(&of) {
            return self.out.known.item(list);
        }
        self.need(of, Need::Parts);
        self.members_instead(of);
        if self.is_based(self.out.types[of.index()]) {
            self.plain_for(of, &[Sym::ITER]);
        }
        let known = &self.out.known;
        let ty = self.out.types[of.index()];
        let can_loop = match ty {
            Ty::Str | Ty::Each(_) | Ty::Dict(_) | Ty::Set(_) => true,
            Ty::Class(_) => !self.is_named_tuple(ty) && self.item_by_type(ty).is_some(),
            // One with only tuples of the same length can say more about each part.
            Ty::Union(_) => known.choices(ty).iter().any(|&ty| known.parts(ty).is_none() && known.item(ty).is_some()),
            _ => false,
        };
        if !can_loop {
            return None;
        }
        let item = self.items(of);
        if item != Ty::Unknown {
            let list = self.out.known.list_of(item);
            self.out.apart.insert(of, list);
        }
        Some(item)
    }

    /// The same part of every tuple that a value can be, if all of them have as many.
    fn part_of_each(&self, ty: Ty, index: u16, count: u16) -> Option<Vec<Ty>> {
        let known = &self.out.known;
        let part = |ty: &Ty| known.parts(*ty).filter(|parts| parts.len() == count as usize).map(|p| p[index as usize]);
        known.choices(ty).iter().map(part).collect()
    }

    /// What `a, *b = value` takes apart: the parts of a tuple, or else the type of the items.
    pub(crate) fn parts_of(&mut self, of: ExprId, least: u16) -> Result<Vec<Ty>, Ty> {
        self.plain_tuple(of);
        let ty = self.settle(of);
        let Some(parts) = self.out.known.parts(ty) else {
            // The rules for lists don't depend on how many names there are.
            return Err(self.part_of_items(of).unwrap_or_else(|| self.part(of, of, 0, least)));
        };
        if parts.len() < least as usize {
            let title = format!("this has {} parts, but at least {least} are needed", parts.len());
            let problem = Diagnostic::new("E0201", title, self.tree.span(of), format!("this is {}", self.a(ty)));
            self.out.types[of.index()] = Ty::Unknown;
            self.report(problem);
            return Err(Ty::Unknown);
        }
        Ok(parts.to_vec())
    }

    pub(crate) fn tuple(&mut self, items: List) -> Ty {
        let items = &self.tree.items[items.range()];
        // `isinstance` can take several classes.
        let is_class = |i: &ExprId| match self.out.types[i.index()] {
            Ty::BuiltIn(builtin) => Types::is_type(builtin),
            ty => matches!(ty, Ty::Type(_)),
        };
        if !items.is_empty() && items.iter().all(is_class) {
            return self.out.types[items[0].index()];
        }
        if items.iter().any(|&i| matches!(self.tree[i], Expr::Spread(_))) {
            return self.tuple_with_more(items);
        }
        let types = items.iter().map(|&i| self.value(i)).collect();
        self.out.known.tuple_of(types)
    }

    /// `(a, *more)`, which has a known length if everything that is unpacked has one.
    fn tuple_with_more(&mut self, items: &[ExprId]) -> Ty {
        let mut parts = vec![];
        for &id in items {
            let Expr::Spread(more) = self.tree[id] else {
                parts.push(self.value(id));
                continue;
            };
            let ty = self.out.types[more.index()];
            if ty == Ty::Empty(Kind::Tuple) {
                continue;
            }
            let Some(more) = self.out.known.parts(ty) else {
                let items: Vec<_> = items.iter().map(|&i| (i, self.value_or_items(i))).collect();
                let ty = self.agree(&items, "a tuple of any length needs parts of the same type");
                let ty = self.out.known.widened(ty);
                return self.out.known.row_of(ty);
            };
            parts.extend(more);
            self.out.types[id.index()] = ty;
        }
        self.out.known.tuple_of(parts)
    }

    /// The type that all parts of a tuple can have, if it is written out right here.
    fn common_part(&mut self, id: ExprId, tuple: Ty) -> Option<Ty> {
        let parts = self.out.known.parts(tuple)?.to_vec();
        let (&first, others) = parts.split_first()?;
        let all = others.iter().try_fold(first, |all, &part| self.out.known.join(all, part))?;
        if let Ty::Lambda(_) = self.out.known.sure(all) {
            if parts.contains(&Ty::None) {
                let same = self.out.known.tuple_of(vec![all; parts.len()]);
                self.adopt(id, same);
            }
            return Some(all);
        }
        if self.clues.is_some() {
            return self.out.known.is_function(all).then_some(all);
        }
        let all = self.out.known.widened(all);
        let same = self.out.known.tuple_of(vec![all; parts.len()]);
        let fits = self.adopt(id, same).is_none();
        (fits && self.out.types[id.index()] == same).then_some(all)
    }

    /// In `(1, "a", None)`, what isn't there is one of the others. Which one makes no difference to
    /// a loop, which gets an `int | str | None`. An empty list doesn't say enough for that.
    fn name_what_is_missing(&mut self, id: ExprId, tuple: Ty) {
        let parts = self.out.known.parts(tuple).unwrap_or_default().to_vec();
        let Some(&other) = parts.iter().find(|&&ty| self.out.known.is_complete(ty)) else { return };
        if self.clues.is_some() || !parts.contains(&Ty::None) {
            return;
        }
        let known = &mut self.out.known;
        let other = known.widened(other);
        let other = known.maybe(other);
        let named = known.tuple_of(parts.into_iter().map(|ty| if ty == Ty::None { other } else { ty }).collect());
        self.adopt(id, named);
    }

    /// Checks what a list gets from something else that a loop can go over.
    pub(crate) fn more_items(&mut self, more: ExprId, item: Ty) {
        let found = self.items(more);
        if !self.out.known.fits(found, item) {
            let (found, item) = (self.out.known.name(found), self.out.known.name(item));
            let title = format!("these are of type `{found}`, and the list has `{item}`");
            self.report(Diagnostic::new("E0201", title, self.tree.span(more), ""));
        }
    }

    /// What a loop gets from `items`.
    pub(crate) fn items(&mut self, id: ExprId) -> Ty {
        self.presume(id);
        self.need(id, Need::Items);
        let tuple = match (self.out.types[id.index()], &self.tree[id]) {
            (Ty::Type(_), Expr::Tuple(_)) => self.value(id),
            (ty, _) => ty,
        };
        if let Ty::Tuple(_) = tuple {
            // In `(1, None)`, the other part says what isn't there.
            if self.common_part(id, tuple).is_none() {
                self.name_what_is_missing(id, tuple);
            }
        }
        if matches!(self.plain_type(tuple), Ty::Str | Ty::Tuple(_)) || self.is_based(tuple) {
            self.plain_for(id, &[Sym::ITER]);
        }
        match self.settle(id) {
            list @ (Ty::List(_) | Ty::Dict(_) | Ty::Set(_) | Ty::Each(_)) => {
                if let Ty::Each(_) = list {
                    self.note_step(id);
                }
                self.out.known.item(list).unwrap_or(Ty::Unknown)
            }
            tuple @ Ty::Tuple(_) if self.out.known.parts(tuple).is_some_and(|parts| parts.is_empty()) => {
                let title = "this tuple is always empty, so nothing says what a loop over it gives";
                let problem = Diagnostic::new("E0201", title, self.tree.span(id), "");
                self.report(problem.help("a type such as `tuple[int, ...]` says what can be in it"));
                Ty::Unknown
            }
            tuple @ Ty::Tuple(_) => self.any_part(id, tuple),
            Ty::Str | Ty::Unknown => self.out.types[id.index()],
            Ty::Maybe(_) | Ty::None => {
                self.might_be_none(id);
                Ty::Unknown
            }
            Ty::Class(class) if let Some(item) = self.iterate(id, class, Sym::ITER) => item,
            ty if let Some(item) = self.items_of_each(ty) => item,
            ty @ Ty::Class(_) if let Some(item) = self.iterate_by_place(id, ty, false) => item,
            _ if let Some(item) = self.split_items(id, Act::Loop) => item,
            ty if self.might_be_other(id, ty, |known, ty| ty == Ty::Str || known.is_container(ty)) => Ty::Unknown,
            ty @ Ty::Union(_) if self.out.known.choices(ty).iter().any(|&ty| self.out.known.is_container(ty)) => {
                let what = format!("a loop over {} is", self.a(ty));
                self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
                Ty::Unknown
            }
            _ if let Some(all) = self.members_instead(id) => self.out.known.item(all).unwrap_or(Ty::Unknown),
            ty if let Some(ty) = self.goes_into_enum(self.tree.span(id), ty) => ty,
            ty => {
                let title = format!("a loop can't go over {}", self.a(ty));
                let problem = Diagnostic::new("E0203", title, self.tree.span(id), "");
                self.report(match ty {
                    Ty::Int => problem.help("to count, use `range(...)`"),
                    _ if self.out.known.special(ty, Sym::ASYNC_ITER).is_some() => {
                        problem.help("`async for` does, inside an `async def`")
                    }
                    Ty::Class(_) => problem.help("its class needs the method `__iter__`"),
                    _ => problem,
                });
                Ty::Unknown
            }
        }
    }

    /// Starts a comprehension: its variable hides others with the same name until the end.
    pub(crate) fn each(&mut self, id: ExprId, target: Name, items: ExprId) -> Ty {
        let ty = self.items(items);
        if !self.flow.facts.is_empty() {
            self.forget_in_rounds(id);
        }
        let around = Around { facts: self.flow.facts.clone(), tries: self.tries };
        self.tries += self.is_held(items) as u32;
        self.enter(id, target, ty, Some(around));
        self.note_pattern(target.sym, items);
        if self.clues.is_some() {
            self.note_items(self.variables.len() as u32 - 1, items);
        }
        ty
    }

    /// The same for a part of an item.
    pub(crate) fn bind(&mut self, id: ExprId, target: Name, value: ExprId) -> Ty {
        let ty = self.value(value);
        self.enter(id, target, ty, None);
        self.note_pattern(target.sym, value);
        if self.clues.is_some() {
            self.note_bound(self.variables.len() as u32 - 1, value);
        }
        ty
    }

    fn enter(&mut self, id: ExprId, target: Name, ty: Ty, around: Option<Around>) {
        let number = self.hide(target);
        self.variables[number as usize].ty = Some(ty);
        self.flow.add(self.at);
        self.out.each.insert(id, number);
        let shadow = self.locals.shadow(target.sym, number);
        self.shadows.push((shadow, around));
        self.forget_variable(target.sym);
    }

    pub(crate) fn comprehension(&mut self, id: ExprId, gives: Gives, test: Option<ExprId>, item: ExprId) -> Ty {
        if let Some(test) = test {
            self.test(test);
        }
        let ty = match self.out.types[item.index()] {
            Ty::Mixed if self.is_only_tested(id) => Ty::Bool,
            _ => self.value(item),
        };
        loop {
            let (shadow, around) = self.shadows.pop().expect("a comprehension starts with its loop");
            self.locals.restore(shadow);
            if let Some(Around { facts, tries }) = around {
                (self.flow.facts, self.tries) = (facts, tries);
                break;
            }
        }
        match gives {
            Gives::List | Gives::Parts(..) => self.out.known.list_of(ty),
            Gives::Set => {
                self.need_key(item, ty);
                self.out.known.set_of(ty)
            }
            Gives::Dict => {
                let pair = self.out.known.parts(ty).unwrap_or(&[Ty::Unknown; 2]);
                let (key, value) = (pair[0], pair[1]);
                // With several loops, the pair is inside of the other ones.
                let mut pair = item;
                while let Expr::Comprehension { item, .. } = self.tree[pair] {
                    pair = item;
                }
                if let Expr::Tuple(pair) = self.tree[pair] {
                    self.need_key(self.tree.items[pair.start as usize], key);
                }
                self.out.known.dict_of(key, value)
            }
            Gives::Each(_) => self.source(id, ty),
            Gives::Inner => ty,
        }
    }

    /// The type of a value in a list or a call. For `*items`, that is the type of each of them.
    pub(crate) fn value_or_items(&mut self, id: ExprId) -> Ty {
        let Expr::Spread(items) = self.tree[id] else { return self.value(id) };
        let item = self.items(items);
        self.out.types[id.index()] = item;
        item
    }

    pub(crate) fn list(&mut self, items: List) -> Ty {
        let items: Vec<_> = self.tree.items[items.range()].iter().map(|&i| (i, self.value_or_items(i))).collect();
        if items.is_empty() {
            return Ty::Empty(Kind::List);
        }
        let ty = self.gather(&items, "the items of a list must have the same type");
        let ty = self.out.known.widened(ty);
        self.out.known.list_of(ty)
    }

    /// Decides what stays open in the type of a value that nothing else decides, such as
    /// the `[]` in `print([])`.
    pub(crate) fn settle(&mut self, id: ExprId) -> Ty {
        self.settle_next_to(id, Ty::Str)
    }

    /// The same, where each `None` in it is compared with values of a type.
    pub(crate) fn settle_next_to(&mut self, id: ExprId, other: Ty) -> Ty {
        let ty = self.out.types[id.index()];
        if let Ty::Lambda(_) = ty {
            self.adopt_lambda(id, Ty::Unknown);
            return self.out.types[id.index()];
        }
        let is_open = self.out.known.kind(ty).is_some() || matches!(ty, Ty::Tuple(_));
        if !is_open || self.out.known.is_complete(ty) || self.clues.is_some() {
            return ty;
        }
        let known = self.out.known.settled_next_to(ty, other);
        if self.adopt(id, known).is_some() {
            // It is a variable, and that is reported at the end of the function.
            return Ty::Unknown;
        }
        known
    }

    /// Whether a class or an import is there at this point. In a function, that depends on
    /// when it is called.
    pub(crate) fn exists(&mut self, variable: u32) -> bool {
        if self.out.per_class.open.contains(&variable) {
            return true;
        }
        let Some(function) = self.current else { return self.flow.has(variable) };
        // One that the compiler wrote only asks whether an object has a class, which can come later.
        if !self.lessons.written.has(function) {
            self.note_read(variable);
        }
        true
    }

    /// The `key` of a `sort`, which the parser takes for one of a list: it is computed for each item.
    fn key_for_each(&self, args: &[Arg]) -> Option<ExprId> {
        let is_key = |arg: &&Arg| {
            let is_each = matches!(self.tree[arg.value], Expr::Comprehension { gives: Gives::Each(way), .. }
                if way != Way::Generator);
            is_each && arg.name.is_some_and(|name| self.tree.name(name) == "key")
        };
        args.iter().find(is_key).map(|arg| arg.value)
    }

    /// Refuses such a `key` if a class has its own `sort`, which wants the function itself.
    fn refuses_key(&mut self, object: ExprId, name: Sym, args: &[Arg]) -> bool {
        let Some(key) = self.key_for_each(args) else { return false };
        let ty = self.out.plain.get(&object).map_or(self.out.types[object.index()], |plain| plain.1);
        let known = &self.out.known;
        let is_own = match ty {
            // Tests can have said that it is none of the classes with one.
            Ty::Class(class) if !known.is_union(ty) => {
                let own = known.classes[class as usize].method(name).is_some_and(|method| !self.is_from_base(method));
                own || !self.replacing_of(object, class, name).is_empty()
            }
            _ => self.any_own(ty, name),
        };
        if is_own {
            let what = format!("a `key` for the own `sort` of {} is", self.a(ty));
            let problem = Diagnostic::unsupported(&what, self.tree.span(key));
            self.report(problem.help("give the method another name"));
        }
        is_own
    }

    pub(crate) fn method(&mut self, id: ExprId, name: Sym, args: List) -> Ty {
        let args = &self.tree.args[args.range()];
        let object = args[0].value;
        if name == Sym::NEW && self.is_object_itself(object) {
            return self.make_empty(id, None, &args[1..]);
        }
        if matches!(name, Sym::ENTER | Sym::EXIT)
            && let Some(ty) = self.managed(object, name)
        {
            return ty;
        }
        if name == Sym::SET_NAME && self.has_no_name(id, object) {
            return Ty::None;
        }
        self.presume_object(object);
        if self.refuses_key(object, name, &args[1..]) {
            return Ty::Unknown;
        }
        if let Some(ty) = self.method_of_own(id, name, args) {
            return ty;
        }
        if let Some(ty) = self.method_by_hook(id, name, args) {
            return ty;
        }
        if self.out.presumed.contains(&object)
            || !self.flow.facts.is_empty() && matches!(self.expected(object), Some(Ty::Maybe(_)))
        {
            let start = self.tree.span(id).lo;
            self.out.members.insert(id, Span::new(start, self.member_span(object, name).hi));
        }
        if let Some(ty) = self.ask_inside(id, object, name, &args[1..]) {
            return ty;
        }
        if let Some(ty) = self.any_method(id, name, args) {
            return ty;
        }
        let text = self.tree.symbols.name(name);
        if let (Ty::BuiltIn(builtin), Some(Arg { name: None, .. })) = (self.out.types[object.index()], args.get(1))
            && Types::is_type(builtin)
            && !matches!(text, "fromkeys" | "maketrans" | "fromhex" | "from_bytes" | "from_number")
        {
            if self.has_other(args[1].value, name) {
                let what = format!("calling `{text}` of `{}` for an object that has its own is", builtin.name());
                let problem = Diagnostic::unsupported(&what, self.tree.span(id));
                self.report(problem.help(format!("write `super().{text}(...)` in a method of its class")));
                return Ty::Unknown;
            }
            return self.call_on_first(id);
        }
        if let Ty::BuiltIn(builtin) = self.out.types[object.index()]
            && let Some(function) = self.method_outside(builtin, text)
        {
            return self.call_outside(id, function, args, true);
        }
        match self.out.types[object.index()] {
            Ty::Type(class) | Ty::ClassOf(class) if name == Sym::NEW => {
                return self.make_empty(id, Some(class), &args[1..]);
            }
            Ty::Super(class) if name == Sym::NEW => {
                return self.make_empty(id, self.out.known.classes[class as usize].base, &args[1..]);
            }
            Ty::Type(class) => return self.method_of_class(id, class, name, args),
            Ty::ClassOf(class) => return self.method_of_any(id, class, name, args),
            Ty::Super(class) => {
                if let Some(ty) = self.copy_below(id, object, class, name) {
                    return ty;
                }
                if !self.super_as_plain(object, class, name, &args[1..]) {
                    return self.method_of_base(id, class, name, args);
                }
            }
            _ => {}
        }
        if self.clues.is_some() {
            self.note_method(object, text, &args[1..]);
        }
        self.first_use(object, text, &args[1..]);
        let ty = self.settle(object);
        if let Ty::Class(class) = ty
            && self.tree.only_data.contains(&id)
            && self.has_own_replace(class)
        {
            self.wants_data(object, ty);
            return Ty::Unknown;
        }
        if let Ty::Class(class) = ty
            && self.out.known.classes[class as usize].replaces(name)
        {
            return self.replaced(id, class, args);
        }
        if let Ty::Class(class) = ty
            && name == Sym::REPLACED
        {
            self.check_new_space(class, "replacing something in", self.tree.span(object));
            return self.own_method(id, class, name, args);
        }
        if let Ty::Class(class) = ty
            && let Some(ty) = self.copy_below(id, object, class, name)
        {
            return ty;
        }
        let ty = match ty {
            _ if name == Sym::REPLACED && ty != Ty::Unknown => {
                self.wants_data(object, ty);
                return Ty::Unknown;
            }
            Ty::Class(_)
                if self.has_different(object, name)
                    && let Some(ty) = self.ask_all(id, object, name, Some(&args[1..])) =>
            {
                return ty;
            }
            Ty::Class(class) if self.out.known.classes[class as usize].member(name).is_none() => {
                if self.is_attributes(ty) && DictMethod::named(text).is_some_and(DictMethod::changes) {
                    self.only_shows_attributes(self.member_span(object, name));
                    return Ty::Unknown;
                }
                if self.clues.is_none() && self.has_replaced(object, name) { ty } else { self.plain(object) }
            }
            // Some are objects that stand for one of a built-in type, and others are one.
            Ty::Union(_) if self.is_based(ty) => {
                if self.clues.is_none() && self.any_own(ty, name) {
                    ty
                } else {
                    self.plain(object)
                }
            }
            Ty::Union(_) if let Some(plain) = self.common_value(ty, name) => self.all_plain(object, ty, plain),
            ty => ty,
        };
        if let Some(ty) = self.split_method(id, name, args) {
            return ty;
        }
        if self.is_based(ty) && (matches!(ty, Ty::Union(_)) || self.has_replaced(object, name)) {
            self.cant_ask_for_own(object, name, ty);
            return Ty::Unknown;
        }
        if let Ty::Class(class) = ty {
            return self.own_method(id, class, name, args);
        }
        if let Some(ty) = self.spelled(id, ty, name, args) {
            return ty;
        }
        if self.out.known.has_bytes(ty) {
            return self.bytes_method(id, ty, name, args);
        }
        if let Some(function) = type_outside(ty).and_then(|of| self.method_outside(of, text)) {
            let is_static = self.is_static_outside(object, text);
            return self.call_outside(id, function, args, is_static);
        }
        if changes_items(text) {
            self.forget_items();
        }
        let is_tuple = self.out.known.kind(ty) == Some(Kind::Tuple);
        match (ty, if is_tuple { ListMethod::of_tuples(text) } else { ListMethod::named(text) }) {
            (Ty::List(_), Some(method)) => return self.list_method(id, method, ty, &args[1..]),
            (Ty::Tuple(_), Some(_)) => return self.tuple_method(text, ty, &args[1..], id),
            (Ty::Dict(_), _) if let Some(method) = DictMethod::named(text) => {
                return self.dict_method(id, method, ty, &args[1..]);
            }
            (Ty::Set(_), _) if let Some(method) = SetMethod::named(text) => {
                return self.set_method(id, method, ty, &args[1..]);
            }
            (Ty::Str, _) if TextMethod::named(text).is_some() => return self.text_method(id, text, &args[1..]),
            (Ty::Int | Ty::Bool, _) if matches!(text, "bit_length" | "bit_count") => {
                return self.number_method(id, text, &args[1..], Ty::Int);
            }
            (Ty::Int | Ty::Bool | Ty::Float, _) if text == "is_integer" => {
                return self.number_method(id, text, &args[1..], Ty::Bool);
            }
            (Ty::Maybe(_) | Ty::None, _) => self.might_be_none(object),
            (Ty::Unknown, _) => {}
            _ => self.no_attribute(object, name, ty),
        }
        args[1..].iter().for_each(|a| _ = self.value(a.value));
        Ty::Unknown
    }

    /// The methods of numbers take nothing.
    fn number_method(&mut self, id: ExprId, name: &str, args: &[Arg], returns: Ty) -> Ty {
        if !args.is_empty() {
            let title = format!("`{name}` takes no arguments, not {}", args.len());
            self.report(Diagnostic::new("E0205", title, self.tree.span(id), ""));
        }
        returns
    }

    /// `items = []` leaves open what goes in. The first use of it can tell.
    fn first_use(&mut self, object: ExprId, method: &str, args: &[Arg]) {
        let types: Vec<Ty> = args.iter().map(|arg| self.out.types[arg.value.index()]).collect();
        let whole = match (self.out.types[object.index()], method, &types[..]) {
            (Ty::Empty(Kind::List), "append", &[item]) => self.out.known.list_of(item),
            (Ty::Empty(Kind::Set), "add", &[item]) => self.out.known.set_of(item),
            (Ty::Empty(Kind::Dict), "get" | "setdefault", &[key, value]) => self.out.known.dict_of(key, value),
            _ => return,
        };
        self.decide(object, whole);
    }

    /// Reports that a variable with an empty list, dictionary or set needs this type.
    fn decide(&mut self, object: ExprId, list: Ty) {
        if self.clues.is_some() {
            return;
        }
        let Expr::Name(sym) = self.tree[object] else { return };
        let Some(number) = self.locals.get(sym).or(match self.out.scope.get(sym) {
            Use::Global(number) if self.current.is_none() => Some(number),
            _ => None,
        }) else {
            return;
        };
        if self.out.known.is_complete(list) {
            self.open_type(number, list);
            self.out.types[object.index()] = list;
        }
    }

    /// Reports a variable whose type isn't clear from its first value.
    #[cold]
    pub(crate) fn open_type(&mut self, number: u32, ty: Ty) {
        let variable = &mut self.variables[number as usize];
        variable.ty = Some(ty);
        let name = variable.name();
        let span = self.tree.name_span(name);
        let text = self.tree.name(name);
        let problem = Diagnostic::new("E0204", format!("`{text}` needs a type"), span, "");
        let problem = if self.out.known.is_complete(ty) {
            let ty = self.written_name(ty);
            match self.declaration(span, &ty) {
                Some(edit) => problem.safe_fix("what it gets later suggests this type", vec![edit]),
                None => problem.help(format!("write it down on a line before this: `{text}: {ty}`")),
            }
        } else if !text.starts_with(|c: char| c == '_' || c.is_alphabetic())
            || text.contains(|c: char| " ,.([".contains(c))
        {
            // What a `match` looks at.
            problem.help("give it a name on a line before this, and write its type there")
        } else {
            let help = match ty {
                Ty::Tuple(_) | Ty::List(_) | Ty::Set(_) | Ty::Dict(_) => {
                    let ty = self.out.known.settled(ty);
                    format!("say what else can be in it, for example `{text}: {}`", self.written_name(ty))
                }
                Ty::None => format!("for example, `{text}: Node | None = None`"),
                Ty::Empty(Kind::Dict) => {
                    format!("say what the dictionary contains, for example `{text}: dict[str, int] = {{}}`")
                }
                Ty::Empty(Kind::Set) => {
                    format!("say what the set contains, for example `{text}: set[int] = set()`")
                }
                Ty::Empty(Kind::Tuple) => {
                    format!("say what the tuple contains, for example `{text}: tuple[int, ...] = ()`")
                }
                _ => format!("say what the list contains, for example `{text}: list[int] = []`"),
            };
            problem.help(help)
        };
        self.report(problem);
    }

    /// `parts.count(value)` or `parts.index(value)`. Each part is compared on its own.
    fn tuple_method(&mut self, name: &str, tuple: Ty, args: &[Arg], id: ExprId) -> Ty {
        self.named(name, args, &[]);
        let &[Arg { value, name: None }] = args else {
            let title = format!("`{name}` takes 1 argument, not {}", args.len());
            self.report(match args.len() {
                2 | 3 if name == "index" => {
                    Diagnostic::unsupported("looking only at some parts of a tuple is", self.tree.span(id))
                }
                _ => Diagnostic::new("E0205", title, self.tree.span(id), ""),
            });
            return Ty::Int;
        };
        let wanted = self.value(value);
        let parts = self.out.known.parts(tuple).unwrap_or_default().to_vec();
        if wanted != Ty::Unknown && !parts.iter().any(|&part| self.can_be_equal(wanted, part)) {
            let title = format!("{} is never in {}", self.a(wanted), self.a(tuple));
            self.report(Diagnostic::new("E0203", title, self.tree.span(value), ""));
        }
        self.meet_inside(wanted, tuple);
        self.ask(value, wanted, Sym::EQ);
        self.ask(value, tuple, Sym::EQ);
        Ty::Int
    }

    pub(crate) fn list_method(&mut self, id: ExprId, method: ListMethod, list: Ty, args: &[Arg]) -> Ty {
        let name = ListMethod::ALL.iter().find(|m| m.1 == method).map_or("", |m| m.0);
        let item = self.out.known.item(list).unwrap_or(Ty::Unknown);
        let named = self.named(name, args, if method == ListMethod::Sort { &["key", "reverse"] } else { &[] });
        if let (ListMethod::Extend, [Arg { name: None, value }]) = (method, args)
            && (self.out.known.kind(self.out.types[value.index()]) != Some(Kind::List)
                || self.out.known.has_bytes(list))
        {
            self.more_items(*value, item);
            if self.out.known.has_bytes(list) {
                self.wants_bytes_of_view(*value);
            }
            return Ty::None;
        }
        let args: Vec<_> = args.iter().filter(|a| a.name.is_none()).map(|a| (a.value, self.value(a.value))).collect();
        let (least, most) = match method {
            ListMethod::Append | ListMethod::Extend | ListMethod::Remove | ListMethod::Count => (1, 1),
            ListMethod::Index => (1, 3),
            ListMethod::Insert => (2, 2),
            ListMethod::Pop => (0, 1),
            _ => (0, 0),
        };
        if args.len() < least || args.len() > most {
            let wants = match (least, most) {
                (_, 0) => "no arguments".to_string(),
                (0, _) => "at most 1 argument".to_string(),
                (1, 1) => "1 argument".to_string(),
                (1, _) => format!("1 to {most} arguments"),
                _ => format!("{most} arguments"),
            };
            let title = format!("`{name}` takes {wants}, not {}", args.len());
            self.report(Diagnostic::new("E0205", title, self.tree.span(id), ""));
            return Ty::Unknown;
        }
        match method {
            ListMethod::Append => _ = self.fit(args[0].0, item, None),
            ListMethod::Extend if self.can_be_part(args[0].1, list) => {}
            ListMethod::Extend => _ = self.fit(args[0].0, list, None),
            ListMethod::Insert => {
                self.fit_whole(args[0].0);
                self.fit(args[1].0, item, None);
            }
            ListMethod::Pop => {
                args.first().inspect(|a| _ = self.fit_whole(a.0));
                return item;
            }
            ListMethod::Copy => return list,
            ListMethod::Sort => self.sorting(id, item, &named),
            ListMethod::Remove if self.finds_other(id, "_remove_equal", item, args[0].1) => return Ty::Unknown,
            ListMethod::Count if self.finds_other(id, "_count_equal", item, args[0].1) => return Ty::Unknown,
            ListMethod::Index if args.len() == 1 && self.finds_other(id, "_find_equal", item, args[0].1) => {
                return Ty::Unknown;
            }
            ListMethod::Remove => {
                self.meet(self.out.types[args[0].0.index()], item);
                self.key(args[0].0, item);
                self.ask(args[0].0, item, Sym::EQ);
            }
            ListMethod::Index | ListMethod::Count => {
                args[1..].iter().for_each(|place| _ = self.fit_whole(place.0));
                self.meet(self.out.types[args[0].0.index()], item);
                self.key(args[0].0, item);
                self.ask(args[0].0, item, Sym::EQ);
                return Ty::Int;
            }
            ListMethod::Clear | ListMethod::Reverse => {}
        }
        Ty::None
    }

    /// In `key=counts.get`, every key is one that is there: Python has no order for `None`.
    pub(crate) fn wants_values(&mut self, key: ExprId) {
        if let Expr::Comprehension { item, .. } = self.tree[key]
            && let Expr::Method { name, args } = self.tree[item]
            && args.len == 2
            && self.tree.symbols.name(name) == "get"
            && let ty @ Ty::Maybe(_) = self.out.types[item.index()]
        {
            let object = self.out.types[self.tree.args[args.start as usize].value.index()];
            let sure = self.out.known.sure(ty);
            if self.out.known.entry(object).is_none_or(|entry| entry.1 == sure) && self.have_order(sure, sure) {
                self.out.wanted.insert(item);
                self.out.types[item.index()] = sure;
                self.out.types[key.index()] = self.out.known.each_of(sure);
            }
        }
    }

    /// Sorting items by themselves or by a key.
    pub(crate) fn sorting(&mut self, id: ExprId, item: Ty, &[key, reverse]: &[Option<ExprId>; 2]) {
        key.inspect(|&key| self.wants_values(key));
        let by = key.map_or(item, |key| self.items(key));
        let by = self.in_order(key.unwrap_or(id), by);
        // The keys of all items are kept in a list of their own.
        self.out.known.list_of(by);
        if !self.have_order(by, by) && by != Ty::Unknown {
            let problem = self.no_order(key.unwrap_or(id), by, "sorting by");
            let edits = if key.is_none() { self.sorted_by_key(id) } else { None };
            self.report(match edits {
                Some(edits) => problem.fix("the keys are all different, so they are enough", edits),
                None => problem,
            });
        } else {
            self.ask_order(id, by, Sym::LT);
        }
        reverse.inspect(|&reverse| _ = self.fit(reverse, Ty::Bool, None));
    }
}

//! `copy()` of an object below a class of `collections`. Python makes an object of the same class
//! there, so the compiler writes a function that asks which one it is, and calls that class.

use crate::Ty;
use crate::by_name::{How, Named, OBJECT, What};
use crate::views::View;
use crate::walk::Checker;
use crate::written::Asked;
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{Builtin, Do, ExprId, Given, MethodKind, Param, Say, Sym};

impl Checker<'_, '_> {
    pub(crate) fn is_from_library(&self, class: u16) -> bool {
        Source::is_library(self.tree.classes[class as usize].file as usize)
    }

    /// The class of `collections` that a class has as its base, or that it is.
    fn of_collections(&self, class: u16) -> Option<&'static str> {
        const ALL: [&str; 6] = ["OrderedDict", "defaultdict", "Counter", "deque", "UserDict", "UserList"];
        let known = &self.out.known;
        let Ty::Class(of) = self.plain_type(Ty::Class(class)) else { return None };
        let of = known.above(of).find(|&above| self.is_from_library(above))?;
        let name = self.tree.name(self.tree.classes[of as usize].name);
        ALL.into_iter().find(|&of| of == name)
    }

    /// The same, if the class also has this method from there.
    fn library_above(&self, class: u16, method: Sym) -> Option<&'static str> {
        let own = self.out.known.classes[class as usize].method(method).map(|own| self.code_of(own).name.at);
        let is_written = own.is_some_and(|at| !Source::is_library(self.source.file_of(at)));
        if is_written { None } else { self.of_collections(class) }
    }

    /// Whether a method gives an object of the class itself in Python, for a class below one of
    /// `collections`. The library only makes those of its own class. `written` is what the program
    /// has there, a name or the sign of an operator.
    pub(crate) fn makes_own(&mut self, ty: Ty, method: Sym, written: &str, span: Span) -> bool {
        let Ty::Class(own) = ty else { return false };
        if self.is_from_library(own) {
            return false;
        }
        let names: &[&str] = match self.library_above(own, method) {
            Some("OrderedDict" | "defaultdict" | "UserDict") => &["|"],
            Some("deque" | "UserList") => &["+", "*"],
            _ => &[],
        };
        if !names.contains(&written) {
            return false;
        }
        let what = format!("`{written}` for {}, which makes another one, is", self.a(ty));
        let class = self.out.known.name(ty);
        self.report(Diagnostic::unsupported(&what, span).help(format!("call `{class}(...)` with what is in it")));
        true
    }

    /// `object.copy()`, if that makes an object of a class below one of `collections`. `class` is
    /// that of the object, or the one that `super()` is in.
    pub(crate) fn copy_below(&mut self, id: ExprId, object: ExprId, class: u16, name: Sym) -> Option<Ty> {
        if self.tree.symbols.name(name) != "copy" {
            return None;
        }
        let is_super = matches!(self.out.types[object.index()], Ty::Super(_));
        let from = if is_super { self.out.known.classes[class as usize].base? } else { class };
        if self.is_from_library(class) {
            return None;
        }
        // The one of a `UserDict` copies the object itself.
        self.library_above(from, name).filter(|&above| above != "UserDict")?;
        if !is_super {
            return Some(self.call_copy(id, object, class));
        }
        let code = self.code_of(self.current?);
        let (Some(own), MethodKind::Object, Some(itself)) = (code.class, code.kind, self.tree.params(code).first())
        else {
            let problem = Diagnostic::unsupported("`super().copy()` is", self.tree.span(id));
            self.report(problem.help("this works in a method of the class itself"));
            return Some(Ty::Unknown);
        };
        self.lessons.written.is_itself(object, itself.name.sym);
        Some(self.call_copy(id, object, own as u16))
    }

    fn call_copy(&mut self, id: ExprId, object: ExprId, class: u16) -> Ty {
        let name = Named::Exactly("copy".into());
        self.call_written(id, Asked { what: What::Copy, how: How::Raw, name, takes: vec![Ty::Class(class)] }, &[object])
    }

    /// What is in such a function.
    pub(crate) fn code_to_copy(&mut self, ty: Ty, span: Span) -> Result<Vec<Do>, Diagnostic> {
        let Ty::Class(above) = ty else { unreachable!("only an object has such a class") };
        let known = &self.out.known;
        let mut classes: Vec<u16> = known.family(above).collect();
        classes.sort_by_key(|&class| std::cmp::Reverse(known.above(class).count()));
        let mut body = vec![];
        for class in classes {
            let code = self.code_to_remake(class, span)?;
            match class == above {
                true => body.extend(code),
                false => body.push(Do::If(self.test_for(ty, class), code)),
            }
        }
        Ok(body)
    }

    /// Makes another object of exactly this class.
    fn code_to_remake(&self, class: u16, span: Span) -> Result<Vec<Do>, Diagnostic> {
        let known = &self.out.known.classes[class as usize];
        let is_own = |init: &u32| !Source::is_library(self.source.file_of(self.code_of(*init).name.at));
        let init = known.init.filter(is_own);
        let named = |text: &str| {
            let fields = known.fields.iter().map(|field| field.name.sym);
            let mut all = fields.chain(known.methods.iter().map(|method| method.0));
            OBJECT.attribute(all.find(|&name| self.tree.symbols.name(name) == text).expect("the library has it"))
        };
        let whole = |place: usize| match init {
            Some(init) => self.given_to_init(class, init, place, span),
            // What makes the object only needs what is in the other one, unless its class has a say.
            None if self.is_based(Ty::Class(class)) && self.own_instead(class).is_none() => Ok(named("__items__")),
            None => Ok(OBJECT),
        };
        let make = |args: Vec<Say>| match init {
            Some(init) if !self.takes_places(init, args.len()) => Err(self.cant_remake(class, init, args.len(), span)),
            _ => Ok(Do::Return(Say::Call(known.name.sym, args))),
        };
        Ok(match self.of_collections(class) {
            Some("OrderedDict") => {
                let Do::Return(new) = make(vec![])? else { unreachable!("it returns the new one") };
                vec![Do::Return(new.method("_filled ", vec![OBJECT]))]
            }
            Some("defaultdict") => vec![make(vec![named("default_factory"), whole(1)?])?],
            Some("deque") => {
                let limit = named("maxlen");
                let without = make(vec![whole(0)?])?;
                let with = make(vec![whole(0)?, limit.clone()]).unwrap_or_else(|_| {
                    self.refuse_by_name(&format!("`copy` of {} with a `maxlen`", self.a(Ty::Class(class))))
                });
                vec![Do::If(limit.is(Say::None), vec![without]), with]
            }
            _ => vec![make(vec![whole(0)?])?],
        })
    }

    /// The object as an argument for the `__init__` of its own class.
    fn given_to_init(&self, class: u16, init: u32, place: usize, span: Span) -> Result<Say, Diagnostic> {
        let ty = Ty::Class(class);
        let Some(param) = self.tree.params(self.code_of(init)).get(place + 1) else { return Ok(OBJECT) };
        let wanted = self.out.signatures[init as usize].params[place + 1];
        let view = param.ty.and_then(|ty| self.named_view(ty));
        if matches!(view, Some(View::Items | View::Places)) {
            // It only goes over the items there.
            return Ok(Say::Call(Sym::of(Builtin::List), vec![OBJECT]));
        }
        let stands_for = self.is_based(ty) && self.own_instead(class).is_none();
        let fits = |ty: Ty| self.out.known.fits(ty, wanted);
        if wanted == Ty::Unknown || fits(ty) || stands_for && fits(self.plain_type(ty)) {
            return Ok(OBJECT);
        }
        let what = format!("`copy` of {}, which goes to its own `__init__`, is", self.a(ty));
        let label = format!("this takes {}", self.a(wanted));
        let problem = Diagnostic::unsupported(&what, span).also(self.tree.name_span(param.name), label);
        Err(problem.help(format!("give `{}` a `copy` of its own", self.out.known.name(ty))))
    }

    /// Whether a method can be called with this many arguments that have no name.
    fn takes_places(&self, method: u32, count: usize) -> bool {
        let params = &self.tree.params(self.code_of(method))[1..];
        let has_place = |param: &Param| matches!(param.given, Given::ByPlace | Given::ByPlaceOrName);
        let places = params.iter().filter(|param| has_place(param)).count();
        let is_needed = |param: &Param| param.default.is_none() && !param.takes_many();
        let is_enough =
            params.iter().enumerate().all(|(at, param)| !is_needed(param) || has_place(param) && at < count);
        is_enough && (count <= places || params.iter().any(|param| param.given == Given::Rest))
    }

    fn cant_remake(&self, class: u16, init: u32, count: usize, span: Span) -> Diagnostic {
        let name = self.out.known.name(Ty::Class(class));
        let given = ["nothing", "one argument", "two arguments"][count];
        let why = format!("Python calls `{name}` with {given} for that");
        let problem = Diagnostic::new("E0205", format!("`copy` can't make {}", self.a(Ty::Class(class))), span, why);
        let problem = problem.also(self.tree.name_span(self.code_of(init).name), "this takes something else");
        problem.help(format!("give `{name}` a `copy` of its own"))
    }
}

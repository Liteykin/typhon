//! What the functions of the library take. Python wrote most of them in C, and those aren't
//! as strict as a function with types.
//!
//! They turn any number into a `float` themselves. Several of them also do something else for
//! another type, or for another number of arguments. The library has a version for each, one
//! right after the other, and the first one that takes the arguments as they are is meant. That
//! also works for methods, and functions right after a class with its name make objects of it.

use crate::lessons::becomes_function;
use crate::walk::Checker;
use crate::{Kind, Ty, Types, Use};
use std::ops::Range;
use typhon_base::{Diagnostic, Source, listed};
use typhon_syntax::{
    Arg, Builtin, ClassKind, Expr, ExprId, Function, Given, Gives, Like, List, MethodKind, Name, Param, Protocol, Sym,
};

/// How well arguments have to fit a function.
#[derive(Clone, Copy, PartialEq)]
enum Fit {
    /// They have the types that it wants.
    Exactly,
    /// They can also be other numbers, paths for texts, and buffers for bytes.
    Converted,
    /// A text can also be another one than those that it wants.
    Loosely,
}

impl Types {
    /// Whether a value can become a number of the wanted type without losing anything, or a
    /// tuple of those.
    fn converts(&self, found: Ty, wanted: Ty) -> bool {
        match (found, wanted) {
            (Ty::Bool, Ty::Int) | (Ty::Bool | Ty::Int, Ty::Float) => true,
            (Ty::Union(_), Ty::Float) => self.choices(found).iter().all(|ty| ty.is_number()),
            (Ty::Tuple(_), Ty::Tuple(_)) => {
                let (found, wanted) = (self.parts(found).unwrap_or_default(), self.parts(wanted).unwrap_or_default());
                // A `None` has to learn first what else could be there.
                let is_plain = |a: Ty, b: Ty| a != Ty::None || b == Ty::None;
                let mut both = found.iter().zip(wanted);
                found.len() == wanted.len()
                    && both.all(|(&a, &b)| is_plain(a, b) && (self.fits(a, b) || self.converts(a, b)))
            }
            _ => false,
        }
    }
}

impl Checker<'_, '_> {
    /// Whether a function takes this many arguments, if that is known.
    fn takes_count(&self, ty: Ty, count: usize) -> Option<bool> {
        let known = &self.out.known;
        let wanted = match known.sure(ty) {
            Ty::Class(class) => match known.callee(class) {
                Some(callee) => {
                    let most = if callee.rest.is_some() { usize::MAX } else { callee.params().len() };
                    return Some((callee.least..=most).contains(&count));
                }
                None => {
                    let method = known.classes[class as usize].method(Sym::CALL)?;
                    self.out.signatures[method as usize].params.len() - 1
                }
            },
            Ty::Lambda(class) => self.params_of(class)?.len(),
            ty => known.signed(ty)?.params.len(),
        };
        Some(wanted == count)
    }

    /// Whether a value can stand for a function with this many parameters.
    fn can_be_called_with(&self, found: Ty, count: Option<usize>) -> bool {
        let known = &self.out.known;
        match found {
            Ty::BuiltIn(_) | Ty::Type(_) => true,
            _ if !known.is_function(found) && known.special(found, Sym::CALL).is_none() => false,
            _ => count.is_none_or(|count| self.takes_count(found, count).unwrap_or(true)),
        }
    }

    /// Whether a parameter takes a value that has another type, because it belongs to the
    /// library.
    #[cold]
    pub(crate) fn is_converted(&self, param: &Param, found: Ty, wanted: Ty) -> bool {
        let known = &self.out.known;
        let found = if let Ty::Maybe(_) = wanted { known.sure(found) } else { found };
        known.converts(found, known.sure(wanted)) && self.is_kept_plain(param)
    }

    /// Whether a parameter belongs to the library, and isn't one such as a `T`. What the library
    /// only keeps for somebody stays what it is.
    pub(crate) fn is_kept_plain(&self, param: &Param) -> bool {
        // What the parser added to a flag has the place of its class.
        let is_of_flag = || self.tree.classes.iter().any(|class| class.is_flag && class.name.at == param.name.at);
        (Source::is_library(self.source.file_of(param.name.at)) || is_of_flag())
            && !param.ty.is_some_and(|ty| self.is_type_param(ty))
    }

    pub(crate) fn is_type_param(&self, ty: ExprId) -> bool {
        let Expr::Name(name) = self.tree[ty] else { return false };
        self.tree.generics.iter().any(|generic| generic.params.iter().any(|param| param.name.sym == name))
    }

    /// Whether the class of a value is one that has `dict` as its base in Python.
    pub(crate) fn is_dict_in_python(&self, ty: Ty) -> bool {
        let is_it = |&ty: &Ty| {
            let plain = if self.is_based(ty) { self.plain_type(ty) } else { ty };
            matches!(plain, Ty::Class(class) if self.own_dict(class).is_some())
        };
        self.out.known.choices(self.out.known.sure(ty)).iter().any(is_it)
    }

    /// The function that a call means, which can be another version of this one.
    #[inline]
    pub(crate) fn version(&mut self, id: ExprId, function: u32, args: &[Arg]) -> u32 {
        let has_more = self.versions_after(function).next().is_some();
        if has_more { self.best_version(id, function, args) } else { function }
    }

    pub(crate) fn has_versions(&self, function: u32) -> bool {
        self.code_of(function).remarks.is_version || self.versions_after(function).next().is_some()
    }

    /// Whether nobody knows the type of one of these arguments.
    pub(crate) fn are_vague(&self, args: &[Arg]) -> bool {
        let value = |arg: &Arg| if let Expr::Spread(items) = self.tree[arg.value] { items } else { arg.value };
        args.iter().any(|arg| self.out.types[value(arg).index()] == Ty::Unknown)
    }

    /// The functions of the library that have the name of a class and make an object of it.
    pub(crate) fn makers_of(&self, class: u16) -> Vec<u32> {
        self.versions_in(self.tree.classes[class as usize].methods.1..self.tree.prelude.functions).collect()
    }

    /// The function that makes the object if `Counter(...)` isn't for the class itself. In such a
    /// function, only those before it can be meant. An `__init__` that takes something private is
    /// only there for them.
    pub(crate) fn maker(&mut self, id: ExprId, class: u16, args: &[Arg]) -> Option<u32> {
        let mut makers = self.makers_of(class);
        if let Some(own) = makers.iter().position(|&maker| self.current == Some(maker)) {
            makers.truncate(own);
        }
        let init = self.out.known.classes[class as usize].init;
        // One for any number of arguments is also there for none.
        let takes_any = |&maker: &u32| {
            self.tree.params(self.code_of(maker)).first().is_some_and(|param| param.given == Given::Rest)
        };
        let is_plain = args.is_empty() && !makers.iter().any(takes_any);
        if is_plain && init.is_some_and(|init| self.takes(init, args, Fit::Exactly)) {
            return None;
        }
        let best = self.first_that_takes(&makers, args);
        let is_private_init = init.is_some_and(|init| self.is_private(init));
        // The class itself is better than something that only goes over the argument.
        let is_for_iterator = |maker: u32| {
            let params = self.tree.params(self.code_of(maker));
            params.first().and_then(|param| param.ty).is_some_and(|ty| self.wants_iterator(ty))
        };
        if best.is_some_and(is_for_iterator) && init.is_some_and(|init| self.takes(init, args, Fit::Exactly)) {
            return None;
        }
        let is_outside = || !self.source.is_built_in(self.tree.span(id));
        // The one that would take the arguments if a text was written out explains what is wrong.
        let closest = || makers.iter().copied().find(|&maker| self.takes(maker, args, Fit::Loosely));
        let closest = || closest().or(makers.first().copied()).filter(|_| is_private_init && is_outside());
        let no_version = best.is_none().then(closest).flatten().map(|closest| (self.tree.span(id), closest));
        if let Some((_, closest)) = no_version {
            self.no_version = no_version;
            self.refuse_choice(closest, args);
        }
        let Some(best) = best.or(no_version.map(|(_, closest)| closest)) else {
            if let Some(init) = init.filter(|_| !is_private_init) {
                self.needs_count(init, &makers, args);
            }
            return None;
        };
        let name = self.code_of(best).name.sym;
        self.out.versions.insert(id, name);
        Some(best)
    }

    /// Whether only functions of the library make objects with this `__init__`.
    pub(crate) fn is_private(&self, init: u32) -> bool {
        let first = self.tree.params(self.code_of(init)).get(1);
        first.is_some_and(|first| self.tree.name(first.name).starts_with('_'))
    }

    /// Whether an `__init__` takes something that only functions of the library know.
    pub(crate) fn has_private(&self, init: u32) -> bool {
        let params = self.tree.params(self.code_of(init)).iter().skip(1);
        params.into_iter().any(|param| self.tree.name(param.name).starts_with('_'))
    }

    /// The method of a class of the library that makes a dictionary of its object. Then
    /// `dict(value)` is `value._dict()`.
    pub(crate) fn own_dict(&self, class: u16) -> Option<u32> {
        let class = &self.out.known.classes[class as usize];
        let (_, method) = class.methods.iter().find(|method| self.tree.symbols.name(method.0) == "_dict")?;
        Source::is_library(self.source.file_of(class.name.at)).then_some(*method)
    }

    /// The other versions of a function, which come right after it and what is inside of it.
    pub(crate) fn versions_after(&self, first: u32) -> impl Iterator<Item = u32> {
        let end = match self.code_of(first).class {
            Some(class) => self.tree.classes[class as usize].methods.1,
            None if first < self.tree.prelude.functions => self.tree.prelude.functions,
            None => self.tree.functions.len() as u32,
        };
        self.versions_in(first + 1..end)
    }

    fn versions_in(&self, all: Range<u32>) -> impl Iterator<Item = u32> {
        let after = all.map(|function| (function, self.code_of(function)));
        let after = after.filter(|(_, code)| code.inner.is_none());
        after.take_while(|(_, code)| code.remarks.is_version).map(|(function, _)| function)
    }

    /// The name that somebody wrote for a function, if this is one of its versions.
    pub(crate) fn name_of_first(&self, function: u32) -> Sym {
        let class = self.code_of(function).class;
        let is_first = |&f: &u32| {
            let code = self.code_of(f);
            code.class == class && code.inner.is_none() && !code.remarks.is_version
        };
        self.code_of((0..=function).rev().find(is_first).unwrap_or(function)).name.sym
    }

    /// The version of a method behind an operator that takes this value on the other side.
    pub(crate) fn version_for(&self, first: u32, name: Sym, value: Ty) -> (u32, Sym) {
        if !self.has_versions(first) {
            return (first, name);
        }
        let takes = |&function: &u32| {
            let param = &self.tree.params(self.code_of(function))[1];
            let wanted = self.out.signatures[function as usize].params[1];
            self.out.known.fits(value, wanted) && (value == Ty::None || !self.is_nothing(param))
        };
        let converts = |&function: &u32| {
            let param = &self.tree.params(self.code_of(function))[1];
            self.is_converted(param, value, self.out.signatures[function as usize].params[1])
        };
        let all = || [first].into_iter().chain(self.versions_after(first));
        let found = all().find(takes).or_else(|| all().find(converts));
        found.map_or((first, name), |found| (found, self.code_of(found).name.sym))
    }

    /// Whether only `None` is possible for a parameter.
    pub(crate) fn is_nothing(&self, param: &Param) -> bool {
        let Some(Expr::Item { object, index }) = param.ty.map(|ty| self.tree[ty]) else { return false };
        matches!(self.tree[object], Expr::Name(Sym::LITERAL)) && self.tree.is_nothing(index)
    }

    fn is_list(&self, param: &Param) -> bool {
        let Some(Expr::Item { object, .. }) = param.ty.map(|ty| self.tree[ty]) else { return false };
        matches!(self.tree[object], Expr::Name(name) if name == Sym::of(Builtin::List))
    }

    /// Whether only certain values are possible for a parameter, other than `None`.
    fn wants_literal(&self, param: &Param) -> bool {
        let Some(ty) = param.ty else { return false };
        let Expr::Item { object, .. } = self.tree[ty] else { return false };
        let is_one = matches!(self.tree[object], Expr::Name(Sym::LITERAL)) && !self.is_nothing(param);
        is_one || self.literal_items(ty).is_some()
    }

    /// What a call returns, before anybody knows the types of its arguments. Only values that are
    /// written out can say which version it means.
    pub(crate) fn guess_returned(&self, first: u32, args: &[Arg]) -> Option<Ty> {
        let returned = |function: u32| self.out.signatures[function as usize].returns;
        let is_literal = |function: u32| {
            let params = self.tree.params(self.code_of(function));
            let literals = params.iter().enumerate().filter(|(_, param)| self.wants_literal(param));
            let fits = literals.map(|(at, param)| {
                let is_named = |name: Name| self.tree.symbols.look_same(param.name.sym, name.sym);
                let in_place = args.get(at).filter(|arg| arg.name.is_none());
                match in_place.or_else(|| args.iter().find(|arg| arg.name.is_some_and(is_named))) {
                    Some(arg) => param.ty.is_some_and(|ty| self.is_literal_for(ty, arg.value) == Some(true)),
                    None => param.default.is_some(),
                }
            });
            fits.reduce(|all, one| all && one)
        };
        let all = || [first].into_iter().chain(self.versions_after(first));
        if let Some(found) = all().find(|&function| is_literal(function) == Some(true)) {
            return returned(found);
        }
        let mut others = all().filter(|&function| is_literal(function).is_none()).map(returned);
        let ty = others.next()??;
        others.all(|other| other == Some(ty)).then_some(ty)
    }

    /// Notes which parameters of a function with `@overload` are always `None`.
    pub(crate) fn know_nothings(&mut self, function: &Function) {
        if !function.remarks.is_overload {
            return;
        }
        for param in self.tree.params(function) {
            if self.is_nothing(param) {
                self.know_nothing(param.name.sym);
            }
        }
    }

    /// Says which `@overload` a problem in the code of a function is about, or which ones there
    /// are if a call fits none of them.
    #[cold]
    pub(crate) fn explain_overload(&self, problem: Diagnostic) -> Diagnostic {
        let span = problem.main.span;
        let header = |function: u32| {
            let header = self.source.snippet(self.code_of(function).header);
            format!("`{}`", header.split_whitespace().collect::<Vec<_>>().join(" "))
        };
        if let Some((_, first)) = self.no_version.filter(|(call, _)| call.lo <= span.lo && span.hi <= call.hi)
            && self.code_of(first).remarks.is_overload
        {
            let all: Vec<String> = [first].into_iter().chain(self.versions_after(first)).map(header).collect();
            let all: Vec<&str> = all.iter().map(String::as_str).collect();
            return problem.note(format!("there is {}", listed(&all, "and")));
        }
        match self.current.filter(|&current| self.code_of(current).remarks.is_overload) {
            Some(current) if self.tree.is_in_body(self.code_of(current), span) => {
                problem.note(format!("this is about {}", header(current)))
            }
            _ => problem,
        }
    }

    pub(crate) fn code_of(&self, function: u32) -> &Function {
        &self.tree.functions[function as usize]
    }

    #[cold]
    fn best_version(&mut self, id: ExprId, first: u32, args: &[Arg]) -> u32 {
        let skipped = self.needs_encoder(first, args) as usize;
        let all: Vec<u32> = [first].into_iter().chain(self.versions_after(first)).skip(skipped).collect();
        let best = self.first_that_takes(&all, args);
        self.no_version = best.is_none().then(|| (self.tree.span(id), first));
        // Without one, the first that comes closest explains what is wrong: it takes so many
        // arguments with these names, and doesn't want some value of them that has to be written out.
        let distance = |&function: &u32| {
            let params = self.tree.params(self.code_of(function));
            let least = params.iter().filter(|param| param.default.is_none()).count();
            let has_name = |arg: &Arg| arg.name.is_none_or(|name| self.has_param(params, name.sym));
            let places = params.iter().filter(|p| !matches!(p.given, Given::ByName | Given::Here)).count();
            let in_order = args.iter().filter(|arg| arg.name.is_none()).count();
            let without_place = args.iter().filter(|arg| !has_name(arg)).count() + in_order.saturating_sub(places);
            let is_missing = |param: &&Param| {
                let look_same =
                    |arg: &Arg| arg.name.is_some_and(|name| self.tree.symbols.look_same(param.name.sym, name.sym));
                param.default.is_none() && param.given == Given::ByName && !args.iter().any(look_same)
            };
            let missing = params.iter().filter(is_missing).count().max(least.saturating_sub(args.len()));
            let outside = args.len().saturating_sub(params.len()).max(without_place) + missing;
            let literals = params.iter().take(args.len()).filter(|param| self.wants_literal(param)).count();
            (outside, literals, params.len().abs_diff(args.len()))
        };
        let loosely = || all.iter().copied().find(|&function| self.takes(function, args, Fit::Loosely));
        let closest = best.is_none().then(loosely).flatten();
        let best = best.or(closest).or_else(|| all.iter().copied().min_by_key(distance)).unwrap_or(first);
        if let Some(closest) = closest {
            self.refuse_choice(closest, args);
        }
        self.needs_count(best, &all, args);
        self.refuse_anything(id, best, &all, args);
        self.out.versions.insert(id, self.tree.functions[best as usize].name.sym);
        best
    }

    /// `slice(*items)` means another version for each number of items, so that has to be known.
    fn needs_count(&mut self, best: u32, all: &[u32], args: &[Arg]) {
        let is_open = |arg: &&Arg| match self.tree[arg.value] {
            Expr::Spread(items) => arg.name.is_none() && self.out.known.parts(self.out.types[items.index()]).is_none(),
            _ => false,
        };
        let Some(arg) = args.iter().find(is_open).filter(|_| self.clues.is_none()) else { return };
        let counts = |function: u32| {
            let code = self.code_of(function);
            let own = (code.class.is_some() && code.kind != MethodKind::Static) as usize;
            let params = &self.tree.params(code)[own..];
            let by_place =
                || params.iter().filter(|param| matches!(param.given, Given::ByPlace | Given::ByPlaceOrName));
            let has_rest = params.iter().any(|param| param.given == Given::Rest);
            let most = if has_rest { usize::MAX } else { by_place().count() };
            (by_place().filter(|param| param.default.is_none()).count(), most)
        };
        let (least, most) = counts(best);
        if all.iter().map(|&other| counts(other)).any(|other| other.0 < least || other.1 > most) {
            let what = "unpacking a number of items that nobody knows for a function with several forms is";
            let problem = Diagnostic::unsupported(what, self.tree.span(arg.value));
            self.report(problem.help("write the arguments one by one, as in `items[0], items[1]`"));
        }
    }

    /// Reports an `Any` that decides which version of a function of the program somebody calls, because
    /// nobody knows that before it runs.
    fn refuse_anything(&mut self, id: ExprId, best: u32, all: &[u32], args: &[Arg]) {
        if self.clues.is_some() || !self.code_of(best).remarks.is_overload {
            return;
        }
        let known = &self.out.known;
        let wanted = |function: u32, at: usize, arg: &Arg| {
            let code = self.code_of(function);
            let own = (code.class.is_some() && code.kind != MethodKind::Static) as usize;
            let same =
                |param: &Param| arg.name.is_some_and(|name| self.tree.symbols.look_same(param.name.sym, name.sym));
            let named = self.tree.params(code).iter().position(same);
            let place = if arg.name.is_some() { named? } else { own + at };
            self.out.signatures[function as usize].params.get(place).copied()
        };
        let is_open = |&(at, arg): &(usize, &Arg)| {
            let found = self.out.types[arg.value.index()];
            let ty = wanted(best, at, arg);
            let is_other = |&other: &u32| wanted(other, at, arg) != ty && self.takes(other, args, Fit::Loosely);
            known.anything(found).is_some()
                && ty.is_some_and(|ty| known.anything(ty).is_none())
                && all.iter().any(is_other)
        };
        let Some((_, arg)) = args.iter().enumerate().find(is_open) else { return };
        let (span, name) = (self.tree.span(arg.value), self.tree.name(self.code_of(best).name));
        let title = format!("nobody knows which version of `{name}` this calls");
        let problem = Diagnostic::new("E0206", title, span, "this can be anything");
        self.no_version = all.first().map(|&first| (self.tree.span(id), first));
        self.report(problem.help("find out what it is first, for example with `isinstance`"));
    }

    /// Whether one of these parameters takes an argument with a name.
    fn has_param(&self, params: &[Param], name: Sym) -> bool {
        let takes = |param: &Param| param.given == Given::Others || self.tree.symbols.look_same(param.name.sym, name);
        params.iter().any(takes)
    }

    fn first_that_takes(&self, all: &[u32], args: &[Arg]) -> Option<u32> {
        let first = |fit| all.iter().copied().find(|&function| self.takes(function, args, fit));
        first(Fit::Exactly).or_else(|| first(Fit::Converted))
    }

    /// Reports a text that decides which types come out of a function of the library, if it isn't
    /// one that the library knows, or can be any.
    fn refuse_choice(&mut self, function: u32, args: &[Arg]) {
        let code = self.code_of(function);
        if self.clues.is_some() || !Source::is_library(self.source.file_of(code.name.at)) {
            return;
        }
        let own = (code.class.is_some() && code.kind != MethodKind::Static) as usize;
        let params = &self.tree.params(code)[own..];
        for (at, arg) in args.iter().enumerate() {
            let by_name = |name: Name| params.iter().find(|p| self.tree.symbols.look_same(p.name.sym, name.sym));
            let Some(param) = arg.name.map_or(params.get(at), by_name) else { continue };
            if param.ty.is_some_and(|ty| self.is_literal_for(ty, arg.value) == Some(false)) {
                let (name, of) = (self.tree.name(param.name), self.tree.name(code.name));
                let span = self.tree.span(arg.value);
                let what = match self.tree[arg.value] {
                    Expr::Str(_) => format!("`{}` as the `{name}` of `{of}` is", self.source.snippet(span)),
                    _ => format!("a value for `{name}` of `{of}` that isn't written out is"),
                };
                return self.report(Diagnostic::unsupported(&what, span));
            }
        }
    }

    /// The class with this name, if only its own objects and those of classes below it are of its type.
    fn plain_class(&self, name: Sym) -> Option<u16> {
        let Use::Class(class) = self.out.scope.get(name) else { return None };
        let code = &self.tree.classes[class as usize];
        let is_plain = code.kind == ClassKind::Written && code.protocol == Protocol::No && code.like == Like::Nothing;
        (is_plain && code.generic.is_none()).then_some(class)
    }

    /// Whether a value can be for a parameter with type parameters. What those stand for
    /// depends on the call, so this only looks at the form around them.
    fn can_be_for(&self, ty: ExprId, value: Option<ExprId>, found: Ty) -> bool {
        let (tree, known) = (self.tree, &self.out.known);
        let (object, index) = match tree[ty] {
            Expr::Binary(_, either, other) if matches!(tree[other], Expr::NoneValue) => {
                return found == Ty::None || self.can_be_for(either, value, known.sure(found));
            }
            _ if found == Ty::Unknown => return true,
            Expr::Binary(_, either, other) if known.is_function(found) => {
                return [either, other].iter().any(|&ty| self.can_be_for(ty, value, found));
            }
            Expr::Name(name) if name == Sym::of(Builtin::Str) => return self.plain_type(found) == Ty::Str,
            Expr::Name(name) if name == Sym::of(Builtin::Bytes) => return known.kind(found) == Some(Kind::Bytes),
            Expr::Name(name) if name == Sym::of(Builtin::Int) && known.has_bytes(found) => return false,
            Expr::Item { object, index } => (object, index),
            Expr::Name(name) if let Some(class) = self.plain_class(name) => {
                return match known.sure(found) {
                    Ty::Class(found) => known.is_below(found, class),
                    Ty::Int | Ty::Float | Ty::Bool | Ty::Str | Ty::None | Ty::List(_) | Ty::Dict(_) => false,
                    found => !known.is_function(found),
                };
            }
            _ => return !known.is_function(found),
        };
        let Expr::Name(kind) = tree[object] else { return true };
        let kind = kind.concrete().unwrap_or(kind);
        // A `list[int]` also takes what a class below it makes.
        let found = match kind.builtin() {
            Some(Builtin::List | Builtin::Set | Builtin::Dict) if self.is_based(found) => self.plain_type(found),
            _ => found,
        };
        match kind {
            Sym::LITERAL if tree.is_nothing(index) => found == Ty::None,
            Sym::LITERAL => value.is_some_and(|value| self.is_literal_for(ty, value) == Some(true)),
            Sym::CALLABLE => {
                let Expr::Tuple(List { start, len: 2 }) = tree[index] else { return true };
                let [params, returns] = [0, 1].map(|at| tree.items[start as usize + at]);
                let count = match tree[params] {
                    // Only what else it gets says what `print` takes.
                    Expr::Name(_) if becomes_function(found) || matches!(found, Ty::BuiltIn(_) | Ty::Type(_)) => {
                        return false;
                    }
                    Expr::List(params) => {
                        let has_rest =
                            tree.items[params.range()].iter().any(|&param| matches!(tree[param], Expr::Spread(_)));
                        (!has_rest).then_some(params.len as usize)
                    }
                    _ => None,
                };
                found == Ty::None || self.can_be_called_with(found, count) && self.can_return(found, returns)
            }
            Sym::SEQUENCE if matches!(found, Ty::Set(_) | Ty::Dict(_)) => false,
            // Another version asks such an object for its items.
            Sym::COLLECTION | Sym::SEQUENCE if matches!(found, Ty::Class(class) if known.range != Some(class)) => false,
            Sym::COLLECTION | Sym::SEQUENCE
                if let (Some(value), Ty::Each(_)) = (value, found)
                    && self.gives_one_by_one(self.numbered(value)) =>
            {
                false
            }
            Sym::ITER | Sym::ITERABLE | Sym::COLLECTION | Sym::SEQUENCE => match found {
                Ty::Str => self.can_be_for(index, None, Ty::Str),
                _ if known.is_function(found) => false,
                _ => {
                    let item = known.same_parts(found).or_else(|| self.item_by_type(found));
                    self.can_be_for(index, None, item.unwrap_or(Ty::Unknown))
                }
            },
            Sym::MAPPING if let (Some((key, item)), Expr::Tuple(parts)) = (known.entry(found), tree[index]) => {
                let mut both = tree.items[parts.range()].iter().zip([key, item]);
                both.all(|(&ty, part)| self.can_be_for(ty, None, part))
            }
            Sym::MAPPING if known.kind(found).is_some() => found == Ty::Empty(Kind::Dict),
            _ => match (kind.builtin(), found) {
                (Some(Builtin::Tuple), Ty::Tuple(_)) => match (tree[index], known.parts(found)) {
                    (Expr::Tuple(parts), Some(found)) => parts.len as usize == found.len(),
                    // Only the argument itself becomes one with any number of parts.
                    (Expr::Spread(item), Some(found)) if value.is_some() => {
                        found.iter().all(|&part| self.can_be_for(item, None, part))
                    }
                    (Expr::Spread(_), _) => false,
                    (_, found) => found.is_some_and(|parts| parts.len() == 1),
                },
                (Some(Builtin::Tuple), _) => known.is_row(found) && matches!(tree[index], Expr::Spread(_)),
                (Some(Builtin::List), _) => matches!(found, Ty::List(_)) && !known.is_row(found),
                (Some(Builtin::Set), _) => matches!(found, Ty::Set(_)),
                (Some(Builtin::Dict), _) => matches!(found, Ty::Dict(_) | Ty::Empty(Kind::Dict)),
                _ if let Use::Class(class) = self.out.scope.get(kind) => {
                    let generic = |class: u16| tree.classes[class as usize].generic;
                    let Ty::Class(found) = known.sure(found) else { return false };
                    if tree.classes[class as usize].protocol != Protocol::No {
                        return self.lacks_name(found, class).is_none();
                    }
                    known.above(found).any(|found| generic(found) == generic(class))
                }
                _ => !known.is_function(found),
            },
        }
    }

    /// Whether a function can be for a place that wants an object of a class as its result.
    fn can_return(&self, function: Ty, wanted: ExprId) -> bool {
        let known = &self.out.known;
        let Expr::Item { object, .. } = self.tree[wanted] else { return true };
        let Expr::Name(name) = self.tree[object] else { return true };
        let returns = match known.sure(function) {
            Ty::Class(class) => known.callee(class).map(|callee| callee.returns),
            ty => known.signed(ty).map(|signed| signed.returns),
        };
        let is_class = matches!(self.out.scope.get(name), Use::Class(_));
        !is_class || returns.is_none_or(|returns| self.can_be_for(wanted, None, returns))
    }

    /// Whether a function can be called like this.
    fn takes(&self, function: u32, args: &[Arg], fit: Fit) -> bool {
        let (tree, known) = (self.tree, &self.out.known);
        let code = self.code_of(function);
        let has_object = (code.class.is_some() && code.kind != MethodKind::Static) as usize;
        let params = &tree.params(code)[has_object..];
        let wanted = &self.out.signatures[function as usize].params[has_object..];
        // A class with type parameters only knows them once it has these arguments.
        let of_generic =
            |class: u32| code.name.sym == Sym::DUNDER_INIT && tree.classes[class as usize].generic.is_some();
        let is_generic = code.generic.is_some() || code.class.is_some_and(of_generic);
        let mut given = vec![false; params.len()];
        let mut place = 0;
        // What the first of any number of tasks gives, which is what the others have to give too.
        let mut awaited = None;
        for arg in args {
            match params.get(place).map(|param| param.given) {
                // Everything else is for the function that it got.
                Some(Given::All) => break,
                Some(Given::Parts) if arg.name.is_none() => continue,
                _ => {}
            }
            let position = match arg.name {
                Some(name) => {
                    let named = params.iter().position(|p| tree.symbols.look_same(p.name.sym, name.sym));
                    let named = named.filter(|&at| !matches!(params[at].given, Given::ByPlace | Given::Never));
                    named.or_else(|| params.iter().position(|p| p.given == Given::Others && name.sym != Sym::OTHERS))
                }
                None => {
                    while params.get(place).is_some_and(|param| param.given == Given::Never) {
                        place += 1;
                    }
                    let has_place = |param: &Param| !matches!(param.given, Given::ByName | Given::Others | Given::Here);
                    params.get(place).is_some_and(has_place).then_some(place)
                }
            };
            let Some(position) = position else { return false };
            if self.is_nothing(&params[position]) && self.out.types[arg.value.index()] != Ty::None {
                return false;
            }
            if self.out.types[arg.value.index()] != Ty::None
                && fit != Fit::Loosely
                && params[position].ty.is_some_and(|ty| self.is_literal_for(ty, arg.value) == Some(false))
            {
                return false;
            }
            let is_rest = params[position].given == Given::Rest;
            place += (arg.name.is_none() && !is_rest) as usize;
            given[position] = true;
            if is_generic {
                let is_spread = matches!(tree[arg.value], Expr::Spread(_));
                let found = self.out.types[arg.value.index()];
                let fits = |ty| match tree[arg.value] {
                    Expr::Spread(items) => {
                        let item = known.item(self.out.types[items.index()]);
                        self.wants_iterator(ty) || item.is_none_or(|item| !self.is_iterator_object(item))
                    }
                    _ if self.can_be_for(ty, Some(arg.value), found) => true,
                    _ => fit != Fit::Exactly && self.wants_iterator(ty) && self.can_be_gone_over(found),
                };
                if is_spread && !is_rest || !params[position].ty.is_none_or(fits) {
                    return false;
                }
                if is_rest && let Some(result) = self.awaited_result(found) {
                    if awaited.is_some_and(|before| before != result) {
                        return false;
                    }
                    awaited = Some(result);
                }
                continue;
            }
            let wanted = wanted[position];
            let found = self.out.types[arg.value.index()];
            // Nothing else becomes a tuple with any number of parts.
            let is_tuple = matches!(found, Ty::Tuple(_) | Ty::Empty(Kind::Tuple) | Ty::Unknown) || known.is_row(found);
            if !is_rest && known.is_row(known.sure(wanted)) && !is_tuple {
                return false;
            }
            let (found, wanted) = match tree[arg.value] {
                Expr::Spread(_) if !is_rest => return false,
                Expr::Spread(items) => (known.item(self.out.types[items.index()]), known.item(wanted)),
                _ if is_rest => (Some(self.out.types[arg.value.index()]), known.item(wanted)),
                _ if params[position].given == Given::Others => {
                    (Some(self.out.types[arg.value.index()]), known.entry(wanted).map(|entry| entry.1))
                }
                _ if let Ty::Dict(_) = known.sure(wanted) => match self.out.types[arg.value.index()] {
                    Ty::Empty(Kind::Dict) => (Some(wanted), Some(wanted)),
                    found => (Some(found), Some(wanted)),
                },
                _ => match (self.plain_or_own(arg.value, wanted), known.item(known.sure(wanted))) {
                    (found, None) => (Some(found), Some(wanted)),
                    // A text has texts as its items, and never becomes a list.
                    (Ty::Str, _) if self.is_list(&params[position]) => (Some(Ty::Str), Some(wanted)),
                    (found, _) if known.has_bytes(known.sure(wanted)) => (Some(found), Some(wanted)),
                    // Whatever has the right items can become a list of them.
                    (Ty::Tuple(_), Some(item)) if let Some(parts) = known.parts(self.out.types[arg.value.index()]) => {
                        (parts.iter().copied().find(|&part| !known.fits(part, item)).or(Some(item)), Some(item))
                    }
                    (found, item) => (known.item(found), item),
                },
            };
            let (found, wanted) = (found.unwrap_or(Ty::Unknown), wanted.unwrap_or(Ty::Unknown));
            let found = match known.sure(wanted) {
                Ty::Class(_) => found,
                _ if self.is_based(found) => self.plain_type(found),
                _ => found,
            };
            if let Some(signed) = known.signed(known.sure(wanted))
                && matches!(found, Ty::BuiltIn(_) | Ty::Type(_) | Ty::Lambda(_))
            {
                if !self.can_be_called_with(found, Some(signed.params.len())) {
                    return false;
                }
                continue;
            }
            if let Ty::Type(class) = found {
                let is_above = |ty: &Ty| matches!(*ty, Ty::ClassOf(base) if known.is_below(class, base));
                if known.choices(known.sure(wanted)).iter().any(is_above) {
                    continue;
                }
            }
            let param = &params[position];
            let becomes_one = || {
                known.converts(found, wanted)
                    || self.becomes_plain(param, found, wanted)
                    || self.path_methods(param, found, wanted).is_some()
                    || self.buffer_methods(param, found, wanted).is_some()
            };
            // The place of a new dictionary says what it can have in it.
            let is_new = matches!(tree[arg.value], Expr::Dict(_) | Expr::Comprehension { gives: Gives::Dict, .. });
            let parts = known.entry(found).zip(known.entry(known.sure(wanted))).filter(|_| is_new);
            // An `Any` only learns from a call that this can be in it.
            let is_open = |found| fit == Fit::Loosely && known.anything(found) == Some(Sym::ANY);
            let fits = |found, wanted| known.fits(found, wanted) || known.anything(wanted).is_some() || is_open(found);
            let has_parts = parts.is_some_and(|((key, value), (wanted_key, wanted_value))| {
                fits(key, wanted_key) && fits(value, wanted_value)
            });
            if !fits(found, wanted) && !has_parts && !(fit != Fit::Exactly && becomes_one()) {
                return false;
            }
        }
        // A version with `**items` is there for calls with names.
        let can_miss = |p: &Param| p.default.is_some() || matches!(p.given, Given::Rest | Given::Parts | Given::All);
        params.iter().zip(given).all(|(param, given)| given || can_miss(param))
    }
}

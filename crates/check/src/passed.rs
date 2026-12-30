//! `Callable[P, R]`, and functions that take whatever another one takes: `*args: P.args,
//! **kwargs: P.kwargs`.
//!
//! `P` stands for all parameters of a function, with their names and defaults. A call gives one
//! value for each of them, so what comes in between can pass them on without a look at them.

use crate::closures::{Callee, Model, Signed};
use crate::walk::Checker;
use crate::{Ty, Types, Use};
use typhon_base::Diagnostic;
use typhon_syntax::{Arg, Expr, ExprId, Function, Given, Param, StandsFor, Sym};

impl Types {
    /// Whether a function has parameters that a type like `Callable[[A], B]` can't describe.
    pub(crate) fn is_odd(&self, like: Option<Model>) -> bool {
        like.is_some_and(|like| self.odd.contains(&like.function))
    }

    /// Whether something is wrong with a type, or with a type in the header of a function.
    pub(crate) fn is_vague(&self, ty: Ty) -> bool {
        let Ty::Class(class) = ty else { return ty == Ty::Unknown };
        self.callee(class).is_some_and(|callee| callee.returns == Ty::Unknown || callee.params().contains(&Ty::Unknown))
    }
}

impl Checker<'_, '_> {
    pub(crate) fn is_params(&self, name: Sym) -> bool {
        self.tree
            .generics
            .iter()
            .flat_map(|generic| &generic.params)
            .any(|p| p.name.sym == name && p.stands_for == StandsFor::Params)
    }

    /// The function that `P` stands for at this point.
    pub(crate) fn params_given(&self, name: Sym) -> Option<&Signed> {
        self.out.known.signed(self.type_given(name)?)
    }

    /// The parameters of a function as a type for `P`, and what the function returns.
    pub(crate) fn all_params(&mut self, ty: Ty) -> Option<(Ty, Ty)> {
        let ty = self.out.known.sure(ty);
        let (params, like, returns) = match ty {
            Ty::Class(class) => {
                let mut callee = self.out.known.callee(class)?.clone();
                callee.like = callee.like.filter(|like| !self.is_bound(like.function));
                let types = match callee.like {
                    Some(Model { function, .. }) if function == callee.function => {
                        self.out.signatures[function as usize].params[self.hidden_params(function)..].to_vec()
                    }
                    _ => callee.params(),
                };
                (types, callee.like, callee.returns)
            }
            _ => {
                let signed = self.out.known.signed(ty)?.clone();
                (signed.params, signed.like, signed.returns)
            }
        };
        if let Some(Model { function: like, .. }) = like {
            let by_place = |p: &Param| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace);
            let own = &self.tree.params(&self.tree.functions[like as usize])[self.hidden_params(like)..];
            if !own.iter().all(by_place) {
                self.out.known.odd.insert(like);
            }
        }
        Some((self.out.known.function_like(params, Ty::None, like), returns))
    }

    /// The same for `Concatenate[A, B, P]`: the types before the `P` come first.
    pub(crate) fn params_after(&mut self, ty: Ty, count: usize) -> Option<(Vec<Ty>, Ty, Ty)> {
        let (all, returns) = self.all_params(ty)?;
        let Signed { mut params, like, .. } = self.out.known.signed(all)?.clone();
        if params.len() < count {
            return None;
        }
        if let Some(Model { function, left_out, more }) = like {
            let own = &self.tree.params(&self.tree.functions[function as usize])[self.hidden_params(function)..];
            let mut first = own.iter().skip(left_out).take(count.saturating_sub(more));
            if !first.all(|p| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace)) {
                return None;
            }
        }
        let rest = params.split_off(count);
        let rest = self.out.known.function_like(rest, Ty::None, like.map(|like| like.without(count)));
        Some((params, rest, returns))
    }

    /// The types before the `P` in `Concatenate[A, B, P]`, and the `P`.
    pub(crate) fn parts_before(&self, params: ExprId) -> Option<(&[ExprId], ExprId)> {
        let Expr::Item { object, index } = self.tree[params] else { return None };
        let (Expr::Name(Sym::CONCATENATE), Expr::Tuple(parts)) = (self.tree[object], self.tree[index]) else {
            return None;
        };
        let (&last, first) = self.tree.items[parts.range()].split_last()?;
        Some((first, last))
    }

    /// Whether this stands for a method with its object, which nobody can give. What is left can
    /// only be given by place.
    fn is_bound(&self, function: u32) -> bool {
        let code = &self.tree.functions[function as usize];
        let params = &self.tree.params(code)[self.hidden_params(function)..];
        code.remarks.is_hidden
            && params.split_last().is_some_and(|(object, own)| {
                object.given == Given::ByName
                    && object.default.is_some_and(|value| matches!(self.tree[value], Expr::Name(_)))
                    && own.iter().all(|p| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace))
            })
    }

    /// The function whose parameters another one takes over.
    pub(crate) fn like_of(&self, function: &Function) -> Option<Model> {
        let all = self.tree.params(function).last().filter(|param| param.given == Given::All)?;
        let Expr::Attribute { object, .. } = self.tree[all.ty?] else { return None };
        let Expr::Name(name) = self.tree[object] else { return None };
        self.params_given(name)?.like
    }

    /// A function with `*args: P.args, **kwargs: P.kwargs`, as a value.
    pub(crate) fn note_passing(&mut self, class: u16, function: u32, skip: usize) {
        let signature = &self.out.signatures[function as usize];
        let (all, own) = signature.params[skip..].split_last().expect("it has at least this one");
        let more = self.out.known.parts(*all).unwrap_or_default();
        let params: Vec<Ty> = own.iter().chain(more).copied().collect();
        let written = &self.tree.params(&self.tree.functions[function as usize])[skip..];
        let is_plain = |p: &Param| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace) && p.default.is_none();
        let like =
            signature.like.filter(|_| written[..own.len()].iter().all(is_plain)).map(|like| like.with(own.len()));
        let returns = signature.returns.unwrap_or(Ty::Unknown);
        self.set_callee(class, Callee::passing(function, params, returns, like));
    }

    /// The arguments of a call for something with the parameters of a function.
    pub(crate) fn arguments_like(&mut self, id: ExprId, like: Model, types: &[Ty], args: &[Arg]) {
        let Model { function: like, left_out, more } = like;
        let (first, args) = args.split_at(more.min(args.len()));
        if !self.are_by_place(first) {
            return;
        }
        if more > 0 {
            self.arguments_by_place(id, &types[..more], first);
        }
        let types = &types[more..];
        let code = &self.tree.functions[like as usize];
        let params = &self.tree.params(code)[self.hidden_params(like) + left_out..];
        self.match_arguments(id, code.name, params, types, args);
        let count = self.note_odd_call(id, like, args, params.len());
        let is_left_out = |param: &&Param| {
            let needs_object =
                code.inner.is_some() && param.default.is_some_and(|value| matches!(self.tree[value], Expr::Name(_)));
            needs_object
                && !args
                    .iter()
                    .any(|arg| arg.name.is_some_and(|name| self.tree.symbols.look_same(name.sym, param.name.sym)))
        };
        if let Some(param) = params.iter().skip(count).find(is_left_out) {
            let what =
                format!("leaving out `{}`, whose default is only known while running, is", self.tree.name(param.name));
            self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
        }
    }

    /// Notes a call that doesn't give all arguments by place. Returns how many it has.
    pub(crate) fn note_odd_call(&mut self, id: ExprId, like: u32, args: &[Arg], wanted: usize) -> usize {
        let is_plain = |arg: &Arg| arg.name.is_none();
        let spread = |arg: &Arg| match self.tree[arg.value] {
            Expr::Spread(items) => self.out.known.parts(self.out.types[items.index()]).map_or(0, <[Ty]>::len),
            _ => 1,
        };
        let count: usize = args.iter().map(spread).sum();
        if self.out.known.odd.contains(&like) || count != wanted || !args.iter().all(is_plain) {
            self.odd_calls.push((id, like));
        }
        count
    }

    /// The arguments of a call of a function with `*args: P.args, **kwargs: P.kwargs`.
    pub(crate) fn arguments_for_all(&mut self, id: ExprId, function: u32, args: &[Arg], skip: usize) {
        let code = &self.tree.functions[function as usize];
        let params = &self.tree.params(code)[skip..];
        let signature = &self.out.signatures[function as usize];
        let (types, like) = (signature.params[skip..].to_vec(), signature.like);
        let own = params.len() - 1;
        let (first, more) = args.split_at(own.min(args.len()));
        if !self.are_by_place(first) {
            return;
        }
        self.match_arguments(id, code.name, &params[..own], &types[..own], first);
        let Some(all) = self.out.known.parts(types[own]).map(<[Ty]>::to_vec) else { return };
        match like {
            Some(like) if !self.tree.passes_all(more) => self.arguments_like(id, like, &all, more),
            _ => self.arguments_by_place(id, &all, more),
        }
    }

    /// Whether the arguments before those of another function are plain ones. If not, that was
    /// reported.
    fn are_by_place(&mut self, first: &[Arg]) -> bool {
        let is_plain = |arg: &Arg| arg.name.is_none() && !matches!(self.tree[arg.value], Expr::Spread(_));
        let odd = first.iter().find(|arg| !is_plain(arg));
        if let Some(odd) = odd {
            let what = "a name or a `*` for an argument before the `*args` of another function is";
            self.report(Diagnostic::unsupported(what, self.tree.span(odd.value)));
        }
        odd.is_none()
    }

    /// `@wraps` at the top of a module leaves a variable that any function can ask for.
    pub(crate) fn share_names(&mut self) {
        let names = self.tree.functions.iter().filter(|code| code.inner.is_none()).flat_map(|c| c.remarks.renamed);
        for name in names.flatten() {
            if let Use::Global(number) = self.out.scope.get(name) {
                self.out.module[number as usize].shared = true;
            }
        }
    }

    /// Nobody may see that a call was written in another way than by place.
    pub(crate) fn check_odd_calls(&mut self) {
        let tree = self.tree;
        for (id, like) in std::mem::take(&mut self.odd_calls) {
            let sees = |&(function, code): &(usize, &Function)| {
                code.remarks.sees_call && self.out.signatures[function].like.is_some_and(|of| of.function == like)
            };
            let Some((_, code)) = tree.functions.iter().enumerate().find(sees) else { continue };
            let call = tree.span(id);
            let is_inside = |problem: &Diagnostic| {
                let at = problem.main.span;
                call.lo <= at.lo && at.hi <= call.hi
            };
            if self.problems.iter().any(is_inside) {
                continue;
            }
            let what = "calling this in any other way than with all arguments by place is";
            let problem = Diagnostic::unsupported(what, call);
            let label = "this wrapper does more with its arguments than pass them on";
            self.report(problem.also(tree.name_span(code.name), label));
        }
    }
}

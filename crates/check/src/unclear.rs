//! Calls of an `Any`. Every function that ever gets to an `Any` can be behind it, so the program
//! finds out which one it is, and tests the arguments for the types that it wants.

use crate::closures::UNCLEAR;
use crate::walk::Checker;
use crate::{Ty, Types};
use typhon_base::{Diagnostic, Span};
use typhon_syntax::{Arg, Expr, ExprId, Given, Param, Sym, Tree};

/// Where a parameter gets its value from.
#[derive(Clone, PartialEq, Debug)]
pub enum Supply {
    /// The argument at this place of the call.
    Given(usize),
    Default,
    /// The list for `*args`, from these arguments.
    Rest(Vec<usize>),
    /// The empty dictionary for `**options`.
    Others,
}

/// What each parameter of a function gets from such a call, or `None` if it can't be called like
/// this. The object or class of a method isn't among them.
pub fn supplies(tree: &Tree, function: u32, args: &[Arg]) -> Option<Vec<Supply>> {
    let code = &tree.functions[function as usize];
    supplied(&tree.params(code)[code.class.is_some() as usize..], args)
}

/// The same for these parameters.
pub(crate) fn supplied(params: &[Param], args: &[Arg]) -> Option<Vec<Supply>> {
    let mut supplies = vec![];
    for param in params {
        supplies.push(match param.given {
            Given::ByPlaceOrName | Given::ByPlace | Given::ByName | Given::Here => None,
            Given::Rest => Some(Supply::Rest(vec![])),
            Given::Others => Some(Supply::Others),
            Given::Parts | Given::All | Given::Never => return None,
        });
    }
    let mut places = (0..params.len()).filter(|&at| matches!(params[at].given, Given::ByPlaceOrName | Given::ByPlace));
    for (at, arg) in args.iter().enumerate() {
        let place = match arg.name {
            Some(name) => Some(params.iter().position(|param| param.takes_name() && param.name.sym == name.sym)?),
            None => places.next(),
        };
        match place {
            Some(place) if supplies[place].is_some() => return None,
            Some(place) => supplies[place] = Some(Supply::Given(at)),
            None => {
                let rest = supplies.iter_mut().flatten().find_map(|supply| match supply {
                    Supply::Rest(rest) => Some(rest),
                    _ => None,
                });
                rest?.push(at);
            }
        }
    }
    let or_default =
        |(supply, param): (Option<Supply>, &Param)| supply.or_else(|| param.default.map(|_| Supply::Default));
    supplies.into_iter().zip(params).map(or_default).collect()
}

impl Types {
    /// Whether a call of an `Any` can get to a function like this.
    pub fn takes_unclear(&self, number: u16, args: &[Arg]) -> bool {
        self.functions[number as usize].params.len() == args.len() && args.iter().all(|arg| arg.name.is_none())
    }

    /// The functions that such a call can run if the `Any` has this type.
    pub fn unclear_callees(&self, tree: &Tree, ty: Ty, args: &[Arg]) -> Vec<u32> {
        match ty {
            Ty::Function(number) if self.takes_unclear(number, args) => {
                let callees = self.takers[number as usize].iter().filter_map(|&class| self.callee(class));
                callees.map(|callee| callee.function).collect()
            }
            _ => match self.special(ty, Sym::CALL) {
                Some((class, function)) if supplies(tree, function, args).is_some() => {
                    self.implementations(tree, class, Sym::CALL)
                }
                _ => vec![],
            },
        }
    }
}

impl Checker<'_, '_> {
    /// The type of `value(...)` for an `Any`.
    pub(crate) fn call_unclear(&mut self, id: ExprId, ty: Ty, args: &[Arg], what: Span) -> Ty {
        for arg in args {
            if let Expr::Spread(_) = self.tree[arg.value] {
                let problem = Diagnostic::unsupported("`*` in a call of an `Any` is", self.tree.span(arg.value));
                self.report(problem.help("a `Callable[...]` says what the function takes"));
                return Ty::Unknown;
            }
        }
        for (place, arg) in args.iter().enumerate() {
            self.value(arg.value);
            // If every function takes anything there, a new dictionary gets items that can be anything.
            if let Some(wanted) =
                self.wanted_unclear(ty, args, place).filter(|&ty| self.out.known.anything(ty).is_some())
            {
                self.fit(arg.value, wanted, None);
            }
            if self.settle(arg.value) == Ty::Unknown {
                return Ty::Unknown;
            }
        }
        let mut returns = vec![];
        for ty in self.out.known.alternatives(ty) {
            match ty {
                Ty::Function(number) if self.out.known.takes_unclear(number, args) => {
                    self.note_any(id, number.into());
                    returns.push(self.out.known.functions[number as usize].returns);
                }
                _ if self.out.known.is_held(ty) => returns.push(self.make_held(id, ty, args)),
                _ => returns.extend(self.unclear_method(id, ty, args)),
            }
        }
        if returns.is_empty() {
            let title = "no function that gets to an `Any` takes these arguments";
            self.report(Diagnostic::new("E0205", title, what, ""));
            return Ty::Unknown;
        }
        if returns.contains(&Ty::Unknown) {
            return Ty::Unknown;
        }
        let whole = self.one_type(&returns);
        if self.out.known.is_any(whole) {
            for ty in returns.into_iter().flat_map(|ty| self.out.known.alternatives(ty)).collect::<Vec<Ty>>() {
                self.learn_anything(Sym::ANY, ty);
            }
        }
        whole
    }

    /// The type of the parameter that gets an argument, if it is the same for all functions.
    fn wanted_unclear(&self, ty: Ty, args: &[Arg], place: usize) -> Option<Ty> {
        let known = &self.out.known;
        let mut all = known.alternatives(ty).into_iter().map(|ty| match ty {
            Ty::Function(number) if known.takes_unclear(number, args) => {
                known.functions[number as usize].params.get(place).copied()
            }
            _ => {
                let (_, function) = known.special(ty, Sym::CALL)?;
                let skipped = usize::from(self.tree.functions[function as usize].class.is_some());
                let at = supplies(self.tree, function, args)?.iter().position(|one| *one == Supply::Given(place))?;
                self.out.signatures[function as usize].params.get(at + skipped).copied()
            }
        });
        let first = all.next()??;
        all.all(|other| other == Some(first)).then_some(first)
    }

    /// Notes what the functions return that got to an `Any`. A call can come before the code that
    /// makes them, and then only the look before knows.
    pub(crate) fn remember_unclear(&mut self) {
        for &ty in self.lessons.anything.get(&Sym::ANY).map_or(&[][..], |all| all) {
            if let Ty::Class(class) = ty
                && let Some(returns) = self.out.known.callee(class).map(|callee| callee.returns)
                && returns != Ty::Unknown
            {
                self.lessons.is_new |= self.lessons.unclear.insert(class, returns) != Some(returns);
            }
        }
    }

    /// What the `__call__` of a function or another object returns, if it takes these arguments.
    fn unclear_method(&mut self, id: ExprId, ty: Ty, args: &[Arg]) -> Option<Ty> {
        let (class, function) = self.out.known.special(ty, Sym::CALL)?;
        let skipped = usize::from(self.tree.functions[function as usize].class.is_some());
        let wanted = self.out.signatures[function as usize].params[skipped..].to_vec();
        for (supply, wanted) in supplies(self.tree, function, args)?.into_iter().zip(wanted) {
            if let Supply::Given(place) = supply {
                self.note_functions(self.out.types[args[place].value.index()], wanted);
            }
        }
        let returns = match self.result_of(function, class) {
            Ty::Unknown => self.lessons.unclear.get(&class).copied().unwrap_or(Ty::Unknown),
            returns => returns,
        };
        if Types::is_each(Some(returns)) {
            return None;
        }
        let all = self.out.known.implementations(self.tree, class, Sym::CALL);
        if !self.flow.facts.is_empty() {
            self.flow.hidden.extend(all.iter().map(|&function| (id, Some(function))));
        }
        self.unclear.insert(class, all);
        self.note_any(id, UNCLEAR + u32::from(class));
        Some(returns)
    }
}

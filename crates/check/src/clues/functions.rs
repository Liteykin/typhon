//! Functions as values in code without types. A value stays the one function that it is, so a
//! call through any variable, attribute or list still tells its parameters what they get, and
//! gets what it returns. Functions that are in the same place take and return the same.

use super::*;
use crate::{Checked, Signature};
use typhon_syntax::{Arg, ClassKind, List};

/// Why nobody can write down the type of a function.
pub(super) enum Problem {
    /// It takes or returns itself.
    Endless,
    /// It is called with different numbers of arguments. These are two of the calls.
    Count([(usize, Span); 2]),
}

/// What stands for a parameter, or for the result of a function.
pub(super) fn slot_for(source: &Source, tree: &Tree, name: Name) -> Slot {
    if tree.forwarding.contains(&name) {
        // `@above` can return something else than its function does.
        return MADE_UP | NAMELESS | name.at;
    }
    if is_name_at(source, name.at, tree.symbols.name(name.sym)) { name.at } else { NAMELESS | name.sym.0 }
}

impl Clues {
    /// Makes two slots stand for the same. Returns whether that is new.
    pub(super) fn unite(&mut self, a: Slot, b: Slot) -> bool {
        let (a, b) = (self.root(a), self.root(b));
        if a != b {
            self.links.insert(a.max(b), a.min(b));
        }
        a != b
    }

    /// The functions that can be where one is.
    fn others(&self, class: u16) -> BTreeSet<u16> {
        let mut all = BTreeSet::from([class]);
        loop {
            let count = all.len();
            for &(a, b) in &self.pairs {
                if all.contains(&a) || all.contains(&b) {
                    all.extend([a, b]);
                }
            }
            if all.len() == count {
                return all;
            }
        }
    }

    /// The places where functions meet say what they take and return. Returns whether some met
    /// for the first time.
    pub(super) fn meet(&mut self, source: &Source, tree: &Tree, checked: &mut Checked) -> bool {
        let known = &mut checked.known;
        let slots_of = |number: u32| {
            let function = &tree.functions[number as usize];
            let skip = (function.class.is_some() && function.kind != MethodKind::Static) as usize;
            let types = &checked.signatures[number as usize];
            let params = tree.params(function)[skip..].iter().zip(&types.params[skip..]);
            let params = params.take_while(|(param, _)| !param.takes_many() && param.given != Given::ByName);
            let params = params.map(|(p, &ty)| (slot_for(source, tree, p.name), p.ty.map(|_| ty), p.name.at));
            let returns = (types.returns.filter(|_| function.returns.is_some()), function.name.at);
            (params.collect::<Vec<_>>(), (slot_for(source, tree, function.name), returns.0, returns.1))
        };
        let slots = |class: u16| slots_of(tree.classes[class as usize].methods.0);
        let mut is_new = false;
        for (a, b) in known.together.as_mut().map(std::mem::take).unwrap_or_default() {
            self.pairs.insert((a.min(b), a.max(b)));
        }
        let methods: Vec<_> = self.methods.iter().map(|&(a, b)| (slots_of(a), slots_of(b))).collect();
        let functions = self.pairs.iter().map(|&(a, b)| (slots(a), slots(b)));
        for ((params, returns), (others, other)) in functions.chain(methods).collect::<Vec<_>>() {
            for (a, b) in params.into_iter().zip(others).chain([(returns, other)]) {
                is_new |= self.unite(a.0, b.0);
                // What somebody wrote down holds for the others too.
                for ((slot, ty, _), (_, written, at)) in [(a, b), (b, a)] {
                    if let (None, Some(written)) = (ty, written) {
                        self.facts.entry(slot).or_default().add(written, name_at(source, at));
                    }
                }
            }
        }
        let mut flows: Vec<(u16, u16)> = vec![];
        for (from, to) in std::mem::take(&mut known.flows).into_inner().into_iter().flatten() {
            if let Ty::Class(class) = from {
                flows.push((class, to));
            }
        }
        flows.sort_unstable();
        let has_own = |slot: &Slot| self.facts.get(slot).is_some_and(|facts| !facts.seen.is_empty());
        let given = flows.iter().flat_map(|flow| slots(flow.0).0).filter(|param| param.1.is_none());
        self.passed = given.map(|param| param.0).filter(|slot| !has_own(slot)).collect();
        for (class, wanted) in flows {
            let signed = known.functions[wanted as usize].clone();
            let (params, returns) = slots(class);
            let result = (signed.returns != Ty::None).then_some((returns, signed.returns));
            for ((slot, written, at), ty) in params.into_iter().zip(signed.params).chain(result) {
                if written.is_none() {
                    self.facts.entry(slot).or_default().add(ty, name_at(source, at));
                }
            }
        }
        is_new
    }
}

impl Checker<'_, '_> {
    /// Whether types are being found for the parameter or the function with this name, and what
    /// stands for it.
    pub(super) fn slot_named(&self, name: Name) -> Slot {
        slot_for(self.source, self.tree, name)
    }

    /// What a function takes, as far as that isn't only known from where it is passed to.
    pub(crate) fn taken_itself(&self, function: Ty, mut taken: Vec<Ty>) -> Vec<Ty> {
        let (Ty::Class(class), Some(clues)) = (function, &self.clues) else { return taken };
        let class = &self.tree.classes[class as usize];
        if class.kind == ClassKind::Function && !clues.passed.is_empty() {
            let function = &self.tree.functions[class.methods.0 as usize];
            let params = self.tree.params(function).iter().skip(usize::from(function.inner.is_some()));
            for (ty, param) in taken.iter_mut().zip(params) {
                if param.ty.is_none() && clues.passed.contains(&self.slot_named(param.name)) {
                    *ty = Ty::Unknown;
                }
            }
        }
        taken
    }

    /// A function goes to a place with a `Callable` that says what it gets, as far as that is known.
    pub(crate) fn note_passed(&mut self, class: u16, value: ExprId, types: &[Option<Ty>]) {
        let tree = self.tree;
        let Some(class) = tree.classes.get(class as usize).filter(|class| class.kind == ClassKind::Function) else {
            return;
        };
        let function = &tree.functions[class.methods.0 as usize];
        let skip = usize::from(function.inner.is_some());
        for (param, ty) in tree.params(function).iter().skip(skip).zip(types) {
            if let (None, Given::ByPlaceOrName | Given::ByPlace, Some(ty)) = (param.ty, param.given, *ty)
                && self.out.known.is_complete(ty)
            {
                self.note(self.slot_named(param.name), ty, tree.span(value));
            }
        }
    }

    /// What a `lambda` takes and returns, as far as that is known before anyone looks at it.
    pub(crate) fn untyped_signature(&mut self, function: &Function) -> Signature {
        let params = self.tree.params(function).iter();
        let params = params.map(|param| self.untyped_parameter(param, None)).collect();
        let slot = self.slot_named(function.name);
        Signature { params, returns: self.known_here(slot), like: None }
    }

    /// A `lambda` where it is written. What it takes is known from its calls.
    pub(crate) fn untyped_lambda(&mut self, id: ExprId, class: u16, function: u32, defaults: List) -> Ty {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let mut given = defaults.range().skip(1).step_by(2);
        let mut types = vec![Ty::Class(class)];
        let (before, mut taken) = (code.inner.expect("it is inside").taken.len as usize, 0);
        for param in &tree.params(code)[1..] {
            let is_taken = param.default.is_some_and(|value| self.is_taken(class.into(), value));
            let default = param.default.map(|value| match is_taken {
                true => tree.items[given.next().expect("each has a value")],
                false => value,
            });
            let default = default.map(|value| match self.out.types[value.index()] {
                Ty::Unknown => (value, self.constant_in(value)),
                ty => (value, ty),
            });
            if let (true, Some((value, ty))) = (code.remarks.is_hidden, default)
                && (ty == Ty::Unknown || self.out.known.kind(ty).is_some())
                && let Some((slot, _)) = self.slot_of(value)
            {
                // `items.append` as a value still changes the same list.
                let own = self.slot_named(param.name);
                self.clues.as_mut().expect("only called with clues").unite(own, slot);
            }
            let mut ty = self.untyped_parameter(param, default);
            if let (Ty::Unknown, Some((_, default))) = (ty, default) {
                ty = default;
            }
            if is_taken {
                self.out.known.classes[class as usize].fields[before + taken].ty = Some(ty);
                taken += 1;
            }
            types.push(ty);
        }
        self.out.signatures[function as usize].params = types;
        let found = self.lambda_body(function, None);
        let slot = self.slot_named(code.name);
        self.note(slot, found, tree.span(id));
        let known = self.known_here(slot);
        self.out.signatures[function as usize].returns = Some(known.unwrap_or(found));
        self.note_callee(class, function);
        self.out.types[id.index()] = Ty::Class(class);
        Ty::Class(class)
    }

    /// The default of a parameter that a function takes along.
    pub(crate) fn note_default(&mut self, param: &Param, ty: Ty, at: Span) {
        let slot = self.slot_named(param.name);
        if let Some(clues) = self.clues.as_mut().filter(|_| param.ty.is_none()) {
            clues.defaults.insert(slot, (ty, at));
        }
    }

    /// A function takes a variable along. What it does with that says something about it too.
    pub(crate) fn note_taken(&mut self, function: u32, sym: Sym) {
        if self.clues.is_some()
            && let Some((slot, _)) = self.slot_of_name(sym)
            && let Some(clues) = &mut self.clues
        {
            clues.taken.insert((function, sym), slot);
        }
    }

    /// `@cache` above a function, or `partial(function, 1)`: calls of what comes out of these are
    /// calls of the function.
    pub(crate) fn note_wrapped(&mut self, slot: Option<Slot>, value: ExprId) {
        if let (Some(slot), Some(function)) = (slot, self.decorated(value)) {
            let code = &self.tree.functions[function as usize];
            let params = self.tree.params(code)[self.hidden_params(function)..].to_vec();
            if let Some(clues) = &mut self.clues {
                clues.opens.is_new |= clues.wrapped.insert(slot, params).is_none();
            }
            return;
        }
        let Expr::Call { callee, args } = self.tree[value] else { return };
        let Use::Function(wrapper) = self.out.scope.get(callee) else { return };
        let name = self.tree.functions[wrapper as usize].name;
        let is_partial = self.tree.name(name) == "partial";
        if !(is_partial || matches!(self.tree.name(name), "cache" | "lru_cache"))
            || !self.source.is_built_in(self.tree.name_span(name))
        {
            return;
        }
        let [first, given @ ..] = &self.tree.args[args.range()] else { return };
        let Expr::Name(inner) = self.tree[first.value] else { return };
        let Use::Function(function) = self.out.scope.get(inner) else { return };
        let given = if is_partial { given } else { &[] };
        let all = self.tree.params(&self.tree.functions[function as usize]).to_vec();
        let params = self.note_given(all, given);
        if let (Some(clues), Some(slot)) = (&mut self.clues, slot) {
            clues.opens.is_new |= clues.wrapped.insert(slot, params).is_none();
        }
    }

    /// The function that a decorator with a `Callable[P, ...]` got, if what comes out takes the
    /// same.
    fn decorated(&self, value: ExprId) -> Option<u32> {
        let (made, inner) = match self.tree[value] {
            Expr::Call { callee, args } if args.len == 1 => {
                let Use::Function(function) = self.out.scope.get(callee) else { return None };
                (self.tree.functions[function as usize].returns?, self.tree.args[args.start as usize].value)
            }
            // `retry(3)(function)`
            Expr::Apply(args) if args.len == 2 => {
                let [callee, inner] = [0, 1].map(|at| self.tree.args[args.start as usize + at].value);
                let (function, is_maker) = match self.tree[callee] {
                    Expr::Name(name) => (name, false),
                    Expr::Call { callee, .. } => (callee, true),
                    _ => return None,
                };
                let Use::Function(function) = self.out.scope.get(function) else { return None };
                let returns = self.tree.functions[function as usize].returns?;
                (if is_maker { self.parts_of_function(returns)?.1 } else { returns }, inner)
            }
            _ => return None,
        };
        let Expr::Name(params) = self.tree[self.parts_of_function(made)?.0] else { return None };
        if !self.is_params(params) {
            return None;
        }
        match self.tree[inner] {
            Expr::Name(name) => match self.out.scope.get(name) {
                Use::Function(function) => Some(function),
                _ => None,
            },
            _ => self.decorated(inner),
        }
    }

    /// What is between the brackets of `Callable[..., ...]`.
    fn parts_of_function(&self, ty: ExprId) -> Option<(ExprId, ExprId)> {
        let Expr::Item { object, index } = self.tree[ty] else { return None };
        let (Expr::Name(Sym::CALLABLE), Expr::Tuple(parts)) = (self.tree[object], self.tree[index]) else {
            return None;
        };
        let &[params, returns] = &self.tree.items[parts.range()] else { return None };
        Some((params, returns))
    }

    /// A call of a variable that has such a function.
    pub(crate) fn note_wrapped_call(&mut self, callee: Sym, args: &[Arg]) {
        let Some((slot, _)) = self.slot_of_name(callee) else { return };
        let params = self.clues.as_ref().and_then(|clues| clues.wrapped.get(&slot)).cloned();
        if let Some(params) = params {
            self.note_call_with(&params);
            self.note_given(params, args);
        }
    }

    /// Notes what these parameters get. Returns those that still get nothing.
    fn note_given(&mut self, mut params: Vec<Param>, args: &[Arg]) -> Vec<Param> {
        for arg in args {
            let place = match arg.name {
                Some(name) => params.iter().position(|param| param.name.sym == name.sym),
                None => (!params.is_empty()).then_some(0),
            };
            let others = || params.iter().position(|param| param.given == Given::Others);
            let is_plain = !matches!(self.tree[arg.value], Expr::Spread(_));
            let place = place.or_else(|| others().filter(|_| arg.name.is_some_and(|name| name.sym != Sym::OTHERS)));
            let Some(place) = place.filter(|_| is_plain) else { break };
            let is_named_only = matches!(params[place].given, Given::ByName | Given::Others);
            if is_named_only && arg.name.is_none() {
                break;
            }
            let param = if params[place].takes_many() { params[place] } else { params.remove(place) };
            if param.ty.is_none() {
                self.note_argument(&param, arg.value);
            }
        }
        params
    }

    /// Somebody calls a function without knowing its name.
    pub(crate) fn note_value_call(&mut self, class: u16, args: &[Arg], at: Span) {
        let is_plain = |arg: &Arg| arg.name.is_none() && !matches!(self.tree[arg.value], Expr::Spread(_));
        if !args.iter().all(is_plain) || self.out.known.callee(class).is_none() {
            return;
        }
        if let Some(clues) = &mut self.clues {
            let seen = clues.counts.entry(class).or_default();
            if seen.iter().all(|other| other.0 != args.len()) {
                seen.push((args.len(), at));
            }
        }
    }

    /// The same type with `Callable[...]` in the place of each function.
    pub(super) fn as_written(&mut self, clues: &Clues, ty: Ty, depth: usize) -> Result<Ty, Problem> {
        if depth > MOST_NESTING {
            return Err(Problem::Endless);
        }
        Ok(match ty {
            Ty::Maybe(_) => {
                let sure = self.as_written(clues, self.out.known.sure(ty), depth)?;
                self.out.known.maybe(sure)
            }
            Ty::Class(class) if self.out.known.classes[class as usize].kind == ClassKind::Function => {
                let Some(callee) = self.out.known.callee(class).cloned() else { return Ok(Ty::Unknown) };
                let mut counts: Vec<(usize, Span)> = vec![];
                let mut least = 0;
                for other in clues.others(class) {
                    least = self.out.known.callee(other).map_or(0, |other| other.least).max(least);
                    for &(count, at) in clues.counts.get(&other).into_iter().flatten() {
                        if counts.iter().all(|seen| seen.0 != count) {
                            counts.push((count, at));
                        }
                    }
                }
                let count = match counts[..] {
                    [] => least,
                    [(count, _)] => count,
                    [first, second, ..] => return Err(Problem::Count([first, second])),
                };
                let mut params = vec![];
                for index in 0..count {
                    let Some(ty) = callee.params.get(index).copied().or(callee.rest) else { return Ok(Ty::Unknown) };
                    params.push(self.as_written(clues, ty, depth + 1)?);
                }
                let returns = self.as_written(clues, callee.returns, depth + 1)?;
                self.out.known.function_of(params, returns)
            }
            Ty::List(_) | Ty::Set(_) | Ty::Each(_) => {
                let item = self.out.known.item(ty).unwrap_or(Ty::Unknown);
                let item = self.as_written(clues, item, depth)?;
                match ty {
                    Ty::List(_) => self.out.known.sequence_of(item, self.out.known.kind(ty).unwrap_or(Kind::List)),
                    Ty::Set(_) => self.out.known.set_of(item),
                    _ => self.out.known.each_of(item),
                }
            }
            Ty::Dict(_) if !self.out.known.is_record(ty) => {
                let (key, value) = self.out.known.entry(ty).unwrap_or((Ty::Unknown, Ty::Unknown));
                let (key, value) = (self.as_written(clues, key, depth)?, self.as_written(clues, value, depth)?);
                self.out.known.dict_of(key, value)
            }
            Ty::Tuple(_) => {
                let parts = self.out.known.parts(ty).unwrap_or_default().to_vec();
                let parts = parts.into_iter().map(|part| self.as_written(clues, part, depth));
                let parts = parts.collect::<Result<_, _>>()?;
                self.out.known.tuple_of(parts)
            }
            ty => ty,
        })
    }

    /// Whether a type says something about a function.
    pub(super) fn has_function(&self, ty: Ty) -> bool {
        let mut classes = vec![];
        self.out.known.classes_in(ty, &mut classes);
        classes.iter().any(|&class| self.out.known.classes[class as usize].kind == ClassKind::Function)
    }

    /// Whether there is something in a list, set or dictionary that only a protocol describes.
    pub(super) fn holds_protocol(&self, ty: Ty) -> bool {
        let mut classes = vec![];
        self.out.known.classes_in(ty, &mut classes);
        self.out.known.kind(ty).is_some() && classes.iter().any(|&class| self.out.known.is_protocol(Ty::Class(class)))
    }
}

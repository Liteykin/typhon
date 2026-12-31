//! Generators that are objects.
//!
//! Most of them never need to be one: their code goes right into the loop that goes over them. But
//! a generator that goes over itself has no end there, and for a method that other classes
//! replace, nobody knows whose code that would be. And a variable can only hold an object.

use crate::generators::{Iteration, Start};
use crate::split::Act;
use crate::views::View;
use crate::waiting::Waiting;
use crate::walk::Checker;
use crate::{Kind, Ty, Types, Use};
use typhon_base::{Diagnostic, Early, Kept, Part, Set, Source, Span};
use typhon_syntax::{Arg, Builtin, Class, Expr, ExprId, Gives, Item, Name, StmtId, Sym, Way};

/// Why a generator has to be an object.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Why {
    Value,
    /// It goes over itself.
    Itself,
    /// Other classes have their own.
    Replaced,
    /// Its code would be in too many places.
    Large,
}

/// What keeps the items of an object, instead of a method that only a loop can use.
pub(crate) struct Twin {
    /// A method of the class, which is `_kept` if the function of the library calls that.
    name: Sym,
    function: &'static str,
    /// The class of the object, or the one above it for `super()`.
    of: Ty,
}

impl Checker<'_, '_> {
    /// Finds the class of the library that all of these objects have.
    pub(crate) fn find_iterator(&mut self) {
        let tree = self.tree;
        let is_it = |class: &&Class| {
            tree.name(class.name) == "Iterator" && self.source.file_of(class.name.at) == Source::FUNCTIONS
        };
        let class = tree.classes[..tree.prelude.classes as usize].iter().find(is_it);
        self.iterator = class.and_then(|class| class.generic);
        let waits = self.out.known.waits.iter().filter(|(_, waits)| waits.kind != Waiting::Coroutine);
        self.out.known.gives_items = waits.map(|(&class, waits)| (class, waits.item)).collect();
        let named = |name: &str| {
            let library = &tree.classes[..tree.prelude.classes as usize];
            library.iter().position(|class| tree.name(class.name) == name).map(|class| class as u16)
        };
        (self.out.known.range, self.out.known.slice) = (named("range"), named("slice"));
        (self.out.known.complex, self.out.known.view) = (named("complex"), named("memoryview"));
        self.out.known.any_class = named("_type");
        self.out.known.held = self.find_held();
    }

    /// The class of what gives items of a type. The next look has it if this one doesn't.
    pub(crate) fn iterator_of(&mut self, span: Span, item: Ty) -> Option<u16> {
        match self.class_with(span, self.iterator?, vec![item]) {
            Ty::Class(class) => Some(class),
            _ => None,
        }
    }

    /// The class of what a call of this generator makes, for these items.
    fn kept_class(&mut self, function: u32, item: Ty) -> Option<u16> {
        let (tree, code) = (self.tree, &self.tree.functions[function as usize]);
        let declared = code.returns.map(|returns| match tree[returns] {
            Expr::Item { object, .. } => tree[object],
            other => other,
        });
        // A generator expression is one of these too, if the program knows them.
        let is_expression = declared.is_none() && code.inner.is_some_and(|inner| inner.is_lambda);
        let is_declared = |class: Item| {
            matches!((declared, class), (Some(Expr::Name(name)), Item::Class(class))
                if self.out.scope.get(name) == Use::Class(class as u16))
        };
        let is_generator = |waiting: &(Waiting, u32)| {
            let class = tree.generics[waiting.1 as usize].item;
            waiting.0 == Waiting::Generator && (is_expression || is_declared(class))
        };
        let span = tree.name_span(code.name);
        if !self.waiting.iter().any(is_generator) {
            return self.iterator_of(span, item);
        }
        match self.waiting_with(span, Waiting::Generator, vec![item, Ty::None, Ty::None]) {
            Ty::Class(class) => Some(class),
            _ => None,
        }
    }

    pub(crate) fn is_iterator_object(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Class(class) if self.is_iterator(class))
    }

    /// Whether a class is what gives the items of a generator.
    pub(crate) fn is_iterator(&self, class: u16) -> bool {
        self.out.known.gives_items.contains_key(&class)
    }

    /// A call of this generator makes an object. Returns its class, unless the next look knows
    /// more, or something about the generator doesn't allow that.
    pub(crate) fn keep(&mut self, id: ExprId, function: u32, why: Why) -> Option<u16> {
        let returns = self.out.signatures[function as usize].returns?;
        let item = self.out.known.item(returns).filter(|&item| item != Ty::Unknown)?;
        if self.holds_generators(id) {
            return None;
        }
        if let Some((place, label)) = self.trouble_with(id, function) {
            let name = self.tree.name(self.tree.functions[function as usize].name);
            let what = match why {
                Why::Value => format!("keeping what `{name}` returns is"),
                Why::Itself => format!("a loop over `{name}` in its own code is"),
                Why::Replaced => format!("going over what `{name}` of one of several classes returns is"),
                Why::Large => format!("a program with the code of `{name}` in this many places is"),
            };
            let problem = Diagnostic::unsupported(&what, self.tree.span(id)).also(place, label);
            self.report(match why {
                Why::Value => problem.fix("with `list(...)` around it, it is a list", self.listed_items(id)),
                _ => problem.help("a function that returns a list can do it"),
            });
            return None;
        }
        if !self.tree.functions[function as usize].yields {
            // Its code runs right when it is called, and it returns the object itself.
            self.lessons.is_new |= self.lessons.gives_objects.insert(function);
            return None;
        }
        let class = self.kept_class(function, item)?;
        self.out.made.insert(class.into());
        if !self.out.kept_generators.contains(&(function, class)) {
            self.out.kept_generators.push((function, class));
        }
        self.out.kept.insert(id, class);
        Some(class)
    }

    /// Makes an object of a generator that a loop has to ask for one item after the other, because
    /// it goes over something else at the same time. Returns whether that is possible.
    pub(crate) fn is_asked_each_time(&mut self, id: ExprId) -> bool {
        let iteration = self.out.iterators.get(&id).copied();
        let function = match iteration.map(|iteration| iteration.start) {
            Some(Start::Method(class, name)) => self.out.known.generator_for(self.tree, class, name),
            Some(Start::By(function)) => Some(function),
            None => self.generator_calls.of(id),
        };
        let Some(function) = function.filter(|&function| self.trouble_with(id, function).is_none()) else {
            return false;
        };
        let by = self.keep(id, function, Why::Value);
        if let (Some(iteration), Some(_)) = (iteration, by) {
            self.out.iterators.insert(id, Iteration { by, ..iteration });
        }
        true
    }

    /// Whether the generators that a call gives to a function can be objects. The parameters hold
    /// them from the next look on.
    fn holds_generators(&mut self, id: ExprId) -> bool {
        let tree = self.tree;
        let (Expr::Call { args, .. } | Expr::Method { args, .. }) = tree[id] else { return false };
        if !self.in_place.iter().any(|call| call.0 == id) {
            return false;
        }
        let is_each = |arg: &&Arg| matches!(self.out.types[arg.value.index()], Ty::Each(_));
        let given: Vec<ExprId> = tree.args[args.range()].iter().filter(is_each).map(|arg| arg.value).collect();
        let mut objects = vec![];
        for &value in &given {
            let Some((function, name, _)) = self.taken_where(tree[id], value) else { return false };
            let place = tree.params(&tree.functions[function as usize]).iter().position(|param| param.name == name);
            let place = place.expect("it was just found there");
            let ty = self.out.types[value.index()];
            let Some(object) = self.object_if_kept(value, ty) else { return false };
            objects.push((function, place, object));
        }
        objects.into_iter().all(|(function, place, object)| {
            let wanted = self.out.signatures[function as usize].params.get(place).copied();
            let param = &tree.params(&tree.functions[function as usize])[place];
            wanted.is_some_and(|wanted| self.holds_object(param, wanted, object))
        })
    }

    /// Whether a function doesn't need to know what its arguments give before it asks for that.
    pub(crate) fn can_be_kept(&self, function: u32) -> bool {
        let code = &self.tree.functions[function as usize];
        // Python has the items of `permutations(items)` right away.
        let is_early = |view| view == View::Items && code.yields && Source::is_library(code.file as usize);
        let is_later = |view| view != View::Once && !is_early(view);
        self.iterator.is_some() && self.tree.params(code).iter().all(|param| self.view_of(param).is_none_or(is_later))
    }

    /// What about a generator needs the loop around it, and where that is.
    fn trouble_with(&self, id: ExprId, function: u32) -> Option<(Span, &'static str)> {
        let (tree, code) = (self.tree, &self.tree.functions[function as usize]);
        let returns = self.out.signatures[function as usize].returns;
        if !self.can_be_kept(function) {
            return Some((tree.name_span(code.name), "it goes over its arguments together with the loop"));
        }
        if let Some(call) = self.in_place.iter().find(|call| call.0 == id) {
            return Some((tree.span(call.0), "one of its arguments is a generator too"));
        }
        if returns.and_then(|ty| self.out.known.item(ty)) == Some(Ty::None) {
            return Some((tree.name_span(code.name), "it gives nothing but `None`"));
        }
        None
    }

    /// What a function returns that was found to give an object for its items.
    pub(crate) fn object_for(&mut self, function: u32, returns: Option<Ty>) -> Option<Ty> {
        let item = returns.filter(|ty| matches!(ty, Ty::Each(_))).and_then(|each| self.out.known.item(each));
        let Some(item) = item.filter(|_| self.lessons.gives_objects.contains(&function)) else { return returns };
        let class = self.kept_class(function, item);
        Some(class.map_or(Ty::Unknown, Ty::Class))
    }

    /// Whether two methods return the same, although one of them gives an object for the items.
    pub(crate) fn gives_the_same(&self, one: Ty, other: Ty) -> bool {
        let item = |ty: Ty| match ty {
            Ty::Each(_) => self.out.known.item(ty),
            Ty::Class(class) => self.out.known.gives_items.get(&class).copied(),
            _ => None,
        };
        item(one).is_some() && item(one) == item(other)
    }

    /// Finds the generators that go over themselves. Those calls make objects. Returns whether all
    /// of them do.
    pub(crate) fn keep_recursive(&mut self) -> bool {
        let returns = |function: u32| self.out.signatures.get(function as usize).and_then(|s| s.returns);
        let is_generator = |function: u32| Types::is_each(returns(function));
        let mut wanted: Vec<(ExprId, u32)> = vec![];
        for function in (0..self.tree.functions.len() as u32).filter(|&f| is_generator(f)) {
            let (mut seen, mut open) = (Set::default(), vec![function]);
            while let Some(next) = open.pop() {
                for &callee in self.out.calls.calls(next).iter().filter(|&&callee| is_generator(callee)) {
                    if !seen.has(callee) {
                        seen.insert(callee);
                        open.push(callee);
                    }
                }
            }
            if !seen.has(function) {
                continue;
            }
            // It doesn't matter if one of these isn't a part of the circle.
            let (first, end) = self.tree.functions[function as usize].exprs;
            let inside = self.generator_calls.within(first as usize..end as usize);
            wanted.extend(inside.filter(|call| seen.has(call.1)));
        }
        wanted.sort_unstable();
        wanted.dedup();
        let mut is_done = true;
        for (id, function) in wanted {
            let Some(class) = self.keep(id, function, Why::Itself) else {
                is_done = false;
                continue;
            };
            // `for x in self.left`, where that is such an object.
            if let Some(iteration) = self.out.iterators.get_mut(&id).filter(|iteration| iteration.by.is_none()) {
                iteration.by = Some(class);
            }
        }
        is_done
    }

    /// Whoever goes on with an object can run any function that makes such objects.
    pub(crate) fn link_kept(&mut self) {
        if self.out.kept_generators.is_empty() {
            return;
        }
        let known = &self.out.known;
        let mut more = vec![vec![]; self.tree.functions.len()];
        for (number, code) in self.tree.functions.iter().enumerate().filter(|(_, code)| code.remarks.is_native) {
            if let (
                "IteratorNext" | "GeneratorNext" | "IteratorStops" | "CoroutineNext" | "CoroutineStops" | "AsyncStops",
                Some(&Ty::Class(of)),
            ) = (self.tree.name(code.name), self.out.signatures[number].params.first())
            {
                let all = self.out.kept_generators.iter().filter(|kept| known.is_below(kept.1, of));
                more[number] = all.map(|kept| kept.0).collect();
            }
        }
        for (number, code) in self.tree.functions.iter().enumerate().filter(|(_, code)| code.yields) {
            let all = (code.body.0.0..code.body.1.0).filter_map(|at| self.tree.yields_from(StmtId(at)));
            for class in all.filter_map(|items| self.class_gone_through(items)) {
                let names = [Sym::BEGIN, Sym::GO_ON, Sym::HAND_ON];
                more[number].extend(names.iter().flat_map(|&name| known.implementations(self.tree, class, name)));
            }
        }
        self.out.calls.extend(&more);
    }

    /// The class of the object that `yield from` goes on with, if it is code that stopped.
    fn class_gone_through(&self, items: ExprId) -> Option<u16> {
        let by = self.out.iterators.get(&items).map(|iteration| iteration.by);
        let class = match (by, self.out.kept.get(&items), self.out.types[items.index()]) {
            (Some(by), ..) => by?,
            (_, Some(&class), _) | (.., Ty::Class(class)) => class,
            _ => return None,
        };
        self.out.known.is_waiting(class).then_some(class)
    }

    /// The calls of generators that a loop over this puts in place, with those inside of it.
    pub(crate) fn generators_in(&self, items: ExprId) -> Vec<(ExprId, u32)> {
        let inside = self.generator_calls.within(self.tree.parts_of(items));
        inside.filter(|(id, _)| !self.out.kept.contains_key(id)).collect()
    }

    /// The type of something with items, once it is a value that anything can hold.
    pub(crate) fn kept_value(&mut self, id: ExprId, each: Ty) -> Option<Ty> {
        if let Some(ty) = self.kept_builtin(id, each) {
            return Some(ty);
        }
        if self.clues.is_some() && self.is_view(id) {
            return None;
        }
        let is_manager = |function: u32| self.tree.functions[function as usize].remarks.is_manager;
        let function = self.generator_called(id).filter(|&f| !is_manager(f));
        if self.clues.is_some() && function.is_none_or(|function| !self.can_be_kept(function)) {
            return self.kept_items(id, each);
        }
        let function = function.filter(|&function| self.can_be_kept(function))?;
        if self.clues.is_some() {
            let item = self.out.known.item(each).filter(|&item| item != Ty::Unknown);
            let class = item.and_then(|item| self.kept_class(function, item));
            return Some(class.map_or(Ty::Unknown, Ty::Class));
        }
        // If there is no class yet, the next look has one. Otherwise, it was reported.
        Some(self.keep(id, function, Why::Value).map_or(Ty::Unknown, Ty::Class))
    }

    /// Whether this is `keys()`, `values()` or `items()` of something.
    fn is_view(&self, id: ExprId) -> bool {
        let Expr::Method { name, .. } = self.tree[id] else { return false };
        matches!(self.tree.symbols.name(name), "keys" | "values" | "items")
    }

    /// The type of the dictionary whose keys, values or entries this is, or of an object around one.
    /// Those have an end from which `reversed` can start.
    pub(crate) fn dictionary_viewed(&self, id: ExprId) -> Option<Ty> {
        let Expr::Method { name, args } = self.tree[id] else { return None };
        let ty = self.out.types[self.tree.args[args.start as usize].value.index()];
        let has_views = |&ty: &Ty| matches!(ty, Ty::Dict(_)) || self.twin(ty, name).is_some();
        (self.is_view(id) && self.out.known.alternatives(ty).iter().all(has_views)).then_some(ty)
    }

    /// Whether this is what `keys()`, `values()` or `items()` of an object around a dictionary gives.
    /// That is an object as well, which says itself how long it is and what is in it.
    pub(crate) fn is_view_of_object(&self, id: ExprId) -> bool {
        self.clues.is_none() && matches!(self.dictionary_viewed(id), Some(Ty::Class(_)))
    }

    /// The type of the object that this would be, without making it one.
    pub(crate) fn object_if_kept(&mut self, id: ExprId, ty: Ty) -> Option<Ty> {
        let Ty::Each(_) = ty else { return Some(ty) };
        if self.is_range(id) {
            return self.out.known.range.map(Ty::Class);
        }
        let item = self.out.known.item(ty)?;
        let class = match (self.tree[id], self.generator_called(id)) {
            (_, Some(function)) => self.kept_class(function, item).filter(|_| self.can_be_kept(function)),
            (Expr::Call { callee, .. }, _) if [Builtin::Iter, Builtin::Reversed].map(Sym::of).contains(&callee) => {
                self.iterator_of(self.tree.span(id), item)
            }
            (Expr::Method { name, args }, _) => {
                let dict = self.out.types[self.tree.args[args.start as usize].value.index()];
                let ((key, value), class) = (self.out.known.entry(dict)?, self.view_class(name)?);
                let class = self.tree.classes[class].generic?;
                return match self.class_with(self.tree.span(id), class, vec![key, value]) {
                    Ty::Unknown => None,
                    class => Some(class),
                };
            }
            _ => None,
        };
        class.map(Ty::Class)
    }

    /// The class of what `keys`, `values` or `items` of a dictionary returns.
    fn view_class(&self, name: Sym) -> Option<usize> {
        let class = match self.tree.symbols.name(name) {
            "keys" => "dict_keys",
            "values" => "dict_values",
            "items" => "dict_items",
            _ => return None,
        };
        let is_it = |name: Name| self.source.file_of(name.at) == Source::FUNCTIONS && self.tree.name(name) == class;
        self.tree.classes.iter().position(|class| is_it(class.name))
    }

    /// The same for what `iter`, `reversed` and `range` return. The library has generators and a
    /// class for them.
    fn kept_builtin(&mut self, id: ExprId, each: Ty) -> Option<Ty> {
        let (callee, args) = match self.tree[id] {
            Expr::Call { callee, args } => (callee, args),
            Expr::Method { name, args } => return self.kept_view(id, name, self.tree.args[args.start as usize].value),
            _ => return None,
        };
        let Use::Builtin(builtin @ (Builtin::Iter | Builtin::Reversed | Builtin::Range)) = self.out.scope.get(callee)
        else {
            return None;
        };
        if builtin == Builtin::Range {
            let class = self.out.known.range?;
            if self.clues.is_none() {
                self.becomes_call_to(id, self.tree.classes[class as usize].name.sym, None);
            }
            return Some(Ty::Class(class));
        }
        let of = self.tree.args[args.start as usize].value;
        let mut object = self.out.types[of.index()];
        if self.is_range(of) && matches!(object, Ty::Each(_)) {
            object = self.kept_builtin(of, object)?;
        } else if matches!(object, Ty::Each(_)) && self.clues.is_none() {
            if builtin == Builtin::Iter {
                // The same, but it is written so that the argument stays what it is.
                self.becomes_at_last(id, Sym::of(Builtin::Begin), false);
                return self.kept_items(id, each);
            }
            object = self.value(of);
            if object == Ty::Unknown {
                return Some(object);
            }
        }
        if self.out.known.is_union(object) {
            // Only a loop can go over all of them.
            return if self.clues.is_some() { self.kept_items(id, each) } else { None };
        }
        if let Ty::Class(_) = object {
            // That is what it asks the object for.
            let method = if builtin == Builtin::Iter { Sym::ITER } else { Sym::REVERSED };
            let returns = self.out.signatures[self.out.known.special(object, method)?.1 as usize].returns?;
            if self.clues.is_some() && !Types::is_each(Some(returns)) {
                return Some(returns);
            }
            if self.clues.is_none() {
                let twin = self.kept_twin(id, of, method);
                return twin.or_else(|| self.own_method_at_last(id, method, object));
            }
        } else {
            let kind = self.out.known.kind(object);
            let is_text = object == Ty::Str;
            let has_places =
                is_text || matches!(object, Ty::Tuple(_)) || matches!(kind, Some(Kind::List | Kind::Tuple));
            let can_be = match kind {
                Some(Kind::Dict) => true,
                Some(Kind::Set) => builtin == Builtin::Iter,
                _ => has_places,
            };
            if !can_be {
                return None;
            }
        }
        if self.clues.is_some() {
            return self.kept_items(id, each);
        }
        let name = if builtin == Builtin::Iter { "iter" } else { "reversed" };
        if let Ty::Tuple(_) = object {
            return self.kept_parts(id, name, of, each);
        }
        self.becomes_library_call_at_last(id, name, Source::FUNCTIONS, &[of])?;
        self.kept_items(id, each)
    }

    /// A method of the object does what a call does, once everything else is known. Until then, it
    /// can turn out to be an object of another type. Returns what that gives.
    fn own_method_at_last(&mut self, id: ExprId, name: Sym, object: Ty) -> Option<Ty> {
        let function = self.out.known.special(object, name)?.1;
        self.becomes_at_last(id, name, true);
        match self.out.signatures[function as usize].returns {
            Some(each @ Ty::Each(_)) => self.kept_items(id, each),
            returns => Some(returns.unwrap_or(Ty::Unknown)),
        }
    }

    /// The same for a tuple whose parts can have different types.
    fn kept_parts(&mut self, id: ExprId, name: &str, tuple: ExprId, each: Ty) -> Option<Ty> {
        let tree = self.tree;
        let first = self.library_function(name, Source::FUNCTIONS)?;
        let takes_tuple = |&function: &u32| {
            let param = tree.params(&tree.functions[function as usize]).first().and_then(|param| param.ty);
            param.is_some_and(|ty| self.source.snippet(tree.span(ty)).starts_with("tuple["))
        };
        let function = self.versions_after(first).find(takes_tuple)?;
        let item = self.out.known.item(each).filter(|&item| item != Ty::Unknown)?;
        let generic = tree.functions[function as usize].generic?;
        if let Some(Item::Function(function)) = self.instance(tree.span(id), generic, vec![item]) {
            self.becomes_exact_call(id, function, &[tuple]);
        }
        Some(Ty::Unknown)
    }

    /// The same for the keys, the values or both of a dictionary.
    fn kept_view(&mut self, id: ExprId, name: Sym, dict: ExprId) -> Option<Ty> {
        if let Ty::Class(_) | Ty::Super(_) = self.out.types[dict.index()] {
            return self.kept_twin(id, dict, name).filter(|_| self.clues.is_none());
        }
        if !matches!(self.out.types[dict.index()], Ty::Dict(_)) || self.clues.is_some() {
            return None;
        }
        let class = self.view_class(name)?;
        self.becomes_call_to(id, self.tree.classes[class].name.sym, Some(&[dict]));
        Some(Ty::Unknown)
    }

    /// What a method of the library does instead if something keeps what it returns. In a loop,
    /// `keys` can be a generator, and nobody sees when it starts. Something that is kept is a view,
    /// or it looks right away at what it goes over.
    fn kept_twin(&mut self, id: ExprId, object: ExprId, method: Sym) -> Option<Ty> {
        let found = self.out.types[object.index()];
        let twin = self.twin(found, method)?;
        if self.clues.is_none() && !self.replacing(object, method).is_empty() {
            return self.split_kept(id, object, method);
        }
        if twin.name != Sym::KEPT {
            return self.own_method_at_last(id, twin.name, twin.of);
        }
        let ty = twin.of;
        let (_, kept) = self.out.known.special(ty, Sym::KEPT)?;
        let (key, value) = self.out.known.entry(self.out.signatures[kept as usize].returns?)?;
        let gives_keys = matches!(twin.function, "_iter_of" | "_reversed_of");
        let types = if gives_keys { vec![ty, key] } else { vec![ty, key, value] };
        if let Some(function) = self.library_for(id, twin.function, types)? {
            self.becomes_exact_call(id, function, &[object]);
        }
        Some(Ty::Unknown)
    }

    /// What there is for that in the class of the object.
    pub(crate) fn twin(&self, found: Ty, method: Sym) -> Option<Twin> {
        let (name, function) = match self.tree.symbols.name(method) {
            "__iter__" => (Sym::KEPT_ITER, "_iter_of"),
            "__reversed__" => (Sym::KEPT_REVERSED, "_reversed_of"),
            "keys" => (Sym::KEPT_KEYS, "_keys_of"),
            "values" => (Sym::KEPT_VALUES, "_values_of"),
            "items" => (Sym::KEPT_ITEMS, "_items_of"),
            _ => return None,
        };
        let of = match found {
            Ty::Super(class) => Ty::Class(self.out.known.classes[class as usize].base?),
            _ => found,
        };
        let owner = |name: Sym| {
            let (_, function) = self.out.known.special(of, name)?;
            self.tree.functions[function as usize].class
        };
        let known = owner(method)?;
        if owner(name) == Some(known) {
            return Some(Twin { name, function, of });
        }
        (owner(Sym::KEPT) == Some(known) && of == found).then_some(Twin { name: Sym::KEPT, function, of })
    }

    /// What a variable or an attribute without a type holds that is set to this.
    pub(crate) fn as_held(&mut self, value: Option<ExprId>, ty: Ty) -> Ty {
        let each = value.filter(|_| matches!(ty, Ty::Each(_)));
        let kept = each.and_then(|value| self.kept_value(value, ty));
        kept.unwrap_or_else(|| self.as_list(ty))
    }

    /// `next(items)` says about a parameter that it is one of these objects.
    #[cold]
    pub(crate) fn needs_iterator(&mut self, items: ExprId) {
        let ty = self.out.known.sure(self.out.types[items.index()]);
        if let (Some(item), Some((slot, _))) = (self.out.known.item(ty), self.slot_of(items))
            && item != Ty::Unknown
            && let Some(class) = self.iterator_of(self.tree.span(items), item)
        {
            self.note(slot, Ty::Class(class), self.tree.span(items));
        }
    }

    /// What an object for these items is, or nothing before the next look.
    fn kept_items(&mut self, id: ExprId, each: Ty) -> Option<Ty> {
        if self.iterator.is_none() {
            self.source.keep(Kept { at: 0, what: Part::Class });
            return None;
        }
        let item = self.out.known.item(each).filter(|&item| item != Ty::Unknown);
        let class = item.and_then(|item| self.iterator_of(self.tree.span(id), item));
        Some(class.map_or(Ty::Unknown, Ty::Class))
    }

    /// What Python does with the first thing that a generator expression goes over: it calls `iter`
    /// right away. That only matters if an own method runs, or if a dictionary or a set changes
    /// before somebody wants the first item.
    pub(crate) fn begin(&mut self, id: ExprId, value: ExprId) -> Ty {
        let ty = self.value(value);
        if self.clues.is_some() {
            return ty;
        }
        if let Some(begun) = self.begin_by_type(id, value, ty) {
            return begun;
        }
        let begun = match ty {
            Ty::Class(class) if !self.is_iterator(class) => self.kept_twin(id, value, Sym::ITER).or_else(|| {
                let waits = |&function: &u32| self.tree.functions[function as usize].yields;
                let all = self.out.known.implementations(self.tree, class, Sym::ITER);
                if all.iter().all(waits) { None } else { self.own_method_at_last(id, Sym::ITER, ty) }
            }),
            _ if matches!(self.out.known.kind(ty), Some(Kind::Set | Kind::Dict)) => {
                let item = self.out.known.item(ty).unwrap_or(Ty::Unknown);
                let is_there = self.becomes_library_call_at_last(id, "iter", Source::FUNCTIONS, &[value]);
                is_there.and_then(|()| self.iterator_of(self.tree.span(id), item)).map(Ty::Class)
            }
            _ => None,
        };
        begun.unwrap_or(ty)
    }

    /// The same for something that can have several types.
    fn begin_by_type(&mut self, id: ExprId, value: ExprId, ty: Ty) -> Option<Ty> {
        let known = &self.out.known;
        let is_plain = |ty: &Ty| match *ty {
            Ty::Class(class) => self.is_iterator(class) || known.range == Some(class),
            ty => !matches!(ty, Ty::Set(_) | Ty::Dict(_)),
        };
        if !matches!(ty, Ty::Union(_) | Ty::Class(_)) || known.is_any(ty) || known.alternatives(ty).iter().all(is_plain)
        {
            return None;
        }
        let act = Act::Call(Builtin::Begin);
        let can = |checker: &Self, ty: Ty| checker.item_by_type(ty).is_some();
        let (function, returns) = self.function_to_split(id, act, value, &[value], can)?;
        if let Some(function) = function.filter(|_| returns != Ty::Unknown) {
            self.becomes_exact_call(id, function, &[value]);
        }
        Some(returns)
    }

    /// `zip(*rows)`, where the rows have to be asked for each item.
    pub(crate) fn zip_of_iterators(&mut self, id: ExprId, function: u32, args: &[Arg]) -> Option<Ty> {
        let code = &self.tree.functions[function as usize];
        if code.file as usize != Source::FUNCTIONS || self.tree.name(code.name) != "zip" {
            return None;
        }
        let first = self.library_function("zip", Source::FUNCTIONS)?;
        if self.tree.functions[first as usize].name.sym != code.name.sym {
            return None;
        }
        let rows = args.first()?.value;
        let row = match self.out.types[rows.index()] {
            Ty::Unknown | Ty::Str => return None,
            ty if !self.can_be_gone_over(ty) => return None,
            _ => self.items(rows),
        };
        let is_plain = matches!(row, Ty::Unknown | Ty::List(_) | Ty::Tuple(_) | Ty::Str | Ty::Empty(_));
        let item = self.item_by_type(row).filter(|_| !is_plain)?;
        if item == Ty::Unknown {
            return Some(item);
        }
        if let Some(function) = self.library_for(id, "_zip_of", vec![row, item])? {
            self.becomes_exact_call(id, function, &[rows]);
        }
        let row = self.out.known.row_of(item);
        Some(self.out.known.each_of(row))
    }

    /// Whether a parameter takes an object that gives items one by one, whoever makes it.
    pub(crate) fn wants_iterator(&self, ty: ExprId) -> bool {
        let name = match self.tree[ty] {
            Expr::Item { object, .. } => self.tree[object],
            // Once it is known what the type parameters stand for.
            name => name,
        };
        let Expr::Name(name) = name else { return false };
        let Use::Class(class) = self.out.scope.get(name) else { return false };
        self.iterator.is_some() && self.tree.classes[class as usize].generic == self.iterator || self.is_iterator(class)
    }

    /// Whether a value can give its items to somebody who wants such an object.
    pub(crate) fn can_be_gone_over(&self, ty: Ty) -> bool {
        let known = &self.out.known;
        match ty {
            Ty::Str | Ty::Tuple(_) => true,
            Ty::Class(_) => [Sym::ITER, Sym::GET_ITEM].iter().any(|&name| known.special(ty, name).is_some()),
            Ty::Union(_) => known.choices(ty).iter().all(|&ty| self.can_be_gone_over(ty)),
            _ => known.item(ty).is_some(),
        }
    }

    /// Makes such objects of the arguments of a function in the library that wants them.
    #[cold]
    pub(crate) fn begin_arguments(&mut self, function: u32, args: &[Arg]) {
        if !Source::is_library(self.tree.functions[function as usize].file as usize) {
            return;
        }
        for &Arg { value, .. } in args {
            let param = self.parameter_for(function, 0, args, value);
            if !param.and_then(|param| param.ty).is_some_and(|ty| self.wants_iterator(ty)) {
                continue;
            }
            let ty = self.out.types[value.index()];
            if ty == Ty::Unknown || self.is_iterator_object(ty) || matches!(self.tree[value], Expr::Spread(_)) {
                continue;
            }
            if let Ty::Each(_) = ty
                && !self.is_range(value)
                && let Some(kept) = self.kept_value(value, ty)
            {
                self.out.types[value.index()] = kept;
                continue;
            }
            let item = self.items(value);
            let class = Some(item).filter(|&item| item != Ty::Unknown);
            let class = class.and_then(|item| self.iterator_of(self.tree.span(value), item));
            self.out.types[value.index()] = class.map_or(Ty::Unknown, Ty::Class);
            if self.clues.is_none() {
                let before = self.keeps.len();
                if let Ty::Each(_) = ty {
                    self.keep_later(value);
                }
                let span = self.tree.span(value);
                if self.keeps.len() == before {
                    self.keeps.push(Kept { at: span.lo, what: Part::Items { hi: span.hi } });
                }
                // Reading the program again helps, unless that has been done.
                let what = format!("passing {} here is", self.a(ty));
                self.report(Diagnostic::unsupported(&what, span));
            }
        }
    }

    /// Notes that something has to be an object that gives its items one by one. The parser makes a
    /// function for it when it reads the program again.
    pub(crate) fn keep_later(&mut self, id: ExprId) {
        let tree = self.tree;
        let span = tree.span(id);
        match tree[id] {
            Expr::Comprehension { gives: Gives::Each(Way::Generator), each, .. } => {
                let Expr::Each { items, .. } = tree[each] else { unreachable!("this is always its first part") };
                self.takes_early(items);
                self.keeps.push(Kept { at: tree.span(each).lo, what: Part::Generator });
            }
            _ if let Some(&(call, _)) = self.in_place.iter().find(|call| call.0 == id) => {
                let (Expr::Call { args, .. } | Expr::Method { args, .. }) = tree[call] else { return };
                for arg in &tree.args[args.range()] {
                    if let Ty::Each(_) = self.out.types[arg.value.index()] {
                        self.keep_later(arg.value);
                    }
                }
            }
            _ if self.note_early(id) => {
                self.keeps.push(Kept { at: span.lo, what: Part::Object { hi: span.hi } });
            }
            // A generator of the library, in a program that has none itself.
            _ if self.iterator.is_none() => self.keeps.push(Kept { at: 0, what: Part::Class }),
            _ => {}
        }
    }

    /// The same for an argument of something that is kept, if it isn't a value of its own.
    fn takes_early(&mut self, id: ExprId) {
        if let Ty::Each(_) = self.out.types[id.index()] {
            self.note_early(id);
        }
    }

    /// Notes what Python does with the arguments of a call when it only makes an object that will
    /// go over them. Returns whether this is such a call.
    fn note_early(&mut self, id: ExprId) -> bool {
        let tree = self.tree;
        let early = match tree[id] {
            Expr::Comprehension { gives: Gives::Each(way @ (Way::Calls | Way::Lambda)), each, test, item } => {
                let Expr::Each { items, .. } = tree[each] else { unreachable!("this is always its first part") };
                // The parser puts several together.
                let is_several = self.source.snippet(tree.span(items)).starts_with(',');
                match tree[items] {
                    Expr::Call { args, .. } if is_several => {
                        tree.args[args.range()].iter().for_each(|arg| self.takes_early(arg.value));
                    }
                    _ => self.takes_early(items),
                }
                let is_fixed = |id: ExprId| matches!(tree[id], Expr::Name(name) if !self.is_variable(name));
                let function = match tree[test.unwrap_or(item)] {
                    Expr::Method { args, .. } if is_fixed(tree.args[args.start as usize].value) => false,
                    Expr::Call { callee, .. } if way == Way::Calls => self.is_variable(callee),
                    Expr::Method { .. } | Expr::Apply(_) => way == Way::Calls,
                    _ => false,
                };
                vec![if function { Early::Value } else { Early::Nothing }, Early::Iter]
            }
            Expr::Call { callee, args } => {
                let args = &tree.args[args.range()];
                let builtin = match self.out.scope.get(callee) {
                    Use::Builtin(builtin) => Some(builtin),
                    Use::Function(function)
                        if self.source.is_built_in(tree.name_span(tree.functions[function as usize].name)) =>
                    {
                        None
                    }
                    _ => return false,
                };
                let function = self.generator_calls.of(id);
                // These ask for the first item of each only when they get there.
                let is_late = function
                    .is_some_and(|f| matches!(tree.name(tree.functions[f as usize].name), "chain" | "_from_iterable"));
                let mut early = vec![];
                for (index, arg) in args.iter().enumerate() {
                    let begun = match builtin {
                        Some(Builtin::Zip) if arg.name.is_none() => Early::Iter,
                        Some(Builtin::Enumerate | Builtin::Iter) if index == 0 => Early::Iter,
                        Some(_) => Early::Value,
                        None => {
                            let param = function.and_then(|function| self.parameter_for(function, 0, args, arg.value));
                            match param.and_then(|param| self.view_of(param)) {
                                Some(View::Once) if !is_late => Early::Iter,
                                // `product` starts with a list of everything.
                                Some(View::Items) => Early::All,
                                _ => Early::Value,
                            }
                        }
                    };
                    self.takes_early(arg.value);
                    early.push(match tree[arg.value] {
                        Expr::Name(sym) if !self.is_variable(sym) => Early::Nothing,
                        Expr::Closure { function, .. } if !tree.functions[function as usize].remarks.is_hidden => {
                            Early::Nothing
                        }
                        Expr::Int(_) | Expr::Str(_) | Expr::Bool(_) | Expr::NoneValue => Early::Nothing,
                        _ => begun,
                    });
                }
                early
            }
            _ => return false,
        };
        self.keeps.push(Kept { at: tree.span(id).lo, what: Part::Call(early) });
        true
    }

    /// Whether a name can mean something else later.
    fn is_variable(&self, sym: Sym) -> bool {
        matches!(self.locals.resolve(&self.out.scope, sym), Use::Local(_) | Use::Global(_))
    }

    /// The generator that an expression calls.
    fn generator_called(&self, id: ExprId) -> Option<u32> {
        let is_call = matches!(
            self.tree[id],
            Expr::Call { .. } | Expr::Method { .. } | Expr::Apply(_) | Expr::Item { .. } | Expr::Attribute { .. }
        );
        self.generator_calls.of(id).filter(|_| is_call)
    }
}

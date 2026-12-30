//! Generators and iterators: their code becomes part of the loop that goes over them.
//!
//! A function with `yield` has no code of its own. Where a loop goes over it, its statements
//! are put there, and each `yield` is what the loop does with a value. So nothing has to be
//! stopped and continued while the program runs, and nothing has to be kept anywhere.
//!
//! While that code is added, two functions take turns: the generator, and the one with the
//! loop. Each has its own names, its own place in tracebacks and its own `try`s.

use crate::Program;
use crate::build::{Builder, Join, Mutations, Scope, UNSET};
use crate::calls::Callee;
use crate::errors::Asleep;
use crate::lists::Source;
use typhon_check::{Iteration, Start, Ty, Types, Use};
use typhon_ir::*;
use typhon_syntax::{Arg, EACH_ITEM, Expr, ExprId, Gives, MethodKind, Name, Sym, Way};

/// What happens to each item of a loop. It reads and sets variables like any other code.
pub type Each<'t, 'c, 'a> = &'t mut (dyn FnMut(&mut Builder<'_, 'c, 'a>, Val) + 't);

/// A loop over a generator whose code is being added.
pub struct Turn<'t, 'c, 'a> {
    pub body: Each<'t, 'c, 'a>,
    pub consumer: Consumer,
    /// If this is the block of a `with`: the variable that says how far that is.
    pub state: Option<u32>,
}

/// The function around such a loop, while it waits for the next `yield`.
#[derive(Default)]
pub struct Consumer {
    pub scope: Scope,
    pub place: Place,
    /// How many `try`s there are around the loop.
    pub tries: usize,
    /// The variables that a round can set, and what it can change in objects.
    pub slots: Vec<u32>,
    pub changes: Mutations,
}

impl Program<'_, '_> {
    /// Whether a function gives its values to a loop. Such a function has no code of its own.
    pub fn is_generator(&self, function: u32) -> bool {
        self.makes_object(function)
            || self.checked.signatures.get(function as usize).is_some_and(|signature| Types::is_each(signature.returns))
    }

    /// The functions that can run and have code of their own.
    pub fn compiled(&self) -> Vec<u32> {
        self.reachable.iter().copied().filter(|&function| self.has_code(function)).collect()
    }

    fn has_code(&self, function: u32) -> bool {
        let is_native = self.tree.functions.get(function as usize).is_some_and(|f| f.remarks.is_native);
        !is_native && !self.is_generator(function)
    }
}

impl<'c, 'a> Builder<'_, 'c, 'a> {
    /// Runs `body` with each item. `slots` are the variables that it can set, and `changes` is
    /// what it can change in objects.
    pub fn push(&mut self, source: &Source, slots: &[u32], changes: &Mutations, body: Each<'_, 'c, 'a>) {
        match *source {
            Source::Each(id) if self.sets_in(id).iter().any(|slot| !slots.contains(slot)) => {
                let slots: Vec<u32> = slots.iter().copied().chain(self.sets_in(id)).collect();
                let slots = self.distinct(slots.into_iter());
                self.push(source, &slots, changes, body);
            }
            Source::Each(id) => {
                self.give_sets_a_value(id);
                self.with_function(id, |b| {
                    let mut all = b.changes_of(b.first_each(id), id);
                    all.add(changes);
                    let first = b.first_source(id, Some(&all));
                    b.push_framed(id, &first, slots, changes, body);
                });
            }
            Source::Bound { id, function, ref first, turns } => {
                let before = self.wholes.len();
                self.wholes.extend(function.map(|(id, value)| (id, Some(value))));
                self.go_back_for(id, first, turns, slots, changes, body);
                self.wholes.truncate(before);
            }
            Source::Yields { function, ref args, ref sources } => {
                self.run_generator(function, args, sources, slots, changes, None, body);
            }
            Source::Object(object, iteration) => {
                let source = self.items_of(object, iteration);
                self.push(&source, slots, changes, body);
            }
            Source::Next { object, class, .. } if self.program.is_kept(class) => {
                let owned = self.owned(source).into_iter().collect();
                self.owning(owned, slots, |b| b.until_finished(object, class, slots, changes, body));
            }
            Source::Next { object, class, .. } => self.until_stopped(object, class, slots, changes, body),
            Source::Async { object, class, ref made_by } => {
                let owned = self.owned(source).into_iter().collect();
                self.owning(owned, slots, |b| b.until_over(object, class, made_by, slots, body));
            }
            Source::Counted(ty, first, ref items) if !self.has_places(source) => {
                let zero = self.int(0);
                self.with_slots(&[zero], |b, round| {
                    let slots: Vec<u32> = slots.iter().chain(round).copied().collect();
                    b.push(items, &slots, changes, &mut |b, item| {
                        let (before, one) = (b.vars[round[0] as usize], b.int(1));
                        let number = b.emit(Op::Binary(Binary::CheckedAdd, before, first), Type::Int);
                        let next = b.emit(Op::Binary(Binary::Add, before, one), Type::Int);
                        b.set(round[0], next);
                        let pair = b.tuple(ty, &[number, item]);
                        body(b, pair);
                    });
                });
            }
            Source::Zip(ty, ref parts) if !self.has_places(source) => self.push_zip(ty, parts, slots, changes, body),
            _ => {
                let (carried, fresh): (Vec<u32>, Vec<u32>) =
                    slots.iter().partition(|&&slot| self.vars[slot as usize] != UNSET);
                let start = self.values(&carried);
                let end = self.go_over(source, &start, changes, &mut |b, item, _, state| {
                    b.set_all(&carried, state);
                    body(b, item);
                    b.go_on_anyway();
                    b.values(&carried)
                });
                self.set_all(&carried, &end);
                // What was first set inside may not be there, if there were no items.
                fresh.into_iter().for_each(|slot| self.set(slot, UNSET));
            }
        }
    }

    /// Makes the function that `map`, `filter` or a `key` calls before the loop over the items,
    /// or the object that it is a method of. Neither changes while the loop runs.
    pub fn with_function<T>(&mut self, id: ExprId, code: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.wholes.len();
        if let Some(function) = self.function_of(id) {
            let value = self.value(function);
            self.wholes.push((function, Some(value)));
        }
        let result = code(self);
        self.wholes.truncate(before);
        result
    }

    /// The function of `map` and the like, or the object that it is a method of, if that is a value.
    pub fn function_of(&self, id: ExprId) -> Option<ExprId> {
        let tree = self.program.tree;
        let Expr::Comprehension { gives: Gives::Each(Way::Calls) | Gives::Parts(Way::Calls, _), test, item, .. } =
            tree[id]
        else {
            return None;
        };
        let (Expr::Apply(args) | Expr::Method { args, .. }) = tree[test.unwrap_or(item)] else { return None };
        let first = tree.args[args.start as usize].value;
        // `str.lower` is a method of the items, and a module isn't an object.
        let is_item = matches!(tree[first], Expr::Name(sym) if tree.symbols.name(sym) == EACH_ITEM);
        (!is_item && self.has_value(first)).then_some(first)
    }

    fn has_value(&self, id: ExprId) -> bool {
        !matches!(self.program.checked.ty(id), Ty::Type(_) | Ty::BuiltIn(_) | Ty::Super(_))
    }

    fn push_framed(&mut self, id: ExprId, first: &Source, slots: &[u32], changes: &Mutations, body: Each<'_, 'c, 'a>) {
        let (Some(Way::Generator), _) = self.way_of(id) else {
            return self.push_items(id, first, slots, changes, body);
        };
        // It is a function of its own, but what happens to its items isn't part of that.
        let place = self.place;
        self.framed(GENERATOR, |b| {
            b.push_items(id, first, slots, changes, &mut |b, item| {
                let inside = std::mem::replace(&mut b.place, place);
                body(b, item);
                b.place = inside;
            });
        });
    }

    /// The items of a comprehension that is an argument of the function whose code this is, or
    /// of one around it. Its names mean what they mean where it is written, but whoever asks for
    /// its items is still there: a `try` around that loop gets the exceptions.
    fn go_back_for(
        &mut self,
        id: ExprId,
        first: &Source,
        turns: usize,
        slots: &[u32],
        changes: &Mutations,
        body: Each<'_, 'c, 'a>,
    ) {
        if self.turns.len() == turns {
            // The generator that goes over this one is written there too, and has gone back already.
            return self.push_framed(id, first, slots, changes, body);
        }
        let mut waiting: Vec<Turn> = self.turns.drain(turns..).collect();
        let outermost = &mut waiting.first_mut().expect("the argument belongs to a function").consumer;
        let mut own = std::mem::replace(&mut self.scope, std::mem::take(&mut outermost.scope));
        let own_place = self.place;
        self.re_enter();
        self.push_framed(id, first, slots, changes, &mut |b, item| {
            waiting[0].consumer.scope = std::mem::replace(&mut b.scope, std::mem::take(&mut own));
            let place = std::mem::replace(&mut b.place, own_place);
            b.re_enter();
            b.take_turns(&mut waiting, |b| body(b, item));
            b.place = place;
            own = std::mem::replace(&mut b.scope, std::mem::take(&mut waiting[0].consumer.scope));
            b.re_enter();
        });
        waiting[0].consumer.scope = std::mem::replace(&mut self.scope, own);
        self.place = own_place;
        self.turns.append(&mut waiting);
        self.re_enter();
    }

    /// Adds code that is a function without a `def` in Python, which tracebacks show.
    pub fn framed<T>(&mut self, function: u32, code: impl FnOnce(&mut Self) -> T) -> T {
        self.check_call_of(function);
        self.f.frames.push(Frame { function, called: Some(self.place), untold: None });
        let outer = std::mem::replace(&mut self.place.frame, self.f.frames.len() as u32 - 1);
        let result = code(self);
        self.place.frame = outer;
        result
    }

    /// The first `for` of a comprehension.
    fn first_each(&self, id: ExprId) -> ExprId {
        let Expr::Comprehension { each, .. } = self.program.tree[id] else {
            unreachable!("nothing else is a generator")
        };
        each
    }

    /// What the first `for` of a comprehension goes over. If it does that right away, `changes` is
    /// what happens meanwhile.
    pub fn first_source(&mut self, id: ExprId, changes: Option<&Mutations>) -> Source {
        let Expr::Each { items, .. } = self.program.tree[self.first_each(id)] else {
            unreachable!("this is always its first part")
        };
        self.source_for(items, changes)
    }

    /// How a comprehension gives its items away, and to how many variables. 0 is any number.
    pub fn way_of(&self, id: ExprId) -> (Option<Way>, u8) {
        match self.program.tree[id] {
            Expr::Comprehension { gives: Gives::Each(way), .. } => (Some(way), 0),
            Expr::Comprehension { gives: Gives::Parts(way, count), .. } => (Some(way), count),
            _ => (None, 0),
        }
    }

    /// The items of a comprehension, one by one.
    fn push_items(&mut self, id: ExprId, source: &Source, slots: &[u32], outer: &Mutations, body: Each<'_, 'c, 'a>) {
        let tree = self.program.tree;
        let Expr::Comprehension { each, test, item, .. } = tree[id] else {
            unreachable!("nothing else is a generator")
        };
        let Expr::Each { target, items } = tree[each] else { unreachable!("this is always its first part") };
        let mut changes = self.changes_of(each, id);
        changes.add(outer);
        let way = self.way_of(id).0;
        let is_lambda = way == Some(Way::Lambda);
        // `map` and `filter` ask for the next item without a place of their own.
        let has_place = !matches!(way, Some(Way::Lambda | Way::Calls));
        let outside = self.place.span;
        if has_place {
            self.place.span = tree.span(items);
        }
        self.push(source, slots, &changes, &mut |b, value| {
            let names = b.enter_names(each, target, value);
            let carried: Vec<u32> = slots.iter().copied().filter(|&slot| b.vars[slot as usize] != UNSET).collect();
            // A test that sets variables does that on both ways.
            let mut skipped = None;
            if let Some(test) = test.filter(|&test| !b.sets_in(test).is_empty()) {
                b.need(test, skipped.insert(Join::of(slots)));
            }
            let after = test.filter(|_| skipped.is_none()).map(|test| {
                let (yes, after) = (b.new_block(), b.new_block());
                let same = Target { block: after, args: b.carry(&carried) };
                match (is_lambda, b.target(yes)) {
                    (true, yes) => b.framed(LAMBDA, |b| b.branch(test, yes, same)),
                    (false, yes) => b.branch(test, yes, same),
                }
                b.start(yes);
                after
            });
            if let Expr::Comprehension { gives: Gives::Inner, .. } = tree[item] {
                let source = b.first_source(item, Some(&changes));
                b.push_items(item, &source, slots, &changes, body);
            } else {
                // `any` and `all` only want to know whether it is true.
                let is_tested = b.program.checked.ty(item) == Ty::Mixed;
                let value = match is_lambda && test.is_none() {
                    true => b.framed(LAMBDA, |b| b.value(item)),
                    false if is_tested => b.truth(item),
                    false => b.value(item),
                };
                let inside = std::mem::replace(&mut b.place.span, outside);
                body(b, value);
                b.place.span = inside;
            }
            if let Some(mut ends) = skipped {
                b.jump_to(&mut ends);
                b.meet(ends);
            }
            if let Some(block) = after {
                if b.reachable {
                    let args = b.carry(&carried);
                    b.end(End::Jump(Target { block, args }));
                }
                b.start(block);
                b.receive(&carried);
                let is_fresh = |slot: &&u32| !carried.contains(slot);
                slots.iter().filter(is_fresh).for_each(|&slot| b.set(slot, UNSET));
            }
            b.leave_each(names);
        });
        self.place.span = outside;
    }

    /// Puts the code of a generator here, with `body` at each `yield`.
    #[expect(clippy::too_many_arguments)]
    pub fn run_generator(
        &mut self,
        function: u32,
        args: &[Val],
        sources: &[(Sym, Source)],
        slots: &[u32],
        changes: &Mutations,
        state: Option<u32>,
        body: Each<'_, 'c, 'a>,
    ) {
        self.check_call_of(function);
        let params = &self.program.whole.signatures[function as usize].params;
        let args: Vec<Val> = args.iter().zip(params).map(|(&v, &ty)| self.fit(v, ty)).collect();
        let (mark, base, tries) = (self.mark(), self.vars.len() as u32, self.tries.len());
        let around = self.selves.len();
        let depth = self.scope.depth + 1;
        let (ends, sources) = (Some(Join::of(slots)), sources.to_vec());
        let scope = Scope { function, base, depth, room: self.scope.room, tries, ends, sources, ..Scope::default() };
        let outer = std::mem::replace(&mut self.scope, scope);
        self.enter_variables(function);
        self.f.frames.push(Frame { function: self.program.shown(function), called: Some(self.place), untold: None });
        let place = Place { frame: self.f.frames.len() as u32 - 1, ..self.place };
        let place = std::mem::replace(&mut self.place, place);
        self.enter_params(function, &args);
        self.enter_self(function, &args);

        let consumer = Consumer { scope: outer, place, tries, slots: slots.to_vec(), changes: changes.clone() };
        let mut turn = [Turn { body, consumer, state }];
        self.take_turns(&mut turn, |b| b.all_of_generator(function));
        let [Turn { consumer, .. }] = turn;

        self.selves.truncate(around);
        (self.scope, self.place) = (consumer.scope, consumer.place);
        self.drop_slots(mark, base);
        self.re_enter();
    }

    /// The code of a generator that no loop goes over, for those who only want to know about it.
    pub fn generator_alone(&mut self, function: u32) {
        self.scope.ends = Some(Join::default());
        let consumer = Consumer { scope: Scope { function, ..Scope::default() }, ..Consumer::default() };
        let turn = Turn { body: &mut |_, _| {}, consumer, state: None };
        self.take_turns(&mut [turn], |b| b.all_of_generator(function));
    }

    pub(crate) fn all_of_generator(&mut self, function: u32) {
        let waits = self.wait_for_stops(function);
        self.body(function);
        let mut ends = self.scope.ends.take().expect("every generator has this");
        self.jump_to(&mut ends);
        if waits {
            self.replace_stops(function);
        }
        self.meet(ends);
    }

    /// `yield`: runs what the loop does with this value.
    pub fn give(&mut self, value: Val) {
        let checked = self.program.checked;
        let returns = checked.signatures[self.scope.function as usize].returns;
        let own = self.own_object();
        let item = own.map(|going| going.waits.given).or_else(|| returns.and_then(|each| checked.known.item(each)));
        // Whoever wants something that can be `None` finds it in there.
        let value = match item {
            Some(Ty::None) => self.emit(Op::Null, Type::Text),
            item => self.fit(value, self.program.machine(item)),
        };

        if let Some(going) = own {
            return self.give_to_others(going, value);
        }
        let Turn { body, mut consumer, state } = self.turns.pop().expect("only loops use the code of a generator");
        if let Some(state) = state {
            // An exception from the block of a `with` is one that this code can handle.
            self.start_block(state);
            self.yields_at = self.place;
            let own_scope = std::mem::replace(&mut self.scope, std::mem::take(&mut consumer.scope));
            let own_place = std::mem::replace(&mut self.place, consumer.place);
            self.re_enter();
            if self.reachable {
                body(self, value);
            }
            consumer.scope = std::mem::replace(&mut self.scope, own_scope);
            self.place = own_place;
            self.turns.push(Turn { body, consumer, state: Some(state) });
            return self.re_enter();
        }
        let tries = self.tries.split_off(consumer.tries);
        let own = Asleep {
            scope: std::mem::replace(&mut self.scope, std::mem::take(&mut consumer.scope)),
            place: std::mem::replace(&mut self.place, consumer.place),
            tries,
        };
        self.re_enter();
        let own = self.asleep(own, &consumer.slots, |b| body(b, value));
        consumer.scope = std::mem::replace(&mut self.scope, own.scope);
        self.place = own.place;
        self.tries.extend(own.tries);
        self.turns.push(Turn { body, consumer, state: None });
        self.re_enter();
    }

    /// `return items` in a function that returns an iterator, but has no `yield`.
    pub fn give_all(&mut self, items: ExprId) {
        let source = self.source(items);
        // Whatever is around the `return` is over before somebody asks for the first item.
        let mark = self.mark();
        let left = self.scope.tries;
        self.leave_tries(left);
        let tries = self.tries.split_off(left);
        if self.reachable {
            let consumer = &self.turns.last().expect("only loops use the code of a generator").consumer;
            let (slots, changes) = (consumer.slots.clone(), consumer.changes.clone());
            // So is the function itself.
            let place = std::mem::replace(&mut self.place, consumer.place);
            self.push(&source, &slots, &changes, &mut |b, item| b.give(item));
            self.place = place;
        }
        self.tries.extend(tries);
        self.end_generator();
        self.go_back(mark);
    }

    /// `return` in a generator, once all `try`s are left.
    pub fn end_generator(&mut self) {
        let mut ends = self.scope.ends.take().expect("this is a generator");
        self.jump_to(&mut ends);
        self.scope.ends = Some(ends);
    }

    /// `next(object)`, `next(items)` and `next(items, default)`
    pub fn next(&mut self, id: ExprId, args: &[Arg]) -> Val {
        let (first, others) = args.split_first().expect("the checker wants one");
        self.with_first_source(first.value, others, |b| b.next_of(id, args))
    }

    /// Runs code that goes over `items` after computing other arguments. If those could change
    /// anything, what the first loop of a generator goes over comes before them, as in Python.
    pub fn with_first_source<T>(&mut self, items: ExprId, others: &[Arg], code: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.wholes.len();
        if let Ty::Each(_) = self.program.checked.ty(items)
            && (others.iter().any(|arg| self.is_noticed(arg.value))
                || self.is_noticed(items) && !others.iter().all(|arg| self.program.constant(arg.value).is_some()))
        {
            self.compute_source(items);
        }
        let result = code(self);
        self.wholes.truncate(before);
        result
    }

    /// Whether computing a value could change what a generator goes over, or fail before it does.
    fn is_noticed(&self, value: ExprId) -> bool {
        use typhon_syntax::BinaryOp::*;
        let tree = self.program.tree;
        let is_plain = |id: ExprId| match tree[id] {
            Expr::Call { .. } | Expr::Method { .. } | Expr::Item { .. } | Expr::Comprehension { .. } => false,
            Expr::Part { .. } | Expr::PartOfMany { .. } | Expr::OtherParts { .. } => false,
            Expr::Binary(op, ..) => !matches!(op, Div | FloorDiv | Mod | Pow | Shl | Shr),
            _ => true,
        };
        self.runs_code(value) || !(tree.first_of(value)..=value.index()).map(ExprId::new).all(is_plain)
    }

    fn compute_source(&mut self, id: ExprId) {
        let (tree, checked) = (self.program.tree, self.program.checked);
        match tree[id] {
            Expr::Comprehension { gives: Gives::Each(_) | Gives::Parts(..), each, .. } => {
                if let Some(function) = self.function_of(id) {
                    self.compute(function);
                }
                let Expr::Each { items, .. } = tree[each] else { unreachable!("this is always its first part") };
                self.compute_source(items);
            }
            Expr::Call { args, .. } | Expr::Method { args, .. } if let Ty::Each(_) = checked.ty(id) => {
                tree.args[args.range()].iter().for_each(|arg| self.compute_source(arg.value));
            }
            Expr::Spread(items) => self.compute_source(items),
            _ => self.compute(id),
        }
    }

    /// Notes the value of an expression for code that comes later.
    fn compute(&mut self, id: ExprId) {
        if self.computed(id).is_none() && self.has_value(id) {
            let value = self.value_or_nothing(id);
            self.wholes.push((id, value));
        }
    }

    fn next_of(&mut self, id: ExprId, args: &[Arg]) -> Val {
        let items = args[0].value;
        let default = args.get(1).map(|arg| arg.value);
        match self.program.checked.ty(items) {
            Ty::Class(class) => {
                let object = self.value(items);
                let source = Source::Next { object, class, is_own: self.makes_generator(items) };
                match default {
                    None => {
                        let item = self.dispatch(class, Sym::NEXT, object, &[]);
                        let owned: Vec<(Val, u16)> = self.owned(&source).into_iter().collect();
                        self.let_go(&owned);
                        item.expect("the checker wants a value here")
                    }
                    Some(_) => self.first_of(id, source, default),
                }
            }
            _ => {
                let source = self.source(items);
                self.first_of(id, source, default)
            }
        }
    }

    fn first_of(&mut self, id: ExprId, source: Source, default: Option<ExprId>) -> Val {
        let ty = self.program.ty(id);
        let default = default.map(|default| {
            let value = self.side(default);
            self.fit(value, ty)
        });
        let tries = self.tries.len();
        // What a `:=` inside sets can be read afterwards.
        let sets = if let Source::Each(items) = source {
            self.give_sets_a_value(items);
            self.sets_in(items)
        } else {
            vec![]
        };
        let with_sets =
            |b: &Builder<'_, 'c, 'a>, value: Val| [value].into_iter().chain(b.values(&sets)).collect::<Vec<Val>>();
        let mut found = vec![];
        self.push(&source, &[], &Mutations::default(), &mut |b, item| {
            let item = b.fit(item, ty);
            let mark = b.mark();
            b.leave_tries(tries);
            if b.reachable {
                found.push((b.block, with_sets(b, item)));
                b.reachable = false;
            }
            b.go_back(mark);
        });
        if self.reachable {
            match default {
                Some(default) => found.push((self.block, with_sets(self, default))),
                None => {
                    let no = self.constant(crate::Constant::Bool(false));
                    self.check(no, Failure::NoNext);
                    self.end(End::Never);
                }
            }
        }
        if found.is_empty() {
            self.go_on_anyway();
            return self.zero(ty);
        }
        let values = self.meet_with_values(&found);
        self.set_all(&sets, &values[1..]);
        values[0]
    }

    /// Where the items of an object come from.
    pub fn iterator(&mut self, id: ExprId, iteration: Iteration) -> Source {
        let object = self.list_value(id);
        let source = self.items_of(object, iteration);
        match source {
            Source::Next { object, class, is_own } => {
                Source::Next { object, class, is_own: is_own || self.makes_generator(id) }
            }
            source => source,
        }
    }

    pub fn items_of(&mut self, object: Val, iteration: Iteration) -> Source {
        let (tree, known) = (self.program.tree, &self.program.checked.known);
        match iteration.by {
            None => {
                let function = match iteration.start {
                    Start::Method(class, name) => known.generator_for(tree, class, name),
                    Start::By(function) => Some(function),
                };
                let function = function.expect("the checker found it");
                Source::Yields { function, args: vec![object], sources: vec![] }
            }
            Some(class) => {
                let (is_own, object) = match iteration.start {
                    Start::Method(of, name) => {
                        let all = known.implementations(tree, of, name);
                        let is_own = all.iter().all(|&function| tree.functions[function as usize].yields);
                        (is_own, self.dispatch(of, name, object, &[]))
                    }
                    Start::By(function) => (true, self.call_function(function, &[object])),
                };
                Source::Next { object: object.expect("the checker saw what it returns"), class, is_own }
            }
        }
    }

    /// The generator that a call means, with its arguments. Nothing of it runs before a loop
    /// asks for the first item.
    pub fn called_generator(&mut self, id: ExprId) -> Option<Source> {
        if let Some(&class) = self.program.checked.kept.get(&id) {
            return Some(Source::Next { object: self.value(id), class, is_own: true });
        }
        let (function, args) = self.called_with(id)?;
        let mut sources = self.take_sources();
        // Every generator of the library starts with the first of them, and `chain` only comes to
        // the others.
        if let Some((_, source)) = sources.first_mut()
            && let Source::Object(object, iteration) = *source
            && function < self.program.tree.prelude.functions
        {
            *source = self.items_of(object, iteration);
        }
        Some(Source::Yields { function, args, sources })
    }

    fn called_with(&mut self, id: ExprId) -> Option<(u32, Vec<Val>)> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        Some(match tree[id] {
            Expr::Call { callee, args } => match self.locals.resolve(&checked.scope, callee) {
                Use::Function(function) => {
                    let params = tree.params(&tree.functions[function as usize]);
                    (function, self.arguments(Callee::Function(function), params, &tree.args[args.range()]))
                }
                Use::Local(_) | Use::Global(_) => {
                    let object = self.read(Name { sym: callee, at: tree.span(id).lo });
                    return self.called_object(id, object, &tree.args[args.range()]);
                }
                _ => return None,
            },
            Expr::Apply(args) => {
                let (object, args) = tree.args[args.range()].split_first().expect("what is called comes first");
                let object = self.value(object.value);
                return self.called_object(id, object, args);
            }
            Expr::Item { object, index } if let Ty::Class(class) = checked.ty(object) => {
                let itself = self.sure(object, Failure::NoneItems, "'NoneType' object is not subscriptable");
                let function = checked.known.generator_for(tree, class, checked.get_item(index));
                let index = Arg { name: None, value: index };
                let function = function.expect("the checker found it");
                (function, self.arguments_with(function, Some(itself), &[index]))
            }
            Expr::Attribute { object, name } if let Ty::Class(class) = checked.ty(object) => {
                let function = checked.known.generator_for(tree, class, name)?;
                let itself = self.owner(object, name, "");
                (function, self.arguments_with(function, Some(itself), &[]))
            }
            Expr::Method { name, args } => {
                let (object, args) = tree.args[args.range()].split_first().expect("the object comes first");
                let (class, itself) = match checked.ty(object.value) {
                    Ty::Super(class) => {
                        let base = checked.known.classes[class as usize].base.expect("the checker found it");
                        (base, Some(self.behind_super(object.value)))
                    }
                    Ty::Type(class) => (class, None),
                    Ty::Class(_) => (self.class_of(object.value), Some(self.owner(object.value, name, ""))),
                    _ => return None,
                };
                let function = match checked.ty(object.value) {
                    Ty::Class(_) => checked.known.generator_for(tree, class, name),
                    _ => checked.known.classes[class as usize].method(name),
                };
                let Some(function) = function else {
                    let object = self.attribute(object.value, name);
                    return self.called_object(id, object, args);
                };
                let itself = itself.or_else(|| self.class_of_method(function, class));
                (function, self.arguments_with(function, itself, args))
            }
            _ => return None,
        })
    }

    /// The same for an object with a `__call__` that is a generator.
    fn called_object(&mut self, id: ExprId, object: Val, args: &[Arg]) -> Option<(u32, Vec<Val>)> {
        let checked = self.program.checked;
        let Some(&ty @ Ty::Class(class)) = checked.called.get(&id) else { return None };
        let object = self.fit(object, self.program.machine(Some(ty)));
        let function = checked.known.generator_for(self.program.tree, class, Sym::CALL)?;
        Some((function, self.arguments_with(function, Some(object), args)))
    }

    /// The arguments of a method for an object that may be known already.
    pub fn arguments_with(&mut self, function: u32, object: Option<Val>, args: &[Arg]) -> Vec<Val> {
        let tree = self.program.tree;
        let code = &tree.functions[function as usize];
        let takes_object = matches!(code.kind, MethodKind::Object | MethodKind::Property);
        let is_first_known = code.kind == MethodKind::Class || takes_object && object.is_some();
        let mut values =
            self.arguments(Callee::Function(function), &tree.params(code)[is_first_known as usize..], args);
        if let Some(object) = object.filter(|_| takes_object) {
            values.insert(0, object);
        }
        if let (Some(of), true) = (object, self.program.picks[function as usize]) {
            let class = code.class.expect("it is a class method") as u16;
            values.insert(0, self.picked(of, class));
        }
        values
    }
}

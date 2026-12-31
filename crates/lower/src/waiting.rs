//! Code that stops in the middle of an expression, and what it goes on with.
//!
//! Such code is always that of an object, see `kept`. Somebody can send it a value, and can have
//! an exception raised where it stopped. If it waits for another such object, it passes on both.

use crate::build::{Builder, Join, Mutations};
use crate::generators::Each;
use crate::kept::{ASYNC_SENT, Asked, GIVEN, HAS_ITEM, HOLDS, IS_ASKED, RESULT, SENT, THROWN};
use crate::lists::Source;
use crate::{Constant, Program};
use typhon_check::{Iteration, Start, Ty, Waiting, Waits};
use typhon_ir::*;
use typhon_syntax::{Expr, ExprId, Pause, StmtId, Sym};

/// The object whose code is being added.
#[derive(Clone, Copy)]
pub struct Going {
    pub function: u32,
    pub object: Val,
    pub class: u16,
    pub waits: Waits,
    /// Whether this isn't the code that runs, but only there to answer questions.
    pub is_asked: bool,
}

impl Program<'_, '_> {
    /// Whether a call of a function only makes an object, which has the function's code.
    pub(crate) fn makes_object(&self, function: u32) -> bool {
        let Some(code) = self.tree.functions.get(function as usize) else { return false };
        (code.yields || code.remarks.is_async)
            && matches!(self.checked.signatures[function as usize].returns,
                Some(Ty::Class(class)) if self.checked.known.is_waiting(class))
    }

    /// Whether `yield from` in this statement gives the items of an object, which it is.
    pub(crate) fn passes_all_on(&self, id: StmtId) -> bool {
        self.tree.yields_from(id).is_some_and(|items| self.waits_of(items).is_some())
    }

    /// Whether a function has a `yield from` for an object that is code that stopped.
    pub(crate) fn goes_through_objects(&self, function: u32) -> bool {
        let tree = self.tree;
        let (first, end) = tree.functions[function as usize].body;
        let goes_through = |id: usize| match tree[ExprId::new(id)] {
            Expr::Pause { how: Pause::From, value, .. } => self.waits_of(value).is_some(),
            _ => false,
        };
        (first.0..end.0).map(StmtId).any(|id| self.passes_all_on(id))
            || tree.expressions(first.0 as usize, first, end).any(goes_through)
    }

    fn waits_of(&self, id: ExprId) -> Option<(u16, Waits)> {
        if let Some(iteration) = self.checked.iterators.get(&id) {
            let class = iteration.by?;
            return self.checked.known.waits.get(&class).map(|&waits| (class, waits));
        }
        let ty = self.checked.kept.get(&id).map_or(self.checked.ty(id), |&class| Ty::Class(class));
        let Ty::Class(class) = ty else { return None };
        self.checked.known.waits.get(&class).map(|&waits| (class, waits))
    }
}

impl<'c, 'a> Builder<'_, 'c, 'a> {
    /// The object whose code this point is in, unless it is in that of another function that was put
    /// in the middle.
    pub(crate) fn own_object(&self) -> Option<Going> {
        self.going.filter(|going| self.scope.function == going.function)
    }

    /// `yield value`, `yield from items` and `await value`, where somebody uses the result.
    pub fn stop_for(&mut self, id: ExprId, how: Pause, value: ExprId) -> Val {
        let going = self.own_object().expect("only the code of an object can stop here");
        match how {
            Pause::Yield => {
                let value = self.value(value);
                self.give(value);
                self.sent(going, id)
            }
            Pause::Await => {
                let object = self.value(value);
                self.wait_for(object, self.class_of(value), &self.awaited_by(value))
            }
            Pause::From => match self.program.waits_of(value) {
                Some((class, waits)) => {
                    let object = match self.program.checked.iterators.get(&value) {
                        Some(&iteration) => match self.iterator(value, iteration) {
                            Source::Next { object, .. } => object,
                            _ => unreachable!("its `__iter__` returns an object"),
                        },
                        None => self.value(value),
                    };
                    let result = self.go_through(object, class, waits, &[]);
                    let gives = (waits.result != Ty::None).then(|| self.program.machine(Some(waits.result)));
                    self.after_wait(result, gives)
                }
                None => {
                    self.give_each(value);
                    self.or_none(None)
                }
            },
            Pause::Items => unreachable!("only a loop asks for its items"),
        }
    }

    /// Gives all items of something that knows nothing about who asks for them.
    pub(crate) fn give_each(&mut self, items: ExprId) {
        let source = self.source(items);
        let changes = self.anything();
        self.push(&source, &[], &changes, &mut |b, item| b.give(item));
    }

    /// While code waits, anything can happen.
    pub(crate) fn anything(&self) -> Mutations {
        Mutations { any: self.program.objects.all(), own: vec![] }
    }

    /// What somebody sent to this object when it went on.
    fn sent(&mut self, going: Going, id: ExprId) -> Val {
        let place = match going.waits.kind {
            Waiting::Generator => SENT,
            Waiting::AsyncGenerator => ASYNC_SENT,
            Waiting::Iterator | Waiting::Coroutine => return self.or_none(None),
        };
        if going.waits.sent == Ty::None {
            return self.or_none(None);
        }
        let shape = self.program.shape_of_class(going.class);
        let sent = self.get_part(going.object, shape, place);
        let nothing = self.zero(self.f.ty(sent));
        self.set_part(going.object, shape, place, nothing, false);
        if !matches!(going.waits.sent, Ty::Maybe(_)) {
            let text = "`next` sends `None`, which this `yield` can't give";
            self.not_none(sent, Failure::NotYet, text);
        }
        self.fit(sent, self.program.ty(id))
    }

    /// Gives an item to whoever asked this object for one.
    pub(crate) fn give_to_others(&mut self, going: Going, value: Val) {
        if going.waits.kind != Waiting::AsyncGenerator {
            return self.stop_with(going, value);
        }
        let (shape, yes) = (self.program.shape_of_class(going.class), self.constant(Constant::Bool(true)));
        self.set_part(going.object, shape, GIVEN, value, false);
        self.set_part(going.object, shape, HAS_ITEM, yes, false);
        let nothing = self.zero(self.program.machine(Some(going.waits.item)));
        self.stop_with(going, nothing);
    }

    /// Stops here until somebody goes on with the object, and raises what they want to see here.
    pub(crate) fn stop_with(&mut self, going: Going, item: Val) {
        // Nobody can throw anything at the others, but a loop can end those that hold something.
        let is_told = going.waits.kind != Waiting::Iterator || self.has_guard();
        self.stop(item);
        if self.reachable && is_told {
            self.raise_thrown(going);
        }
    }

    fn raise_thrown(&mut self, going: Going) {
        let shape = self.program.shape_of_class(going.class);
        let thrown = self.get_part(going.object, shape, THROWN);
        let is_none = self.is_none(thrown, true);
        self.unless(is_none, |b| {
            b.forget_thrown(going);
            b.raise_object(thrown);
        });
    }

    /// The exception that somebody wants to see in this code, which only comes up later.
    pub(crate) fn take_thrown(&mut self) -> Val {
        let going = self.own_object().expect("only the code of an object asks for this");
        let thrown = self.get_part(going.object, self.program.shape_of_class(going.class), THROWN);
        self.forget_thrown(going);
        thrown
    }

    fn forget_thrown(&mut self, going: Going) {
        let shape = self.program.shape_of_class(going.class);
        let nothing = self.zero(self.field_type(shape, THROWN));
        self.set_part(going.object, shape, THROWN, nothing, false);
    }

    /// Runs code that is hardly ever needed, unless a test holds.
    pub(crate) fn unless(&mut self, test: Val, code: impl FnOnce(&mut Self)) {
        let (rare, next) = (self.new_block(), self.new_block());
        self.end(End::Branch(test, self.target(next), self.target(rare)));
        self.start(rare);
        let mark = self.mark();
        self.rarely(code);
        if self.reachable {
            self.end(End::Jump(self.target(next)));
        }
        self.go_back(mark);
        self.start(next);
    }

    /// Goes on with another object until it is done, and stops whenever that does. Returns what it
    /// returned. `made_by` are the functions that made it, if that is known.
    pub(crate) fn go_through(&mut self, object: Val, class: u16, waits: Waits, made_by: &[u32]) -> Option<Val> {
        let going = self.own_object().expect("only the code of an object can stop here");
        let shape = self.program.shape_of_class(class);
        if waits.kind == Waiting::Coroutine && made_by.is_empty() {
            self.dispatch(class, Sym::BEGIN, object, &[]);
        }
        let is_plain = matches!(waits.kind, Waiting::Iterator | Waiting::Generator);
        let can_hold = is_plain && self.program.class_can_hold(class);
        let is_told = going.waits.kind != Waiting::Iterator || can_hold || self.has_guard();
        let (changes, mut over) = (self.anything(), Join::default());
        self.forever(&[], &changes, &mut |b| {
            let item = b.next_kept_or(object, class, Asked::Of(made_by), |b| b.jump_to(&mut over));
            if !b.reachable {
                return;
            }
            if can_hold && !b.has_guard() {
                let holds = b.get_part(object, shape, HOLDS);
                b.set_part(going.object, b.program.shape_of_class(going.class), HOLDS, holds, false);
            }
            // One that only gives `None` can stand for one that also gives something else.
            let item = match going.waits.item {
                Ty::None => item,
                wanted => b.fit(item, b.program.machine(Some(wanted))),
            };
            b.stop(item);
            if b.reachable && is_told {
                b.pass_on_thrown(going, object, class);
            }
            if b.reachable && waits.kind == Waiting::Generator && waits.sent != Ty::None {
                let own = b.program.shape_of_class(going.class);
                let sent = b.get_part(going.object, own, SENT);
                let nothing = b.zero(b.f.ty(sent));
                b.set_part(object, shape, SENT, sent, false);
                b.set_part(going.object, own, SENT, nothing, false);
            }
        });
        self.meet(over);
        (self.reachable && waits.result != Ty::None).then(|| self.get_part(object, shape, RESULT))
    }

    /// An exception for this object is one for the object that it waits for, unless this is where
    /// it ends.
    fn pass_on_thrown(&mut self, going: Going, object: Val, class: u16) {
        let shape = self.program.shape_of_class(going.class);
        let thrown = self.get_part(going.object, shape, THROWN);
        let is_none = self.is_none(thrown, true);
        self.unless(is_none, |b| {
            b.forget_thrown(going);
            let is_mine = b.dispatch(class, Sym::HAND_ON, object, &[Some(thrown)]).expect("it says so");
            let (mine, other) = (b.new_block(), b.new_block());
            b.end(End::Branch(is_mine, b.target(mine), b.target(other)));
            b.start(mine);
            let mark = b.mark();
            b.raise_object(thrown);
            b.go_back(mark);
            b.start(other);
        });
    }

    /// `return value` in the code of an object.
    pub(crate) fn return_from(&mut self, going: Going, value: Option<ExprId>) {
        let value = value.and_then(|value| self.value_or_nothing(value));
        if let Some(value) = value.filter(|_| self.reachable && going.waits.result != Ty::None) {
            let shape = self.program.shape_of_class(going.class);
            self.set_part(going.object, shape, RESULT, value, false);
        }
        self.leave_function(None);
    }

    /// `await object`
    fn wait_for(&mut self, object: Val, class: u16, made_by: &[u32]) -> Val {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let own = |class: u16| checked.known.own_await(tree, class);
        let gives = self.given_in_the_end(class);
        let result = self.by_class(
            class,
            object,
            |class| if checked.known.is_waiting(class) || own(class).is_some() { class.into() } else { u32::MAX },
            |b, of| {
                let Some(method) = (of != u32::MAX).then(|| own(of as u16)).flatten() else {
                    return b.wait_for_known(object, class, of, gives, made_by);
                };
                let step = b.dispatch(of as u16, Sym::AWAIT, object, &[])?;
                let Some(Ty::Class(class)) = checked.signatures[method as usize].returns else { return None };
                let of = |class| if checked.known.is_waiting(class) { class.into() } else { u32::MAX };
                // What comes from there has no `__await__` of its own.
                b.by_class(class, step, of, |b, of| b.wait_for_known(step, class, of, gives, &[]))
            },
        );
        self.after_wait(result, gives)
    }

    /// What somebody gets who waited. If that never ends, whatever comes after it still needs a
    /// value of the right type.
    fn after_wait(&mut self, result: Option<Val>, gives: Option<Type>) -> Val {
        let result = result.or_else(|| Some(self.zero(gives?)));
        self.or_none(result)
    }

    /// The type of what waiting for an object of a class gives, unless that is always `None`.
    fn given_in_the_end(&self, class: u16) -> Option<Type> {
        let checked = self.program.checked;
        let result = checked.known.waits.get(&class).map(|waits| waits.result).or_else(|| {
            let method = checked.known.classes[class as usize].method(Sym::FINAL_VALUE)?;
            checked.signatures[method as usize].returns
        });
        result.filter(|&result| result != Ty::None).map(|result| self.program.machine(Some(result)))
    }

    /// Waits for a coroutine of this class, or for something else if there is none.
    fn wait_for_known(
        &mut self,
        object: Val,
        class: u16,
        coroutine: u32,
        gives: Option<Type>,
        made_by: &[u32],
    ) -> Option<Val> {
        let result = match self.program.checked.known.waits.get(&(coroutine as u16)) {
            Some(&waits) if coroutine != u32::MAX => self.go_through(object, coroutine as u16, waits, made_by),
            _ => self.wait_until_done(object, class),
        };
        match (result, gives) {
            (Some(result), Some(gives)) => Some(self.fit(result, gives)),
            // This one always gives `None`, where others can have something else.
            (None, Some(gives)) if self.reachable => Some(self.zero(gives)),
            (result, _) => result,
        }
    }

    /// Waits for something that only the event loop knows more about.
    fn wait_until_done(&mut self, object: Val, class: u16) -> Option<Val> {
        let going = self.own_object().expect("only the code of an object can stop here");
        let must_wait = self.dispatch(class, Sym::MUST_WAIT, object, &[]).expect("it says so");
        let (wait, done) = (self.new_block(), self.new_block());
        self.end(End::Branch(must_wait, self.target(wait), self.target(done)));
        self.start(wait);
        let mark = self.mark();
        let item = self.fit(object, self.program.machine(Some(going.waits.item)));
        self.stop_with(going, item);
        if self.reachable {
            self.end(End::Jump(self.target(done)));
        }
        self.go_back(mark);
        self.start(done);
        self.dispatch(class, Sym::FINAL_VALUE, object, &[])
    }

    /// What an `async for` goes over.
    pub(crate) fn async_iterator(&mut self, items: ExprId, iteration: Iteration) -> Source {
        let object = self.list_value(items);
        let Start::Method(of, name) = iteration.start else { unreachable!("only a plain loop has another one") };
        let object = self.dispatch(of, name, object, &[]);
        let class = iteration.by.expect("the checker found what `__anext__` belongs to");
        let (tree, known) = (self.program.tree, &self.program.checked.known);
        let all = known.implementations(tree, of, name);
        let mut made_by = self.program.called_by(items, |name| self.locals.resolve(&self.program.checked.scope, name));
        let yields = |functions: &[u32]| functions.iter().all(|&function| tree.functions[function as usize].yields);
        if made_by.is_empty() || !yields(&made_by) {
            made_by = if yields(&all) { all } else { vec![] };
        }
        Source::Async { object: object.expect("the checker saw what it returns"), class, made_by }
    }

    /// Goes over all items that an object gives to an `async for`. `made_by` are the generators that
    /// it can come from, if nobody else has it.
    pub(crate) fn until_over(
        &mut self,
        object: Val,
        class: u16,
        made_by: &[u32],
        slots: &[u32],
        body: Each<'_, 'c, 'a>,
    ) {
        let changes = self.anything();
        let (mut over, mut around) = (Join::of(slots), Some(self.until_stop(Sym::STOP_ASYNC_ITERATION, slots)));
        self.forever(slots, &changes, &mut |b| {
            b.tries.extend(around.take());
            let item = b.async_item(object, class, made_by, &mut over);
            around = b.tries.pop();
            if let (Some(item), true) = (item, b.reachable) {
                body(b, item);
            }
        });
        self.go_where_stopped(around.expect("it was put back"));
        self.jump_to(&mut over);
        self.meet(over);
    }

    /// The next item for an `async for`.
    fn async_item(&mut self, object: Val, class: u16, made_by: &[u32], over: &mut Join) -> Option<Val> {
        let checked = self.program.checked;
        self.by_class(
            class,
            object,
            |class| if checked.known.is_waiting(class) { class.into() } else { u32::MAX },
            |b, generator| {
                if generator != u32::MAX {
                    return b.item_of_generator(object, generator as u16, made_by, over);
                }
                let next = checked.known.classes[class as usize].method(Sym::ASYNC_NEXT);
                let Some(Ty::Class(waits)) = checked.signatures[next? as usize].returns else { return None };
                let step = b.dispatch(class, Sym::ASYNC_NEXT, object, &[])?;
                Some(b.wait_for(step, waits, &[]))
            },
        )
    }

    /// Goes on with an asynchronous generator until it has an item. If it waits for something, so
    /// does the code around this point.
    fn item_of_generator(&mut self, object: Val, class: u16, made_by: &[u32], over: &mut Join) -> Option<Val> {
        let going = self.own_object().expect("only the code of an object can stop here");
        let shape = self.program.shape_of_class(class);
        let is_shared = made_by.is_empty();
        if is_shared {
            self.dispatch(class, Sym::BEGIN, object, &[]);
        }
        let (changes, mut found) = (self.anything(), Join::default());
        self.forever(&[], &changes, &mut |b| {
            let wait = b.next_kept_or(object, class, Asked::Of(made_by), |b| b.jump_to(over));
            if !b.reachable {
                return;
            }
            let has_item = b.get_part(object, shape, HAS_ITEM);
            let (item, waits) = (b.new_block(), b.new_block());
            b.end(End::Branch(has_item, b.target(item), b.target(waits)));
            b.start(item);
            let mark = b.mark();
            b.jump_to(&mut found);
            b.go_back(mark);
            b.start(waits);
            b.stop(wait);
            if b.reachable {
                b.pass_on_thrown(going, object, class);
            }
        });
        self.meet(found);
        if !self.reachable {
            return None;
        }
        let no = self.constant(Constant::Bool(false));
        if is_shared {
            self.set_part(object, shape, IS_ASKED, no, false);
        }
        self.set_part(object, shape, HAS_ITEM, no, false);
        Some(self.get_part(object, shape, GIVEN))
    }

    /// Goes on with the coroutine of a task once. Returns what it waits for, which means nothing once it is
    /// done.
    pub(crate) fn waits_next(&mut self, object: Val, class: u16) -> Val {
        let (item, _) = self.next_kept(object, class, Asked::OfTask);
        match item {
            Some(item) => item,
            None => self.zero(self.program.machine(Some(self.program.checked.known.waits[&class].item))),
        }
    }

    /// Goes on with an object once. Returns whether it is done.
    pub(crate) fn stops(&mut self, object: Val, class: u16) -> Val {
        let (_, state) = self.next_kept(object, class, Asked::Any);
        let zero = self.int(0);
        self.compare_ints(Order::Lt, state, zero)
    }
}

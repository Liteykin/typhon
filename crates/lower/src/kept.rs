//! Generators that are objects: those that go over themselves, those that other classes replace,
//! and those that somebody keeps.
//!
//! A call of one makes an object with its arguments. Its code is a function that goes on with
//! such an object, up to the next `yield`. In between, all that it needs is in the object, which
//! is why the program's functions have to be looked at before anybody knows how large one is.

use crate::build::{Builder, Join, Mutations, Scope};
use crate::generators::{Consumer, Each, Turn};
use crate::lists::Source;
use crate::waiting::Going;
use crate::{Constant, Program};
use typhon_base::Set;
use typhon_check::{Locals, Ty};
use typhon_ir::*;
use typhon_syntax::{ExprId, Sym};

/// The attributes that every such object has: how far it is, and whose code it runs.
pub(crate) const STATE: u32 = 0;
const WHICH: u32 = 1;
/// What it raises when it goes on.
pub(crate) const THROWN: u32 = 2;
/// Whether it stopped inside of a `try` or `with` that wants to know if it never goes on.
pub(crate) const HOLDS: u32 = 3;
/// What it returned, and what somebody sent it.
pub(crate) const RESULT: u32 = 4;
pub(crate) const SENT: u32 = 5;
/// What an asynchronous generator has instead: its item, whether somebody waits for one, whether
/// there is one, and what somebody sent it.
pub(crate) const GIVEN: u32 = 4;
pub(crate) const IS_ASKED: u32 = 5;
pub(crate) const HAS_ITEM: u32 = 6;
pub(crate) const ASYNC_SENT: u32 = 7;

/// The function that goes on with the objects of a generator.
pub struct Step {
    /// The number after those of all hooks, and that of the generator.
    pub function: u32,
    pub of: u32,
    /// The class of its objects.
    class: u16,
    /// Where they have each argument.
    places: Vec<u32>,
    /// Whether the program can run it. If not, there are only questions about it.
    is_reachable: bool,
    /// Whether something that it does can ask an object of this class for its next item, which
    /// could be the same object.
    asks_itself: bool,
    /// Whether it can stop inside of something that has to run if it never goes on.
    can_hold: bool,
    /// Whether the `await` around its call always goes on with it.
    is_awaited: bool,
}

/// Who can be the one that goes on.
#[derive(Clone, Copy)]
pub(crate) enum Asked<'s> {
    /// Any object of the class.
    Any,
    /// One that a task has.
    OfTask,
    /// One that these functions made, if there are any.
    Of(&'s [u32]),
}

impl Asked<'_> {
    fn can_be(self, step: &Step) -> bool {
        match self {
            Asked::Any | Asked::Of([]) => true,
            Asked::OfTask => !step.is_awaited,
            Asked::Of(functions) => functions.contains(&step.of),
        }
    }
}

/// What an object has after its attributes: the values of all generators whose objects have this
/// class. Each has a place for itself, but two generators can use the same one.
#[derive(Default)]
struct Room {
    all: Vec<(Type, u32)>,
    end: u32,
}

impl Room {
    fn place(&mut self, used: &mut Vec<u32>, ty: Type, width: u32) -> u32 {
        let found = self.all.iter().find(|place| place.0 == ty && !used.contains(&place.1)).map(|place| place.1);
        let at = found.unwrap_or_else(|| {
            let at = self.end;
            self.all.push((ty, at));
            self.end += 8 * width;
            at
        });
        used.push(at);
        at
    }
}

impl Program<'_, '_> {
    /// Adds the functions of all generators that are kept. How large their objects get is only
    /// known once [`Program::cut_steps`] has looked at their code.
    pub(crate) fn add_steps(&mut self) {
        let awaited = self.find_awaited();
        for &(of, class) in &self.checked.kept_generators {
            let is_reachable = self.reachable.contains(&of);
            let function = self.count();
            let item = Some(self.checked.known.waits[&class].item).filter(|&item| item != Ty::None);
            let returns = item.map(|item| self.machine(Some(item)));
            let object = self.machine(Some(Ty::Class(class)));
            let first = returns.map(|ty| split_types([ty].into_iter(), self.layouts())[0]);
            self.signatures.push(Signature { params: vec![object], returns: first });
            self.whole.signatures.push(Signature { params: vec![object], returns });
            self.recursive.push(self.recursive[of as usize]);
            self.objects.add_step(of);
            self.makes.push(None);
            self.selves.push(vec![]);
            self.reachable.extend(is_reachable.then_some(function));
            let (asks_itself, can_hold) = (self.asks_for_next(of, class), self.can_hold(of));
            let is_awaited = awaited.has(of);
            let places = vec![];
            self.steps.push(Step { function, of, class, places, is_reachable, asks_itself, can_hold, is_awaited });
        }
    }

    fn can_hold(&self, generator: u32) -> bool {
        let (mut seen, mut open) = (Set::default(), vec![generator]);
        while let Some(function) = open.pop() {
            if self.has_try(function) || self.goes_through_objects(function) {
                return true;
            }
            for &callee in self.checked.calls.calls(function) {
                if self.tree.functions[callee as usize].yields && !seen.has(callee) {
                    seen.insert(callee);
                    open.push(callee);
                }
            }
        }
        false
    }

    /// Whether objects that a class goes on with can stop inside of such a thing.
    pub(crate) fn class_can_hold(&self, class: u16) -> bool {
        let family: Vec<u16> = self.checked.known.family(class).collect();
        self.steps.iter().any(|step| step.can_hold && family.contains(&step.class))
    }

    fn asks_for_next(&self, generator: u32, class: u16) -> bool {
        let next = self.checked.known.classes[class as usize].method(Sym::NEXT);
        let (mut seen, mut open) = (Set::default(), vec![generator]);
        while let Some(function) = open.pop() {
            for &callee in self.checked.calls.calls(function) {
                if Some(callee) == next {
                    return true;
                }
                if !seen.has(callee) {
                    seen.insert(callee);
                    open.push(callee);
                }
            }
        }
        false
    }

    /// Makes the code of these functions, and room in their objects for all that they need.
    pub(crate) fn cut_steps(&mut self) {
        if self.steps.is_empty() {
            return;
        }
        let mut classes: Vec<u16> = self.steps.iter().map(|step| step.class).collect();
        classes.sort_unstable();
        classes.dedup();
        let mut rooms = vec![];
        for &class in &classes {
            let (shape, count) = (self.shape_of_class(class), self.checked.known.classes[class as usize].fields.len());
            let mut room = Room { all: vec![], end: self.offset(shape, count as u32) };
            for index in 0..self.steps.len() {
                if self.steps[index].class != class {
                    continue;
                }
                let (mut used, of) = (vec![], self.steps[index].of);
                let params = self.whole.signatures[of as usize].params.iter();
                let places = params.map(|&ty| room.place(&mut used, ty, layout::width(self.layouts(), ty))).collect();
                self.steps[index].places = places;
            }
            rooms.push(room);
        }
        let mut locals = Locals::new(&self.tree.symbols);
        let mut cuts = vec![];
        for step in &self.steps {
            let whole = Builder::new(self, &mut locals, step.function).finish();
            let parts = split(whole, self.layouts(), &self.whole.globals);
            let room = classes.iter().position(|&class| class == step.class).expect("all of them are there");
            let mut used = step.places.clone();
            let state = self.offset(self.shape_of_class(step.class), STATE);
            cuts.push(cut(parts, state, |ty| rooms[room].place(&mut used, ty, 1)));
        }
        self.cuts = cuts;
        for (class, room) in classes.into_iter().zip(rooms) {
            let shape = self.shape_of_class(class);
            if let Layout::Class { fields, .. } = &mut self.forms.layouts[shape.0 as usize] {
                fields.extend(room.all.into_iter().map(|(ty, _)| (String::new(), ty)));
            }
        }
        // More can be in them now.
        self.shapes = self.objects.reach(self.checked, &self.forms.layouts);
    }

    /// The function with this number that goes on with a generator.
    pub(crate) fn step(&self, function: u32) -> Option<&Step> {
        self.steps.get(self.step_index(function)?)
    }

    pub(crate) fn step_index(&self, function: u32) -> Option<usize> {
        (function as usize).checked_sub(self.module() as usize + 1 + self.hooks.len())
    }

    /// Whether a function goes on with a generator or a coroutine.
    pub fn is_step(&self, function: u32) -> bool {
        self.step(function).is_some()
    }

    /// The function that goes on with this generator, if somebody keeps it.
    pub(crate) fn step_of(&self, generator: u32) -> &Step {
        self.steps.iter().find(|step| step.of == generator).expect("the checker noted all that are kept")
    }

    /// The function that somebody wrote for the one with this number.
    pub fn written(&self, function: u32) -> u32 {
        self.step(function).map_or(function, |step| step.of)
    }

    /// The functions that can go on with an object of this class. If the program never gets to
    /// where somebody asks, neither may those.
    fn steps_for(&self, class: u16, can_run: bool) -> impl Iterator<Item = &Step> {
        let family = self.checked.known.family(class).collect::<Vec<u16>>();
        let all = move || {
            self.steps.iter().filter({
                let family = family.clone();
                move |step| family.contains(&step.class)
            })
        };
        let is_used = can_run || all().any(|step| step.is_reachable);
        all().filter(move |step| step.is_reachable == is_used)
    }

    /// Whether the objects of a class are generators.
    pub(crate) fn is_kept(&self, class: u16) -> bool {
        self.checked.known.gives_items.contains_key(&class)
    }
}

impl<'c, 'a> Builder<'_, 'c, 'a> {
    /// Goes on with an object, up to the next `yield`. If this is only about what the code does, all of
    /// it runs at once.
    pub fn go_on_with(&mut self, step: &Step, object: Val, is_asked: bool) {
        let shape = self.program.shape_of_class(step.class);
        let (at, item) = (self.offset(shape, STATE), self.program.whole.signatures[step.function as usize].returns);
        let state = self.emit(Op::Get(object, at), Type::Int);
        let zero = self.int(0);
        let is_over = self.emit(Op::Compare(Order::Lt, state, zero), Type::Bool);
        let (over, go_on) = (self.new_block(), self.new_block());
        self.end(End::Branch(is_over, self.target(over), self.target(go_on)));
        self.start(over);
        // Whoever asked looks at the state and knows why there is nothing.
        let nothing = item.map(|ty| self.zero(ty));
        self.end(End::Return(nothing));
        self.start(go_on);
        let running = self.int(RUNNING);
        self.emit(Op::Set(object, at, running), Type::Nothing);
        let params = &self.program.whole.signatures[step.of as usize].params;
        let params = params.iter().zip(&step.places).map(|(&ty, &at)| self.emit(Op::Get(object, at), ty));
        let mut params: Vec<Val> = params.collect();
        let (last, start) = (self.block, self.new_block());
        self.end(End::Jump(self.target(start)));
        self.start(start);
        self.f.pauses.push((last, start));
        // An argument goes away with the code, even if somebody still has the object.
        for (param, &at) in params.iter_mut().zip(&step.places) {
            let ty = self.f.ty(*param);
            if self.can_be_open(ty) {
                let (value, nothing) = (self.emit(Op::Get(object, at), ty), self.zero(ty));
                self.emit(Op::Set(object, at, nothing), Type::Nothing);
                *param = self.release(value);
            }
        }

        self.enter_self(step.of, &params);
        self.enter_params(step.of, &params);
        self.scope.ends = Some(Join::default());
        let waits = self.program.checked.known.waits[&step.class];
        self.going = Some(Going { function: step.of, object, class: step.class, waits, is_asked });
        let consumer = Consumer {
            scope: Scope { function: step.of, ..Scope::default() },
            changes: self.anything(),
            ..Consumer::default()
        };
        let mut nobody = |_: &mut Builder<'_, 'c, 'a>, _: Val| unreachable!("it stops instead");
        self.take_turns(&mut [Turn { body: &mut nobody, consumer, state: None }], |b| b.all_of_generator(step.of));
        if self.reachable {
            let nothing = item.map(|ty| self.zero(ty));
            self.end(End::Return(nothing));
        }
    }

    /// Gives an item to whoever wanted one, and waits.
    pub(crate) fn stop(&mut self, item: Val) {
        if !self.reachable {
            return;
        }
        if self.going.is_some_and(|going| going.is_asked) {
            return self.forget_all(&self.anything());
        }
        // What this code handles is no business of anybody else.
        let handled = self.handled();
        for &object in handled.iter().rev() {
            self.routine(Routine::Handled, &[object], Type::Nothing);
        }
        let holds = self.has_guard();
        if holds {
            self.hold(true);
        }
        let (here, next) = (self.block, self.new_block());
        self.end(End::Return(self.f.returns.map(|_| item)));
        self.start_dead(next);
        self.f.pauses.push((here, next));
        self.forget_all(&self.anything());
        if holds {
            self.hold(false);
        }
        for &object in &handled {
            self.routine(Routine::Handle, &[object], Type::Nothing);
        }
    }

    /// Notes whether the object has something left to do, even if it never goes on.
    fn hold(&mut self, holds: bool) {
        let Going { object, class, .. } = self.going.expect("only an object can stop");
        let (shape, value) = (self.program.shape_of_class(class), self.constant(Constant::Bool(holds)));
        self.set_part(object, shape, HOLDS, value, false);
        let more = self.int(if holds { 1 } else { -1 });
        self.routine(Routine::Hold, &[more], Type::Nothing);
    }

    /// Stops a program at its end if generators still have something to do then.
    pub(crate) fn check_held(&mut self) {
        if self.program.steps.is_empty() || !self.program.catches() {
            return;
        }
        let (held, zero) = (self.routine(Routine::Held, &[], Type::Int), self.int(0));
        let is_done = self.compare_ints(Order::Le, held, zero);
        let text = self.text(HELD.into());
        self.emit(Op::Check(is_done, Failure::NotYet, Some(text)), Type::Nothing);
    }

    /// Whether the code of a coroutine asks for an exception that comes before it starts.
    pub(crate) fn looks_first(&mut self, object: Val, class: u16) -> Val {
        let (tree, calls) = (self.program.tree, &self.program.checked.calls);
        let asks = |of: u32| {
            calls.calls(of).iter().any(|&callee| {
                tree.functions[callee as usize].remarks.is_native && self.program.name(callee) == "CoroutineThrown"
            })
        };
        let steps = self.program.steps_for(class, self.can_run).filter(|step| asks(step.of));
        let steps: Vec<u32> = steps.map(|step| step.function).collect();
        let shape = self.program.shape_of_class(class);
        let mut looks = self.constant(Constant::Bool(false));
        for step in steps {
            let (which, number) = (self.get_part(object, shape, WHICH), self.int(step.into()));
            let is_it = self.compare_ints(Order::Eq, which, number);
            looks = self.emit(Op::Binary(Binary::Or, looks, is_it), Type::Bool);
        }
        looks
    }

    /// Says that a coroutine goes away before anybody waited for it.
    pub(crate) fn complain_about(&mut self, object: Val, class: u16) {
        let shape = self.program.shape_of_class(class);
        let which = self.get_part(object, shape, WHICH);
        let steps: Vec<(u32, u32)> =
            self.program.steps_for(class, self.can_run).map(|step| (step.function, step.of)).collect();
        for (step, of) in steps {
            let number = self.int(step.into());
            let is_other = self.compare_ints(Order::Ne, which, number);
            self.unless(is_other, |b| {
                let text = format!("RuntimeWarning: coroutine '{}' was never awaited", b.program.full_name(of));
                let text = b.literal_text(&text);
                b.routine(Routine::Complain, &[text], Type::Nothing);
            });
        }
    }

    /// The object that a call of a generator makes. Nothing of its code runs yet.
    pub fn keep_generator(&mut self, function: u32, values: &[Val]) -> Val {
        let step = self.program.step_of(function);
        let shape = self.program.shape_of_class(step.class);
        let number = self.int(shape.0.into());
        let args = self.list(&[number]);
        let ty = self.program.machine(Some(Ty::Class(step.class)));
        let object = self.emit(Op::Runtime(Routine::NewEmpty, args), ty);
        let which = self.int(step.function.into());
        self.emit(Op::Set(object, self.offset(shape, WHICH), which), Type::Nothing);
        for (&value, &at) in values.iter().zip(&step.places) {
            self.emit(Op::Set(object, at, value), Type::Nothing);
        }
        object
    }

    /// The next item of an object, and its state after that.
    pub(crate) fn next_kept(&mut self, object: Val, class: u16, asked: Asked) -> (Option<Val>, Val) {
        let shape = self.program.shape_of_class(class);
        let steps = self.program.steps_for(class, self.can_run).filter(|step| asked.can_be(step));
        let steps: Vec<u32> = steps.map(|step| step.function).collect();
        let Some(&first) = steps.first() else {
            // Nobody ever makes one.
            self.end(End::Never);
            let dead = self.new_block();
            self.start_dead(dead);
            self.reachable = false;
            return (None, self.int(FINISHED));
        };
        let returns = self.program.whole.signatures[first as usize].returns;
        let args = self.list(&[object]);
        let which = (steps.len() > 1).then(|| self.emit(Op::Get(object, self.offset(shape, WHICH)), Type::Int));
        let mut ends = vec![];
        for (index, &step) in steps.iter().enumerate() {
            let next = which.filter(|_| index + 1 < steps.len()).map(|which| {
                let number = self.int(step.into());
                let is_it = self.compare_ints(Order::Eq, which, number);
                let (here, next) = (self.new_block(), self.new_block());
                self.end(End::Branch(is_it, self.target(here), self.target(next)));
                self.start(here);
                next
            });
            let item = self.emit(Op::Call(step, args), returns.unwrap_or(Type::Nothing));
            if self.reachable {
                ends.push((self.block, returns.map(|_| item)));
            }
            next.inspect(|&next| self.start(next));
        }
        let item = if let [(_, item)] = ends[..] { item } else { self.join_ends(ends) };
        let mut changes = Mutations::default();
        self.add_changes_of_next(class, &mut changes);
        self.forget_all(&changes);
        (item, self.emit(Op::Get(object, self.offset(shape, STATE)), Type::Int))
    }

    /// `next(object)`, which ends with an exception if there is nothing left. That has what the
    /// object returned.
    pub fn next_kept_or_stop(&mut self, object: Val, class: u16) -> Val {
        let result = self.program.checked.known.waits[&class].result;
        let shape = self.program.shape_of_class(class);
        let before = (result != Ty::None).then(|| self.emit(Op::Get(object, self.offset(shape, STATE)), Type::Int));
        self.next_kept_or(object, class, Asked::Any, |b| {
            if let Some(before) = before {
                let zero = b.int(0);
                let was_over = b.compare_ints(Order::Lt, before, zero);
                b.unless(was_over, |b| b.stop_with_result(object, class, result));
            }
            let no = b.constant(Constant::Bool(false));
            b.check(no, Failure::NoNext);
            b.end(End::Never);
        })
    }

    fn stop_with_result(&mut self, object: Val, class: u16, ty: Ty) {
        let result = self.get_part(object, self.program.shape_of_class(class), RESULT);
        let (is_none, sure) = (self.is_none(result, true), self.program.checked.known.sure(ty));
        let stop = self.program.exception("StopIteration");
        self.unless(is_none, |b| {
            let Some(stop) = stop else { return };
            let result = b.fit(result, b.program.machine(Some(sure)));
            let error = b.exception_of(stop, &[(result, sure)]);
            b.raise_object(error);
        });
    }

    /// What a loop has to end if it ends early: an object that nobody else has, if that can have
    /// something left to do.
    pub(crate) fn owned(&self, source: &Source) -> Option<(Val, u16)> {
        let (object, class) = match *source {
            Source::Next { object, class, is_own: true } => (object, class),
            Source::Async { object, class, ref made_by } if !made_by.is_empty() => (object, class),
            _ => return None,
        };
        let ends = self.program.checked.known.classes[class as usize].method(Sym::LET_GO).is_some();
        let is_async = matches!(source, Source::Async { .. });
        (ends && (is_async || self.program.is_kept(class) && self.program.class_can_hold(class)))
            .then_some((object, class))
    }

    /// Ends objects that a loop had for itself.
    pub(crate) fn let_go(&mut self, objects: &[(Val, u16)]) {
        for &(object, class) in objects {
            if self.reachable {
                self.dispatch(class, Sym::LET_GO, object, &[]);
                self.forget_all(&self.anything());
            }
        }
    }

    /// Whether an expression calls a function that has a `yield`, so that nobody else has what it
    /// makes.
    pub(crate) fn makes_generator(&self, id: ExprId) -> bool {
        let program = self.program;
        let functions = program.called_by(id, |name| self.locals.resolve(&program.checked.scope, name));
        !functions.is_empty() && functions.iter().all(|&function| program.tree.functions[function as usize].yields)
    }

    /// Goes over all items of an object that is a generator.
    pub fn until_finished(
        &mut self,
        object: Val,
        class: u16,
        slots: &[u32],
        changes: &Mutations,
        body: Each<'_, 'c, 'a>,
    ) {
        let mut changes = changes.clone();
        self.add_changes_of_next(class, &mut changes);
        let mut over = Join::of(slots);
        self.forever(slots, &changes, &mut |b| {
            let item = b.next_kept_or(object, class, Asked::Any, |b| b.jump_to(&mut over));
            if b.reachable {
                body(b, item);
            }
        });
        self.meet(over);
    }

    /// The next item. `finished` is what happens if there is none.
    pub(crate) fn next_kept_or(
        &mut self,
        object: Val,
        class: u16,
        asked: Asked,
        finished: impl FnOnce(&mut Self),
    ) -> Val {
        let (item, state) = self.next_kept(object, class, asked);
        if self.reachable {
            let zero = self.int(0);
            let is_over = self.compare_ints(Order::Lt, state, zero);
            let (over, go_on) = (self.new_block(), self.new_block());
            self.end(End::Branch(is_over, self.target(over), self.target(go_on)));
            self.start(over);
            let mark = self.mark();
            if self.program.steps_for(class, self.can_run).any(|step| step.asks_itself) {
                let running = self.int(RUNNING);
                let is_free = self.compare_ints(Order::Ne, state, running);
                self.check(is_free, Failure::Running);
            }
            finished(self);
            self.go_back(mark);
            self.start(go_on);
        }
        item.unwrap_or_else(|| self.emit(Op::Null, Type::Text))
    }
}

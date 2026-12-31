//! Exceptions: where they go from the place that raises them, and what happens there.
//!
//! In a `try`, whatever can fail is followed by a test and a jump. If it is known which
//! exception that would be, the jump goes straight to the handler for it, and nobody makes an
//! object that nobody looks at. A function that is called from a `try` returns early instead
//! of stopping the program, and its caller tests for that. All other code stops right where
//! something fails, so it is exactly the same as in a program without exceptions.

use crate::build::{Builder, Join, Mutations, Scope, UNSET};
use crate::calls::Callee;
use crate::closures::Home;
use crate::generators::{Each, Turn};
use crate::kept::Asked;
use crate::managers::Managing;
use crate::text::Piece;
use crate::{Constant, Program};
use std::collections::HashMap;
use std::ops::Range;
use typhon_base::{Set, Source};
use typhon_check::{Member, Ty, Types, Use};
use typhon_ir::layout::exception;
use typhon_ir::*;
use typhon_syntax::{Arg, BinaryOp, Builtin, Conversion, Expr, ExprId, Name, StmtId, StmtKind, Sym};

/// What a program does with exceptions.
#[derive(Default)]
pub(crate) struct Errors {
    /// The classes that Python has built in and that failures can raise, by their name.
    classes: HashMap<&'static str, u16>,
    /// Whether anything that can run has a `try`.
    pub catches: bool,
    /// Whether the program asks where an exception came by, or what was handled before it. It can
    /// do that after the handler, for an exception that it had before.
    looks_back: bool,
    /// Whether any code that can run has a `raise`, or an `assert` with a message.
    pub raises: bool,
    /// The functions that have one themselves.
    pub tries: Vec<bool>,
    /// The functions that a `try` calls, directly or not. They pass exceptions on.
    pub passes: Vec<bool>,
    /// The classes of all objects that can ever exist.
    pub made: Set,
    /// Those of them that are exceptions, in order.
    thrown: Vec<u16>,
}

/// Something around this point that wants to know about exceptions.
pub struct Try {
    /// The ways to the code that finds out what to do with one.
    pub(crate) others: Join,
    pub(crate) kind: Kind,
    /// The frame of the code that it is in.
    frame: u32,
}

pub(crate) enum Kind {
    Handlers(Vec<Handler>),
    /// `finally`: its statements, and how many loops there were around it.
    Last {
        first: StmtId,
        end: StmtId,
        loops: usize,
    },
    /// The code that handles this exception.
    Handling(Val),
    /// Something that has to be put back in any case.
    Changed,
    /// A generator that waits while a loop does something with what it gave. If the loop
    /// ends there, the generator has to end too.
    Asleep(Box<Asleep>),
    /// The objects that a loop goes over and that nobody else has. If it ends early, they have to
    /// end too.
    Owned(Vec<(Val, u16)>),
    /// The block of a `with` whose manager is a generator. What is around that function comes
    /// before this one, and its own `try`s after that.
    Block(Box<Managing>),
}

/// A generator at one of its `yield`s.
pub struct Asleep {
    pub scope: Scope,
    pub place: Place,
    pub tries: Vec<Try>,
}

pub(crate) struct Handler {
    code: StmtId,
    classes: Vec<u16>,
    pub ways: Join,
    /// Whether its code can tell which exception it was.
    needs_object: bool,
}

/// Where an exception goes.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// Nowhere. The program stops.
    Stop,
    /// To one of the handlers of a `try` around this point.
    Handler(usize, usize),
    /// To the code of a `try` that finds out what to do.
    Other(usize),
    /// To the function that called this one.
    Return,
}

/// What there is to do before an exception can go on its way.
enum Raise {
    /// It is known to be this one, and a text can say more about it.
    Failure(Failure, Option<u32>),
    Object(Val),
    /// It is pending, but hasn't noted this place.
    Pending,
    /// The same, but all that there is of it is a note that something failed.
    Quiet,
    /// It has.
    Noted,
    /// It has noted all places up to the one that it reaches next.
    Told,
}

fn handled_by(tries: &[Try]) -> Vec<Val> {
    let handled = |around: &Try| if let Kind::Handling(object) = around.kind { Some(object) } else { None };
    tries.iter().filter_map(handled).collect()
}

impl Program<'_, '_> {
    /// Finds out whether anything that can run catches exceptions, and which classes those can
    /// have that the program doesn't raise itself.
    pub(crate) fn find_errors(&self) -> Errors {
        let tree = self.tree;
        let mut errors = Errors { made: self.checked.made.clone(), ..Errors::default() };
        let is_try = |id: StmtId| matches!(tree[id].kind, StmtKind::Try { .. });
        let exceptions = tree.functions.iter().take_while(|f| tree.prelude.has_exceptions && f.class == Some(0));
        errors.looks_back =
            exceptions.map(|f| tree.name(f.name)).any(|name| matches!(name, "__context__" | "__traceback__"));
        let functions = tree.functions.iter().map(|f| (f.body.0.0..f.body.1.0).map(StmtId).any(is_try));
        let in_module = self.module_statements().any(is_try) || tree.at_exit.is_some();
        errors.tries = functions.chain([in_module]).collect();
        errors.raises = self.module_statements().any(|id| tree[id].kind.can_raise())
            || self.reachable.iter().any(|&function| self.objects.raises(function));
        // An exception is also caught when its `__str__` fails while the program stops.
        let known = &self.checked.known;
        let text_of = |class: u16| known.classes[class as usize].method(Sym::STR);
        let is_open = known.place_of_open(tree).is_some();
        let is_told = |class: u16| {
            self.checked.made.has(class.into()) && (is_open || text_of(class) != text_of(Types::EXCEPTION))
        };
        // The runtime catches what the `__hash__` of a key raises, and says more about it.
        let hashes = self.checked.asked.iter().filter(|asked| asked.name == Sym::HASH);
        let hashes = hashes.flat_map(|asked| known.family(asked.class));
        let mut hashes = hashes.filter_map(|class| known.classes[class as usize].method(Sym::HASH));
        errors.catches = self.reachable.iter().any(|&function| errors.tries[function as usize])
            || self.reachable.iter().any(|&function| self.checked.stops.has(function))
            || tree.prelude.has_exceptions
                // A loop over an object ends with an exception.
                && (known.family(Types::EXCEPTION).any(is_told)
                    || self.checked.has_default
                    || hashes.any(|hash| self.reachable.contains(&hash) && self.objects.raises(hash))
                    || self.checked.iterators.values().any(|i| i.by.is_some_and(|by| !self.is_kept(by))));
        // The variables that an exception leaves behind go away with it.
        errors.catches |= self.ends;
        // Every call can fail then, also where nothing catches that.
        let counts = self.counts_for_limit();
        errors.catches |= counts;
        if !errors.catches {
            return errors;
        }
        // What the system says about files only matters to those who ask it.
        let asks = |f: &typhon_syntax::Function| {
            let routine = f.remarks.is_native.then(|| Routine::named(tree.name(f.name))).flatten();
            matches!(routine.map(Routine::raises), Some(Raises::Several(all)) if all.contains(&"OSError"))
        };
        let has_files = tree.functions[..tree.prelude.functions as usize].iter().any(asks);
        let has_objects = tree.classes.iter().any(|class| tree.name(class.name) == "UnsupportedOperation");
        let is_there = |f: &Failure| has_files && (has_objects || f.exception() != Some("UnsupportedOperation"));
        let can_be = |f: &&Failure| {
            let is_counted = **f != Failure::TooDeep || self.checked.counts_calls || counts;
            f.can_be_caught() && is_counted && (!f.is_about_files() || is_there(f))
        };
        for name in Failure::ALL.iter().filter(can_be).filter_map(|f| f.exception()) {
            let is_it = |c: &typhon_syntax::Class| tree.name(c.name) == name;
            let class = tree.classes[..tree.prelude.classes as usize].iter().position(is_it);
            let class = class.expect("the prelude has all exceptions that failures raise") as u16;
            errors.classes.insert(name, class);
            errors.made.insert(class.into());
        }
        errors.thrown = self.checked.known.family(Types::EXCEPTION).filter(|&c| errors.made.has(c.into())).collect();
        errors.thrown.sort_unstable();
        errors
    }

    /// Finds out which functions have to pass exceptions on. The hooks have to be known.
    pub(crate) fn find_passes(&self) -> Vec<bool> {
        let mut passes = vec![false; self.count() as usize];
        if !self.errors.catches {
            return passes;
        }
        if self.ends {
            passes.iter_mut().enumerate().for_each(|(function, passes)| *passes = function as u32 != self.module());
            return passes;
        }
        let mut open: Vec<u32> = vec![];
        for &function in self.reachable.iter().filter(|&&f| f <= self.module()) {
            let is_whole = function == self.module() && self.tree.at_exit.is_some();
            let calls = if is_whole { &self.checked.calls } else { &self.checked.tried };
            open.extend(calls.calls(function));
            if self.checked.stops.has(function) {
                open.extend(self.checked.calls.calls(function));
            }
        }
        // The runtime can ask for any of them in a `try`.
        for hooked in &self.hooks {
            passes[hooked.function as usize] = true;
            open.extend(self.methods_of(hooked));
        }
        while let Some(function) = open.pop() {
            if !std::mem::replace(&mut passes[function as usize], true) {
                open.extend(self.checked.calls.calls(function));
            }
        }
        self.steps.iter().for_each(|step| passes[step.function as usize] = passes[step.of as usize]);
        passes
    }

    /// The class of a built-in exception that a failure raises.
    pub fn exception(&self, name: &str) -> Option<u16> {
        self.errors.classes.get(name).copied()
    }

    /// The classes that an `except` waits for.
    pub fn handled_by(&self, code: StmtId) -> Vec<u16> {
        let StmtKind::Except { classes, .. } = self.tree[code].kind else { unreachable!("this is a handler") };
        classes.map_or(vec![Types::EXCEPTION], |classes| self.classes_of(&self.tree.handled(classes)))
    }

    /// One class, or several between parentheses.
    pub fn classes_in(&self, classes: ExprId) -> Vec<u16> {
        match self.tree[classes] {
            Expr::Tuple(items) => self.classes_of(&self.tree.items[items.range()]),
            _ => self.classes_of(&[classes]),
        }
    }

    fn classes_of(&self, names: &[ExprId]) -> Vec<u16> {
        let (tree, checked) = (self.tree, self.checked);
        let class_of = |&id: &ExprId| match tree[id] {
            Expr::Name(sym) => match checked.scope.get(sym) {
                Use::Class(class) => class,
                _ => unreachable!("the checker only allows classes"),
            },
            _ => unreachable!("the checker only allows names"),
        };
        names.iter().map(class_of).collect()
    }

    /// Whether the library makes the text of these errors, and passes it behind their arguments.
    fn has_own_text(&self, class: u16) -> bool {
        let name = self.tree.classes[class as usize].name.sym;
        matches!(name, Sym::UNICODE_DECODE_ERROR | Sym::UNICODE_ENCODE_ERROR | Sym::UNICODE_TRANSLATE_ERROR)
    }

    /// A `KeyError` shows its key like `repr`.
    fn is_key_error(&self, class: u16) -> bool {
        let classes = &self.tree.classes[..self.tree.prelude.classes as usize];
        let key_error = classes.iter().position(|c| c.name.sym == Sym::KEY_ERROR);
        key_error.is_some_and(|key_error| self.checked.known.is_below(class, key_error as u16))
    }

    /// Whether any code that can run has a `try`.
    pub(crate) fn catches(&self) -> bool {
        self.errors.catches
    }

    pub(crate) fn has_try(&self, function: u32) -> bool {
        self.errors.tries[function as usize]
    }

    /// Whether a function returns early if it fails, instead of stopping the program.
    pub(crate) fn passes(&self, function: u32) -> bool {
        self.errors.passes[function as usize]
    }
}

impl Handler {
    fn takes(&self, known: &Types, class: u16) -> bool {
        self.classes.iter().any(|&wanted| known.is_below(class, wanted))
    }
}

impl<'c, 'a> Builder<'_, 'c, 'a> {
    /// Adds an operation in a program that catches exceptions, with all the tests it needs.
    pub fn emit_tried(&mut self, op: Op, ty: Type) -> Val {
        let is_tried = self.way(None) != Way::Stop;
        if is_tried {
            match op {
                Op::Check(holds, failure, text) if failure.can_be_caught() => {
                    return self.check_tried(holds, failure, text);
                }
                Op::Binary(op, _, by) if self.f.ty(by) == Type::Int => self.check_right_side(op, by),
                Op::Unary(Unary::CheckedTruncate, value) => {
                    let is_number = self.emit(Op::Compare(Order::Eq, value, value), Type::Bool);
                    self.check(is_number, Failure::NanToInt);
                    let size = self.emit(Op::Unary(Unary::Absolute, value), Type::Float);
                    let infinity = self.emit(Op::Float(f64::INFINITY), Type::Float);
                    let is_finite = self.emit(Op::Compare(Order::Ne, size, infinity), Type::Bool);
                    self.check(is_finite, Failure::InfinityToInt);
                }
                _ => {}
            }
        }
        let counted = self.count_call(op);
        let v = self.add(op, ty);
        let raises = match op {
            Op::Call(callee, _) if self.program.errors.passes[callee as usize] => Raises::Anything,
            Op::Runtime(routine, _) if self.f.asks && routine.asks() && (is_tried || !routine.fails()) => {
                Raises::Anything
            }
            Op::Runtime(routine, _) if is_tried => routine.raises(),
            Op::Unary(Unary::IntToFloat, a) if is_tried && self.known_int(a).is_none() => Raises::One("OverflowError"),
            Op::Binary(Binary::Ratio, ..) if is_tried => Raises::One("OverflowError"),
            _ => Raises::Nothing,
        };
        let way = match raises {
            Raises::Nothing => {
                self.end_call(counted);
                return v;
            }
            Raises::One(name) => self.way(self.program.exception(name)),
            Raises::Several(_) | Raises::Anything => self.way(None),
        };
        if way == Way::Stop && raises != Raises::Anything {
            // It stops the program by itself.
            self.end_call(counted);
            return v;
        }
        let failed = self.add(Op::Failed(v), Type::Bool);
        self.end_call(counted);
        if way == Way::Stop {
            let works = self.add(Op::Unary(Unary::Not, failed), Type::Bool);
            self.add(Op::Check(works, Failure::Raised, None), Type::Nothing);
            return v;
        }
        let (wrong, go_on) = (self.new_block(), self.new_block());
        self.end(End::Branch(failed, self.target(wrong), self.target(go_on)));
        self.start(wrong);
        let quiet = |args| self.f.op(*self.f.list(args).last().expect("it has some")) == Op::Int(1);
        let is_quiet = matches!(op, Op::Runtime(Routine::TextToInt | Routine::TextToFloat, args) if quiet(args));
        self.go(way, if is_quiet { Raise::Quiet } else { Raise::Pending });
        self.start(go_on);
        v
    }

    fn check_tried(&mut self, holds: Val, failure: Failure, text: Option<u32>) -> Val {
        let way = self.way(failure.exception().and_then(|name| self.program.exception(name)));
        // One that always works goes away later. Until then, it says that others do too.
        if way == Way::Stop || self.f.op(holds) == Op::Bool(true) {
            return self.add(Op::Check(holds, failure, text), Type::Nothing);
        }
        let (wrong, go_on) = (self.new_block(), self.new_block());
        self.end(End::Branch(holds, self.target(go_on), self.target(wrong)));
        self.start(wrong);
        self.go(way, Raise::Failure(failure, text));
        self.start(go_on);
        holds
    }

    /// Operations of the processor can't return early, so they only run if they work.
    fn check_right_side(&mut self, op: Binary, by: Val) {
        let known = self.known_int(by);
        match op {
            Binary::CheckedShl | Binary::CheckedShr if known.is_some_and(|by| by >= 0) => {}
            Binary::FloorDiv | Binary::CheckedFloorDiv | Binary::Mod | Binary::Ratio | Binary::Quotient
                if known.is_some_and(|by| by != 0) => {}
            Binary::FloorDiv | Binary::CheckedFloorDiv | Binary::Mod | Binary::Ratio | Binary::Quotient => {
                self.not_zero(by, Failure::DivideByZero);
            }
            Binary::CheckedShl | Binary::CheckedShr => {
                let zero = self.int(0);
                let holds = self.compare_ints(Order::Ge, by, zero);
                self.check(holds, Failure::NegativeShift);
            }
            _ => {}
        }
    }

    /// Stops with the exception of a failure, but with another text.
    pub fn check_saying(&mut self, holds: Val, failure: Failure, text: &str) {
        let text = self.text(text.to_string());
        self.emit(Op::Check(holds, failure, Some(text)), Type::Nothing);
    }

    pub fn not_zero(&mut self, number: Val, failure: Failure) {
        if self.known_int(number).is_some_and(|number| number != 0) {
            return self.works(failure);
        }
        let zero = self.int(0);
        let holds = self.compare_ints(Order::Ne, number, zero);
        self.check(holds, failure);
    }

    /// Notes that a check isn't needed here. If the same code is there more than once, others
    /// can need it, and then the code isn't always wrong.
    pub fn works(&mut self, failure: Failure) {
        let holds = self.constant(Constant::Bool(true));
        self.check(holds, failure);
    }

    /// Empties a new list that isn't filled right away. If an exception comes in between, what
    /// is there so far goes away along with the rest.
    pub fn clean(&mut self, list: Val) {
        let Type::Ref(shape) = self.f.ty(list) else { unreachable!("this is a list") };
        let errors = &self.program.errors;
        if let Layout::List(item) | Layout::Row(item) = self.program.layouts()[shape.0 as usize]
            && self.holds_objects(item)
            && (errors.catches || errors.raises)
        {
            self.routine(Routine::Clean, &[list], Type::Nothing);
        }
    }

    /// Where an exception from here goes, if it is one of this very class or could be any.
    fn way(&self, class: Option<u16>) -> Way {
        self.way_out_of(self.tries.len(), class)
    }

    /// Whether every exception here ends the program.
    pub fn can_only_stop(&self) -> bool {
        self.way(None) == Way::Stop
    }

    /// The same from outside of all `try`s but the first `left`.
    fn way_out_of(&self, left: usize, class: Option<u16>) -> Way {
        for (index, around) in self.tries[..left].iter().enumerate().rev() {
            match (&around.kind, class) {
                (Kind::Handlers(handlers), Some(class)) => {
                    let takes = |handler: &Handler| handler.takes(&self.program.checked.known, class);
                    if let Some(handler) = handlers.iter().position(takes) {
                        return Way::Handler(index, handler);
                    }
                }
                (Kind::Handlers(_), None) | (Kind::Last { .. } | Kind::Asleep(_) | Kind::Owned(_), _) => {
                    return Way::Other(index);
                }
                (Kind::Handling(_) | Kind::Changed, _) => {
                    let is_wanted =
                        |around: &Try| !matches!(around.kind, Kind::Handling(_) | Kind::Changed | Kind::Block(_));
                    let goes_on = self.passes || self.tries[..index].iter().any(is_wanted);
                    return if goes_on { Way::Other(index) } else { Way::Stop };
                }
                (Kind::Block(_), _) => {}
            }
        }
        if self.passes { Way::Return } else { Way::Stop }
    }

    /// Goes to the handler of a built-in exception, if there is one that doesn't look at it.
    /// Then nothing has to be told.
    pub fn is_handled_quietly(&mut self, name: &str) -> bool {
        let way = self.way(self.program.exception(name));
        let Way::Handler(index, handler) = way else { return false };
        let is_quiet = !self.handlers(index)[handler].needs_object;
        if is_quiet && self.reachable {
            self.go(way, Raise::Noted);
        }
        is_quiet
    }

    /// Whether `raise value` leads to a handler around it.
    pub fn is_caught_here(&mut self, value: Option<ExprId>) -> bool {
        let class = value.map(|value| self.program.checked.ty(value));
        let Some(Ty::Class(class) | Ty::Type(class)) = class else { return false };
        matches!(self.way(Some(class)), Way::Handler(..))
    }

    /// 1 if the handler for this built-in exception doesn't look at it, so a routine that raises it
    /// doesn't have to say anything about it, or else 0.
    pub fn fails_unseen(&mut self, name: &str) -> Val {
        let way = self.way(self.program.exception(name));
        let is_quiet = matches!(way, Way::Handler(index, handler) if !self.handlers(index)[handler].needs_object);
        self.int(is_quiet as i64)
    }

    /// Sends an exception on its way. The current block ends with that.
    fn go(&mut self, way: Way, raise: Raise) {
        let is_wanted = match way {
            Way::Handler(index, handler) => self.handlers(index)[handler].needs_object,
            _ => true,
        };
        // Whoever catches it sees the calls up to its own function. The others only come after
        // that if it goes on.
        let last = self.last_frame(way);
        let place = match raise {
            Raise::Told => None,
            Raise::Noted if self.place.frame == last => None,
            Raise::Noted => self.f.frames[self.place.frame as usize].called,
            _ => Some(self.place),
        };
        let place = place.map_or(self.place, |place| self.up_to(place, last));
        let here = std::mem::replace(&mut self.place, place);
        match raise {
            Raise::Failure(failure, text) if is_wanted => {
                let number = self.int(failure as i64);
                let text = self.add(text.map_or(Op::Null, Op::Text), Type::Text);
                self.routine(Routine::Fail, &[number, text], Type::Nothing);
            }
            Raise::Object(object) if is_wanted => _ = self.routine(Routine::Throw, &[object], Type::Nothing),
            Raise::Pending => {
                let routine = if is_wanted { Routine::Note } else { Routine::Forget };
                self.routine(routine, &[], Type::Nothing);
            }
            Raise::Quiet => _ = self.routine(Routine::ForgetNote, &[], Type::Nothing),
            Raise::Noted if is_wanted && here.frame != last => {
                self.routine(Routine::Note, &[], Type::Nothing);
            }
            Raise::Failure(..) | Raise::Object(_) | Raise::Noted | Raise::Told => {}
        }
        if let (true, Way::Handler(index, _) | Way::Other(index)) = (is_wanted, way) {
            self.note_yields(index);
        }
        if is_wanted && self.program.ends {
            self.leave_functions(way);
        }
        self.place = here;
        match way {
            Way::Stop => {
                let no = self.add(Op::Bool(false), Type::Bool);
                self.add(Op::Check(no, Failure::Passed, None), Type::Nothing);
                self.end(End::Never);
            }
            Way::Return => {
                let nothing = self.f.returns.map(|ty| self.zero(ty));
                self.end(End::Return(nothing));
            }
            Way::Other(index) => {
                let mut join = std::mem::take(&mut self.tries[index].others);
                self.jump_to(&mut join);
                self.tries[index].others = join;
            }
            Way::Handler(index, handler) => {
                let mut join = std::mem::take(&mut self.handlers(index)[handler].ways);
                self.jump_to(&mut join);
                self.handlers(index)[handler].ways = join;
            }
        }
    }

    /// Leaves behind what the functions have in their variables that an exception leaves. More than
    /// one is here if this is the code of a generator that a loop goes over.
    fn leave_functions(&mut self, way: Way) {
        let reached = match way {
            Way::Stop => return,
            Way::Return => 0,
            Way::Handler(index, _) | Way::Other(index) => index + 1,
        };
        let left = self.turns.partition_point(|turn| turn.consumer.tries < reached)..self.turns.len();
        for index in left.clone().rev() {
            self.leave_behind();
            std::mem::swap(&mut self.scope, &mut self.turns[index].consumer.scope);
        }
        if way == Way::Return {
            self.leave_behind();
        }
        left.for_each(|index| std::mem::swap(&mut self.scope, &mut self.turns[index].consumer.scope));
    }

    /// Notes each `yield` where an exception comes out of a block on its way to a `try`.
    fn note_yields(&mut self, index: usize) {
        for around in (index + 1..self.tries.len()).rev() {
            if let Kind::Block(block) = &self.tries[around].kind
                && block.outer <= index
            {
                self.place = self.up_to(block.place, block.place.frame);
                self.routine(Routine::Note, &[], Type::Nothing);
                self.routine(Routine::Entered, &[], Type::Nothing);
            }
        }
    }

    /// The frame of the code that an exception reaches.
    fn last_frame(&self, way: Way) -> u32 {
        match way {
            // A generator that waits only cleans up.
            Way::Other(index) if matches!(self.tries[index].kind, Kind::Asleep(_) | Kind::Owned(_)) => {
                self.last_frame(self.way_out_of(index, None))
            }
            Way::Handler(index, _) | Way::Other(index) => {
                let mut last = self.tries[index].frame;
                // The block of a `with` isn't inside of the function that manages it.
                while !self.is_inside(last) {
                    last = self.f.frames[last as usize].called.map_or(0, |place| place.frame);
                }
                last
            }
            Way::Stop | Way::Return => 0,
        }
    }

    /// Whether this point is in code that was put in place of a call from this frame, or in it.
    fn is_inside(&self, frame: u32) -> bool {
        let mut own = self.place.frame;
        while own != frame {
            let Some(called) = self.f.frames[own as usize].called else { return false };
            own = called.frame;
        }
        true
    }

    /// A place whose frames end with `last`, even if that was put in place of a call.
    fn up_to(&mut self, place: Place, last: u32) -> Place {
        if self.f.frames[last as usize].called.is_none() {
            return place;
        }
        let Frame { function, called: whole, .. } = self.f.frames[place.frame as usize];
        let called = whole.filter(|_| place.frame != last).map(|called| self.up_to(called, last));
        let untold = whole.filter(|_| called.is_none());
        self.f.frames.push(Frame { function, called, untold });
        Place { frame: self.f.frames.len() as u32 - 1, ..place }
    }

    fn enter_try(&mut self, others: Join, kind: Kind) {
        self.tries.push(Try { others, kind, frame: self.place.frame });
    }

    fn handlers(&mut self, index: usize) -> &mut [Handler] {
        match &mut self.tries[index].kind {
            Kind::Handlers(handlers) => handlers,
            _ => unreachable!("only handlers were found there"),
        }
    }

    /// An exception that noted this place goes to whatever is around this point.
    pub(crate) fn pass_on(&mut self) {
        if self.reachable {
            self.pass_out_of(self.turns.len());
        }
    }

    /// The same, for an exception that has noted all places up to the function that has the
    /// first of these `turns`. If that function manages a `with`, the exception can be one from
    /// the block. Then it isn't part of the calls that led to it.
    fn pass_out_of(&mut self, turns: usize) {
        let way = self.way(None);
        let reached = if let Way::Handler(index, _) | Way::Other(index) = way { index + 1 } else { 0 };
        let manages = |turn: &Turn| turn.state.filter(|_| reached <= turn.consumer.tries);
        let around = self.turns[..turns].iter().enumerate().rev().find_map(|(i, turn)| Some((i, manages(turn)?)));
        let Some((index, state)) = around else {
            return self.go(way, Raise::Noted);
        };
        if self.can_be_from_block(state) {
            let is_from_block = self.routine(Routine::Left, &[], Type::Bool);
            let (yes, no) = (self.new_block(), self.new_block());
            self.end(End::Branch(is_from_block, self.target(yes), self.target(no)));
            self.start(yes);
            let place = std::mem::replace(&mut self.place, self.turns[index].consumer.place);
            self.pass_out_of(index);
            self.place = place;
            self.start(no);
        }
        self.go(way, Raise::Noted);
    }

    /// `try` with its handlers, its `else` and its `finally`, from where each of them starts.
    pub fn try_statement(&mut self, body: StmtId, [handlers, other, last, end]: [StmtId; 4]) {
        let tree = self.program.tree;
        let slots = self.set_in(body, end);
        let join = || Join { slots: slots.clone(), jumps: vec![] };
        let mut after = join();
        // From here on, not even a `finally` is left.
        let mut after_all = join();
        if last != end {
            let kind = Kind::Last { first: last, end, loops: self.loops.len() };
            self.enter_try(join(), kind);
        }
        if handlers == other {
            self.statements(body, handlers);
            self.jump_to(&mut after);
        } else {
            let all = tree.block(handlers, other).map(|code| self.handler(code, join())).collect();
            self.enter_try(join(), Kind::Handlers(all));
            self.statements(body, handlers);
            let Some(Try { others, kind: Kind::Handlers(mut all), .. }) = self.tries.pop() else {
                unreachable!("pushed above")
            };
            if self.reachable {
                self.statements(other, last);
            }
            self.jump_to(&mut after);
            self.meet(others);
            self.choose_handler(&mut all);
            for handler in all {
                self.meet(handler.ways);
                if self.reachable {
                    self.at(tree.stmt_span(handler.code), |b| b.handle(handler.code, handler.needs_object, &mut after));
                }
            }
        }
        if last != end {
            let others = self.tries.pop().expect("pushed above").others;
            self.meet(others);
            if self.reachable {
                match tree[last].kind {
                    StmtKind::Leave { error, raised, .. } => self.leave_manager(error, raised, &mut after_all),
                    _ => self.last_and_on(last, end, &slots),
                }
            }
        }
        self.meet(after);
        if self.reachable {
            self.statements(last, end);
        }
        if !after_all.jumps.is_empty() {
            self.jump_to(&mut after_all);
            self.meet(after_all);
        }
    }

    fn handler(&self, code: StmtId, ways: Join) -> Handler {
        let tree = self.program.tree;
        let StmtKind::Except { name, .. } = tree[code].kind else { unreachable!("only handlers come after the body") };
        let (exprs, stmts) = self.inside(code);
        let is_read =
            |name: Name| tree.exprs[exprs.clone()].iter().any(|e| matches!(e, Expr::Name(sym) if *sym == name.sym));
        let needs_object = name.is_some_and(is_read) || self.can_raise(exprs.clone(), stmts) || self.program.ends;
        let needs_object = needs_object || self.program.errors.looks_back;
        Handler { code, classes: self.program.handled_by(code), ways, needs_object }
    }

    /// The expressions and the statements in a handler.
    fn inside(&self, code: StmtId) -> (Range<usize>, Range<u32>) {
        let (first, end) = (StmtId(code.0 + 1), self.program.tree[code].end);
        let from = self.program.tree.first_expression(first);
        (self.program.tree.expressions(from, first, end), first.0..end.0)
    }

    /// Finds out which handler takes the pending exception. Each of them only wants to be told
    /// if it can tell the difference.
    pub(crate) fn choose_handler(&mut self, handlers: &mut [Handler]) {
        if !self.reachable {
            return;
        }
        let (known, thrown) = (&self.program.checked.known, &self.program.errors.thrown);
        // What each handler gets, by its place in `thrown`. The first one that takes it is it.
        let mut caught: Vec<(usize, usize)> = vec![];
        for (index, handler) in handlers.iter().enumerate() {
            let classes = handler.classes.iter().flat_map(|&class| known.family(class));
            caught.extend(classes.filter_map(|class| Some((thrown.binary_search(&class).ok()?, index))));
        }
        caught.sort_unstable();
        caught.dedup_by_key(|one| one.0);
        // The handler of each shape. The last number stands for none of them.
        let nobody = handlers.len();
        let shape = |place: usize| self.program.shape_of_class(thrown[place]).0;
        let mut stretches: Vec<(u16, u16, usize)> = vec![];
        let mut next = 0;
        for (place, index) in caught {
            if next < place {
                stretches.push((shape(next), shape(place - 1), nobody));
            }
            match stretches.last_mut() {
                Some(last) if last.2 == index => last.1 = shape(place),
                _ => stretches.push((shape(place), shape(place), index)),
            }
            next = place + 1;
        }
        if next < thrown.len() {
            stretches.push((shape(next), shape(thrown.len() - 1), nobody));
        }
        if stretches.is_empty() {
            return self.pass_on();
        }
        let blocks: Vec<Block> = (0..=nobody).map(|_| self.new_block()).collect();
        let shape = match stretches[..] {
            [_] => self.int(0),
            _ => self.routine(Routine::Raised, &[], Type::Int),
        };
        self.search(shape, &stretches, &blocks);
        let has_ways = |index: &usize| stretches.iter().any(|stretch| stretch.2 == *index);
        for index in (0..=nobody).filter(has_ways) {
            self.start(blocks[index]);
            match handlers.get_mut(index) {
                Some(handler) => {
                    if !handler.needs_object {
                        self.routine(Routine::Forget, &[], Type::Nothing);
                    }
                    self.jump_to(&mut handler.ways);
                }
                None => self.pass_on(),
            }
        }
    }

    /// The code of a handler. If that needs to know the exception, it is still pending.
    fn handle(&mut self, code: StmtId, needs_object: bool, after: &mut Join) {
        let tree = self.program.tree;
        let StmtKind::Except { name, .. } = tree[code].kind else { unreachable!("this is a handler") };
        let (first, end) = (StmtId(code.0 + 1), tree[code].end);
        if !needs_object {
            self.statements(first, end);
            return self.jump_to(after);
        }
        let object_type = self.program.machine(Some(Ty::Class(Types::EXCEPTION)));
        let object = self.routine(Routine::Catch, &[], object_type);
        if let Some(name) = name {
            self.write_variable(name, object);
        }
        let leaves_name = |b: &mut Self| {
            // It doesn't exist any more after this.
            if let Some(name) = name.filter(|_| b.reachable)
                && let Some(nothing) = b.without_value(name)
            {
                return b.keep_in_variable(name, nothing);
            }
            match name.map(|name| b.home(name.sym)) {
                Some(Home::Slot(slot)) => {
                    let is_kept = b.reachable && b.can_be_open(object_type);
                    let nothing = if is_kept { b.zero(object_type) } else { UNSET };
                    b.set(slot, nothing);
                }
                Some(Home::Cell { slot, class, .. }) if b.reachable => b.empty_cell(slot, class),
                Some(Home::Module(_)) if b.reachable && b.program.ends => {
                    let nothing = b.zero(object_type);
                    b.keep_in_variable(name.expect("it has a place"), nothing);
                }
                _ => {}
            }
        };
        let (exprs, stmts) = self.inside(code);
        if !self.can_raise(exprs, stmts) && !self.program.ends {
            self.statements(first, end);
            leaves_name(self);
            return self.jump_to(after);
        }
        let slots = after.slots.clone();
        self.handling(object, &slots, |b| b.statements(first, end));
        leaves_name(self);
        self.jump_to(after);
    }

    /// Runs code that handles an exception. Another one from there remembers this one.
    fn handling(&mut self, object: Val, slots: &[u32], code: impl FnOnce(&mut Self)) {
        self.routine(Routine::Handle, &[object], Type::Nothing);
        let others = Join { slots: slots.to_vec(), jumps: vec![] };
        self.enter_try(others, Kind::Handling(object));
        code(self);
        let Try { others, .. } = self.tries.pop().expect("pushed above");
        // First the way out that goes on after it.
        let mut done = Join { slots: slots.to_vec(), jumps: vec![] };
        if self.reachable {
            self.handled_whole(object);
            self.jump_to(&mut done);
        }
        self.meet(others);
        if self.reachable {
            self.handled_whole(object);
            self.pass_on();
        }
        self.meet(done);
    }

    /// The end of the code that handles an exception. Until here, it keeps what the functions had
    /// that it left.
    fn handled_whole(&mut self, object: Val) {
        if self.program.ends {
            self.routine(Routine::KeepOpen, &[object], Type::Nothing);
        }
        self.routine(Routine::Handled, &[object], Type::Nothing);
    }

    /// Runs code while something is changed that `back` puts back, also if an exception comes
    /// out of it that somebody catches. The code can't set any variables.
    pub fn while_changed(&mut self, code: impl FnOnce(&mut Self), back: impl Fn(&mut Self) -> Val) -> Val {
        self.enter_try(Join::of(&[]), Kind::Changed);
        code(self);
        let Try { others, .. } = self.tries.pop().expect("pushed above");
        let mut next = Join::of(&[]);
        self.jump_to(&mut next);
        let mark = self.mark();
        self.meet(others);
        if self.reachable {
            back(self);
            self.pass_on();
        }
        self.go_back(mark);
        self.meet(next);
        back(self)
    }

    /// Runs code of the program that nobody waits for. An exception from there is only printed.
    pub fn ignoring(&mut self, title: &str, code: impl FnOnce(&mut Self)) {
        self.enter_try(Join::of(&[]), Kind::Changed);
        code(self);
        let Try { others, .. } = self.tries.pop().expect("pushed above");
        let mut next = Join::of(&[]);
        self.jump_to(&mut next);
        let mark = self.mark();
        self.meet(others);
        if self.reachable {
            let ty = self.program.machine(Some(Ty::Class(Types::EXCEPTION)));
            let error = self.routine(Routine::Catch, &[], ty);
            let trace = self.routine(Routine::ErrorTrace, &[error], Type::Text);
            let title = self.literal_text(title);
            let text = self.routine(Routine::TextAdd, &[title, trace], Type::Text);
            self.routine(Routine::Complain, &[text], Type::Nothing);
            self.jump_to(&mut next);
        }
        self.go_back(mark);
        self.meet(next);
    }

    /// The statements of a `finally` for a pending exception, which goes on after them.
    fn last_and_on(&mut self, first: StmtId, end: StmtId, slots: &[u32]) {
        let object = self.routine(Routine::Catch, &[], self.program.machine(Some(Ty::Class(Types::EXCEPTION))));
        self.handling(object, slots, |b| b.statements(first, end));
        if self.reachable {
            self.routine(Routine::Again, &[object], Type::Nothing);
            self.pass_on();
        }
    }

    /// The end of a `with` for a pending exception. The manager can say that it is dealt with.
    fn leave_manager(&mut self, error: Name, raised: ExprId, after: &mut Join) {
        let ty = self.program.checked.ty(raised);
        let object = self.routine(Routine::Catch, &[], self.program.machine(Some(Ty::Class(Types::EXCEPTION))));
        self.write_variable(error, object);
        let slots = after.slots.clone();
        let mut is_done = None;
        self.handling(object, &slots, |b| match ty {
            Ty::None => b.effect(raised),
            _ => is_done = Some(b.truth(raised)),
        });
        if let Some(is_done) = is_done.filter(|_| self.reachable) {
            let (yes, no) = (self.new_block(), self.new_block());
            self.end(End::Branch(is_done, self.target(yes), self.target(no)));
            self.start(yes);
            self.jump_to(after);
            self.start(no);
        }
        if self.reachable {
            self.routine(Routine::Again, &[object], Type::Nothing);
            self.pass_on();
        }
    }

    /// Whether something around this point has to run if the code never goes on from here.
    pub(crate) fn has_guard(&self) -> bool {
        self.tries.iter().any(|around| self.is_guard(around))
    }

    fn is_guard(&self, around: &Try) -> bool {
        match &around.kind {
            Kind::Handlers(handlers) => {
                let (known, exit) = (&self.program.checked.known, self.built_in(Sym::GENERATOR_EXIT));
                handlers.iter().any(|handler| handler.takes(known, exit))
            }
            Kind::Last { first, .. } => !self.only_closes(*first),
            Kind::Asleep(generator) => generator.tries.iter().any(|around| self.is_guard(around)),
            Kind::Changed | Kind::Block(_) | Kind::Owned(_) => true,
            Kind::Handling(_) => false,
        }
    }

    /// Whether this is the end of a `with` for a file, which is closed anyway when it goes away.
    fn only_closes(&self, last: StmtId) -> bool {
        let tree = self.program.tree;
        let StmtKind::Leave { left, .. } = tree[last].kind else { return false };
        let Expr::Method { args, .. } = tree[left] else { return false };
        let Ty::Class(class) = self.program.checked.ty(tree.args[args.start as usize].value) else { return false };
        let exit = self.program.checked.known.classes[class as usize].method(Sym::EXIT);
        exit.is_some_and(|exit| tree.functions[exit as usize].file as usize == Source::IO)
    }

    /// Does what the `try`s around this point want before the code leaves all of them except
    /// for the first `left`.
    pub fn leave_tries(&mut self, left: usize) {
        self.leave(left, false);
    }

    /// The same. If a generator ends because nobody wants more of it, that is an exception for
    /// each `with` in it.
    fn leave(&mut self, left: usize, is_closing: bool) {
        let mut open = vec![];
        while self.tries.len() > left && self.reachable {
            let mut around = self.tries.pop().expect("there is one more");
            match &mut around.kind {
                // Code can only leave a `Changed` with an exception, as it is part of a value.
                Kind::Handlers(_) | Kind::Changed => {}
                // For a generator that waits, this was done already.
                Kind::Handling(_) if is_closing => {}
                &mut Kind::Handling(object) => self.handled_whole(object),
                &mut Kind::Last { first, end, loops } => {
                    let inner = self.loops.split_off(loops);
                    match self.program.tree[first].kind {
                        StmtKind::Leave { error, raised, .. } if is_closing => {
                            let object = self.construct(ExprId::PLACEHOLDER, self.built_in(Sym::GENERATOR_EXIT), &[]);
                            self.write_variable(error, object);
                            self.effect(raised);
                        }
                        _ => self.statements(first, end),
                    }
                    self.loops.extend(inner);
                }
                Kind::Asleep(generator) => self.close(generator),
                Kind::Owned(objects) => self.let_go(objects),
                Kind::Block(_) => unreachable!("the function around it ends first"),
            }
            open.push(around);
        }
        self.tries.extend(open.into_iter().rev());
    }

    /// A class that the prelude has.
    fn built_in(&self, name: Sym) -> u16 {
        match self.program.checked.scope.get(name) {
            Use::Class(class) => class,
            _ => unreachable!("a program that needs this has the prelude"),
        }
    }

    pub fn enter_block(&mut self, block: Managing) {
        self.enter_try(Join::default(), Kind::Block(Box::new(block)));
    }

    pub fn leave_block(&mut self) -> Managing {
        let Some(Try { kind: Kind::Block(block), .. }) = self.tries.pop() else { unreachable!("it was entered") };
        *block
    }

    /// The innermost block of a `with` for a generator, inside of the `try`s from `left` on.
    pub fn block_around(&self, left: usize) -> Option<usize> {
        let is_block = |around: &Try| matches!(around.kind, Kind::Block(_));
        self.tries[left..].iter().rposition(is_block).map(|index| left + index)
    }

    pub fn block_at(&mut self, index: usize) -> &mut Managing {
        match &mut self.tries[index].kind {
            Kind::Block(block) => block,
            _ => unreachable!("it was found there"),
        }
    }

    /// The exceptions that the code at this point handles, the innermost last.
    pub fn handled(&self) -> Vec<Val> {
        handled_by(&self.tries)
    }

    /// Raises a built-in exception with a value that can look different until somebody asks for the
    /// text. Returns false if the text can be made right away.
    pub fn raise_open(&mut self, name: &str, given: (Val, Ty)) -> bool {
        let class = self.program.exception(name).filter(|&class| self.open_place(class, &[given]).is_some());
        if let Some(class) = class {
            let object = self.exception_of(class, &[given]);
            self.go(self.way(Some(class)), Raise::Object(object));
        }
        class.is_some()
    }

    /// Raises an exception that somebody else made.
    pub fn raise_object(&mut self, object: Val) {
        self.go(self.way(None), Raise::Object(object));
    }

    /// Runs what a loop does with a value from a generator, while that waits at its `yield`.
    pub fn asleep(&mut self, own: Asleep, slots: &[u32], body: impl FnOnce(&mut Self)) -> Asleep {
        // What it handles is no business of the loop.
        let handled = handled_by(&own.tries);
        for &object in handled.iter().rev() {
            self.routine(Routine::Handled, &[object], Type::Nothing);
        }
        let wants_to_know = |around: &Try| matches!(around.kind, Kind::Last { .. } | Kind::Asleep(_));
        let own = if own.tries.iter().any(wants_to_know) || self.program.keeps_ending(own.scope.function) {
            self.enter_try(Join::of(slots), Kind::Asleep(Box::new(own)));
            body(self);
            let Some(Try { others, kind: Kind::Asleep(mut own), .. }) = self.tries.pop() else {
                unreachable!("pushed above")
            };
            self.end_with_loop(others, slots, |b| b.close(&mut own));
            *own
        } else {
            body(self);
            own
        };
        if self.reachable {
            for &object in &handled {
                self.routine(Routine::Handle, &[object], Type::Nothing);
            }
        }
        own
    }

    /// Runs a loop over objects that nobody else has, and ends them if it ends early.
    pub(crate) fn owning(&mut self, objects: Vec<(Val, u16)>, slots: &[u32], code: impl FnOnce(&mut Self)) {
        if objects.is_empty() {
            return code(self);
        }
        self.enter_try(Join::of(slots), Kind::Owned(objects));
        code(self);
        let Some(Try { others, kind: Kind::Owned(objects), .. }) = self.tries.pop() else {
            unreachable!("pushed above")
        };
        self.end_with_loop(others, slots, |b| b.let_go(&objects));
        if self.reachable && objects.len() > 1 {
            self.let_go(&objects);
        }
    }

    /// An exception on its way out of a loop ends what gives the items first.
    fn end_with_loop(&mut self, others: Join, slots: &[u32], ends: impl FnOnce(&mut Self)) {
        let mut next = Join::of(slots);
        self.jump_to(&mut next);
        let mark = self.mark();
        self.meet(others);
        if self.reachable {
            let ty = self.program.machine(Some(Ty::Class(Types::EXCEPTION)));
            let object = self.routine(Routine::Catch, &[], ty);
            ends(self);
            if self.reachable {
                self.routine(Routine::Again, &[object], Type::Nothing);
                self.go(self.way(None), Raise::Told);
            }
        }
        self.go_back(mark);
        self.meet(next);
    }

    /// Does what the `try`s in a generator want before it ends at a `yield`.
    fn close(&mut self, generator: &mut Asleep) {
        let trade = |b: &mut Self, generator: &mut Asleep| {
            std::mem::swap(&mut b.scope, &mut generator.scope);
            std::mem::swap(&mut b.place, &mut generator.place);
            b.re_enter();
        };
        trade(self, generator);
        let left = self.tries.len();
        self.tries.append(&mut generator.tries);
        self.leave(left, true);
        if self.reachable {
            self.keep_all_open();
        }
        generator.tries = self.tries.split_off(left);
        trade(self, generator);
    }

    /// Goes over what the `__next__` of an object returns, until that raises `StopIteration`.
    pub fn until_stopped(
        &mut self,
        object: Val,
        class: u16,
        slots: &[u32],
        changes: &Mutations,
        body: Each<'_, 'c, 'a>,
    ) {
        let mut changes = changes.clone();
        self.add_changes_of_next(class, &mut changes);
        let mut around = Some(self.until_stop(Sym::STOP_ITERATION, slots));
        self.forever(slots, &changes, &mut |b| {
            b.tries.extend(around.take());
            let item = b.dispatch(class, Sym::NEXT, object, &[]);
            around = b.tries.pop();
            if b.reachable {
                let item = item.unwrap_or_else(|| b.nothing());
                body(b, item);
            }
        });
        self.go_where_stopped(around.expect("it was put back"));
    }

    /// What the `__next__` of an object can change.
    pub fn add_changes_of_next(&self, class: u16, changes: &mut Mutations) {
        let program = self.program;
        for function in program.checked.known.implementations(program.tree, class, Sym::NEXT) {
            changes.any.add_all(program.objects.changes(function));
        }
    }

    /// A `try` that only waits for `StopIteration`, or for the one of an `async for`.
    pub(crate) fn until_stop(&self, stop: Sym, slots: &[u32]) -> Try {
        self.until_raised(&[stop], slots, false)
    }

    /// A `try` with a handler for each of these, which have no code.
    pub(crate) fn until_raised(&self, all: &[Sym], slots: &[u32], needs_object: bool) -> Try {
        let handler = |&class: &Sym| {
            // Without the prelude, nothing ever raises one.
            let class = self.program.tree.prelude.has_exceptions.then(|| self.built_in(class));
            let classes = class.into_iter().collect();
            // It doesn't matter where this handler is.
            Handler { code: StmtId(0), classes, ways: Join::of(slots), needs_object }
        };
        let handlers = all.iter().map(handler).collect();
        Try { others: Join::of(slots), kind: Kind::Handlers(handlers), frame: self.place.frame }
    }

    pub(crate) fn go_where_stopped(&mut self, around: Try) {
        let Try { others, kind: Kind::Handlers(mut handlers), .. } = around else { unreachable!("it was made so") };
        self.meet(others);
        self.choose_handler(&mut handlers);
        self.meet(handlers.pop().expect("there is one").ways);
    }

    /// The next item of an object. `stopped` is what happens if there is none.
    pub fn next_or(&mut self, object: Val, class: u16, slots: &[u32], stopped: impl FnOnce(&mut Self)) -> Val {
        if self.program.is_kept(class) {
            return self.next_kept_or(object, class, Asked::Any, stopped);
        }
        let around = self.until_stop(Sym::STOP_ITERATION, slots);
        self.tries.push(around);
        let item = self.dispatch(class, Sym::NEXT, object, &[]);
        let around = self.tries.pop().expect("pushed above");
        self.go_on_anyway();
        let item = self.or_none(item);
        let go_on = self.new_block();
        self.end(End::Jump(self.target(go_on)));
        let mark = self.mark();
        self.go_where_stopped(around);
        if self.reachable {
            stopped(self);
        }
        self.go_back(mark);
        self.start(go_on);
        item
    }

    /// `raise value from cause`
    pub fn raise(&mut self, value: Option<ExprId>, cause: Option<ExprId>) {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let Some(value) = value else {
            let handled = |around: &Try| if let Kind::Handling(object) = around.kind { Some(object) } else { None };
            let object = self.tries.iter().rev().find_map(handled).expect("this is in a handler");
            self.routine(Routine::Again, &[object], Type::Nothing);
            return self.pass_on();
        };
        if let Expr::Call { callee, args } = tree[value]
            && let Use::Function(function) = self.locals.resolve(&checked.scope, callee)
            && tree.functions[function as usize].remarks.is_native
            && let way @ ("_again" | "_anew") = self.program.name(function)
        {
            let object = self.value(tree.args[args.range()][0].value);
            self.routine(Routine::Again, &[object], Type::Nothing);
            return match way {
                "_again" => self.pass_on(),
                _ => self.go(self.way(None), Raise::Pending),
            };
        }
        let made: Option<(u16, &[Arg])> = match (checked.ty(value), tree[value]) {
            (Ty::Type(class), _) => Some((class, &[])),
            (Ty::Class(class), Expr::Call { callee, args })
                if self.locals.resolve(&checked.scope, callee) == Use::Class(class) =>
            {
                Some((class, &tree.args[args.range()]))
            }
            _ => None,
        };
        if let (Some((class, args)), None) = (made, cause)
            && checked.known.takes_anything(class)
            && let way @ Way::Handler(index, handler) = self.way(Some(class))
            && !self.handlers(index)[handler].needs_object
        {
            // Nobody is going to look at it.
            args.iter().for_each(|arg| self.effect(arg.value));
            if self.reachable {
                self.go(way, Raise::Noted);
            }
            return;
        }
        let object = self.raised(value);
        let cause = cause.map(|cause| match tree[cause] {
            Expr::NoneValue => self.zero(self.program.machine(Some(Ty::Class(Types::EXCEPTION)))),
            _ => self.raised(cause),
        });
        if !self.reachable {
            return;
        }
        if let Some(cause) = cause {
            let yes = self.constant(Constant::Bool(true));
            self.set_attribute(object, exception::CAUSE, cause, false);
            self.set_attribute(object, exception::IS_QUIET, yes, false);
        }
        let class = match checked.ty(value) {
            Ty::Class(class) | Ty::Type(class) => class,
            _ => Types::EXCEPTION,
        };
        let class = match self.shapes_of(class, object)[..] {
            [shape] => Some(self.program.class_of_shape(shape)),
            _ => None,
        };
        self.go(self.way(class), Raise::Object(object));
    }

    /// Raises the exception of an `assert` with this message, if somebody could catch it.
    pub fn fail_assertion(&mut self, message: ExprId) -> bool {
        let class = self.program.exception("AssertionError");
        let way = self.way(class);
        let (Some(class), true) = (class, way != Way::Stop) else { return false };
        let value = self.side(message);
        let object = self.exception_of(class, &[(value, self.program.checked.ty(message))]);
        if self.reachable {
            self.go(way, Raise::Object(object));
        }
        true
    }

    /// An exception, or a class of which one is made.
    fn raised(&mut self, id: ExprId) -> Val {
        if let Some(cast) = self.program.checked.casts.get(&id) {
            // The whole statement fails if this is no exception.
            let value = self.before_cast(id);
            let object = self.cast_any(value, cast, self.program.checked.ty(id));
            return self.fit(object, self.program.machine(Some(Ty::Class(Types::EXCEPTION))));
        }
        match self.program.checked.ty(id) {
            Ty::Type(class) => self.construct(ExprId::PLACEHOLDER, class, &[]),
            Ty::Union(_) => {
                let value = self.value(id);
                self.fit(value, self.program.machine(Some(Ty::Class(Types::EXCEPTION))))
            }
            _ => self.value(id),
        }
    }

    /// Sets an attribute that all exceptions have, by its distance from the object's start.
    pub(crate) fn set_attribute(&mut self, object: Val, offset: u32, value: Val, first: bool) {
        let shape = self.program.shape_of_class(Types::EXCEPTION);
        self.set_part(object, shape, (offset - layout::FIELDS) / 8, value, first);
    }

    /// `Name(...)` for an exception.
    pub fn new_exception(&mut self, class: u16, args: &[Arg]) -> Val {
        let checked = self.program.checked;
        let known = &checked.known.classes[class as usize];
        let ty_of = |arg: &Arg| checked.ty(arg.value);
        if checked.known.takes_anything(class) {
            let given: Vec<(Val, Ty)> = args.iter().map(|arg| (self.side(arg.value), ty_of(arg))).collect();
            let object = self.exception_of(class, &given);
            self.note_complete(class, object);
            return object;
        }
        let init = known.init.expect("only that makes it different");
        let params = self.program.tree.params(&self.program.tree.functions[init as usize]);
        let mut values = self.arguments(Callee::Function(init), &params[1..], args);
        // If its `__init__` doesn't say otherwise, these are its arguments.
        let is_group = checked.known.is_group(self.program.tree, class);
        let given: Vec<(Val, Ty)> = match is_group || checked.known.passes_text(self.program.tree, init) {
            true => vec![],
            false => values.iter().zip(args).filter(|(_, a)| a.name.is_none()).map(|(&v, a)| (v, ty_of(a))).collect(),
        };
        let object = self.exception_of(class, &given);
        values.insert(0, object);
        self.call_function(init, &values);
        let of_base = self.program.tree.functions[init as usize].class.map(|class| class as u16);
        if self.program.is_key_error(class) && !of_base.is_some_and(|of| self.program.is_key_error(of)) {
            self.show_like_key(object);
        }
        self.note_complete(class, object);
        object
    }

    /// Puts quotes around what a `KeyError` says, whose `__init__` comes from a class that
    /// isn't one.
    fn show_like_key(&mut self, object: Val) {
        let shape = self.program.shape_of_class(Types::EXCEPTION);
        let [text, args] = [exception::TEXT, exception::ARGS]
            .map(|offset| self.get_part(object, shape, (offset - layout::FIELDS) / 8));
        let is_text = self.is_none(args, true);
        self.only_if(is_text, |b| {
            let quoted = b.text_of(vec![Piece::Quoted(text, false)]);
            b.set_attribute(object, exception::TEXT, quoted, false);
            b.set_attribute(object, exception::ARGS, quoted, false);
        });
    }

    /// The attributes that a class adds, and that have a value before `__init__` runs.
    fn set_defaults(&mut self, class: u16, object: Val) {
        let fields = &self.program.checked.known.classes[class as usize].fields;
        for (index, default) in fields.iter().enumerate().filter_map(|(i, f)| Some((i, f.default?))) {
            let value = self.value(default);
            self.set_part(object, self.program.shape_of_class(class), index as u32, value, true);
        }
    }

    /// A new exception with these arguments.
    pub fn exception_of(&mut self, class: u16, args: &[(Val, Ty)]) -> Val {
        let open = self.open_place(class, args);
        let (text, all) = self.exception_texts(class, if open.is_some() { &[] } else { args });
        let shape = self.int(self.program.shape_of_class(class).0.into());
        let ty = self.program.machine(Some(Ty::Class(class)));
        let object = self.routine(Routine::NewError, &[shape, text, all], ty);
        self.set_defaults(class, object);
        let kept = match args {
            [args @ .., _] if self.program.has_own_text(class) => args,
            _ => args,
        };
        self.keep_arguments(class, object, kept);
        if let Some(place) = open {
            let yes = self.constant(Constant::Bool(true));
            self.set_part(object, self.program.shape_of_class(Types::EXCEPTION), place, yes, false);
        }
        self.note_begin(class, object);
        object
    }

    /// `super().__init__(...)`, where that is the one of all exceptions.
    pub fn init_exception(&mut self, class: u16, object: Val, args: &[Arg]) {
        let checked = self.program.checked;
        let given: Vec<(Val, Ty)> = args.iter().map(|arg| (self.side(arg.value), checked.ty(arg.value))).collect();
        let is_open = self.open_place(class, &given).is_some();
        let (text, all) = self.exception_texts(class, if is_open { &[] } else { &given });
        self.set_attribute(object, exception::TEXT, text, false);
        self.set_attribute(object, exception::ARGS, all, false);
        self.keep_arguments(class, object, &given);
        if let Some(place) = checked.known.place_of_open(self.program.tree) {
            let is_open = self.constant(Constant::Bool(is_open));
            self.set_part(object, self.program.shape_of_class(Types::EXCEPTION), place, is_open, false);
        }
    }

    /// Where an exception notes that its texts are made when somebody looks, if what these
    /// arguments look like can change until then.
    fn open_place(&self, class: u16, args: &[(Val, Ty)]) -> Option<u32> {
        let (tree, known) = (self.program.tree, &self.program.checked.known);
        let place = known.place_of_open(tree).filter(|_| !known.has_parts_in_text(tree, class))?;
        args.iter().any(|&(_, ty)| self.is_mutable(ty)).then_some(place)
    }

    /// Notes what an exception got, if somebody asks for its `args`.
    fn keep_arguments(&mut self, class: u16, object: Val, given: &[(Val, Ty)]) {
        let known = &self.program.checked.known;
        let (Some(index), Some(any)) = (known.place_of_arguments(self.program.tree), known.any()) else { return };
        // A path is only an attribute.
        let given = if known.is_os_error(self.program.tree, class) { &given[..given.len().min(2)] } else { given };
        let ty = known.classes[Types::EXCEPTION as usize].fields[index as usize].ty.expect("it is declared");
        let (row, item) = (self.program.machine(Some(known.sure(ty))), self.program.machine(Some(any)));
        let values: Vec<Val> = given.iter().map(|&(value, _)| self.fit(value, item)).collect();
        let row = self.list_of(row, &values);
        let row = self.fit(row, self.program.machine(Some(ty)));
        self.set_part(object, self.program.shape_of_class(Types::EXCEPTION), index, row, false);
    }

    /// The library says at `place` what `repr` shows for the arguments, so what was kept before
    /// doesn't count. Only `BaseException` itself says it because of what was kept.
    pub fn forget_arguments(&mut self, class: u16, index: u32, object: Val, place: ExprId) {
        let known = &self.program.checked.known;
        if layout::FIELDS + 8 * index != exception::ARGS || !known.is_exception(class) {
            return;
        }
        let mut own = self.program.tree.functions.iter().filter(|f| f.class == Some(Types::EXCEPTION.into()));
        if own.any(|code| (code.exprs.0..code.exprs.1).contains(&(place.index() as u32))) {
            return;
        }
        let Some(index) = known.place_of_arguments(self.program.tree) else { return };
        let ty = known.classes[Types::EXCEPTION as usize].fields[index as usize].ty;
        let none = self.zero(self.program.machine(ty));
        self.set_part(object, self.program.shape_of_class(Types::EXCEPTION), index, none, false);
    }

    /// Gives an exception a text that doesn't say what its arguments are.
    pub fn set_error_text(&mut self, error: Val, text: Val) {
        let unknown = self.literal_text("...");
        self.set_attribute(error, exception::TEXT, text, false);
        self.set_attribute(error, exception::ARGS, unknown, false);
    }

    /// What `str` and `repr` say about an exception with these arguments. The second one is
    /// null if it only adds quotes.
    fn exception_texts(&mut self, class: u16, args: &[(Val, Ty)]) -> (Val, Val) {
        if let ([args @ .., (text, Ty::Str)], true) = (args, self.program.has_own_text(class)) {
            return (*text, self.exception_texts(Types::EXCEPTION, args).1);
        }
        let shows_repr = self.program.is_key_error(class);
        let text = |b: &mut Self, (value, ty): (Val, Ty), is_repr: bool| {
            let piece = if ty == Ty::None { Piece::Text("None".into()) } else { b.piece(value, ty, is_repr) };
            b.text_of(vec![piece])
        };
        match *args {
            [] => {
                let empty = self.literal_text("");
                (empty, empty)
            }
            [(value, Ty::Str)] if !shows_repr => (value, self.zero(Type::Text)),
            [arg] => {
                let all = text(self, arg, true);
                let is_same = shows_repr || arg.1.is_number() || arg.1 == Ty::None;
                (if is_same { all } else { text(self, arg, false) }, all)
            }
            [(number, Ty::Int), (what, Ty::Str), ref path @ ..]
                if self.program.checked.known.is_os_error(self.program.tree, class) =>
            {
                let shown = self.piece(number, Ty::Int, true);
                let all = self.text_of(vec![shown, Piece::Text(", ".into()), Piece::Quoted(what, false)]);
                let shown = self.piece(number, Ty::Int, true);
                let mut whole = vec![Piece::Text("[Errno ".into()), shown, Piece::Text("] ".into()), Piece::Same(what)];
                if let [(path, ty)] = *path {
                    whole.extend([Piece::Text(": ".into()), self.piece(path, ty, true)]);
                }
                (self.text_of(whole), all)
            }
            _ => {
                let mut pieces = vec![];
                for (index, &(value, ty)) in args.iter().enumerate() {
                    if index > 0 {
                        pieces.push(Piece::Text(", ".into()));
                    }
                    pieces.push(match ty {
                        Ty::None => Piece::Text("None".into()),
                        _ => self.piece(value, ty, true),
                    });
                }
                let all = self.text_of(pieces);
                let whole = vec![Piece::Text("(".into()), Piece::Same(all), Piece::Text(")".into())];
                (self.text_of(whole), all)
            }
        }
    }

    /// `error.args`
    pub fn error_arguments(&mut self, error: ExprId) -> Val {
        let error = self.value(error);
        let shape = self.program.shape_of_class(Types::EXCEPTION);
        let [text, shown] =
            [exception::TEXT, exception::ARGS].map(|offset| self.get_part(error, shape, (offset - layout::FIELDS) / 8));
        let is_it = |layout: &Layout| matches!(layout, Layout::Row(Type::Text));
        let list = self.program.layouts().iter().position(is_it).expect("the checker made this type") as u16;
        let shape = self.int(list.into());
        let found = self.routine(Routine::ErrorArguments, &[text, shown, shape], Type::Ref(Shape(list)));
        self.not_none(found, Failure::OtherArgument, "");
        found
    }

    /// Whether some code could raise another exception, as far as a quick look can tell.
    fn can_raise(&self, exprs: Range<usize>, stmts: Range<u32>) -> bool {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let is_number = |id: ExprId| checked.ty(id).is_number();
        let is_plain = |id: ExprId| is_number(id) || matches!(checked.ty(id), Ty::Str | Ty::None);
        let is_attribute = |object: ExprId, name: Sym| match checked.ty(object) {
            Ty::Class(class) => {
                matches!(checked.known.classes[class as usize].member(name), Some(Member::Field(_)))
                    && self.declared(object).is_none_or(|ty| matches!(ty, Ty::Class(_)))
            }
            _ => false,
        };
        let is_adding = |op: BinaryOp| matches!(op, BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul);
        let is_fine = |id: ExprId| match tree[id] {
            Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::Str(_) | Expr::NoneValue | Expr::Name(_) => true,
            Expr::Unary(_, a) => is_plain(a),
            Expr::Compare(_, a, b) => is_plain(a) && is_plain(b),
            Expr::Binary(op, a, b) => is_adding(op) && checked.ty(a) == checked.ty(b) && is_number(a),
            Expr::And(items) | Expr::Or(items) => tree.items[items.range()].iter().all(|&item| is_plain(item)),
            Expr::Attribute { object, name } => is_attribute(object, name),
            Expr::Show { value, how: Conversion::None, format: None } => is_plain(value),
            Expr::Join(_) | Expr::Fill { .. } | Expr::Operand { .. } | Expr::Tuple(_) | Expr::List(_) => true,
            Expr::Method { name, args } => {
                let object = tree.args[args.start as usize].value;
                matches!((checked.ty(object), tree.symbols.name(name)), (Ty::List(_), "append"))
            }
            Expr::Call { callee, args } => {
                callee.builtin() == Some(Builtin::Print)
                    && tree.args[args.range()].iter().all(|arg| is_plain(arg.value))
            }
            _ => false,
        };
        let is_simple = |id: StmtId| match tree[id].kind {
            StmtKind::Update { op, value, .. } => is_adding(op) && is_number(value),
            StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } => {
                matches!(tree[place], Expr::Attribute { .. })
            }
            StmtKind::Assign { .. } | StmtKind::AssignSame { .. } | StmtKind::Declare { .. } => true,
            StmtKind::If { .. } | StmtKind::While { .. } | StmtKind::Return(_) | StmtKind::Expr(_) => true,
            StmtKind::Break | StmtKind::Continue | StmtKind::Pass | StmtKind::Global(_) => true,
            _ => false,
        };
        !(exprs.map(ExprId::new).all(is_fine) && stmts.map(StmtId).all(is_simple))
    }
}

//! Puts a function together: blocks, variables, and the places where paths meet.
//!
//! The IR has no variables. While walking over the code, the builder knows which value
//! each variable has at this point. Where paths with different values meet, the next
//! block gets a parameter.

use crate::errors::Try;
use crate::generators::Turn;
use crate::lists::Source;
use crate::shapes::ITEMS;
use crate::waiting::Going;
use crate::{Constant, Program};
use typhon_base::{Set, Span};
use typhon_check::Locals;
use typhon_ir::*;
use typhon_syntax::{ExprId, Sym};

/// A variable without a value.
pub const UNSET: Val = Val(u32::MAX);

/// The dictionary after the `**` of a call.
#[derive(Clone, Copy)]
pub struct Options {
    pub map: Val,
    /// Whether its names are certainly right.
    pub fits: bool,
}

pub struct Builder<'b, 'c, 'a> {
    pub program: &'b Program<'c, 'a>,
    pub locals: &'b mut Locals,
    pub f: Function,
    /// Blocks in the order they were asked for. They are sorted in the end.
    blocks: Vec<BlockData>,
    /// The order in which blocks were started.
    order: Vec<Block>,
    place_in_order: Vec<u32>,
    pub block: Block,
    /// False after a `return`, `break` or `continue`. Nothing is added then.
    pub reachable: bool,
    /// The value of each variable at this point.
    pub vars: Vec<Val>,
    /// What each change replaced, to go back to an earlier point.
    trail: Vec<(u32, Val)>,
    stamps: Vec<u32>,
    stamp: u32,
    pub place: Place,
    pub scope: Scope,
    pub loops: Vec<LoopScope>,
    /// The views that a call gets, with that call, as long as it isn't over.
    pub passed: Vec<(ExprId, Val)>,
    /// Whether this is the code of the module, which only runs once outside of its loops.
    pub is_module: bool,
    /// How much of that comes from the modules that the program imports.
    pub imported: Option<usize>,
    /// The `try`s around this point, and whether whoever calls the function has one.
    pub tries: Vec<Try>,
    /// The last dictionary that a call made with what a `**` has.
    pub unpacked: Option<Val>,
    /// The dictionary after the `**` of the call that is being added, if the function has only
    /// parameters with names of their own.
    pub options: Option<Options>,
    /// What the calls go over that are being added.
    pub sources: Vec<Sources>,
    pub passes: bool,
    /// What was read from objects before and is still there.
    known: Vec<Known>,
    /// What was forgotten since the start of the innermost `if` that this is in.
    lost: Option<Vec<Known>>,
    /// Everything that may have changed anywhere in here, by the numbers in [`Mutations`].
    changed: Set,
    /// Objects around this point that can only have some of the shapes that their type allows.
    pub selves: Vec<(Val, Vec<u16>)>,
    /// The values that are being taken apart, by the expression or the loop they come from.
    pub wholes: Vec<(ExprId, Option<Val>)>,
    /// The tuples whose parts get another form around this point, by the types before and after.
    pub converting: Vec<(Type, Type)>,
    /// What is taken apart right now, and all of its targets.
    pub targets: Option<(ExprId, Span)>,
    /// The same for the lists of what `a, b = value` needs from something else.
    pub apart: Vec<(ExprId, Val)>,
    /// The loops over the generators whose code is being added, the innermost last.
    pub turns: Vec<Turn<'b, 'c, 'a>>,
    /// The object whose code this function has, if it stops and goes on.
    pub going: Option<Going>,
    /// Whether this only runs right before something fails. Small code is better there than fast
    /// code.
    pub is_rare: bool,
    /// The class of the values that `min` or `max` compares.
    pub best_of: Option<u16>,
    /// Where the last `yield` was whose `with` runs its block now.
    pub yields_at: Place,
    /// The statement around this point that is only a value, which nobody uses.
    pub unused: Option<Span>,
    /// Whether the program can get here. If not, this is only there to answer questions.
    pub can_run: bool,
}

/// What some code may change in objects.
#[derive(Default, Clone)]
pub struct Mutations {
    /// The numbers of attributes and kinds of lists, whichever object it is.
    pub any: Set,
    /// The same, but only of these objects.
    pub own: Vec<(Val, u32)>,
}

impl Mutations {
    pub fn add(&mut self, other: &Mutations) {
        self.any.add_all(&other.any);
        self.own.extend(&other.own);
    }
}

/// A part of a list or an attribute of an object that was read before.
#[derive(Clone, Copy, PartialEq)]
pub struct Known {
    of: Val,
    what: What,
    value: Val,
    block: Block,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Part(Part),
    /// Any item of a list.
    Items,
    /// An attribute by its number, and the shape of the first class that has it.
    Field {
        index: u32,
        of: u16,
    },
    /// Where the entry with a key is, or -1.
    Place(Val),
    /// A module variable that never changes. It isn't a part of anything.
    Global(u32),
}

/// How many of those a function knows at once. Only the code of a long module ever finds more. Then
/// the oldest go, so that forgetting one doesn't take longer from line to line.
const MOST_KNOWN: usize = 256;

/// What [`What::Global`] belongs to.
pub const NOTHING: Val = Val(u32::MAX);

/// Where a loop over numbers ends.
#[derive(Clone)]
pub enum High {
    Fixed(Val),
    /// The length of a list, which can change in the loop.
    Length(Val),
    /// The same for a loop that goes over a list from its end. That was the length at first.
    Back {
        list: Val,
        length: Val,
    },
    /// The length of a dictionary or a set, which fails if a round has changed it.
    Map {
        map: Val,
        length: Val,
        version: Val,
        span: Span,
    },
    /// The one of these that fits what a value of a union is.
    OneOf {
        whole: Val,
        length: Val,
        version: Val,
        is_back: bool,
        span: Span,
    },
    /// Wherever the first of these is.
    First(Vec<High>),
}

/// The function whose code is being added: the one being built, or one put in place of a call.
#[derive(Default)]
pub struct Scope {
    pub function: u32,
    /// Where its variables start in [`Builder::vars`].
    pub base: u32,
    /// For code in place of a call: where it returned, and with which value.
    pub returns: Option<Vec<(Block, Option<Val>)>>,
    /// For a generator: where its code ends.
    pub ends: Option<Join>,
    /// How many `try`s there are around all of its code.
    pub tries: usize,
    pub depth: u32,
    /// How large the function around this code may get before the calls in it stay calls. There
    /// is no such limit for code that is written in that function.
    pub room: Option<usize>,
    /// For an `__init__` that makes a value: where the attributes start in
    /// [`Builder::vars`]. They are variables like any others until it returns.
    pub made: Option<u32>,
    /// The names that comprehensions around this point give to their variables.
    pub each: Vec<(Sym, u32)>,
    /// Its parameters that stand for something else to go over.
    pub sources: Vec<(Sym, Source)>,
}

/// The arguments of a call that have no value of their own, because the function goes over them.
#[derive(Default)]
pub struct Sources {
    pub sources: Vec<(Sym, Source)>,
    /// Whether all arguments are there, so that the next call takes these.
    pub is_ready: bool,
}

/// A loop around this point.
pub struct LoopScope {
    pub breaks: Join,
    pub continues: Join,
    /// The loop of the IR that its code is in. That can be one of a generator, or none.
    pub index: Option<u32>,
    /// How many `try`s there are around it, and how many around a round of it.
    pub tries: usize,
    pub inner_tries: usize,
}

/// A place where several paths meet, and the variables that may differ between them.
#[derive(Default)]
pub struct Join {
    pub slots: Vec<u32>,
    pub jumps: Vec<(Block, Vec<Val>)>,
}

impl Join {
    pub fn of(slots: &[u32]) -> Join {
        Join { slots: slots.to_vec(), jumps: vec![] }
    }
}

/// What one path changed.
pub type Changes = Vec<(u32, Val)>;

impl<'b, 'c, 'a> Builder<'b, 'c, 'a> {
    fn empty(program: &'b Program<'c, 'a>, locals: &'b mut Locals) -> Self {
        // Enough for most functions, so that they don't have to move while they grow.
        const OPS: usize = 256;
        let f = Function {
            ops: Vec::with_capacity(OPS),
            types: Vec::with_capacity(OPS),
            places: Vec::with_capacity(OPS),
            lists: Vec::with_capacity(OPS / 2),
            ..Function::default()
        };
        Builder {
            program,
            locals,
            f,
            blocks: vec![],
            order: vec![],
            place_in_order: vec![],
            block: Block(0),
            reachable: true,
            vars: vec![],
            trail: vec![],
            stamps: vec![],
            stamp: 0,
            place: Place::default(),
            scope: Scope::default(),
            loops: vec![],
            passed: vec![],
            is_module: false,
            imported: None,
            tries: vec![],
            unpacked: None,
            options: None,
            sources: vec![],
            passes: false,
            known: vec![],
            lost: None,
            changed: Set::default(),
            selves: vec![],
            is_rare: false,
            best_of: None,
            wholes: vec![],
            converting: vec![],
            targets: None,
            apart: vec![],
            turns: vec![],
            going: None,
            yields_at: Place::default(),
            unused: None,
            can_run: true,
        }
    }

    pub fn new(program: &'b Program<'c, 'a>, locals: &'b mut Locals, function: u32) -> Self {
        let mut builder = Builder::empty(program, locals);
        // What goes on with a generator is a function of its own, with the code of another.
        // Whoever asks about a function that only makes an object wants to know about that code.
        let asked = program.makes_object(function).then(|| program.step_of(function));
        let step = program.step(function).or(asked);
        let function = step.map_or(function, |step| step.function);
        let written = step.map_or(function, |step| step.of);
        builder.can_run = program.can_run(function);
        (builder.scope.function, builder.passes) = (written, program.passes(function));
        builder.is_module = function == program.module();
        builder.f.name = program.name(written).to_string();
        builder.f.returns = program.whole.signatures[function as usize].returns;
        builder.f.asks = program.asks();
        if program.ends {
            builder.changed.add_all(&program.objects.asked.changes);
        }
        builder.f.mixed = program.mixed.clone();
        builder.f.ending = program.ending.clone();
        let hooked = program.hooked(function);
        builder.f.is_hook = hooked.is_some();
        builder.f.frames.push(Frame { function: program.shown(written), called: None, untold: None });
        let entry = builder.new_block();
        builder.start(entry);
        if builder.is_module {
            builder.start_to_count();
        }
        if hooked.is_none() {
            builder.enter_variables(written);
        }
        let params = &program.whole.signatures[function as usize].params;
        let params: Vec<Val> = params.iter().map(|&ty| builder.param(ty)).collect();
        builder.enter_self(function, &params);
        if let Some(hooked) = hooked {
            builder.place.span = program.checked.nowhere;
            builder.answer_hook(hooked, &params);
            return builder;
        }
        if program.checked.unused.has(written) {
            builder.end(End::Never);
            return builder;
        }
        if let Some(step) = step {
            builder.go_on_with(step, params[0], asked.is_some());
            builder.end_dead();
            return builder;
        }
        builder.enter_params(function, &params);
        if program.is_generator(function) {
            builder.generator_alone(function);
        } else {
            builder.body(function);
        }
        if builder.is_module && builder.reachable {
            builder.check_held();
        }
        if builder.reachable {
            // The checker proved that only functions without a value get here.
            let made = builder.made(function);
            let is_missing = made.is_none() && builder.f.returns.is_some();
            // Nobody can call an abstract method.
            builder.end(if is_missing { End::Never } else { End::Return(made) });
        }
        builder.end_dead();
        builder
    }

    /// Makes room for a function's variables, and lets names refer to them.
    pub fn enter_variables(&mut self, function: u32) {
        let checked = self.program.checked;
        let count = match checked.functions.get(function as usize) {
            Some(variables) => {
                self.locals.enter(variables);
                variables.len()
            }
            None => {
                self.locals.clear();
                checked.module.len()
            }
        };
        let attributes =
            self.program.makes[function as usize].map(|class| checked.known.classes[class as usize].fields.len());
        self.scope.made = attributes.map(|_| self.scope.base + count as u32);
        self.vars.resize(self.scope.base as usize + count + attributes.unwrap_or(0), UNSET);
        self.stamps.resize(self.vars.len().max(self.stamps.len()), 0);
    }

    /// Gives a function's parameters their values. Its variables are there already.
    pub fn enter_params(&mut self, function: u32, values: &[Val]) {
        // The object itself is still being made, and most class methods aren't told their class.
        let is_of_class =
            crate::picked::is_of_class(self.program.tree, function) && !self.program.picks[function as usize];
        if is_of_class {
            // There is only one class that it can be, or it doesn't matter which.
            let class = self.program.tree.functions[function as usize].class.expect("it is a method") as u16;
            self.vars[self.scope.base as usize] = self.int(self.program.shape_of_class(class).0.into());
        }
        let first = self.scope.base as usize + (self.scope.made.is_some() || is_of_class) as usize;
        self.vars[first..first + values.len()].copy_from_slice(values);
        if let (Some(class), Some(made)) = (self.program.makes[function as usize], self.scope.made) {
            let fields = &self.program.checked.known.classes[class as usize].fields;
            for (index, default) in fields.iter().enumerate().filter_map(|(i, f)| Some((i, f.default?))) {
                let value = self.value(default);
                self.vars[made as usize + index] =
                    self.fit(value, self.field_type(self.program.shape_of_class(class), index as u32));
            }
        }
        self.enter_taken(function);
    }

    /// Notes which shapes the object of a method can have.
    pub fn enter_self(&mut self, function: u32, params: &[Val]) {
        let shapes = &self.program.selves[function as usize];
        if let (Some(&object), false) = (params.first(), shapes.is_empty()) {
            self.selves.push((object, shapes.clone()));
        }
    }

    /// The value that an `__init__` has made, once it returns.
    pub fn made(&mut self, function: u32) -> Option<Val> {
        let class = self.program.makes[function as usize]?;
        let (made, count) = (self.scope.made?, self.program.checked.known.classes[class as usize].fields.len() as u32);
        let parts: Vec<u32> = (made..made + count).collect();
        let parts = self.values(&parts);
        Some(self.group(self.program.shape_of_class(class), &parts))
    }

    /// Adds the code of a generator, whose `yield`s mean the last of these `turns`.
    ///
    /// The loop only exists as long as this runs, so a builder that knows it can't be this one.
    /// It takes over everything that was built so far, and gives it back in the end.
    pub fn take_turns(&mut self, turns: &mut [Turn<'_, 'c, 'a>], code: impl FnOnce(&mut Builder<'_, 'c, 'a>)) {
        macro_rules! trade {
            ($inner:ident: $($field:ident)*) => { $(std::mem::swap(&mut self.$field, &mut $inner.$field);)* };
        }
        let mut inner = Builder::empty(self.program, self.locals);
        for Turn { body, consumer, state } in &mut self.turns {
            inner.turns.push(Turn { body: &mut **body, consumer: std::mem::take(consumer), state: *state });
        }
        for Turn { body, consumer, state } in turns.iter_mut() {
            inner.turns.push(Turn { body: &mut **body, consumer: std::mem::take(consumer), state: *state });
        }
        trade!(inner: f blocks order place_in_order block reachable vars trail stamps stamp place scope loops tries
            passes known lost changed selves wholes targets apart going);
        code(&mut inner);
        trade!(inner: f blocks order place_in_order block reachable vars trail stamps stamp place scope loops tries
            passes known lost changed selves wholes targets apart going);
        let consumers: Vec<_> = inner.turns.into_iter().map(|turn| turn.consumer).collect();
        let own = self.turns.iter_mut().map(|turn| &mut turn.consumer);
        let own = own.chain(turns.iter_mut().map(|turn| &mut turn.consumer));
        own.zip(consumers).for_each(|(own, consumer)| *own = consumer);
    }

    /// Puts the blocks in the order they were started, and removes nothing.
    pub fn finish(mut self) -> Function {
        let new = |block: Block| Block(self.place_in_order[block.0 as usize]);
        let target = |t: Target| Target { block: new(t.block), ..t };
        self.f.blocks = (self.order.iter())
            .map(|&b| {
                let data = self.blocks[b.0 as usize];
                let end = match data.end {
                    End::Jump(to) => End::Jump(target(to)),
                    End::Branch(test, yes, no) => End::Branch(test, target(yes), target(no)),
                    end => end,
                };
                BlockData { end, parent: new(data.parent), ..data }
            })
            .collect();
        // The end of a loop already is a place in the order.
        self.f.loops.iter_mut().for_each(|l| l.header = new(l.header));
        self.f.pauses.iter_mut().for_each(|(last, next)| (*last, *next) = (new(*last), new(*next)));
        for (op, _) in self.f.ops.iter().zip(&self.f.types) {
            if let Op::Part(Part::Length, list) = *op
                && let Type::Ref(shape) = self.f.ty(list)
                && self.changed.has(self.program.objects.number(shape.0, 0))
            {
                self.f.resized.insert(shape.0.into());
            }
        }
        self.f
    }

    pub fn emit(&mut self, op: Op, ty: Type) -> Val {
        match self.program.catches() && self.reachable {
            true => self.emit_tried(op, ty),
            false => self.add(op, ty),
        }
    }

    /// Adds an operation without a thought about what happens if it fails.
    pub fn add(&mut self, op: Op, ty: Type) -> Val {
        self.f.ops.push(op);
        self.f.types.push(ty);
        self.f.places.push(self.place);
        if self.f.asks && matches!(op, Op::Runtime(routine, _) if routine.asks()) {
            self.forget_some(&self.program.objects.asked.changes, &[]);
        }
        Val(self.f.ops.len() as u32 - 1)
    }

    pub fn int(&mut self, value: i64) -> Val {
        self.emit(Op::Int(value), Type::Int)
    }

    pub fn constant(&mut self, value: Constant) -> Val {
        match value {
            Constant::Int(value) => self.int(value),
            Constant::Float(value) => self.emit(Op::Float(value), Type::Float),
            Constant::Bool(value) => self.emit(Op::Bool(value), Type::Bool),
            Constant::Text(text) => self.literal_text(&*self.program.tree.texts[text as usize]),
        }
    }

    pub fn known_int(&self, v: Val) -> Option<i64> {
        match self.f.op(v) {
            Op::Int(value) => Some(value),
            _ => None,
        }
    }

    pub fn check(&mut self, holds: Val, failure: Failure) {
        self.emit(Op::Check(holds, failure, None), Type::Nothing);
    }

    pub fn list(&mut self, values: &[Val]) -> List {
        let start = self.f.lists.len() as u32;
        self.f.lists.extend_from_slice(values);
        List { start, len: values.len() as u32 }
    }

    /// Runs `build` with positions pointing at `span`, for error messages.
    pub fn at<T>(&mut self, span: Span, build: impl FnOnce(&mut Self) -> T) -> T {
        let outer = std::mem::replace(&mut self.place.span, span);
        let result = build(self);
        self.place.span = outer;
        result
    }

    /// What this program's table says about a part of an object.
    pub fn number_of(&self, object: Val, what: What) -> u32 {
        if let What::Global(_) = what {
            return u32::MAX;
        }
        let Type::Ref(shape) = self.f.ty(object) else { unreachable!("only objects have parts") };
        let of_object = match what {
            What::Field { index, .. } => index,
            What::Items => ITEMS,
            _ => 0,
        };
        self.program.objects.number(shape.0, of_object)
    }

    /// The value from the last time that this was read, if it is still the same and every
    /// way here came past that point.
    pub fn recall(&self, of: Val, what: What) -> Option<Val> {
        let found = self.known.iter().rev().find(|k| (k.of, k.what) == (of, what) && self.is_after(k.block));
        found.map(|k| k.value)
    }

    fn is_after(&self, block: Block) -> bool {
        let place = |block: Block| self.place_in_order[block.0 as usize];
        let mut at = self.block;
        while place(at) > place(block) {
            at = self.blocks[at.0 as usize].parent;
        }
        at == block
    }

    pub fn remember(&mut self, of: Val, what: What, value: Val) {
        // Wherever an object goes away, its `__del__` can change anything.
        if self.program.ends || matches!(what, What::Place(key) if self.program.is_asked_for_each_hash(self.f.ty(key)))
        {
            return;
        }
        if self.known.len() >= MOST_KNOWN {
            self.known.drain(..MOST_KNOWN / 2);
        }
        self.known.push(Known { of, what, value, block: self.block });
    }

    /// Forgets a part of an object, and of all others that might be the same object.
    pub fn forget(&mut self, object: Val, what: What) {
        let changes = Mutations { own: vec![(object, self.number_of(object, what))], ..Mutations::default() };
        self.forget_all(&changes);
    }

    pub fn forget_all(&mut self, changes: &Mutations) {
        self.forget_some(&changes.any, &changes.own);
    }

    /// Forgets what the parts of [`Mutations`] say.
    pub fn forget_some(&mut self, any: &Set, own: &[(Val, u32)]) {
        self.changed.add_all(any);
        own.iter().for_each(|&(_, number)| self.changed.insert(number));
        let (mut known, mut lost) = (std::mem::take(&mut self.known), self.lost.take());
        known.retain(|k| {
            let is_lost = self.changes_with(any, own, k.of, k.what);
            if let (true, Some(lost)) = (is_lost, &mut lost) {
                lost.push(*k);
            }
            !is_lost
        });
        (self.known, self.lost) = (known, lost);
    }

    /// Starts to note what is forgotten, or goes on with what was noted before. Returns what
    /// that is up to here.
    pub fn note_lost(&mut self, next: Option<Vec<Known>>) -> Option<Vec<Known>> {
        std::mem::replace(&mut self.lost, next)
    }

    /// Knows this again, on another way that starts before it was forgotten.
    pub fn know_again(&mut self, lost: &[Known]) {
        self.known.extend(lost);
    }

    /// Forgets it for good.
    pub fn lose(&mut self, lost: Vec<Known>) {
        self.known.retain(|k| !lost.contains(k));
        if let Some(outer) = &mut self.lost {
            outer.extend(lost);
        }
    }

    /// The places of all keys that are known here.
    pub fn known_places(&self) -> Vec<(Val, Val, Val)> {
        let place = |k: &Known| match k.what {
            What::Place(key) if self.is_after(k.block) => Some((k.of, key, k.value)),
            _ => None,
        };
        self.known.iter().rev().filter_map(place).collect()
    }

    pub fn can_change(&self, changes: &Mutations, object: Val, what: What) -> bool {
        self.changes_with(&changes.any, &changes.own, object, what)
    }

    fn changes_with(&self, any: &Set, own: &[(Val, u32)], object: Val, what: What) -> bool {
        let number = self.number_of(object, what);
        any.has(number) || own.iter().any(|&(own, n)| n == number && self.can_be_same(own, object))
    }

    /// An object that is made here can't be one that was already there before.
    fn can_be_same(&self, a: Val, b: Val) -> bool {
        a == b || !self.is_new(a.max(b))
    }

    pub fn is_new(&self, v: Val) -> bool {
        use Routine::*;
        matches!(
            self.f.op(v),
            Op::Runtime(
                New | NewEmpty
                    | NewError
                    | ListNew
                    | ListZeros
                    | ListCopy
                    | ListConcat
                    | ListRepeat
                    | ListSlice
                    | MapNew
                    | MapCopy
                    | SetCombine,
                _
            )
        )
    }

    pub fn new_block(&mut self) -> Block {
        // Its parent is itself until something jumps to it.
        let block = Block(self.blocks.len() as u32);
        self.blocks.push(BlockData { first: 0, params: 0, end: End::Open, place: Place::default(), parent: block });
        self.place_in_order.push(u32::MAX);
        block
    }

    /// Continues in `block`. Everything that comes before it must already jump there.
    pub fn start(&mut self, block: Block) {
        self.block = block;
        self.reachable = true;
        self.place_in_order[block.0 as usize] = self.order.len() as u32;
        self.order.push(block);
        self.blocks[block.0 as usize].first = self.f.ops.len() as u32;
    }

    /// Adds a parameter to the block that was just started.
    pub fn param(&mut self, ty: Type) -> Val {
        self.blocks[self.block.0 as usize].params += 1;
        self.emit(Op::Param, ty)
    }

    pub fn target(&self, block: Block) -> Target {
        Target { block, args: List::default() }
    }

    pub fn end(&mut self, end: End) {
        self.end_block(self.block, end);
        self.reachable = false;
    }

    pub fn end_block(&mut self, from: Block, end: End) {
        let block = &mut self.blocks[from.0 as usize];
        (block.end, block.place) = (end, self.place);
        for target in end.targets() {
            let to = target.block.0 as usize;
            if self.place_in_order[to] != u32::MAX {
                // A jump back to the start of a loop comes from inside of it.
                continue;
            }
            let parent = self.blocks[to].parent;
            self.blocks[to].parent = if parent == target.block { from } else { self.common_parent(parent, from) };
        }
    }

    /// The closest block that all paths to both blocks go through.
    fn common_parent(&self, mut a: Block, mut b: Block) -> Block {
        let place = |block: Block| self.place_in_order[block.0 as usize];
        while a != b {
            if place(a) > place(b) {
                a = self.blocks[a.0 as usize].parent;
            } else {
                b = self.blocks[b.0 as usize].parent;
            }
        }
        a
    }

    /// Where the block that is started next will end up.
    pub fn next_place(&self) -> Block {
        Block(self.order.len() as u32)
    }

    /// Whether operations can still be added to `block`.
    pub fn is_last(&self, block: Block) -> bool {
        self.order.last() == Some(&block)
    }

    pub fn set(&mut self, slot: u32, value: Val) {
        let old = std::mem::replace(&mut self.vars[slot as usize], value);
        self.trail.push((slot, old));
    }

    pub fn mark(&self) -> usize {
        self.trail.len()
    }

    /// Forgets how to go back, for variables that no longer exist.
    pub fn stay(&mut self, mark: usize) {
        self.trail.truncate(mark);
    }

    /// Goes back to `mark`, and returns what has changed since.
    pub fn go_back(&mut self, mark: usize) -> Changes {
        self.stamp += 1;
        let mut changes = vec![];
        for (slot, old) in self.trail.drain(mark..).rev() {
            let value = std::mem::replace(&mut self.vars[slot as usize], old);
            if std::mem::replace(&mut self.stamps[slot as usize], self.stamp) != self.stamp {
                changes.push((slot, value));
            }
        }
        changes
    }

    /// Runs code with more variables, which start with these values. Returns their last ones.
    pub fn with_slots(&mut self, start: &[Val], code: impl FnOnce(&mut Self, &[u32])) -> Vec<Val> {
        let (mark, base) = (self.mark(), self.add_slots(start));
        let slots: Vec<u32> = (base..self.vars.len() as u32).collect();
        code(self, &slots);
        self.go_on_anyway();
        let end = self.values(&slots);
        self.drop_slots(mark, base);
        end
    }

    /// Adds variables that start with these values, and returns the number of the first one.
    pub fn add_slots(&mut self, start: &[Val]) -> u32 {
        let base = self.vars.len() as u32;
        self.vars.extend(start);
        self.stamps.resize(self.vars.len().max(self.stamps.len()), 0);
        base
    }

    /// Takes away the variables from `base` on. What happened to all others since `mark` stays.
    pub fn drop_slots(&mut self, mark: usize, base: u32) {
        let changes = self.go_back(mark);
        self.vars.truncate(base as usize);
        changes.into_iter().filter(|change| change.0 < base).for_each(|(slot, value)| self.set(slot, value));
    }

    pub fn set_all(&mut self, slots: &[u32], values: &[Val]) {
        slots.iter().zip(values).for_each(|(&slot, &value)| self.set(slot, value));
    }

    /// Leaves out what is there twice.
    pub fn distinct(&mut self, slots: impl Iterator<Item = u32>) -> Vec<u32> {
        self.stamp += 1;
        let (stamp, stamps) = (self.stamp, &mut self.stamps);
        slots.filter(|&s| std::mem::replace(&mut stamps[s as usize], stamp) != stamp).collect()
    }

    pub fn values(&self, slots: &[u32]) -> Vec<Val> {
        slots.iter().map(|&s| self.vars[s as usize]).collect()
    }

    /// Ends the current block with a jump to `join`.
    pub fn jump_to(&mut self, join: &mut Join) {
        if self.reachable {
            join.jumps.push((self.block, self.values(&join.slots)));
            self.reachable = false;
        }
    }

    /// Continues where all paths of `join` meet. Variables that differ become parameters.
    pub fn meet(&mut self, join: Join) {
        let [(first, values), others @ ..] = &join.jumps[..] else {
            self.reachable = false;
            return;
        };
        if others.is_empty() && self.is_last(*first) {
            // There is only one path, and it can simply go on.
            (self.block, self.reachable) = (*first, true);
            join.slots.iter().zip(values).for_each(|(&slot, &value)| self.set(slot, value));
            return;
        }
        // A variable without a value on some path is never read after this point.
        let differs = |i: usize| others.iter().any(|(_, v)| v[i] != values[i]);
        let is_set = |i: usize| join.jumps.iter().all(|(_, v)| v[i] != UNSET);
        let params: Vec<usize> = (0..join.slots.len()).filter(|&i| differs(i) && is_set(i)).collect();
        let block = self.new_block();
        for (from, values) in &join.jumps {
            let args: Vec<Val> = params.iter().map(|&i| values[i]).collect();
            let args = self.list(&args);
            self.end_block(*from, End::Jump(Target { block, args }));
        }
        self.start(block);
        let mut next = params.iter().peekable();
        for (i, &slot) in join.slots.iter().enumerate() {
            let value = if next.next_if_eq(&&i).is_some() {
                self.param(self.f.ty(values[i]))
            } else if is_set(i) {
                values[i]
            } else {
                UNSET
            };
            self.set(slot, value);
        }
    }

    /// Continues where two or more paths meet that only differ in one value.
    pub fn meet_with_value(&mut self, jumps: &[(Block, Val)]) -> Val {
        let block = self.new_block();
        for &(from, value) in jumps {
            let args = self.list(&[value]);
            self.end_block(from, End::Jump(Target { block, args }));
        }
        self.start(block);
        self.param(self.f.ty(jumps[0].1))
    }

    /// The same for several values.
    pub fn meet_with_values(&mut self, jumps: &[(Block, Vec<Val>)]) -> Vec<Val> {
        let block = self.new_block();
        for (from, values) in jumps {
            let args = self.list(values);
            self.end_block(*from, End::Jump(Target { block, args }));
        }
        self.start(block);
        jumps[0].1.iter().map(|&value| self.param(self.f.ty(value))).collect()
    }

    /// Continues where paths meet that have nothing to tell apart.
    pub fn meet_without_value(&mut self, jumps: impl Iterator<Item = Block>) {
        let block = self.new_block();
        for from in jumps {
            self.end_block(from, End::Jump(Target { block, args: List::default() }));
        }
        self.start(block);
    }

    /// If nothing gets here, continues in a block that nobody jumps to.
    pub fn go_on_anyway(&mut self) {
        if !self.reachable {
            let dead = self.new_block();
            self.start_dead(dead);
        }
    }

    /// Ends the block of code that nothing gets to, if it has no end yet.
    fn end_dead(&mut self) {
        if self.blocks[self.block.0 as usize].end == End::Open {
            self.end(End::Never);
        }
    }

    /// Continues in a block that nothing jumps to, for code after a call that never returns.
    /// It still comes after the call, so it can use all values from before.
    pub fn start_dead(&mut self, block: Block) {
        self.end_dead();
        self.blocks[block.0 as usize].parent = self.block;
        self.start(block);
    }
}

//! Runs a program, and finds out where it was if it had to stop.
//!
//! The program does nothing in advance for this while it runs. The stack has the return address of
//! each call, and the compiler noted which operation every instruction comes from.

use crate::Program;
use crate::code::ROUTINE_FAILED;
use std::collections::HashMap;
use typhon_base::Span;
use typhon_ir::{Failure, Function, HELD, Hook, Op, Val, WIDE};
use typhon_runtime::{Machine, Raised, Stop, Told, Trace, Versions, Wide, parts_of};

/// Why a program stopped, for a traceback.
pub struct Reason {
    pub failure: Failure,
    /// The exceptions that led to each other. The last one is the uncaught one.
    pub raised: Vec<Raised<Step>>,
}

/// A place in the code of a function.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Step {
    pub function: u32,
    pub span: Span,
}

/// A point in the machine code.
#[derive(Clone, Copy)]
struct Point {
    /// Whether it is in the program that has the wide versions too.
    wider: bool,
    /// The index of its function in the tables.
    entry: usize,
    /// The offset from the function's start.
    offset: u32,
}

/// The functions that were needed so far, and how to get the others.
struct Functions<'f> {
    known: HashMap<u32, Function>,
    ir: &'f mut dyn FnMut(u32) -> Function,
}

impl Functions<'_> {
    fn get(&mut self, function: u32) -> &Function {
        self.known.entry(function).or_insert_with(|| (self.ir)(function))
    }
}

/// A program that had to stop, before its points are turned into places in the source.
pub struct Halt {
    failure: Failure,
    message: Option<String>,
    /// All points it was at, from the inside out.
    points: Vec<Point>,
    told: Vec<Told>,
    is_held: bool,
    last_line: String,
}

impl Halt {
    /// The message and the exit status, if the program ended itself with `SystemExit`.
    pub fn exit(&self) -> Option<(&str, u8)> {
        let is_object = matches!(self.failure, Failure::Raised | Failure::Passed);
        let last = self.told.last().filter(|_| is_object && !self.is_held)?;
        Some((&last.message, last.status?))
    }
}

struct Running<'p, F, S> {
    program: &'p Program,
    wider: F,
    show: S,
}

/// Shows the exceptions that a program has caught.
trait Show: Fn(Vec<Told>) -> String + Sync {}
impl<S: Fn(Vec<Told>) -> String + Sync> Show for S {}

impl<F: Fn(&Program) -> Program + Sync, S: Show> Versions for Running<'_, F, S> {
    fn wide(&mut self, back: usize) -> Wide {
        let this = self.program;
        let point = this.find(back).expect("only compiled code asks for this");
        let function = this.at(point).tables.entries[point.entry].function;
        let program = if this.tables.wide == 1 { this } else { this.make_wider(&self.wider) };
        let entry = program.tables.find(function | WIDE).expect("every function that can leave has one");
        let code = program.code.range();
        Wide { address: code.start + entry.start as usize, code }
    }

    fn handler(&mut self, back: usize) -> Option<usize> {
        let point = self.program.find(back)?;
        let program = self.program.at(point);
        let handlers = program.tables.handlers(point.entry);
        let index = handlers.binary_search_by_key(&point.offset, |handler| handler[0]).ok()?;
        Some(back - point.offset as usize + handlers[index][1] as usize)
    }

    fn show(&mut self, told: Vec<Told>) -> String {
        // A new thread has enough stack, see `make_wider`.
        let show = || (self.show)(told);
        std::thread::scope(|scope| scope.spawn(show).join().expect("it only looks at the program"))
    }
}

impl Program {
    /// Runs the program, which can ask for its `arguments`. When a number needs more than 64 bits,
    /// `wider` has to compile the same program with its wide versions, starting from this one.
    /// `show` gives the traceback of exceptions that the program has caught, and `report` says why it
    /// stopped and returns its exit status.
    pub fn run(
        &self,
        arguments: Vec<String>,
        wider: impl Fn(&Program) -> Program + Sync,
        show: impl Fn(Vec<Told>) -> String + Sync,
        report: impl Fn(&Halt) -> u8,
    ) -> u8 {
        let mut machine = Machine::new(self.tables.globals as usize, &self.tables.layouts);
        machine.set_arguments(arguments);
        let address = |function: u32| {
            let entry = self.tables.find(function).expect("the module and the hooks are always compiled");
            self.code.range().start + entry.start as usize
        };
        for &[shape, hook, function, looks] in &self.tables.hooks {
            // SAFETY: the function was compiled for this question.
            unsafe { machine.add_hook(shape as u16, Hook::ALL[hook as usize], address(function), looks == 1) };
        }
        let entry = address(self.tables.module);
        let mut running = Running { program: self, wider, show };
        // SAFETY: `entry` is the program's module, compiled for this many globals. Everything that
        // `running` knows about was compiled from the same program.
        let stop = unsafe { machine.run(&self.code, entry, &mut running) }.err();
        let halt = stop.map(|stop| self.halt(&machine, stop));
        let status = halt.as_ref().map_or(0, &report);
        // There is no room for more after an endless recursion.
        let goes_on = |halt: &Halt| halt.failure.exception().is_some() && halt.failure != Failure::Recursion;
        if halt.as_ref().is_some_and(|halt| !goes_on(halt)) {
            return status;
        }
        let exits = halt.is_some_and(|halt| halt.exit().is_some());
        // SAFETY: the program just ran.
        let last = unsafe { machine.end_all(&self.code, exits, &mut running) };
        last.map_err(|stop| self.halt(&machine, stop)).map_or_else(|halt| report(&halt), |()| status)
    }

    fn make_wider(&self, wider: &(impl Fn(&Program) -> Program + Sync)) -> &Program {
        self.wider.get_or_init(|| {
            // This still runs on the program's stack, which may be almost full.
            Box::new(std::thread::scope(|scope| scope.spawn(|| wider(self)).join().expect("it compiled before")))
        })
    }

    /// The program that a point is in.
    fn at(&self, point: Point) -> &Program {
        if point.wider { self.wider.get().expect("the point is in there") } else { self }
    }

    /// The function around an address.
    fn find(&self, address: usize) -> Option<Point> {
        let find = |program: &Program, wider: bool| {
            let offset = address.checked_sub(program.code.range().start)?;
            let entries = &program.tables.entries;
            let index = entries.partition_point(|entry| entry.start as usize <= offset).checked_sub(1)?;
            let offset = offset - entries[index].start as usize;
            (offset <= entries[index].size as usize).then_some(Point { wider, entry: index, offset: offset as u32 })
        };
        find(self, false).or_else(|| find(self.wider.get()?, true))
    }

    fn halt(&self, machine: &Machine, stop: Stop) -> Halt {
        let first = self.find(stop.at).expect("the handler made sure of this");
        let traps = self.at(first).tables.traps(first.entry);
        let trap = traps.iter().find(|t| t[0] == first.offset).map(|t| t[1] as u8);
        let failure = match trap {
            _ if stop.overflow => Failure::Recursion,
            Some(ROUTINE_FAILED) => stop.failure.expect("the routine said so"),
            Some(code) => Failure::ALL[code as usize],
            None => stop.failure.expect("the program stopped at an instruction that can't fail"),
        };
        let mut points = vec![first];
        let caller = |back: usize| self.call_before(back);
        if !self.has_frame(first) {
            // The caller's frame is still the current one.
            let back = if cfg!(target_arch = "aarch64") { Some(stop.link) } else { machine.read(stop.stack) };
            points.extend(back.and_then(caller));
        }
        // Each frame starts with the address of the frame above it and the return address.
        let mut frame = stop.frame;
        while let (Some(above), Some(back)) = (machine.read(frame), machine.read(frame + 8)) {
            // The return address can be in a routine that called a method of the program.
            points.extend(caller(back));
            frame = above;
        }
        let Stop { message, told, is_held, last_line, .. } = stop;
        Halt { failure, message, points, told, is_held, last_line }
    }

    /// A call belongs to the instruction before the one it returns to.
    fn call_before(&self, back: usize) -> Option<Point> {
        self.find(back).map(|point| Point { offset: point.offset - 1, ..point })
    }

    /// Whether the function has set up its frame when it gets to a point.
    fn has_frame(&self, point: Point) -> bool {
        if cfg!(target_arch = "aarch64") {
            // A function without calls has no frame. The others start with `stp x29, x30, [sp,
            // #-16]!` and `mov x29, sp`.
            let program = self.at(point);
            let code = &program.code.bytes()[program.tables.entries[point.entry].start as usize..];
            code.starts_with(&0xA9BF_7BFD_u32.to_le_bytes()) && point.offset >= 8
        } else {
            // The function starts with `push rbp` and `mov rbp, rsp`.
            point.offset >= 4
        }
    }

    /// The operation that an instruction belongs to. The very start of a function has none.
    fn origin(&self, point: Point) -> Option<Val> {
        let origins = self.at(point).tables.origins(point.entry);
        let next = origins.partition_point(|o| o[0] <= point.offset);
        let [_, end, op] = *origins[..next].last()?;
        (point.offset < end).then_some(Val(op))
    }

    /// Adds the places of a point: all of them, or if this isn't 0, only the one with this number.
    /// Returns the message of an `assert` there.
    fn add(
        &self,
        trace: &mut Trace<Step>,
        (point, wanted): (Point, usize),
        functions: &mut Functions,
    ) -> Option<String> {
        let origin = self.origin(point)?;
        let f = functions.get(self.at(point).tables.entries[point.entry].function & !WIDE);
        for (number, (function, span)) in (1..).zip(f.trace(origin)) {
            if wanted == 0 || wanted == number {
                trace.add(Step { function, span });
            }
        }
        match f.op(origin) {
            Op::Check(_, _, Some(text)) => Some(f.texts[text as usize].clone()),
            _ => None,
        }
    }

    /// Exceptions with places in the source. `ir` has to return functions exactly as they were when
    /// this program was compiled.
    pub fn raised(&self, told: &[Told], mut ir: impl FnMut(u32) -> Function) -> Vec<Raised<Step>> {
        self.with_places(told, &mut Functions { known: HashMap::new(), ir: &mut ir })
    }

    fn with_places(&self, told: &[Told], functions: &mut Functions) -> Vec<Raised<Step>> {
        let raised = told.iter().map(|told| {
            let mut trace = Trace::new();
            for &place in &told.places {
                let (back, wanted) = parts_of(place);
                if let Some(point) = self.call_before(back) {
                    self.add(&mut trace, (point, wanted), functions);
                }
            }
            Raised {
                trace,
                kind: told.kind.clone(),
                message: told.message.clone(),
                notes: told.notes.clone(),
                is_cause: told.is_cause,
                status: told.status,
                inner: told.inner.iter().map(|told| self.with_places(told, functions)).collect(),
            }
        });
        raised.collect()
    }

    /// Turns points in the code into places in the source, with `ir` as in [`Program::raised`].
    pub fn explain(&self, halt: &Halt, mut ir: impl FnMut(u32) -> Function) -> Reason {
        let mut functions = Functions { known: HashMap::new(), ir: &mut ir };
        let mut raised = self.with_places(&halt.told, &mut functions);
        let is_object = matches!(halt.failure, Failure::Raised | Failure::Passed);
        let mut trace = match raised.last_mut() {
            Some(last) if is_object => std::mem::take(&mut last.trace),
            _ => Trace::new(),
        };
        let mut message = halt.message.clone();
        for (index, &point) in halt.points.iter().enumerate() {
            // The exception has noted where it left the first function.
            if index > 0 || halt.failure != Failure::Passed {
                let said = self.add(&mut trace, (point, 0), &mut functions);
                message = said.filter(|_| index == 0).or(message);
            }
        }
        match raised.last_mut() {
            Some(last) if is_object => last.trace = trace,
            _ => raised.push(Raised::plain(trace, halt.failure, message)),
        }
        if let Some(last) = raised.last_mut() {
            last.notes += &halt.last_line;
        }
        let mut failure = halt.failure;
        if halt.is_held && failure.exception().is_some() {
            failure = Failure::NotYet;
            raised.push(Raised::plain(Trace::new(), failure, Some(HELD.into())));
        }
        Reason { failure, raised }
    }
}

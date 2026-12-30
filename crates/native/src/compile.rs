//! Compiles every function that the program can reach.

use crate::link::{BYTES, Piece, TEXTS};
use crate::translate::{Translator, Version};
use crate::{Program, link};
use cranelift_codegen::isa::{self, OwnedTargetIsa};
use cranelift_codegen::settings::{self, Configurable, Flags};
use cranelift_codegen::{Context, MachExceptionHandler, control::ControlPlane};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use typhon_check::Locals;
use typhon_ir::{Exits, Function, Growth, Numbers, Op, Outlook, Ranges, Val, WIDE, exits, layout, outlook, widen};

/// Each further thread is worth it for this many expressions, or for this many operations.
const EXPRS_PER_THREAD: usize = 10_000;
const OPS_PER_THREAD: usize = 2_000;

/// With more values than this alive at once, the fast register allocator is the slow one, because
/// it goes over all of them in each block.
const MOST_FOR_LEAST: usize = 200;

#[derive(Clone, Copy, Default)]
pub struct Options {
    /// The most threads to use. 0 means as many as the processor has.
    pub threads: usize,
    /// Also compile the wide versions of the functions, for ints beyond 64 bits. Without them, the
    /// program is compiled again when it needs one.
    pub wide: bool,
}

/// How much time to spend on compiling a function, by how much time the function will take when it
/// runs.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Debug)]
pub enum Effort {
    /// It runs once, so compiling it takes longer than running it.
    #[default]
    Least,
    /// It runs often but has no loop, so good register allocation matters most.
    Registers,
    /// It has a loop, so whatever can move out of the loop should.
    Most,
}

/// A function that is ready for the backend.
struct Body {
    /// The function with all of its checks.
    before: Function,
    ir: Function,
    ranges: Ranges,
    growth: Growth,
}

/// The wide version of a function, and the original operation that each of its own belongs to.
type WideBody = (Function, Vec<Val>);

/// Compiles a program. Functions that `old` already has are taken from there.
pub fn compile(program: &typhon_lower::Program, old: Option<&Program>, options: Options) -> Program {
    let most = most_threads(options.threads);
    let reachable = &program.compiled();
    let threads = threads_for(program).min(most);
    let bodies = parallel(threads, reachable.len(), || {
        let mut locals = Locals::new(&program.tree.symbols);
        move |index| lower(program, &mut locals, reachable[index])
    });

    // Functions that were inlined into all of their callers aren't needed.
    let mut place = vec![usize::MAX; program.signatures.len()];
    reachable.iter().enumerate().for_each(|(index, &function)| place[function as usize] = index);
    let growths: Vec<_> = reachable.iter().zip(&bodies).map(|(&function, body)| (function, &body.growth)).collect();
    let hooks: Vec<u32> = program.hooks.iter().map(|hooked| hooked.function).collect();
    let outlook = outlook(&growths, &hooks, place.len(), program.globals.len());
    let wide = parallel(if options.wide { threads } else { 1 }, reachable.len(), || {
        let (bodies, outlook) = (&bodies, &outlook);
        move |index| {
            let body: &Body = &bodies[index];
            let is_needed = options.wide && outlook.wide[reachable[index] as usize];
            is_needed.then(|| widen(&body.before, &exits(&body.before, &body.ir, outlook), outlook))
        }
    });
    let bodies = Bodies { bodies, wide, place };
    let mut needed = efforts(program, &bodies, &outlook);
    // The largest come first, so that no thread is left with a large one at the end.
    let size = |function: u32| bodies.version(function).ops.len();
    needed.sort_by_key(|&(function, _)| (std::cmp::Reverse(size(function)), function));
    let known: HashMap<u128, usize> = old.map(Program::known).unwrap_or_default();

    let work: usize = needed.iter().map(|&(function, _)| size(function)).sum();
    let threads = (work / OPS_PER_THREAD + 1).min(most).min(needed.len());
    let targets = [const { OnceLock::new() }; 3];
    let mut pieces = parallel(threads, needed.len(), || {
        let (mut context, targets, known, bodies) = (Context::new(), &targets, &known, &bodies);
        let (needed, outlook) = (&needed, &outlook);
        move |index| {
            let (function, mut effort) = needed[index];
            let ir = bodies.version(function);
            let mut hasher = ir.fingerprint(&program.signatures);
            let mut found = Exits::default();
            if function < WIDE {
                let body = bodies.of(function);
                found = exits(&body.before, ir, outlook);
                // The exits come last in the code, so the values that they need stay alive up to
                // there.
                if found.size() > MOST_FOR_LEAST {
                    effort = effort.max(Effort::Registers);
                }
                found.all.iter().for_each(|exit| {
                    hasher.add(exit.point() as u64);
                    found.needs(exit).iter().for_each(|v| hasher.add(v.0 as u64));
                });
                hasher.add(outlook.fills[function as usize] as u64);
            }
            hasher.add(effort as u64);
            let fingerprint = hasher.finish();
            if let (Some(old), Some(&index)) = (old, known.get(&fingerprint)) {
                return old.piece(index, function, ir.callees().all);
            }
            let isa = targets[effort as usize].get_or_init(|| target(effort));
            let version = match function < WIDE {
                true => Version::Fast {
                    ranges: &bodies.of(function).ranges,
                    exits: &found,
                    fills: outlook.fills[function as usize],
                },
                false => Version::Wide { from: &bodies.wide_of(function - WIDE).expect("it was asked for").1 },
            };
            assemble(program, function, ir, version, fingerprint, isa, &mut context)
        }
    });
    pieces.sort_unstable_by_key(|piece| piece.function);
    link::link(pieces, program, &outlook, options.wide)
}

struct Bodies {
    bodies: Vec<Body>,
    wide: Vec<Option<WideBody>>,
    /// The index of each function in the lists above.
    place: Vec<usize>,
}

impl Bodies {
    fn of(&self, function: u32) -> &Body {
        &self.bodies[self.place[function as usize]]
    }

    fn wide_of(&self, function: u32) -> Option<&WideBody> {
        self.wide[self.place[function as usize]].as_ref()
    }

    fn version(&self, function: u32) -> &Function {
        match function.checked_sub(WIDE) {
            Some(function) => &self.wide_of(function).expect("only existing versions are asked for").0,
            None => &self.of(function).ir,
        }
    }
}

fn most_threads(wanted: usize) -> usize {
    match wanted {
        0 => std::thread::available_parallelism().map_or(1, |n| n.get()),
        most => most,
    }
}

/// The number of threads that are worth it to go over all functions of a program once.
fn threads_for(program: &typhon_lower::Program) -> usize {
    program.size() / EXPRS_PER_THREAD + 1
}

/// Calls `look` with each of these functions, on as many threads as they are worth.
pub fn for_each<T: Send>(
    program: &typhon_lower::Program,
    functions: &[u32],
    look: impl Fn(&mut Locals, u32) -> T + Sync,
) -> Vec<T> {
    let look = &look;
    parallel(threads_for(program).min(most_threads(0)), functions.len(), || {
        let mut locals = Locals::new(&program.tree.symbols);
        move |index| look(&mut locals, functions[index])
    })
}

/// Calls the function that `worker` makes with every index below `count`, on several threads, and
/// returns the results in order.
fn parallel<T: Send, F: FnMut(usize) -> T>(threads: usize, count: usize, worker: impl Fn() -> F + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let run = || {
        let mut work = worker();
        let indices = std::iter::from_fn(|| Some(next.fetch_add(1, Ordering::Relaxed)).filter(|i| *i < count));
        indices.map(|index| (index, work(index))).collect::<Vec<_>>()
    };
    let mut results = std::thread::scope(|scope| {
        let others: Vec<_> = (1..threads).map(|_| scope.spawn(run)).collect();
        let mut results = run();
        for other in others {
            results.extend(other.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)));
        }
        results
    });
    results.sort_unstable_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

fn lower(program: &typhon_lower::Program, locals: &mut Locals, function: u32) -> Body {
    let mut ir = program.function(function, locals);
    if cfg!(debug_assertions) {
        typhon_ir::verify(&ir, &program.signatures, program.layouts());
    }
    let before = ir.clone();
    let ranges = typhon_ir::ranges(&mut ir, |_| {});
    if cfg!(debug_assertions) {
        typhon_ir::verify(&ir, &program.signatures, program.layouts());
    }
    let growth = Growth::of(&before, &ir);
    Body { before, ir, ranges, growth }
}

/// Follows the calls that are left, to find out which functions are needed and which run often.
fn efforts(program: &typhon_lower::Program, bodies: &Bodies, outlook: &Outlook) -> Vec<(u32, Effort)> {
    let mut efforts: [Vec<Option<Effort>>; 2] = std::array::from_fn(|_| vec![None; bodies.place.len()]);
    let mut open = vec![(program.module(), Effort::Least)];
    // The runtime probably calls the methods of many objects.
    open.extend(program.hooks.iter().map(|hooked| (hooked.function, Effort::Registers)));
    // While objects have large numbers, the runtime calls these in their wide version.
    let looks = |hook: &u32| outlook.looks[*hook as usize] && bodies.wide_of(*hook).is_some();
    let careful = program.hooks.iter().map(|hooked| hooked.function).filter(looks);
    open.extend(careful.map(|hook| (hook | WIDE, Effort::Registers)));
    while let Some((version, reason)) = open.pop() {
        let (f, function) = (bodies.version(version), version & !WIDE);
        // The wide version has the same loops, but no list of them.
        let effort = if bodies.of(function).ir.loops.is_empty() { reason } else { Effort::Most };
        let known = &mut efforts[(version >= WIDE) as usize][function as usize];
        if *known >= Some(effort) {
            // Only recursion comes back here with a higher effort.
            continue;
        }
        *known = Some(effort);
        if version < WIDE && outlook.leaves[function as usize] && bodies.wide_of(function).is_some() {
            open.push((version | WIDE, reason));
        }
        let mut repeats = vec![version >= WIDE && effort == Effort::Most; f.blocks.len()];
        f.loops.iter().for_each(|l| repeats[l.header.0 as usize..l.end.0 as usize].fill(true));
        let mut calls = Numbers::default();
        for block in f.all_blocks() {
            for v in f.body(block) {
                let (callee, is_wide) = match f.op(v) {
                    Op::Call(callee, _) => (callee, false),
                    Op::Wide(callee, ..) => (callee, true),
                    _ => continue,
                };
                let often = reason > Effort::Least || repeats[block.0 as usize] || callee == function;
                let before = calls.all.len();
                if calls.number(callee << 1 | often as u32) == before || is_wide {
                    let effort = if often { Effort::Registers } else { Effort::Least };
                    open.push((callee, effort));
                    if is_wide {
                        open.push((callee | WIDE, effort));
                    }
                }
            }
        }
    }
    let [fast, wide] = efforts;
    let versions = fast.into_iter().zip(0..).chain(wide.into_iter().zip(WIDE..));
    versions.filter_map(|(effort, version)| Some((version, effort?))).collect()
}

fn target(effort: Effort) -> OwnedTargetIsa {
    let mut flags = settings::builder();
    let mut set = |name, value| flags.set(name, value).expect("the setting exists");
    set("opt_level", if effort == Effort::Most { "speed" } else { "none" });
    set("regalloc_algorithm", if effort == Effort::Least { "single_pass" } else { "backtracking" });
    set("enable_pinned_reg", "true");
    set("unwind_info", "false");
    set("enable_verifier", if cfg!(debug_assertions) { "true" } else { "false" });
    // Functions with huge frames touch the stack at every half megabyte, so none can skip the guard
    // page.
    set("enable_probestack", "true");
    set("probestack_strategy", "inline");
    set("probestack_size_log2", "19");
    // On ARM, tracebacks also work without a frame. See `trace.rs`.
    set("preserve_frame_pointers", if cfg!(target_arch = "aarch64") { "false" } else { "true" });
    let isa = isa::lookup_by_name(std::env::consts::ARCH).expect("this processor is supported");
    #[cfg(target_arch = "x86_64")]
    let isa = {
        assert!(is_x86_feature_detected!("sse4.2"), "`typhon run` needs a processor from 2011 or later");
        let mut isa = isa;
        // Without SSE 4.1, rounding a float would be a call.
        isa.enable("x86-64-v2").expect("the setting exists");
        isa
    };
    isa.finish(Flags::new(flags)).expect("the settings fit together")
}

fn assemble(
    program: &typhon_lower::Program,
    function: u32,
    ir: &Function,
    version: Version,
    fingerprint: u128,
    isa: &OwnedTargetIsa,
    context: &mut Context,
) -> Piece {
    context.clear();
    let translator = Translator::new(&mut context.func, &**isa, ir, version, &program.signatures);
    let callees = translator.run(function & !WIDE);
    if let Err(problem) = context.compile(&**isa, &mut ControlPlane::default()) {
        panic!("the backend rejected `{}`: {:?}", ir.name, problem.inner);
    }
    let compiled = context.compiled_code().expect("it was just compiled");
    let buffer = &compiled.buffer;
    // The texts of the function come right after its code. Only texts that are used as values need
    // the layout of an object.
    let mut code = buffer.data().to_vec();
    let mut texts = vec![0; ir.texts.len()];
    let names = |space| {
        move |op: &Op| match (*op, space) {
            (Op::Text(text), TEXTS) | (Op::Print(text) | Op::Huge(text), BYTES) => Some(text as usize),
            _ => None,
        }
    };
    for text in ir.ops.iter().filter_map(names(TEXTS)) {
        code.resize(code.len().next_multiple_of(8), 0);
        texts[text] = code.len() as u32 + layout::BYTES;
        code.extend(layout::literal(&ir.texts[text]));
    }
    let mut wholes: Vec<(u16, u32)> = vec![];
    for op in &ir.ops {
        if let Op::Whole(shape) = *op
            && wholes.iter().all(|whole| whole.0 != shape.0)
        {
            code.resize(code.len().next_multiple_of(8), 0);
            wholes.push((shape.0, code.len() as u32));
            code.extend(layout::whole(shape).to_le_bytes());
        }
    }
    let mut tables = vec![];
    for table in &ir.tables {
        code.resize(code.len().next_multiple_of(8), 0);
        tables.push(code.len() as u32);
        code.extend(table);
    }
    for text in ir.ops.iter().filter_map(names(BYTES)) {
        texts[text] = code.len() as u32;
        code.extend(ir.texts[text].as_bytes());
    }
    let handlers = buffer.call_sites().filter_map(|site| match site.exception_handlers {
        [] => None,
        [MachExceptionHandler::Default(handler)] => Some([site.ret_addr, handler.as_offset()]),
        other => unreachable!("no call has more than one handler: {other:?}"),
    });
    let origins = buffer.get_srclocs_sorted().iter().map(|s| (s.start, s.end, s.loc.as_abs()));
    Piece {
        function,
        fingerprint,
        code,
        links: link::links(buffer.relocs(), &context.func, &texts, &wholes, &tables),
        callees,
        traps: buffer.traps().iter().map(|t| [t.offset, t.code.as_raw().get() as u32]).collect(),
        handlers: handlers.collect(),
        origins: origins.filter(|o| !o.2.is_default()).map(|(start, end, op)| [start, end, op.bits()]).collect(),
    }
}

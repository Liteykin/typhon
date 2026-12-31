//! Compiles every function that the program can reach.

use crate::Program;
use crate::code::{self, Look, Native, Version};
use crate::link::{self, Piece};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use typhon_check::Locals;
use typhon_ir::{Exits, Function, Growth, Outlook, Ranges, Val, WIDE, exits, outlook, widen};
use typhon_runtime::Objects;

/// Each further thread is worth it for this many expressions, or for this many operations.
const EXPRS_PER_THREAD: usize = 10_000;
const OPS_PER_THREAD: usize = 8_000;

#[derive(Clone, Copy, Default)]
pub struct Options {
    /// The most threads to use. 0 means as many as the processor has.
    pub threads: usize,
    /// Also compile the wide versions of the functions, for ints beyond 64 bits. Without them, the
    /// program is compiled again when it needs one.
    pub wide: bool,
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
    #[cfg(target_arch = "x86_64")]
    assert!(is_x86_feature_detected!("sse4.2"), "`typhon run` needs a processor from 2011 or later");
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
    let outlook = outlook(&growths, &program.hook_functions(), place.len(), program.globals.len());
    let wide = parallel(if options.wide { threads } else { 1 }, reachable.len(), || {
        let (bodies, outlook) = (&bodies, &outlook);
        move |index| {
            let body: &Body = &bodies[index];
            let is_needed = options.wide && outlook.wide[reachable[index] as usize];
            let wide = is_needed.then(|| widen(&body.before, &exits(&body.before, &body.ir, outlook), outlook));
            if let Some((wide, _)) = wide.as_ref().filter(|_| cfg!(debug_assertions)) {
                typhon_ir::verify(wide, &program.signatures, program.layouts());
            }
            wide
        }
    });
    let bodies = Bodies { bodies, wide, place };
    let mut needed = needed(program, &bodies, &outlook);
    // The largest come first, so that no thread is left with a large one at the end.
    let size = |function: u32| bodies.version(function).ops.len();
    needed.sort_by_key(|&function| (std::cmp::Reverse(size(function)), function));
    let known: HashMap<u128, usize> = old.map(Program::known).unwrap_or_default();

    let looks = &Look::all(&Objects::new(program.layouts().to_vec()));
    let work: usize = needed.iter().map(|&function| size(function)).sum();
    let threads = (work / OPS_PER_THREAD + 1).min(most).min(needed.len());
    let mut pieces = parallel(threads, needed.len(), || {
        let (known, bodies, needed, outlook) = (&known, &bodies, &needed, &outlook);
        move |index| {
            let function = needed[index];
            let ir = bodies.version(function);
            let mut hasher = ir.fingerprint(&program.signatures);
            Look::of(ir, looks).for_each(|look| hasher.add(look));
            let mut found = Exits::default();
            if function < WIDE {
                let body = bodies.of(function);
                found = exits(&body.before, ir, outlook);
                found.all.iter().for_each(|exit| {
                    hasher.add(exit.point() as u64);
                    found.needs(exit).iter().for_each(|v| hasher.add(v.0 as u64));
                });
                hasher.add(outlook.fills[function as usize] as u64);
            }
            let fingerprint = hasher.finish();
            if let (Some(old), Some(&index)) = (old, known.get(&fingerprint)) {
                return old.piece(index, function, ir.callees().all);
            }
            let version = match function < WIDE {
                true => Version::Fast {
                    ranges: &bodies.of(function).ranges,
                    exits: &found,
                    fills: outlook.fills[function as usize],
                },
                false => Version::Wide { from: &bodies.wide_of(function - WIDE).expect("it was asked for").1 },
            };
            Piece { function, fingerprint, written: code::compile::<Native>(ir, version, looks) }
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

/// Follows the calls that are left, to find out which versions of which functions are needed.
fn needed(program: &typhon_lower::Program, bodies: &Bodies, outlook: &Outlook) -> Vec<u32> {
    let mut seen = [vec![false; bodies.place.len()], vec![false; bodies.place.len()]];
    let mut open = vec![program.module()];
    open.extend(program.hooks.iter().map(|hooked| hooked.function));
    // While objects have large numbers, the runtime calls these in their wide version.
    let looks = |hook: &u32| outlook.looks[*hook as usize] && bodies.wide_of(*hook).is_some();
    open.extend(program.hooks.iter().map(|hooked| hooked.function).filter(looks).map(|hook| hook | WIDE));
    let mut needed = vec![];
    while let Some(version) = open.pop() {
        let function = version & !WIDE;
        if std::mem::replace(&mut seen[(version >= WIDE) as usize][function as usize], true) {
            continue;
        }
        needed.push(version);
        if version < WIDE && outlook.leaves[function as usize] && bodies.wide_of(function).is_some() {
            open.push(version | WIDE);
        }
        open.extend(bodies.version(version).callees().all);
    }
    needed
}

//! Removes objects that the program can't observe.
//!
//! If a function makes an object and only sets and reads its attributes, the attributes become
//! values of the function. The same goes for an exception that is caught where it was raised, as
//! long as the handler only reads what is in it.

use crate::live::{Edges, live_with_loops};
use crate::rebuild::Rebuild;
use crate::{Binary, Block, Counter, End, Function, List, Loop, Op, Order, Routine, Target, Unary, Val};
use std::collections::HashMap;
use std::ops::Range;
use typhon_abi::layout::exception;
use typhon_base::Set;

/// The attributes of an exception that say where it was raised, and what else was being handled.
/// The runtime sets them, not the program.
const HIDDEN: Range<u32> = exception::CAUSE..exception::TRACE + 8;

/// One of the operations that use an object.
struct Use {
    of: Val,
    /// The operation that uses it, or `None` for a jump that passes it on.
    by: Option<Val>,
}

/// Turns the attributes of such objects into values. An object that was in one of them can be the
/// next.
pub fn vanish(f: &mut Function) {
    // Most functions make no objects, so this has to be cheap. And if some do something before they
    // go away, it matters when that is.
    if !f.ops.iter().any(is_new) || *f.ending != Set::default() {
        return;
    }
    // Operations that aren't needed would count as uses.
    let live = live_with_loops(f);
    f.ops.iter_mut().zip(live).filter(|(op, live)| !live && **op != Op::Param).for_each(|(op, _)| *op = Op::Gone);
    skip_handling(f);
    if let Some(new) = catch_early(f) {
        *f = new;
    }
    while leave_out(f) {}
}

fn is_new(op: &Op) -> bool {
    matches!(op, Op::Runtime(Routine::New | Routine::NewError | Routine::Catch, _))
}

/// The items about one value, where all of them are in the order of what they are about.
fn about<T>(all: &[T], v: Val, of: impl Fn(&T) -> Val) -> &[T] {
    let start = all.partition_point(|one| of(one) < v);
    &all[start..start + all[start..].partition_point(|one| of(one) == v)]
}

/// Removes some of these objects. Returns whether there were any.
fn leave_out(f: &mut Function) -> bool {
    let found: Vec<Val> = (0..f.ops.len() as u32).map(Val).filter(|&v| is_new(&f.op(v))).collect();
    if found.iter().all(|&v| is_caught(f, v)) {
        return false;
    }
    let (ways, mut uses) = (ways(f), vec![]);
    for block in f.all_blocks().filter(|block| ways[block.0 as usize] > 0) {
        for v in f.body(block) {
            f.uses(f.op(v), |of| {
                if found.binary_search(&of).is_ok() {
                    uses.push(Use { of, by: Some(v) });
                }
            });
        }
        let end = f.block(block).end;
        let mut leaves = |of: Val| {
            if found.binary_search(&of).is_ok() {
                uses.push(Use { of, by: None });
            }
        };
        end.targets().for_each(|to| f.list(to.args).iter().for_each(|&of| leaves(of)));
        if let End::Return(Some(of)) = end {
            leaves(of);
        }
    }
    uses.sort_by_key(|u| u.of);
    let mut moved = vec![];
    for (number, &op) in f.ops.iter().enumerate() {
        if let Op::Unary(Unary::Moved, of) = op {
            moved.push((of, Val(number as u32)));
        }
    }
    moved.sort_unstable();
    // The value that replaces each one that is gone, and whether a value replaces one.
    let mut instead: Vec<Option<Val>> = vec![None; f.ops.len()];
    let mut replaces = vec![false; f.ops.len()];
    let mut is_done = false;
    for &object in &found {
        // `uses` doesn't have the uses of an object that replaces such a value.
        if !replaces[object.0 as usize]
            && !is_caught(f, object)
            && let Some(plan) = Plan::new(f, &ways, &uses, &moved, object)
        {
            is_done = true;
            plan.gone.into_iter().for_each(|v| f.ops[v.0 as usize] = Op::Gone);
            plan.tests.into_iter().for_each(|(v, answer)| f.ops[v.0 as usize] = Op::Bool(answer));
            for (v, value) in plan.read {
                instead[v.0 as usize] = Some(value);
                replaces[value.0 as usize] = true;
            }
        }
    }
    if !is_done {
        return false;
    }
    let find = |mut v: Val| {
        while let Some(value) = instead[v.0 as usize] {
            v = value;
        }
        v
    };
    f.ops.iter_mut().for_each(|op| *op = op.with(find));
    f.lists.iter_mut().for_each(|v| *v = find(*v));
    for block in &mut f.blocks {
        block.end = match block.end {
            End::Branch(test, yes, no) => End::Branch(find(test), yes, no),
            End::Return(Some(value)) => End::Return(Some(find(value))),
            end => end,
        };
    }
    for counter in f.loops.iter_mut().filter_map(|l| l.counter.as_mut()) {
        for v in [&mut counter.param, &mut counter.low, &mut counter.high, &mut counter.step] {
            *v = find(*v);
        }
    }
    true
}

/// A handler that gets the attributes of an exception instead of the exception.
struct Handler {
    block: Block,
    caught: Val,
    /// The attributes that it reads, each with an operation that reads it.
    read: Vec<(u32, Val)>,
}

/// If several jumps lead to a handler that only reads some attributes, each of them reads these and
/// passes them on. A jump from where the exception is made then doesn't need the exception itself.
fn catch_early(f: &Function) -> Option<Function> {
    let (ways, edges) = (ways(f), Edges::new(f));
    let throws = |block: Block| f.body(block).any(|v| matches!(f.op(v), Op::Runtime(Routine::Throw, _)));
    let mut handlers: Vec<Handler> = vec![];
    for block in f.all_blocks().filter(|block| ways[block.0 as usize] > 1) {
        let first = f.body(block).find(|&v| !matches!(f.op(v), Op::Gone));
        let Some(caught) = first.filter(|&v| matches!(f.op(v), Op::Runtime(Routine::Catch, _))) else { continue };
        let from: Vec<Block> = edges.of(block).map(|(from, _)| from).collect();
        let is_jump = |from: &Block| matches!(f.block(*from).end, End::Jump(_));
        if from.iter().all(is_jump) && from.iter().any(|&from| throws(from)) {
            handlers.push(Handler { block, caught, read: vec![] });
        }
    }
    if handlers.is_empty() {
        return None;
    }
    let mut is_seen = vec![false; handlers.len()];
    for block in f.all_blocks() {
        let mut note = |v: Val, by: Option<Val>| {
            let Ok(index) = handlers.binary_search_by_key(&v, |handler| handler.caught) else { return };
            match by.map(|by| (by, f.op(by))) {
                Some((by, Op::Get(_, offset))) if !HIDDEN.contains(&offset) => {
                    let read = &mut handlers[index].read;
                    match read.iter().find(|known| known.0 == offset) {
                        Some(known) => is_seen[index] |= f.ty(known.1) != f.ty(by),
                        None => read.push((offset, by)),
                    }
                }
                _ => is_seen[index] = true,
            }
        };
        f.body(block).for_each(|by| f.uses(f.op(by), |v| note(v, Some(by))));
        let end = f.block(block).end;
        end.targets().for_each(|to| f.list(to.args).iter().for_each(|&v| note(v, None)));
        if let End::Return(Some(v)) = end {
            note(v, None);
        }
    }
    let mut is_seen = is_seen.into_iter();
    handlers.retain(|_| !is_seen.next().expect("there is one for each"));
    (!handlers.is_empty()).then(|| passed_on(f, &handlers))
}

/// The function with the exceptions caught before the jumps to these handlers.
fn passed_on(f: &Function, handlers: &[Handler]) -> Function {
    let mut to = Rebuild::new(f);
    let mut values = vec![Val(u32::MAX); f.ops.len()];
    let handler_at = |block: Block| handlers.binary_search_by_key(&block.0, |handler| handler.block.0).ok();
    // The parameters that get an attribute of an exception.
    let mut given: HashMap<(Val, u32), Val> = HashMap::new();
    for block in f.all_blocks() {
        let data = *f.block(block);
        to.place = data.place;
        to.start(data.parent);
        for v in f.params(block) {
            to.now = v;
            values[v.0 as usize] = to.param(f.ty(v));
        }
        if let Some(handler) = handler_at(block).map(|index| &handlers[index]) {
            for &(offset, v) in &handler.read {
                to.now = v;
                given.insert((handler.caught, offset), to.param(f.ty(v)));
            }
        }
        for v in f.body(block) {
            to.now = v;
            let op = match f.op(v) {
                Op::Get(object, offset) if let Some(&known) = given.get(&(object, offset)) => {
                    values[v.0 as usize] = known;
                    continue;
                }
                Op::Runtime(Routine::Catch, _)
                    if handlers.binary_search_by_key(&v, |handler| handler.caught).is_ok() =>
                {
                    Op::Gone
                }
                Op::Call(callee, args) => Op::Call(callee, copied(&mut to, args, &values)),
                Op::Wide(callee, args, is_careful) => Op::Wide(callee, copied(&mut to, args, &values), is_careful),
                Op::Runtime(routine, args) => Op::Runtime(routine, copied(&mut to, args, &values)),
                Op::Group(args) => Op::Group(copied(&mut to, args, &values)),
                op => op.with(|v| values[v.0 as usize]),
            };
            values[v.0 as usize] = to.emit(op, f.ty(v));
        }
        let end = match data.end {
            End::Jump(target) => {
                let mut args: Vec<Val> = f.list(target.args).iter().map(|v| values[v.0 as usize]).collect();
                if let Some(handler) = handler_at(target.block).map(|index| &handlers[index]) {
                    to.now = handler.caught;
                    let none = to.list([]);
                    let caught = to.emit(Op::Runtime(Routine::Catch, none), f.ty(handler.caught));
                    let get = |&(offset, v): &(u32, Val)| to.emit(Op::Get(caught, offset), f.ty(v));
                    args.extend(handler.read.iter().map(get).collect::<Vec<_>>());
                }
                End::Jump(Target { args: to.list(args), ..target })
            }
            End::Branch(test, yes, no) => {
                let [yes, no] = [yes, no].map(|way| Target { args: copied(&mut to, way.args, &values), ..way });
                End::Branch(values[test.0 as usize], yes, no)
            }
            End::Return(v) => End::Return(v.map(|v| values[v.0 as usize])),
            end => end,
        };
        to.end(end);
    }
    let new = |v: Val| values[v.0 as usize];
    let counter = |c: Counter| Counter { param: new(c.param), low: new(c.low), high: new(c.high), step: new(c.step) };
    to.new.loops = f.loops.iter().map(|l| Loop { counter: l.counter.map(counter), ..*l }).collect();
    to.new
}

fn copied(to: &mut Rebuild, list: List, values: &[Val]) -> List {
    let all: Vec<Val> = to.old.list(list).iter().map(|v| values[v.0 as usize]).collect();
    to.list(all)
}

/// The number of jumps to each block from blocks that can be reached themselves.
fn ways(f: &Function) -> Vec<u32> {
    let mut ways = vec![0; f.blocks.len()];
    let mut open = vec![Block(0)];
    while let Some(block) = open.pop() {
        let count = &mut ways[block.0 as usize];
        *count += 1;
        if *count == 1 {
            open.extend(f.block(block).end.targets().map(|to| to.block));
        }
    }
    ways
}

fn is_caught(f: &Function, v: Val) -> bool {
    matches!(f.op(v), Op::Runtime(Routine::Catch, _) | Op::Gone)
}

/// The exception that is being handled only matters if another one is raised meanwhile.
fn skip_handling(f: &mut Function) {
    for block in f.all_blocks() {
        let mut start = None;
        for v in f.body(block) {
            match f.op(v) {
                Op::Runtime(Routine::Handle, _) => start = Some(v),
                Op::Runtime(Routine::Handled, _) => {
                    if let Some(start) = start.take() {
                        (f.ops[start.0 as usize], f.ops[v.0 as usize]) = (Op::Gone, Op::Gone);
                    }
                }
                op if !cannot_raise(f, op) => start = None,
                _ => {}
            }
        }
    }
}

fn cannot_raise(f: &Function, op: Op) -> bool {
    match op {
        Op::Runtime(routine, _) => {
            use Routine::*;
            let is_raising = routine.fails() || routine.grows() || f.asks && routine.asks();
            !is_raising && !matches!(routine, Fail | Throw | Note | Forget | ForgetNote | Again | Catch | Raised)
        }
        Op::Set(..) | Op::SetLength(..) | Op::Put(..) | Op::Store(..) | Op::Print(_) | Op::Huge(_) => true,
        Op::Unary(Unary::Moved, _) | Op::Binary(Binary::CheckedAdd | Binary::CheckedSub | Binary::CheckedMul, ..) => {
            true
        }
        Op::Failed(_) => false,
        op => !op.has_effect(),
    }
}

/// What to change so that an object isn't needed.
#[derive(Default)]
struct Plan {
    gone: Vec<Val>,
    /// Operations that read an attribute, and the value of the attribute.
    read: Vec<(Val, Val)>,
    /// Tests whether the object is there, and their answers.
    tests: Vec<(Val, bool)>,
}

impl Plan {
    /// `uses` and `moved`, the operations that move something out of a value, are in the order of
    /// what they use.
    fn new(f: &Function, ways: &[u32], uses: &[Use], moved: &[(Val, Val)], object: Val) -> Option<Plan> {
        let Op::Runtime(routine, args) = f.op(object) else { unreachable!("the caller has checked this") };
        let mut plan = Plan { gone: vec![object], ..Plan::default() };
        // The attributes that are set: the offset, the operation and the value.
        let mut set: Vec<(u32, Val, Val)> = vec![];
        if routine == Routine::NewError {
            let args = f.list(args);
            set.extend([(exception::TEXT, object, args[1]), (exception::ARGS, object, args[2])]);
        }
        let mut names = vec![object];
        let mut reads = vec![];
        while let Some(name) = names.pop() {
            for of_it in about(uses, name, |u| u.of) {
                let by = of_it.by?;
                match f.op(by) {
                    Op::Get(_, offset) => reads.push((offset, by)),
                    Op::Set(to, offset, value) if to == name && value != name => {
                        set.push((offset, by, value));
                        plan.gone.push(by);
                    }
                    Op::Compare(order @ (Order::Eq | Order::Ne), a, b)
                        if [a, b].iter().any(|&v| f.op(v) == Op::Null) =>
                    {
                        plan.tests.push((by, order == Order::Ne));
                    }
                    Op::Runtime(Routine::Throw, _) => {
                        let caught = caught(f, ways, by)?;
                        plan.gone.extend([by, caught]);
                        names.push(caught);
                    }
                    Op::Gone => {}
                    _ => return None,
                }
            }
        }
        for (offset, read) in reads {
            if routine == Routine::NewError && HIDDEN.contains(&offset) {
                return None;
            }
            let value = last_set(f, &set, offset, read, object)?;
            if f.ty(value) != f.ty(read) {
                return None;
            }
            plan.gone.push(read);
            plan.read.push((read, value));
            // An object that doesn't exist needs nothing moved out of it.
            for &(_, v) in about(moved, read, |one| one.0) {
                plan.gone.push(v);
                plan.read.push((v, value));
            }
        }
        Some(plan)
    }
}

/// The operation that catches what another one throws, if no other way leads there.
fn caught(f: &Function, ways: &[u32], throw: Val) -> Option<Val> {
    let from = f.home(throw);
    let is_quiet = |v: Val| matches!(f.op(v), Op::Gone) || f.op(v).is_constant();
    let is_catch = |v: &Val| matches!(f.op(*v), Op::Runtime(Routine::Catch, _));
    if let Some(next) = f.body(from).find(|&v| v > throw && !is_quiet(v)) {
        return Some(next).filter(is_catch);
    }
    let End::Jump(to) = f.block(from).end else { return None };
    if ways[to.block.0 as usize] != 1 {
        return None;
    }
    f.body(to.block).find(|&v| !is_quiet(v)).filter(is_catch)
}

/// The value of an attribute where it is read. It is only known if everything that sets the
/// attribute comes first on every way there.
fn last_set(f: &Function, set: &[(u32, Val, Val)], offset: u32, read: Val, object: Val) -> Option<Val> {
    let here = f.home(read);
    let mut last: Option<(Val, Val)> = None;
    for &(_, by, value) in set.iter().filter(|(at, ..)| *at == offset) {
        let there = f.home(by);
        if there == here && by > read {
            // It only comes later if there is a new object in each round of a loop.
            if f.home(object) == here {
                continue;
            }
            return None;
        }
        if !comes_before(f, there, here) {
            return None;
        }
        if last.is_none_or(|(old, _)| old < by) {
            last = Some((by, value));
        }
    }
    last.map(|(_, value)| value)
}

/// Whether every way to a block goes through another one, or both are the same.
fn comes_before(f: &Function, first: Block, mut block: Block) -> bool {
    while block > first {
        block = f.block(block).parent;
    }
    block == first
}

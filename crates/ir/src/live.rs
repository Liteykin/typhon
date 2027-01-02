//! Which operations matter, and which values are still needed at a certain point.
//!
//! An operation matters if it does something, or if an operation that matters uses its result.

use crate::wide::{Outlook, asks, list_of, makes, matters};
use crate::{Binary, Block, End, Function, List, Op, Routine, Type, Unary, Val};

/// The jumps into each block, and the values that they pass on.
pub(crate) struct Edges {
    /// The index of the first jump into each block. Each jump has the index of the next one.
    first: Vec<u32>,
    all: Vec<(Block, List, u32)>,
}

impl Edges {
    pub fn new(f: &Function) -> Edges {
        let mut edges = Edges { first: vec![u32::MAX; f.blocks.len()], all: Vec::with_capacity(2 * f.blocks.len()) };
        for from in f.all_blocks() {
            for target in f.block(from).end.targets() {
                let first = &mut edges.first[target.block.0 as usize];
                edges.all.push((from, target.args, *first));
                *first = edges.all.len() as u32 - 1;
            }
        }
        edges
    }

    pub fn of(&self, block: Block) -> impl Iterator<Item = (Block, List)> {
        let mut at = self.first[block.0 as usize];
        std::iter::from_fn(move || {
            let &(from, args, next) = self.all.get(at as usize)?;
            at = next;
            Some((from, args))
        })
    }
}

/// Whether each operation is needed.
pub fn live(f: &Function) -> Vec<bool> {
    live_with(f, Op::has_effect, |_| &[])
}

/// The same for the wide version, before it gets its own operations. Only there, turning an int
/// into a float can fail.
pub(crate) fn live_when_wide(f: &Function) -> Vec<bool> {
    live_with(f, must_run_when_wide, |_| &[])
}

fn must_run_when_wide(op: Op) -> bool {
    op.has_effect() || matches!(op, Op::Unary(Unary::IntToFloat, _) | Op::Binary(Binary::Ratio | Binary::Quotient, ..))
}

/// The same, and keeps what is known about the counters of loops.
pub(crate) fn live_with_loops(f: &Function) -> Vec<bool> {
    let counters = f.loops.iter().filter_map(|l| l.counter).flat_map(|c| [c.param, c.low, c.high, c.step]);
    live_from(f, counters.collect(), must_run_when_wide, |_| &[])
}

/// The same, where some operations need more than the values they use.
fn live_with<'e>(f: &Function, must_run: impl Fn(Op) -> bool, more: impl Fn(Val) -> &'e [Val]) -> Vec<bool> {
    live_from(f, vec![], must_run, more)
}

fn live_from<'e>(
    f: &Function,
    mut open: Vec<Val>,
    must_run: impl Fn(Op) -> bool,
    more: impl Fn(Val) -> &'e [Val],
) -> Vec<bool> {
    let mut live = vec![false; f.ops.len()];
    let edges = Edges::new(f);
    for block in f.all_blocks() {
        match f.block(block).end {
            End::Branch(test, ..) => open.push(test),
            End::Return(Some(value)) => open.push(value),
            _ => {}
        }
        // The method that a routine calls can have effects, even if its result isn't used.
        let asks = |op: Op| f.asks && matches!(op, Op::Runtime(routine, _) if routine.asks());
        open.extend(f.body(block).filter(|&v| must_run(f.op(v)) || asks(f.op(v))));
    }
    while let Some(v) = open.pop() {
        if std::mem::replace(&mut live[v.0 as usize], true) {
            continue;
        }
        f.uses(f.op(v), |used| open.push(used));
        open.extend(more(v));
        if f.op(v) == Op::Param {
            let block = f.home(v);
            let index = (v.0 - f.block(block).first) as usize;
            if block.0 > 0 {
                open.extend(edges.of(block).map(|(_, args)| f.list(args)[index]));
            }
        }
    }
    live
}

/// For each of `count` stretches of code, the values from outside that it or a later stretch needs.
/// `uses` has the values that each stretch uses itself. The values are in the order of their
/// numbers.
pub(crate) fn needed_from_outside(
    count: usize,
    mut uses: Vec<(Val, u32)>,
    home: impl Fn(Val) -> u32,
    before: impl Fn(u32, &mut Vec<u32>),
) -> Vec<Vec<Val>> {
    uses.sort_unstable();
    uses.dedup();
    let mut needed = vec![vec![]; count];
    let mut seen = vec![u32::MAX; count];
    let mut open = vec![];
    for (v, user) in uses {
        let home = home(v);
        open.push(user);
        while let Some(at) = open.pop() {
            if at == home || seen[at as usize] == v.0 {
                continue;
            }
            seen[at as usize] = v.0;
            needed[at as usize].push(v);
            before(at, &mut open);
        }
    }
    needed
}

/// The block of each operation.
pub(crate) fn homes(f: &Function) -> Vec<u32> {
    let mut homes = Vec::with_capacity(f.ops.len());
    for next in 1..=f.blocks.len() {
        homes.resize(f.blocks.get(next).map_or(f.ops.len(), |b| b.first as usize), next as u32 - 1);
    }
    homes
}

/// The values that the end of a block uses. A value for a parameter only counts if the parameter is
/// `live`.
pub(crate) fn uses_at_end(f: &Function, end: End, live: &[bool], mut each: impl FnMut(Val)) {
    match end {
        End::Branch(test, ..) => each(test),
        End::Return(Some(value)) => each(value),
        _ => {}
    }
    for target in end.targets() {
        let args = f.list(target.args).iter().zip(f.params(target.block));
        args.filter(|(_, p)| live[p.0 as usize]).for_each(|(&a, _)| each(a));
    }
}

/// The original number, if an operation uses one that was adjusted: an index that counts from the
/// end, or a length that was raised to zero. The original has to fit in 64 bits as well.
pub(crate) fn asked(f: &Function, v: Val) -> Option<Val> {
    match f.op(v) {
        Op::Within(index, _) if let Op::Select(_, _, plain) = f.op(index) => Some(plain),
        Op::Runtime(Routine::ListNew | Routine::ListZeros, args)
            if let Op::Select(_, count, _) = f.op(f.list(args)[1]) =>
        {
            Some(count)
        }
        _ => None,
    }
}

/// The values that an operation uses in the wide version. An int in a list can be a large one
/// there, and finding that out takes the list.
pub(crate) fn uses_when_wide(f: &Function, v: Val, outlook: &Outlook, mut each: impl FnMut(Val)) {
    f.uses(f.op(v), &mut each);
    asked(f, v).into_iter().for_each(&mut each);
    let (items, ty) = match f.op(v) {
        Op::At(items, ..) => (items, f.ty(v)),
        Op::Put(items, _, a, _) => (items, f.ty(a)),
        _ => return,
    };
    if outlook.any && ty == Type::Int {
        list_of(f, items).into_iter().for_each(each);
    }
}

/// A point where the fast version of a function may have to go on in its wide version.
#[derive(Clone, Copy, Debug)]
pub struct Exit {
    pub at: Val,
    /// Whether the operation is done and the context has its result. Otherwise, the wide version
    /// starts with the operation.
    pub after: bool,
    needs: List,
}

impl Exit {
    /// The number of this point for the wide version. 0 is the start of the function.
    pub fn point(&self) -> i64 {
        2 * self.at.0 as i64 + 1 + self.after as i64
    }
}

/// What the fast version of a function has to compute, and where it may leave.
#[derive(Default)]
pub struct Exits {
    pub live: Vec<bool>,
    /// In the order of the operations.
    pub all: Vec<Exit>,
    values: Vec<Val>,
}

impl Exits {
    pub fn find(&self, at: Val) -> Option<&Exit> {
        self.all.binary_search_by_key(&at, |exit| exit.at).ok().map(|index| &self.all[index])
    }

    /// The values that the wide version needs to go on. It has all constants itself.
    pub fn needs(&self, exit: &Exit) -> &[Val] {
        &self.values[exit.needs.start as usize..(exit.needs.start + exit.needs.len) as usize]
    }
}

/// Whether the result of an operation can need more than 64 bits, as long as the operation still
/// has its check.
pub(crate) fn grows(f: &Function, v: Val) -> bool {
    use Binary::*;
    match f.op(v) {
        Op::Huge(_) | Op::Unary(Unary::CheckedAbsolute | Unary::CheckedTruncate, _) => true,
        Op::Binary(op, ..) => matches!(op, CheckedAdd | CheckedSub | CheckedMul | CheckedShl | CheckedFloorDiv),
        Op::Runtime(routine, _) => routine.grows(),
        _ => false,
    }
}

/// Whether the fast version can leave at an operation, and if so, whether it leaves after the
/// operation.
fn leaves(f: &Function, v: Val, outlook: &Outlook) -> Option<bool> {
    let is_int = |v: Val| f.ty(v) == Type::Int;
    let leaves = match f.op(v) {
        Op::Call(callee, _) => {
            let callee = callee as usize;
            return (is_int(v) && outlook.leaves[callee] || outlook.fills[callee]).then_some(true);
        }
        Op::Runtime(..) if outlook.asks && asks(f, v) || outlook.ends && f.can_end(v) || makes(f, v) => {
            return Some(true);
        }
        Op::Load(global) => is_int(v) && outlook.globals[global as usize],
        // The lowest number would look like the mark of a larger one.
        Op::Store(global, a) => {
            let could_be_lowest = !f.op(a).is_constant() || f.op(a) == Op::Int(i64::MIN);
            is_int(a) && outlook.globals[global as usize] && could_be_lowest
        }
        _ => grows(f, v),
    };
    leaves.then_some(false)
}

/// Finds the points where a function may leave its fast version `f`, and the values that it takes
/// along. `before` is the function with all of its checks, because the wide version is made from
/// that.
pub fn exits(before: &Function, f: &Function, outlook: &Outlook) -> Exits {
    let mut all: Vec<Exit> = (0..f.ops.len() as u32)
        .map(Val)
        .filter_map(|at| Some(Exit { at, after: leaves(f, at, outlook)?, needs: List::default() }))
        .collect();
    if all.is_empty() {
        return Exits { live: live(f), ..Exits::default() };
    }
    let (needed, home, edges) = (live_when_wide(before), homes(before), Edges::new(before));
    let matters = |v: &Val| matters(before, *v);
    let mut uses = vec![];
    for block in before.all_blocks() {
        let mut each = |v: Val| {
            if home[v.0 as usize] != block.0 && matters(&v) {
                uses.push((v, block.0));
            }
        };
        before.body(block).filter(|v| needed[v.0 as usize]).for_each(|v| uses_when_wide(before, v, outlook, &mut each));
        uses_at_end(before, before.block(block).end, &needed, each);
    }
    let from_outside = needed_from_outside(
        before.blocks.len(),
        uses,
        |v| home[v.0 as usize],
        |block, open| {
            open.extend(edges.of(Block(block)).map(|(from, _)| from.0));
        },
    );

    // Goes through each block backwards, from what is needed after it.
    let (mut values, mut set) = (vec![], Set::new(before.ops.len()));
    let mut rest = &mut all[..];
    while let Some(first) = rest.first() {
        let block = Block(home[first.at.0 as usize]);
        let data = before.block(block);
        let count = rest.partition_point(|exit| home[exit.at.0 as usize] == block.0);
        let mut here = rest.split_off_mut(..count).expect("there are that many");
        set.clear();
        data.end.targets().for_each(|t| from_outside[t.block.0 as usize].iter().for_each(|&v| set.add(v)));
        uses_at_end(before, data.end, &needed, |v| {
            if matters(&v) {
                set.add(v);
            }
        });
        for v in before.body(block).collect::<Vec<_>>().into_iter().rev() {
            set.remove(v);
            let exit = if here.last().is_some_and(|exit| exit.at == v) { here.split_off_last_mut() } else { None };
            let is_after = exit.as_ref().is_some_and(|exit| exit.after);
            let start = values.len() as u32;
            if is_after {
                values.extend(&set.all);
            }
            if needed[v.0 as usize] || exit.is_some() {
                uses_when_wide(before, v, outlook, |used| {
                    if matters(&used) {
                        set.add(used);
                    }
                });
            }
            if let Some(exit) = exit {
                if !is_after {
                    values.extend(&set.all);
                }
                exit.needs = List { start, len: values.len() as u32 - start };
            }
        }
    }
    let mut exits = Exits { live: vec![], all, values };
    exits.live = live_with(f, Op::has_effect, |v| exits.find(v).map_or(&[], |exit| exits.needs(exit)));
    exits.all.retain(|exit| exits.live[exit.at.0 as usize]);
    exits
}

/// A set of values without an order, where adding, removing and going through all is fast.
struct Set {
    all: Vec<Val>,
    /// The index of each value in `all`.
    place: Vec<u32>,
}

impl Set {
    const NOWHERE: u32 = u32::MAX;

    fn new(count: usize) -> Set {
        Set { all: vec![], place: vec![Set::NOWHERE; count] }
    }

    fn add(&mut self, v: Val) {
        if self.place[v.0 as usize] == Set::NOWHERE {
            self.place[v.0 as usize] = self.all.len() as u32;
            self.all.push(v);
        }
    }

    fn remove(&mut self, v: Val) {
        let place = std::mem::replace(&mut self.place[v.0 as usize], Set::NOWHERE);
        if place != Set::NOWHERE {
            self.all.swap_remove(place as usize);
            if let Some(moved) = self.all.get(place as usize) {
                self.place[moved.0 as usize] = place;
            }
        }
    }

    fn clear(&mut self) {
        self.all.drain(..).for_each(|v| self.place[v.0 as usize] = Set::NOWHERE);
    }
}

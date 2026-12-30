//! Loops that first run without their checks.
//!
//! A check that can stop the program or leave the function keeps LLVM from running several rounds
//! at once. If a loop has no effects outside of itself, it can run to its end and only note failed
//! checks. A single test afterwards says whether a check has failed. If so, the result is thrown
//! away, and the loop runs again with all of its checks, so that everything happens in the right
//! place.

use typhon_ir::{Binary, Block, Counter, End, Exits, Failure, Function, Op, Order, Type, Unary, Val};

/// A loop with everything inside of it that gets a copy without checks.
pub struct Trial {
    pub header: Block,
    /// The first block after the loop.
    pub end: Block,
    /// The block that the only jump out of the loop leads to, and the block with that jump.
    pub done: Block,
    pub last: Block,
    /// Its own counter, if there are sums.
    pub counter: Counter,
    /// The parameters of its header that it adds something to in every round.
    pub sums: Vec<Val>,
    /// The operations that do that, each with the value that it adds.
    pub adds: Vec<(Val, Val)>,
}

impl Trial {
    pub fn has(&self, block: Block) -> bool {
        (self.header..self.end).contains(&block)
    }
}

/// The most additions in one round that still leave enough room.
pub const MOST_ADDS: usize = 4;

/// Which blocks can be reached. Every block that leads to another one comes first, except for jumps
/// from inside of a loop.
pub fn reached(f: &Function) -> Vec<bool> {
    let mut reached = vec![false; f.blocks.len()];
    reached[0] = true;
    for block in f.all_blocks() {
        if reached[block.0 as usize] {
            f.block(block).end.targets().for_each(|to| reached[to.block.0 as usize] = true);
        }
    }
    reached
}

/// The loops that are worth it, without those inside of others.
pub fn trials(f: &Function, live: &[bool], exits: &Exits, reached: &[bool]) -> Vec<Trial> {
    let mut found: Vec<Trial> = vec![];
    for l in &f.loops {
        if found.last().is_none_or(|t| t.end <= l.header)
            && reached[l.header.0 as usize..l.end.0 as usize].iter().all(|&reached| reached)
            && let Some(counter) = l.counter
        {
            found.extend(trial(f, live, exits, l.header, l.end, counter));
        }
    }
    found
}

/// The only jump out of a loop, if every loop inside of it ends after a known number of rounds.
pub fn way_out(f: &Function, reached: &[bool], header: Block, end: Block) -> Option<(Block, Block)> {
    let is_inside = |block: Block| (header..end).contains(&block);
    let mut inner = f.loops.iter().filter(|l| l.header != header && is_inside(l.header));
    if inner.any(|l| l.counter.is_none() || l.runs) {
        return None;
    }
    let mut ways_out = vec![];
    for from in (header.0..end.0).map(Block).filter(|b| reached[b.0 as usize]) {
        if matches!(f.block(from).end, End::Return(_) | End::Never | End::Open) {
            return None;
        }
        if let End::Branch(_, yes, no) = f.block(from).end
            && yes.block == no.block
        {
            return None;
        }
        ways_out.extend(f.block(from).end.targets().filter(|to| !is_inside(to.block)).map(|to| (from, to.block)));
    }
    let [way_out] = ways_out[..] else { return None };
    Some(way_out)
}

fn trial(f: &Function, live: &[bool], exits: &Exits, header: Block, end: Block, counter: Counter) -> Option<Trial> {
    let is_inside = |block: Block| (header..end).contains(&block);
    let blocks = || (header.0..end.0).map(Block);
    let (last, done) = way_out(f, &vec![true; f.blocks.len()], header, end)?;
    let has_inner = f.loops.iter().any(|l| l.header != header && is_inside(l.header));
    let ops = || blocks().flat_map(|b| f.body(b)).filter(|v| live[v.0 as usize]);
    let (mut checks, mut adds) = (0, vec![]);
    for v in ops() {
        match f.op(v) {
            Op::Check(test, Failure::DivideByZero, _) if is_float_test(f, test) => checks += 1,
            Op::Binary(Binary::CheckedAdd | Binary::CheckedSub, ..) if exits.find(v).is_some() => adds.push(v),
            op if is_harmless(f, op) && exits.find(v).is_none() => {}
            _ => return None,
        }
    }
    if checks + adds.len() == 0 || adds.len() > MOST_ADDS || !adds.is_empty() && has_inner {
        return None;
    }
    let (sums, adds) = if adds.is_empty() { (vec![], vec![]) } else { sums(f, live, header, end, &adds)? };
    // Later code may only use the values that the jump passes on.
    let (first, after) = (f.block(header).first, f.blocks.get(end.0 as usize).map_or(f.ops.len() as u32, |b| b.first));
    let is_ours = |v: Val| (first..after).contains(&v.0) && !f.op(v).is_constant();
    let mut is_used = false;
    for block in f.all_blocks().filter(|b| !is_inside(*b)) {
        f.body(block).filter(|v| live[v.0 as usize]).for_each(|v| f.uses(f.op(v), |u| is_used |= is_ours(u)));
        match f.block(block).end {
            End::Branch(test, ..) => is_used |= is_ours(test),
            End::Return(Some(v)) => is_used |= is_ours(v),
            _ => {}
        }
        f.block(block).end.targets().for_each(|to| is_used |= f.list(to.args).iter().any(|&v| is_ours(v)));
    }
    (!is_used).then_some(Trial { header, end, done, last, counter, sums, adds })
}

fn is_float_test(f: &Function, test: Val) -> bool {
    matches!(f.op(test), Op::Compare(Order::Ne, a, _) if f.ty(a) == Type::Float)
}

/// Whether an operation can also run when the program should have stopped before it.
pub fn is_harmless(f: &Function, op: Op) -> bool {
    use Binary::*;
    match op {
        Op::Binary(op, a, _) if f.ty(a) == Type::Float => matches!(op, Add | Sub | Mul | Div),
        Op::Binary(op, ..) => matches!(op, Add | Sub | Mul | And | Or | Xor | Shl | Shr),
        Op::Unary(op, _) => !matches!(op, Unary::CheckedAbsolute | Unary::CheckedTruncate | Unary::Moved),
        Op::Compare(..) | Op::Select(..) | Op::Get(..) | Op::Part(..) | Op::At(..) | Op::Within(..) => true,
        op => op.is_constant(),
    }
}

/// Sums, and pairs of an operation and the value that it adds to a sum.
type Sums = (Vec<Val>, Vec<(Val, Val)>);

/// The parameters of a loop that are nothing but sums: they only change by one of the `adds`. Also
/// returns what each of those adds.
fn sums(f: &Function, live: &[bool], header: Block, end: Block, adds: &[Val]) -> Option<Sums> {
    let blocks = || (header.0..end.0).map(Block);
    let mut incoming: Vec<(Val, Val)> = vec![];
    for block in blocks() {
        for to in f.block(block).end.targets().filter(|to| (header..end).contains(&to.block)) {
            incoming.extend(f.params(to.block).zip(f.list(to.args).iter().copied()));
        }
    }
    // Starts with everything that could be a sum, and removes what isn't one.
    let first = f.block(header).first;
    let mut is_sum: Vec<bool> = blocks()
        .flat_map(|b| f.params(b).chain(f.body(b)))
        .map(|v| match f.op(v) {
            Op::Param => f.ty(v) == Type::Int && live[v.0 as usize],
            Op::Select(..) => f.ty(v) == Type::Int,
            _ => adds.contains(&v),
        })
        .collect();
    loop {
        let has = |v: Val| v.0.checked_sub(first).is_some_and(|i| is_sum.get(i as usize) == Some(&true));
        let mut wrong = vec![];
        for &(param, arg) in &incoming {
            if has(param) != has(arg) {
                wrong.extend([param, arg]);
            }
        }
        for v in blocks().flat_map(|b| f.body(b)).filter(|v| live[v.0 as usize]) {
            match f.op(v) {
                Op::Binary(Binary::CheckedAdd, a, b) if has(v) && has(a) != has(b) => {}
                Op::Binary(Binary::CheckedSub, a, b) if has(v) && has(a) && !has(b) => {}
                Op::Select(_, a, b) if has(v) && has(a) && has(b) => {}
                op => {
                    wrong.push(v);
                    f.uses(op, |used| wrong.push(used));
                }
            }
        }
        wrong.retain(|&v| has(v));
        if wrong.is_empty() {
            break;
        }
        wrong.iter().for_each(|v| is_sum[(v.0 - first) as usize] = false);
    }
    let has = |v: Val| v.0.checked_sub(first).is_some_and(|i| is_sum.get(i as usize) == Some(&true));
    let added = |&v: &Val| match f.op(v) {
        Op::Binary(_, a, b) => (v, if has(a) { b } else { a }),
        _ => unreachable!("only additions are here"),
    };
    let all_sums = adds.iter().all(|&v| has(v));
    all_sums.then(|| (f.params(header).filter(|&p| has(p)).collect(), adds.iter().map(added).collect()))
}

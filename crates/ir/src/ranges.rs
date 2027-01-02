//! Works out the range of each value, and removes every check that can't fail.
//!
//! There are three sources of knowledge. Arithmetic on known ranges gives known ranges. A test
//! tells both of its branches something. And a loop with a limited number of rounds can only add up
//! a limited sum, which removes the check from `total += i`.

use crate::floats;
use crate::live::Edges;
use crate::{
    Binary, Block, End, Failure, Function, List, Loop, Op, Order, Part, Routine, Slot, Target, Type, Unary, Val, layout,
};
use std::cell::Cell;
use std::collections::HashMap;

/// All numbers from `lo` to `hi`. The range is empty if `lo` is above `hi`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Range {
    pub lo: i64,
    pub hi: i64,
    /// What else is known about a float.
    pub(crate) facts: u8,
}

/// The result of `a ** b` on ints, if it fits.
fn power(a: Range, b: Range) -> Option<Range> {
    if a.is_empty() || b.is_empty() || !a.is_bounded() || !b.is_bounded() || b.lo < 0 {
        return None;
    }
    let of = |base: i64, by: i64| match base {
        // These never grow.
        0 | 1 => Some(if by == 0 { 1 } else { base }),
        _ => base.checked_pow(by.try_into().ok()?),
    };
    let most = of(a.hi.max(a.lo.checked_neg()?), b.hi)?.max(1);
    let least = if a.lo > 0 { of(a.lo, b.lo)? } else { 0 };
    Some(Range::new(if a.lo < 0 { -most } else { least }, most))
}

/// The most rounds of a loop.
fn most(l: &Loop) -> i128 {
    match l.runs {
        // Even at two rounds per cycle, that many take ten years.
        true => 1 << 61,
        // A counter that moves in every round leaves 64 bits before that.
        false => 1 << 65,
    }
}

/// How long a chain of additions through a loop may be before the search gives up.
const LONGEST_CHAIN: u32 = 400;
const LARGEST_WEB: u32 = 10_000;

impl Range {
    pub const ALL: Range = Range::new(i64::MIN, i64::MAX);
    pub(crate) const NONE: Range = Range { lo: i64::MAX, hi: i64::MIN, facts: u8::MAX };
    const BIT: Range = Range::new(0, 1);
    /// The length of a list. The runtime refuses to make a longer one.
    pub(crate) const LENGTH: Range = Range::new(0, layout::MOST_ITEMS as i64);
    /// For an object, a range only says whether it can be `None`, which is zero. This one can.
    pub(crate) const ANY_OBJECT: Range = Range::new(0, i64::MAX);

    pub const fn new(lo: i64, hi: i64) -> Range {
        Range { lo, hi, facts: 0 }
    }

    pub(crate) fn one(value: i64) -> Range {
        Range::new(value, value)
    }

    pub(crate) fn is_empty(self) -> bool {
        self.lo > self.hi
    }

    pub fn has(self, value: i64) -> bool {
        self.lo <= value && value <= self.hi
    }

    pub fn within(self, other: Range) -> bool {
        self.is_empty() || other.lo <= self.lo && self.hi <= other.hi && other.facts & !self.facts == 0
    }

    pub fn or(self, other: Range) -> Range {
        let facts = self.facts & other.facts;
        Range { lo: self.lo.min(other.lo), hi: self.hi.max(other.hi), facts }
    }

    pub(crate) fn and(self, other: Range) -> Range {
        let facts = self.facts | other.facts;
        Range { lo: self.lo.max(other.lo), hi: self.hi.min(other.hi), facts }
    }

    /// The range of the maximum of a number and `least`.
    pub(crate) fn at_least(self, least: i64) -> Range {
        if self.is_empty() { self } else { Range::new(self.lo.max(least), self.hi.max(least)) }
    }

    /// Both ends, to calculate with. If ints can have any size, the outermost ends of a range also
    /// stand for everything beyond them.
    fn ends(self, endless: bool) -> (i128, i128) {
        const FAR: i128 = 1 << 65;
        let lo = if endless && self.lo == i64::MIN { -FAR } else { self.lo as i128 };
        let hi = if endless && self.hi == i64::MAX { FAR } else { self.hi as i128 };
        (lo, hi)
    }

    /// Whether an int of any size in this range always fits in 64 bits.
    pub fn is_bounded(self) -> bool {
        self.lo > i64::MIN && self.hi < i64::MAX || self.is_empty()
    }

    /// The range of a result, and whether it always fits.
    fn from_wide(lo: i128, hi: i128) -> (Range, bool) {
        let clamp = |v: i128| v.clamp(i64::MIN as i128, i64::MAX as i128) as i64;
        let range = Range::new(clamp(lo), clamp(hi));
        (range, lo >= i64::MIN as i128 && hi <= i64::MAX as i128)
    }

    /// Applies an operation that only grows or only shrinks in each argument, so its extremes are
    /// at the corners.
    fn corners(a: Range, b: Range, endless: bool, f: impl Fn(i128, i128) -> i128) -> (Range, bool) {
        let ((al, ah), (bl, bh)) = (a.ends(endless), b.ends(endless));
        let all = [f(al, bl), f(al, bh), f(ah, bl), f(ah, bh)];
        Range::from_wide(all.into_iter().min().unwrap_or(0), all.into_iter().max().unwrap_or(0))
    }

    /// All numbers that need at most as many bits as these.
    fn same_bits(self) -> Range {
        let bits = 64 - (self.lo ^ self.lo >> 63).leading_zeros().min((self.hi ^ self.hi >> 63).leading_zeros());
        let top = if bits >= 63 { i64::MAX } else { (1 << bits) - 1 };
        Range::new(if self.lo < 0 { !top } else { 0 }, top)
    }

    /// What is left of this range when `self order other` holds.
    pub(crate) fn where_(self, order: Order, other: Range, endless: bool) -> Range {
        if other.is_empty() {
            return self;
        }
        let other = match order {
            // One less than a number without a limit still has none.
            Order::Lt if endless && other.hi == i64::MAX => return self,
            Order::Gt if endless && other.lo == i64::MIN => return self,
            // The outermost numbers also stand for all beyond, so none of them is excluded.
            Order::Ne if endless && !other.is_bounded() => return self,
            _ => other,
        };
        match order {
            Order::Eq => self.and(other),
            Order::Lt => self.and(Range::new(i64::MIN, other.hi.saturating_sub(1))),
            Order::Le => self.and(Range::new(i64::MIN, other.hi)),
            Order::Gt => self.and(Range::new(other.lo.saturating_add(1), i64::MAX)),
            Order::Ge => self.and(Range::new(other.lo, i64::MAX)),
            Order::Ne if other.lo == other.hi && self.lo == other.lo => Range { lo: self.lo.saturating_add(1), ..self },
            Order::Ne if other.lo == other.hi && self.hi == other.lo => Range { hi: self.hi.saturating_sub(1), ..self },
            Order::Ne => self,
        }
    }

    /// Whether `self order other` always holds or never does.
    fn decide(self, order: Order, other: Range, endless: bool) -> Option<bool> {
        if self.is_empty() || other.is_empty() {
            return None;
        }
        let never = |order: Order| {
            self.where_(order, other, endless).is_empty() || other.where_(order.flipped(), self, endless).is_empty()
        };
        if never(order) {
            Some(false)
        } else if never(order.opposite()) {
            Some(true)
        } else {
            None
        }
    }
}

pub struct Ranges {
    anywhere: Vec<Range>,
    /// Where a test proves more about a value than is true everywhere: the operation, the value,
    /// and its range there. Sorted.
    here: Vec<(Val, Val, Range)>,
    pub returned: Range,
}

impl Ranges {
    /// The range of `v` at every point.
    pub fn anywhere(&self, v: Val) -> Range {
        self.anywhere[v.0 as usize]
    }

    /// The range of `v` when the operation `at` runs.
    pub fn at(&self, at: Val, v: Val) -> Range {
        match self.here.binary_search_by_key(&(at.0, v.0), |(at, v, _)| (at.0, v.0)) {
            Ok(index) => self.here[index].2,
            Err(_) => self.anywhere[v.0 as usize],
        }
    }
}

/// What the analysis found out about one operation, for `typhon why`.
pub struct Fact {
    pub value: Val,
    pub op: Op,
    pub left: Range,
    pub right: Range,
    /// Whether these are ranges of floats.
    pub floats: bool,
    /// What would go wrong without the check.
    pub failure: Failure,
    /// Whether the check always works, and so is removed, or always fails. `None` if it depends on
    /// the numbers.
    pub works: Option<bool>,
}

/// The answer for [`Fact::works`].
fn unless(fails: bool, proven: bool) -> Option<bool> {
    if fails { Some(false) } else { proven.then_some(true) }
}

/// Removes the checks of `f` that can't fail, and simplifies what the ranges allow. Calls `each`
/// for every operation that had to be proven or checked, and returns the range of each value.
pub fn ranges(f: &mut Function, each: impl FnMut(Fact)) -> Ranges {
    ranges_given(f, &[], each)
}

/// The same, if something is known about the parameters of the function, and maybe also about what
/// its other operations read from memory or get from calls.
pub fn ranges_given(f: &mut Function, given: &[Range], each: impl FnMut(Fact)) -> Ranges {
    analyze(f, Pass::new(f, given), each)
}

/// The same for ints of any size. A range that ends at the lowest or highest number of 64 bits then
/// has no limit on that side.
pub fn endless_ranges(f: &mut Function, given: &[Range], each: impl FnMut(Fact)) -> Ranges {
    analyze(f, Pass { endless: true, ..Pass::new(f, given) }, each)
}

fn analyze(f: &mut Function, mut pass: Pass, mut each: impl FnMut(Fact)) -> Ranges {
    if f.loops.is_empty() {
        pass.walk(f, true, &mut each);
        return pass.finish();
    }
    pass.settle(f);
    // The sizes of the steps are known here, and with them how far a loop can get. What one loop
    // adds up can be a step of another one, which then gets a limit too.
    for _ in 0..MOST_LIMITS {
        let limits = pass.limits(f);
        let is_known = |limit: Range| (limit.lo != i64::MIN) as u32 + (limit.hi != i64::MAX) as u32;
        if !limits.iter().zip(&pass.limit).any(|(&new, &old)| is_known(new) > is_known(old)) {
            break;
        }
        pass.reset();
        pass.limit = limits;
        pass.settle(f);
    }
    pass.walk(f, true, &mut each);
    pass.finish()
}

/// Decides which loops have to run all of their rounds, for a backend like LLVM.
///
/// LLVM can replace a loop by a formula and finish any number of rounds at once, so "this would
/// take years" is no proof there. A loop that really runs may not be optimized as a whole. That is
/// only worth it if it saves a check, which would be in LLVM's way too.
pub fn choose_loops(f: &mut Function) {
    let mut with = |runs: bool| {
        f.loops.iter_mut().for_each(|l| l.runs = runs && l.counter.is_none());
        let mut copy = f.clone();
        ranges(&mut copy, |_| {});
        copy
    };
    let (free, running) = (with(false), with(true));
    for l in &mut f.loops {
        let inside = |v: Val| (l.header..l.end).contains(&free.home(v));
        l.runs &= (0..free.ops.len() as u32).map(Val).any(|v| free.op(v) != running.op(v) && inside(v));
    }
}

/// The parameters of loops that have a range: numbers and objects.
fn carried(f: &Function) -> impl Iterator<Item = usize> {
    let params = f.loops.iter().flat_map(|l| f.params(l.header));
    params.filter(|p| f.ty(*p) == Type::Float || has_order(f.ty(*p))).map(|p| p.0 as usize)
}

/// Whether comparing two values of this type says something about their ranges.
fn has_order(ty: Type) -> bool {
    ty == Type::Int || ty.is_ref()
}

/// How many loops can depend on each other's limits.
const MOST_LIMITS: u32 = 4;

/// The most guesses for a block. Real functions need fewer.
const MOST_GUESSES: usize = 32;

/// The first number plus the second is at most the third.
type Below = (Val, i64, Val);

/// `(param, scaled, k, gap, limit)` means `param * k + gap <= limit`.
type ScaledBelow = (Val, Val, i64, i64, Val);

struct Pass<'g> {
    given: &'g [Range],
    /// Whether ints can have any size. Otherwise, an operation whose result doesn't fit has no
    /// result.
    endless: bool,
    range: Vec<Range>,
    /// How many tests currently narrow the range of each value.
    narrowed: Vec<u32>,
    here: Vec<(Val, Val, Range)>,
    /// What flows into each parameter, so far in this walk.
    incoming: Vec<Range>,
    /// The same at the end of the walk before, for values that come around a loop.
    around: Vec<Range>,
    /// The range that a parameter of a loop can never leave.
    limit: Vec<Range>,
    reached: Vec<bool>,
    jumps: Vec<u32>,
    /// The ranges to restore when leaving the blocks where a narrower one holds.
    trail: Vec<(Val, Range)>,
    /// Pairs of ints where the first one plus the number is known to be at most the second. They
    /// are needed for lengths, which have no known limit.
    below: Vec<Below>,
    /// The same for the parameters of each block where ways come together: what was known on the
    /// first way. A guess is dropped unless all other ways confirm it.
    guesses: Vec<Vec<Below>>,
    /// Scaled loop-header guesses `(param, scaled_in_header, k, gap, limit)` meaning
    /// `param * k + gap <= limit` holds on every edge entering the header.
    scaled_guesses: Vec<Vec<ScaledBelow>>,
    /// The walk in which the guesses of each block were made.
    guessed: Vec<u32>,
    walks: u32,
    /// The loops whose guesses are collected already.
    collected: Vec<bool>,
    /// Whether a loop relied on a guess in this walk that turned out to be wrong.
    dropped: bool,
    /// Whether each operation is followed by [`Op::Failed`].
    tested: Vec<bool>,
    /// The jumps between blocks, if the function has indexes to prove.
    edges: Option<Edges>,
    /// The operation that reads the length of each list.
    lengths: HashMap<Val, Val>,
    /// How many more steps the current proof may take.
    fuel: Cell<u32>,
    /// The blocks around the current one, and where their facts start.
    path: Vec<(Block, [usize; 2])>,
    /// How often [`Pass::settle`] has walked over the function.
    round: u32,
    /// Whether the ranges only get smaller from here on.
    narrowing: bool,
    headers: Vec<Option<u32>>,
    /// The ranges of the start, the end and the step of each counting loop.
    counts: Vec<[Range; 3]>,
    /// The ranges of the two sides of each addition in a function with loops.
    sides: Vec<[Range; 2]>,
    /// Comparisons that were replaced by their answer.
    decided: Vec<(Val, Op)>,
    /// What the function returns, from all places in the last walk.
    returned: Range,
}

/// Whether every way to a block comes through another one.
fn is_around(f: &Function, outer: Block, mut block: Block) -> bool {
    while block > outer {
        block = f.block(block).parent;
    }
    block == outer
}

/// The `n` in a length of the form `n if n > 0 else 0`.
fn not_below_zero(f: &Function, length: Val) -> Option<Val> {
    let zero = |v: Val| f.op(v) == Op::Int(0);
    match f.op(length) {
        Op::Select(test, number, other) if zero(other) => {
            let is_test = matches!(f.op(test), Op::Compare(Order::Gt, x, y) if x == number && zero(y));
            is_test.then_some(number)
        }
        _ => None,
    }
}

/// Whether `v` computes `x * k` (or `x << s`) for a literal constant `k >= 2`.
fn scale_of_op(f: &Function, v: Val) -> Option<(Val, i64)> {
    let Op::Binary(op, x, y) = f.op(v) else { return None };
    if f.ty(v) != Type::Int {
        return None;
    }
    match op {
        Binary::Mul | Binary::CheckedMul => match (f.op(x), f.op(y)) {
            (_, Op::Int(k)) if k >= 2 => Some((x, k)),
            (Op::Int(k), _) if k >= 2 => Some((y, k)),
            _ => None,
        },
        Binary::Shl | Binary::CheckedShl => match f.op(y) {
            Op::Int(s) if (1..63).contains(&s) => Some((x, 1i64 << s)),
            _ => None,
        },
        _ => None,
    }
}

/// Whether a choice between two ints takes the smaller one, or the larger one.
fn picks_less(f: &Function, test: Val, x: Val, y: Val) -> Option<bool> {
    let Op::Compare(order, a, b) = f.op(test) else { return None };
    let order = if (a, b) == (x, y) { order } else { order.flipped() };
    let is_known = (a, b) == (x, y) || (a, b) == (y, x);
    match order {
        Order::Lt | Order::Le if is_known => Some(true),
        Order::Gt | Order::Ge if is_known => Some(false),
        _ => None,
    }
}

impl<'g> Pass<'g> {
    fn new(f: &Function, given: &'g [Range]) -> Pass<'g> {
        let mut jumps = vec![0; f.blocks.len()];
        f.blocks.iter().flat_map(|b| b.end.targets()).for_each(|t| jumps[t.block.0 as usize] += 1);
        let mut headers = vec![None; f.blocks.len()];
        f.loops.iter().enumerate().for_each(|(i, l)| headers[l.header.0 as usize] = Some(i as u32));
        let count = f.ops.len();
        let has_indexes = f.ops.iter().any(|op| matches!(op, Op::Within(..)));
        let length = |(v, op): (usize, &Op)| match *op {
            Op::Part(Part::Length, list) => Some((list, Val(v as u32))),
            _ => None,
        };
        let mut tested = vec![false; count];
        for op in &f.ops {
            if let Op::Failed(a) = *op {
                tested[a.0 as usize] = true;
            }
        }
        let looping = if f.loops.is_empty() { 0 } else { count };
        Pass {
            given,
            endless: false,
            narrowing: false,
            narrowed: vec![0; count],
            here: vec![],
            counts: vec![[Range::ALL; 3]; f.loops.len()],
            sides: vec![[Range::NONE; 2]; looping],
            range: vec![Range::NONE; count],
            incoming: vec![Range::NONE; count],
            around: vec![Range::NONE; looping],
            limit: vec![Range::ALL; looping],
            reached: vec![false; f.blocks.len()],
            jumps,
            trail: vec![],
            below: vec![],
            guesses: vec![],
            scaled_guesses: vec![],
            guessed: vec![0; f.blocks.len()],
            walks: 0,
            collected: vec![false; f.blocks.len()],
            dropped: false,
            tested,
            edges: has_indexes.then(|| Edges::new(f)),
            lengths: f.ops.iter().enumerate().filter(|_| has_indexes).filter_map(length).collect(),
            fuel: Cell::new(0),
            path: vec![],
            round: 0,
            headers,
            decided: vec![],
            returned: Range::NONE,
        }
    }

    fn reset(&mut self) {
        self.range.fill(Range::NONE);
        self.around.fill(Range::NONE);
        self.guesses.clear();
        self.scaled_guesses.clear();
    }

    /// Walks over the function until nothing changes.
    fn settle(&mut self, f: &mut Function) {
        self.round = 0;
        self.collected.fill(false);
        self.narrowing = false;
        while !self.walk_and_check(f) {
            for p in carried(f) {
                self.around[p] = self.around[p].or(self.incoming[p]);
            }
        }
        // Bounds that moved went straight to their limit, which can be too far: a test in the loop
        // may stop them long before. The ranges that came around in the last walk are enough.
        for _ in 0..3 {
            if carried(f).all(|p| self.range[p].within(self.incoming[p])) {
                return;
            }
            let (around, was, guesses, scaled) =
                (self.around.clone(), self.narrowing, self.guesses.clone(), self.scaled_guesses.clone());
            carried(f).for_each(|p| self.around[p] = self.incoming[p]);
            self.narrowing = true;
            if !self.walk_and_check(f) {
                (self.around, self.narrowing, self.guesses, self.scaled_guesses) = (around, was, guesses, scaled);
                return;
            }
        }
    }

    /// Returns whether the walk confirmed everything that it assumed.
    fn walk_and_check(&mut self, f: &mut Function) -> bool {
        self.dropped = false;
        self.walk(f, false, &mut |_| {});
        let is_right = !self.dropped && self.holds(f);
        self.round += !is_right as u32;
        is_right
    }

    /// Whether everything that came around a loop in the last walk was expected.
    fn holds(&self, f: &Function) -> bool {
        carried(f).all(|p| self.incoming[p].within(self.around[p]))
    }

    fn get(&self, v: Val) -> Range {
        self.range[v.0 as usize]
    }

    fn walk(&mut self, f: &mut Function, last: bool, each: &mut impl FnMut(Fact)) {
        self.walks += 1;
        let blocks = if self.edges.is_some() { f.blocks.len() } else { 0 };
        self.guesses.resize(blocks, vec![]);
        self.scaled_guesses.resize(blocks, vec![]);
        self.incoming.fill(Range::NONE);
        self.reached.fill(false);
        self.reached[0] = true;
        for block in f.all_blocks() {
            self.go_to(f, block);
            if !self.reached[block.0 as usize] {
                if last && block.0 > 0 {
                    self.remove(f, block);
                }
                continue;
            }
            self.enter_params(f, block);
            for v in f.body(block) {
                self.op(f, v, last, each);
            }
            self.leave(f, block, last, each);
        }
        self.restore([0, 0]);
        self.path.clear();
    }

    /// Empties a block that can't be reached.
    fn remove(&self, f: &mut Function, block: Block) {
        for v in f.body(block) {
            // Its values keep their types, because dead code may still use them.
            f.ops[v.0 as usize] = match f.ty(v) {
                Type::Int | Type::Word => Op::Int(0),
                Type::Float => Op::Float(0.0),
                Type::Bool => Op::Bool(false),
                Type::Ref(_) | Type::Address => Op::Null,
                Type::Byte => unreachable!("only items look like that"),
                Type::Value(_) => unreachable!("`split` takes these apart"),
                Type::Nothing => Op::Gone,
            };
        }
        f.blocks[block.0 as usize].end = End::Never;
    }

    fn enter_params(&mut self, f: &Function, block: Block) {
        let counter = self.headers[block.0 as usize].and_then(|l| f.loops[l as usize].counter);
        let is_header = self.headers[block.0 as usize].is_some();
        for param in f.params(block) {
            let index = param.0 as usize;
            self.range[index] = match (f.ty(param), counter) {
                (Type::Bool, _) if block.0 == 0 => self.and_given(param, Range::BIT),
                (Type::Bool, _) if is_header => Range::BIT,
                (Type::Ref(_), _) if block.0 == 0 => self.and_given(param, Range::ANY_OBJECT),
                (Type::Ref(_), _) if is_header => self.incoming[index].or(self.around[index]),
                (_, _) if block.0 == 0 => self.and_given(param, Range::ALL),
                (Type::Int, Some(counter)) if counter.param == param => {
                    let [low, high, step] = [counter.low, counter.high, counter.step].map(|v| self.get(v));
                    self.counts[self.headers[block.0 as usize].expect("it has a counter") as usize] = [low, high, step];
                    let l = &f.loops[self.headers[block.0 as usize].expect("it has a counter") as usize];
                    // Not even a counter can get further than its loop has time for.
                    let far = |step: i64| (step as i128).saturating_mul(most(l));
                    let (start, step_ends) = (low.ends(self.endless), step.ends(self.endless));
                    let furthest =
                        (start.0.saturating_add(far(step.lo.min(0))), start.1.saturating_add(far(step.hi.max(0))));
                    let furthest = if step_ends == (step.lo as i128, step.hi as i128) {
                        Range::from_wide(furthest.0, furthest.1).0
                    } else {
                        Range::ALL
                    };
                    let up = Range::new(low.lo, i64::MAX).where_(Order::Lt, high, self.endless).and(furthest);
                    let down = Range::new(i64::MIN, low.hi).where_(Order::Gt, high, self.endless).and(furthest);
                    match (step.hi > 0, step.lo < 0) {
                        (true, false) => up,
                        (false, true) => down,
                        _ => up.or(down).or(low),
                    }
                }
                (Type::Int | Type::Float, _) if is_header => {
                    let (entry, around) = (self.incoming[index], self.around[index]);
                    let limit = self.limit[index];
                    let wanted = entry.or(around);
                    if self.narrowing {
                        self.range[index] = wanted.and(limit);
                        continue;
                    }
                    // After a few rounds, a bound that still moves goes straight to its limit. If
                    // bounds keep pushing each other, all of them do.
                    let (soon, now) = (self.round > 2, self.round > 20);
                    let wide = |moves: bool, bound: i64, limit: i64| if now || moves && soon { limit } else { bound };
                    let lo = wide(around.lo < entry.lo, wanted.lo, if wanted.lo >= 0 && !now { 0 } else { limit.lo });
                    let hi = wide(around.hi > entry.hi, wanted.hi, limit.hi);
                    Range { lo, hi, ..wanted }.and(limit)
                }
                _ => self.incoming[index],
            };
        }
        // Inside of `for i in range(n)`, `n` is above `i`.
        if let (Some(counter), Some(l)) = (counter, self.headers[block.0 as usize]) {
            let ([low, _, step], high) = (self.counts[l as usize], self.get(counter.high));
            if step.lo > 0 {
                self.below.push((counter.param, 1, counter.high));
                self.narrow(counter.high, high.where_(Order::Gt, low, self.endless));
            } else if step.hi < 0 {
                self.note_below(f, (counter.high, 1, counter.param));
                self.narrow(counter.high, high.where_(Order::Lt, low, self.endless));
            }
        }
        // A value that is below another one can't be larger than the maximum of that one. But if
        // bounds keep pushing each other, this must not hold them back from their limits.
        let is_moving = is_header && self.round > 20 && !self.narrowing;
        for index in 0..self.guesses.get(block.0 as usize).filter(|_| !is_moving).map_or(0, Vec::len) {
            self.limit_below(self.guesses[block.0 as usize][index]);
        }
        for index in 0..self.scaled_guesses.get(block.0 as usize).map_or(0, Vec::len) {
            let (p, _, k, gap, limit) = self.scaled_guesses[block.0 as usize][index];
            let lo = self.get(p).lo;
            if lo >= 0
                && let Some(gap) = gap.checked_add(if lo >= 1 { k - 1 } else { 0 })
            {
                self.below.push((p, gap, limit));
                if !is_moving {
                    self.limit_below((p, gap, limit));
                }
            }
        }
    }

    fn limit_below(&mut self, (v, gap, limit): Below) {
        let (range, most) = (self.get(v), self.get(limit).hi);
        if most != i64::MAX && range.hi > most.saturating_sub(gap) {
            self.narrow(v, Range { hi: most.saturating_sub(gap), ..range });
        }
    }

    fn leave(&mut self, f: &mut Function, block: Block, last: bool, each: &mut impl FnMut(Fact)) {
        let mut end = f.block(block).end;
        // Even a test with a known answer says something about the two values.
        let mut test = None;
        if let End::Branch(condition, yes, no) = end {
            let decided = self.get(condition);
            test = Some((condition, decided.lo == 1));
            if last && let Some((value, failure)) = f.fails(no.block) {
                self.report(f, value, condition, failure, each);
            }
            if decided.lo == decided.hi {
                end = End::Jump(if decided.lo == 1 { yes } else { no });
                if last {
                    f.blocks[block.0 as usize].end = end;
                }
            }
        }
        if let (End::Return(Some(v)), true) = (end, last) {
            self.returned = self.returned.or(self.get(v));
        }
        for (i, target) in end.targets().enumerate() {
            self.reached[target.block.0 as usize] = true;
            if self.edges.is_some() && self.jumps[target.block.0 as usize] > 1 {
                let test = test.map(|(test, is_true)| (test, if let End::Jump(_) = end { is_true } else { i == 0 }));
                self.guess(f, target, test);
            }
            for (index, param) in f.params(target.block).enumerate() {
                let arg = f.list(target.args)[index];
                let mut range = self.get(arg);
                if let End::Branch(test, ..) = end {
                    range = self.when(f, test, i == 0, arg, range);
                }
                let known = &mut self.incoming[param.0 as usize];
                *known = known.or(range);
            }
        }
    }

    /// On the first way to a block, this collects what is known about its parameters. On all
    /// others, it drops whatever doesn't hold there.
    fn guess(&mut self, f: &Function, to: Target, test: Option<(Val, bool)>) {
        let (block, args) = (to.block.0 as usize, f.list(to.args));
        let ints = || f.params(to.block).zip(args).filter(|(p, _)| f.ty(*p) == Type::Int);
        if ints().next().is_none() {
            return;
        }
        let mark = self.below.len();
        if let Some((test, holds)) = test {
            self.learn_order(f, test, holds);
        }
        // The guesses for a loop are collected once, on the way into it. The jumps back only
        // confirm or drop them.
        let is_loop = self.headers[block].is_some();
        let is_first = self.guessed[block] != self.walks && (!is_loop || !self.collected[block]);
        let mut guesses = std::mem::take(&mut self.guesses[block]);
        let mut scaled = std::mem::take(&mut self.scaled_guesses[block]);
        if is_first {
            self.guessed[block] = self.walks;
            self.collected[block] = true;
            guesses.clear();
            scaled.clear();
            let parent = f.block(to.block).parent;
            let mut add_guess = |p: Val, gap: i64, limit: Val| {
                if matches!(f.op(limit), Op::Int(_)) {
                    return;
                }
                if let Some(existing) = guesses.iter_mut().find(|g| g.0 == p && g.2 == limit) {
                    existing.1 = existing.1.max(gap);
                } else {
                    guesses.push((p, gap, limit));
                }
            };
            for (p, &arg) in ints() {
                let mut known: Vec<(i64, Val)> = vec![];
                let arg_const = match f.op(arg) {
                    Op::Int(k) => Some(k),
                    _ => None,
                };
                let shifted = self.exact_sum(f, arg).and_then(|(x, y, is_sub)| {
                    let r = self.get(y);
                    (r.lo == r.hi && (!self.endless || r.is_bounded())).then_some((x, r.lo, is_sub))
                });
                for &(v, gap, limit) in &self.below {
                    let const_below = arg_const.is_some_and(|k| {
                        matches!(f.op(v), Op::Int(m) if m == k)
                            || !is_loop && gap > 0 && {
                                let r = self.get(v);
                                !r.is_empty() && (!self.endless || r.lo > i64::MIN) && k <= r.lo
                            }
                    });
                    if self.is_same(f, v, arg) || const_below {
                        known.push((gap, limit));
                    } else if let Some((x, d, is_sub)) = shifted
                        && self.is_same(f, v, x)
                    {
                        let adjusted = if is_sub { gap.checked_add(d) } else { gap.checked_sub(d) };
                        if let Some(adjusted) = adjusted.filter(|&g| g >= 0) {
                            known.push((adjusted, limit));
                        }
                    }
                }
                // For constants, the ranges are enough.
                if arg_const.is_none() {
                    known.push((0, arg));
                }
                if !is_loop {
                    let direct = known.len();
                    for index in 0..direct {
                        let (gap, limit) = known[index];
                        if let Some((x, y, true)) = self.exact_sum(f, limit)
                            && self.get(y).lo >= 0
                            && let Some(gap) = gap.checked_add(self.get(y).lo)
                        {
                            known.push((gap, x));
                        }
                    }
                    let expanded = known.len();
                    for index in 0..expanded {
                        let (gap, limit) = known[index];
                        for &(v, more, upper) in &self.below {
                            if v == limit
                                && let Some(total) = gap.checked_add(more)
                            {
                                known.push((total, upper));
                            }
                        }
                    }
                }
                for (gap, limit) in known {
                    if f.home(limit) <= parent {
                        add_guess(p, gap, limit);
                    }
                    for (q, _) in ints().filter(|(q, a)| **a == limit && *q != p) {
                        add_guess(p, gap, q);
                    }
                }
                if let Some(low) = arg_const {
                    for (q, _) in ints().filter(|(q, a)| *q != p && matches!(f.op(**a), Op::Int(high) if low <= high)) {
                        add_guess(p, 0, q);
                    }
                }
            }
            if is_loop {
                for sv in f.body(to.block) {
                    let Some((p, k)) = scale_of_op(f, sv) else { continue };
                    let Some((_, &arg)) = ints().find(|(param, _)| *param == p) else { continue };
                    let arg_scaled = match f.op(arg) {
                        Op::Int(a) => a.checked_mul(k),
                        _ => None,
                    };
                    for &(v, gap, limit) in &self.below {
                        if f.home(limit) > parent || matches!(f.op(limit), Op::Int(_)) {
                            continue;
                        }
                        let matches_edge = arg_scaled.is_some_and(|ak| matches!(f.op(v), Op::Int(m) if m == ak))
                            || self.exact_scale(f, v) == Some((arg, k));
                        if matches_edge && !scaled.iter().any(|s| s.1 == sv && s.4 == limit) {
                            scaled.push((p, sv, k, gap, limit));
                        }
                    }
                }
                scaled.truncate(MOST_GUESSES);
            }
            if guesses.len() > MOST_GUESSES {
                // Keep strict bounds (`a + gap <= b`, gap > 0) ahead of equalities when truncating.
                guesses.sort_by_key(|g| g.1 <= 0);
                guesses.truncate(MOST_GUESSES);
            }
        } else {
            let brought = |v: Val| f.params(to.block).position(|p| p == v).map_or(v, |i| args[i]);
            let mut changed = false;
            guesses.retain_mut(|(p, gap, limit)| {
                let (bp, blim) = (brought(*p), brought(*limit));
                if self.is_below(f, bp, *gap, blim) {
                    return true;
                }
                changed = true;
                for smaller in [1, 0] {
                    if smaller < *gap && self.is_below(f, bp, smaller, blim) {
                        *gap = smaller;
                        return true;
                    }
                }
                false
            });
            self.dropped |= is_loop && changed;
            if is_loop && !scaled.is_empty() {
                let before_s = scaled.len();
                scaled.retain(|&(p, _, k, gap, limit)| {
                    let (bp, blim) = (brought(p), brought(limit));
                    let bp_scaled = match f.op(bp) {
                        Op::Int(a) => a.checked_mul(k),
                        _ => None,
                    };
                    self.below.iter().any(|&(v, g, l)| {
                        let same_lhs = bp_scaled.is_some_and(|ak| matches!(f.op(v), Op::Int(m) if m == ak))
                            || self.exact_scale(f, v) == Some((bp, k));
                        same_lhs && gap.checked_sub(g).is_some_and(|d| self.is_below(f, l, d, blim))
                    })
                });
                self.dropped |= scaled.len() < before_s;
            }
        }
        self.guesses[block] = guesses;
        self.scaled_guesses[block] = scaled;
        self.below.truncate(mark);
    }

    /// The range of `v` when `test` is known to be true or false.
    fn when(&self, f: &Function, test: Val, holds: bool, v: Val, range: Range) -> Range {
        match f.op(test) {
            Op::Unary(Unary::Not, inner) => self.when(f, inner, !holds, v, range),
            Op::Binary(Binary::And, a, b) if holds => self.when(f, b, true, v, self.when(f, a, true, v, range)),
            Op::Binary(Binary::Or, a, b) if !holds => self.when(f, b, false, v, self.when(f, a, false, v, range)),
            Op::Compare(order, a, b) if has_order(f.ty(a)) => {
                let order = if holds { order } else { order.opposite() };
                let scale = |side: Val, order: Order, other: Val| -> Option<Range> {
                    let (x, k) = self.exact_scale(f, side)?;
                    if x != v {
                        return None;
                    }
                    let scaled = self.get(side).where_(order, self.get(other), self.endless);
                    if scaled.is_empty() {
                        return Some(Range::NONE);
                    }
                    let hi = if self.endless && scaled.hi == i64::MAX { i64::MAX } else { scaled.hi.div_euclid(k) };
                    let lo = if self.endless && scaled.lo == i64::MIN {
                        i64::MIN
                    } else {
                        let ceil = (scaled.lo as i128 + k as i128 - 1).div_euclid(k as i128);
                        ceil.clamp(i64::MIN as i128, i64::MAX as i128) as i64
                    };
                    Some(range.and(Range::new(lo, hi)))
                };
                if v == a {
                    range.where_(order, self.get(b), self.endless)
                } else if v == b {
                    range.where_(order.flipped(), self.get(a), self.endless)
                } else if f.op(a).is_square_of(v) {
                    // If `d * d` is at most 100, `d` is at most 10.
                    let square = self.get(a).where_(order, self.get(b), self.endless).hi;
                    if self.endless && square == i64::MAX {
                        return range;
                    }
                    let most = square.max(0).isqrt();
                    range.and(Range::new(-most, most))
                } else if let Some(narrowed) = scale(a, order, b).or_else(|| scale(b, order.flipped(), a)) {
                    narrowed
                } else {
                    range
                }
            }
            Op::Compare(..) | Op::CompareMixed(..) => {
                let [left, right] = self.floats_when(f, test, holds);
                [left, right]
                    .iter()
                    .flatten()
                    .filter(|side| side.0 == v)
                    .fold(range, |range, side| range.and_float(side.1))
            }
            _ => range,
        }
    }

    /// What a comparison of two floats says about each of them.
    fn floats_when(&self, f: &Function, test: Val, holds: bool) -> [Option<(Val, Range)>; 2] {
        let (order, a, b) = match f.op(test) {
            Op::Compare(order, a, b) if f.ty(a) == Type::Float => (order, a, b),
            Op::CompareMixed(order, a, b) => (order, a, b),
            _ => return [None; 2],
        };
        let (left, right) = (self.get(a), self.get(b));
        let left = if f.ty(a) == Type::Int { floats::near_int(left, self.endless) } else { left };
        let known = [
            (a, floats::compared(left, order, right, holds)),
            (b, floats::compared(right, order.flipped(), left, holds)),
        ];
        known.map(|side| Some(side).filter(|(v, _)| f.ty(*v) == Type::Float))
    }

    /// Notes what `test` says about the values it compares, until [`Pass::restore`].
    fn learn(&mut self, f: &Function, test: Val, holds: bool) {
        match f.op(test) {
            Op::Unary(Unary::Not, inner) => self.learn(f, inner, !holds),
            Op::Binary(Binary::And, a, b) if holds && f.ty(a) == Type::Bool => {
                self.learn(f, a, true);
                self.learn(f, b, true);
            }
            Op::Binary(Binary::Or, a, b) if !holds && f.ty(a) == Type::Bool => {
                self.learn(f, a, false);
                self.learn(f, b, false);
            }
            Op::Compare(_, a, b) if has_order(f.ty(a)) => {
                self.learn_order(f, test, holds);
                let inner = |side: Val| match f.op(side) {
                    Op::Binary(_, x, _) if f.op(side).is_square_of(x) => x,
                    _ => self.exact_scale(f, side).map_or(side, |(x, _)| x),
                };
                for v in [inner(a), inner(b), a, b] {
                    let old = self.get(v);
                    let new = self.when(f, test, holds, v, old);
                    if new != old && !new.is_empty() {
                        self.narrow(v, new);
                        for index in 0..self.below.len() {
                            if self.below[index].2 == v && new.hi < old.hi {
                                self.limit_below(self.below[index]);
                            }
                        }
                    }
                }
            }
            Op::Within(index, length) if holds => {
                let (at, all) = (self.get(index), self.get(length));
                self.narrow(index, at.and(Range::new(0, all.hi.saturating_sub(1))));
                self.narrow(length, all.where_(Order::Gt, at.and(Range::LENGTH), self.endless));
                self.below.push((index, 1, length));
                // If the original index isn't negative, it is the index itself.
                if let Op::Select(_, _, plain) = f.op(index)
                    && self.get(plain).lo >= 0
                {
                    let at = self.get(index);
                    self.narrow(plain, self.get(plain).and(at));
                    self.below.push((plain, 1, length));
                }
            }
            // The mark of an object that lacks an attribute can be asked for twice.
            Op::Get(..) => self.narrow(test, Range::new(holds.into(), holds.into())),
            Op::Failed(a) if !holds => self.learn_allocated(f, a),
            _ => {
                for (v, range) in self.floats_when(f, test, holds).into_iter().flatten() {
                    let old = self.get(v);
                    let new = old.and_float(range);
                    if new != old {
                        self.narrow(v, new);
                    }
                }
            }
        }
    }

    /// Notes which of two ints is below the other one, until [`Pass::restore`].
    fn learn_order(&mut self, f: &Function, test: Val, holds: bool) {
        match f.op(test) {
            Op::Unary(Unary::Not, inner) => self.learn_order(f, inner, !holds),
            Op::Compare(order, a, b) if f.ty(a) == Type::Int => match if holds { order } else { order.opposite() } {
                Order::Lt => self.note_below(f, (a, 1, b)),
                Order::Gt => self.note_below(f, (b, 1, a)),
                Order::Le => self.note_below(f, (a, 0, b)),
                Order::Ge => self.note_below(f, (b, 0, a)),
                Order::Eq => [(a, 0, b), (b, 0, a)].into_iter().for_each(|both| self.note_below(f, both)),
                Order::Ne => {
                    let (ra, rb) = (self.get(a), self.get(b));
                    let keep = |v: Val| !matches!(f.op(v), Op::Int(n) if n != 0);
                    if !ra.is_empty() && !rb.is_empty() {
                        if (!self.endless || ra.lo > i64::MIN && rb.hi < i64::MAX) && ra.lo >= rb.hi && keep(b) {
                            self.note_below(f, (b, 1, a));
                        } else if (!self.endless || rb.lo > i64::MIN && ra.hi < i64::MAX) && rb.lo >= ra.hi && keep(a) {
                            self.note_below(f, (a, 1, b));
                        }
                    }
                }
            },
            _ => {}
        }
    }

    /// If `i + 1` or `i * 2` is below something, that says more about `i` too.
    fn note_below(&mut self, f: &Function, (a, gap, b): Below) {
        self.below.push((a, gap, b));
        let (a, gap) = match self.exact_sum(f, a) {
            Some((x, y, is_difference)) => {
                let y = self.get(y);
                let more = if is_difference { y.hi.checked_neg() } else { Some(y.lo) };
                match more.filter(|_| y.is_bounded()).and_then(|more| gap.checked_add(more)) {
                    Some(gap) => {
                        self.below.push((x, gap, b));
                        (x, gap)
                    }
                    None => return,
                }
            }
            None => (a, gap),
        };
        if let Some((x, k)) = self.exact_scale(f, a)
            && self.get(x).lo >= 0
            && let Some(gap) = gap.checked_add(if self.get(x).lo >= 1 { k - 1 } else { 0 })
        {
            self.below.push((x, gap, b));
        }
    }

    /// After a list allocation succeeds, its length is within [`Range::LENGTH`].
    fn learn_allocated(&mut self, f: &Function, v: Val) {
        let Op::Runtime(Routine::ListNew | Routine::ListZeros, args) = f.op(v) else { return };
        let length = f.list(args)[1];
        let mut narrow_upper = |x: Val, bound: Range| {
            let old = self.get(x);
            let new = old.and(bound);
            if new != old && !new.is_empty() {
                self.narrow(x, new);
                for index in 0..self.below.len() {
                    if self.below[index].2 == x && new.hi < old.hi {
                        self.limit_below(self.below[index]);
                    }
                }
            }
        };
        narrow_upper(length, Range::LENGTH);
        if let Some(count) = not_below_zero(f, length) {
            narrow_upper(count, Range::new(i64::MIN, Range::LENGTH.hi));
        }
    }

    /// Notes a smaller range, until [`Pass::restore`].
    fn narrow(&mut self, v: Val, range: Range) {
        if !range.is_empty() {
            self.trail.push((v, self.get(v)));
            self.narrowed[v.0 as usize] += 1;
            self.range[v.0 as usize] = range;
        }
    }

    fn restore(&mut self, [mark, below]: [usize; 2]) {
        self.below.truncate(below);
        for (v, old) in self.trail.drain(mark..).rev() {
            self.range[v.0 as usize] = old;
            self.narrowed[v.0 as usize] -= 1;
        }
    }

    fn finish(mut self) -> Ranges {
        self.here.sort_unstable_by_key(|(at, v, _)| (at.0, v.0));
        Ranges { anywhere: self.range, here: self.here, returned: self.returned }
    }

    /// Makes the facts of all blocks around `block` hold, and of no others.
    fn go_to(&mut self, f: &Function, block: Block) {
        let mut ancestors = vec![block];
        while ancestors.last() != Some(&Block(0)) {
            let parent = f.block(ancestors[ancestors.len() - 1]).parent;
            if self.path.iter().rev().any(|(b, _)| *b == parent) {
                break;
            }
            ancestors.push(parent);
        }
        if let Some(parent) = ancestors.last().map(|&b| f.block(b).parent) {
            while self.path.last().is_some_and(|(b, _)| *b != parent) {
                let (_, mark) = self.path.pop().expect("just looked");
                self.restore(mark);
            }
        }
        for block in ancestors.into_iter().rev() {
            self.path.push((block, [self.trail.len(), self.below.len()]));
            if let Some(guesses) = self.guesses.get(block.0 as usize) {
                self.below.extend_from_slice(guesses);
            }
            if let Some(scaled) = self.scaled_guesses.get(block.0 as usize) {
                self.below.extend(scaled.iter().map(|&(_, sv, _, gap, limit)| (sv, gap, limit)));
            }
            // With a single way in, the test on that way holds here.
            if self.jumps[block.0 as usize] == 1
                && let End::Branch(test, yes, no) = f.block(f.block(block).parent).end
                && (yes.block == block || no.block == block)
            {
                self.learn(f, test, yes.block == block);
            }
        }
    }

    fn op(&mut self, f: &mut Function, v: Val, last: bool, each: &mut impl FnMut(Fact)) {
        let op = f.op(v);
        if last && !self.trail.is_empty() {
            f.uses(op, |used| {
                if self.narrowed[used.0 as usize] > 0 {
                    self.here.push((v, used, self.range[used.0 as usize]));
                }
            });
        }
        let range = match op {
            Op::Int(value) => Range::one(value),
            Op::Bool(value) => Range::one(value as i64),
            Op::Binary(op, a, b) if f.ty(v) == Type::Float && f.ty(a) == Type::Float => {
                let range = floats::binary(op, self.get(a), self.get(b), a == b);
                match (op, f.op(a), f.op(b)) {
                    (Binary::Add, _, Op::Binary(Binary::Div, c, by)) if by == a => {
                        floats::with_quotient(range, self.get(a), self.get(c))
                    }
                    (Binary::Add, Op::Binary(Binary::Div, c, by), _) if by == b => {
                        floats::with_quotient(range, self.get(b), self.get(c))
                    }
                    _ => range,
                }
            }
            Op::Binary(_, a, _) if f.ty(a) != Type::Int => {
                if f.ty(v) == Type::Bool {
                    self.bools(op)
                } else {
                    Range::ALL
                }
            }
            Op::Binary(op, a, b) => self.binary(f, v, op, a, b, last, each),
            Op::Unary(Unary::BoolToInt, a) => self.get(a),
            Op::Unary(Unary::Not, a) => {
                let a = self.get(a);
                if a.is_empty() { a } else { Range::new(1 - a.hi, 1 - a.lo) }
            }
            Op::Unary(Unary::BitLength | Unary::BitCount, a) => {
                // A number without a limit can have any number of digits.
                let a = self.get(a);
                let is_known = !self.endless || a.lo > i64::MIN && a.hi < i64::MAX;
                let size = a.hi.unsigned_abs().max(a.lo.unsigned_abs());
                Range::new(0, if is_known { i64::from(64 - size.leading_zeros()) } else { i64::MAX })
            }
            Op::Float(value) => floats::constant(value),
            Op::Unary(Unary::IntToFloat, a) if f.ty(a) == Type::Int => floats::from_int(self.get(a), self.endless),
            Op::Unary(Unary::Negate, a) => floats::negated(self.get(a)),
            Op::Unary(Unary::Absolute, a) if f.ty(v) == Type::Float => floats::absolute(self.get(a)),
            Op::Unary(Unary::Root, a) => floats::root(self.get(a)),
            Op::Unary(Unary::Nearest, a) => floats::nearest(self.get(a)),
            Op::Unary(Unary::Floor, a) => floats::floor(self.get(a)),
            Op::Unary(Unary::CheckedTruncate | Unary::Truncate, a) => {
                let (left, fits) = (self.get(a), floats::to_int(self.get(a)));
                if last && op == Op::Unary(Unary::CheckedTruncate, a) {
                    let works = fits.is_some().then_some(true);
                    each(Fact { value: v, op, left, right: Range::ALL, floats: true, failure: Failure::TooBig, works });
                    if fits.is_some() {
                        f.ops[v.0 as usize] = Op::Unary(Unary::Truncate, a);
                    }
                }
                fits.unwrap_or(if left.is_empty() { Range::NONE } else { Range::ALL })
            }
            Op::Runtime(Routine::Remainder, args) => {
                floats::remainder(self.get(f.list(args)[0]), self.get(f.list(args)[1]))
            }
            Op::Runtime(Routine::FloorDivide, args) => {
                floats::same_sign(self.get(f.list(args)[0]), self.get(f.list(args)[1]))
            }
            Op::Runtime(Routine::PowerFloats | Routine::PowerPlain, args) => {
                let (base, by) = (self.get(f.list(args)[0]), self.get(f.list(args)[1]));
                let safe = floats::power(base, by);
                if last && op == Op::Runtime(Routine::PowerFloats, args) {
                    let works = unless(floats::is_complex(base, by), !floats::can_be_complex(base, by));
                    let (left, right, failure) = (base, by, Failure::ComplexResult);
                    each(Fact { value: v, op, left, right, floats: true, failure, works });
                    if safe.is_some() {
                        f.ops[v.0 as usize] = Op::Runtime(Routine::PowerPlain, args);
                    }
                }
                // The sign of the result only depends on the base.
                safe.unwrap_or(floats::same_sign(base, base))
            }
            Op::Runtime(Routine::RoundTo | Routine::RoundPlain, args) => {
                let (value, places) = (self.get(f.list(args)[0]), self.get(f.list(args)[1]));
                if last && op == Op::Runtime(Routine::RoundTo, args) {
                    let works = (places.lo >= 0).then_some(true);
                    let (left, right, failure) = (value, places, Failure::RoundedTooLarge);
                    each(Fact { value: v, op, left, right, floats: true, failure, works });
                    if works.is_some() {
                        f.ops[v.0 as usize] = Op::Runtime(Routine::RoundPlain, args);
                    }
                }
                floats::same_sign(value, value)
            }
            Op::Runtime(Routine::PowerInts, args) => {
                let (base, by) = (self.get(f.list(args)[0]), self.get(f.list(args)[1]));
                let result = power(base, by);
                if last {
                    let works = result.is_some().then_some(true);
                    let (left, right, failure) = (base, by, Failure::TooBig);
                    each(Fact { value: v, op, left, right, floats: false, failure, works });
                }
                result.unwrap_or(if base.lo >= 0 { Range::new(0, i64::MAX) } else { Range::ALL })
            }
            Op::Compare(order, a, b) if f.ty(a) == Type::Float => {
                let answer = floats::decide(self.get(a), order, self.get(b), a == b);
                if let (Some(answer), true) = (answer, last) {
                    f.ops[v.0 as usize] = Op::Bool(answer);
                    self.decided.push((v, op));
                }
                answer.map_or(Range::BIT, |answer| Range::one(answer as i64))
            }
            Op::Huge(_) => {
                if last {
                    let all = Range::ALL;
                    each(Fact {
                        value: v,
                        op,
                        left: all,
                        right: all,
                        floats: false,
                        failure: Failure::TooBig,
                        works: None,
                    });
                }
                Range::one(i64::MAX)
            }
            Op::Unary(Unary::Absolute | Unary::CheckedAbsolute, a) if f.ty(v) == Type::Int => {
                let (value, a) = (a, self.get(a));
                if last && op == Op::Unary(Unary::CheckedAbsolute, value) {
                    let proven = a.lo > i64::MIN;
                    let works = unless(false, proven);
                    each(Fact {
                        value: v,
                        op,
                        left: a,
                        right: Range::ALL,
                        floats: false,
                        failure: Failure::TooBig,
                        works,
                    });
                    if proven {
                        f.ops[v.0 as usize] = Op::Unary(Unary::Absolute, value);
                    }
                }
                let hi = a.hi.max(a.lo.saturating_neg());
                Range::new(if a.has(0) { 0 } else { a.lo.max(a.hi.saturating_neg()).max(0) }, hi)
            }
            Op::Null => Range::one(0),
            // A table never changes, so only its own numbers can come out.
            Op::At(items, _, slot)
                if f.ty(v) == Type::Int
                    && let Op::Table(table) = f.op(items) =>
            {
                let parts =
                    f.tables[table as usize].as_chunks().0.iter().skip(slot.at.into()).step_by(slot.width.into());
                let numbers = parts.map(|part| Range::one(i64::from_le_bytes(*part)));
                numbers.reduce(Range::or).expect("no table is empty")
            }
            Op::Unary(Unary::Moved, a) => self.get(a),
            // Only these routines can return `None` as an object.
            Op::Runtime(routine, list) if f.ty(v).is_ref() => {
                if matches!(routine, Routine::ListNew | Routine::ListZeros) && !self.tested[v.0 as usize] {
                    self.learn_allocated(f, v);
                }
                let is_there = match routine {
                    Routine::ErrorArguments | Routine::TupleAs => false,
                    Routine::ObjectCopy => self.get(f.list(list)[0]).lo > 0,
                    _ => true,
                };
                Range { lo: is_there as i64, ..Range::ANY_OBJECT }
            }
            Op::Part(Part::Length, text) if f.ty(text) == Type::Text => Range::new(0, u32::MAX.into()),
            Op::Part(Part::Length | Part::Room | Part::Used, _) => Range::LENGTH,
            Op::At(_, _, Slot::BYTE) => Range::new(0, 255),
            Op::Within(index, length) => {
                let holds = self.is_within(f, index, length);
                if holds && last {
                    f.ops[v.0 as usize] = Op::Bool(true);
                    self.decided.push((v, op));
                }
                Range::new(holds as i64, 1)
            }
            Op::Compare(order, a, b) if f.ty(a) == Type::Bool || has_order(f.ty(a)) => {
                let decided = self.get(a).decide(order, self.get(b), self.endless);
                if let (Some(answer), true) = (decided, last) {
                    f.ops[v.0 as usize] = Op::Bool(answer);
                    self.decided.push((v, op));
                }
                decided.map_or(Range::BIT, |answer| Range::one(answer as i64))
            }
            Op::Select(test, a, b) => {
                let (yes, no) = (self.when(f, test, true, a, self.get(a)), self.when(f, test, false, b, self.get(b)));
                match self.get(test) {
                    Range { lo: 1, .. } => yes,
                    Range { hi: 0, .. } => no,
                    _ => yes.or(no),
                }
            }
            Op::Check(test, failure, _) => return self.check(f, v, test, failure, last, each),
            Op::Runtime(Routine::TextCode, _) => Range::new(0, char::MAX as i64),
            Op::Runtime(Routine::TextCompare, _) => Range::new(-1, 1),
            Op::Runtime(Routine::TextFind | Routine::TextFindLast, _) => Range::new(-1, u32::MAX.into()),
            Op::Runtime(routine, _) if routine.finds_place() => Range::new(-1, Range::LENGTH.hi),
            Op::Runtime(routine, _) if routine.makes_place() => Range::LENGTH,
            Op::Runtime(Routine::TextCount, _) => Range::new(0, 1 << 32),
            Op::Runtime(Routine::WordBitLength | Routine::WordBitCount, _) => Range::new(0, 1 << 40),
            Op::Runtime(Routine::CompareMixed, _) => Range::new(-1, 2),
            Op::Runtime(Routine::RangeLength, args) => {
                let [low, high, step] = [0, 1, 2].map(|i| self.get(f.list(args)[i]));
                let rounds = self.distance(low, high, step);
                // A number of rounds that needs all 64 bits would look negative.
                if rounds < i64::MAX as i128 { Range::new(0, rounds as i64) } else { Range::ALL }
            }
            Op::Failed(a) if !self.endless && !f.can_raise(a) => {
                if last {
                    f.ops[v.0 as usize] = Op::Bool(false);
                }
                Range::one(0)
            }
            _ if f.ty(v) == Type::Bool => Range::BIT,
            _ if f.ty(v).is_ref() => Range::ANY_OBJECT,
            _ => Range::ALL,
        };
        self.range[v.0 as usize] = self.and_given(v, range);
    }

    /// The range of `v`, together with what is known from outside.
    fn and_given(&self, v: Val, range: Range) -> Range {
        self.given.get(v.0 as usize).map_or(range, |&given| range.and(given))
    }

    /// Whether an index is certainly inside of a list.
    fn is_within(&self, f: &Function, index: Val, length: Val) -> bool {
        let at = self.get(index);
        !at.is_empty() && at.lo >= 0 && self.is_below(f, index, 1, length)
    }

    /// Whether an index is certainly outside of a list.
    fn is_outside(&self, f: &Function, index: Val, length: Val) -> bool {
        let at = self.get(index);
        !at.is_empty() && !self.get(length).is_empty() && (at.hi < 0 || self.is_below(f, length, 0, index))
    }

    /// Whether `a + gap` is certainly at most `b`.
    fn is_below(&self, f: &Function, a: Val, gap: i64, b: Val) -> bool {
        self.fuel.set(100);
        self.prove(f, a, gap as i128, b, 6, [Val(0); 6], 0)
    }

    /// Proves `a + gap <= b` from the ranges, from tests on the way here, or from how the two are
    /// calculated.
    #[allow(clippy::too_many_arguments)]
    fn prove(&self, f: &Function, a: Val, gap: i128, b: Val, depth: u32, mut seen: [Val; 6], len: usize) -> bool {
        let (a, b) = (self.chosen(f, a), self.chosen(f, b));
        let is_known = |range: Range| !range.is_empty() && !(self.endless && !range.is_bounded());
        let (low, high) = (self.get(a), self.get(b));
        if is_known(low) && is_known(high) && low.hi as i128 + gap <= high.lo as i128 {
            return true;
        }
        if gap <= 0 && (a == b || not_below_zero(f, b).is_some_and(|b| self.chosen(f, b) == a)) {
            return true;
        }
        let (Some(depth), Some(fuel)) = (depth.checked_sub(1), self.fuel.get().checked_sub(1)) else { return false };
        self.fuel.set(fuel);
        seen[len] = a;
        let next = len + 1;
        let from = |x: Val, gap: i128| {
            !seen[..next].contains(&self.chosen(f, x)) && self.prove(f, x, gap, b, depth, seen, next)
        };
        let to = |x: Val, gap: i128| self.prove(f, a, gap, x, depth, seen, len);
        let least = |v: Val| Some(self.get(v).lo as i128).filter(|&lo| lo != i64::MIN as i128);
        let most = |v: Val| Some(self.get(v).hi as i128).filter(|&hi| hi != i64::MAX as i128);
        if self.below.iter().any(|&(x, more, y)| self.is_same(f, x, a) && from(y, gap - more as i128)) {
            return true;
        }
        let by_a = match self.exact_sum(f, a) {
            Some((x, y, true)) => least(y).is_some_and(|y| from(x, gap - y)),
            Some((x, y, false)) => {
                most(y).is_some_and(|y| from(x, gap + y)) || most(x).is_some_and(|x| from(y, gap + x))
            }
            None => false,
        };
        let by_b = || match self.exact_sum(f, b) {
            Some((x, y, true)) => most(y).is_some_and(|y| to(x, gap + y)),
            Some((x, y, false)) => least(y).is_some_and(|y| to(x, gap - y)) || least(x).is_some_and(|x| to(y, gap - x)),
            None => false,
        };
        // The middle of two numbers is below the larger one, unless they are the same.
        let by_middle = || {
            let Some((x, y)) = self.middle(f, a) else { return false };
            let from_larger = |x: Val, y: Val| {
                let apart = [1, 0].into_iter().find(|&apart| self.prove(f, x, apart, y, depth, [Val(0); 6], 0));
                apart.is_some_and(|apart| from(y, gap - apart))
            };
            from_larger(x, y) || from_larger(y, x)
        };
        // Where ways come together, it has to hold on each of them.
        let by_ways = || {
            let block = f.home(a);
            let is_join = f.op(a) == Op::Param && block.0 > 0 && self.headers[block.0 as usize].is_none();
            let Some(edges) = self.edges.as_ref().filter(|_| is_join) else { return false };
            let index = f.params(block).position(|p| p == a).expect("it is one of them");
            edges.of(block).all(|(_, args)| from(f.list(args)[index], gap))
        };
        // A part of a number is at most as large, and a remainder is below its divisor.
        let by_part = || match f.op(a) {
            Op::Binary(Binary::Rem | Binary::Mod, x, y) => {
                self.get(y).lo > 0 && from(y, gap - 1) || self.get(x).lo >= 0 && self.get(y).lo > 0 && from(x, gap)
            }
            Op::Binary(Binary::And, x, y) => self.get(y).lo >= 0 && from(y, gap) || self.get(x).lo >= 0 && from(x, gap),
            Op::Binary(op @ (Binary::FloorDiv | Binary::CheckedFloorDiv | Binary::Div | Binary::Shr), x, y) => {
                let one = if op == Binary::Shr { 0 } else { 1 };
                let (x_least, y_least) = (self.get(x).lo, self.get(y).lo);
                let is_smaller = x_least > 0 && y_least > one;
                x_least >= 0 && y_least >= one && from(x, gap - is_smaller as i128)
            }
            Op::Select(test, x, y) => match picks_less(f, test, x, y) {
                Some(true) => from(x, gap) || from(y, gap),
                _ => from(x, gap) && from(y, gap),
            },
            _ => false,
        };
        let by_choice = || match f.op(b) {
            Op::Select(test, x, y) => match picks_less(f, test, x, y) {
                Some(false) => to(x, gap) || to(y, gap),
                _ => to(x, gap) && to(y, gap),
            },
            Op::Part(Part::Length, list) => self.is_longer(f, a, gap, list, depth),
            _ => false,
        };
        by_a || by_b() || by_middle() || by_ways() || by_part() || by_choice()
    }

    /// Whether `a + gap` is at most the length of a list, whichever one a variable holds. That is
    /// so if all lists that ever flow into it are long enough.
    fn is_longer(&self, f: &Function, a: Val, gap: i128, list: Val, depth: u32) -> bool {
        let Type::Ref(shape) = f.ty(list) else { return false };
        // A number that is computed anew in each round says nothing about the rounds before.
        let is_fixed = |v: Val, at: Block| {
            let home = f.home(v);
            matches!(f.op(v), Op::Int(_)) || home != at && is_around(f, home, at)
        };
        if f.resized.has(shape.0.into()) || !is_fixed(a, f.home(list)) {
            return false;
        }
        let (mut variables, mut lists, mut next) = (vec![], vec![], vec![list]);
        while let Some(list) = next.pop() {
            let block = f.home(list);
            if variables.contains(&list) || lists.contains(&list) {
                continue;
            }
            let Some(fuel) = self.fuel.get().checked_sub(1) else { return false };
            self.fuel.set(fuel);
            match self.edges.as_ref().filter(|_| f.op(list) == Op::Param && block > Block(0)) {
                Some(edges) => {
                    let index = f.params(block).position(|p| p == list).expect("it is one of them");
                    next.extend(edges.of(block).map(|(_, args)| f.list(args)[index]));
                    variables.push(list);
                }
                None => lists.push(list),
            }
        }
        let is_known = |v: Val| variables.iter().all(|&list| is_fixed(v, f.home(list)));
        is_known(a)
            && lists.iter().all(|&list| {
                let length = match f.op(list) {
                    Op::Runtime(Routine::ListNew | Routine::ListZeros, args) => {
                        // `[x] * n` is never shorter than `n`.
                        let length = f.list(args)[1];
                        Some(not_below_zero(f, length).unwrap_or(length)).filter(|&length| is_known(length))
                    }
                    _ => self.lengths.get(&list).copied().filter(|_| is_known(list)),
                };
                length.is_some_and(|length| self.prove(f, a, gap, length, depth, [Val(0); 6], 0))
            })
    }

    /// Whether these are the same number, even if it was computed twice.
    fn is_same(&self, f: &Function, a: Val, b: Val) -> bool {
        let is_number = |v: Val, w: Val| {
            v == w
                || self.get(v).lo == self.get(v).hi
                    && (!self.endless || self.get(v).is_bounded())
                    && self.get(v) == self.get(w)
        };
        a == b
            || matches!(f.op(a), Op::Binary(..))
                && matches!(f.op(b), Op::Binary(..))
                && match (self.exact_sum(f, a), self.exact_sum(f, b)) {
                    (Some((x, y, how)), Some((v, w, same))) => x == v && how == same && is_number(y, w),
                    _ => {
                        matches!((self.exact_scale(f, a), self.exact_scale(f, b)), (Some((x, k)), Some((v, m))) if x == v && k == m)
                    }
                }
    }

    /// A positive constant multiple `x * k` (or `x << s`) that doesn't wrap around.
    fn exact_scale(&self, f: &Function, v: Val) -> Option<(Val, i64)> {
        let Op::Binary(op, x, y) = f.op(v) else { return None };
        if f.ty(v) != Type::Int {
            return None;
        }
        let constant = |w: Val| {
            let r = self.get(w);
            (r.lo == r.hi && (!self.endless || r.is_bounded())).then_some(r.lo)
        };
        let (x, k, checked) = match op {
            Binary::Mul | Binary::CheckedMul => {
                let checked = op == Binary::CheckedMul;
                if let Some(k) = constant(y).filter(|&k| k >= 2) {
                    (x, k, checked)
                } else {
                    let k = constant(x).filter(|&k| k >= 2)?;
                    (y, k, checked)
                }
            }
            Binary::Shl | Binary::CheckedShl => {
                let shift = constant(y).filter(|&s| (1..63).contains(&s))?;
                (x, 1i64 << shift, op == Binary::CheckedShl)
            }
            _ => return None,
        };
        let a = self.get(x);
        if a.is_empty() {
            return None;
        }
        let fits = checked
            || (!self.endless || a.is_bounded()) && a.lo.checked_mul(k).is_some() && a.hi.checked_mul(k).is_some();
        fits.then_some((x, k))
    }

    /// The two numbers that `v` is halfway between.
    fn middle(&self, f: &Function, v: Val) -> Option<(Val, Val)> {
        let (sum, by, needed) = match f.op(v) {
            Op::Binary(Binary::FloorDiv | Binary::CheckedFloorDiv | Binary::Div, sum, by) => (sum, by, 2),
            Op::Binary(Binary::Shr | Binary::CheckedShr, sum, by) => (sum, by, 1),
            _ => return None,
        };
        let (x, y, is_difference) = self.exact_sum(f, sum)?;
        (!is_difference && self.get(by) == Range::one(needed)).then_some((x, y))
    }

    /// The two sides of an addition that doesn't wrap around, or of a subtraction if the flag is
    /// set.
    fn exact_sum(&self, f: &Function, v: Val) -> Option<(Val, Val, bool)> {
        let Op::Binary(op, x, y) = f.op(v) else { return None };
        let (a, b) = (self.get(x), self.get(y));
        let fits = match op {
            _ if f.ty(v) != Type::Int || a.is_empty() || b.is_empty() => false,
            Binary::CheckedAdd | Binary::CheckedSub => true,
            Binary::Add => a.lo.checked_add(b.lo).is_some() && a.hi.checked_add(b.hi).is_some(),
            Binary::Sub => a.lo.checked_sub(b.hi).is_some() && a.hi.checked_sub(b.lo).is_some(),
            _ => false,
        };
        fits.then_some((x, y, matches!(op, Binary::Sub | Binary::CheckedSub)))
    }

    /// The value that a choice comes down to if its test is decided.
    fn chosen(&self, f: &Function, mut v: Val) -> Val {
        while let Op::Select(test, a, b) = f.op(v) {
            v = match self.get(test) {
                Range { lo: 1, .. } => a,
                Range { hi: 0, .. } => b,
                _ => break,
            };
        }
        v
    }

    fn bools(&self, op: Op) -> Range {
        let Op::Binary(op, a, b) = op else { return Range::BIT };
        let (a, b) = (self.get(a), self.get(b));
        match op {
            Binary::And => Range::new(a.lo.min(b.lo), a.hi.min(b.hi)),
            Binary::Or => Range::new(a.lo.max(b.lo), a.hi.max(b.hi)),
            _ => Range::BIT,
        }
    }

    /// After a check, its condition holds for the rest of the block and beyond.
    fn check(
        &mut self,
        f: &mut Function,
        v: Val,
        test: Val,
        failure: Failure,
        last: bool,
        each: &mut impl FnMut(Fact),
    ) {
        let proven = self.get(test).lo == 1;
        if last {
            self.report(f, v, test, failure, each);
            if proven {
                f.ops[v.0 as usize] = Op::Gone;
            }
        }
        if !proven {
            self.learn(f, test, true);
        }
    }

    /// Reports what is known about a condition that has to hold.
    fn report(&self, f: &Function, value: Val, test: Val, failure: Failure, each: &mut impl FnMut(Fact)) {
        if failure == Failure::Assertion {
            return;
        }
        let known = self.get(test);
        let decided = self.decided.iter().rev().find(|d| d.0 == test);
        match decided.map_or(f.op(test), |d| d.1) {
            op @ (Op::Compare(_, a, b) | Op::Within(a, b)) => {
                // The int that was turned into a float says more than the float.
                let a = if let Op::Unary(Unary::IntToFloat, int) = f.op(a) { int } else { a };
                let fails = known.hi == 0 || matches!(op, Op::Within(..)) && self.is_outside(f, a, b);
                let works = unless(fails, known.lo == 1);
                let floats = f.ty(a) == Type::Float;
                each(Fact { value, op, left: self.get(a), right: self.get(b), floats, failure, works });
            }
            // The operands of other conditions are of no interest, only whether the condition
            // holds. Conditions of the program that raise an exception are reported elsewhere.
            op => {
                let (all, works) = (Range::ALL, unless(known.hi == 0, known.lo == 1));
                let op = works.map_or(op, Op::Bool);
                let is_unset = matches!(failure, Failure::NotSet | Failure::NotSetHere | Failure::NoAttribute);
                if works.is_some() || is_unset || failure.exception().is_none() {
                    each(Fact { value, op, left: all, right: all, floats: false, failure, works });
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn binary(
        &mut self,
        f: &mut Function,
        v: Val,
        op: Binary,
        a: Val,
        b: Val,
        last: bool,
        each: &mut impl FnMut(Fact),
    ) -> Range {
        use Binary::*;
        let (left, right) = (self.get(a), self.get(b));
        if left.is_empty() || right.is_empty() {
            // Nothing gets here yet.
            return Range::NONE;
        }
        if let (Add | CheckedAdd | Sub | CheckedSub, Some(sides)) = (op, self.sides.get_mut(v.0 as usize)) {
            *sides = [left, right];
        }
        let (range, fits) = match op {
            Add | CheckedAdd => Range::corners(left, right, self.endless, |a, b| a + b),
            Sub | CheckedSub => self.difference(f, a, b),
            Mul | CheckedMul if a == b => {
                let (lo, hi) = left.ends(self.endless);
                let (lo, hi) = (lo.saturating_mul(lo), hi.saturating_mul(hi));
                Range::from_wide(if left.has(0) { 0 } else { lo.min(hi) }, lo.max(hi))
            }
            Mul | CheckedMul => Range::corners(left, right, self.endless, i128::saturating_mul),
            Shl | CheckedShl if right.within(Range::new(0, 63)) => {
                Range::corners(left, right, self.endless, |a, b| a.saturating_mul(1 << b))
            }
            Shr | CheckedShr if right.within(Range::new(0, 63)) => {
                (self.smaller(Range::corners(left, right, false, |a, b| a >> b).0, left, right), true)
            }
            // A negative distance has no result.
            CheckedShr => (Range::new(left.lo.min(0), left.hi.max(-1)), true),
            And if left.lo >= 0 && right.lo >= 0 => (Range::new(0, left.hi.min(right.hi)), true),
            And if left.lo >= 0 => (Range::new(0, left.hi), true),
            And if right.lo >= 0 => (Range::new(0, right.hi), true),
            And | Or | Xor => (left.or(right).same_bits(), true),
            FloorDiv | CheckedFloorDiv | Div => {
                let (range, fits) = self.quotient(left, right);
                (self.smaller(range, left, right), fits)
            }
            Mod | Rem => (self.remainder(left, right), true),
            Ratio => {
                let exact = Range::new(-(1 << 53), 1 << 53);
                let proven = left.within(exact) && right.within(exact);
                if last {
                    let works = unless(false, proven);
                    each(Fact { value: v, op: f.op(v), left, right, floats: false, failure: Failure::TooBig, works });
                    if proven {
                        f.ops[v.0 as usize] = Op::Binary(Quotient, a, b);
                    }
                }
                return Range::ALL;
            }
            _ => (Range::ALL, false),
        };
        let plain = match op {
            CheckedAdd => Add,
            CheckedSub => Sub,
            CheckedMul => Mul,
            CheckedShl => Shl,
            CheckedShr => {
                if last {
                    let works = unless(right.hi < 0, right.lo >= 0);
                    each(Fact {
                        value: v,
                        op: f.op(v),
                        left,
                        right,
                        floats: false,
                        failure: Failure::NegativeShift,
                        works,
                    });
                    if right.within(Range::new(0, 63)) {
                        f.ops[v.0 as usize] = Op::Binary(Shr, a, b);
                    }
                }
                return range;
            }
            // When nothing is negative, rounding down and rounding toward zero agree.
            FloorDiv | CheckedFloorDiv if left.lo >= 0 && right.lo > 0 => Div,
            Mod if left.lo >= 0 && right.lo > 0 => Rem,
            FloorDiv | CheckedFloorDiv | Mod if last => {
                let failure = if right.has(0) { Failure::DivideByZero } else { Failure::TooBig };
                let works = unless(right == Range::new(0, 0), fits && !right.has(0));
                each(Fact { value: v, op: f.op(v), left, right, floats: false, failure, works });
                if op == CheckedFloorDiv && fits {
                    f.ops[v.0 as usize] = Op::Binary(FloorDiv, a, b);
                }
                return range;
            }
            Add | Sub | Mul | Shl if !fits => return Range::ALL,
            _ => return range,
        };
        if last {
            let is_backwards = op == CheckedShl && right.hi < 0;
            let failure = if is_backwards { Failure::NegativeShift } else { Failure::TooBig };
            let works = unless(is_backwards, fits);
            each(Fact { value: v, op: f.op(v), left, right, floats: false, failure, works });
            if fits {
                f.ops[v.0 as usize] = Op::Binary(plain, a, b);
            }
        }
        range
    }

    /// `a - b`, which also depends on which of them is larger.
    fn difference(&self, f: &Function, a: Val, b: Val) -> (Range, bool) {
        let (left, right) = (self.get(a), self.get(b));
        let ((al, ah), (bl, bh)) = (left.ends(self.endless), right.ends(self.endless));
        let (mut lo, mut hi) = (al.saturating_sub(bh), ah.saturating_sub(bl));
        // With a constant on one side, the ranges say it all.
        if !self.below.is_empty() && left.lo != left.hi && right.lo != right.hi {
            let least = |x: Val, y: Val| [1, 0].into_iter().find(|&gap| self.is_below(f, x, gap, y));
            if let Some(gap) = least(b, a).filter(|_| lo < 1) {
                lo = lo.max(gap.into());
            } else if let Some(gap) = least(a, b).filter(|_| hi > -1) {
                hi = hi.min(-i128::from(gap));
            }
        }
        Range::from_wide(lo, hi)
    }

    /// The range of a result that is closer to zero than `from`. If `from` has no limit, neither
    /// has the result.
    fn smaller(&self, result: Range, from: Range, by: Range) -> Range {
        let (down, up) = (self.endless && from.lo == i64::MIN, self.endless && from.hi == i64::MAX);
        if (down || up) && by.lo < 0 {
            return Range::ALL;
        }
        Range::new(if down { i64::MIN } else { result.lo }, if up { i64::MAX } else { result.hi })
    }

    fn quotient(&self, a: Range, b: Range) -> (Range, bool) {
        // The numbers closest to zero give the largest results.
        let parts = [Range::new(b.lo, b.hi.min(-1)), Range::new(b.lo.max(1), b.hi)];
        let parts = parts.into_iter().filter(|part| !part.is_empty());
        let parts = parts.map(|part| {
            Range::corners(a, part, self.endless, |a, b| a.div_euclid(b) - ((b < 0 && a.rem_euclid(b) != 0) as i128))
        });
        parts.reduce(|x, y| (x.0.or(y.0), x.1 && y.1)).unwrap_or((Range::ALL, false))
    }

    /// The remainder has the sign of the divisor and is closer to zero.
    fn remainder(&self, a: Range, b: Range) -> Range {
        if a.lo >= 0 && b.lo > a.hi {
            return a;
        }
        let hi = if b.hi <= 0 { 0 } else { b.hi - 1 + (self.endless && b.hi == i64::MAX) as i64 };
        let lo = if b.lo >= 0 { 0 } else { b.lo + 1 - (self.endless && b.lo == i64::MIN) as i64 };
        Range::new(lo, if a.lo >= 0 && b.lo >= 0 { hi.min(a.hi) } else { hi })
    }

    /// The most steps from `low` to `high`.
    fn distance(&self, low: Range, high: Range, step: Range) -> i128 {
        let ((low_lo, low_hi), (high_lo, high_hi)) = (low.ends(self.endless), high.ends(self.endless));
        let (up, down) = (high_hi - low_lo, low_hi - high_lo);
        let rounds = match step.lo {
            1 => up,
            2.. => up.max(0) / step.lo as i128 + 1,
            _ => up.max(down),
        };
        rounds.max(0)
    }

    /// For each parameter of a loop: the furthest it can go, from how much one round adds and how
    /// many rounds there are.
    fn limits(&self, f: &Function) -> Vec<Range> {
        let mut limits = vec![Range::ALL; f.ops.len()];
        let all_run = f.loops.iter().all(|l| l.runs);
        let mut steps = Steps { f, pass: self, all_run, edges: Edges::new(f), budget: 0, known: vec![], base: Val(0) };
        for at in &f.loops {
            for (index, param) in f.params(at.header).enumerate() {
                if f.ty(param) != Type::Int || at.counter.is_some_and(|c| c.param == param) {
                    continue;
                }
                (steps.base, steps.budget) = (param, LARGEST_WEB);
                steps.known.clear();
                let Some(end) = steps.once_around(at.header, index, 0) else { continue };
                let rounds = steps.rounds(at);
                // The start of the range is what the parameter begins with or is set to. The steps
                // are added to that.
                let before = steps.edges.of(at.header).filter(|(from, _)| *from < at.header);
                let before = before.fold(Range::NONE, |all, (_, args)| all.or(self.get(f.list(args)[index])));
                let start = before.or(end.fresh);
                let by_rounds = (end.lo.saturating_mul(rounds), end.hi.saturating_mul(rounds));
                let start = start.ends(self.endless);
                let lo = by_rounds.0.max(end.down).min(0).saturating_add(start.0);
                let hi = by_rounds.1.min(end.up).max(0).saturating_add(start.1);
                let limit = &mut limits[param.0 as usize];
                *limit = limit.and(Range::from_wide(lo, hi).0);
                let limit = limit.ends(self.endless);
                // The parameter of an inner loop starts from this one, so its own limit is only a
                // step away.
                for &(v, step) in steps.known.iter().filter(|k| k.1.fresh.is_empty() && f.op(k.0) == Op::Param) {
                    let (lo, hi) = (step.lo.saturating_add(limit.0), step.hi.saturating_add(limit.1));
                    let inner = &mut limits[v.0 as usize];
                    *inner = inner.and(Range::from_wide(lo, hi).0);
                }
            }
        }
        limits
    }
}

/// How a value relates to a parameter of a loop: the parameter plus something from `lo` to `hi`, or
/// a value from `fresh` that doesn't depend on it.
#[derive(Clone, Copy)]
struct Step {
    lo: i128,
    hi: i128,
    fresh: Range,
    /// The sums of all negative and of all positive steps on the way, as if each addition ran in
    /// every round.
    down: i128,
    up: i128,
}

impl Step {
    const NONE: Step = Step { lo: 0, hi: 0, fresh: Range::NONE, down: 0, up: 0 };

    fn or(self, other: Step) -> Step {
        Step {
            lo: self.lo.min(other.lo),
            hi: self.hi.max(other.hi),
            fresh: self.fresh.or(other.fresh),
            down: self.down.saturating_add(other.down),
            up: self.up.saturating_add(other.up),
        }
    }
}

struct Steps<'p> {
    f: &'p Function,
    pass: &'p Pass<'p>,
    edges: Edges,
    /// Whether every round of every loop takes time.
    all_run: bool,
    /// How many more values this may look at, so that unusual code can't take long.
    budget: u32,
    /// Values that were already followed. Their additions only count the first time.
    known: Vec<(Val, Step)>,
    base: Val,
}

impl Steps<'_> {
    /// How the parameter changes from the start of one round to the start of the next.
    fn once_around(&mut self, header: Block, index: usize, depth: u32) -> Option<Step> {
        self.any_of(header, index, depth, |from| from >= header)
    }

    /// The value of a parameter, from any of the jumps that `counts` picks.
    fn any_of(&mut self, block: Block, index: usize, depth: u32, counts: impl Fn(Block) -> bool) -> Option<Step> {
        let jumps: Vec<List> = self.edges.of(block).filter(|(from, _)| counts(*from)).map(|(_, args)| args).collect();
        let mut all: Option<Step> = None;
        for args in jumps {
            let step = self.follow(self.f.list(args)[index], depth + 1)?;
            all = Some(all.map_or(step, |all| all.or(step)));
        }
        all
    }

    fn rounds(&self, l: &Loop) -> i128 {
        let Some(index) = self.pass.headers[l.header.0 as usize].filter(|_| l.counter.is_some()) else {
            return most(l);
        };
        let [low, high, step] = self.pass.counts[index as usize];
        self.pass.distance(low, high, step).min(most(l))
    }

    /// How often an operation can run in total: as often as the innermost loop around it. An inner
    /// loop comes after the outer one in the list.
    fn runs(&self, v: Val) -> i128 {
        if self.all_run {
            return 1 << 61;
        }
        let block = self.f.home(v);
        self.f.loops.iter().rfind(|l| l.header <= block && block < l.end).map_or(1, most)
    }

    fn follow(&mut self, v: Val, depth: u32) -> Option<Step> {
        if v == self.base {
            return Some(Step::NONE);
        }
        self.budget = self.budget.checked_sub(1)?;
        if depth > LONGEST_CHAIN {
            return None;
        }
        if let Some((_, step)) = self.known.iter().rev().take(64).find(|k| k.0 == v) {
            return Some(Step { down: 0, up: 0, ..*step });
        }
        let step = match self.f.op(v) {
            _ if v < self.base => self.fresh(v),
            Op::Binary(op @ (Binary::CheckedAdd | Binary::CheckedSub | Binary::Add | Binary::Sub), a, b) => {
                self.sum(v, op, a, b, depth)?
            }
            Op::Select(_, a, b) => {
                let first = self.follow(a, depth + 1)?;
                first.or(self.follow(b, depth + 1)?)
            }
            Op::Param => self.param(v, depth)?,
            _ => self.fresh(v),
        };
        self.known.push((v, step));
        Some(step)
    }

    fn fresh(&self, v: Val) -> Step {
        // `lo` and `hi` are 0, which is always possible: the parameter may not change.
        Step { fresh: self.pass.get(v), ..Step::NONE }
    }

    /// The same for a value whose parts were already followed. Their additions only count the first
    /// time, so they are kept here.
    fn fresh_after(&self, v: Val, parts: Step) -> Step {
        Step { down: parts.down, up: parts.up, ..self.fresh(v) }
    }

    fn sum(&mut self, v: Val, op: Binary, a: Val, b: Val, depth: u32) -> Option<Step> {
        let minus = matches!(op, Binary::Sub | Binary::CheckedSub);
        let (left, right) = (self.follow(a, depth + 1)?, self.follow(b, depth + 1)?);
        let moves = |step: &Step| step.fresh.is_empty();
        let (base, by) = match (moves(&left), moves(&right)) {
            (true, false) => (left, self.pass.sides[v.0 as usize][1]),
            (false, true) if !minus => (right, self.pass.sides[v.0 as usize][0]),
            // The range of the sum itself is always correct.
            _ => return Some(self.fresh_after(v, left.or(right))),
        };
        if by.is_empty() {
            return None;
        }
        let (lo, hi) = by.ends(self.pass.endless);
        let (lo, hi) = if minus { (-hi, -lo) } else { (lo, hi) };
        let runs = self.runs(v);
        Some(Step {
            lo: base.lo.saturating_add(lo),
            hi: base.hi.saturating_add(hi),
            fresh: base.fresh,
            down: base.down.saturating_add(lo.min(0).saturating_mul(runs)),
            up: base.up.saturating_add(hi.max(0).saturating_mul(runs)),
        })
    }

    /// A value that comes from several blocks, or through an inner loop.
    fn param(&mut self, v: Val, depth: u32) -> Option<Step> {
        let f = self.f;
        let block = f.home(v);
        let index = (v.0 - f.block(block).first) as usize;
        let start = self.any_of(block, index, depth, |from| from < block)?;
        let Some(inner) = self.pass.headers[block.0 as usize] else { return Some(start) };
        // Inside, the changes count from the inner loop's own parameter.
        let outer = std::mem::replace(&mut self.base, v);
        let known = std::mem::take(&mut self.known);
        let round = self.once_around(block, index, depth + 1);
        self.base = outer;
        self.known = known;
        let (round, rounds) = (round?, self.rounds(&f.loops[inner as usize]));
        if !start.fresh.is_empty() || !round.fresh.is_empty() {
            // The inner loop also adds to numbers that don't come from the parameter.
            return Some(self.fresh_after(v, start.or(round)));
        }
        Some(Step {
            lo: start.lo.saturating_add(round.lo.saturating_mul(rounds).min(0)),
            hi: start.hi.saturating_add(round.hi.saturating_mul(rounds).max(0)),
            fresh: Range::NONE,
            down: start.down.saturating_add(round.down),
            up: start.up.saturating_add(round.up),
        })
    }
}

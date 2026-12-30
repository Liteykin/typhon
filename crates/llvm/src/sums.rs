//! Loops that only add up the items of lists.
//!
//! LLVM adds up several items at once, but not if each sum has to be tested. So this code does it
//! itself. It keeps pairs of sums, each moved up by 2**62. While such a sum is between 0 and
//! 2**63, adding any int either leaves it there, or sets its highest bit even if the result wraps
//! around. So to know that all of them were exact, it is enough to collect their highest bits,
//! which takes a single operation for each addition. A test of an item, like `assert 0 <= x <=
//! 1000`, adds its own bits to them if it fails.
//!
//! If anything went wrong, the loop starts again from the beginning, one item at a time and with
//! all of its tests. It also adds up any items left over after the last group of pairs.

use crate::function::Translator;
use typhon_ir::{Binary, Block, Counter, End, Function, List, Loop, Op, Order, Part, Slot, Type, Unary, Val};
use typhon_ir::{Exits, layout, place};

pub struct Sum {
    pub header: Block,
    /// The block after the loop, and the values for its parameters.
    pub done: Block,
    args: List,
    counter: Counter,
    /// The next number of the counter.
    next: Val,
    /// The sum at the start of each round, and at its end.
    before: Val,
    after: Val,
    /// The values that are added in each round, and whether they are subtracted instead.
    terms: Vec<(Val, bool)>,
    /// What has to be true in each round.
    tests: Vec<Val>,
    /// Whether the sum can't get too large as long as all tests hold.
    is_proven: bool,
}

/// The number of pairs of sums. Several are needed to keep a processor busy that takes some time
/// for each addition, while staying within the target's vector registers.
const PAIRS: usize = if cfg!(target_arch = "x86_64") { 4 } else { 8 };
const ROOM: u64 = 1 << 62;
const MOST_TERMS: usize = 3;
const MOST_TESTS: usize = 4;

/// The loops that are nothing but a sum.
pub fn sums(f: &Function, live: &[bool], exits: &Exits) -> Vec<Sum> {
    f.loops.iter().filter_map(|l| sum(f, live, exits, l)).collect()
}

fn sum(f: &Function, live: &[bool], exits: &Exits, l: &Loop) -> Option<Sum> {
    let (header, counter) = (l.header, l.counter?);
    if l.end.0 != header.0 + 1 || l.runs || f.op(counter.step) != Op::Int(1) {
        return None;
    }
    let End::Branch(test, back, done) = f.block(header).end else { return None };
    let Op::Compare(Order::Lt, next, high) = f.op(test) else { return None };
    if back.block != header || done.block == header || high != counter.high {
        return None;
    }
    let is_live = |v: &Val| live[v.0 as usize];
    let others: Vec<(Val, Val)> = f
        .params(header)
        .zip(f.list(back.args).iter().copied())
        .filter(|(param, _)| is_live(param) && *param != counter.param)
        .collect();
    let [(before, after)] = others[..] else { return None };
    let is_inside = |v: Val| f.home(v) == header && !f.op(v).is_constant();
    if f.ty(before) != Type::Int
        || !matches!(f.op(next), Op::Binary(Binary::Add, a, b) if a == counter.param && b == counter.step)
        || f.params(header).zip(f.list(back.args)).any(|(param, &arg)| param == counter.param && arg != next)
    {
        return None;
    }

    // Takes the sum apart into the values that are added to it.
    let (mut terms, mut open, mut seen) = (vec![], vec![(after, false)], vec![test, next]);
    let mut is_proven = true;
    while let Some((v, is_less)) = open.pop() {
        match f.op(v) {
            Op::Binary(op @ (Binary::Add | Binary::CheckedAdd | Binary::Sub | Binary::CheckedSub), a, b)
                if is_inside(v) =>
            {
                is_proven &= matches!(op, Binary::Add | Binary::Sub);
                seen.push(v);
                open.extend([(a, is_less), (b, is_less != matches!(op, Binary::Sub | Binary::CheckedSub))]);
            }
            _ => terms.push((v, is_less)),
        }
    }
    let place = terms.iter().position(|term| *term == (before, false))?;
    terms.remove(place);
    let mut reads = false;
    if terms.is_empty() || terms.len() > MOST_TERMS {
        return None;
    }
    let mut tests = vec![];
    let mut in_pairs = vec![];
    for v in f.body(header).filter(is_live) {
        if let Op::Check(test, ..) = f.op(v) {
            tests.push(test);
            in_pairs.push(v);
        }
    }
    let mut all = terms.iter().map(|term| term.0).chain(tests.iter().copied());
    if tests.len() > MOST_TESTS || !all.all(|v| works_in_pairs(f, v, header, &counter, &mut in_pairs, &mut reads)) {
        return None;
    }
    seen.append(&mut in_pairs);
    let can_all_go = f.body(header).filter(|v| is_live(v) && is_inside(*v)).all(|v| seen.contains(&v));
    // Without anything to test, LLVM can do it.
    if !reads || !can_all_go || tests.is_empty() && !seen.iter().any(|&v| exits.find(v).is_some()) {
        return None;
    }

    // Later code may only use the last sum and the last number, and only as arguments of the jump.
    let mut is_used = false;
    let mut note = |v: Val| is_used |= is_inside(v);
    for block in f.all_blocks().filter(|&block| block != header) {
        f.body(block).filter(is_live).for_each(|v| f.uses(f.op(v), &mut note));
        match f.block(block).end {
            End::Branch(test, ..) => note(test),
            End::Return(Some(v)) => note(v),
            _ => {}
        }
        f.block(block).end.targets().for_each(|to| f.list(to.args).iter().for_each(|&v| note(v)));
    }
    is_used |= f.list(done.args).iter().any(|&v| is_inside(v) && v != after && v != next);
    (!is_used).then_some(Sum {
        header,
        done: done.block,
        args: done.args,
        counter,
        next,
        before,
        after,
        terms,
        tests,
        is_proven,
    })
}

/// Whether a value can be computed for two rounds at once.
fn works_in_pairs(f: &Function, v: Val, header: Block, by: &Counter, seen: &mut Vec<Val>, reads: &mut bool) -> bool {
    if f.home(v) != header || f.op(v).is_constant() || seen.contains(&v) {
        return matches!(f.ty(v), Type::Int | Type::Bool);
    }
    let is_int = |v: Val| f.ty(v) == Type::Int;
    let parts = match f.op(v) {
        Op::At(items, index, Slot::WHOLE) if index == by.param && is_int(v) => {
            *reads = true;
            seen.push(v);
            return f.home(items) != header
                || matches!(f.op(items), Op::Part(Part::Items, list) if f.home(list) != header && {
                    seen.push(items);
                    true
                });
        }
        Op::Binary(Binary::Add | Binary::Sub | Binary::And | Binary::Or | Binary::Xor, a, b) => vec![a, b],
        Op::Compare(_, a, b) if is_int(a) => vec![a, b],
        Op::Select(test, a, b) => vec![test, a, b],
        Op::Unary(Unary::Not | Unary::BoolToInt, a) => vec![a],
        _ => return false,
    };
    seen.push(v);
    parts
        .into_iter()
        .all(|part| matches!(f.ty(part), Type::Int | Type::Bool) && works_in_pairs(f, part, header, by, seen, reads))
}

/// The type of a pair of values.
fn pair(ty: Type) -> &'static str {
    if ty == Type::Bool { "<2 x i1>" } else { "<2 x i64>" }
}

impl Translator<'_, '_> {
    pub fn sum_at(&self, header: Block) -> Option<&Sum> {
        self.sums.iter().find(|sum| sum.header == header)
    }

    /// The code in front of such a loop.
    pub fn write_sum(&mut self, index: usize) -> String {
        let sum = &self.sums[index];
        let (h, header, done, before) = (sum.header.0, sum.header, sum.done, sum.before);
        let (counter, terms, tests) = (sum.counter, sum.terms.clone(), sum.tests.clone());
        let is_noted = !sum.is_proven || tests.is_empty();
        let (last, last_note) = (terms.len() - 1, terms.len() + tests.len() - 1);
        let high = self.get(counter.high);
        self.line(format_args!("%s{h}count = sub i64 {high}, %in{}", counter.param.0));
        self.line(format_args!("%s{h}rounds = and i64 %s{h}count, -{}", 2 * PAIRS));
        self.line(format_args!("%s{h}pays = icmp sge i64 %s{h}count, {}", 2 * PAIRS));
        self.line(format_args!("%s{h}start = add i64 %in{}, {ROOM}", before.0));
        self.line(format_args!("%s{h}first = insertelement <2 x i64> splat (i64 {ROOM}), i64 %s{h}start, i64 0"));
        let mut ready = vec![];
        terms.iter().for_each(|term| self.prepare(term.0, header, &mut ready));
        tests.iter().for_each(|&test| self.prepare(test, header, &mut ready));
        self.line(format_args!("br i1 %s{h}pays, label %sums{h}, label %b{h}"));

        self.start(format!("sums{h}"));
        self.line(format_args!("%s{h}at = phi i64 [ 0, %sum{h} ], [ %s{h}next, %sums{h} ]"));
        for pair in 0..PAIRS {
            let first = if pair == 0 { format!("%s{h}first") } else { format!("splat (i64 {ROOM})") };
            self.line(format_args!(
                "%s{h}p{pair} = phi <2 x i64> [ {first}, %sum{h} ], [ %s{h}p{pair}t{last}, %sums{h} ]"
            ));
            self.line(format_args!(
                "%s{h}n{pair} = phi <2 x i64> [ {first}, %sum{h} ], [ %s{h}n{pair}t{last_note}, %sums{h} ]"
            ));
        }
        self.line(format_args!("%s{h}index = add i64 %in{}, %s{h}at", counter.param.0));
        for pair in 0..PAIRS {
            let mut done: Vec<Val> = vec![];
            let (mut old, mut note) = (format!("%s{h}p{pair}"), format!("%s{h}n{pair}"));
            for (number, &(term, is_less)) in terms.iter().enumerate() {
                let value = self.pair_of(term, header, pair, &mut done);
                let word = if is_less { "sub" } else { "add" };
                let (new, noted) = (format!("%s{h}p{pair}t{number}"), format!("%s{h}n{pair}t{number}"));
                self.line(format_args!("{new} = {word} <2 x i64> {old}, {value}"));
                if is_noted {
                    self.line(format_args!("{noted} = or <2 x i64> {note}, {new}"));
                    note = noted;
                }
                old = new;
            }
            for (number, &test) in tests.iter().enumerate() {
                let bits = self.bits_unless(test, header, pair, &mut done);
                let noted = format!("%s{h}n{pair}t{}", terms.len() + number);
                self.line(format_args!("{noted} = or <2 x i64> {note}, {bits}"));
                note = noted;
            }
        }
        self.line(format_args!("%s{h}next = add nuw i64 %s{h}at, {}", 2 * PAIRS));
        self.line(format_args!("%s{h}more = icmp ult i64 %s{h}next, %s{h}rounds"));
        self.line(format_args!("br i1 %s{h}more, label %sums{h}, label %summed{h}"));

        // Adding up the sums uses the same test.
        self.start(format!("summed{h}"));
        let mut notes: Vec<String> = (0..PAIRS).map(|pair| format!("%s{h}n{pair}t{last_note}")).collect();
        let mut all: Vec<String> = (0..PAIRS).map(|pair| format!("%s{h}p{pair}t{last}")).collect();
        while all.len() > 1 {
            let mut left = vec![];
            for two in all.chunks(2) {
                let other = self.value(format_args!("sub <2 x i64> {}, splat (i64 {ROOM})", two[1]));
                left.push(self.value(format_args!("add <2 x i64> {}, {other}", two[0])));
                notes.push(left[left.len() - 1].clone());
            }
            all = left;
        }
        let mut note = notes[0].clone();
        for other in &notes[1..] {
            note = self.value(format_args!("or <2 x i64> {note}, {other}"));
        }
        let [a, b] = [0, 1].map(|at| self.value(format_args!("extractelement <2 x i64> {}, i64 {at}", all[0])));
        let b = self.value(format_args!("sub i64 {b}, {ROOM}"));
        let both = self.value(format_args!("add i64 {a}, {b}"));
        let bits = self.value(format_args!("call i64 @llvm.vector.reduce.or.v2i64(<2 x i64> {note})"));
        let bits = self.value(format_args!("or i64 {bits}, {both}"));
        self.line(format_args!("%s{h}all = sub i64 {both}, {ROOM}"));
        self.line(format_args!("%s{h}last = add i64 %in{}, %s{h}rounds", counter.param.0));
        let is_exact = self.value(format_args!("icmp sge i64 {bits}, 0"));
        self.line(format_args!("br i1 {is_exact}, label %added{h}, label %b{h}, !prof !1"));

        self.start(format!("added{h}"));
        self.enter_lists(header);
        self.write_lengths_after(header);
        let is_left = self.value(format_args!("icmp slt i64 %s{h}last, {high}"));
        self.line(format_args!("br i1 {is_left}, label %b{h}, label %b{}", done.0));
        std::mem::take(&mut self.out)
    }

    /// The values that a parameter of the loop can start with, and the labels that they come from.
    pub fn ways_into_sum(&self, sum: &Sum, param: Val) -> [(String, String); 3] {
        let h = sum.header.0;
        let new = if param == sum.before { format!("%s{h}all") } else { format!("%s{h}last") };
        let old = format!("%in{}", param.0);
        [(old.clone(), format!("sum{h}")), (old, format!("summed{h}")), (new, format!("added{h}"))]
    }

    /// The value of a parameter of the block after the loop, and the label that it comes from.
    pub fn after_sum(&self, sum: &Sum, index: usize) -> (String, String) {
        let (h, arg) = (sum.header.0, self.f.list(sum.args)[index]);
        let value = match arg {
            _ if arg == sum.after => format!("%s{h}all"),
            _ if arg == sum.next => format!("%s{h}last"),
            _ => self.get(arg),
        };
        (value, format!("added{h}"))
    }

    /// Computes what is the same in all rounds.
    fn prepare(&mut self, v: Val, header: Block, ready: &mut Vec<Val>) {
        let (f, h) = (self.f, header.0);
        if ready.contains(&v) {
            return;
        }
        ready.push(v);
        if f.op(v).is_constant() {
            return;
        }
        if f.home(v) != header {
            let (ty, one) = (crate::module::name(f.ty(v)), self.get(v));
            let two = self.value(format_args!("insertelement {} poison, {ty} {one}, i64 0", pair(f.ty(v))));
            let ty = pair(f.ty(v));
            return self.line(format_args!(
                "%s{h}v{} = shufflevector {ty} {two}, {ty} poison, <2 x i32> zeroinitializer",
                v.0
            ));
        }
        if let Op::At(items, ..) = f.op(v) {
            let address = match f.op(items) {
                Op::Part(_, list) if self.find_here(list).is_some() => format!("%here{}", list.0),
                Op::Part(part, list) if f.home(items) == header => {
                    let note = self.constants.memory_note(place::place(f, f.op(items)));
                    let list = self.get(list);
                    let from = self.field(&list, layout::PARTS[part as usize]);
                    self.value(format_args!("load ptr, ptr {from}, !tbaa !{note}"))
                }
                _ => self.get(items),
            };
            return self.line(format_args!("%s{h}v{} = getelementptr inbounds i8, ptr {address}, i64 0", v.0));
        }
        f.uses(f.op(v), |part| self.prepare(part, header, ready));
    }

    /// A pair of numbers whose highest bits are 1 where a test fails. They can also be 1 where it
    /// holds: then the loop only takes longer.
    fn bits_unless(&mut self, test: Val, header: Block, number: usize, done: &mut Vec<Val>) -> String {
        let int = |v: Val| if let Op::Int(value) = self.f.op(v) { Some(value) } else { None };
        // `x <= most` and `least <= x`, if the difference always has the right sign.
        let (most, least, x) = match self.f.op(test) {
            Op::Compare(Order::Le, x, n) | Op::Compare(Order::Ge, n, x) if int(n) >= Some(0) => (int(n), None, x),
            Op::Compare(Order::Lt, x, n) | Op::Compare(Order::Gt, n, x) if int(n) >= Some(1) => {
                (int(n).map(|n| n - 1), None, x)
            }
            Op::Compare(Order::Le, n, x) | Op::Compare(Order::Ge, x, n) if int(n).is_some_and(|n| n <= 0) => {
                (None, int(n), x)
            }
            Op::Compare(Order::Lt, n, x) | Op::Compare(Order::Gt, x, n) if int(n).is_some_and(|n| n < 0) => {
                (None, int(n).map(|n| n + 1), x)
            }
            _ => (None, None, test),
        };
        let x = self.pair_of(x, header, number, done);
        match (most, least) {
            (Some(most), _) => self.value(format_args!("sub <2 x i64> splat (i64 {most}), {x}")),
            (_, Some(0)) => x,
            (_, Some(least)) => self.value(format_args!("sub <2 x i64> {x}, splat (i64 {least})")),
            _ => {
                let fails = self.value(format_args!("xor <2 x i1> {x}, splat (i1 true)"));
                self.value(format_args!("sext <2 x i1> {fails} to <2 x i64>"))
            }
        }
    }

    /// The value for two rounds.
    fn pair_of(&mut self, v: Val, header: Block, number: usize, done: &mut Vec<Val>) -> String {
        let (f, h, n) = (self.f, header.0, v.0);
        match f.op(v) {
            Op::Int(value) => return format!("splat (i64 {value})"),
            Op::Bool(value) => return format!("splat (i1 {value})"),
            _ if f.home(v) != header => return format!("%s{h}v{n}"),
            _ => {}
        }
        let name = format!("%s{h}v{n}p{number}");
        if done.contains(&v) {
            return name;
        }
        done.push(v);
        let mut get = |t: &mut Self, v: Val| t.pair_of(v, header, number, done);
        match f.op(v) {
            Op::At(..) => {
                let note = self.constants.memory_note(place::items(f.ty(v)));
                let first = self.value(format_args!("getelementptr inbounds i64, ptr %s{h}v{n}, i64 %s{h}index"));
                let from = self.value(format_args!("getelementptr inbounds i64, ptr {first}, i64 {}", 2 * number));
                self.line(format_args!("{name} = load <2 x i64>, ptr {from}, align 8, !tbaa !{note}"));
            }
            Op::Binary(op, a, b) => {
                let word = match op {
                    Binary::Add => "add",
                    Binary::Sub => "sub",
                    Binary::And => "and",
                    Binary::Or => "or",
                    Binary::Xor => "xor",
                    _ => unreachable!("only these work in pairs"),
                };
                let (a_, b_) = (get(self, a), get(self, b));
                self.line(format_args!("{name} = {word} {} {a_}, {b_}", pair(f.ty(v))));
            }
            Op::Compare(order, a, b) => {
                let word = match order {
                    Order::Eq => "eq",
                    Order::Ne => "ne",
                    Order::Lt => "slt",
                    Order::Le => "sle",
                    Order::Gt => "sgt",
                    Order::Ge => "sge",
                };
                let (a, b) = (get(self, a), get(self, b));
                self.line(format_args!("{name} = icmp {word} <2 x i64> {a}, {b}"));
            }
            Op::Select(test, a, b) => {
                let ty = pair(f.ty(v));
                let (test, a, b) = (get(self, test), get(self, a), get(self, b));
                self.line(format_args!("{name} = select <2 x i1> {test}, {ty} {a}, {ty} {b}"));
            }
            Op::Unary(Unary::Not, a) => {
                let a = get(self, a);
                self.line(format_args!("{name} = xor <2 x i1> {a}, splat (i1 true)"));
            }
            Op::Unary(_, a) => {
                let a = get(self, a);
                self.line(format_args!("{name} = zext <2 x i1> {a} to <2 x i64>"));
            }
            _ => unreachable!("only these work in pairs"),
        }
        name
    }
}

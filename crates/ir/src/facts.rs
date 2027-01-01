//! What holds in a whole program, from looking at all of its functions together.
//!
//! [`crate::ranges`] looks at one function, and knows nothing about its callers or the contents of
//! the lists that it gets. For `typhon build`, the program is complete. So this module collects
//! everything that is ever written to a cell (see `regions.rs`), and a read from the cell can
//! only give that: the arguments of all calls, the results of functions, the items of lists and
//! their lengths. That removes an `assert` that always holds, and the test of an index into a list
//! that is always long enough.
//!
//! It starts with the code of the module and with empty cells. Each function that runs adds what it
//! writes, and the functions that read from these cells are looked at again. In the end, every
//! function was looked at with everything that is written anywhere, and adds nothing to it. So if
//! all numbers were as expected up to some moment, the next one is too.

use crate::ranges::{endless_ranges, ranges_given};
use crate::regions::{ANYWHERE, Cells, Does, Regions, does};
use crate::wide::{Growth, Outlook, SMALL, outlook};
use crate::{Function, Hook, Layout, Op, Part, Range, Ranges, Routine, Signature, Type, Val};
use typhon_abi::layout::FIELDS;
use typhon_base::Set;

pub struct Body {
    pub number: u32,
    /// With all of its checks.
    pub before: Function,
    /// Without the checks that can't fail.
    pub f: Function,
    pub ranges: Ranges,
    pub growth: Growth,
}

/// How often the range of a cell can grow step by step. After `SMALL_STEPS`, it grows to the next
/// number that the program compares with, and after `LARGE_STEPS` to its end.
const SMALL_STEPS: u8 = 3;
const LARGE_STEPS: u8 = 8;

/// How often each function is looked at on average before all ranges that still grow go to their
/// ends at once.
const MOST_LOOKS: usize = 12;

struct Facts<'p> {
    hooks: &'p [(Hook, u32)],
    globals: usize,
    regions: Regions,
    cells: Vec<Cells>,
    /// The range of each cell.
    known: Vec<Range>,
    /// How often each range changed.
    changes: Vec<u8>,
    /// The functions that read each cell, by their index.
    readers: Vec<Vec<u32>>,
    /// The index of each function in the list.
    places: Vec<Option<u32>>,
    /// The functions that can be called.
    runs: Vec<bool>,
    /// The functions among them that have to be looked at.
    open: Vec<bool>,
    /// Whether the wide version of each function can run too.
    is_wide: Vec<bool>,
    /// The numbers that the program compares with, sorted.
    limits: Vec<i64>,
    /// Whether the functions were looked at too often already.
    hurries: bool,
}

/// Finds out what holds in a program. `functions` are all that can run, with their numbers,
/// `module` is the one that runs first, and `hooks` are those that the runtime calls.
pub fn facts(
    functions: Vec<(u32, Function)>,
    module: u32,
    hooks: &[(Hook, u32)],
    signatures: &[Signature],
    globals: usize,
    layouts: &[Layout],
) -> (Vec<Body>, Outlook) {
    let all: Vec<(u32, &Function)> = functions.iter().map(|(number, f)| (*number, f)).collect();
    let params = signatures.iter().map(|signature| signature.params.len());
    let (regions, cells) = Regions::new(&all, params, globals, hooks, layouts);
    let mut places = vec![None; signatures.len()];
    all.iter().enumerate().for_each(|(place, (number, _))| places[*number as usize] = Some(place as u32));
    let mut known = vec![Range::NONE; regions.count()];
    regions.unknown().for_each(|cell| known[cell as usize] = Range::ALL);
    let mut readers: Vec<Vec<u32>> = vec![vec![]; regions.count()];
    for (place, ((_, f), cells)) in all.iter().zip(&cells).enumerate() {
        let mut reads: Vec<u32> = reads(f, cells, &regions);
        reads.sort_unstable();
        reads.dedup();
        reads.into_iter().for_each(|cell| readers[cell as usize].push(place as u32));
    }
    let mut facts = Facts {
        hooks,
        globals,
        known,
        changes: vec![0; regions.count()],
        regions,
        cells,
        readers,
        places,
        runs: vec![false; functions.len()],
        open: vec![false; functions.len()],
        is_wide: vec![false; functions.len()],
        limits: limits(&all),
        hurries: false,
    };
    for global in read_early(&all, module, hooks, signatures.len()) {
        facts.add(facts.regions.global(global), Range::one(0));
    }
    facts.reach(module);
    hooks.iter().for_each(|hook| facts.reach(hook.1));
    let looked = facts.settle(&all);
    let mut bodies = vec![];
    for ((number, before), looked) in functions.into_iter().zip(looked) {
        // A function that is never called is only there because dead code mentions it.
        let (mut f, ranges, growth) = looked.unwrap_or_else(|| look(&before, &[]));
        write_numbers(&mut f, &ranges);
        bodies.push(Body { number, before, f, ranges, growth });
    }
    let growths: Vec<_> = bodies.iter().map(|body| (body.number, &body.growth)).collect();
    let outlook = outlook(&growths, hooks, signatures.len(), globals);
    (bodies, outlook)
}

type Looked = (Function, Ranges, Growth);

/// Puts a number in the place of each operation that can only ever read that one, like an item of
/// a tuple in a variable of the module that is set once.
fn write_numbers(f: &mut Function, ranges: &Ranges) {
    for v in (0..f.ops.len() as u32).map(Val) {
        let Range { lo, hi, .. } = ranges.anywhere(v);
        let is_read = matches!(f.op(v), Op::Load(_) | Op::Field(..) | Op::At(..) | Op::Part(Part::Length, _));
        // The lowest one can stand for a number that needs more than 64 bits.
        if !is_read || lo != hi || lo == i64::MIN {
            continue;
        }
        match f.ty(v) {
            Type::Int => f.ops[v.0 as usize] = Op::Int(lo),
            Type::Bool => f.ops[v.0 as usize] = Op::Bool(lo != 0),
            _ => {}
        }
    }
}

fn look(before: &Function, given: &[Range]) -> Looked {
    let mut f = before.clone();
    let ranges = ranges_given(&mut f, given, |_| {});
    let growth = Growth::of(before, &f);
    (f, ranges, growth)
}

/// The cells that a function reads.
fn reads(f: &Function, cells: &Cells, regions: &Regions) -> Vec<u32> {
    let mut reads = vec![];
    for v in (0..f.ops.len() as u32).map(Val) {
        reads.extend(cells.cell(v).filter(|_| f.ty(v) != Type::Nothing));
        // The length of a new list depends on the lengths of others.
        if let Op::Runtime(routine, args) = f.op(v)
            && does(routine) == Does::Shares
        {
            let regions_of_lists = f.list(args).iter().filter_map(|&a| cells.region(a));
            reads.extend(regions_of_lists.filter_map(|region| regions.length_of(region)));
        }
    }
    reads
}

/// The numbers where a range that grows can stop for a while.
fn limits(functions: &[(u32, &Function)]) -> Vec<i64> {
    let mut limits = vec![i64::MIN, -1, 0, 1, Range::LENGTH.hi, i64::MAX];
    for (_, f) in functions {
        for op in &f.ops {
            if let Op::Compare(_, a, b) = *op {
                let numbers = [a, b].into_iter().filter_map(|v| if let Op::Int(v) = f.op(v) { Some(v) } else { None });
                limits.extend(numbers.flat_map(|v| [v.saturating_sub(1), v, v.saturating_add(1)]));
            }
        }
    }
    limits.sort_unstable();
    limits.dedup();
    limits
}

/// The functions that an operation can call to ask or to tell the program something.
fn asked<'f>(f: &'f Function, v: Val, hooks: &'f [(Hook, u32)]) -> impl Iterator<Item = u32> + 'f {
    hooks.iter().filter(move |hook| f.can_ask(v, hook.0)).map(|hook| hook.1)
}

/// The module variables that can be read before they are set. They are zero until then.
fn read_early(functions: &[(u32, &Function)], module: u32, hooks: &[(Hook, u32)], count: usize) -> Vec<u32> {
    // What each function reads, together with those that it calls.
    let mut loads = vec![Set::default(); count];
    let mut calls = vec![vec![]; count];
    for &(number, f) in functions {
        for v in (0..f.ops.len() as u32).map(Val) {
            match f.op(v) {
                Op::Load(global) => loads[number as usize].insert(global),
                Op::Call(callee, _) => calls[number as usize].push(callee),
                _ => calls[number as usize].extend(asked(f, v, hooks)),
            }
        }
        calls[number as usize].sort_unstable();
        calls[number as usize].dedup();
    }
    let mut changed = true;
    while std::mem::take(&mut changed) {
        for &(number, _) in functions {
            let mut all = std::mem::take(&mut loads[number as usize]);
            for &callee in &calls[number as usize] {
                changed |= loads[callee as usize].first_missing_in(&all).is_some();
                all.add_all(&loads[callee as usize]);
            }
            loads[number as usize] = all;
        }
    }
    let Some((_, f)) = functions.iter().find(|(number, _)| *number == module) else { return vec![] };
    // The variables that are certainly set at the end of each block. A block comes after those that
    // every way to it goes through.
    let (mut set, mut early) = (vec![Set::default(); f.blocks.len()], Set::default());
    let mut read = |now: &Set, what: &Set| {
        let mut what = what.clone();
        while let Some(global) = what.first_missing_in(now) {
            early.insert(global);
            what.remove(global);
        }
    };
    for block in f.all_blocks() {
        let mut now = if block.0 == 0 { Set::default() } else { set[f.block(block).parent.0 as usize].clone() };
        for v in f.body(block) {
            match f.op(v) {
                Op::Load(global) => {
                    let mut one = Set::default();
                    one.insert(global);
                    read(&now, &one);
                }
                Op::Store(global, _) => now.insert(global),
                Op::Call(callee, _) => read(&now, &loads[callee as usize]),
                _ => asked(f, v, hooks).for_each(|hook| read(&now, &loads[hook as usize])),
            }
        }
        set[block.0 as usize] = now;
    }
    let mut all = vec![];
    while let Some(global) = early.first_missing_in(&Set::default()) {
        early.remove(global);
        all.push(global);
    }
    all
}

impl Facts<'_> {
    /// Notes that a function can be called.
    fn reach(&mut self, function: u32) {
        let place = self.places[function as usize].expect("whatever is called has code") as usize;
        self.open[place] |= !std::mem::replace(&mut self.runs[place], true);
    }

    /// Adds a range that is written to a cell.
    fn add(&mut self, cell: u32, range: Range) {
        if cell == ANYWHERE || range.is_empty() || range.within(self.known[cell as usize]) {
            return;
        }
        let (old, changes) = (self.known[cell as usize], &mut self.changes[cell as usize]);
        let mut new = old.or(range);
        if !old.is_empty() {
            *changes = changes.saturating_add(1);
            let (mut below, mut above) = (i64::MIN, i64::MAX);
            if *changes <= LARGE_STEPS && !self.hurries {
                above = self.limits[self.limits.partition_point(|&limit| limit < new.hi)];
                below = self.limits[self.limits.partition_point(|&limit| limit <= new.lo) - 1];
            }
            if *changes > SMALL_STEPS || self.hurries {
                new.lo = if new.lo < old.lo { below } else { new.lo };
                new.hi = if new.hi > old.hi { above } else { new.hi };
            }
        }
        self.known[cell as usize] = new;
        for &reader in &self.readers[cell as usize] {
            self.open[reader as usize] = self.runs[reader as usize];
        }
    }

    /// Looks at functions until none adds anything.
    fn settle(&mut self, functions: &[(u32, &Function)]) -> Vec<Option<Looked>> {
        let mut looked: Vec<Option<Looked>> = functions.iter().map(|_| None).collect();
        let mut looks = 0;
        loop {
            while self.open.contains(&true) {
                for (place, &(number, before)) in functions.iter().enumerate() {
                    if std::mem::take(&mut self.open[place]) {
                        looked[place] = Some(self.look(place, number, before));
                        looks += 1;
                        self.hurries = looks > MOST_LOOKS * functions.len();
                    }
                }
            }
            let growths = functions.iter().zip(&looked);
            let growths: Vec<_> = growths.filter_map(|(f, looked)| Some((f.0, &looked.as_ref()?.2))).collect();
            let outlook = outlook(&growths, self.hooks, self.places.len(), self.globals);
            for (place, &(number, _)) in functions.iter().enumerate() {
                if looked[place].is_some() && outlook.wide[number as usize] && !self.is_wide[place] {
                    self.is_wide[place] = true;
                    self.open[place] = true;
                }
            }
            if !self.open.contains(&true) {
                return looked;
            }
        }
    }

    fn look(&mut self, place: usize, number: u32, before: &Function) -> Looked {
        let cells = std::mem::take(&mut self.cells[place]);
        let known = |v: Val| cells.cell(v).map_or(Range::ALL, |cell| self.known[cell as usize]);
        let given: Vec<Range> = (0..before.ops.len() as u32).map(|v| known(Val(v))).collect();
        let looked = look(before, &given);
        self.write(number, &looked.0, &looked.1, &cells, false);
        if self.is_wide[place] {
            let mut f = before.clone();
            let ranges = endless_ranges(&mut f, &given, |_| {});
            self.write(number, &f, &ranges, &cells, true);
        }
        self.cells[place] = cells;
        looked
    }

    /// Adds what a function writes. In the wide version, ints can have any size.
    fn write(&mut self, number: u32, f: &Function, ranges: &Ranges, cells: &Cells, is_wide: bool) {
        // A large number is stored as a different number in every place, and never as itself.
        let fit = |range: Range, ty: Type| {
            if is_wide && ty == Type::Int && !range.within(SMALL) { Range::ALL } else { range }
        };
        let value = |at: Val, v: Val| fit(ranges.at(at, v), f.ty(v));
        for block in f.all_blocks() {
            for v in f.body(block) {
                match f.op(v) {
                    Op::Call(callee, args) => {
                        for (index, &arg) in f.list(args).iter().enumerate() {
                            self.add(self.regions.param(callee, index), value(v, arg));
                        }
                        self.reach(callee);
                    }
                    Op::Set(_, _, a) | Op::Put(_, _, a, _) | Op::Store(_, a) | Op::Give(_, a) | Op::SetLength(_, a) => {
                        cells.cell(v).into_iter().for_each(|cell| self.add(cell, value(v, a)));
                    }
                    Op::Runtime(routine, args) if !(f.asks && routine.asks()) => {
                        let args = f.list(args);
                        let numbers: Vec<Range> = args.iter().map(|&a| value(v, a)).collect();
                        self.write_in_runtime(f, v, routine, args, &numbers, cells);
                    }
                    _ => {}
                }
            }
        }
        if let (Some(ty), Some(cell)) = (f.returns, self.regions.result(number, 0)) {
            self.add(cell, fit(ranges.returned, ty));
        }
    }

    /// Adds what a routine writes when it gets these numbers.
    fn write_in_runtime(
        &mut self,
        f: &Function,
        v: Val,
        routine: Routine,
        args: &[Val],
        numbers: &[Range],
        cells: &Cells,
    ) {
        let region = |v| cells.region(v);
        let not_none = Range { lo: 1, ..Range::ANY_OBJECT };
        // The first number of every object has its shape and how many owners it has.
        if f.ty(v).is_ref() || routine == Routine::ListBecome {
            let object = if f.ty(v).is_ref() { v } else { args[0] };
            let is_known = |shape: &&Range| does(routine) == Does::Makes && shape.within(Range::new(0, (1 << 15) - 1));
            let shape = numbers.first().filter(is_known);
            let header = shape.map_or(Range::ALL, |shape| Range::new(shape.lo << 48, ((shape.hi + 1) << 48) - 1));
            self.set_attributes(region(object), |at| (at < FIELDS).then_some(header));
        }
        match does(routine) {
            Does::Makes if matches!(routine, Routine::ListNew | Routine::ListZeros) => {
                self.set_length(region(v), numbers[1].at_least(0));
                if routine == Routine::ListZeros {
                    self.set_items(region(v), |_| Range::one(0));
                }
            }
            Does::Makes => {
                let set = set_first(f, v);
                self.set_attributes(region(v), |at| (at >= FIELDS && !set.contains(&at)).then_some(Range::one(0)));
            }
            Does::Texts => {
                self.set_length(region(v), Range::LENGTH);
                self.set_items(region(v), |_| not_none);
            }
            Does::AddsInt => self.set_items(region(args[0]), |part| if part == 0 { numbers[1] } else { Range::one(0) }),
            Does::Adds => self.set_items(region(args[0]), |part| match routine {
                Routine::MapPlaceText | Routine::MapPlaceObject if part == 0 => numbers[1],
                Routine::MapPlaceText | Routine::MapPlaceObject => Range::one(0),
                _ => Range::ALL,
            }),
            Does::Shares => {
                let length = |all: &Self, index: usize| {
                    let cell = args.get(index).and_then(|&a| all.regions.length_of(region(a)?));
                    cell.map_or(Range::LENGTH, |cell| all.known[cell as usize].and(Range::LENGTH))
                };
                let (first, second) = (length(self, 0), length(self, 1));
                // `del list[a:b]` has no second list.
                let needs_both = matches!(routine, Routine::ListConcat | Routine::ListExtend);
                if first.is_empty() || needs_both && second.is_empty() {
                    return;
                }
                let longer = |lo: i64| Range { lo: lo.min(Range::LENGTH.hi), ..Range::LENGTH };
                match routine {
                    Routine::ListConcat => {
                        let both = Range::new(first.lo + second.lo, first.hi + second.hi);
                        self.set_length(region(v), both);
                    }
                    Routine::ListRepeat => {
                        let times = numbers[1].at_least(0);
                        let both = [(first.lo, times.lo), (first.hi, times.hi)];
                        let [lo, hi] = both.map(|(a, b)| a.saturating_mul(b));
                        self.set_length(region(v), Range::new(lo, hi));
                    }
                    Routine::ListCopy => self.set_length(region(v), first),
                    Routine::ListSlice => self.set_length(region(v), Range { lo: 0, ..first }),
                    Routine::ListOpen => self.set_length(region(args[0]), longer(first.lo + 1)),
                    Routine::ListExtend => self.set_length(region(args[0]), longer(first.lo + second.lo)),
                    Routine::ListClear => self.set_length(region(args[0]), Range::one(0)),
                    _ => args.iter().chain([&v]).for_each(|&a| self.set_length(region(a), Range::LENGTH)),
                }
            }
            Does::Nothing | Does::Copies | Does::Anything => {}
        }
    }

    fn set_attributes(&mut self, region: Option<u32>, range: impl Fn(u32) -> Option<Range>) {
        let all: Vec<(u32, u32)> = region.into_iter().flat_map(|region| self.regions.attributes_of(region)).collect();
        for (at, cell) in all {
            range(at).into_iter().for_each(|range| self.add(cell, range));
        }
    }

    /// Adds a length of the lists in a region.
    fn set_length(&mut self, region: Option<u32>, length: Range) {
        if let Some(cell) = region.and_then(|region| self.regions.length_of(region)) {
            self.add(cell, length.and(Range::LENGTH));
        }
    }

    /// Adds the ranges of each part of the items in a region.
    fn set_items(&mut self, region: Option<u32>, range: impl Fn(u8) -> Range) {
        let items: Vec<(u8, u32)> = region.into_iter().flat_map(|region| self.regions.items_of(region)).collect();
        items.into_iter().for_each(|(part, cell)| self.add(cell, range(part)));
    }
}

/// The attributes of a new object that are set before anything else can happen to it.
fn set_first(f: &Function, object: Val) -> Vec<u32> {
    let mut set = vec![];
    let block = f.home(object);
    for v in f.body(block).filter(|&v| v > object) {
        match f.op(v) {
            Op::Set(to, at, a) if to == object && a != object => set.push(at),
            op => {
                let mut is_used = false;
                f.uses(op, |used| is_used |= used == object);
                if is_used {
                    break;
                }
            }
        }
    }
    set
}

//! Finds out which objects need to be counted, and counts only those.
//!
//! An object that was read from an attribute, an item or a parameter is on loan: the place that it
//! was read from keeps it alive. That is enough unless something removes it from there while it is
//! still in use. The types limit what can happen: only code that releases a `Node`, or something
//! that can contain a `Node`, can free one. So a loop that only looks at objects never counts them.

use crate::live::{Edges, homes, live_with_loops, needed_from_outside};
use crate::own::{Hold, Holds, own, taken_by, uses_of, uses_of_end};
use crate::{Block, End, Function, Op, Routine, Target, Type, Unary, Val};
use std::collections::HashMap;
use typhon_base::{QuickMap, QuickSet, Set};

/// What can happen to the objects of a program.
#[derive(Default)]
pub struct Shapes {
    /// The shapes of the objects that can be freed together with one of each shape.
    pub reach: Vec<Set>,
    /// The shapes whose objects can lead to another one of the same shape.
    pub circles: Set,
    /// The shapes of the objects that a call of each function can free.
    pub releases: Vec<Set>,
    /// The same for a routine that calls methods of the program.
    pub asked: Set,
    /// The same for releasing an exception.
    pub raised: Set,
    /// The shapes that the objects of a mixed type can really have: a function has the shape of its
    /// class, and a union has several types.
    pub kinds: HashMap<u32, Set>,
}

impl Shapes {
    /// Whenever an object of these shapes goes away, code of the program runs, which can let go of
    /// others.
    pub fn ends_with(&mut self, ending: &Set) {
        for (shape, reach) in (0..).zip(&mut self.reach).filter(|(shape, _)| ending.has(*shape)) {
            reach.add_all(&self.asked);
            self.circles.insert(shape);
        }
    }
}

/// Adds the code that counts the owners of objects.
pub fn own_objects(f: Function, shapes: &Shapes) -> Function {
    if !f.types.iter().any(|ty| ty.is_ref()) {
        return f;
    }
    let live = live_with_loops(&f);
    let holds = Loans::new(&f, &live, shapes).holds();
    own(&f, &live, &holds).0
}

struct Loans<'f> {
    f: &'f Function,
    live: &'f [bool],
    shapes: &'f Shapes,
    of: Vec<Hold>,
    /// Whether each object was made in this function.
    new: Vec<bool>,
    /// The block of each value, and the jumps into each block.
    home: Vec<u32>,
    edges: Edges,
    /// The objects that each block needs from earlier blocks.
    needed: Vec<Vec<Val>>,
    /// Whether the function raises an exception itself, which it doesn't own afterwards.
    throws: bool,
}

impl<'f> Loans<'f> {
    fn new(f: &'f Function, live: &'f [bool], shapes: &'f Shapes) -> Loans<'f> {
        let of = (0..f.ops.len()).map(|index| match f.ops[index] {
            _ if !f.types[index].is_ref() || !live[index] => Hold::Free,
            Op::Null | Op::Text(_) | Op::Whole(_) | Op::Unary(Unary::Known, _) => Hold::Free,
            Op::Param if !f.is_hook && f.is_handed_over(f.types[index]) && f.home(Val(index as u32)) == Block(0) => {
                Hold::Owned
            }
            Op::Call(..) | Op::Runtime(..) | Op::Extra(_) | Op::Unary(Unary::Moved, _) => Hold::Owned,
            _ => Hold::Loan,
        });
        let (home, edges) = (homes(f), Edges::new(f));
        let mut uses = vec![];
        for block in f.all_blocks() {
            let mut each = |v: Val| {
                if home[v.0 as usize] != block.0 && f.ty(v).is_ref() {
                    uses.push((v, block.0));
                }
            };
            f.body(block).filter(|v| live[v.0 as usize]).for_each(|v| uses_of(f, f.op(v), &mut each));
            uses_of_end(f, f.block(block).end, live, each);
        }
        let needed = needed_from_outside(
            f.blocks.len(),
            uses,
            |v| home[v.0 as usize],
            |block, open| open.extend(edges.of(Block(block)).map(|(from, _)| from.0)),
        );
        let throws = |v: Val| matches!(f.op(v), Op::Runtime(Routine::Throw | Routine::Again, _));
        let throws = f.all_blocks().flat_map(|b| f.body(b)).any(|v| live[v.0 as usize] && throws(v));
        let mut new: Vec<bool> =
            f.ops.iter().map(|op| matches!(op, Op::Runtime(routine, _) if makes(*routine))).collect();
        for op in &f.ops {
            // The result is a loan of the same object, and only the result keeps the object alive.
            if let Op::Select(_, a, b) = *op {
                [a, b].into_iter().for_each(|v| new[f.owner(v).0 as usize] = false);
            }
        }
        Loans { f, live, shapes, of: of.collect(), new, home, edges, needed, throws }
    }

    /// Releasing one object can make another loan unsafe. That object then has to be owned, and so
    /// it is released somewhere too. This repeats until nothing changes.
    fn holds(mut self) -> Holds {
        loop {
            let mut unsafe_: Vec<Val> = self.passed_on();
            if unsafe_.is_empty() {
                self.f.all_blocks().for_each(|block| self.block(block, &mut unsafe_));
            }
            let mut changed = false;
            for v in unsafe_ {
                let hold = match self.f.op(v) {
                    // The caller owns these, and keeps them until the function returns, except for
                    // those that are owned already.
                    Op::Param if self.f.home(v) == Block(0) => continue,
                    Op::Param => Hold::Owned,
                    _ => Hold::Kept,
                };
                if self.of[v.0 as usize] == Hold::Loan {
                    self.of[v.0 as usize] = hold;
                    changed = true;
                }
            }
            if !changed {
                return Holds { of: self.of, keep: Routine::Keep, drop: Routine::Drop };
            }
        }
    }

    fn is_owned(&self, v: Val) -> bool {
        self.of[v.0 as usize].is_owned()
    }

    /// The parameters of blocks that get an owned object from a jump.
    fn passed_on(&self) -> Vec<Val> {
        let f = self.f;
        let targets = f.blocks.iter().flat_map(|b| b.end.targets());
        let all = targets.flat_map(|t| f.list(t.args).iter().map(|&a| f.owner(a)).zip(f.params(t.block)));
        let is_new = |(a, p): &(Val, Val)| self.is_owned(*a) && self.of[p.0 as usize] == Hold::Loan;
        all.filter(is_new).map(|(_, p)| p).collect()
    }

    fn shape(&self, v: Val) -> u32 {
        match self.f.ty(v) {
            Type::Ref(shape) => shape.0 as u32,
            _ => unreachable!("only objects are looked at"),
        }
    }

    /// Everything that can be freed together with `v`.
    fn reach(&self, v: Val) -> &'f Set {
        &self.shapes.reach[self.shape(v) as usize]
    }

    /// Everything that can be freed when `v` only loses the owner that it has here.
    ///
    /// A loan from a place in memory relies on the owner that this place has. If that owner is
    /// released, the loan becomes unsafe. The first owner of a new object never belonged to a
    /// place, so no loan relies on it. Without that owner, only what was moved into the object can
    /// be freed.
    fn lost_with(&self, v: Val) -> Set {
        let (mut all, shape) = (self.reach(v).clone(), self.shape(v));
        if self.new[v.0 as usize] && !self.shapes.circles.has(shape) {
            all.remove(shape);
        }
        all
    }

    /// The objects that are still used after a jump. Passing one to a parameter that is never read
    /// doesn't count as a use.
    fn stay(&self, to: Target) -> impl Iterator<Item = Val> {
        let args = self.f.list(to.args).iter().zip(self.f.params(to.block));
        let args = args.filter(|(_, p)| self.live[p.0 as usize] && self.f.ty(*p).is_ref());
        let args = args.map(|(&a, _)| self.f.owner(a));
        self.needed[to.block.0 as usize].iter().copied().chain(args)
    }

    /// Goes through a block backwards, and finds the loans that something in it makes unsafe.
    fn block(&self, block: Block, found: &mut Vec<Val>) {
        let f = self.f;
        let end = f.block(block).end;
        let mut after: Vec<Val> = vec![];
        for target in end.targets() {
            after.extend(self.stay(target));
        }
        if let End::Return(Some(v)) = end
            && f.ty(v).is_ref()
        {
            after.push(f.owner(v));
        }
        after.sort_unstable();
        after.dedup();
        for target in end.targets() {
            // What only the other side needs is released on the way.
            let mut stay: Vec<Val> = self.stay(target).collect();
            stay.sort_unstable();
            let mut gone = Set::default();
            after
                .iter()
                .filter(|v| self.is_owned(**v) && stay.binary_search(v).is_err())
                .for_each(|&v| gone.add_all(&self.lost_with(v)));
            self.find_unsafe(&stay, &gone, found);
        }
        let mut after = Needed::new(self, after);

        let body: Vec<Val> = f.body(block).filter(|v| self.live[v.0 as usize]).collect();
        for &v in body.iter().rev() {
            let op = f.op(v);
            let (mut used, mut taken) = (vec![], vec![]);
            uses_of(f, op, |u| {
                if f.ty(u).is_ref() {
                    used.push(u);
                }
            });
            taken_by(f, op, |u| taken.push(u));
            // First comes what the operation itself does while it still uses its objects.
            let mut gone = Set::default();
            match op {
                Op::Call(callee, _) => {
                    // The table is empty if nothing in the program can be released.
                    self.shapes.releases.get(callee as usize).inspect(|all| gone.add_all(all));
                }
                // The text can grow in place, or be freed when it is added to another one.
                Op::Unary(Unary::Moved, _) if f.ty(v) == Type::Text => gone.add_all(self.reach(v)),
                Op::Runtime(
                    Routine::ListClear
                    | Routine::ListReplace
                    | Routine::MapClear
                    | Routine::MapMerge
                    | Routine::SetReduce
                    | Routine::Drop,
                    _,
                ) => gone.add_all(self.reach(used[0])),
                _ => {}
            }
            // An exception is released once it was handled. If this function never had it, nothing
            // here is on loan from it, and the exception counts what it holds by itself.
            if let Op::Runtime(routine @ (Routine::Forget | Routine::Handled), _) = op {
                debug_assert!(!routine.asks());
                if self.throws || routine == Routine::Handled {
                    gone.add_all(&self.shapes.raised);
                }
            }
            if matches!(op, Op::Runtime(routine, _) if routine.asks()) || f.can_end(v) {
                gone.add_all(&self.shapes.asked);
            }
            // Taking over a text doesn't change the text itself, so only other loans can become
            // unsafe.
            if !matches!(op, Op::Runtime(Routine::Drop, _) | Op::Unary(Unary::Moved, _)) {
                self.find_unsafe(&used, &gone, found);
            }
            // Then comes what isn't needed after the operation.
            let dies = |u: &&Val| self.is_owned(**u) && !after.all.contains(u) && !taken.contains(u);
            used.iter().filter(dies).for_each(|&u| gone.add_all(&self.lost_with(u)));
            if self.is_owned(v) && !after.all.contains(&v) {
                gone.add_all(&self.lost_with(v));
            }
            if let Op::Runtime(Routine::TextAdd | Routine::TextPush, _) = op
                && let Some(&grown) = taken.first().filter(|u| self.is_owned(**u) && !after.all.contains(u))
                && !after.picked.is_empty()
            {
                let grown = self.origins(grown);
                let is_it = |v: &&Val| after.all.contains(v) && self.origins(**v).meets(&grown);
                found.extend(after.picked.iter().filter(is_it));
            }
            after.find_unsafe(self, &gone, found);
            after.all.remove(&v);
            used.into_iter().for_each(|u| after.add(self, u));
        }
        let mut gone = Set::default();
        let unused =
            |p: &Val| self.live[p.0 as usize] && f.ty(*p).is_ref() && self.is_owned(*p) && !after.all.contains(p);
        f.params(block).filter(unused).for_each(|p| gone.add_all(self.reach(p)));
        after.find_unsafe(self, &gone, found);
    }

    /// The values that `v` can be itself, because a condition picked one of them or a jump passed it on.
    /// For a loan, they end at the values that own the object. For a value that owns it, all of them had
    /// that owner before.
    fn origins(&self, v: Val) -> Set {
        let f = self.f;
        let is_loan = !self.is_owned(v);
        let mut all = Set::default();
        all.insert(v.0);
        let mut next = vec![v];
        while let Some(v) = next.pop() {
            let mut from = |part: Val| {
                let part = f.owner(part);
                if (is_loan || self.is_owned(part)) && !all.has(part.0) {
                    all.insert(part.0);
                    next.push(part);
                }
            };
            match f.op(v) {
                _ if is_loan && self.is_owned(v) => {}
                Op::Select(_, a, b) if is_loan => [a, b].into_iter().for_each(from),
                Op::Param => {
                    let home = Block(self.home[v.0 as usize]);
                    let place = (v.0 - f.block(home).first) as usize;
                    self.edges.of(home).for_each(|(_, args)| from(f.list(args)[place]));
                }
                _ => {}
            }
        }
        all
    }

    /// Which of these objects are loans that end when objects with these shapes go away.
    fn find_unsafe(&self, among: &[Val], gone: &Set, found: &mut Vec<Val>) {
        if !gone.is_empty() {
            found.extend(among.iter().filter(|v| self.is_unsafe(**v, gone)));
        }
    }

    fn is_unsafe(&self, v: Val, gone: &Set) -> bool {
        self.of[v.0 as usize] == Hold::Loan && self.is_gone(self.shape(v), gone)
    }

    fn is_gone(&self, shape: u32, gone: &Set) -> bool {
        gone.has(shape) || self.shapes.kinds.get(&shape).is_some_and(|kinds| kinds.meets(gone))
    }
}

/// The objects that are still needed after a point in a block.
#[derive(Default)]
struct Needed {
    all: QuickSet<Val>,
    /// The loans among them by their shape, until one is found to be unsafe. Those that aren't in
    /// `all` any more don't count.
    loans: QuickMap<u32, Vec<Val>>,
    /// The loans that can be texts and that a condition picked or a jump passed on.
    picked: Vec<Val>,
}

impl Needed {
    fn new(loans: &Loans, objects: Vec<Val>) -> Needed {
        let mut needed = Needed::default();
        objects.into_iter().for_each(|v| needed.add(loans, v));
        needed
    }

    fn add(&mut self, loans: &Loans, v: Val) {
        if self.all.insert(v) && loans.of[v.0 as usize] == Hold::Loan {
            self.loans.entry(loans.shape(v)).or_default().push(v);
            if loans.f.can_be_code(v) && matches!(loans.f.op(v), Op::Select(..) | Op::Param) {
                self.picked.push(v);
            }
        }
    }

    /// Finds the loans that end when objects with these shapes go away.
    fn find_unsafe(&mut self, loans: &Loans, gone: &Set, found: &mut Vec<Val>) {
        if gone.is_empty() {
            return;
        }
        for (_, each) in self.loans.iter_mut().filter(|(shape, _)| loans.is_gone(**shape, gone)) {
            found.extend(each.drain(..).filter(|v| self.all.contains(v)));
        }
    }
}

/// Whether the owner that a routine returns is new and never belonged to a place in memory. Most of
/// these objects are new too, but a text can be one that existed before.
fn makes(routine: Routine) -> bool {
    use Routine::*;
    matches!(
        routine,
        New | NewEmpty
            | ListNew
            | ListCopy
            | ListConcat
            | ListRepeat
            | ListSlice
            | MapNew
            | MapCopy
            | SetCombine
            | Letter
            | TextRepeat
            | TextSlice
            | TextEnd
            | TextStrip
            | TextJoin
            | TextReplace
            | TextUpper
            | TextLower
            | TextFold
            | TextSwap
            | TextTitle
            | TextCapitalize
    )
}

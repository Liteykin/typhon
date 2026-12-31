//! Finds out which objects need to be counted, and counts only those.
//!
//! An object that was read from an attribute, an item or a parameter is on loan: the place that it
//! was read from keeps it alive. That is enough unless something removes it from there while it is
//! still in use. Two facts can rule that out, and one of them is enough:
//!
//! - The types limit what can happen: only code that releases a `Node`, or something that can
//!   contain a `Node`, can free one. So a loop that only looks at objects never counts them.
//! - An object lasts as long as the place that it came from. For `tree.root.name` that is the
//!   `name` of a node, the `root` of a tree, and whatever has the tree. Code that sets neither of
//!   them can do what it wants with other nodes.

use crate::live::{Edges, homes, live_with_loops, needed_from_outside};
use crate::own::{Hold, Holds, own, taken_by, uses_of, uses_of_end};
use crate::regions::{Does, does};
use crate::{Block, End, Function, List, Op, Part, Routine, Target, Type, Unary, Val, layout::FIELDS};
use std::collections::HashMap;
use typhon_base::{QuickMap, QuickSet, Set};

/// What can happen to the objects of a program.
#[derive(Default)]
pub struct Shapes {
    /// The shapes of the objects that can be freed together with one of each shape.
    pub reach: Vec<Set>,
    /// The shapes whose objects can lead to another one of the same shape.
    pub circles: Set,
    /// What a call of each function can take away.
    pub losses: Vec<Loss>,
    /// The same for a routine that calls methods of the program.
    pub asked: Loss,
    /// The shapes of the objects that can go away with an exception.
    pub raised: Set,
    /// The numbers of the places in the objects of each shape: one for each value of a class or a
    /// tuple, and all that stand for any item of a container. There are none if the runtime changes
    /// such objects by itself, or if what is where depends on the object.
    pub places: Vec<Vec<u32>>,
    /// The shapes that the objects of a mixed type can really have: a function has the shape of its
    /// class, and a union has several types.
    pub kinds: HashMap<u32, Set>,
    /// Whether code of the program can run wherever an object goes away.
    pub acts: bool,
}

/// What some code can take away from everybody else.
#[derive(Default, Clone)]
pub struct Loss {
    /// The shapes of the objects that it can free.
    pub shapes: Set,
    /// The places that can lose an object: numbers from [`Shapes::places`], [`VARIABLES`] or
    /// [`ANY_PLACE`].
    pub places: Set,
}

impl Loss {
    fn add(&mut self, other: &Loss) {
        self.shapes.add_all(&other.shapes);
        self.places.add_all(&other.places);
    }
}

/// Stands for a place that isn't known. No loan is safe from code that can take something from there.
pub const ANY_PLACE: u32 = 0;
/// Stands for all variables of the module.
pub const VARIABLES: u32 = 1;
/// The first number for a place in an object.
pub const FIRST_PLACE: u32 = 2;

impl Shapes {
    /// Whenever an object of these shapes goes away, code of the program runs, which can let go of
    /// others.
    pub fn ends_with(&mut self, ending: &Set) {
        for (shape, reach) in (0..).zip(&mut self.reach).filter(|(shape, _)| ending.has(*shape)) {
            reach.add_all(&self.asked.shapes);
            self.circles.insert(shape);
            self.acts = true;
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

/// What happens to loans at one point of a function.
#[derive(Default)]
struct Gone {
    loss: Loss,
    /// The values that this function doesn't own from here on.
    owners: Vec<Val>,
}

/// What keeps a loan alive.
struct Source {
    /// The loan itself, and all others that it was read from.
    loans: Vec<Val>,
    /// The places of all of them.
    places: Set,
    /// What this function has at the other end. Without any, that is an object of the caller or a
    /// variable of the module.
    owners: Vec<Val>,
}

/// A loan that was read from more loans than this one counts, so that looking at where all of them
/// come from takes no longer than the function is long.
const FAR: usize = 32;

struct Loans<'f> {
    f: &'f Function,
    /// The block of each value, and the jumps into each block.
    home: Vec<u32>,
    edges: Edges,
    live: &'f [bool],
    shapes: &'f Shapes,
    of: Vec<Hold>,
    /// The owners that may have belonged to a place in memory. See [`Loans::lost_with`].
    placed: Vec<bool>,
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
        Loans { f, home, edges, live, shapes, of: of.collect(), placed: placed(f), needed, throws }
    }

    /// Releasing one object can make another loan unsafe. That object then has to be owned, and so
    /// it is released somewhere too. This repeats until nothing changes.
    fn holds(mut self) -> Holds {
        loop {
            let mut unsafe_: Vec<Val> = self.passed_on();
            if unsafe_.is_empty() {
                unsafe_ = self.ended();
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

    /// The loans that can end while they are still in use.
    ///
    /// A place can lose its owner long before that owner lets go of the object. So both are looked
    /// for in the whole time that a loan is in use, and not at the same point.
    fn ended(&self) -> Vec<Val> {
        let is_ended = Search::new(self, None).run();
        // The caller keeps its own ones until the function returns.
        let is_of_caller = |v: Val| self.f.op(v) == Op::Param && self.f.home(v) == Block(0);
        let all = (0..self.f.ops.len() as u32).map(Val);
        let mut freed: Vec<Val> = all.filter(|&v| is_ended[v.0 as usize] && !is_of_caller(v)).collect();
        if freed.is_empty() || self.shapes.acts {
            return freed;
        }
        let (mut sources, mut open) = (QuickMap::default(), freed.clone());
        while let Some(v) = open.pop() {
            sources.entry(v).or_insert_with(|| {
                let source = self.source(v);
                open.extend(source.iter().flat_map(|source| &source.loans));
                source
            });
        }
        let is_lost = Search::new(self, Some(&sources)).run();
        freed.retain(|v| match &sources[v] {
            // What was reached through a place is lost with it, even if that was before it was read.
            Some(source) => source.loans.iter().any(|v| is_lost[v.0 as usize]),
            None => true,
        });
        freed
    }

    /// Goes back to where a loan comes from, if that is known.
    fn source(&self, v: Val) -> Option<Source> {
        let f = self.f;
        let (mut loans, mut places, mut owners) = (vec![v], Set::default(), vec![]);
        places.insert(ANY_PLACE);
        let mut next = 0;
        while let Some(&v) = loans.get(next) {
            next += 1;
            if next > FAR {
                return None;
            }
            let mut from = vec![];
            match f.op(v) {
                Op::Get(object, _) => from.push(object),
                Op::At(items, ..) => from.push(self.container(items)?),
                Op::Load(_) => {}
                Op::Select(_, a, b) => from.extend([a, b]),
                Op::Param if self.home[v.0 as usize] == 0 => continue,
                Op::Param => from.extend(self.passed_to(v)),
                _ => return None,
            }
            if let Op::Get(..) | Op::At(..) | Op::Load(_) = f.op(v) {
                let own = self.places(v);
                if own == [ANY_PLACE] {
                    return None;
                }
                own.iter().for_each(|&place| places.insert(place));
            }
            for v in from.into_iter().map(|v| f.owner(v)) {
                match self.of[v.0 as usize] {
                    Hold::Free => {}
                    Hold::Loan if !loans.contains(&v) => loans.push(v),
                    Hold::Loan => {}
                    Hold::Owned | Hold::Kept => owners.push(v),
                }
            }
        }
        Some(Source { loans, places, owners })
    }

    fn container(&self, items: Val) -> Option<Val> {
        if let Op::Part(Part::Items, list) = self.f.op(items) { Some(list) } else { None }
    }

    /// The numbers that stand for the place that an object was read from.
    fn places(&self, v: Val) -> &'f [u32] {
        let all = |object: Val| self.shapes.places.get(self.shape(object) as usize);
        let found = match self.f.op(v) {
            Op::Get(object, offset) => all(object).and_then(|all| {
                let index = (offset - FIELDS) as usize / 8;
                all.get(index..=index)
            }),
            Op::At(items, ..) => self.container(items).and_then(all).map(Vec::as_slice),
            Op::Load(_) => Some(&[VARIABLES][..]),
            _ => None,
        };
        found.filter(|places| !places.is_empty()).unwrap_or(&[ANY_PLACE])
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
    /// place, and neither did one that was added here, so no loan relies on it. Without that owner,
    /// only what was moved into the object can be freed.
    fn lost_with(&self, v: Val) -> Set {
        let (mut all, shape) = (self.reach(v).clone(), self.shape(v));
        if !self.placed[v.0 as usize] && !self.shapes.circles.has(shape) {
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

    /// Adds that this function doesn't own a value any more, and what can be freed because of that.
    fn let_go(&self, v: Val, gone: &mut Gone) {
        gone.loss.shapes.add_all(&self.lost_with(v));
        gone.owners.push(v);
    }

    /// What an operation takes away by itself. `used` are the objects that it gets.
    fn taken_away(&self, v: Val, used: &[Val]) -> Loss {
        let (f, mut loss) = (self.f, Loss::default());
        match f.op(v) {
            // The table is empty if nothing in the program can be released.
            Op::Call(callee, _) => _ = self.shapes.losses.get(callee as usize).inspect(|all| loss.add(all)),
            Op::Unary(Unary::Moved, from) => {
                self.places(f.owner(from)).iter().for_each(|&place| loss.places.insert(place));
                // The text can grow in place, or be freed when it is added to another one.
                if f.ty(v) == Type::Text {
                    loss.shapes.add_all(self.reach(v));
                }
            }
            Op::Runtime(routine, _) => {
                if frees(routine) {
                    loss.shapes.add_all(self.reach(used[0]));
                }
                match empties(routine) {
                    Some(true) => {
                        let all = self.shapes.places.get(self.shape(used[0]) as usize);
                        let all = all.filter(|all| !all.is_empty()).map_or(&[ANY_PLACE][..], Vec::as_slice);
                        all.iter().for_each(|&place| loss.places.insert(place));
                    }
                    Some(false) => {}
                    None if used.iter().all(|&v| f.ty(v) == Type::Text) => {}
                    None => loss.places.insert(ANY_PLACE),
                }
                // An exception is released once it was handled. If this function never had it,
                // nothing here is on loan from it, and the exception counts what it holds by
                // itself. Its places have no numbers, so no known one loses anything.
                if routine == Routine::Handled || routine == Routine::Forget && self.throws {
                    debug_assert!(!routine.asks());
                    loss.shapes.add_all(&self.shapes.raised);
                }
                if routine.asks() || f.can_end(v) {
                    loss.add(&self.shapes.asked);
                }
            }
            _ => {}
        }
        loss
    }

    /// What the jumps into a block give to one of its parameters.
    fn passed_to(&self, param: Val) -> impl Iterator<Item = Val> {
        let home = Block(self.home[param.0 as usize]);
        let index = (param.0 - self.f.block(home).first) as usize;
        self.edges.of(home).map(move |(_, args)| self.f.list(args)[index])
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
            let from = |part: Val| {
                let part = f.owner(part);
                if (is_loan || self.is_owned(part)) && !all.has(part.0) {
                    all.insert(part.0);
                    next.push(part);
                }
            };
            match f.op(v) {
                _ if is_loan && self.is_owned(v) => {}
                Op::Select(_, a, b) if is_loan => [a, b].into_iter().for_each(from),
                Op::Param => self.passed_to(v).for_each(from),
                _ => {}
            }
        }
        all
    }

    /// Whether an object of a shape can be one of those that go away.
    fn is_freed(&self, shape: u32, gone: &Set) -> bool {
        gone.has(shape) || self.shapes.kinds.get(&shape).is_some_and(|kinds| kinds.meets(gone))
    }
}

/// Goes through a function and finds the loans that end while they are in use.
///
/// Something with a number ends a loan, or an object of the function. Without `sources`, that is the
/// shape of the loan. With them, it is one of the places or the owners that it comes from.
struct Search<'a> {
    loans: &'a Loans<'a>,
    sources: Option<&'a QuickMap<Val, Option<Source>>>,
    is_ended: Vec<bool>,
}

/// The objects that are still needed after a point in a block.
#[derive(Default)]
struct Needed {
    all: QuickSet<Val>,
    /// The loans among them by what ends them, until something does. Those that aren't in `all` any
    /// more don't count.
    by_number: QuickMap<u32, Vec<Val>>,
    by_object: QuickMap<Val, Vec<Val>>,
    /// The loans that can be texts and that a condition picked or a jump passed on.
    picked: Vec<Val>,
}

impl<'a> Search<'a> {
    fn new(loans: &'a Loans<'a>, sources: Option<&'a QuickMap<Val, Option<Source>>>) -> Search<'a> {
        Search { loans, sources, is_ended: vec![false; loans.f.ops.len()] }
    }

    fn run(mut self) -> Vec<bool> {
        self.loans.f.all_blocks().for_each(|block| self.block(block));
        self.is_ended
    }

    /// Everything that ends a loan.
    fn ends(&self, v: Val, mut number: impl FnMut(u32), object: impl FnMut(Val)) {
        match self.sources {
            _ if self.loans.of[v.0 as usize] != Hold::Loan => {}
            None => number(self.loans.shape(v)),
            Some(sources) => {
                if let Some(Some(source)) = sources.get(&v) {
                    source.places.iter().for_each(number);
                    source.owners.iter().copied().for_each(object);
                }
            }
        }
    }

    fn is_gone(&self, number: u32, gone: &Gone) -> bool {
        match self.sources {
            None => self.loans.is_freed(number, &gone.loss.shapes),
            Some(_) => gone.loss.places.has(number),
        }
    }

    /// Whether anything goes away that this search is about.
    fn matters(&self, gone: &Gone) -> bool {
        match self.sources {
            None => !gone.loss.shapes.is_empty(),
            Some(_) => !gone.loss.places.is_empty() || !gone.owners.is_empty(),
        }
    }

    /// Looks at a few objects that are in use while something goes away.
    fn look(&mut self, used: &[Val], gone: &Gone) {
        if self.matters(gone) {
            for &v in used {
                let (mut by_number, mut by_object) = (false, false);
                self.ends(v, |n| by_number |= self.is_gone(n, gone), |o| by_object |= gone.owners.contains(&o));
                self.is_ended[v.0 as usize] |= by_number || by_object;
            }
        }
    }

    /// The same for all that are needed later.
    fn look_after(&mut self, after: &mut Needed, gone: &Gone) {
        if !self.matters(gone) {
            return;
        }
        let mut ended = vec![];
        for (_, loans) in after.by_number.iter_mut().filter(|(number, _)| self.is_gone(**number, gone)) {
            ended.append(loans);
        }
        gone.owners.iter().filter_map(|v| after.by_object.remove(v)).for_each(|loans| ended.extend(loans));
        ended.iter().filter(|v| after.all.contains(v)).for_each(|v| self.is_ended[v.0 as usize] = true);
    }

    fn need(&self, after: &mut Needed, v: Val) {
        if after.all.insert(v) {
            let f = self.loans.f;
            if self.loans.of[v.0 as usize] == Hold::Loan
                && self.sources.is_none()
                && f.can_be_code(v)
                && matches!(f.op(v), Op::Select(..) | Op::Param)
            {
                after.picked.push(v);
            }
            let Needed { by_number, by_object, .. } = after;
            let number = |n| by_number.entry(n).or_default().push(v);
            self.ends(v, number, |object| by_object.entry(object).or_default().push(v));
        }
    }

    /// Goes through a block backwards.
    fn block(&mut self, block: Block) {
        let (all, f) = (self.loans, self.loans.f);
        let end = f.block(block).end;
        let mut last: Vec<Val> = end.targets().flat_map(|target| all.stay(target)).collect();
        if let End::Return(Some(v)) = end
            && f.ty(v).is_ref()
        {
            last.push(f.owner(v));
        }
        last.sort_unstable();
        last.dedup();
        for target in end.targets() {
            // What only the other side needs is released on the way. What is passed on belongs to a
            // parameter from there on.
            let needed = &all.needed[target.block.0 as usize];
            let mut stay: Vec<Val> = all.stay(target).collect();
            stay.sort_unstable();
            let mut gone = Gone::default();
            for &v in last.iter().filter(|v| all.is_owned(**v) && needed.binary_search(v).is_err()) {
                match stay.binary_search(&v) {
                    Ok(_) => gone.owners.push(v),
                    Err(_) => all.let_go(v, &mut gone),
                }
            }
            self.look(&stay, &gone);
        }
        let mut after = Needed::default();
        last.into_iter().for_each(|v| self.need(&mut after, v));

        let body: Vec<Val> = f.body(block).filter(|v| all.live[v.0 as usize]).collect();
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
            let mut gone = Gone { loss: all.taken_away(v, &used), ..Gone::default() };
            // Taking over a text doesn't change the text itself, so only other loans can become
            // unsafe.
            if !matches!(op, Op::Runtime(Routine::Drop, _) | Op::Unary(Unary::Moved, _)) {
                self.look(&used, &gone);
            }
            // Then comes what isn't needed after the operation.
            for &u in used.iter().filter(|u| all.is_owned(**u) && !after.all.contains(u)) {
                match taken.contains(&u) {
                    true => gone.owners.push(u),
                    false => all.let_go(u, &mut gone),
                }
            }
            if all.is_owned(v) && !after.all.contains(&v) {
                all.let_go(v, &mut gone);
            }
            if let Op::Runtime(Routine::TextAdd | Routine::TextPush, _) = op
                && let Some(&grown) = taken.first().filter(|u| all.is_owned(**u) && !after.all.contains(u))
                && !after.picked.is_empty()
            {
                let grown = all.origins(grown);
                let is_it = |v: &&Val| after.all.contains(v) && all.origins(**v).meets(&grown);
                after.picked.iter().filter(is_it).for_each(|v| self.is_ended[v.0 as usize] = true);
            }
            self.look_after(&mut after, &gone);
            after.all.remove(&v);
            used.into_iter().for_each(|u| self.need(&mut after, u));
        }
        let mut gone = Gone::default();
        let is_unused = |p: &Val| all.live[p.0 as usize] && f.ty(*p).is_ref() && !after.all.contains(p);
        f.params(block).filter(|p| all.is_owned(*p) && is_unused(p)).for_each(|p| all.let_go(p, &mut gone));
        self.look_after(&mut after, &gone);
    }
}

/// Finds the values whose owner may have belonged to a place in memory before. A call doesn't take
/// one from there without saying so: it counts as something that the call releases.
fn placed(f: &Function) -> Vec<bool> {
    let mut placed = vec![false; f.ops.len()];
    let first = |args: List| f.owner(f.list(args)[0]).0 as usize;
    f.params(Block(0)).for_each(|param| placed[param.0 as usize] = true);
    let mut grown = vec![];
    for v in f.all_blocks().flat_map(|block| f.body(block)).filter(|&v| f.ty(v).is_ref()) {
        placed[v.0 as usize] = match f.op(v) {
            Op::Unary(Unary::Moved, _) => true,
            Op::Runtime(Routine::TextAdd | Routine::TextPush, args) => {
                grown.push((v, first(args)));
                placed[first(args)]
            }
            Op::Runtime(routine, _) => takes(routine),
            _ => false,
        };
        if let Op::Select(_, a, b) = f.op(v) {
            // The result is a loan of the same object, and only the result keeps it alive.
            [a, b].into_iter().for_each(|part| placed[f.owner(part).0 as usize] = true);
        }
    }
    let targets: Vec<Target> = f.blocks.iter().flat_map(|b| b.end.targets()).collect();
    loop {
        let mut changed = false;
        for target in &targets {
            for (&arg, param) in f.list(target.args).iter().zip(f.params(target.block)) {
                let is_placed = f.ty(param).is_ref() && placed[f.owner(arg).0 as usize];
                changed |= is_placed && !placed[param.0 as usize];
                placed[param.0 as usize] |= is_placed;
            }
        }
        if !changed {
            return placed;
        }
        // A text that grows keeps its owner.
        grown.iter().for_each(|&(v, from)| placed[v.0 as usize] |= placed[from]);
    }
}

/// Whether a routine releases what is in its first argument.
fn frees(routine: Routine) -> bool {
    use Routine::*;
    matches!(routine, Drop | ListClear | ListReplace | MapClear | MapMerge | SetReduce)
}

/// Whether a routine takes something out of its first argument, and out of nothing else. Nobody
/// knows that about those that can do anything.
fn empties(routine: Routine) -> Option<bool> {
    use Routine::*;
    match routine {
        ListClear | ListReplace | ListHide | ListShow | ListBecome | MapClear | MapMerge | SetReduce | MapTakeInt
        | MapTakeRaw | MapTakeText | MapTakeParts | MapTakeObject | MapTakeOther | MapTakeWord | MapTakeWords
        | MapTakeAny => Some(true),
        _ if routine.pure() || does(routine) != Does::Anything => Some(false),
        _ => None,
    }
}

/// Whether a routine can return an owner that belonged to a place in memory.
fn takes(routine: Routine) -> bool {
    use Routine::*;
    let is_new = routine.pure() || routine.fails() || matches!(routine, New | NewEmpty);
    !is_new || routine == HandledError
}

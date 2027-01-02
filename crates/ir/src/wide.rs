//! Ints of any size, at no cost for the small ones.
//!
//! Every function has a fast version, where an int is 64 bits in a register. If a result needs
//! more, the function goes on in its wide version, from the same point: there, an int is a
//! [`Type::Word`], which has room for any size. Most programs never need one, so `typhon run` only
//! compiles a wide version when a number asks for it.
//!
//! Between functions, and in module variables, an int always has 64 bits. The lowest number has a
//! second meaning there: the real value is in the context.
//!
//! An int in an object has 64 bits too. Which numbers stand for larger ones there, and how a wide
//! version reads and writes them, is in `large.rs` of the runtime. The fast versions don't know
//! about them, so while there are any, functions that work with ints in objects only run in their
//! wide versions. [`Outlook::looks`] and [`Outlook::fills`] tell which functions that concerns.
//! versions while there are any. That is what [`Outlook::looks`] and [`Outlook::fills`] are for.

use crate::live::{Edges, Exits, asked, grows, homes, live, live_when_wide, needed_from_outside};
use crate::live::{uses_at_end, uses_when_wide};
use crate::own::{Holds, own};
use crate::ranges::endless_ranges;
use crate::rebuild::Rebuild;
use crate::{Binary, Block, End, Failure, Function, Hook, List, Op, Order, Part, Range, Ranges, Routine, Slot, Target};
use crate::{Type, Unary, Val, layout};

/// Added to the number of a function, this gives the number of its wide version.
pub const WIDE: u32 = 1 << 31;

/// The point where a wide version starts if it is called like any other function.
pub const START: i64 = 0;

/// Where a wide version finds the result of the operation after which it starts, unless the result
/// is an int.
pub const RESULT: u32 = layout::MOST_TAKEN as u32;

/// The numbers that are their own word.
pub(crate) const SMALL: Range = Range::new(-(1 << 62), (1 << 62) - 1);

/// What decides whether a function can come across a large number.
#[derive(Default)]
pub struct Growth {
    /// One of its own operations can have a large result.
    grows: bool,
    /// The functions it calls, whether they get ints that aren't constants, whether the fast
    /// version calls them too, and whether they return an int.
    calls: Vec<(u32, bool, bool, bool)>,
    /// The module variables with ints that it reads and writes.
    loads: Vec<u32>,
    stores: Vec<u32>,
    /// It works with ints in objects.
    looks: bool,
    /// Its wide version can store a large int in an object, or return one as a further part of its
    /// result.
    fills: bool,
    /// It calls a routine that can call methods of the program.
    asks: bool,
    /// It can be the end of an object that does something then.
    ends: bool,
    /// It calls a routine that can put large numbers into objects.
    makes: bool,
}

impl Growth {
    /// Looks at a function: `before` has all of its checks, and `f` only those that can fail in the
    /// fast version.
    pub fn of(before: &Function, f: &Function) -> Growth {
        let mut growth = Growth::default();
        let live = live(f);
        // The ends of the range also stand for anything beyond, so they aren't like other
        // constants.
        let varies = |&v: &Val| match before.op(v) {
            Op::Int(value) => value == i64::MIN || value == i64::MAX,
            _ => before.ty(v) == Type::Int,
        };
        for v in (0..f.ops.len() as u32).map(Val) {
            // What the fast version never does can still happen in the wide one.
            match before.op(v) {
                Op::Call(callee, args) => {
                    growth.calls.push((
                        callee,
                        before.list(args).iter().any(varies),
                        f.op(v) == before.op(v),
                        before.ty(v) == Type::Int,
                    ));
                }
                Op::Store(global, a) if varies(&a) => growth.stores.push(global),
                Op::Load(global) if live[v.0 as usize] && f.ty(v) == Type::Int => growth.loads.push(global),
                _ => growth.grows |= live[v.0 as usize] && grows(f, v),
            }
            growth.looks |= live[v.0 as usize] && looks(f, v);
            growth.fills |= fills(before, v);
            growth.asks |= live[v.0 as usize] && f.can_ask(v, Hook::Equal);
            growth.ends |= live[v.0 as usize] && f.can_ask(v, Hook::Del);
            growth.makes |= live[v.0 as usize] && makes(f, v);
        }
        growth.calls.sort_unstable();
        growth.calls.dedup();
        growth
    }
}

/// Whether an operation reads or writes an int in an object, or looks for one there.
fn looks(f: &Function, v: Val) -> bool {
    use Routine::*;
    match f.op(v) {
        Op::Get(..) | Op::At(..) => is_from_object(f, v),
        Op::Set(_, _, a) => f.ty(a) == Type::Int,
        Op::Put(_, _, a, slot) => f.ty(a) == Type::Int && slot != Slot::BYTE,
        Op::Runtime(MapFindInt | MapFindParts | MapPlaceInt | MapPlaceParts | MapTakeInt | MapTakeParts, _) => true,
        Op::Runtime(ListHasInt, _) => true,
        _ => false,
    }
}

/// Whether an operation reads an int from an object, which can be a large one in the wide version.
fn is_from_object(f: &Function, v: Val) -> bool {
    f.ty(v) == Type::Int
        && match f.op(v) {
            Op::Get(..) => true,
            Op::At(items, _, slot) => slot != Slot::BYTE && !matches!(f.op(items), Op::Table(_)),
            _ => false,
        }
}

/// Whether an operation can put a large int into an object in the wide version, or return one as a
/// further part of the result.
fn fills(before: &Function, v: Val) -> bool {
    let can_be_large = |a: Val| before.ty(a) == Type::Int && can_be_large(before, a);
    match before.op(v) {
        Op::Set(_, _, a) | Op::Give(_, a) => can_be_large(a),
        Op::Put(_, _, a, slot) => slot != Slot::BYTE && can_be_large(a),
        Op::Runtime(Routine::MapPlaceInt | Routine::MapPlaceParts, args) => {
            before.list(args)[1..].iter().any(|&a| can_be_large(a))
        }
        _ => false,
    }
}

/// Whether an int could need more than 64 bits, judged by its operation alone.
fn can_be_large(f: &Function, v: Val) -> bool {
    use Binary::*;
    let known = |v: Val| if let Op::Int(value) = f.op(v) { Some(value) } else { None };
    let is_small = |v: Val| match f.op(v) {
        Op::Int(value) => SMALL.has(value),
        Op::Part(..) | Op::At(_, _, Slot::BYTE) => true,
        Op::Unary(op, _) => matches!(op, Unary::BoolToInt | Unary::BitLength | Unary::BitCount),
        Op::Binary(Rem | Mod, _, by) => known(by).is_some(),
        Op::Binary(And, a, b) => [a, b].iter().any(|&v| known(v).is_some_and(|value| value >= 0)),
        Op::Runtime(routine, _) => routine.finds_place() || routine.makes_place(),
        _ => false,
    };
    match f.op(v) {
        Op::Select(_, a, b) => !is_small(a) || !is_small(b),
        _ => !is_small(v),
    }
}

pub(crate) fn asks(f: &Function, v: Val) -> bool {
    f.asks && matches!(f.op(v), Op::Runtime(routine, _) if routine.asks())
}

/// Whether an operation can put large numbers into objects even in the fast version.
pub(crate) fn makes(f: &Function, v: Val) -> bool {
    matches!(f.op(v), Op::Runtime(routine, _) if routine.makes_large())
}

/// What large numbers can do to a program.
pub struct Outlook {
    /// Whether the fast version of each function can go on in its wide version.
    pub leaves: Vec<bool>,
    /// Whether the wide version of each function can run at all.
    pub wide: Vec<bool>,
    pub globals: Vec<bool>,
    /// Whether each function works with ints in objects, and some of those can be large. Then its
    /// fast version must not run while there are any.
    pub looks: Vec<bool>,
    /// Whether a call of each function can put the first large numbers into objects.
    pub fills: Vec<bool>,
    /// Whether that can happen when a routine calls a method of the program.
    pub asks: bool,
    /// The same for what an object does before it goes away.
    pub ends: bool,
    /// Whether that can happen at all.
    pub any: bool,
}

/// Follows large numbers through the program. `count` is the number of all functions, and `hooks`
/// are those that routines call.
pub fn outlook(functions: &[(u32, &Growth)], hooks: &[(Hook, u32)], count: usize, globals: usize) -> Outlook {
    let none = || vec![false; count];
    let globals = vec![false; globals];
    let (leaves, wide, looks, fills) = (none(), none(), none(), none());
    let mut all = Outlook { leaves, wide, globals, looks, fills, asks: false, ends: false, any: false };
    let mut changed = true;
    while std::mem::take(&mut changed) {
        let mut set = |all: &mut Vec<bool>, index: u32| {
            changed |= !std::mem::replace(&mut all[index as usize], true);
        };
        // Callees mostly come first in a file, and what they can do matters most, so few rounds are
        // needed.
        let (asks, ends) = (all.asks, all.ends);
        let runs_filling = |growth: &Growth| growth.asks && asks || growth.ends && ends;
        for &(function, growth) in functions {
            if growth.grows
                || growth.makes
                || growth.calls.iter().any(|c| c.2 && (c.3 && all.leaves[c.0 as usize] || all.fills[c.0 as usize]))
                || growth.loads.iter().chain(&growth.stores).any(|&g| all.globals[g as usize])
                || runs_filling(growth)
            {
                set(&mut all.leaves, function);
                set(&mut all.wide, function);
            }
            if all.any && (growth.looks || growth.calls.iter().any(|c| c.2 && all.looks[c.0 as usize])) {
                set(&mut all.looks, function);
                set(&mut all.wide, function);
            }
            if all.wide[function as usize] {
                growth.calls.iter().filter(|c| c.1).for_each(|c| set(&mut all.wide, c.0));
                growth.stores.iter().for_each(|&g| set(&mut all.globals, g));
                if growth.fills
                    || growth.makes
                    || growth.calls.iter().any(|c| all.fills[c.0 as usize])
                    || runs_filling(growth)
                {
                    set(&mut all.fills, function);
                    all.any = true;
                }
            }
        }
        for (hook, _) in hooks.iter().filter(|hook| all.fills[hook.1 as usize]) {
            // What the library does at the end of its own objects never makes a large number.
            match hook {
                Hook::End => {}
                _ if hook.is_end() => all.ends = true,
                _ => all.asks = true,
            }
        }
    }
    all
}

/// Whether a value has to be passed on to a wide version. Constants are made again, and some
/// operations have no result.
pub(crate) fn matters(f: &Function, v: Val) -> bool {
    !f.op(v).is_constant() && f.ty(v) != Type::Nothing
}

/// The list that these items belong to, or `None` for a table in the code.
pub(crate) fn list_of(f: &Function, items: Val) -> Option<Val> {
    match f.op(items) {
        Op::Part(Part::Items, list) => Some(list),
        Op::Table(_) => None,
        op => unreachable!("nothing else has items: {op:?}"),
    }
}

/// A part of a block. The wide version can start at each of them.
struct Piece {
    block: Block,
    /// Its operations, without the parameters of the block.
    first: u32,
    end: u32,
}

/// Makes the wide version of a function. `before` is the function with all of its checks, and
/// `exits` says where its fast version can leave. Also returns the operation of `before` that each
/// new one belongs to.
pub fn widen(before: &Function, exits: &Exits, outlook: &Outlook) -> (Function, Vec<Val>) {
    let mut f = before.clone();
    let ranges = endless_ranges(&mut f, &[], |_| {});
    let live = live_when_wide(&f);

    // Cuts the blocks at the points where the wide version can start.
    let mut cuts = exits.all.iter().map(|exit| exit.at.0 + exit.after as u32).peekable();
    let (mut pieces, mut first_piece) = (vec![], vec![]);
    for block in f.all_blocks() {
        let data = f.block(block);
        let end = f.blocks.get(block.0 as usize + 1).map_or(f.ops.len() as u32, |next| next.first);
        first_piece.push(pieces.len() as u32);
        let mut first = data.first + data.params;
        // A cut after the last operation is at the end of this block, not in the next one.
        let ends_here = |cut: u32| cut < end || cut == end && exits.find(Val(end - 1)).is_some_and(|e| e.after);
        while let Some(cut) = cuts.next_if(|&cut| ends_here(cut)) {
            pieces.push(Piece { block, first, end: cut });
            first = cut;
        }
        pieces.push(Piece { block, first, end });
    }
    first_piece.push(pieces.len() as u32);

    // Every piece gets all the values it needs as parameters.
    let (home, edges) = (homes(&f), Edges::new(&f));
    let piece_of = |v: Val| {
        let block = home[v.0 as usize] as usize;
        let of_block = &pieces[first_piece[block] as usize..first_piece[block + 1] as usize];
        first_piece[block] + of_block.partition_point(|piece| piece.end <= v.0).min(of_block.len() - 1) as u32
    };
    // An operation and the test for its failure can be in two pieces. Then the first one tests, and
    // passes the answer on.
    let tests_early = |v: Val| match f.op(v) {
        Op::Failed(of) if live[v.0 as usize] => Some(of).filter(|&of| piece_of(of) != piece_of(v)),
        _ => None,
    };
    let made_in = |v: Val| piece_of(tests_early(v).unwrap_or(v));
    let mut uses = vec![];
    for (index, piece) in pieces.iter().enumerate() {
        let mut each = |v: Val| {
            if matters(&f, v) && made_in(v) != index as u32 {
                uses.push((v, index as u32));
            }
        };
        for v in (piece.first..piece.end).filter(|v| live[*v as usize]).map(Val) {
            match tests_early(v) {
                Some(_) => each(v),
                None => uses_when_wide(&f, v, outlook, &mut each),
            }
        }
        if index as u32 + 1 == first_piece[piece.block.0 as usize + 1] {
            uses_at_end(&f, f.block(piece.block).end, &live, each);
        }
    }
    let needed = needed_from_outside(pieces.len(), uses, made_in, |piece, open| {
        let block = pieces[piece as usize].block;
        if piece > first_piece[block.0 as usize] {
            return open.push(piece - 1);
        }
        open.extend(edges.of(block).map(|(from, _)| first_piece[from.0 as usize + 1] - 1));
    });

    let tested = f.tested(&live);
    let all = (0..f.ops.len() as u32).map(Val);
    let mut early: Vec<_> = all.filter_map(|test| Some((tests_early(test)?, test))).collect();
    early.sort_unstable();
    let mut widen = Widen {
        to: Rebuild::new(&f),
        ranges: &ranges,
        live: &live,
        outlook,
        first_piece: &first_piece,
        needed: &needed,
        values: vec![None; f.ops.len()],
        known: vec![],
        catches: tested.contains(&true),
        tested,
        early,
        has_failed: None,
        start: 0,
    };
    widen.enter(exits);
    let mut numbers = vec![Block(0); pieces.len()];
    for (index, piece) in pieces.iter().enumerate() {
        numbers[index] = widen.piece(index, piece);
    }
    let (mut new, mut from) = (widen.to.new, widen.to.from);
    for data in &mut new.blocks {
        let number = |to: Target| Target {
            block: to.block.0.checked_sub(PIECE).map_or(to.block, |p| numbers[p as usize]),
            ..to
        };
        data.end = match data.end {
            End::Jump(to) => End::Jump(number(to)),
            End::Branch(test, yes, no) => End::Branch(test, number(yes), number(no)),
            end => end,
        };
    }
    let live = crate::live(&new);
    let (new, inner) = own(&new, &live, &Holds::of_words(&new));
    from = inner.iter().map(|v| from.get(v.0 as usize).copied().unwrap_or(Val(0))).collect();
    (new, from)
}

/// The value of a number in the source, if it fits [`Routine::WordPair`].
fn short(text: &str) -> Option<i128> {
    let (digits, base) = match text.get(..2) {
        Some("0x" | "0X") => (&text[2..], 16),
        Some("0o" | "0O") => (&text[2..], 8),
        Some("0b" | "0B") => (&text[2..], 2),
        _ => (text, 10),
    };
    i128::from_str_radix(digits, base).ok()
}

/// Marks a block number that is still the number of a piece.
const PIECE: u32 = 1 << 31;

struct Widen<'f> {
    to: Rebuild<'f>,
    ranges: &'f Ranges,
    live: &'f [bool],
    outlook: &'f Outlook,
    first_piece: &'f [u32],
    needed: &'f [Vec<Val>],
    /// The new number of each value in the current piece.
    values: Vec<Option<Val>>,
    /// The values that are set in `values`.
    known: Vec<Val>,
    /// See [`Function::tested`].
    tested: Vec<bool>,
    /// Whether any operation is tested.
    catches: bool,
    /// The operations whose test is in a later piece, and that test.
    early: Vec<(Val, Val)>,
    /// The answer for the last tested operation, if it is known already.
    has_failed: Option<Val>,
    /// The first operation that was made for the current piece.
    start: u32,
}

impl<'f> Widen<'f> {
    /// The type of a value in this version.
    fn ty(&self, v: Val) -> Type {
        match self.to.old.ty(v) {
            Type::Int if !self.ranges.anywhere(v).is_bounded() => Type::Word,
            ty => ty,
        }
    }

    fn is_int(&self, v: Val) -> bool {
        self.to.old.ty(v) == Type::Int
    }

    fn know(&mut self, v: Val, new: Val) {
        self.values[v.0 as usize] = Some(new);
        self.known.push(v);
    }

    fn forget(&mut self) {
        self.known.drain(..).for_each(|v| self.values[v.0 as usize] = None);
    }

    fn get(&mut self, v: Val) -> Val {
        if let Some(new) = self.values[v.0 as usize] {
            return new;
        }
        let (op, ty) = (self.to.old.op(v), self.to.old.ty(v));
        assert!(op.is_constant(), "%{} is needed here, but nobody passed it on\n\n{}", v.0, self.to.old);
        let new = self.to.emit(op, ty);
        self.know(v, new);
        new
    }

    fn int(&mut self, value: i64) -> Val {
        self.to.emit(Op::Int(value), Type::Int)
    }

    fn call(&mut self, routine: Routine, args: &[Val]) -> Val {
        let args = self.to.list(args.iter().copied());
        self.to.emit(Op::Runtime(routine, args), routine.returns())
    }

    fn failed(&mut self, new: Val) -> Val {
        self.to.emit(Op::Failed(new), Type::Bool)
    }

    /// Whether the operation that was just copied has failed.
    fn test_failure(&mut self, old: Val) -> Val {
        if let Some(known) = self.has_failed.take() {
            return known;
        }
        let copies = (self.start..self.to.new.ops.len() as u32).rev().map(Val);
        let is_copy = |new: &Val| self.to.from[new.0 as usize] == old && self.to.new.can_raise(*new);
        match copies.into_iter().find(is_copy) {
            Some(new) => self.failed(new),
            None => self.to.emit(Op::Bool(false), Type::Bool),
        }
    }

    /// Calls a routine unless one of its arguments is too large, which `failed` says. The test
    /// after the call then finds a failure.
    fn call_unless(&mut self, failed: Val, routine: Routine, args: &[Val], ty: Type) -> Val {
        let here = Block(self.to.new.blocks.len() as u32 - 1);
        let (calls, after) = (Block(here.0 + 1), Block(here.0 + 2));
        let yes = self.to.emit(Op::Bool(true), Type::Bool);
        let mut skipped = vec![yes];
        if ty != Type::Nothing {
            let op = match ty {
                Type::Int | Type::Word => Op::Int(0),
                Type::Float => Op::Float(0.0),
                Type::Bool => Op::Bool(false),
                _ => Op::Null,
            };
            skipped.push(self.to.emit(op, ty));
        }
        let skip = Target { block: after, args: self.to.list(skipped) };
        self.to.end(End::Branch(failed, skip, Target { block: calls, args: List::default() }));
        self.to.start(here);
        let args = self.to.list(args.iter().copied());
        let result = self.to.emit(Op::Runtime(routine, args), ty);
        let failed = self.failed(result);
        let results = if ty == Type::Nothing { vec![failed] } else { vec![failed, result] };
        let args = self.to.list(results);
        self.to.end(End::Jump(Target { block: after, args }));
        self.to.start(here);
        let failed = self.to.param(Type::Bool);
        self.has_failed = Some(failed);
        if ty == Type::Nothing { failed } else { self.to.param(ty) }
    }

    /// A new value as a word. The value is known to be in `range`.
    fn as_word(&mut self, new: Val, range: Range) -> Val {
        match self.to.new.ty(new) {
            Type::Int if range.within(SMALL) => self.to.emit(Op::Unary(Unary::IntToWord, new), Type::Word),
            Type::Int => self.call(Routine::WordNew, &[new]),
            _ => new,
        }
    }

    /// A new value as an int. The value has to fit, because it is known to be in `range`.
    fn as_int(&mut self, new: Val, range: Range) -> Val {
        match self.to.new.ty(new) {
            Type::Word if range.within(SMALL) => self.to.emit(Op::Unary(Unary::WordToInt, new), Type::Int),
            Type::Word => self.call(Routine::WordInto, &[new]),
            _ => new,
        }
    }

    fn in_form(&mut self, new: Val, ty: Type, range: Range) -> Val {
        match ty {
            Type::Int => self.as_int(new, range),
            Type::Word => self.as_word(new, range),
            _ => new,
        }
    }

    /// An operand of the current operation as a word.
    fn word(&mut self, v: Val) -> Val {
        let (new, range) = (self.get(v), self.ranges.at(self.to.now, v));
        self.as_word(new, range)
    }

    /// Operands of the current operation as ints, if all of them fit.
    fn ints<const N: usize>(&mut self, all: [Val; N]) -> Option<[Val; N]> {
        let ranges = all.map(|v| self.ranges.at(self.to.now, v));
        let fits = |(&v, range): (&Val, &Range)| self.ty(v) == Type::Int || range.is_bounded();
        all.iter().zip(&ranges).all(fits).then(|| {
            std::array::from_fn(|i| {
                let new = self.get(all[i]);
                self.as_int(new, ranges[i])
            })
        })
    }

    /// Finds the piece that belongs to a point with a binary search, and loads what it needs from
    /// the context.
    fn enter(&mut self, exits: &Exits) {
        let mut open = vec![(Block(0), 0, exits.all.len() + 1)];
        self.to.start(Block(0));
        let point = self.to.param(Type::Int);
        while let Some((block, from, to)) = open.pop() {
            debug_assert!(block.0 as usize + 1 == self.to.new.blocks.len());
            if from + 1 == to {
                match from.checked_sub(1) {
                    None => self.enter_start(),
                    Some(index) => self.enter_piece(exits, index),
                }
                // The other half of a choice comes next.
                if let Some(next) = open.last_mut() {
                    next.0 = self.to.start(Block(0));
                    let waiting = self.to.new.blocks.iter_mut().rev().find_map(|b| match &mut b.end {
                        End::Branch(_, _, no) if no.block == Block(PIECE - 1) => Some(no),
                        _ => None,
                    });
                    waiting.expect("a choice has two halves").block = next.0;
                }
                continue;
            }
            let middle = from.midpoint(to);
            let limit = self.int(exits.all[middle - 1].point());
            let test = self.to.emit(Op::Compare(Order::Lt, point, limit), Type::Bool);
            let next = Block(self.to.new.blocks.len() as u32);
            let target = |block| Target { block, args: List::default() };
            self.to.end(End::Branch(test, target(next), target(Block(PIECE - 1))));
            self.to.start(Block(0));
            open.push((Block(0), middle, to));
            open.push((next, from, middle));
        }
    }

    fn enter_start(&mut self) {
        let f = self.to.old;
        let mut args = vec![];
        for (index, param) in f.params(Block(0)).enumerate() {
            let (ty, live) = (f.ty(param), self.live[param.0 as usize]);
            let ty = if ty == Type::Int { Type::Word } else { ty };
            // A word that isn't needed still has to be released.
            if live || ty == Type::Word {
                let taken = self.to.emit(Op::Taken(index as u32), ty);
                if live {
                    args.push(self.in_form(taken, self.ty(param), self.ranges.anywhere(param)));
                }
            }
        }
        let args = self.to.list(args);
        self.to.end(End::Jump(Target { block: Block(PIECE), args }));
    }

    fn enter_piece(&mut self, exits: &Exits, index: usize) {
        let f = self.to.old;
        let exit = &exits.all[index];
        self.to.now = exit.at;
        // Each block has one more piece than it has exits.
        let piece = index as u32 + f.home(exit.at).0 + 1;
        let gives_word = exit.after && f.ty(exit.at) == Type::Int && matches!(f.op(exit.at), Op::Call(..));
        let mut args = vec![];
        for &v in &self.needed[piece as usize] {
            let taken = if gives_word && v == exit.at {
                let lowest = self.int(i64::MIN);
                self.call(Routine::WordAnswer, &[lowest])
            } else if exit.after && v == exit.at {
                self.to.emit(Op::Taken(RESULT), f.ty(v))
            } else {
                match exits.needs(exit).iter().position(|&n| n == v) {
                    Some(place) => self.to.emit(Op::Taken(place as u32), f.ty(v)),
                    // The fast version hasn't tested this yet. The context still has the answer, and
                    // the operand doesn't matter.
                    None if matches!(f.op(v), Op::Failed(_)) => self.failed(Val(0)),
                    None => panic!("%{} isn't there after %{}\n\n{f}", v.0, exit.at.0),
                }
            };
            args.push(self.in_form(taken, self.ty(v), self.ranges.anywhere(v)));
        }
        if gives_word && !self.needed[piece as usize].contains(&exit.at) {
            // The result isn't needed, but it has to be taken from the context.
            let lowest = self.int(i64::MIN);
            self.call(Routine::WordAnswer, &[lowest]);
        }
        let args = self.to.list(args);
        self.to.end(End::Jump(Target { block: Block(PIECE | piece), args }));
    }

    fn piece(&mut self, index: usize, piece: &Piece) -> Block {
        let f = self.to.old;
        self.forget();
        // The wide version can start here, so only the context has the answer of earlier operations.
        self.has_failed = None;
        let here = self.to.start(Block(0));
        self.start = self.to.new.ops.len() as u32;
        let is_first = index as u32 == self.first_piece[piece.block.0 as usize];
        if is_first {
            for param in f.params(piece.block).filter(|p| self.live[p.0 as usize]) {
                self.enter_param(param);
            }
        }
        for &v in &self.needed[index] {
            self.enter_param(v);
        }
        for v in (piece.first..piece.end).map(Val).filter(|v| self.live[v.0 as usize]) {
            // An earlier piece may have passed this test on.
            if self.values[v.0 as usize].is_some() {
                continue;
            }
            self.to.now = v;
            self.op(v);
            let mut next = self.early.partition_point(|early| early.0 < v);
            while let Some(&(_, test)) = self.early.get(next).filter(|early| early.0 == v) {
                let failed = self.test_failure(v);
                self.know(test, failed);
                next += 1;
            }
        }
        if index as u32 + 1 < self.first_piece[piece.block.0 as usize + 1] {
            let args = self.needed[index + 1].iter().map(|&v| self.get(v)).collect::<Vec<_>>();
            let args = self.to.list(args);
            self.to.end(End::Jump(Target { block: Block(PIECE | (index as u32 + 1)), args }));
        } else {
            self.end(f.block(piece.block).end);
        }
        here
    }

    fn enter_param(&mut self, v: Val) {
        self.to.now = v;
        let new = self.to.param(self.ty(v));
        self.know(v, new);
    }

    fn end(&mut self, end: End) {
        match end {
            End::Jump(to) => {
                let to = self.target(to);
                self.to.end(End::Jump(to));
            }
            End::Branch(test, yes, no) => {
                let test = self.get(test);
                let here = self.to.new.blocks.len() - 1;
                let (yes, no) = (self.side(here, yes), self.side(here, no));
                self.to.new.blocks[here].end = End::Branch(test, yes, no);
            }
            End::Return(Some(value)) if self.ty(value) == Type::Word || self.is_int(value) && self.outlook.any => {
                let word = self.word(value);
                let plain = self.call(Routine::WordGive, &[word]);
                self.to.end(End::Return(Some(plain)));
            }
            End::Return(value) => {
                let value = value.map(|v| self.get(v));
                self.to.end(End::Return(value));
            }
            end => self.to.end(end),
        }
    }

    /// One side of a branch. If a value changes its form on the way, the side gets a block for
    /// that.
    fn side(&mut self, here: usize, to: Target) -> Target {
        let f = self.to.old;
        let changes = f
            .list(to.args)
            .iter()
            .zip(f.params(to.block))
            .any(|(&a, p)| self.live[p.0 as usize] && self.ty(a) != self.ty(p));
        // Constants must be made in a block that comes before both sides.
        let known = self.known.len();
        let between = self.to.start(Block(here as u32));
        let to = self.target(to);
        if !changes && self.to.new.blocks[between.0 as usize].first as usize == self.to.new.ops.len() {
            self.to.new.blocks.pop();
            return to;
        }
        self.known.drain(known..).for_each(|v| self.values[v.0 as usize] = None);
        self.to.end(End::Jump(to));
        Target { block: between, args: List::default() }
    }

    fn target(&mut self, to: Target) -> Target {
        let f = self.to.old;
        let piece = self.first_piece[to.block.0 as usize];
        let mut args = vec![];
        for (&a, p) in f.list(to.args).iter().zip(f.params(to.block)).filter(|(_, p)| self.live[p.0 as usize]) {
            // A value that gets here is in the range of the parameter.
            let new = self.get(a);
            let range = if self.ty(a) == Type::Int { self.ranges.anywhere(a) } else { self.ranges.anywhere(p) };
            args.push(self.in_form(new, self.ty(p), range));
        }
        for &v in &self.needed[piece as usize] {
            args.push(self.get(v));
        }
        let args = self.to.list(args);
        Target { block: Block(PIECE | piece), args }
    }

    /// Copies an operation, and notes its result in the form that this version uses.
    fn op(&mut self, v: Val) {
        let (f, now) = (self.to.old, v);
        let is_int = |v: Val| f.ty(v) == Type::Int;
        let range = self.ranges.anywhere(v);
        let new = match f.op(v) {
            Op::Param | Op::Taken(_) | Op::Wide(..) => unreachable!("only a wide version has these"),
            op if op.is_constant() => return,
            Op::Gone => return,
            // The routine that made the word is a barrier for the optimizer already.
            Op::Runtime(Routine::KeepInt, args) if self.ints([f.list(args)[0]]).is_none() => return,
            Op::Huge(text) => match short(&f.texts[text as usize]) {
                Some(value) => {
                    let (high, low) = (self.int((value >> 64) as i64), self.int(value as i64));
                    self.call(Routine::WordPair, &[high, low])
                }
                None => self.to.emit(Op::Huge(text), Type::Word),
            },
            Op::Binary(op, a, b) if is_int(a) => self.binary(op, a, b, range),
            Op::Unary(op @ (Unary::IntToFloat | Unary::Absolute | Unary::CheckedAbsolute), a) if is_int(a) => {
                match self.ints([a]) {
                    Some([a]) if op == Unary::IntToFloat => self.to.emit(Op::Unary(op, a), Type::Float),
                    Some([a]) => self.to.emit(Op::Unary(Unary::Absolute, a), Type::Int),
                    None => {
                        let a = self.word(a);
                        let is_float = op == Unary::IntToFloat;
                        self.call(if is_float { Routine::WordToFloat } else { Routine::WordAbsolute }, &[a])
                    }
                }
            }
            Op::Unary(op @ (Unary::BitLength | Unary::BitCount), a) => match self.ints([a]) {
                Some([a]) => self.to.emit(Op::Unary(op, a), Type::Int),
                None => {
                    let a = self.word(a);
                    let is_length = op == Unary::BitLength;
                    self.call(if is_length { Routine::WordBitLength } else { Routine::WordBitCount }, &[a])
                }
            },
            Op::Unary(Unary::CheckedTruncate, a) => {
                let a = self.get(a);
                self.call(Routine::WordTruncate, &[a])
            }
            Op::Unary(Unary::Truncate, a) => {
                let a = self.get(a);
                self.to.emit(Op::Unary(Unary::Truncate, a), Type::Int)
            }
            Op::Compare(order, a, b) if is_int(a) => match self.ints([a, b]) {
                Some([a, b]) => self.to.emit(Op::Compare(order, a, b), Type::Bool),
                None => {
                    let args = [self.word(a), self.word(b)];
                    let (found, zero) = (self.call(Routine::WordCompare, &args), self.int(0));
                    self.to.emit(Op::Compare(order, found, zero), Type::Bool)
                }
            },
            Op::CompareMixed(order, a, b) => match (self.ints([a]), self.get(b)) {
                (Some([a]), b) => self.to.emit(Op::CompareMixed(order, a, b), Type::Bool),
                (None, b) => {
                    let args = [self.word(a), b];
                    let (found, zero) = (self.call(Routine::WordCompareFloat, &args), self.int(0));
                    let holds = self.to.emit(Op::Compare(order, found, zero), Type::Bool);
                    // 2 means that the float is NaN, and then only `!=` holds.
                    let two = self.int(2);
                    let number = self.to.emit(Op::Compare(Order::Ne, found, two), Type::Bool);
                    match order {
                        Order::Gt | Order::Ge => self.to.emit(Op::Binary(Binary::And, holds, number), Type::Bool),
                        _ => holds,
                    }
                }
            },
            Op::Select(test, a, b) if is_int(v) => {
                let test = self.get(test);
                match self.ints([a, b]) {
                    Some([a, b]) => self.to.emit(Op::Select(test, a, b), Type::Int),
                    None => {
                        let (a, b) = (self.word(a), self.word(b));
                        self.to.emit(Op::Select(test, a, b), Type::Word)
                    }
                }
            }
            Op::Load(global) if is_int(v) && self.outlook.globals[global as usize] => {
                let args = [self.int(global as i64), self.to.emit(Op::Load(global), Type::Int)];
                self.call(Routine::WordLoad, &args)
            }
            Op::Store(global, a) if is_int(a) => {
                let value = match self.ints([a]) {
                    Some([a]) => a,
                    None => {
                        let args = [self.int(global as i64), self.word(a)];
                        self.call(Routine::WordStore, &args)
                    }
                };
                self.to.emit(Op::Store(global, value), Type::Nothing)
            }
            Op::Call(callee, args) => self.function(callee, f.list(args), f.ty(v)),
            Op::Runtime(routine, args) => self.routine(routine, f.list(args), range, f.ty(v)),
            Op::Set(object, offset, a) if is_int(a) => {
                let (object, a) = (self.get(object), self.for_object(object, a));
                self.to.emit(Op::Set(object, offset, a), Type::Nothing)
            }
            Op::Give(part, a) if is_int(a) => {
                let a = match self.small_int(a) {
                    Some(a) => a,
                    None => {
                        let args = [self.int(part.into()), self.word(a)];
                        self.call(Routine::WordMore, &args)
                    }
                };
                self.to.emit(Op::Give(part, a), Type::Nothing)
            }
            Op::Extra(part) if is_int(v) && self.outlook.any => {
                let args = [self.int(part.into()), self.to.emit(Op::Extra(part), Type::Int)];
                self.call(Routine::WordExtra, &args)
            }
            Op::Put(items, index, a, slot) => {
                let (list, items) = (list_of(f, items), self.get(items));
                let index = self.fitted(index, Failure::IndexTooLarge);
                let a = match list {
                    Some(list) if is_int(a) && slot != Slot::BYTE => self.for_object(list, a),
                    _ if is_int(a) => self.fitted(a, Failure::TooBig),
                    _ => self.get(a),
                };
                self.to.emit(Op::Put(items, index, a, slot), Type::Nothing)
            }
            Op::Get(object, offset) if is_int(v) && self.outlook.any => {
                let object = self.get(object);
                let plain = self.to.emit(Op::Get(object, offset), Type::Int);
                self.call(Routine::WordGet, &[object, plain])
            }
            Op::At(items, index, slot) => {
                let (list, items) = (list_of(f, items), self.get(items));
                let index = self.fitted(index, Failure::IndexTooLarge);
                let plain = self.to.emit(Op::At(items, index, slot), f.ty(v));
                match list {
                    Some(list) if self.outlook.any && is_from_object(f, v) => {
                        let list = self.get(list);
                        self.call(Routine::WordGet, &[list, plain])
                    }
                    _ => plain,
                }
            }
            Op::Within(index, length) => self.within(v, index, length),
            Op::Failed(a) => self.test_failure(a),
            Op::SetLength(list, length) => {
                let (list, length) = (self.get(list), self.fitted(length, Failure::CountTooLarge));
                self.to.emit(Op::SetLength(list, length), Type::Nothing)
            }
            op => {
                // The other operations don't use ints.
                f.uses(op, |u| assert!(!is_int(u), "%{} can't be wide\n\n{f}", now.0));
                f.uses(op, |u| {
                    self.get(u);
                });
                let op = op.with(|u| self.values[u.0 as usize].expect("it was just looked up"));
                self.to.emit(op, f.ty(v))
            }
        };
        let new = self.in_form(new, self.ty(v), range);
        self.know(v, new);
    }

    fn binary(&mut self, op: Binary, a: Val, b: Val, range: Range) -> Val {
        use Binary::*;
        let (ty, routine, can_grow) = match op {
            Add | CheckedAdd => (Type::Int, Routine::WordAdd, true),
            Sub | CheckedSub => (Type::Int, Routine::WordSub, true),
            Mul | CheckedMul => (Type::Int, Routine::WordMul, true),
            Shl | CheckedShl => (Type::Int, Routine::WordShl, true),
            Shr | CheckedShr => (Type::Int, Routine::WordShr, false),
            And => (Type::Int, Routine::WordAnd, false),
            Or => (Type::Int, Routine::WordOr, false),
            Xor => (Type::Int, Routine::WordXor, false),
            Div | FloorDiv | CheckedFloorDiv => (Type::Int, Routine::WordFloorDiv, false),
            Rem | Mod => (Type::Int, Routine::WordMod, false),
            Ratio | Quotient => (Type::Float, Routine::WordRatio, false),
        };
        // Checked operations that are left over may not fit.
        let is_checked = matches!(op, CheckedAdd | CheckedSub | CheckedMul | CheckedShl);
        if !is_checked
            && !(can_grow && !range.is_bounded())
            && let Some([a, b]) = self.ints([a, b])
        {
            let op = if op == CheckedFloorDiv { FloorDiv } else { op };
            return self.to.emit(Op::Binary(op, a, b), ty);
        }
        let args = [self.word(a), self.word(b)];
        self.call(routine, &args)
    }

    fn function(&mut self, callee: u32, args: &[Val], ty: Type) -> Val {
        let f = self.to.old;
        let fits =
            |v: &Val| f.ty(*v) != Type::Int || self.ty(*v) == Type::Int || self.ranges.at(self.to.now, *v).is_bounded();
        let is_careful = self.outlook.looks[callee as usize];
        let is_fast = !is_careful && args.iter().all(fits);
        let args: Vec<Val> = args
            .iter()
            .map(|&v| match f.ty(v) {
                Type::Int if is_fast => self.ints([v]).expect("it fits")[0],
                Type::Int => self.word(v),
                _ => self.get(v),
            })
            .collect();
        let args = self.to.list(args);
        let result =
            self.to.emit(if is_fast { Op::Call(callee, args) } else { Op::Wide(callee, args, is_careful) }, ty);
        match ty == Type::Int && (!is_fast || self.outlook.leaves[callee as usize]) {
            true => self.call(Routine::WordAnswer, &[result]),
            false => result,
        }
    }

    /// An int as itself, if it certainly is its own word.
    fn small_int(&mut self, v: Val) -> Option<Val> {
        if self.outlook.any && !self.ranges.at(self.to.now, v).within(SMALL) {
            return None;
        }
        Some(self.fitted(v, Failure::TooBig))
    }

    /// The number to store for an int in an object.
    fn for_object(&mut self, object: Val, v: Val) -> Val {
        self.small_int(v).unwrap_or_else(|| {
            let args = [self.get(object), self.word(v)];
            self.call(Routine::WordSet, &args)
        })
    }

    /// An int for a place that only has 64 bits. If it needs more, the program stops.
    fn fitted(&mut self, v: Val, failure: Failure) -> Val {
        if let Some([fits]) = self.ints([v]) {
            return fits;
        }
        let is_lost = self.catches && failure.can_be_caught();
        let failure = if is_lost { Failure::NotCaught } else { failure };
        self.fit(v, failure)
    }

    fn fit(&mut self, v: Val, failure: Failure) -> Val {
        let args = [self.word(v), self.int(failure as i64)];
        self.call(Routine::WordFit, &args)
    }

    /// The failure that a test decides about: in a check, or in the block for the other case, which
    /// may come after blocks that only release objects.
    fn refusal(&self, test: Val) -> Option<Failure> {
        let f = self.to.old;
        let home = f.home(test);
        let checked = f.body(home).find_map(|v| match f.op(v) {
            Op::Check(by, failure, _) if by == test => Some(failure),
            _ => None,
        });
        let otherwise = match f.block(home).end {
            End::Branch(by, _, no) if by == test => Some(no.block),
            _ => None,
        };
        let next = |&block: &Block| if let End::Jump(to) = f.block(block).end { Some(to.block) } else { None };
        let fails = |v: Val| match f.op(v) {
            Op::Runtime(Routine::Fail, args) => match f.op(f.list(args)[0]) {
                Op::Int(failure) => Some(Failure::ALL[failure as usize]),
                _ => None,
            },
            _ => None,
        };
        // `take` ends the search if the blocks form a cycle.
        let mut blocks = std::iter::successors(otherwise, next).take(f.blocks.len());
        checked.or_else(|| blocks.find_map(|block| f.body(block).find_map(fails)))
    }

    /// Whether a number is within a length. A larger number never is. For an index, Python then
    /// raises another exception.
    fn within(&mut self, v: Val, index: Val, length: Val) -> Val {
        let f = self.to.old;
        let length = self.fitted(length, Failure::IndexTooLarge);
        // The original index has to fit before it is counted from the end.
        let asked = asked(f, v).unwrap_or(index);
        let is_branch = matches!(f.block(f.home(v)).end, End::Branch(test, ..) if test == v);
        let is_index = matches!(
            self.refusal(v),
            Some(
                Failure::IndexOutOfRange | Failure::AssignOutOfRange | Failure::TextOutOfRange | Failure::PopOutOfRange
            )
        );
        let fits = (is_index && self.ints([asked]).is_none()).then(|| {
            let plain = self.fit(asked, Failure::IndexTooLarge);
            is_branch.then(|| {
                let failed = self.failed(plain);
                self.to.emit(Op::Unary(Unary::Not, failed), Type::Bool)
            })
        });
        let index = self.clamped(index);
        let within = self.to.emit(Op::Within(index, length), Type::Bool);
        match fits.flatten() {
            Some(fits) => self.to.emit(Op::Binary(Binary::And, within, fits), Type::Bool),
            None => within,
        }
    }

    /// The same for a bound, where a number beyond 64 bits has the same effect as the closest one
    /// that fits.
    fn clamped(&mut self, v: Val) -> Val {
        if let Some([fits]) = self.ints([v]) {
            return fits;
        }
        let word = self.word(v);
        self.call(Routine::WordClamp, &[word])
    }

    fn routine(&mut self, routine: Routine, args: &[Val], range: Range, ty: Type) -> Val {
        let f = self.to.old;
        let wide = match (routine, args) {
            (Routine::PowerInts, &[a, b]) => Some((Routine::WordPower, vec![self.word(a), self.word(b)])),
            (Routine::PrintInt, &[a, tail]) if self.ints([a]).is_none() => {
                Some((Routine::WordPrint, vec![self.word(a), self.get(tail)]))
            }
            (Routine::HideInt, &[a]) if self.ints([a]).is_none() => {
                let (a, zero) = (self.word(a), self.int(0));
                Some((Routine::WordAdd, vec![a, self.as_word(zero, Range::new(0, 0))]))
            }
            (Routine::RangeLength, &[low, high, step])
                if !range.is_bounded() || self.ints([low, high, step]).is_none() =>
            {
                Some((Routine::WordRangeLength, [low, high, step].map(|v| self.word(v)).to_vec()))
            }
            (Routine::FormatInt, &[a, how, width, digits]) if self.ints([a]).is_none() => {
                let rest = [how, width, digits].map(|v| self.fitted(v, Failure::TextTooLarge));
                let args = [self.word(a), rest[0], rest[1], rest[2]];
                Some((Routine::FormatWord, args.to_vec()))
            }
            (Routine::TextToInt, &[text, base, _]) => {
                // No number beyond 64 bits is a valid base, and neither is the closest one that
                // fits.
                let base = self.ints([base]).map_or_else(|| self.clamped(base), |[base]| base);
                Some((Routine::WordOfText, vec![self.get(text), base]))
            }
            // `WordOfText` always raises the full exception.
            (Routine::ForgetNote, []) => Some((Routine::Forget, vec![])),
            (Routine::MapFindInt | Routine::MapPlaceInt | Routine::MapTakeInt, &[map, a])
                if self.ints([a]).is_none() =>
            {
                let which = match routine {
                    Routine::MapFindInt => Routine::MapFindWord,
                    Routine::MapPlaceInt => Routine::MapPlaceWord,
                    _ => Routine::MapTakeWord,
                };
                Some((which, vec![self.get(map), self.word(a)]))
            }
            (Routine::MapFindParts | Routine::MapPlaceParts | Routine::MapTakeParts, &[map, a, b, c])
                if self.ints([a, b, c]).is_none() =>
            {
                let which = match routine {
                    Routine::MapFindParts => Routine::MapFindWords,
                    Routine::MapPlaceParts => Routine::MapPlaceWords,
                    _ => Routine::MapTakeWords,
                };
                Some((which, vec![self.get(map), self.word(a), self.word(b), self.word(c)]))
            }
            (Routine::PrintObject, &[object, tail]) if self.outlook.any => {
                let failure = if self.catches { Failure::NotCaught } else { Failure::TooManyDigits };
                Some((Routine::PrintLarge, vec![self.get(object), self.get(tail), self.int(failure as i64)]))
            }
            (Routine::HashInt | Routine::HashGiven | Routine::IntBits, &[a]) if self.ints([a]).is_none() => {
                let which = match routine {
                    Routine::HashInt => Routine::HashWord,
                    Routine::HashGiven => Routine::HashGivenWord,
                    _ => Routine::WordBits,
                };
                Some((which, vec![self.word(a)]))
            }
            (Routine::ListHasInt, &[list, a, start, stop]) if self.ints([a]).is_none() => {
                let args = [self.get(list), self.word(a), self.clamped(start), self.clamped(stop)];
                Some((Routine::ListHasWord, args.to_vec()))
            }
            (Routine::ListHasInt | Routine::ListHasFloat | Routine::ListHasObject, &[list, a, start, stop]) => {
                // An int that fits can still have the form of a word.
                let is_int = routine == Routine::ListHasInt;
                let item = self.ints([a]).filter(|_| is_int).map_or_else(|| self.get(a), |[item]| item);
                let args = [self.get(list), item, self.clamped(start), self.clamped(stop)];
                let args = self.to.list(args.to_vec());
                return self.to.emit(Op::Runtime(routine, args), ty);
            }
            (
                Routine::ListReplace
                | Routine::ListSlice
                | Routine::TextSlice
                | Routine::TextFind
                | Routine::TextFindLast
                | Routine::TextCount
                | Routine::TextStarts
                | Routine::TextEnds
                | Routine::RoundTo
                | Routine::RoundPlain
                | Routine::MathScale,
                args,
            ) => {
                let is_int = |v: &Val| f.ty(*v) == Type::Int;
                let args: Vec<Val> =
                    args.iter().map(|&v| if is_int(&v) { self.clamped(v) } else { self.get(v) }).collect();
                let args = self.to.list(args);
                return self.to.emit(Op::Runtime(routine, args), ty);
            }
            _ => None,
        };
        if let Some((routine, args)) = wide {
            return self.call(routine, &args);
        }
        let failure = match routine {
            Routine::ListNew | Routine::ListZeros | Routine::ListRepeat | Routine::TextRepeat => Failure::CountTooLarge,
            Routine::ListOpen
            | Routine::ListLast
            | Routine::TextPad
            | Routine::TextZeros
            | Routine::TextSplit
            | Routine::TextSplitLast
            | Routine::TextReplace => Failure::PlaceTooLarge,
            Routine::TextTabs => Failure::IntTooLarge,
            _ => Failure::IndexTooLarge,
        };
        let can_catch = self.tested[self.to.now.0 as usize] && routine.can_raise(failure);
        let mut too_large: Option<Val> = None;
        let mut new = vec![];
        // `[x] * n` turns a negative count into zero, but only one that fits.
        let count = asked(f, self.to.now);
        for &v in args.iter().chain(&count) {
            new.push(match f.ty(v) {
                Type::Int if can_catch && self.ints([v]).is_none() => {
                    let fits = self.fit(v, failure);
                    let failed = self.failed(fits);
                    too_large = Some(match too_large {
                        Some(other) => self.to.emit(Op::Binary(Binary::Or, other, failed), Type::Bool),
                        None => failed,
                    });
                    fits
                }
                Type::Int => self.fitted(v, failure),
                _ => self.get(v),
            });
        }
        new.truncate(args.len());
        if let Some(failed) = too_large {
            return self.call_unless(failed, routine, &new, ty);
        }
        let args = self.to.list(new);
        self.to.emit(Op::Runtime(routine, args), ty)
    }
}

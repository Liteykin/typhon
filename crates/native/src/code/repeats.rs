//! Finds operations whose result is there already, because an earlier one did the same.
//!
//! What was read from memory counts too, as long as nothing was written to that place since.

use super::{NONE, Value};
use typhon_ir::{Block, Function, Op, Part, Unary, Val, place};

/// Places in memory with the same number modulo this count as the same one.
const PLACES: usize = 64;
/// How many blocks back it looks at most.
const FARTHEST: usize = 100;

pub struct Repeats<'t> {
    f: &'t Function,
    /// The last operation for each number that [`number`] gives, and its block.
    known: Vec<(Val, Block)>,
    /// The operation that wrote to each place last, and the last one that could write anywhere.
    written: [u32; PLACES],
    all_written: u32,
    /// The last operation that is about an item, for a few of the numbers of items.
    items: [([Value; 2], u8, Val); 32],
    block: Block,
    /// Whether a later block goes back to this one.
    repeats: Vec<bool>,
}

impl<'t> Repeats<'t> {
    pub fn new(f: &'t Function) -> Self {
        let mut repeats = vec![false; f.blocks.len()];
        for block in f.all_blocks() {
            let back = f.block(block).end.targets().filter(|target| target.block <= block);
            back.for_each(|target| repeats[target.block.0 as usize] = true);
        }
        let known = vec![(Val(0), Block(0)); (f.ops.len() / 2).next_power_of_two().max(16)];
        Repeats {
            f,
            known,
            written: [0; PLACES],
            all_written: 0,
            items: [([NONE; 2], 0, Val(0)); 32],
            block: Block(0),
            repeats,
        }
    }

    /// Goes on with a block. They come in their order, so whatever can run between two operations
    /// is also between them there, unless a loop starts in between.
    pub fn enter(&mut self, block: Block) {
        self.block = block;
        if self.repeats[block.0 as usize] {
            self.all_written = self.f.block(block).first;
        }
    }

    /// Looks for the value that an operation gives, among those before it. `same` has a value for
    /// each of those, and operations on the same values are the same.
    pub fn find(&mut self, v: Val, same: &[Value]) -> Option<Val> {
        let f = self.f;
        let place = |v| match f.op(v) {
            Op::At(..) => place::items(f.ty(v)) as usize % PLACES,
            Op::Load(global) | Op::Store(global, _) => (place::extra(0) + global) as usize % PLACES,
            op => place::place(f, op) as usize % PLACES,
        };
        let op = f.op(v);
        match op {
            Op::Set(..) | Op::Put(..) | Op::Store(..) | Op::SetLength(..) => self.written[place(v)] = v.0,
            Op::Call(..) | Op::Wide(..) => self.all_written = v.0,
            Op::Runtime(routine, _) if !routine.pure() || f.asks && routine.asks() => self.all_written = v.0,
            _ => {}
        }
        let (key, own) = result(op, v)?;
        let name = |v: Val| Val(same[v.0 as usize]);
        let key = key.with(name);
        let entry = number(key) & (self.known.len() - 1);
        let (other, block) = self.known[entry];
        let found = result(f.op(other), other).filter(|(other_key, value)| {
            let is_read = matches!(key, Op::Get(..) | Op::Part(..) | Op::At(..) | Op::Load(_));
            let is_old = is_read && self.written[place(v)].max(self.all_written) > other.0;
            other < v && !is_old && f.ty(*value) == f.ty(own) && other_key.with(name) == key && self.follows(block)
        });
        if own == v
            && let Some((_, value)) = found
        {
            return Some(value);
        }
        self.known[entry] = (v, self.block);
        None
    }

    /// Looks for the first operation of the block that is about the same item, which is one of those
    /// `width` parts wide.
    pub fn same_item(&mut self, v: Val, at: [Value; 2], width: u8) -> Option<Val> {
        let item = &mut self.items[(at[0].wrapping_mul(7) ^ at[1]) as usize % 32];
        if (item.0, item.1) == (at, width) && item.2 >= Val(self.f.block(self.block).first) {
            return Some(item.2);
        }
        *item = (at, width, v);
        None
    }

    /// Whether every way to the current block goes through this one.
    fn follows(&self, block: Block) -> bool {
        let parents = std::iter::successors(Some(self.block), |&at| Some(self.f.block(at).parent));
        parents.take(FARTHEST).find(|&at| at <= block) == Some(block)
    }
}

/// What an operation gives, and the value that has it. After writing something to memory, whoever
/// reads that place gets what was written.
fn result(op: Op, v: Val) -> Option<(Op, Val)> {
    match op {
        Op::Binary(..) | Op::Compare(..) | Op::CompareMixed(..) | Op::Select(..) | Op::Within(..) => Some((op, v)),
        Op::Get(..) | Op::Part(..) | Op::At(..) | Op::Load(_) => Some((op, v)),
        Op::Unary(kind, _) => (kind != Unary::Moved).then_some((op, v)),
        Op::Set(object, offset, value) => Some((Op::Get(object, offset), value)),
        Op::Put(items, index, value, slot) => Some((Op::At(items, index, slot), value)),
        Op::Store(global, value) => Some((Op::Load(global), value)),
        Op::SetLength(list, value) => Some((Op::Part(Part::Length, list), value)),
        _ => None,
    }
}

/// A number that is the same for the same operations.
fn number(op: Op) -> usize {
    let [kind, a, b, c] = match op {
        Op::Binary(kind, a, b) => [kind as u32, a.0, b.0, 0],
        Op::Unary(kind, a) => [32 + kind as u32, a.0, 0, 0],
        Op::Compare(order, a, b) => [64 + order as u32, a.0, b.0, 0],
        Op::CompareMixed(order, a, b) => [72 + order as u32, a.0, b.0, 0],
        Op::Select(test, a, b) => [80, test.0, a.0, b.0],
        Op::Within(a, b) => [81, a.0, b.0, 0],
        Op::Get(object, offset) => [82, object.0, offset, 0],
        Op::Part(part, list) => [83, list.0, part as u32, 0],
        Op::At(items, index, slot) => [84, items.0, index.0, slot.at as u32],
        Op::Load(global) => [85, global, 0, 0],
        _ => [0; 4],
    };
    let mixed =
        [a, b, c].iter().fold(kind as u64, |all, &part| (all ^ part as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    (mixed >> 32) as usize
}

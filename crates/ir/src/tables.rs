//! Finds lists that are written out in the code, and makes them a part of the program.
//!
//! A loop over `((1, 0), (0, 1))` would otherwise build this tuple again in each round. If all
//! items are numbers and the function only reads them, the program can't tell the difference.

use crate::{End, Function, Op, Part, Routine, Slot, Type, Val};

/// A list that may become a table.
struct Found {
    list: Val,
    length: i64,
    /// The number of parts of each item, which is unknown until the first item is set.
    width: Option<u8>,
    /// The value of each part, in the order of the memory.
    parts: Vec<Option<Op>>,
    is_good: bool,
}

impl Found {
    fn new(f: &Function, list: Val) -> Option<Found> {
        let Op::Runtime(Routine::ListNew, args) = f.op(list) else { return None };
        let Op::Int(length @ 1..) = f.op(f.list(args)[1]) else { return None };
        // Each item needs an operation that sets it.
        let is_short = length <= f.ops.len() as i64;
        is_short.then(|| Found { list, length, width: None, parts: vec![], is_good: true })
    }

    /// Notes the value of an item. Returns whether the value is a constant and the item wasn't set
    /// before.
    fn set(&mut self, index: Op, value: Op, slot: Slot) -> bool {
        let (Op::Int(index), Op::Int(_) | Op::Float(_) | Op::Bool(_)) = (index, value) else { return false };
        if slot == Slot::BYTE {
            return false;
        }
        if self.width.is_none() {
            self.width = Some(slot.width);
            self.parts = vec![None; self.length as usize * slot.width as usize];
        }
        let is_there = (0..self.length).contains(&index) && self.width == Some(slot.width);
        is_there && self.parts[index as usize * slot.width as usize + slot.at as usize].replace(value).is_none()
    }

    /// The memory of the items, if all of them are known.
    fn bytes(&self) -> Option<Vec<u8>> {
        let mut bytes = vec![];
        for part in &self.parts {
            match *part.as_ref()? {
                // A bool takes a single byte if it is a whole item, and 8 bytes otherwise.
                Op::Bool(value) if self.width == Some(1) => bytes.push(value as u8),
                Op::Bool(value) => bytes.extend((value as i64).to_le_bytes()),
                Op::Int(value) => bytes.extend(value.to_le_bytes()),
                Op::Float(value) => bytes.extend(value.to_le_bytes()),
                _ => unreachable!("`set` only takes these"),
            }
        }
        Some(bytes).filter(|bytes| !bytes.is_empty())
    }
}

pub fn write_out(f: &mut Function) {
    let mut found: Vec<Found> = (0..f.ops.len() as u32).filter_map(|v| Found::new(f, Val(v))).collect();
    if found.is_empty() {
        return;
    }
    // The list that each value belongs to: the list itself, or the address of its items.
    let mut whose: Vec<Option<u32>> = vec![None; f.ops.len()];
    found.iter().enumerate().for_each(|(number, one)| whose[one.list.0 as usize] = Some(number as u32));
    let mut about = vec![];
    for v in (0..f.ops.len() as u32).map(Val) {
        let op = f.op(v);
        let known = |v: Val| whose[v.0 as usize];
        let is_list = |v: Val| known(v).is_some_and(|number| found[number as usize].list == v);
        let mut fits = None;
        match op {
            Op::Runtime(Routine::Clean, args)
                if let &[list] = f.list(args)
                    && let Some(number) = known(list)
                    && found[number as usize].list == list
                    && found[number as usize].width.is_none() =>
            {
                about.push((v, list));
                continue;
            }
            Op::Part(Part::Items | Part::Length, list) | Op::Failed(list) if is_list(list) => {
                about.push((v, list));
                if let Op::Part(Part::Items, _) = op {
                    whose[v.0 as usize] = known(list);
                }
                continue;
            }
            Op::At(items, ..) if known(items).is_some() => continue,
            Op::Put(items, index, a, slot) if known(items).is_some() && known(a).is_none() => {
                fits = known(items).filter(|&number| found[number as usize].set(f.op(index), f.op(a), slot));
            }
            _ => {}
        }
        f.uses(op, |used| {
            if let Some(number) = whose[used.0 as usize]
                && fits != Some(number)
            {
                found[number as usize].is_good = false;
            }
        });
    }
    for block in &f.blocks {
        let passed = block.end.targets().flat_map(|to| f.list(to.args)).copied();
        let returned = if let End::Return(value) = block.end { value } else { None };
        for number in passed.chain(returned).filter_map(|v| whose[v.0 as usize]) {
            found[number as usize].is_good = false;
        }
    }

    // The table takes the place of the list.
    let mut is_done = vec![false; found.len()];
    for (one, is_done) in found.iter().zip(&mut is_done).filter(|(one, _)| one.is_good) {
        let Some(bytes) = one.bytes() else { continue };
        (f.ops[one.list.0 as usize], f.types[one.list.0 as usize]) = (Op::Table(f.tables.len() as u32), Type::Address);
        f.tables.push(bytes);
        *is_done = true;
    }
    if !is_done.contains(&true) {
        return;
    }
    for (v, list) in about {
        let number = whose[list.0 as usize].expect("it is one of them") as usize;
        if is_done[number] {
            f.ops[v.0 as usize] = match f.op(v) {
                Op::Part(Part::Length, _) => Op::Int(found[number].length),
                Op::Failed(_) => Op::Bool(false),
                _ => Op::Gone,
            };
        }
    }
    for index in 0..f.ops.len() {
        let list_of = |items: Val| {
            let number = whose[items.0 as usize].filter(|&number| is_done[number as usize])?;
            Some(found[number as usize].list)
        };
        match f.ops[index] {
            Op::At(items, place, slot) if let Some(list) = list_of(items) => f.ops[index] = Op::At(list, place, slot),
            Op::Put(items, ..) if list_of(items).is_some() => f.ops[index] = Op::Gone,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Block, BlockData, List, Place, Shape};

    /// A function that makes `[5, 7]`, and then does something with it.
    fn made(more: &[(Op, Type)]) -> Function {
        let mut f = Function { lists: vec![Val(0), Val(1), Val(2)], ..Function::default() };
        let (int, nothing) = (Type::Int, Type::Nothing);
        let start = [
            (Op::Int(9), int),
            (Op::Int(2), int),
            (Op::Runtime(Routine::ListNew, List { start: 0, len: 2 }), Type::Ref(Shape(9))),
            (Op::Part(Part::Items, Val(2)), Type::Address),
            (Op::Int(0), int),
            (Op::Int(5), int),
            (Op::Runtime(Routine::Clean, List { start: 2, len: 1 }), nothing),
            (Op::Put(Val(3), Val(4), Val(5), Slot::WHOLE), nothing),
            (Op::Int(1), int),
            (Op::Int(7), int),
            (Op::Put(Val(3), Val(8), Val(9), Slot::WHOLE), nothing),
        ];
        for &(op, ty) in start.iter().chain(more) {
            f.ops.push(op);
            f.types.push(ty);
            f.places.push(Place::default());
        }
        let end = End::Return(None);
        f.blocks.push(BlockData { first: 0, params: 0, end, place: Place::default(), parent: Block(0) });
        write_out(&mut f);
        f
    }

    #[test]
    fn what_is_written_out_becomes_a_table() {
        let f = made(&[(Op::Part(Part::Length, Val(2)), Type::Int), (Op::At(Val(3), Val(8), Slot::WHOLE), Type::Int)]);
        assert_eq!(f.tables, [[5i64, 7].map(i64::to_le_bytes).concat()]);
        assert_eq!((f.op(Val(2)), f.op(Val(11))), (Op::Table(0), Op::Int(2)));
        assert_eq!(f.op(Val(6)), Op::Gone);
        assert_eq!((f.op(Val(10)), f.op(Val(12))), (Op::Gone, Op::At(Val(2), Val(8), Slot::WHOLE)));
    }

    #[test]
    fn a_list_that_changes_or_leaves_stays_one() {
        let nothing = Type::Nothing;
        // Set twice, set to something that isn't a constant, longer than two items, and used by
        // another operation.
        assert!(made(&[(Op::Put(Val(3), Val(4), Val(9), Slot::WHOLE), nothing)]).tables.is_empty());
        assert!(made(&[(Op::Runtime(Routine::Clean, List { start: 2, len: 1 }), nothing)]).tables.is_empty());
        assert!(
            made(&[(Op::Load(0), Type::Int), (Op::Put(Val(3), Val(11), Val(9), Slot::WHOLE), nothing)])
                .tables
                .is_empty()
        );
        assert!(made(&[(Op::SetLength(Val(2), Val(8)), nothing)]).tables.is_empty());
        assert!(made(&[(Op::Store(0, Val(2)), nothing)]).tables.is_empty());
        assert!(made(&[(Op::Part(Part::Room, Val(2)), Type::Int)]).tables.is_empty());
    }
}

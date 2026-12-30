//! Writes a changed copy of a function, one operation after the other.

use crate::{Block, BlockData, End, Function, List, Op, Place, Type, Val};

pub(crate) struct Rebuild<'f> {
    pub old: &'f Function,
    pub new: Function,
    /// The operation of the old function that each new one belongs to.
    pub from: Vec<Val>,
    /// The operation that is being copied.
    pub now: Val,
    /// The place in the source for the end of the block that is being copied.
    pub place: Place,
}

impl<'f> Rebuild<'f> {
    pub fn new(old: &'f Function) -> Rebuild<'f> {
        // Most copies are a little larger than the old function.
        let room = old.ops.len() + old.ops.len() / 8;
        let new = Function {
            name: old.name.clone(),
            returns: old.returns,
            ops: Vec::with_capacity(room),
            types: Vec::with_capacity(room),
            places: Vec::with_capacity(room),
            lists: Vec::with_capacity(old.lists.len()),
            blocks: Vec::with_capacity(old.blocks.len()),
            frames: old.frames.clone(),
            texts: old.texts.clone(),
            tables: old.tables.clone(),
            asks: old.asks,
            is_unused: old.is_unused,
            resized: old.resized.clone(),
            mixed: old.mixed.clone(),
            ending: old.ending.clone(),
            ends: old.ends.clone(),
            is_hook: old.is_hook,
            ..Function::default()
        };
        Rebuild { old, new, from: Vec::with_capacity(room), now: Val(0), place: Place::default() }
    }

    pub fn start(&mut self, parent: Block) -> Block {
        let first = self.new.ops.len() as u32;
        self.new.blocks.push(BlockData { first, params: 0, end: End::Open, place: self.place, parent });
        Block(self.new.blocks.len() as u32 - 1)
    }

    pub fn emit(&mut self, op: Op, ty: Type) -> Val {
        let place = self.old.places.get(self.now.0 as usize).copied().unwrap_or(Place::default());
        self.new.ops.push(op);
        self.new.types.push(ty);
        self.new.places.push(place);
        self.from.push(self.now);
        Val(self.new.ops.len() as u32 - 1)
    }

    pub fn param(&mut self, ty: Type) -> Val {
        self.new.blocks.last_mut().expect("a block was started").params += 1;
        self.emit(Op::Param, ty)
    }

    pub fn list(&mut self, values: impl IntoIterator<Item = Val>) -> List {
        let start = self.new.lists.len() as u32;
        self.new.lists.extend(values);
        List { start, len: self.new.lists.len() as u32 - start }
    }

    pub fn end(&mut self, end: End) {
        self.new.blocks.last_mut().expect("a block was started").end = end;
    }
}

//! Lists that a loop makes longer or shorter while nothing else can access them.
//!
//! The memory of a list has its length, its room and the address of its items. A loop that appends
//! would write the length and wait for it in the next round. So all three are also variables of the
//! function, and only those are read. LLVM keeps them in registers.
//!
//! If the list contains objects, the memory is always kept up to date, because the search for
//! cycles looks at every object. Otherwise, the length is only written back where something could
//! read it.

use crate::function::Translator;
use std::fmt::Write;
use typhon_ir::{Binary, Block, End, Function, Layout, Op, Part, Routine, Target, Type, Val, layout, place};

/// One of these lists, and whether it is still private at the start of each block.
pub struct Private {
    pub list: Val,
    /// Whether its length is only written back when that is needed.
    is_lazy: bool,
    at_start: Vec<bool>,
    /// The blocks where the list exists.
    is_made: Vec<bool>,
}

const PARTS: [(Part, &str, &str); 3] =
    [(Part::Items, "items", "ptr"), (Part::Length, "length", "i64"), (Part::Room, "room", "i64")];

/// What an operation means for a list.
enum Use {
    /// It doesn't need the length in memory.
    None,
    /// It reads the length without changing the list's storage.
    Reads,
    /// It changes only the list.
    Changes,
    /// Other code can access the list from here on.
    Shares,
    /// The list is gone. Another one can have its memory from here on.
    Ends,
}

fn use_of(f: &Function, op: Op, list: Val) -> Use {
    let mut is_used = false;
    f.uses(op, |used| is_used |= used == list);
    match op {
        _ if !is_used => Use::None,
        Op::Part(..) | Op::SetLength(..) => Use::None,
        Op::Runtime(Routine::Drop, _) => Use::Ends,
        Op::Runtime(Routine::Clean, _) => Use::Reads,
        Op::Runtime(Routine::ListGrow | Routine::ListClear, _) => Use::Changes,
        _ => Use::Shares,
    }
}

/// Finds the lists that are worth it.
pub fn private_lists(f: &Function, live: &[bool], tested: &[bool], layouts: &[Layout]) -> Vec<Private> {
    let is_in_loop = |block: Block| f.loops.iter().any(|l| (l.header..l.end).contains(&block));
    let mut found: Vec<Val> = vec![];
    for block in f.all_blocks().filter(|block| is_in_loop(*block)) {
        for v in f.body(block).filter(|v| live[v.0 as usize]) {
            if let Op::SetLength(list, _) = f.op(v)
                && let Op::Runtime(Routine::ListNew, _) = f.op(list)
                && !tested[list.0 as usize]
                && !found.contains(&list)
            {
                found.push(list);
            }
        }
    }
    let is_lazy = |list: Val| match f.ty(list) {
        Type::Ref(shape) => matches!(layouts[shape.0 as usize], Layout::List(Type::Int | Type::Float | Type::Bool)),
        _ => false,
    };
    let private = |list| {
        let home = f.home(list);
        let mut is_made = vec![false; f.blocks.len()];
        for block in f.all_blocks().filter(|&block| block != home && block != Block(0)) {
            let parent = f.block(block).parent;
            is_made[block.0 as usize] = parent == home || is_made[parent.0 as usize];
        }
        Private { list, is_lazy: is_lazy(list), at_start: private_at_start(f, live, list), is_made }
    };
    found.into_iter().map(private).collect()
}

fn private_at_start(f: &Function, live: &[bool], list: Val) -> Vec<bool> {
    let home = f.home(list);
    let gives_up = |block: Block| {
        let mut ops = f.body(block).filter(|v| live[v.0 as usize]);
        let end = f.block(block).end;
        ops.any(|v| matches!(use_of(f, f.op(v), list), Use::Shares | Use::Ends))
            || end.targets().any(|to| f.list(to.args).contains(&list))
            || matches!(end, End::Return(Some(v)) if v == list)
    };
    let gives_up: Vec<bool> = f.all_blocks().map(gives_up).collect();
    let mut at_start = vec![true; f.blocks.len()];
    loop {
        let mut changed = false;
        for block in f.all_blocks() {
            // Where the list is made, it is a new one each time.
            let before = block == home || at_start[block.0 as usize];
            if before && !gives_up[block.0 as usize] {
                continue;
            }
            for to in f.block(block).end.targets() {
                changed |= std::mem::replace(&mut at_start[to.block.0 as usize], false);
            }
        }
        if !changed {
            return at_start;
        }
    }
}

impl Translator<'_, '_> {
    /// Reserve once if a counted loop appends to a fresh list on every trip. A conditional
    /// append or an early exit could otherwise reserve much more than the program needs.
    pub fn append_count(&self, list: Val) -> Option<i64> {
        let f = self.f;
        if !self.private.iter().any(|p| p.list == list && p.is_lazy) {
            return None;
        }
        let home = f.home(list);
        let End::Jump(start) = f.block(home).end else { return None };
        let l = f.loops.iter().find(|l| l.header == start.block)?;
        let c = l.counter?;
        let (Op::Int(low), Op::Int(high), Op::Int(1)) = (f.op(c.low), f.op(c.high), f.op(c.step)) else { return None };
        let count = high.checked_sub(low)?;
        if !(1..=layout::MOST_ITEMS as i64).contains(&count)
            || f.body(home).any(|v| v.0 > list.0 && f.op(v).has_effect())
        {
            return None;
        }
        let last = Block(l.end.0 - 1);
        let End::Branch(_, again, done) = f.block(last).end else { return None };
        if again.block != l.header || done.block != l.end {
            return None;
        }
        let mut appends = false;
        for block in (l.header.0..l.end.0).map(Block) {
            let end = f.block(block).end;
            if block != last
                && (!matches!(end, End::Jump(_) | End::Branch(..))
                    || end.targets().any(|to| to.block <= block || to.block > last))
            {
                return None;
            }
            for v in f.body(block) {
                match f.op(v) {
                    Op::SetLength(target, len) if target == list && block == last && !appends => {
                        let Op::Binary(Binary::Add, old, one) = f.op(len) else { return None };
                        if f.op(old) != Op::Part(Part::Length, list) || f.op(one) != Op::Int(1) {
                            return None;
                        }
                        appends = true;
                    }
                    Op::Runtime(Routine::ListGrow, args) if f.list(args)[0] == list => {}
                    Op::Put(items, ..) if f.op(items) == Op::Part(Part::Items, list) => {}
                    op if op.has_effect() => return None,
                    _ => {}
                }
            }
        }
        appends.then_some(count)
    }

    /// The variables for the parts, at the start of the function.
    pub fn write_variables(&self, text: &mut String) {
        for private in &self.private {
            for (_, name, ty) in PARTS {
                let _ = writeln!(text, "  %list{}{name} = alloca {ty}", private.list.0);
            }
        }
    }

    /// Notes which lists are private at the start of a block.
    pub fn enter_lists(&mut self, block: Block) {
        let is_ours = |p: &&Private| p.is_made[block.0 as usize] && p.at_start[block.0 as usize];
        self.only_ours = self.private.iter().filter(is_ours).map(|p| p.list).collect();
    }

    /// The variable for a part of a list, if the list is private here.
    pub fn variable(&self, part: Part, list: Val) -> Option<String> {
        let (_, name, _) = PARTS.iter().find(|p| p.0 == part)?;
        self.only_ours.contains(&list).then(|| format!("%list{}{name}", list.0))
    }

    /// Whether the length of a list doesn't have to be in memory yet.
    pub fn is_lazy(&self, list: Val) -> bool {
        self.only_ours.contains(&list) && self.private.iter().any(|p| p.list == list && p.is_lazy)
    }

    /// Writes back the lengths that an operation could read. A list that it shares or ends is given up
    /// before it: other code can change the length, and nothing may write the old one after that.
    pub fn write_lengths_for(&mut self, v: Val) {
        for list in self.only_ours.clone() {
            let used = use_of(self.f, self.f.op(v), list);
            if matches!(used, Use::Reads | Use::Changes | Use::Shares) {
                self.write_length(list);
            }
            if matches!(used, Use::Shares | Use::Ends) {
                self.only_ours.retain(|&l| l != list);
            }
        }
    }

    /// The same before the code goes on in other blocks, or returns.
    pub fn write_lengths_after(&mut self, block: Block) {
        let (f, end) = (self.f, self.f.block(block).end);
        for index in 0..self.private.len() {
            let Private { list, at_start, is_made, .. } = &self.private[index];
            let list = *list;
            let is_shared = |to: Block| is_made[to.0 as usize] && !at_start[to.0 as usize];
            let is_read = |to: Target| is_shared(to.block) || f.list(to.args).contains(&list);
            if end.targets().any(is_read) || matches!(end, End::Return(Some(v)) if v == list) {
                self.write_length(list);
            }
        }
    }

    fn write_length(&mut self, list: Val) {
        let mut code = String::new();
        self.write_length_to(list, &mut code);
        self.out += &code;
    }

    pub fn write_length_to(&mut self, list: Val, code: &mut String) {
        if !self.is_lazy(list) {
            return;
        }
        let note = self.constants.memory_note(place::place(self.f, Op::Part(Part::Length, list)));
        let (address, n, at) = (self.get(list), self.new_label("w"), layout::PARTS[Part::Length as usize]);
        let _ = write!(
            code,
            "  %{n} = load i64, ptr %list{}length\n  \
             %{n}at = getelementptr inbounds i8, ptr {address}, i64 {at}\n  \
             store i64 %{n}, ptr %{n}at, !tbaa !{note}\n",
            list.0
        );
    }

    /// Updates the variables after an operation on these lists.
    pub fn follow_lists(&mut self, v: Val) {
        if self.private.is_empty() {
            return;
        }
        let f = self.f;
        if self.private.iter().any(|p| p.list == v) {
            self.only_ours.push(v);
            self.read_parts(v, v);
        }
        if let Op::SetLength(list, length) = f.op(v)
            && let Some(variable) = self.variable(Part::Length, list)
        {
            let length = self.get(length);
            self.line(format_args!("store i64 {length}, ptr {variable}"));
        }
        for list in self.only_ours.clone() {
            if matches!(use_of(f, f.op(v), list), Use::Changes) {
                self.read_parts(list, v);
            }
        }
    }

    fn read_parts(&mut self, list: Val, operation: Val) {
        let address = self.get(list);
        for (part, name, ty) in PARTS {
            // Growth moves the items but never changes their count. Keeping the original
            // length lets LLVM count the items and the rounds of a loop with one variable.
            if part == Part::Length {
                match self.f.op(operation) {
                    Op::Runtime(Routine::ListGrow, _) => continue,
                    Op::Runtime(Routine::ListNew, args) => {
                        let count = self.get(self.f.list(args)[1]);
                        self.line(format_args!("store i64 {count}, ptr %list{}length", list.0));
                        continue;
                    }
                    _ => {}
                }
            }
            let note = self.constants.memory_note(place::place(self.f, Op::Part(part, list)));
            let from = self.field(&address, layout::PARTS[part as usize]);
            let value = self.value(format_args!("load {ty}, ptr {from}, !tbaa !{note}"));
            self.line(format_args!("store {ty} {value}, ptr %list{}{name}", list.0));
        }
    }
}

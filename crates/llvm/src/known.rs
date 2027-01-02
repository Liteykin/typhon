//! Copies of functions that know the contents of a list.
//!
//! The type of a list doesn't have its length. But where a program writes `[a, b, c]` and calls a
//! function with it again and again, both the length and the items are known. The function then
//! gets a copy for this list, which takes the items as parameters and keeps them in an array of its
//! own. LLVM unrolls its loops, sees that the items are different objects, and then needs neither
//! the list nor the array. A function that makes such a list and reads it in a loop itself has an
//! array like that, too.
//!
//! That is only right if nothing changes the list. So it isn't done if anything that runs in the
//! meantime changes a list with items of this type, unless it made that list itself.

use crate::function::Translator;
use crate::module::name;
use std::fmt::Write;
use typhon_ir::{Block, End, Function, Layout, Op, Part, Routine, Slot, Type, Val, place};

/// Longer lists aren't worth it, and neither are larger functions.
const MOST_ITEMS: i64 = 8;
const MOST_OPS: usize = 500;
/// How many blocks to look at between making a list and using it.
const MOST_BLOCKS: usize = 200;

/// What the copy of a function knows.
#[derive(Clone, PartialEq)]
pub struct Known {
    pub function: u32,
    param: usize,
    item: Type,
    count: usize,
}

/// What each function does with lists.
#[derive(Default)]
pub struct Lists {
    /// The types of the lists that a function changes, itself or through its calls. There is a bit
    /// for each kind of item.
    changes: Vec<u8>,
    /// The parameters that are lists whose items it only reads, in a loop.
    reads: Vec<Vec<usize>>,
    pub copies: Vec<Known>,
}

const ALL: u8 = u8::MAX;

fn kind(item: Type) -> u8 {
    1 << (place::items(item) - place::items(Type::Int))
}

/// The type of the items, if this is a list of numbers or objects.
fn item_of(f: &Function, list: Val, layouts: &[Layout]) -> Option<Type> {
    let Type::Ref(shape) = f.ty(list) else { return None };
    match layouts.get(shape.0 as usize)? {
        &Layout::List(item) | &Layout::Row(item) if !matches!(item, Type::Value(_)) => Some(item),
        _ => None,
    }
}

/// The kinds of lists that an operation changes by itself, except for those that `is_new` says were
/// made in this function.
fn changes(f: &Function, op: Op, layouts: &[Layout], is_new: impl Fn(Val) -> bool) -> u8 {
    let of = |object: Val| match f.ty(object) {
        _ if is_new(object) => 0,
        // A routine doesn't change lists that are inside of its other arguments.
        Type::Ref(shape) => match layouts.get(shape.0 as usize) {
            None | Some(Layout::List(_) | Layout::Row(_)) => item_of(f, object, layouts).map_or(ALL, kind),
            Some(_) => 0,
        },
        Type::Address => ALL,
        _ => 0,
    };
    match op {
        Op::Put(items, _, a, _) => match f.op(items) {
            Op::Part(Part::Items, list) if is_new(list) => 0,
            _ => kind(f.ty(a)),
        },
        Op::SetLength(list, _) => of(list),
        Op::Runtime(Routine::Keep | Routine::Drop, _) => 0,
        Op::Runtime(which, args) if !which.only_computes() && !which.only_reads() => {
            f.list(args).iter().fold(0, |all, &arg| all | of(arg))
        }
        _ => 0,
    }
}

fn is_made_here(f: &Function, list: Val) -> bool {
    matches!(f.op(list), Op::Runtime(Routine::ListNew | Routine::ListZeros, _))
}

impl Lists {
    /// Takes each function with all of its checks, and as it is translated. The wide version can
    /// reach code that the fast one never runs.
    pub fn new(program: &typhon_lower::Program, functions: &[(u32, &Function, &Function)]) -> Lists {
        let (layouts, count) = (program.layouts(), program.signatures.len());
        let mut lists = Lists { changes: vec![ALL; count], reads: vec![vec![]; count], copies: vec![] };
        if program.ends {
            return lists;
        }
        for &(number, whole, f) in functions {
            let ops = whole.all_blocks().flat_map(|b| whole.body(b)).map(|v| whole.op(v));
            let own = ops.fold(0, |all, op| all | changes(whole, op, layouts, |list| is_made_here(whole, list)));
            lists.changes[number as usize] = own;
            if f.ops.len() <= MOST_OPS && !program.recursive[number as usize] {
                let params = f.params(Block(0)).enumerate();
                let reads = params.filter(|&(_, param)| only_reads(f, param, layouts)).map(|(index, _)| index);
                lists.reads[number as usize] = reads.collect();
            }
        }
        // A function also does whatever the functions do that it calls.
        loop {
            let mut is_done = true;
            let hooks = program.hooks.iter().fold(0, |all, hook| all | lists.changes[hook.function as usize]);
            for &(number, f, _) in functions {
                let called = f.all_blocks().flat_map(|b| f.body(b)).fold(0, |all, v| match f.op(v) {
                    Op::Call(callee, _) | Op::Wide(callee, ..) => all | lists.changes[callee as usize],
                    Op::Runtime(which, _) if which.asks() => all | hooks,
                    _ => all,
                });
                let known = &mut lists.changes[number as usize];
                is_done &= *known | called == *known;
                *known |= called;
            }
            if is_done {
                return lists;
            }
        }
    }
}

/// Whether a function reads the items of a list in a loop, and does nothing else with them.
fn only_reads(f: &Function, list: Val, layouts: &[Layout]) -> bool {
    if item_of(f, list, layouts).is_none_or(|item| item == Type::Bool) {
        return false;
    }
    let is_items = |v: Val| f.op(v) == Op::Part(Part::Items, list);
    let mut is_read = false;
    for block in f.all_blocks() {
        for v in f.body(block) {
            match f.op(v) {
                Op::At(items, _, Slot::WHOLE) if is_items(items) => is_read |= f.depth(block) > 0,
                op => {
                    let mut has_items = false;
                    f.uses(op, |used| has_items |= is_items(used));
                    if has_items {
                        return false;
                    }
                }
            }
        }
        let end = f.block(block).end;
        if end.targets().any(|to| f.list(to.args).iter().any(|&arg| is_items(arg))) || matches!(end, End::Open) {
            return false;
        }
    }
    is_read
}

/// The blocks that can run between two others, including both. Every way to the last one goes
/// through the first one.
fn between(f: &Function, first: Block, last: Block) -> Option<Vec<Block>> {
    let mut found = vec![last];
    let mut next = 0;
    while let Some(&block) = found.get(next) {
        next += 1;
        if block == first {
            continue;
        }
        let leads_here = |from: &Block| f.block(*from).end.targets().any(|to| to.block == block);
        let more: Vec<Block> = f.all_blocks().filter(|from| leads_here(from) && !found.contains(from)).collect();
        found.extend(more);
        if found.len() > MOST_BLOCKS {
            return None;
        }
    }
    Some(found)
}

/// A list that a function makes and then reads in a loop.
pub struct Made {
    pub list: Val,
    item: Type,
    items: Vec<Val>,
    /// The operations that read it while it can't have changed.
    reads: Vec<Val>,
}

pub fn made(program: &typhon_lower::Program, lists: &Lists, f: &Function, live: &[bool]) -> Vec<Made> {
    let mut found: Vec<Made> = vec![];
    let mut others: Vec<(Val, Block)> = vec![];
    for block in f.all_blocks().filter(|&block| f.depth(block) > 0) {
        for v in f.body(block).filter(|v| live[v.0 as usize]) {
            let list = match f.op(v) {
                Op::At(items, _, Slot::WHOLE) if let Op::Part(Part::Items, list) = f.op(items) => list,
                Op::Part(Part::Length, list) => list,
                _ => continue,
            };
            if !is_made_here(f, list) || f.home(list) == block || others.contains(&(list, block)) {
                continue;
            }
            let known = found.iter().position(|made| made.list == list);
            // The answer for one place in a block holds for the whole block, because `contents`
            // looks at all of it.
            let is_known = known.is_some_and(|at| found[at].reads.iter().any(|&read| f.home(read) == block));
            if !is_known {
                let Some((item, items)) = contents(program, lists, f, list, v) else {
                    others.push((list, block));
                    continue;
                };
                if known.is_none() {
                    found.push(Made { list, item, items, reads: vec![] });
                }
            }
            let at = known.unwrap_or(found.len() - 1);
            found[at].reads.push(v);
        }
    }
    found
}

/// The items of a list, if nothing can have changed it when the operation `now` runs.
fn contents(
    program: &typhon_lower::Program,
    lists: &Lists,
    f: &Function,
    list: Val,
    now: Val,
) -> Option<(Type, Vec<Val>)> {
    let layouts = program.layouts();
    let Op::Runtime(Routine::ListNew, args) = f.op(list) else { return None };
    let Op::Int(count @ 1..=MOST_ITEMS) = f.op(f.list(args)[1]) else { return None };
    let item = item_of(f, list, layouts).filter(|item| *item != Type::Bool)?;
    let is_other = |other: Val| other != list && is_made_here(f, other);
    let mut items = vec![None; count as usize];
    let (first, last) = (f.home(list), f.home(now));
    // In the first block, only what comes after the list counts. If it is also the last one, the
    // search ends at `now`.
    let matters = |v: &Val| (f.home(*v) != first || v.0 > list.0) && (first != last || v.0 < now.0);
    for v in between(f, first, last)?.into_iter().flat_map(|b| f.body(b)).filter(matters) {
        let changes = match f.op(v) {
            Op::Put(place, index, a, Slot::WHOLE) if f.op(place) == Op::Part(Part::Items, list) => {
                let Op::Int(index) = f.op(index) else { return None };
                let item = items.get_mut(usize::try_from(index).ok()?)?;
                if item.is_some() || f.home(v) != first {
                    return None;
                }
                *item = Some(a);
                0
            }
            Op::Call(callee, _) | Op::Wide(callee, ..) => lists.changes[callee as usize],
            Op::Runtime(which, _) if which.asks() && !program.hooks.is_empty() => ALL,
            op => changes(f, op, layouts, is_other),
        };
        if changes & kind(item) != 0 {
            return None;
        }
    }
    Some((item, items.into_iter().collect::<Option<Vec<Val>>>()?))
}

impl Translator<'_, '_> {
    /// The function to call here, and the arguments that it takes in addition.
    pub fn callee(&mut self, callee: u32, args: &[Val]) -> (String, Vec<Val>) {
        let plain = (format!("f{callee}"), vec![]);
        if self.is_wide() || self.known.is_some() || self.f.depth(self.f.home(self.now)) == 0 {
            return plain;
        }
        let lists = &self.constants.lists;
        // The function can get the same list from somewhere else, and change it there.
        let stays = |item: Type| lists.changes[callee as usize] & kind(item) == 0;
        let known = |param: usize| {
            let found = contents(self.program, lists, self.f, args[param], self.now)?;
            stays(found.0).then_some((param, found))
        };
        let Some((param, (item, items))) = lists.reads[callee as usize].iter().find_map(|&param| known(param)) else {
            return plain;
        };
        let known = Known { function: callee, param, item, count: items.len() };
        let copies = &mut self.constants.lists.copies;
        let number = copies.iter().position(|copy| *copy == known).unwrap_or_else(|| {
            copies.push(known);
            copies.len() - 1
        });
        (format!("k{number}"), items)
    }

    /// The parameters that a copy has in addition.
    pub fn known_params(&self) -> Vec<String> {
        let Some((_, known)) = &self.known else { return vec![] };
        (0..known.count).map(|index| format!("{} %item{index}", name(known.item))).collect()
    }

    /// The arrays for the items. A copy fills its own right away.
    pub fn write_known(&mut self, text: &mut String) {
        for made in &self.made {
            let _ = writeln!(text, "  %items{} = alloca [{} x i64]", made.list.0, made.items.len());
        }
        let Some((_, known)) = self.known.clone() else { return };
        let _ = writeln!(text, "  %items = alloca [{} x i64]", known.count);
        for index in 0..known.count {
            *text += &self.fill("%items", index, known.item, &format!("%item{index}"));
        }
    }

    fn fill(&mut self, array: &str, index: usize, item: Type, value: &str) -> String {
        let (place, note) = (self.new_label("place"), self.constants.memory_note(place::items(item)));
        format!(
            "  %{place} = getelementptr inbounds i64, ptr {array}, i64 {index}\n  \
             store {} {value}, ptr %{place}, !tbaa !{note}\n",
            name(item)
        )
    }

    /// Fills the arrays for the lists that are made in this block, at its end.
    pub fn fill_made(&mut self, block: Block) {
        let is_here = |made: &&Made| self.f.home(made.list) == block;
        let here: Vec<_> = self.made.iter().filter(is_here).map(|m| (m.list, m.item, m.items.clone())).collect();
        for (list, item, items) in here {
            for (index, &value) in items.iter().enumerate() {
                let value = self.get(value);
                let code = self.fill(&format!("%items{}", list.0), index, item, &value);
                self.out += &code;
            }
        }
    }

    /// The array with the items of a list that this function made, if this operation may read them
    /// there.
    pub fn made_items(&self, v: Val) -> Option<String> {
        let made = self.made.iter().find(|made| made.reads.contains(&v))?;
        Some(format!("%items{}", made.list.0))
    }

    /// What is known about a part of a list.
    pub fn known_part(&self, v: Val, part: Part, list: Val) -> Option<String> {
        if let (Part::Length, Some(made)) = (part, self.made.iter().find(|made| made.reads.contains(&v))) {
            return Some(made.items.len().to_string());
        }
        let (_, known) = self.known.as_ref()?;
        let is_it = self.f.params(Block(0)).nth(known.param) == Some(list);
        match part {
            Part::Length if is_it => Some(known.count.to_string()),
            Part::Items if is_it => Some("%items".into()),
            _ => None,
        }
    }
}

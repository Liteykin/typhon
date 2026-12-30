//! Lists that never leave the function that makes them.
//!
//! A loop over a tuple needs its parts in a row, so the function makes a list for it. If the
//! function only ever looks at that list, nobody can tell where it is. So its items are in the frame
//! of the function, and there is no object. LLVM knows this memory well: it does short loops over it
//! all at once, and keeps the items in registers.
//!
//! That works for lists of a few items that aren't objects. The wide version of the function
//! has a real list, which gets the items where the fast version leaves.

use crate::function::Translator;
use std::fmt::Write;
use typhon_ir::{Function, Layout, Op, Part, Routine, Type, Val, layout};

/// How much memory one of them can take, and all of a function together.
const MOST_BYTES: usize = 512;
const MOST_IN_ALL: usize = 2048;

pub struct Here {
    pub list: Val,
    shape: u16,
    count: usize,
    bytes: usize,
}

/// How much memory an item takes in a list, if there is no object in it.
fn size_of_item(list: Type, layouts: &[Layout]) -> Option<usize> {
    let Type::Ref(shape) = list else { return None };
    let (Layout::List(item) | Layout::Row(item)) = layouts[shape.0 as usize] else { return None };
    let mut parts = vec![];
    layout::parts(layouts, item, &mut parts);
    let is_plain = parts.iter().all(|ty| matches!(ty, Type::Int | Type::Float | Type::Bool | Type::Byte));
    let is_small = matches!(item, Type::Bool | Type::Byte);
    is_plain.then_some(if is_small { 1 } else { 8 * parts.len() })
}

/// Finds these lists.
pub fn here(f: &Function, live: &[bool], layouts: &[Layout]) -> Vec<Here> {
    let mut found: Vec<Here> = vec![];
    for v in f.all_blocks().flat_map(|block| f.body(block)).filter(|v| live[v.0 as usize]) {
        if let Op::Runtime(Routine::ListNew, args) = f.op(v)
            && let Op::Int(count @ 1..) = f.op(f.list(args)[1])
            && count <= MOST_BYTES as i64
            && let (Type::Ref(shape), Some(size)) = (f.ty(v), size_of_item(f.ty(v), layouts))
        {
            found.push(Here { list: v, shape: shape.0, count: count as usize, bytes: count as usize * size });
        }
    }
    found.retain(|here| (1..=MOST_BYTES).contains(&here.bytes));
    if found.is_empty() {
        return found;
    }
    // The list that a value is, or where the items of that list are.
    let mut whose: Vec<Option<Val>> = vec![None; f.ops.len()];
    found.iter().for_each(|here| whose[here.list.0 as usize] = Some(here.list));
    let mut leaves: Vec<Val> = vec![];
    for block in f.all_blocks() {
        for v in f.body(block).filter(|v| live[v.0 as usize]) {
            let is_list = |v: Val| whose[v.0 as usize] == Some(v);
            let looks = match f.op(v) {
                Op::Part(Part::Items, list) if is_list(list) => {
                    whose[v.0 as usize] = Some(list);
                    continue;
                }
                Op::Part(..) | Op::Failed(_) | Op::Runtime(Routine::Drop, _) | Op::At(..) => true,
                Op::Put(_, _, a, _) => whose[a.0 as usize].is_none(),
                _ => false,
            };
            if !looks {
                f.uses(f.op(v), |used| leaves.extend(whose[used.0 as usize]));
            }
        }
        let end = f.block(block).end;
        leaves.extend(end.targets().flat_map(|to| f.list(to.args)).filter_map(|v| whose[v.0 as usize]));
        if let typhon_ir::End::Return(Some(v)) = end {
            leaves.extend(whose[v.0 as usize]);
        }
    }
    let mut all = 0;
    found.retain(|here| {
        let stays = !leaves.contains(&here.list) && all + here.bytes <= MOST_IN_ALL;
        all += if stays { here.bytes } else { 0 };
        stays
    });
    found
}

impl Translator<'_, '_> {
    /// The memory for these lists, at the start of the function.
    pub fn write_here(&self, text: &mut String) {
        for here in &self.here {
            let _ = writeln!(text, "  %here{} = alloca [{} x i8], align 16", here.list.0, here.bytes);
        }
    }

    pub fn find_here(&self, list: Val) -> Option<&Here> {
        self.here.iter().find(|here| here.list == list)
    }

    /// Whether this was an operation of such a list, for which there is little to do.
    pub fn do_here(&mut self, v: Val) -> bool {
        let list = match self.f.op(v) {
            Op::Runtime(Routine::ListNew, _) => v,
            Op::Part(_, list) | Op::Failed(list) => list,
            Op::Runtime(Routine::Drop, args) => self.f.list(args)[0],
            _ => return false,
        };
        let Some(here) = self.find_here(list) else { return false };
        let value = match self.f.op(v) {
            Op::Part(Part::Items, _) => format!("%here{}", list.0),
            Op::Part(..) => here.count.to_string(),
            Op::Failed(_) => String::from("false"),
            _ => return true,
        };
        self.same(v, &value);
        true
    }

    /// Makes real lists of those that the wide version needs. Returns the names of these lists,
    /// and of the places where their items are, as it can need those too.
    pub fn make_real(&mut self, needs: &[Val], code: &mut String) -> Vec<(Val, String)> {
        let list_of = |v: Val| match self.f.op(v) {
            Op::Part(Part::Items, list) => list,
            _ => v,
        };
        let lists: Vec<Val> = self.here.iter().map(|here| here.list).collect();
        let mut all = vec![];
        for list in lists {
            let wanted: Vec<Val> = needs.iter().copied().filter(|&v| list_of(v) == list).collect();
            if wanted.is_empty() {
                continue;
            }
            let name = self.new_label("real");
            let here = self.find_here(list).expect("it is one of them");
            let (number, shape, count, bytes) = (list.0, here.shape, here.count, here.bytes);
            let at = layout::PARTS[Part::Items as usize];
            let _ = writeln!(
                code,
                "  %{name} = call ptr @typhon_ListNew(ptr @typhon_context, i64 {shape}, i64 {count})\n  \
                 %{name}at = getelementptr inbounds i8, ptr %{name}, i64 {at}\n  \
                 %{name}to = load ptr, ptr %{name}at\n  \
                 call void @llvm.memcpy.p0.p0.i64(ptr %{name}to, ptr %here{number}, i64 {bytes}, i1 false)"
            );
            all.extend(wanted.iter().map(|&v| (v, if v == list { format!("%{name}") } else { format!("%{name}to") })));
        }
        all
    }
}

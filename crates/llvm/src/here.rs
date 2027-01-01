//! Lists that never leave the function that makes them.
//!
//! A loop over a tuple needs its parts in a row, so the function makes a list for it. If the
//! function only reads it or appends a bounded number of items, the items can stay in the frame
//! of the function, and there is no object. LLVM knows this memory well: it does short loops over it
//! all at once, and keeps the items in registers.
//!
//! That works for lists of a few items that aren't objects. The wide version of the function
//! has a real list, which gets the items where the fast version leaves.

use crate::function::Translator;
use crate::module::RUNTIME;
use std::fmt::Write;
use typhon_ir::{Binary, Function, Layout, Op, Part, Routine, Type, Val, layout};

/// How much memory one of them can take, and all of a function together.
const MOST_BYTES: usize = 512;
const MOST_IN_ALL: usize = 2048;

#[derive(Clone, Copy)]
pub struct Here {
    pub list: Val,
    shape: u16,
    initial: usize,
    capacity: usize,
    item_size: usize,
}

impl Here {
    fn grows(self) -> bool {
        self.initial < self.capacity
    }

    fn bytes(self) -> usize {
        self.capacity * self.item_size
    }

    /// A loop can only append once per list if it also makes the list on each iteration.
    fn append(&mut self, f: &Function, v: Val, length: Val) -> bool {
        let (here, made) = (f.home(v), f.home(self.list));
        if f.loops.iter().any(|l| (l.header..l.end).contains(&here) && !(l.header..l.end).contains(&made)) {
            return false;
        }
        let Op::Binary(Binary::Add | Binary::CheckedAdd, base, one) = f.op(length) else { return false };
        if f.op(one) != Op::Int(1)
            || !(f.op(base) == Op::Part(Part::Length, self.list) || f.op(base) == Op::Int(self.initial as i64))
        {
            return false;
        }
        self.capacity += 1;
        true
    }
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
        if let Op::Runtime(Routine::ListNew | Routine::ListZeros, args) = f.op(v)
            && let Op::Int(count @ 0..) = f.op(f.list(args)[1])
            && count <= MOST_BYTES as i64
            && let (Type::Ref(shape), Some(size)) = (f.ty(v), size_of_item(f.ty(v), layouts))
        {
            found.push(Here {
                list: v,
                shape: shape.0,
                initial: count as usize,
                capacity: count as usize,
                item_size: size,
            });
        }
    }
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
                Op::SetLength(list, length) if is_list(list) => {
                    found.iter_mut().find(|h| h.list == list).is_some_and(|h| h.append(f, v, length))
                }
                Op::Runtime(Routine::ListGrow, _) => true,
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
        let bytes = here.bytes();
        let stays = (1..=MOST_BYTES).contains(&bytes) && !leaves.contains(&here.list) && all + bytes <= MOST_IN_ALL;
        all += if stays { bytes } else { 0 };
        stays
    });
    found
}

impl Translator<'_, '_> {
    /// The memory for these lists, at the start of the function.
    pub fn write_here(&self, text: &mut String) {
        for here in &self.here {
            let _ = writeln!(text, "  %here{} = alloca [{} x i8], align 16", here.list.0, here.bytes());
            if here.grows() {
                let _ = writeln!(text, "  %herelen{} = alloca i64, align 8", here.list.0);
            }
        }
    }

    pub fn find_here(&self, list: Val) -> Option<&Here> {
        self.here.iter().find(|here| here.list == list)
    }

    /// Whether this was an operation of such a list, for which there is little to do.
    pub fn do_here(&mut self, v: Val) -> bool {
        let list = match self.f.op(v) {
            Op::Runtime(Routine::ListNew | Routine::ListZeros, _) => v,
            Op::Part(_, list) | Op::SetLength(list, _) => list,
            Op::Failed(of) => match self.f.op(of) {
                Op::Runtime(Routine::ListGrow, args) => self.f.list(args)[0],
                _ => of,
            },
            Op::Runtime(Routine::Drop | Routine::ListGrow, args) => self.f.list(args)[0],
            _ => return false,
        };
        let Some(&here) = self.find_here(list) else { return false };
        let value = match self.f.op(v) {
            Op::Runtime(Routine::ListZeros, _) => {
                let bytes = here.initial * here.item_size;
                if bytes > 0 {
                    self.line(format_args!(
                        "call void @llvm.memset.p0.i64(ptr %here{}, i8 0, i64 {bytes}, i1 false)",
                        list.0
                    ));
                }
                if here.grows() {
                    self.line(format_args!("store i64 {}, ptr %herelen{}", here.initial, list.0));
                }
                return true;
            }
            Op::Runtime(Routine::ListNew, _) if here.grows() => {
                self.line(format_args!("store i64 {}, ptr %herelen{}", here.initial, list.0));
                return true;
            }
            Op::SetLength(_, length) => {
                let length = self.get(length);
                self.line(format_args!("store i64 {length}, ptr %herelen{}", list.0));
                return true;
            }
            Op::Part(Part::Items, _) => format!("%here{}", list.0),
            Op::Part(Part::Length, _) if here.grows() => {
                self.line(format_args!("%v{} = load i64, ptr %herelen{}", v.0, list.0));
                return true;
            }
            Op::Part(..) => here.capacity.to_string(),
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
            let (number, shape) = (list.0, here.shape);
            let (count, bytes) = if here.grows() {
                let _ = writeln!(code, "  %{name}len = load i64, ptr %herelen{number}");
                let _ = writeln!(code, "  %{name}size = mul i64 %{name}len, {}", here.item_size);
                (format!("%{name}len"), format!("%{name}size"))
            } else {
                (here.initial.to_string(), here.bytes().to_string())
            };
            let at = layout::PARTS[Part::Items as usize];
            let _ = writeln!(
                code,
                "  %{name} = call {RUNTIME}ptr @typhon_ListNew(ptr @typhon_context, i64 {shape}, i64 {count})\n  \
                 %{name}at = getelementptr inbounds i8, ptr %{name}, i64 {at}\n  \
                 %{name}to = load ptr, ptr %{name}at\n  \
                 call void @llvm.memcpy.p0.p0.i64(ptr %{name}to, ptr %here{number}, i64 {bytes}, i1 false)"
            );
            all.extend(wanted.iter().map(|&v| (v, if v == list { format!("%{name}") } else { format!("%{name}to") })));
        }
        all
    }
}

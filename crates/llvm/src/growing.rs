//! Texts that a loop makes longer.
//!
//! Adding a character to a text changes its size and its length. In memory, each round would have
//! to wait until the last one has written them. So while such a text goes around in a loop, its
//! size, its length and its room are values next to its address. They are only written back where
//! other code could read them, or where there is no room left.
//!
//! The length is stored as the difference between the size and the length. Adding ASCII doesn't
//! change it, so there is only one number to count.

use crate::function::Translator;
use crate::trial::Trial;
use std::fmt::Write;
use typhon_ir::{Block, Function, Op, Part, Routine, Type, Val, layout, place};

/// The names of what is known about a text besides its address, all of them `i64`.
#[derive(Clone)]
pub struct Known {
    pub size: String,
    /// How many more bytes than characters there are.
    pub extra: String,
    pub room: String,
}

/// The texts that loops make longer.
#[derive(Default)]
pub struct Growing {
    /// Whether each value is such a text.
    texts: Vec<bool>,
    /// Whether each of them never gets another owner in this function. A text that comes in with
    /// several owners is treated as if it had no room, so the loop doesn't have to test its owners
    /// each time.
    ours: Vec<bool>,
}

impl Growing {
    pub fn has(&self, v: Val) -> bool {
        self.texts.get(v.0 as usize) == Some(&true)
    }

    pub fn is_ours(&self, v: Val) -> bool {
        self.ours.get(v.0 as usize) == Some(&true)
    }
}

impl Known {
    /// The names for a text that grows, which follow from its own name.
    pub fn of(v: Val) -> Known {
        let name = |what: &str| format!("%v{}{what}", v.0);
        Known { size: name("size"), extra: name("extra"), room: name("room") }
    }

    pub fn all(&self) -> [(&'static str, &str); 3] {
        [("size", &self.size), ("extra", &self.extra), ("room", &self.room)]
    }
}

fn grows(f: &Function, v: Val) -> Option<Val> {
    match f.op(v) {
        Op::Runtime(Routine::TextAdd | Routine::TextPush, args) => Some(f.list(args)[0]),
        _ => None,
    }
}

/// Whether an operation could give one of these texts another owner.
fn gives_owner(f: &Function, op: Op, texts: &[Val]) -> bool {
    let mut is_used = false;
    f.uses(op, |used| is_used |= texts.contains(&used));
    is_used
        && match op {
            Op::Part(..) | Op::Failed(_) | Op::Compare(..) | Op::Runtime(Routine::Drop | Routine::TextPush, _) => false,
            // If the first one is empty, the second one is the result.
            Op::Runtime(Routine::TextAdd, args) => texts.contains(&f.list(args)[1]),
            Op::Runtime(which, _) => !which.only_reads(),
            _ => true,
        }
}

/// Finds the texts that are worth it: those that come back to the start of a loop with something
/// added to them.
pub fn growing(f: &Function, live: &[bool], trials: &[Trial]) -> Growing {
    let mut found = Growing { texts: vec![false; f.ops.len()], ours: vec![true; f.ops.len()] };
    let adds: Vec<Val> =
        f.all_blocks().flat_map(|b| f.body(b)).filter(|&v| live[v.0 as usize] && grows(f, v).is_some()).collect();
    if adds.is_empty() {
        return found;
    }
    for l in &f.loops {
        for param in f.params(l.header).filter(|p| f.ty(*p) == Type::Text && live[p.0 as usize]) {
            let mut all = vec![param];
            let mut next = 0;
            while let Some(&v) = all.get(next) {
                next += 1;
                let mut add = |new: Val| {
                    if live[new.0 as usize] && !all.contains(&new) {
                        all.push(new);
                    }
                };
                adds.iter().filter(|&&by| grows(f, by) == Some(v)).for_each(|&by| add(by));
                for to in f.all_blocks().flat_map(|block| f.block(block).end.targets()) {
                    let args = f.list(to.args).iter().zip(f.params(to.block));
                    args.filter(|(arg, _)| **arg == v).for_each(|(_, param)| add(param));
                }
            }
            let is_inside = |v: Val| (l.header..l.end).contains(&f.home(v));
            // The copy of a loop has other names for all of its values.
            let is_simple = |v: &Val| {
                let home = f.home(*v);
                f.op(*v) != Op::Param || trials.iter().all(|trial| !trial.has(home) && trial.done != home)
            };
            if all.iter().any(|&v| grows(f, v).is_some() && is_inside(v)) && all.iter().all(is_simple) {
                all.iter().for_each(|v| found.texts[v.0 as usize] = true);
                let mut ops = f.all_blocks().flat_map(|b| f.body(b)).filter(|v| live[v.0 as usize]);
                if ops.any(|v| gives_owner(f, f.op(v), &all)) {
                    all.iter().for_each(|v| found.ours[v.0 as usize] = false);
                }
            }
        }
    }
    found
}

impl Translator<'_, '_> {
    pub fn is_growing(&self, v: Val) -> bool {
        self.growing.has(v)
    }

    /// What is known about a text at this point. With `is_ours`, the text has no room if it has
    /// another owner.
    pub fn look_at(&mut self, text: Val, is_ours: bool) -> Known {
        if self.is_growing(text) {
            return Known::of(text);
        }
        if let Op::Text(known) = self.f.op(text) {
            let known = &self.f.texts[known as usize];
            let size = known.len().to_string();
            let extra = (known.len() - known.chars().count()).to_string();
            return Known { room: size.clone(), size, extra };
        }
        let address = self.get(text);
        self.load_known(&address, is_ours)
    }

    pub fn load_known(&mut self, text: &str, is_ours: bool) -> Known {
        let [header, sizes, note] =
            [place::HEADER, place::SIZES, Part::Length as u32].map(|place| self.constants.memory_note(place));
        let [some, after] = ["some", "after"].map(|label| self.new_label(label));
        let before = self.label.clone();
        // The text is `None` if adding to it has failed.
        let is_none = self.value(format_args!("icmp eq ptr {text}, null"));
        self.line(format_args!("br i1 {is_none}, label %{after}, label %{some}"));
        self.start(some.clone());
        let [size, room, length] =
            [layout::SIZE, layout::ROOM, layout::PARTS[Part::Length as usize]].map(|at| self.field(text, at));
        let size = self.value(format_args!("load i32, ptr {size}, !tbaa !{sizes}"));
        let room = self.value(format_args!("load i32, ptr {room}, !tbaa !{sizes}"));
        let length = self.value(format_args!("load i64, ptr {length}, !tbaa !{note}"));
        let [size, mut room] = [size, room].map(|size| self.value(format_args!("zext i32 {size} to i64")));
        let extra = self.value(format_args!("sub i64 {size}, {length}"));
        if is_ours {
            let owners = self.value(format_args!("load i64, ptr {text}, !tbaa !{header}"));
            let is_only = self.value(format_args!("icmp eq i64 {owners}, 1"));
            room = self.value(format_args!("select i1 {is_only}, i64 {room}, i64 {size}"));
        }
        self.line(format_args!("br label %{after}"));
        self.start(after);
        let [size, room, extra] =
            [size, room, extra].map(|value| self.value(format_args!("phi i64 [ 0, %{before} ], [ {value}, %{some} ]")));
        Known { size, extra, room }
    }

    /// Gives the values that are known about the result of an operation their usual names.
    pub fn note_known(&mut self, v: Val, known: &Known) {
        for (what, value) in known.all() {
            self.line(format_args!("%v{}{what} = add i64 {value}, 0", v.0));
        }
    }

    /// The number of characters of a growing text.
    pub fn growing_length(&mut self, v: Val, text: Val) {
        let known = Known::of(text);
        self.line(format_args!("%v{} = sub nuw nsw i64 {}, {}", v.0, known.size, known.extra));
    }

    /// Writes back what has changed about a text, before other code can look at it. If the text has
    /// another owner, nothing has changed since then.
    pub fn write_back(&mut self, v: Val) {
        let (mut code, label) = (String::new(), self.new_label("known"));
        self.write_back_to(v, &label, &mut code);
        self.out += &code;
        self.label = label;
    }

    /// The same as code that ends with a label.
    pub fn write_back_to(&mut self, v: Val, after: &str, code: &mut String) {
        let [header, sizes, note] =
            [place::HEADER, place::SIZES, Part::Length as u32].map(|place| self.constants.memory_note(place));
        let (text, known, n) = (self.get(v), Known::of(v), self.new_label("w"));
        let (size, length) = (layout::SIZE, layout::PARTS[Part::Length as usize]);
        let _ = write!(
            code,
            "  %{n}n = icmp eq ptr {text}, null\n  \
             br i1 %{n}n, label %{after}, label %{n}some\n\
             {n}some:\n  \
             %{n}h = load i64, ptr {text}, !tbaa !{header}\n  \
             %{n}o = icmp eq i64 %{n}h, 1\n  \
             br i1 %{n}o, label %{n}own, label %{after}\n\
             {n}own:\n  \
             %{n}s = getelementptr inbounds i8, ptr {text}, i64 {size}\n  \
             %{n}b = trunc i64 {0} to i32\n  \
             store i32 %{n}b, ptr %{n}s, !tbaa !{sizes}\n  \
             %{n}l = getelementptr inbounds i8, ptr {text}, i64 {length}\n  \
             %{n}c = sub i64 {0}, {1}\n  \
             store i64 %{n}c, ptr %{n}l, !tbaa !{note}\n  \
             br label %{after}\n\
             {after}:\n",
            known.size, known.extra
        );
    }

    /// Writes back all growing texts that an operation uses, except for one that it makes longer.
    pub fn write_back_for(&mut self, v: Val) {
        let (f, mut all) = (self.f, vec![]);
        let op = f.op(v);
        // A text that is released isn't read, unless it has another owner.
        if matches!(op, Op::Runtime(Routine::Drop, _) | Op::Part(Part::Length, _) | Op::Failed(_)) {
            return;
        }
        let mut grown = grows(f, v);
        f.uses(op, |used| {
            if grown == Some(used) {
                grown = None;
            } else if self.is_growing(used) && !all.contains(&used) {
                all.push(used);
            }
        });
        all.into_iter().for_each(|used| self.write_back(used));
    }

    /// Notes what is known about texts that start to grow after a jump from this block.
    pub fn enter(&mut self, block: Block) {
        let f = self.f;
        for to in f.block(block).end.targets() {
            for (index, param) in f.params(to.block).enumerate() {
                let arg = f.list(to.args)[index];
                if self.is_growing(param) && !self.entered.iter().any(|known| (known.0, known.1) == (block, arg)) {
                    let known = self.look_at(arg, self.growing.is_ours(param));
                    self.entered.push((block, arg, known));
                }
            }
        }
    }

    /// The parameters that a growing text has besides its address.
    pub fn more_phis(&self, text: &mut String, param: Val, from: &[(Block, Val, String)]) {
        let all: Vec<(Known, &str)> = from
            .iter()
            .map(|(block, arg, label)| {
                let known = self.entered.iter().find(|known| (known.0, known.1) == (*block, *arg));
                (known.expect("every way in was noted").2.clone(), &**label)
            })
            .collect();
        for (index, (what, _)) in Known::of(param).all().into_iter().enumerate() {
            let from: Vec<String> =
                all.iter().map(|(known, label)| format!("[ {}, %{label} ]", known.all()[index].1)).collect();
            let _ = writeln!(text, "  %v{}{what} = phi i64 {}", param.0, from.join(", "));
        }
    }
}

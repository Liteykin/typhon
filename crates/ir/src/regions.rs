//! Which objects of a program can be the same one, and where numbers can come from.
//!
//! Every object belongs to a region, and every place in memory to a cell: an attribute of the
//! objects of a region, the items of its lists, their length, a variable of the module, or a
//! parameter or the result of a function. When a value goes from one place to another, both become
//! the same region, together with everything inside of them. That is less exact than following each
//! value on its way, but it only looks at every operation once (Steensgaard, 1996), and the answer
//! holds at every point of the program.
//!
//! So two objects of different regions are never the same one, and only what an operation here
//! writes to a cell can be read from it. The latter depends on knowing what each routine of the
//! runtime does. Whatever isn't known belongs to a region of its own, [`ANYWHERE`], about which
//! nothing is claimed.

use crate::live::Edges;
use crate::{Block, End, Function, Hook, Layout, Op, Part, Routine, Slot, Type, Unary, Val};
use std::collections::HashMap;

/// The region of all objects that aren't tracked, and the cell of everything inside of them.
pub const ANYWHERE: u32 = 0;
/// The cell of operations that don't read or write anything that is tracked.
pub const NOWHERE: u32 = u32::MAX;

/// What a cell is for its region.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Key {
    /// The offset from the start of the object.
    Attribute(u32),
    Length,
    /// All items together. They are a region of their own, so that two lists can share it.
    Items,
    /// A part of each item, by its index.
    Item(u8),
}

/// A region or a cell.
#[derive(Default)]
struct Node {
    /// The node itself, unless it was joined with another one.
    parent: u32,
    /// The cells of a region.
    cells: Vec<(Key, u32)>,
    /// The region of the objects in a cell.
    inside: Option<u32>,
}

/// What a routine does with the objects that it gets.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Does {
    /// It writes nothing that a program reads, or only moves what is there already.
    Nothing,
    /// The list that it returns shares the items of its arguments, or one of its arguments gets the
    /// items of another one.
    Shares,
    /// It returns an object with the same attributes.
    Copies,
    /// It makes a new object, which the caller fills.
    Makes,
    /// It returns a new list of texts.
    Texts,
    /// It adds an entry to a dictionary or a set. The key is its int argument, and the value is
    /// zero.
    AddsInt,
    /// The same for any other key.
    Adds,
    Anything,
}

pub(crate) fn does(routine: Routine) -> Does {
    use Routine::*;
    match routine {
        Keep | Drop | KeepObject | Clean | FindCircles | NameOf | PrintObject | PrintLarge | Equal | InOrder
        | HashObject => Does::Nothing,
        ListGrow | ListLast | ListReverse | ListSort | ListSortBy | ListSum | ListHasInt | ListHasWord
        | ListHasFloat | ListHasObject | ListBecome | TextJoin | BytesText | BytesFault | BytesFind => Does::Nothing,
        MapFindInt | MapFindRaw | MapFindText | MapFindParts | MapFindObject | MapFindOther | MapFindWord
        | MapFindWords | MapTakeInt | MapTakeRaw | MapTakeText | MapTakeParts | MapTakeObject | MapTakeOther
        | MapTakeWord | MapTakeWords | MapTakeAny | MapTidy | MapReserve | MapClear | SetCompare => Does::Nothing,
        ListOpen | ListExtend | ListCopy | ListConcat | ListRepeat | ListSlice | ListReplace | ListClear | ListHide
        | ListShow | MapCopy | MapMerge | SetCombine | SetReduce => Does::Shares,
        ObjectCopy | ObjectDeepCopy => Does::Copies,
        New | NewEmpty | ListNew | ListZeros | MapNew => Does::Makes,
        TextSplit | TextSplitLast | TextLines => Does::Texts,
        MapPlaceInt => Does::AddsInt,
        MapPlaceRaw | MapPlaceText | MapPlaceParts | MapPlaceObject | MapPlaceWord | MapPlaceWords => Does::Adds,
        _ => Does::Anything,
    }
}

/// The cells of a function: for each operation the cell that it reads or writes, or that its value
/// comes from. A parameter comes from a cell too.
#[derive(Default)]
pub struct Cells {
    of: Vec<u32>,
    /// The regions of its objects, by the operation that they come from.
    objects: Vec<u32>,
}

impl Cells {
    /// The cell that an operation reads or writes, or that its value comes from, if it is tracked.
    pub fn cell(&self, v: Val) -> Option<u32> {
        Some(self.of[v.0 as usize]).filter(|&cell| cell != NOWHERE && cell != ANYWHERE)
    }

    fn object(&self, v: Val) -> u32 {
        self.objects[v.0 as usize]
    }

    /// The region of an object, if it is tracked.
    pub fn region(&self, v: Val) -> Option<u32> {
        Some(self.objects[v.0 as usize]).filter(|&region| region != NOWHERE && region != ANYWHERE)
    }
}

pub struct Regions {
    nodes: Vec<Node>,
    /// Pairs of nodes that are the same from now on, and whose contents still have to be joined.
    open: Vec<(u32, u32)>,
    params: Vec<Vec<u32>>,
    /// The result of each function, with its further parts.
    results: HashMap<(u32, u32), u32>,
    globals: Vec<u32>,
    /// The headers of regions with texts or other objects that are a part of the code.
    unknown: Vec<u32>,
}

/// Whether objects of this type have a region. Texts never change, so they need none.
fn has_region(ty: Type) -> bool {
    ty.is_ref() && ty != Type::Text
}

impl Regions {
    /// Goes through the functions of a program, given with their numbers. `params` has the number
    /// of parameters of every function, and `hooks` are those that the runtime calls.
    pub fn new(
        functions: &[(u32, &Function)],
        params: impl Iterator<Item = usize>,
        globals: usize,
        hooks: &[(Hook, u32)],
        layouts: &[Layout],
    ) -> (Regions, Vec<Cells>) {
        let mut all = Regions {
            nodes: vec![Node::default()],
            open: vec![],
            params: vec![],
            results: HashMap::new(),
            globals: vec![],
            unknown: vec![],
        };
        all.params = params.map(|count| (0..count).map(|_| all.add()).collect()).collect();
        all.globals = (0..globals).map(|_| all.add()).collect();
        for &(_, hook) in hooks {
            for index in 0..all.params[hook as usize].len() {
                all.join(all.params[hook as usize][index], ANYWHERE);
            }
        }
        let mut cells: Vec<Cells> = functions.iter().map(|&(number, f)| all.function(number, f, layouts)).collect();
        for cells in &mut cells {
            for node in cells.of.iter_mut().chain(&mut cells.objects).filter(|node| **node != NOWHERE) {
                *node = all.find(*node);
            }
        }
        (all, cells)
    }

    pub fn unknown(&self) -> impl Iterator<Item = u32> {
        self.unknown.iter().map(|&cell| self.find(cell)).chain([ANYWHERE])
    }

    pub fn count(&self) -> usize {
        self.nodes.len()
    }

    fn add(&mut self) -> u32 {
        let number = self.nodes.len() as u32;
        self.nodes.push(Node { parent: number, ..Node::default() });
        number
    }

    fn find(&self, mut node: u32) -> u32 {
        while self.nodes[node as usize].parent != node {
            node = self.nodes[node as usize].parent;
        }
        node
    }

    /// The same as `find`, but it also shortens the way for the next time.
    fn root(&mut self, node: u32) -> u32 {
        let root = self.find(node);
        let mut at = node;
        while at != root {
            at = std::mem::replace(&mut self.nodes[at as usize].parent, root);
        }
        root
    }

    fn cell(&mut self, region: u32, key: Key) -> u32 {
        let region = self.root(region);
        if region == ANYWHERE {
            return ANYWHERE;
        }
        if let Some(known) = self.nodes[region as usize].cells.iter().find(|cell| cell.0 == key) {
            return known.1;
        }
        let cell = self.add();
        self.nodes[region as usize].cells.push((key, cell));
        cell
    }

    fn item(&mut self, region: u32, part: u8) -> u32 {
        let items = self.cell(region, Key::Items);
        self.cell(items, Key::Item(part))
    }

    fn inside(&mut self, cell: u32) -> u32 {
        let cell = self.root(cell);
        if cell == ANYWHERE {
            return ANYWHERE;
        }
        if let Some(region) = self.nodes[cell as usize].inside {
            return region;
        }
        let region = self.add();
        self.nodes[cell as usize].inside = Some(region);
        region
    }

    /// Makes two regions or two cells the same, with everything inside of them.
    fn join(&mut self, a: u32, b: u32) {
        self.open.push((a, b));
        while let Some((a, b)) = self.open.pop() {
            let (a, b) = (self.root(a), self.root(b));
            if a == b {
                continue;
            }
            let size = |node: u32| self.nodes[node as usize].cells.len();
            let (to, from) = if a == ANYWHERE || b != ANYWHERE && size(a) >= size(b) { (a, b) } else { (b, a) };
            let old = std::mem::replace(&mut self.nodes[from as usize], Node { parent: to, ..Node::default() });
            for (key, cell) in old.cells {
                let same = self.cell(to, key);
                self.open.push((same, cell));
            }
            if let Some(region) = old.inside {
                match self.nodes[to as usize].inside {
                    _ if to == ANYWHERE => self.open.push((ANYWHERE, region)),
                    Some(other) => self.open.push((other, region)),
                    None => self.nodes[to as usize].inside = Some(region),
                }
            }
        }
    }

    /// The attributes of the objects in a region: their offsets and their cells.
    pub fn attributes_of(&self, region: u32) -> impl Iterator<Item = (u32, u32)> {
        self.nodes[self.find(region) as usize].cells.iter().filter_map(|&(key, cell)| match key {
            Key::Attribute(at) => Some((at, self.find(cell))),
            _ => None,
        })
    }

    /// The parts of the items in a region.
    pub fn items_of(&self, region: u32) -> impl Iterator<Item = (u8, u32)> {
        let items = self.known(region, Key::Items);
        let parts = items.into_iter().flat_map(|items| &self.nodes[items as usize].cells);
        parts.filter_map(|&(key, cell)| match key {
            Key::Item(part) => Some((part, self.find(cell))),
            _ => None,
        })
    }

    pub fn length_of(&self, region: u32) -> Option<u32> {
        self.known(region, Key::Length)
    }

    fn known(&self, region: u32, key: Key) -> Option<u32> {
        let cells = &self.nodes[self.find(region) as usize].cells;
        cells.iter().find(|cell| cell.0 == key).map(|cell| self.find(cell.1))
    }

    pub fn param(&self, function: u32, index: usize) -> u32 {
        self.find(self.params[function as usize][index])
    }

    pub fn result(&self, function: u32, part: u32) -> Option<u32> {
        self.results.get(&(function, part)).map(|&cell| self.find(cell))
    }

    pub fn global(&self, number: u32) -> u32 {
        self.find(self.globals[number as usize])
    }

    fn result_cell(&mut self, function: u32, part: u32) -> u32 {
        if let Some(&cell) = self.results.get(&(function, part)) {
            return cell;
        }
        let cell = self.add();
        self.results.insert((function, part), cell);
        cell
    }

    fn function(&mut self, number: u32, f: &Function, layouts: &[Layout]) -> Cells {
        let count = f.ops.len();
        let mut objects = vec![NOWHERE; count];
        for (index, _) in f.types.iter().enumerate().filter(|(_, ty)| has_region(**ty)) {
            objects[index] = self.add();
        }
        let mut cells = Cells { of: vec![NOWHERE; count], objects };
        for (index, param) in f.params(Block(0)).enumerate() {
            cells.of[param.0 as usize] = self.params[number as usize][index];
        }
        let edges = Edges::new(f);
        for block in f.all_blocks() {
            let params = f.params(block).enumerate().filter(|_| block.0 > 0);
            for (index, param) in params.filter(|(_, param)| has_region(f.ty(*param))) {
                for (_, args) in edges.of(block) {
                    self.join_values(f, &cells, param, f.list(args)[index]);
                }
            }
            for v in f.body(block) {
                self.op(f, &edges, &mut cells, v, layouts);
            }
            if let End::Return(Some(v)) = f.block(block).end {
                let cell = self.result_cell(number, 0);
                self.holds(f, &cells, cell, v);
            }
            for v in f.body(block) {
                if let Op::Give(part, a) = f.op(v) {
                    let cell = self.result_cell(number, part + 1);
                    cells.of[v.0 as usize] = cell;
                    self.holds(f, &cells, cell, a);
                }
            }
        }
        for v in (0..count as u32).map(Val).filter(|&v| f.ty(v).is_ref() && cells.of[v.0 as usize] != NOWHERE) {
            self.holds(f, &cells, cells.of[v.0 as usize], v);
        }
        cells
    }

    /// Joins two values of a function that can be the same object.
    fn join_values(&mut self, f: &Function, cells: &Cells, a: Val, b: Val) {
        match (has_region(f.ty(a)), has_region(f.ty(b))) {
            (true, true) => self.join(cells.object(a), cells.object(b)),
            (true, false) if f.ty(b) == Type::Text => self.has_others(cells.object(a)),
            _ => {}
        }
    }

    /// Notes that texts or objects that are a part of the code can be in a region. Only their
    /// headers are ever looked at.
    fn has_others(&mut self, region: u32) {
        let header = self.cell(region, Key::Attribute(0));
        self.unknown.push(header);
    }

    /// Notes that the object `v` can be in a cell.
    fn holds(&mut self, f: &Function, cells: &Cells, cell: u32, v: Val) {
        if has_region(f.ty(v)) {
            let inside = self.inside(cell);
            self.join(inside, cells.object(v));
        } else if f.ty(v) == Type::Text {
            let inside = self.inside(cell);
            self.has_others(inside);
        }
    }

    fn op(&mut self, f: &Function, edges: &Edges, cells: &mut Cells, v: Val, layouts: &[Layout]) {
        let (op, at) = (f.op(v), v.0 as usize);
        match op {
            Op::Unary(Unary::Known | Unary::Moved, a) => self.join_values(f, cells, v, a),
            Op::Select(_, a, b) => {
                self.join_values(f, cells, v, a);
                self.join_values(f, cells, v, b);
            }
            Op::Whole(_) => self.has_others(cells.object(v)),
            Op::Load(global) => cells.of[at] = self.globals[global as usize],
            Op::Store(global, a) => {
                cells.of[at] = self.globals[global as usize];
                self.holds(f, cells, cells.of[v.0 as usize], a);
            }
            Op::Call(callee, args) | Op::Wide(callee, args, _) => {
                for (index, &arg) in f.list(args).iter().enumerate() {
                    self.holds(f, cells, self.params[callee as usize][index], arg);
                }
                if f.ty(v) != Type::Nothing {
                    cells.of[at] = self.result_cell(callee, 0);
                }
            }
            Op::Extra(part) => {
                cells.of[at] = match giver(f, edges, v) {
                    Some(callee) => self.result_cell(callee, part + 1),
                    None => ANYWHERE,
                }
            }
            Op::Get(object, offset) | Op::Set(object, offset, _) => {
                cells.of[at] = self.cell(cells.object(object), Key::Attribute(offset));
                if let Op::Set(_, _, a) = op {
                    self.holds(f, cells, cells.of[v.0 as usize], a);
                }
            }
            Op::At(items, _, slot) | Op::Put(items, _, _, slot) => {
                // A table in the code can't change.
                let Op::Part(Part::Items, list) = f.op(items) else { return };
                let part = if slot == Slot::BYTE { 0 } else { slot.at };
                cells.of[at] = self.item(cells.object(list), part);
                if let Op::Put(_, _, a, _) = op {
                    self.holds(f, cells, cells.of[v.0 as usize], a);
                }
            }
            Op::Part(Part::Length, list) | Op::SetLength(list, _) if is_list(f.ty(list), layouts) => {
                cells.of[at] = self.cell(cells.object(list), Key::Length);
            }
            Op::Runtime(routine, args) => {
                let objects = || f.list(args).iter().copied().chain([v]).filter(|&a| has_region(f.ty(a)));
                let what = match does(routine) {
                    _ if f.asks && routine.asks() => Does::Anything,
                    _ if routine == Routine::MapPlaceObject && has_parts(f, f.list(args)[0], layouts) => Does::Anything,
                    what => what,
                };
                match what {
                    Does::Nothing | Does::Makes | Does::AddsInt => {}
                    Does::Texts => {
                        let item = self.item(cells.object(v), 0);
                        let texts = self.inside(item);
                        self.has_others(texts);
                    }
                    Does::Adds => {
                        if let Some(&key) = f.list(args).get(1).filter(|key| has_region(f.ty(**key))) {
                            let cell = self.item(cells.object(f.list(args)[0]), 0);
                            self.holds(f, cells, cell, key);
                        }
                    }
                    Does::Shares => {
                        let items: Vec<u32> =
                            objects().map(|object| self.cell(cells.object(object), Key::Items)).collect();
                        items.windows(2).for_each(|both| self.join(both[0], both[1]));
                        // [`crate::facts`] has to know the lengths of the lists afterwards.
                        for object in objects() {
                            self.cell(cells.object(object), Key::Length);
                        }
                    }
                    Does::Copies => self.join_values(f, cells, v, f.list(args)[0]),
                    Does::Anything => objects().for_each(|object| self.join(cells.object(object), ANYWHERE)),
                }
                if f.ty(v) != Type::Nothing && what == Does::Anything {
                    cells.of[at] = ANYWHERE;
                }
            }
            _ => {}
        }
    }
}

/// Whether the keys of a dictionary or a set have several parts. A routine that gets such a key as
/// an object takes it apart.
fn has_parts(f: &Function, map: Val, layouts: &[Layout]) -> bool {
    let Type::Ref(shape) = f.ty(map) else { return true };
    match layouts.get(shape.0 as usize) {
        Some(Layout::Dict(key, _) | Layout::Set(key)) => matches!(key, Type::Value(_)),
        _ => true,
    }
}

pub(crate) fn is_list(ty: Type, layouts: &[Layout]) -> bool {
    let Type::Ref(shape) = ty else { return false };
    matches!(layouts.get(shape.0 as usize), Some(Layout::List(_) | Layout::Row(_)))
}

/// The function whose further results an operation reads, or `None` if a routine gave them.
fn giver(f: &Function, edges: &Edges, v: Val) -> Option<u32> {
    let (mut block, mut end) = (f.home(v), v.0);
    loop {
        let first = f.block(block).first + f.block(block).params;
        for before in (first..end).rev().map(Val) {
            match f.op(before) {
                Op::Call(callee, _) | Op::Wide(callee, ..) => return Some(callee),
                Op::Runtime(Routine::TextPartition, _) => return None,
                _ => {}
            }
        }
        // Between the two, there can only be a test for an exception.
        let mut ways = edges.of(block);
        let (Some((from, _)), None) = (ways.next(), ways.next()) else {
            unreachable!("nothing gave %{} in {}", v.0, f.name)
        };
        block = from;
        end = f.blocks.get(block.0 as usize + 1).map_or(f.ops.len() as u32, |next| next.first);
    }
}

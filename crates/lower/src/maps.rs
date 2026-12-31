//! Dictionaries and sets. Both are lists of entries, and the runtime finds the place of a key.

use crate::build::{Builder, High, Mutations, What};
use crate::lists::{AT_ONCE, Source};
use crate::text::Piece;
use typhon_base::Span;
use typhon_check::Place as At;
use typhon_check::{DictMethod, SetMethod, Ty};
use typhon_ir::*;
use typhon_syntax::{Arg, BinaryOp, Builtin, CompareOp, Expr, ExprId, Gives, UnaryOp};

/// What a loop gets from each entry.
#[derive(Clone, Copy, PartialEq)]
pub enum Entry {
    Key,
    Value,
    /// Both, as a tuple of this type.
    Pair(Type),
}

/// The kinds of keys, in the order of the routines in [`KINDS`].
#[derive(Clone, Copy)]
enum Keys {
    Int,
    Raw,
    Text,
    Parts,
    Object,
}

/// What finds a key, what adds it if it isn't there, and what takes it out.
const KINDS: [[Routine; 3]; 5] = [
    [Routine::MapFindInt, Routine::MapPlaceInt, Routine::MapTakeInt],
    [Routine::MapFindRaw, Routine::MapPlaceRaw, Routine::MapTakeRaw],
    [Routine::MapFindText, Routine::MapPlaceText, Routine::MapTakeText],
    [Routine::MapFindParts, Routine::MapPlaceParts, Routine::MapTakeParts],
    [Routine::MapFindObject, Routine::MapPlaceObject, Routine::MapTakeObject],
];
const FIND: usize = 0;
const PLACE: usize = 1;
const TAKE: usize = 2;
/// How many ints a key can have and still be passed as those.
const MOST_PARTS: usize = 3;

/// What the operators of sets do, for [`Routine::SetCombine`] and [`Routine::SetReduce`].
const IN_BOTH: i64 = 0;
const ONLY_FIRST: i64 = 1;
const ONLY_ONE: i64 = 2;
/// Everything in either of them, which also works for dictionaries.
const IN_ANY: i64 = 3;
/// Exactly what a new set has. Only for [`Routine::SetReduce`].
const ONLY_SECOND: i64 = 3;
/// The same for [`Routine::SetCompare`].
const IS_PART: i64 = 0;
const IS_SMALLER_PART: i64 = 1;
const IS_DISJOINT: i64 = 2;

/// What a method returns if a key is missing, or what computes that. Without both, `None`.
pub type Missing = (Option<Val>, Option<ExprId>);

impl<'b, 'c, 'a> Builder<'b, 'c, 'a> {
    /// The types of the keys and the values, if this is a dictionary or a set.
    pub fn entry_types(&self, ty: Type) -> Option<(Type, Option<Type>)> {
        let Type::Ref(shape) = ty else { return None };
        match self.program.layouts().get(shape.0 as usize)? {
            Layout::Dict(key, value) => Some((*key, Some(*value))),
            Layout::Set(key) => Some((*key, None)),
            _ => None,
        }
    }

    pub fn is_map(&self, v: Val) -> bool {
        self.entry_types(self.f.ty(v)).is_some()
    }

    pub fn key_type(&self, map: Val) -> Type {
        self.entry_types(self.f.ty(map)).expect("this has keys").0
    }

    pub fn value_type(&self, map: Val) -> Type {
        self.entry_types(self.f.ty(map)).and_then(|types| types.1).expect("this has values")
    }

    fn is_set(&self, map: Val) -> bool {
        self.entry_types(self.f.ty(map)).is_some_and(|(_, value)| value.is_none())
    }

    /// Calls the routine for this kind of key.
    fn with_key(&mut self, what: usize, map: Val, key: Val) -> Val {
        let ty = self.key_type(map);
        if what != PLACE
            && let Some(types) = self.choices(self.f.ty(key))
            && (self.may_lose(types, ty) || self.asks_for_hash(self.f.ty(key)))
        {
            let args = [map, self.boxed(key)];
            let routine = if what == FIND { Routine::MapFindOther } else { Routine::MapTakeOther };
            return self.routine(routine, &args, Type::Int);
        }
        if self.is_union(key) && self.choices(ty).is_none() && self.is_maybe(ty).is_none() {
            // A key of another type isn't there.
            return self.as_item(key, ty, crate::Constant::Int(-1), &mut |b, key| b.with_key(what, map, key));
        }
        let key = self.fit(key, ty);
        let mut args = vec![map];
        let kind = match ty {
            Type::Int => {
                args.push(self.widen(key));
                Keys::Int
            }
            Type::Bool => {
                args.push(self.widen(key));
                Keys::Raw
            }
            Type::Float => {
                let key = self.float(key);
                args.push(self.routine(Routine::FloatBits, &[key], Type::Int));
                Keys::Raw
            }
            Type::Text => {
                args.push(key);
                Keys::Text
            }
            _ => match self.count_ints(ty) {
                Some(count) => {
                    args.extend((0..count as u32).map(|index| self.field(key, index)).collect::<Vec<_>>());
                    args.resize_with(1 + MOST_PARTS, || self.int(0));
                    Keys::Parts
                }
                None => {
                    args.push(self.boxed(key));
                    Keys::Object
                }
            },
        };
        self.routine(KINDS[kind as usize][what], &args, Type::Int)
    }

    /// Whether one of the types of a union has a method for the hash. Python calls it before it
    /// looks for a key, even if there are only keys of other types.
    pub(crate) fn asks_for_hash(&self, ty: Type) -> bool {
        self.choices(ty).is_some_and(|types| types.iter().any(|&ty| self.program.can_ask(Hook::Hash, ty)))
    }

    /// Whether something of one of these types can be equal to a value of another type without
    /// having a place there, so that only the runtime can tell.
    fn may_lose(&self, types: &[Type], other: Type) -> bool {
        let is_simple = |ty: Type| !self.is_row(ty) && self.tuple_parts(ty).is_none();
        match self.choices(other) {
            Some(others) => types.iter().any(|ty| !others.contains(ty)),
            None if self.is_maybe(other).is_none() && is_simple(other) => {
                let is_plain = |ty: Type| !self.program.plain_types(ty).is_empty();
                types.iter().any(|&ty| ty != other && (is_plain(ty) || is_plain(other)) && self.can_match(ty, other))
            }
            None => types.iter().any(|&ty| ty != other),
        }
    }

    /// How many ints a type consists of, if these are few, and all that matters about it as a key.
    /// Such a tuple, named tuple or member of an enum isn't on the heap.
    fn count_ints(&self, ty: Type) -> Option<usize> {
        let Type::Value(shape) = ty else { return None };
        let layout = &self.program.layouts()[shape.0 as usize];
        let parts = match layout {
            Layout::Tuple(_) => layout.fields(),
            Layout::Class { fields, shown, .. } if *shown as usize == fields.len() && !self.has_say(ty) => {
                layout.fields()
            }
            _ => return None,
        };
        (parts.len() <= MOST_PARTS && parts.iter().all(|&ty| ty == Type::Int)).then_some(parts.len())
    }

    /// Whether a class decides about the hash of its objects, or about what they are equal to.
    fn has_say(&self, ty: Type) -> bool {
        let hooks = [Hook::Hash, Hook::Equal, Hook::Number, Hook::Plain, Hook::Real, Hook::Others];
        hooks.into_iter().any(|hook| self.program.can_ask(hook, ty))
    }

    /// The place of the entry with a key, or -1. `None` is only a key where the type says so.
    fn find_key(&mut self, map: Val, key: Val) -> Val {
        if let Some(place) = self.recall(map, What::Place(key)) {
            return place;
        }
        let wanted = self.key_type(map);
        if let (Some(_), None) = (self.is_maybe(self.f.ty(key)), self.is_maybe(wanted)) {
            let is_there = self.field(key, 0);
            let (there, after) = (self.new_block(), self.new_block());
            let nowhere = self.int(-1);
            let args = self.list(&[nowhere]);
            self.end(End::Branch(is_there, self.target(there), Target { block: after, args }));
            self.start(there);
            let found = self.with_key(FIND, map, key);
            let args = self.list(&[found]);
            self.end(End::Jump(Target { block: after, args }));
            self.start(after);
            return self.param(Type::Int);
        }
        let place = self.with_key(FIND, map, key);
        self.remember(map, What::Place(key), place);
        place
    }

    /// Whether a place is one, and not -1.
    fn is_place(&mut self, place: Val) -> Val {
        let zero = self.int(0);
        self.compare_ints(Order::Ge, place, zero)
    }

    /// Reports a key that isn't there, if `holds` is false. It is the value of `id`.
    fn need_key(&mut self, holds: Val, key: Val, id: ExprId) {
        let (wrong, go_on) = (self.new_block(), self.new_block());
        self.end(End::Branch(holds, self.target(go_on), self.target(wrong)));
        self.start(wrong);
        let checked = self.program.checked;
        let is_open = |b: &mut Self| checked.open_keys.contains(&id) && b.raise_open("KeyError", (key, checked.ty(id)));
        if !self.is_handled_quietly("KeyError") && !is_open(self) {
            let text = self.text_of(vec![Piece::Quoted(key, false)]);
            self.routine(Routine::NoKey, &[text], Type::Nothing);
            self.end(End::Never);
        }
        self.start(go_on);
    }

    /// Makes sure that `get` found something for `max`, `min` or `sorted`.
    pub fn is_wanted(&mut self, is_there: Val) {
        let text = self.text("`max`, `min` or `sorted` by a `get` that finds nothing is not supported yet".to_string());
        self.emit(Op::Check(is_there, Failure::NotYet, Some(text)), Type::Nothing);
    }

    /// The place of the entry with the key `id`, which the types may know to be there.
    pub fn place_of_item(&mut self, map: Val, key: Val, id: ExprId) -> Val {
        let is_sure = self.program.checked.sure_keys.contains(&id);
        if is_sure { self.find_key(map, key) } else { self.place_of_key(map, key, id) }
    }

    /// The place of the entry with the key `id`, which has to be there.
    pub fn place_of_key(&mut self, map: Val, key: Val, id: ExprId) -> Val {
        let place = self.find_key(map, key);
        let holds = self.is_place(place);
        self.need_key(holds, key, id);
        place
    }

    /// The place of the entry with a key, which is added if it isn't there.
    fn place_for(&mut self, map: Val, key: Val) -> Val {
        let Some(known) = self.recall(map, What::Place(key)) else {
            let place = self.with_key(PLACE, map, key);
            self.forget_map(map);
            self.remember(map, What::Place(key), place);
            return place;
        };
        // It was looked for before, and maybe found.
        let is_there = self.is_place(known);
        let (missing, after) = (self.new_block(), self.new_block());
        let args = self.list(&[known]);
        self.end(End::Branch(is_there, Target { block: after, args }, self.target(missing)));
        self.start(missing);
        let place = self.with_key(PLACE, map, key);
        let args = self.list(&[place]);
        self.end(End::Jump(Target { block: after, args }));
        self.start(after);
        let place = self.param(Type::Int);
        self.forget_map(map);
        self.remember(map, What::Place(key), place);
        place
    }

    /// Forgets everything about a dictionary or a set, except for which one it is.
    pub fn forget_map(&mut self, map: Val) {
        self.forget(map, What::Part(Part::Length));
    }

    /// Where the key or the value is in an entry.
    fn slot_in(&self, map: Val, is_key: bool) -> (Slot, Type) {
        let (key, value) = self.entry_types(self.f.ty(map)).expect("this has entries");
        let Some(value) = value else { return (Slot::WHOLE, key) };
        let layouts = self.program.layouts();
        let (of_key, of_value) = (layout::width(layouts, key) as u8, layout::width(layouts, value) as u8);
        let width = of_key + of_value;
        if is_key { (Slot { width, at: 0 }, key) } else { (Slot { width, at: of_key }, value) }
    }

    fn load(&mut self, map: Val, place: Val, is_key: bool) -> Val {
        if self.program.forms.is_nothing(self.f.ty(map), !is_key as u32) {
            return self.nothing();
        }
        let (slot, ty) = self.slot_in(map, is_key);
        let items = self.part(Part::Items, map);
        self.emit(Op::At(items, place, slot), ty)
    }

    pub fn value_at(&mut self, map: Val, place: Val) -> Val {
        self.load(map, place, false)
    }

    /// Sets the value of an entry. The place is `empty` if nothing there has an owner.
    pub fn set_value(&mut self, map: Val, place: Val, value: Val, is_empty: bool) {
        let (slot, ty) = self.slot_in(map, false);
        let old = (!is_empty && self.holds_objects(ty)).then(|| self.value_at(map, place));
        let value = self.fit(value, ty);
        let items = self.part(Part::Items, map);
        self.emit(Op::Put(items, place, value, slot), Type::Nothing);
        if let Some(old) = old {
            self.release(old);
        }
    }

    /// `map[key] = value`
    pub fn set_key(&mut self, map: Val, key: Val, value: Val) {
        let place = self.place_for(map, key);
        // The value of a new entry is zero, which is no object.
        self.set_value(map, place, value, false);
    }

    /// Whether `map[key]` still is where it was found.
    pub fn is_known_place(&self, map: Val, key: Val, place: Val) -> bool {
        self.recall(map, What::Place(key)) == Some(place)
    }

    pub fn place_again(&mut self, map: Val, key: Val) -> Val {
        self.place_for(map, key)
    }

    fn add_key(&mut self, set: Val, key: Val) {
        self.with_key(PLACE, set, key);
        self.forget_map(set);
    }

    /// Takes over what was in an entry that isn't there any more.
    fn take_entry(&mut self, map: Val, place: Val, is_key: bool) -> Val {
        let part = self.load(map, place, is_key);
        if self.holds_objects(self.f.ty(part)) { self.release(part) } else { part }
    }

    /// Takes a key out, and returns where the entry still is, or -1.
    fn take(&mut self, map: Val, key: Val) -> Val {
        let place = self.with_key(TAKE, map, key);
        self.forget_map(map);
        place
    }

    /// The same for `map.pop(key)`. Python doesn't ask for the hash of the key if there is nothing in
    /// the dictionary.
    fn take_if_any(&mut self, map: Val, key: Val) -> Val {
        let (of_key, of_map) = (self.f.ty(key), self.key_type(map));
        if ![of_key, of_map].into_iter().any(|ty| self.program.can_ask(Hook::Hash, ty)) {
            return self.take(map, key);
        }
        let (some, after) = (self.new_block(), self.new_block());
        let count = self.part(Part::Used, map);
        let nowhere = self.int(-1);
        let args = self.list(&[nowhere]);
        let zero = self.int(0);
        let is_some = self.compare_ints(Order::Ne, count, zero);
        self.end(End::Branch(is_some, self.target(some), Target { block: after, args }));
        self.start(some);
        let place = self.take(map, key);
        let args = self.list(&[place]);
        self.end(End::Jump(Target { block: after, args }));
        self.start(after);
        self.forget_map(map);
        self.param(Type::Int)
    }

    /// Calls `body` if there is an entry.
    fn if_place(&mut self, place: Val, body: impl FnOnce(&mut Self)) {
        let is_there = self.is_place(place);
        let (there, after) = (self.new_block(), self.new_block());
        self.end(End::Branch(is_there, self.target(there), self.target(after)));
        self.start(there);
        body(self);
        self.end(End::Jump(self.target(after)));
        self.start(after);
    }

    /// `del map[key]`, `set.remove(key)` and `set.discard(key)`. The key has to be there if it is
    /// the value of an `id`.
    pub fn delete_key(&mut self, map: Val, key: Val, id: Option<ExprId>) {
        let place = self.take(map, key);
        let release = |b: &mut Self| {
            b.take_entry(map, place, true);
            if !b.is_set(map) {
                b.take_entry(map, place, false);
            }
        };
        if let Some(id) = id {
            let holds = self.is_place(place);
            self.need_key(holds, key, id);
            return release(self);
        }
        if self.holds_objects(self.key_type(map)) {
            self.if_place(place, release);
        }
    }

    pub fn new_map(&mut self, ty: Type, room: i64) -> Val {
        let Type::Ref(shape) = ty else { unreachable!("this is the type of a dictionary or a set") };
        let (number, room) = (self.int(shape.0.into()), self.int(room));
        self.routine(Routine::MapNew, &[number, room], ty)
    }

    fn copy_map(&mut self, map: Val) -> Val {
        self.routine(Routine::MapCopy, &[map], self.f.ty(map))
    }

    /// `{a: b, c: d}`
    pub fn dict_display(&mut self, ty: Type, items: &[ExprId]) -> Val {
        let tree = self.program.tree;
        let spread = |entry: &[ExprId; 2]| if let Expr::Spread(more) = tree[entry[0]] { Some(more) } else { None };
        let entries = items.as_chunks().0;
        let room = if entries.iter().any(|entry| spread(entry).is_some()) { 0 } else { entries.len() as i64 };
        // CPython makes a dictionary for this many entries, and adds it to the one before. Here, all of them go
        // directly into the first one, so the keys of a later group meet the earlier ones sooner than there.
        let most = AT_ONCE / 2 + 2;
        let runs = entries.chunk_by(|a, b| spread(a).is_none() && spread(b).is_none());
        let mut map = None;
        for run in runs.flat_map(|run| run.chunks(most)) {
            if run.len() * 2 <= AT_ONCE && spread(&run[0]).is_none() {
                let values: Vec<[Val; 2]> = run.iter().map(|entry| entry.map(|id| self.side(id))).collect();
                let map = *map.get_or_insert_with(|| self.new_map(ty, room));
                values.into_iter().for_each(|[key, value]| self.set_key(map, key, value));
                continue;
            }
            let map = *map.get_or_insert_with(|| self.new_map(ty, room));
            for entry in run {
                if let Some(more) = spread(entry) {
                    self.add_entries(map, entry[0], more);
                } else {
                    let [key, value] = entry.map(|id| self.side(id));
                    self.set_key(map, key, value);
                }
            }
        }
        map.unwrap_or_else(|| self.new_map(ty, 0))
    }

    /// `**more` in a dictionary, where `id` is all of it.
    fn add_entries(&mut self, map: Val, id: ExprId, more: ExprId) {
        if self.program.checked.helpers.contains_key(&At::Whole(id)) {
            let whole = self.side(more);
            let entries = self.helped(At::Whole(id), &[whole]).expect("there is one");
            return self.merge(map, entries, self.program.tree.span(more));
        }
        self.add_all(map, more);
    }

    /// `Movie(name="Alien")` for a `TypedDict`
    pub fn new_record(&mut self, ty: Type, args: &[Arg]) -> Val {
        let values: Vec<Val> = args.iter().map(|arg| self.side(arg.value)).collect();
        let map = self.new_map(ty, args.len() as i64);
        for (arg, value) in args.iter().zip(values) {
            let key = self.literal_text(self.program.tree.name(arg.name.expect("each has one")));
            self.set_key(map, key, value);
        }
        map
    }

    /// `{a, b, c}`. `is_kept` says whether anyone gets this one, or only its keys.
    pub fn set_display(&mut self, ty: Type, items: &[ExprId], is_kept: bool) -> Val {
        let tree = self.program.tree;
        let spread = |item: ExprId| if let Expr::Spread(more) = tree[item] { Some(more) } else { None };
        let first_spread = items.iter().position(|&item| spread(item).is_some());
        let at_once = if items.len() > AT_ONCE { 0 } else { first_spread.unwrap_or(items.len()) };
        let (first, rest) = items.split_at(at_once);
        let values: Vec<Val> = first.iter().map(|&item| self.side(item)).collect();
        let set = self.new_map(ty, 0);
        values.into_iter().for_each(|value| self.add_key(set, value));
        for &item in rest {
            if let Some(more) = spread(item) {
                self.add_all(set, more);
            } else {
                let value = self.side(item);
                self.add_key(set, value);
            }
        }
        // CPython keeps a set of constants, and copies it. That can change the order.
        let is_copied = is_kept && (3..=AT_ONCE).contains(&items.len()) && items.iter().all(|&i| self.is_constant(i));
        if is_copied { self.copy_map(set) } else { set }
    }

    /// Whether CPython knows a value ahead of time.
    pub fn is_constant(&self, id: ExprId) -> bool {
        let tree = self.program.tree;
        match tree[id] {
            Expr::Int(_) | Expr::HugeInt(_) | Expr::Float(_) | Expr::Bool(_) | Expr::Str(_) | Expr::NoneValue => true,
            Expr::Unary(op, inner) => op != UnaryOp::Not && self.is_constant(inner),
            Expr::Binary(_, left, right) => self.is_constant(left) && self.is_constant(right),
            Expr::Tuple(items) => tree.items[items.range()].iter().all(|&i| self.is_constant(i)),
            _ => false,
        }
    }

    /// `{item for ...}` and `{key: value for ...}`
    pub fn map_comprehension(&mut self, id: ExprId, gives: Gives) -> Val {
        let map = self.new_map(self.program.ty(id), 0);
        let changes = Mutations { own: vec![self.length_of(map)], ..Mutations::default() };
        self.push(&Source::Each(id), &[], &changes, &mut |b, item| {
            if gives == Gives::Set {
                return b.add_key(map, item);
            }
            let (key, value) = (b.field(item, 0), b.field(item, 1));
            b.set_key(map, key, value);
        });
        self.forget_map(map);
        map
    }

    /// `dict(source)` and `set(source)`
    pub fn map_of(&mut self, ty: Type, source: Option<ExprId>) -> Val {
        let Some(id) = source else { return self.new_map(ty, 0) };
        if self.program.ty(id) == ty {
            let map = self.list_value(id);
            return self.copy_map(map);
        }
        let checked = self.program.checked;
        let layout = |ty: Type| match ty {
            Type::Ref(shape) => self.program.layouts().get(shape.0 as usize),
            _ => None,
        };
        if matches!(checked.ty(id), Ty::Set(_)) && layout(ty) == layout(self.program.ty(id)) {
            // One for objects of a class above.
            let set = self.list_value(id);
            let copy = self.routine(Routine::MapCopy, &[set], ty);
            self.become_like(copy, set);
            return copy;
        }
        let map = self.new_map(ty, 0);
        self.add_all(map, id);
        map
    }

    /// Adds the entries of another dictionary, whose values can be of a type that fits.
    pub fn merge(&mut self, map: Val, more: Val, span: Span) {
        if self.f.ty(map) != self.f.ty(more) {
            let source = self.map_source(more, Entry::Key, span);
            return self.add_each(map, source, true, None);
        }
        self.routine(Routine::MapMerge, &[map, more], Type::Nothing);
        self.forget_map(map);
    }

    /// Adds everything that a loop over `id` gives.
    fn add_all(&mut self, map: Val, id: ExprId) {
        if self.program.ty(id) == self.f.ty(map) {
            let more = self.list_value(id);
            return self.merge(map, more, self.program.tree.span(id));
        }
        let source = self.source(id);
        let checked = self.program.checked;
        let plain = checked.plain_items.get(&id).copied();
        self.add_each(map, source, matches!(checked.ty(id), Ty::Dict(_)), plain);
    }

    /// Adds what the items of something are. A dictionary has entries and not only keys. The method
    /// `plain` gives the pair that an object stands for.
    fn add_each(&mut self, map: Val, source: Source, is_dict: bool, plain: Option<u32>) {
        let mut other = None;
        if let (Source::Map { map: from, .. }, true) = (&source, is_dict) {
            // CPython asks a dictionary how large it is.
            let more = self.part(Part::Used, *from);
            self.routine(Routine::MapReserve, &[map, more], Type::Nothing);
            other = Some(*from);
        }
        let changes = Mutations { own: vec![self.length_of(map)], ..Mutations::default() };
        let is_set = self.is_set(map);
        self.go_over(&source, &[], &changes, &mut |b, item, round, _| {
            if is_set {
                b.add_key(map, item);
            } else if let (Some(other), Some(round)) = (other, round) {
                // A loop over a dictionary only gives its keys.
                let value = b.value_at(other, round);
                b.set_key(map, item, value);
            } else {
                let pair = plain.map_or(item, |plain| b.call_function(plain, &[item]).expect("it gives a pair"));
                let (key, value) = (b.field(pair, 0), b.field(pair, 1));
                b.set_key(map, key, value);
            }
            vec![]
        });
        self.forget_map(map);
    }

    fn length_of(&self, map: Val) -> (Val, u32) {
        (map, self.number_of(map, What::Part(Part::Length)))
    }

    /// The argument of a method of sets as a set, which nobody changes.
    fn as_set(&mut self, id: ExprId, ty: Type) -> Val {
        if self.program.ty(id) == ty { self.list_value(id) } else { self.map_of(ty, Some(id)) }
    }

    /// Goes over a dictionary or a set, in Python's order and without gaps.
    pub fn map_source(&mut self, map: Val, of: Entry, span: Span) -> Source {
        self.routine(Routine::MapTidy, &[map], Type::Nothing);
        self.forget_map(map);
        Source::Map { map, of, span }
    }

    /// What such a loop gets in some round.
    pub fn nth_entry(&mut self, map: Val, of: Entry, round: Val) -> Val {
        match of {
            Entry::Key => self.key_at(map, round),
            Entry::Value => self.load(map, round, false),
            Entry::Pair(ty) => {
                let (key, value) = (self.key_at(map, round), self.load(map, round, false));
                self.tuple(ty, &[key, value])
            }
        }
    }

    /// The key of an entry. Nobody has to look for it again.
    fn key_at(&mut self, map: Val, place: Val) -> Val {
        let key = self.load(map, place, true);
        if matches!(self.f.ty(key), Type::Int | Type::Bool | Type::Float | Type::Text) {
            self.remember(map, What::Place(key), place);
        }
        key
    }

    /// Where such a loop ends.
    pub fn end_of_map(&mut self, map: Val, span: Span, changes: &Mutations) -> High {
        let length = self.part(Part::Length, map);
        if !self.can_change(changes, map, What::Part(Part::Length)) {
            return High::Fixed(length);
        }
        let version = self.part(Part::Version, map);
        High::Map { map, length, version, span }
    }

    /// Fails if a loop has changed the dictionary or the set that it goes over.
    pub fn same_map(&mut self, map: Val, length: Val, version: Val, span: Span) {
        let failure = if self.is_set(map) { Failure::SetResized } else { Failure::DictResized };
        self.at(span, |b| {
            for (part, before, failure) in
                [(Part::Used, length, failure), (Part::Version, version, Failure::KeysReplaced)]
            {
                let now = b.part(part, map);
                let holds = b.compare_ints(Order::Eq, now, before);
                b.check(holds, failure);
            }
        });
    }

    /// `key in map`
    pub fn contains_key(&mut self, key: Val, map: Val, is: bool) -> Val {
        let place = self.find_key(map, key);
        let zero = self.int(0);
        self.compare_ints(if is { Order::Ge } else { Order::Lt }, place, zero)
    }

    fn is_between(&mut self, item: Val, low: Val, high: Val) -> Val {
        let value = self.fit(item, Type::Int);
        let tests = [self.order_numbers(Order::Ge, value, low), self.order_numbers(Order::Lt, value, high)];
        self.combine(Binary::And, &tests)
    }

    /// `item in source`, for something that isn't kept.
    pub fn is_in_source(&mut self, item: ExprId, items: ExprId, is: bool) -> Val {
        let tree = self.program.tree;
        let item = self.side(item);
        if let Expr::Method { name, args } = tree[items]
            && tree.symbols.name(name) == "keys"
        {
            let map = self.list_value(tree.args[args.start as usize].value);
            return self.contains(item, map, is);
        }
        let source = self.source(items);
        if let Source::Numbers(low, high) = source {
            if self.is_union(item) {
                let found = self.union_in(item, Type::Int, &mut |b, item| b.is_between(item, low, high));
                return if is { found } else { self.not(found) };
            }
            let found = self.is_between(item, low, high);
            return if is { found } else { self.not(found) };
        }
        let (after, found) = (self.new_block(), self.constant(crate::Constant::Bool(is)));
        self.go_over(&source, &[], &Mutations::default(), &mut |b, other, _, _| {
            let is_equal = b.is_same_item(item, other);
            let go_on = b.new_block();
            let stop = Target { block: after, args: b.list(&[found]) };
            b.end(End::Branch(is_equal, stop, b.target(go_on)));
            b.start(go_on);
            vec![]
        });
        let nowhere = self.constant(crate::Constant::Bool(!is));
        let args = self.list(&[nowhere]);
        self.end(End::Jump(Target { block: after, args }));
        self.start(after);
        self.param(Type::Bool)
    }

    /// `<`, `<=`, `>` and `>=` ask whether one set is a part of the other one.
    pub fn compare_sets(&mut self, op: CompareOp, left: Val, right: Val) -> Val {
        let (a, b) = if matches!(op, CompareOp::Lt | CompareOp::Le) { (left, right) } else { (right, left) };
        let how = if matches!(op, CompareOp::Lt | CompareOp::Gt) { IS_SMALLER_PART } else { IS_PART };
        self.ask_sets(a, b, how)
    }

    fn ask_sets(&mut self, a: Val, b: Val, how: i64) -> Val {
        let how = self.int(how);
        let found = self.routine(Routine::SetCompare, &[a, b, how], Type::Int);
        self.answer(found, true)
    }

    /// `a | b` and the other operators.
    pub fn map_operator(&mut self, op: BinaryOp, left: Val, right: Val, whole: Type) -> Val {
        let how = self.int(how(op));
        self.routine(Routine::SetCombine, &[left, right, how], whole)
    }

    fn combine_sets(&mut self, a: Val, b: Val, how: i64) -> Val {
        let how = self.int(how);
        self.routine(Routine::SetCombine, &[a, b, how], self.f.ty(a))
    }

    fn reduce_set(&mut self, set: Val, other: Val, how: i64) {
        let how = self.int(how);
        self.routine(Routine::SetReduce, &[set, other, how], Type::Nothing);
        self.forget_map(set);
    }

    /// `a |= b` and the others, which change the first one.
    pub fn change_map(&mut self, op: BinaryOp, map: Val, more: ExprId) {
        if op == BinaryOp::Or {
            return self.add_all(map, more);
        }
        let more = self.list_value(more);
        self.reduce_set(map, more, how(op));
    }

    pub fn dict_method(&mut self, id: ExprId, method: DictMethod, map: Val, args: &[Arg]) -> Option<Val> {
        if method == DictMethod::Update {
            let (whole, names) = args.split_at(args.iter().take_while(|arg| arg.name.is_none()).count());
            if let ([whole], []) = (whole, names) {
                self.add_all(map, whole.value);
                return None;
            }
            // Python computes all of them before it changes anything.
            let whole = whole.first().map(|whole| (self.list_value(whole.value), self.program.tree.span(whole.value)));
            let values: Vec<Val> = names.iter().map(|arg| self.side(arg.value)).collect();
            whole.into_iter().for_each(|(whole, span)| self.merge(map, whole, span));
            for (arg, value) in names.iter().zip(values) {
                let name = arg.name.expect("the others come first");
                let key = self.literal_text(self.program.tree.name(name));
                let key = self.fit(key, self.key_type(map));
                self.set_key(map, key, value);
            }
            return None;
        }
        let ty = self.program.ty(id);
        // Nobody notices whether `[]` was made, so it only is if the key is missing.
        let lazy = args.get(1).map(|a| a.value).filter(|&id| self.is_empty_display(id));
        let args = if lazy.is_some() { &args[..1] } else { args };
        let ids = args;
        let args: Vec<Val> = ids.iter().map(|a| self.side(a.value)).collect();
        match method {
            DictMethod::Get if self.program.checked.wanted.contains(&id) => {
                let place = self.find_key(map, args[0]);
                let is_there = self.is_place(place);
                self.is_wanted(is_there);
                let value = self.value_at(map, place);
                Some(self.fit(value, ty))
            }
            DictMethod::Get => {
                let place = self.find_key(map, args[0]);
                Some(self.value_or(place, ty, (args.get(1).copied(), lazy), |b| b.value_at(map, place)))
            }
            DictMethod::Pop if args.len() > 1 || lazy.is_some() => {
                Some(self.take_or(map, args[0], ty, (args.get(1).copied(), lazy)))
            }
            DictMethod::Pop => {
                let place = self.take_if_any(map, args[0]);
                let holds = self.is_place(place);
                self.need_key(holds, args[0], ids[0].value);
                self.take_entry(map, place, true);
                let value = self.take_entry(map, place, false);
                Some(self.fit(value, ty))
            }
            DictMethod::PopItem => {
                let place = self.routine(Routine::MapTakeAny, &[map], Type::Int);
                self.forget_map(map);
                let (key, value) = (self.take_entry(map, place, true), self.take_entry(map, place, false));
                Some(self.tuple(ty, &[key, value]))
            }
            // For these, looking twice is cheap, and most keys are there.
            DictMethod::SetDefault if matches!(self.key_type(map), Type::Int | Type::Float | Type::Text) => {
                let known = self.find_key(map, args[0]);
                let is_there = self.is_place(known);
                let (missing, after) = (self.new_block(), self.new_block());
                let there = self.list(&[known]);
                self.end(End::Branch(is_there, Target { block: after, args: there }, self.target(missing)));
                self.start(missing);
                let place = self.with_key(PLACE, map, args[0]);
                self.forget_map(map);
                let value = self.default(ty, (args.get(1).copied(), lazy));
                self.set_value(map, place, value, true);
                let new = self.list(&[place]);
                self.end(End::Jump(Target { block: after, args: new }));
                self.start(after);
                let place = self.param(Type::Int);
                self.forget_map(map);
                self.remember(map, What::Place(args[0]), place);
                let value = self.value_at(map, place);
                Some(self.fit(value, ty))
            }
            // A method of the program has to be asked for the hash only once. The length doesn't say
            // whether the key is new: it also counts removed entries, which can go away here.
            DictMethod::SetDefault => {
                let before = self.part(Part::Used, map);
                let place = self.place_for(map, args[0]);
                let count = self.part(Part::Used, map);
                let is_new = self.compare_ints(Order::Ne, count, before);
                let (missing, after) = (self.new_block(), self.new_block());
                self.end(End::Branch(is_new, self.target(missing), self.target(after)));
                self.start(missing);
                let value = self.default(ty, (args.get(1).copied(), lazy));
                self.set_value(map, place, value, true);
                self.end(End::Jump(self.target(after)));
                self.start(after);
                let value = self.value_at(map, place);
                Some(self.fit(value, ty))
            }
            DictMethod::Clear => {
                self.clear_map(map);
                None
            }
            DictMethod::Copy => Some(self.copy_map(map)),
            DictMethod::Update => unreachable!("handled above"),
            DictMethod::Items | DictMethod::Keys | DictMethod::Values => {
                unreachable!("the checker only allows these for loops")
            }
        }
    }

    fn clear_map(&mut self, map: Val) {
        self.routine(Routine::MapClear, &[map], Type::Nothing);
        self.forget_map(map);
    }

    /// `[]`, `{}`, `list()` and the like.
    fn is_empty_display(&self, id: ExprId) -> bool {
        match self.program.tree[id] {
            Expr::List(items) | Expr::Dict(items) => items.len == 0,
            Expr::Call { callee, args } => {
                args.len == 0
                    && matches!(callee.builtin(), Some(Builtin::List | Builtin::Tuple | Builtin::Dict | Builtin::Set))
            }
            _ => false,
        }
    }

    fn default(&mut self, ty: Type, (known, lazy): Missing) -> Val {
        let value = known.or_else(|| lazy.map(|id| self.value(id)));
        match value {
            Some(value) => self.fit(value, ty),
            None => self.zero(ty),
        }
    }

    /// `map.pop(key, default)`
    pub fn take_or(&mut self, map: Val, key: Val, ty: Type, default: Missing) -> Val {
        let place = self.take_if_any(map, key);
        self.value_or(place, ty, default, |b| {
            b.take_entry(map, place, true);
            b.take_entry(map, place, false)
        })
    }

    /// Takes a key out that is certainly there, and returns its value.
    pub fn take_value(&mut self, map: Val, key: Val) -> Val {
        let place = self.take(map, key);
        self.take_entry(map, place, true);
        self.take_entry(map, place, false)
    }

    /// `map.get(key, default)`. Without a default, the key is certainly there.
    pub fn option(&mut self, map: Val, key: Val, ty: Type, default: Option<Val>) -> Val {
        let place = self.find_key(map, key);
        if default.is_some() {
            return self.value_or(place, ty, (default, None), |b| b.value_at(map, place));
        }
        let value = self.value_at(map, place);
        self.fit(value, ty)
    }

    /// What `there` gives if there is an entry, and the default otherwise.
    fn value_or(&mut self, place: Val, ty: Type, default: Missing, there: impl FnOnce(&mut Self) -> Val) -> Val {
        let is_there = self.is_place(place);
        let (yes, no) = (self.new_block(), self.new_block());
        self.end(End::Branch(is_there, self.target(yes), self.target(no)));
        self.start(yes);
        let value = there(self);
        let value = self.fit(value, ty);
        let first = (self.block, value);
        self.start(no);
        let value = self.default(ty, default);
        let second = (self.block, value);
        self.meet_with_value(&[first, second])
    }

    pub fn set_method(&mut self, method: SetMethod, set: Val, args: &[Arg]) -> Option<Val> {
        use SetMethod::*;
        let ty = self.f.ty(set);
        let args: Vec<ExprId> = args.iter().map(|a| a.value).collect();
        match method {
            Add | Discard | Remove => {
                let key = self.side(args[0]);
                match method {
                    Add => self.add_key(set, key),
                    _ => self.delete_key(set, key, (method == Remove).then_some(args[0])),
                }
                return None;
            }
            Clear => {
                self.clear_map(set);
                return None;
            }
            Pop => {
                let place = self.routine(Routine::MapTakeAny, &[set], Type::Int);
                self.forget_map(set);
                return Some(self.take_entry(set, place, true));
            }
            IsSubset | IsSuperset | IsDisjoint => {
                let other = self.as_set(args[0], ty);
                let (a, b) = if method == IsSuperset { (other, set) } else { (set, other) };
                return Some(self.ask_sets(a, b, if method == IsDisjoint { IS_DISJOINT } else { IS_PART }));
            }
            Update => {
                args.into_iter().for_each(|arg| self.add_all(set, arg));
                return None;
            }
            Copy => return Some(self.copy_map(set)),
            Union => {
                let mut args = args.into_iter().peekable();
                let new = match args.next_if(|&arg| self.program.ty(arg) == ty) {
                    Some(arg) => {
                        let other = self.list_value(arg);
                        self.combine_sets(set, other, IN_ANY)
                    }
                    None => self.copy_map(set),
                };
                for arg in args {
                    if self.program.ty(arg) != ty {
                        self.add_all(new, arg);
                        continue;
                    }
                    // CPython leaves out the set itself, and that can change the order.
                    let other = self.list_value(arg);
                    let is_other = self.emit(Op::Compare(Order::Ne, set, other), Type::Bool);
                    let (merge, after) = (self.new_block(), self.new_block());
                    self.end(End::Branch(is_other, self.target(merge), self.target(after)));
                    self.start(merge);
                    self.routine(Routine::MapMerge, &[new, other], Type::Nothing);
                    self.end(End::Jump(self.target(after)));
                    self.start(after);
                    self.forget_map(new);
                }
                return Some(new);
            }
            DifferenceUpdate => {
                for arg in args {
                    if self.program.ty(arg) == ty {
                        let other = self.list_value(arg);
                        self.reduce_set(set, other, ONLY_FIRST);
                        continue;
                    }
                    let source = self.source(arg);
                    let changes = Mutations { own: vec![self.length_of(set)], ..Mutations::default() };
                    self.go_over(&source, &[], &changes, &mut |b, item, _, _| {
                        b.delete_key(set, item, None);
                        vec![]
                    });
                    self.forget_map(set);
                }
                return None;
            }
            SymmetricDifference => {
                if self.program.ty(args[0]) == ty {
                    let other = self.list_value(args[0]);
                    return Some(self.combine_sets(set, other, ONLY_ONE));
                }
                let new = self.map_of(ty, Some(args[0]));
                self.reduce_set(new, set, ONLY_ONE);
                return Some(new);
            }
            SymmetricDifferenceUpdate => {
                if let Ty::Dict(_) = self.program.checked.ty(args[0]) {
                    self.flip_all(set, args[0]);
                    return None;
                }
                let other = self.as_set(args[0], ty);
                self.reduce_set(set, other, ONLY_ONE);
                return None;
            }
            Difference | Intersection | IntersectionUpdate => {}
        }
        // One after the other, and each works with what the one before left.
        let mut all = None;
        for arg in args {
            let so_far = all.unwrap_or(set);
            all = Some(match method {
                Difference => self.without(so_far, arg, all.is_none()),
                _ if self.program.ty(arg) == ty => {
                    let other = self.list_value(arg);
                    self.combine_sets(so_far, other, IN_BOTH)
                }
                _ => self.keep_in(so_far, arg),
            });
        }
        let new = all.unwrap_or_else(|| self.copy_map(set));
        if method == IntersectionUpdate {
            self.reduce_set(set, new, ONLY_SECOND);
            return None;
        }
        Some(new)
    }

    /// Takes out what is there, and adds what isn't, in the order of a dictionary.
    fn flip_all(&mut self, set: Val, dict: ExprId) {
        let source = self.source(dict);
        let changes = Mutations { own: vec![self.length_of(set)], ..Mutations::default() };
        self.go_over(&source, &[], &changes, &mut |b, item, _, _| {
            let place = b.take(set, item);
            let is_there = b.is_place(place);
            let (there, missing, after) = (b.new_block(), b.new_block(), b.new_block());
            b.end(End::Branch(is_there, b.target(there), b.target(missing)));
            b.start(there);
            b.take_entry(set, place, true);
            b.end(End::Jump(b.target(after)));
            b.start(missing);
            b.add_key(set, item);
            b.end(End::Jump(b.target(after)));
            b.start(after);
            vec![]
        });
        self.forget_map(set);
    }

    /// `set.difference(other)`. The first of several others gives a new set.
    fn without(&mut self, set: Val, other: ExprId, is_first: bool) -> Val {
        let checked = self.program.checked;
        let has_size = matches!(checked.ty(other), Ty::Dict(_)) || self.program.ty(other) == self.f.ty(set);
        let other = self.as_set(other, self.f.ty(set));
        if is_first && has_size {
            return self.combine_sets(set, other, ONLY_FIRST);
        }
        let new = if is_first { self.copy_map(set) } else { set };
        self.reduce_set(new, other, ONLY_FIRST);
        new
    }

    /// `set.intersection(source)`, in the order of the source.
    fn keep_in(&mut self, set: Val, other: ExprId) -> Val {
        let source = self.source(other);
        let new = self.new_map(self.f.ty(set), 0);
        let changes = Mutations { own: vec![self.length_of(new)], ..Mutations::default() };
        self.go_over(&source, &[], &changes, &mut |b, item, _, _| {
            let place = b.with_key(FIND, set, item);
            b.if_place(place, |b| b.add_key(new, item));
            vec![]
        });
        self.forget_map(new);
        new
    }
}

fn how(op: BinaryOp) -> i64 {
    match op {
        BinaryOp::And => IN_BOTH,
        BinaryOp::Sub => ONLY_FIRST,
        BinaryOp::Xor => ONLY_ONE,
        BinaryOp::Or => IN_ANY,
        _ => unreachable!("sets have no other operators"),
    }
}

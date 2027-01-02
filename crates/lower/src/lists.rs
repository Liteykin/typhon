//! Lists: items, methods, and everything that goes over all of them.

use crate::build::{Builder, High, Mutations, UNSET, What};
use crate::maps::Entry;
use typhon_base::Span;
use typhon_check::{Iteration, ListMethod, Place, Start, Ty};
use typhon_ir::*;
use typhon_syntax::{Arg, BinaryOp, Builtin, CompareOp, Expr, ExprId, Gives, Name, Pause, Sym, Way};

/// Writes one round of a loop, from its item, its number and what the last round left. It gives
/// what this round leaves. Only sources with places know the number.
type Round<'t, 'c, 'a> = &'t mut (dyn FnMut(&mut Builder<'_, 'c, 'a>, Val, Option<Val>, &[Val]) -> Vec<Val> + 't);

/// How many values CPython finds before it makes a list, a set or a dictionary of them. In a longer
/// display each one goes to its place right away, which shows in when keys are hashed.
pub const AT_ONCE: usize = 30;

/// What a loop goes over.
#[derive(Clone)]
pub enum Source {
    /// The numbers from the first to right before the second.
    Numbers(Val, Val),
    /// The same, going down by one.
    Down(Val, Val),
    /// So many numbers from the first on, with a step between them.
    Steps {
        first: Val,
        high: Val,
        step: Val,
        count: Val,
    },
    List(Val),
    /// The same from the end to the start, and how long it was at first.
    Back {
        list: Val,
        length: Val,
    },
    /// So many items of a list from this place on, or from right before it to the start. The loop
    /// doesn't change the list.
    Slice {
        list: Val,
        from: Val,
        count: Val,
        is_back: bool,
    },
    /// The items of the list, tuple, dictionary or text that a value of a union is, all of which
    /// become this type. If it goes from the end to the start, also how many there were.
    OneOf {
        whole: Val,
        item: Type,
        back: Option<Val>,
        span: Span,
    },
    /// Several at once, until one of them ends. Their items make a tuple of this type.
    Zip(Type, Vec<Source>),
    /// `enumerate`: the number of each round, from the first one on, and what comes with it.
    Counted(Type, Val, Box<Source>),
    /// The entries of a dictionary or a set. The span is where a change is reported.
    Map {
        map: Val,
        of: Entry,
        span: Span,
    },
    /// The same from the last one to the first one.
    BackMap {
        map: Val,
        of: Entry,
        span: Span,
        length: Val,
    },
    /// The items of a comprehension.
    Each(ExprId),
    /// The same for a generator that goes over it later: the function that it calls, what the
    /// first `for` goes over, and how many loops over generators there were where it is written.
    Bound {
        id: ExprId,
        function: Option<(ExprId, Val)>,
        first: Box<Source>,
        turns: usize,
    },
    /// A function with `yield`, its arguments, and what the parameters stand for that it goes
    /// over once.
    Yields {
        function: u32,
        args: Vec<Val>,
        sources: Vec<(Sym, Source)>,
    },
    /// An object whose `__iter__` is called once somebody asks for the first item.
    Object(Val, Iteration),
    /// Whatever the `__next__` of an object of this class returns, and whether a generator made
    /// the object right there.
    Next {
        object: Val,
        class: u16,
        is_own: bool,
    },
    /// What an object of this class gives to an `async for`.
    Async {
        object: Val,
        class: u16,
        made_by: Vec<u32>,
    },
}

/// What Python says about a number that is no byte.
const ONE_BYTE: &str = "byte must be in range(0, 256)";

impl<'c, 'a> Builder<'_, 'c, 'a> {
    fn list_type(&self, id: ExprId) -> Type {
        self.program.ty(id)
    }

    pub(crate) fn item_type(&self, list: Val) -> Type {
        if self.is_text(list) {
            return Type::Text;
        }
        self.item_of_type(self.f.ty(list))
    }

    fn item_of_type(&self, list: Type) -> Type {
        let Type::Ref(shape) = list else { unreachable!("only lists have items") };
        match self.program.layouts()[shape.0 as usize] {
            Layout::List(Type::Byte) | Layout::Row(Type::Byte) => Type::Int,
            Layout::List(item) | Layout::Row(item) => item,
            _ => unreachable!("only lists have items"),
        }
    }

    /// Whether these are `bytes` or a `bytearray`.
    pub fn has_bytes(&self, list: Type) -> bool {
        let Type::Ref(shape) = list else { return false };
        let layout = self.program.layouts().get(shape.0 as usize);
        matches!(layout, Some(Layout::List(Type::Byte) | Layout::Row(Type::Byte)))
    }

    /// Whether the items of two lists look the same in memory. All objects do.
    fn look_same(&self, a: Type, b: Type) -> bool {
        let same_size = self.has_bytes(a) == self.has_bytes(b);
        let (a, b) = (self.item_of_type(a), self.item_of_type(b));
        same_size && (a == b || a.is_ref() && b.is_ref())
    }

    /// Whether a list can be read as one of another type. If it changes meanwhile, that has to
    /// count for both types, which is only so for the classes of one family.
    fn reads_as(&self, a: Type, b: Type) -> bool {
        if !self.look_same(a, b) {
            return false;
        }
        let layouts = self.program.layouts();
        let root = |ty: Type| match ty {
            Type::Ref(shape) => match layouts.get(shape.0 as usize) {
                Some(Layout::Class { root, .. }) => Some(*root),
                _ => None,
            },
            _ => None,
        };
        let (a, b) = (self.item_of_type(a), self.item_of_type(b));
        a == b || root(a).is_some_and(|a| Some(a) == root(b))
    }

    /// How the items of a list look in memory.
    fn slot_of(&self, list: Val) -> Slot {
        if self.has_bytes(self.f.ty(list)) { Slot::BYTE } else { Slot::WHOLE }
    }

    /// A number that has to be a byte.
    fn byte(&mut self, value: Val, text: &str) -> Val {
        let value = self.widen(value);
        if self.known_int(value).is_none_or(|value| !(0..256).contains(&value)) {
            let limit = self.int(256);
            let holds = self.emit(Op::Within(value, limit), Type::Bool);
            self.check_saying(holds, Failure::WrongValue, text);
        }
        value
    }

    /// Reports that an item isn't there. Python has other words for other kinds of lists.
    fn check_list(&mut self, list: Val, holds: Val, failure: Failure) {
        let ty = self.f.ty(list);
        let text = match (failure, self.has_bytes(ty)) {
            (Failure::IndexOutOfRange, true) if self.is_row(ty) => "index out of range",
            (Failure::IndexOutOfRange | Failure::AssignOutOfRange, true) => "bytearray index out of range",
            (Failure::IndexOutOfRange, _) if self.is_row(ty) => "tuple index out of range",
            (Failure::NotInList, _) if self.is_row(ty) => "tuple.index(x): x not in tuple",
            (Failure::PopFromEmpty, true) => "pop from empty bytearray",
            (Failure::NothingToRemove, true) => "value not found in bytearray",
            _ => return self.check(holds, failure),
        };
        self.check_saying(holds, failure, text);
    }

    pub fn routine(&mut self, routine: Routine, args: &[Val], ty: Type) -> Val {
        let args = self.list(args);
        self.emit(Op::Runtime(routine, args), ty)
    }

    /// A list that `sure` or a type says is there.
    pub fn list_value(&mut self, id: ExprId) -> Val {
        self.sure(id, Failure::NoneAgain, "")
    }

    pub fn part(&mut self, part: Part, list: Val) -> Val {
        if self.is_text(list) {
            return self.text_length(list);
        }
        if self.is_union(list) {
            return self.each_choice(list, &mut |b, list| b.part(part, list));
        }
        if let Some(value) = self.recall(list, What::Part(part)) {
            return value;
        }
        let ty = if part == Part::Items { Type::Address } else { Type::Int };
        let value = self.emit(Op::Part(part, list), ty);
        self.remember(list, What::Part(part), value);
        value
    }

    /// Finds out which item an index means. Below zero, it counts from the end.
    pub fn index(&mut self, list: Val, index: Val, failure: Failure) -> Val {
        let length = self.part(Part::Length, list);
        let (place, holds) = self.place_below(length, index);
        self.check_list(list, holds, failure);
        place
    }

    /// Where the item with a number is that can count from the end, and whether there is one.
    fn place_below(&mut self, length: Val, index: Val) -> (Val, Val) {
        let index = self.widen(index);
        let from_end = |b: &mut Self| b.emit(Op::Binary(Binary::Add, index, length), Type::Int);
        let place = match self.known_int(index) {
            Some(0..) => index,
            Some(_) => from_end(self),
            None => {
                let from_end = from_end(self);
                let zero = self.int(0);
                let is_below = self.compare_ints(Order::Lt, index, zero);
                self.emit(Op::Select(is_below, from_end, index), Type::Int)
            }
        };
        (place, self.emit(Op::Within(place, length), Type::Bool))
    }

    pub fn item(&mut self, list: Val, place: Val) -> Val {
        if self.is_text(list) {
            return self.letter(list, place);
        }
        if self.program.forms.is_nothing(self.f.ty(list), 0) {
            return self.nothing();
        }
        let items = self.part(Part::Items, list);
        self.emit(Op::At(items, place, self.slot_of(list)), self.item_type(list))
    }

    pub fn set_item(&mut self, list: Val, place: Val, value: Val) {
        let old = self.holds_objects(self.item_type(list)).then(|| self.item(list, place));
        self.fill(list, place, value);
        if let Some(old) = old {
            self.release(old);
        }
    }

    /// `Take(list, place)`: moves an item out. Its place is empty afterwards.
    pub fn take_item(&mut self, list: Val, place: Val) -> Val {
        let place = self.index(list, place, Failure::IndexOutOfRange);
        let (item, ty) = (self.item(list, place), self.item_type(list));
        if !self.holds_objects(ty) {
            return item;
        }
        let blank = self.zero(ty);
        self.fill(list, place, blank);
        self.release(item)
    }

    /// `Put(list, place, item)`: the same in the other direction.
    pub fn put_item(&mut self, list: Val, place: Val, item: Val) {
        let place = self.index(list, place, Failure::IndexOutOfRange);
        self.fill(list, place, item);
    }

    /// Sets an item that wasn't set before.
    pub fn fill(&mut self, list: Val, place: Val, value: Val) {
        let mut value = match self.item_type(list) {
            // `hypot(*numbers)` takes an `int | float` for each of them, and `gcd` a bool.
            Type::Float if self.is_union(value) => self.each_number(value, Type::Float, &mut |b, value| b.float(value)),
            Type::Int if self.f.ty(value) == Type::Bool => self.widen(value),
            ty => self.fit(value, ty),
        };
        let (items, slot) = (self.part(Part::Items, list), self.slot_of(list));
        if slot == Slot::BYTE {
            let of_bytes = self.is_row(self.f.ty(list));
            value = self.byte(value, if of_bytes { "bytes must be in range(0, 256)" } else { ONE_BYTE });
        }
        self.emit(Op::Put(items, place, value, slot), Type::Nothing);
    }

    fn set_length(&mut self, list: Val, length: Val) {
        self.emit(Op::SetLength(list, length), Type::Nothing);
        self.forget(list, What::Part(Part::Length));
        self.remember(list, What::Part(Part::Length), length);
    }

    /// A new list, whose items aren't set yet.
    fn new_list(&mut self, ty: Type, length: Val) -> Val {
        let Type::Ref(shape) = ty else { unreachable!("this is the type of a list") };
        let number = self.int(shape.0.into());
        let list = self.routine(Routine::ListNew, &[number, length], ty);
        self.remember(list, What::Part(Part::Length), length);
        list
    }

    /// Looks for circles when a new list has all of its items. Before that, a `__del__` could change what
    /// they come from.
    fn with_all_items(&mut self, list: Val) -> Val {
        if self.program.ends {
            self.routine(Routine::FindCircles, &[], Type::Nothing);
        }
        list
    }

    /// `[a, b, c]`
    pub fn literal(&mut self, ty: Type, items: &[ExprId]) -> Val {
        let tree = self.program.tree;
        match items {
            [one] if let Expr::Spread(items) = tree[*one] => {
                let source = self.source(items);
                return self.as_list(ty, &source);
            }
            _ if items.iter().any(|&item| matches!(tree[item], Expr::Spread(_))) => {
                let zero = self.int(0);
                let list = self.new_list(ty, zero);
                for &item in items {
                    if let Expr::Spread(more) = tree[item] {
                        self.extend(list, more);
                    } else {
                        let value = self.argument(item);
                        self.append(list, value);
                    }
                }
                return self.with_all_items(list);
            }
            _ => {}
        }
        if items.len() > AT_ONCE && !items.iter().all(|&item| self.is_constant(item)) {
            // If a value fails, only the list has to go away, and not each value before it.
            let length = self.int(items.len() as i64);
            let list = self.new_list(ty, length);
            self.clean(list);
            for (index, &item) in items.iter().enumerate() {
                let value = self.argument(item);
                let place = self.int(index as i64);
                self.fill(list, place, value);
            }
            return self.with_all_items(list);
        }
        let values: Vec<Val> = items.iter().map(|&i| self.argument(i)).collect();
        self.list_of(ty, &values)
    }

    pub fn list_of(&mut self, ty: Type, values: &[Val]) -> Val {
        let length = self.int(values.len() as i64);
        let list = self.new_list(ty, length);
        for (index, &value) in values.iter().enumerate() {
            let place = self.int(index as i64);
            self.fill(list, place, value);
        }
        self.with_all_items(list)
    }

    /// The parts of `[item] * count`, in the order in which they are written.
    pub fn repeated(&self, id: ExprId) -> Option<(ExprId, ExprId, bool)> {
        let tree = self.program.tree;
        let Expr::Binary(BinaryOp::Mul, left, right) = tree[id] else { return None };
        let single = |id| match tree[id] {
            Expr::List(items) | Expr::Tuple(items) if items.len == 1 => Some(tree.items[items.start as usize]),
            _ => None,
        };
        single(left).map(|item| (item, right, true)).or_else(|| single(right).map(|item| (item, left, false)))
    }

    /// `[item] * count`
    pub fn repeat_item(&mut self, ty: Type, (item, count, item_first): (ExprId, ExprId, bool)) -> Val {
        let (item, count) = if item_first {
            let item = self.value(item);
            (item, self.value(count))
        } else {
            let count = self.value(count);
            (self.value(item), count)
        };
        let count = self.widen(count);
        let length = self.at_least_zero(count);
        let list = self.new_list(ty, length);
        let zero = self.int(0);
        self.rounds(zero, High::Fixed(count), &[], &Mutations::default(), |b, index, _| {
            b.fill(list, index, item);
            vec![]
        });
        self.with_all_items(list)
    }

    /// `list[start:stop]`, if `changes` leave that list alone.
    fn part_of_list(&mut self, items: ExprId, changes: &Mutations) -> Option<Source> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let Expr::Item { object, index } = tree[items] else { return None };
        let Expr::Slice(bounds) = tree[index] else { return None };
        let of = checked.known.sure(checked.ty(object));
        let step = tree.items[bounds.range()].get(2);
        let goes_by_one = step.is_none_or(|&step| matches!(tree[step], Expr::NoneValue | Expr::Int(1)));
        if !goes_by_one || self.computed(items).is_some() || !matches!(of, Ty::List(_)) {
            return None;
        }
        let list = self.sure(object, Failure::NoneItems, "'NoneType' object is not subscriptable");
        // Without a copy, objects outside of the slice would stay until the loop is over.
        let is_same = |b: &Self, what| !b.can_change(changes, list, what) && !b.can_end(b.f.ty(list));
        if !is_same(self, What::Items) || !is_same(self, What::Part(Part::Length)) {
            let part = self.slice(items, list, index);
            return Some(Source::List(part));
        }
        let [start, stop, _] = self.bounds(index);
        let length = self.part(Part::Length, list);
        let [from, to] = [start, stop].map(|bound| self.place_of_bound(bound, length));
        let count = self.emit(Op::Binary(Binary::Sub, to, from), Type::Int);
        let count = self.at_least_zero(count);
        Some(Source::Slice { list, from, count, is_back: false })
    }

    /// Where a slice really starts or stops: the place in the list, or right after its end.
    fn place_of_bound(&mut self, bound: Val, length: Val) -> Val {
        let known = self.known_int(bound);
        if known == Some(i64::MAX) {
            return length;
        }
        let is_below = self.compare_ints(Order::Lt, bound, length);
        let place = self.emit(Op::Select(is_below, bound, length), Type::Int);
        if known.is_some_and(|bound| bound >= 0) {
            return if known == Some(0) { bound } else { place };
        }
        // It is at most the length, so this always fits.
        let counted = self.emit(Op::Binary(Binary::Add, place, length), Type::Int);
        if known.is_some() {
            return self.at_least_zero(counted);
        }
        let zero = self.int(0);
        let is_from_end = self.compare_ints(Order::Lt, bound, zero);
        let place = self.emit(Op::Select(is_from_end, counted, place), Type::Int);
        self.at_least_zero(place)
    }

    fn at_least_zero(&mut self, value: Val) -> Val {
        if let Some(value) = self.known_int(value) {
            return self.int(value.max(0));
        }
        let zero = self.int(0);
        let is_above = self.compare_ints(Order::Gt, value, zero);
        self.emit(Op::Select(is_above, value, zero), Type::Int)
    }

    /// What `for ... in items` goes over.
    pub fn source(&mut self, items: ExprId) -> Source {
        self.source_for(items, None)
    }

    /// The same for a loop that starts right away, and changes this. It doesn't need the list that
    /// a slice would make, if nobody can tell.
    pub fn source_for(&mut self, items: ExprId, changes: Option<&Mutations>) -> Source {
        let tree = self.program.tree;
        if let Some(changes) = changes
            && let Some(part) = self.at(tree.span(items), |b| b.part_of_list(items, changes))
        {
            return part;
        }
        if let Expr::Name(name) = tree[items]
            && let Some((_, source)) = self.scope.sources.iter().find(|source| source.0 == name)
        {
            return source.clone();
        }
        let known = &self.program.checked.known;
        if let Some(&iteration) = self.program.checked.iterators.get(&items) {
            if let Expr::Pause { how: Pause::Items, value } = tree[items] {
                return self.async_iterator(value, iteration);
            }
            return self.iterator(items, iteration);
        }
        let whole = self.program.checked.ty(items);
        if let Ty::Class(class) = whole
            && known.range == Some(class)
        {
            let range = self.list_value(items);
            return self.numbers_of(range, class, tree.span(items));
        }
        let Ty::Each(_) = whole else {
            let span = tree.span(items);
            if let (Expr::Set(all), None) = (tree[items], self.computed(items)) {
                let set = self.set_display(self.program.ty(items), &tree.items[all.range()], false);
                return self.map_source(set, Entry::Key, span);
            }
            let list = known.each_part(whole).map(|part| known.list_with(part).expect("the checker made this type"));
            // Nobody else sees a tuple that is written right here, so only its items are needed.
            if let (Some(_), Expr::Tuple(all)) = (list, tree[items])
                && let all = &tree.items[all.range()]
                && !all.iter().any(|&item| matches!(tree[item], Expr::Spread(_)))
            {
                let parts: Vec<Val> = all.iter().map(|&item| self.side(item)).collect();
                return Source::List(self.list_of(self.program.forms.machine(self.program.checked, list), &parts));
            }
            let value = self.list_value(items);
            if self.is_map(value) {
                return self.map_source(value, Entry::Key, span);
            }
            if self.is_union(value) {
                self.each_choice(value, &mut |b, part| {
                    if b.is_map(part) {
                        b.map_source(part, Entry::Key, span);
                    }
                    part
                });
                let item = self.program.forms.machine(self.program.checked, known.item_in(whole));
                return Source::OneOf { whole: value, item, back: None, span };
            }
            let Some(list) = list else { return Source::List(value) };
            let count = known.parts(whole).unwrap_or_default().len() as u32;
            let parts: Vec<Val> = (0..count).map(|index| self.field(value, index)).collect();
            return Source::List(self.list_of(self.program.forms.machine(self.program.checked, Some(list)), &parts));
        };
        if let Some(generator) = self.called_generator(items) {
            return generator;
        }
        if let Expr::Method { name, args } = tree[items] {
            let map = tree.args[args.start as usize].value;
            let text = format!("'NoneType' object has no attribute '{}'", tree.symbols.name(name));
            let map = self.sure(map, Failure::NoneAttribute, &text);
            let of = match tree.symbols.name(name) {
                "keys" => Entry::Key,
                "values" => Entry::Value,
                _ => Entry::Pair(self.program.forms.machine(self.program.checked, known.item(whole))),
            };
            return self.map_source(map, of, tree.span(items));
        }
        let Expr::Call { callee, args } = tree[items] else { return Source::Each(items) };
        let args = &tree.args[args.range()];
        let item = self.program.forms.machine(self.program.checked, known.item(whole));
        match callee.builtin() {
            Some(Builtin::Zip) => {
                // What comes after a slice could change the list too.
                let changes = changes.filter(|_| args.iter().all(|a| self.is_quiet(a.value)));
                return Source::Zip(item, args.iter().map(|a| self.source_for(a.value, changes)).collect());
            }
            Some(Builtin::Iter) => return self.source(args[0].value),
            Some(Builtin::Enumerate) => {
                let changes = changes.filter(|_| args[1..].iter().all(|a| self.is_quiet(a.value)));
                let source = self.source_for(args[0].value, changes);
                let start = args.get(1).map(|start| self.value(start.value));
                let start = start.unwrap_or_else(|| self.int(0));
                let start = self.widen(start);
                return Source::Counted(item, start, Box::new(source));
            }
            Some(Builtin::Reversed) => {
                return match self.source_for(args[0].value, changes) {
                    Source::Slice { list, from, count, is_back } => {
                        let way = if is_back { Binary::Sub } else { Binary::Add };
                        let from = self.emit(Op::Binary(way, from, count), Type::Int);
                        Source::Slice { list, from, count, is_back: !is_back }
                    }
                    Source::Map { map, of, span } => {
                        Source::BackMap { map, of, span, length: self.part(Part::Length, map) }
                    }
                    Source::List(list) => Source::Back { list, length: self.part(Part::Length, list) },
                    Source::OneOf { whole, item, span, .. } => {
                        let back = Some(self.part(Part::Length, whole));
                        Source::OneOf { whole, item, back, span }
                    }
                    Source::Numbers(low, high) => {
                        let one = self.int(1);
                        let [first, end] =
                            [high, low].map(|v| self.emit(Op::Binary(Binary::CheckedSub, v, one), Type::Int));
                        Source::Down(first, end)
                    }
                    Source::Down(first, low) => {
                        let one = self.int(1);
                        let [first, end] =
                            [low, first].map(|v| self.emit(Op::Binary(Binary::CheckedAdd, v, one), Type::Int));
                        Source::Numbers(first, end)
                    }
                    Source::Steps { first, step, count, .. } => {
                        // From the last number back to the first one, before the one that would come next.
                        let (one, zero) = (self.int(1), self.int(0));
                        let rounds = self.emit(Op::Binary(Binary::Sub, count, one), Type::Int);
                        let way = self.emit(Op::Binary(Binary::Mul, rounds, step), Type::Int);
                        let last = self.emit(Op::Binary(Binary::Add, first, way), Type::Int);
                        let back = self.emit(Op::Binary(Binary::CheckedSub, zero, step), Type::Int);
                        let high = self.emit(Op::Binary(Binary::CheckedSub, first, step), Type::Int);
                        Source::Steps { first: last, high, step: back, count }
                    }
                    source @ (Source::Yields { .. } | Source::Next { .. }) => source,
                    _ => unreachable!("the checker only allows what has an end"),
                };
            }
            _ => {}
        }
        let args: Vec<Val> = args.iter().map(|a| self.value(a.value)).collect();
        let (low, high, step) = match args[..] {
            [high] => return Source::Numbers(self.int(0), high),
            [low, high] => return Source::Numbers(low, high),
            [low, high, step] => (low, high, step),
            _ => unreachable!("the checker counts the arguments"),
        };
        self.numbers(low, high, step, tree.span(items))
    }

    /// The numbers of a `range` that is a value.
    fn numbers_of(&mut self, range: Val, class: u16, span: Span) -> Source {
        // The order of its attributes in the library.
        let [low, high, step] = [0, 1, 2].map(|index| self.get(range, class, index));
        self.numbers(low, high, step, span)
    }

    /// The numbers of a `range` with a step.
    fn numbers(&mut self, low: Val, high: Val, step: Val, span: Span) -> Source {
        match self.known_int(step) {
            Some(1) => return Source::Numbers(low, high),
            Some(-1) => return Source::Down(low, high),
            _ => {}
        }
        let count = self.at(span, |b| {
            b.not_zero(step, Failure::ZeroStep);
            b.routine(Routine::RangeLength, &[low, high, step], Type::Int)
        });
        Source::Steps { first: low, high, step, count }
    }

    /// What a source gives in a round, for those that can say it without the rounds before.
    pub fn nth(&mut self, source: &Source, round: Val) -> Val {
        match *source {
            Source::Numbers(low, _) if self.known_int(low) == Some(0) => round,
            Source::Numbers(low, _) => self.emit(Op::Binary(Binary::Add, low, round), Type::Int),
            Source::Down(first, _) => self.emit(Op::Binary(Binary::Sub, first, round), Type::Int),
            Source::Steps { first, step, .. } => {
                let way = self.emit(Op::Binary(Binary::Mul, round, step), Type::Int);
                self.emit(Op::Binary(Binary::Add, first, way), Type::Int)
            }
            Source::List(list) => self.item(list, round),
            Source::Back { list, length } => {
                let place = self.counted_back(length, round);
                self.item(list, place)
            }
            Source::Slice { list, from, is_back: false, .. } => {
                let place = self.emit(Op::Binary(Binary::Add, from, round), Type::Int);
                self.item(list, place)
            }
            Source::Slice { list, from, .. } => {
                let place = self.counted_back(from, round);
                self.item(list, place)
            }
            Source::OneOf { whole, item, back, .. } => {
                let place = back.map_or(round, |length| self.counted_back(length, round));
                self.each_choice(whole, &mut |b, part| {
                    let found = if b.is_map(part) { b.nth_entry(part, Entry::Key, place) } else { b.item(part, place) };
                    b.fit(found, item)
                })
            }
            Source::Map { map, of, .. } => self.nth_entry(map, of, round),
            Source::BackMap { map, of, length, .. } => {
                let place = self.counted_back(length, round);
                self.nth_entry(map, of, place)
            }
            Source::Zip(ty, ref parts) => {
                let parts: Vec<Val> = parts.iter().map(|part| self.nth(part, round)).collect();
                self.tuple(ty, &parts)
            }
            Source::Counted(ty, start, ref items) => {
                let number = match self.known_int(start) {
                    Some(0) => round,
                    _ => self.emit(Op::Binary(Binary::CheckedAdd, round, start), Type::Int),
                };
                let item = self.nth(items, round);
                self.tuple(ty, &[number, item])
            }
            Source::Each(_)
            | Source::Bound { .. }
            | Source::Yields { .. }
            | Source::Object(..)
            | Source::Next { .. }
            | Source::Async { .. } => {
                unreachable!("only `push` can do this")
            }
        }
    }

    /// Whether a source can say what it gives in some round without the rounds before.
    pub fn has_places(&self, source: &Source) -> bool {
        match source {
            Source::Each(_)
            | Source::Bound { .. }
            | Source::Yields { .. }
            | Source::Object(..)
            | Source::Next { .. }
            | Source::Async { .. } => false,
            Source::Counted(_, _, items) => self.has_places(items),
            Source::Zip(_, parts) => parts.iter().all(|part| self.has_places(part)),
            _ => true,
        }
    }

    /// The place of an item, counted from the last one.
    pub fn counted_back(&mut self, length: Val, round: Val) -> Val {
        let one = self.int(1);
        let last = self.emit(Op::Binary(Binary::Sub, length, one), Type::Int);
        self.emit(Op::Binary(Binary::Sub, last, round), Type::Int)
    }

    /// Calls `body` with each item, the number of the round, and what the round before left.
    /// Returns what the last one leaves.
    pub fn go_over(
        &mut self,
        source: &Source,
        start: &[Val],
        changes: &Mutations,
        body: Round<'_, 'c, 'a>,
    ) -> Vec<Val> {
        if !self.has_places(source) {
            return self.with_slots(start, |b, slots| {
                b.push(source, slots, changes, &mut |b, item| {
                    let left = body(b, item, None, &b.values(slots));
                    b.set_all(slots, &left);
                });
            });
        }
        let zero = self.int(0);
        match *source {
            Source::Numbers(low, high) => self.rounds(low, High::Fixed(high), start, changes, |b, number, state| {
                let round = match b.known_int(low) {
                    Some(0) => number,
                    _ => b.emit(Op::Binary(Binary::Sub, number, low), Type::Int),
                };
                body(b, number, Some(round), state)
            }),
            Source::Down(first, low) => {
                let count = self.emit(Op::Binary(Binary::CheckedSub, first, low), Type::Int);
                self.rounds(zero, High::Fixed(count), start, changes, |b, round, state| {
                    let number = b.emit(Op::Binary(Binary::Sub, first, round), Type::Int);
                    body(b, number, Some(round), state)
                })
            }
            Source::Steps { first, step, count, .. } => {
                let start: Vec<Val> = [first].iter().chain(start).copied().collect();
                let mut end = self.rounds(zero, High::Fixed(count), &start, changes, |b, round, state| {
                    let mut left = body(b, state[0], Some(round), &state[1..]);
                    left.insert(0, b.emit(Op::Binary(Binary::Add, state[0], step), Type::Int));
                    left
                });
                end.split_off(1)
            }
            _ => {
                let high = self.end_of(source, changes);
                self.rounds(zero, high, start, changes, |b, round, state| {
                    let item = b.nth(source, round);
                    body(b, item, Some(round), state)
                })
            }
        }
    }

    /// What computing a comprehension changes, once it has its first source.
    pub fn changes_of(&mut self, each: ExprId, id: ExprId) -> Mutations {
        let Expr::Each { target, .. } = self.program.tree[each] else { unreachable!("this is always its first part") };
        self.changes_in(each.index() + 1..id.index(), 0..0, Some(target.sym))
    }

    /// Which round a loop doesn't get to any more. Python looks at the length of a list
    /// before every round.
    pub fn end_of(&mut self, source: &Source, changes: &Mutations) -> High {
        let can_change = |b: &Self, list| b.can_change(changes, list, What::Part(Part::Length));
        match *source {
            Source::Numbers(low, high) => High::Fixed(match self.known_int(low) {
                Some(0) => high,
                _ => self.emit(Op::Binary(Binary::CheckedSub, high, low), Type::Int),
            }),
            Source::Down(first, low) => High::Fixed(self.emit(Op::Binary(Binary::CheckedSub, first, low), Type::Int)),
            Source::Steps { count, .. } | Source::Slice { count, .. } => High::Fixed(count),
            Source::List(list) if can_change(self, list) => High::Length(list),
            Source::List(list) => High::Fixed(self.part(Part::Length, list)),
            Source::Back { list, length } if can_change(self, list) => High::Back { list, length },
            Source::Back { length, .. } => High::Fixed(length),
            Source::Map { map, span, .. } | Source::BackMap { map, span, .. } => self.end_of_map(map, span, changes),
            Source::OneOf { whole, back, span, .. } => {
                let length = self.part(Part::Length, whole);
                let mut types = self.choices(self.f.ty(whole)).into_iter().flatten();
                let version = match types.any(|&ty| self.entry_types(ty).is_some()) {
                    true => self.each_choice(whole, &mut |b, part| {
                        if b.is_map(part) { b.part(Part::Version, part) } else { b.int(0) }
                    }),
                    false => self.int(0),
                };
                High::OneOf { whole, length, version, is_back: back.is_some(), span }
            }
            Source::Counted(_, _, ref items) => self.end_of(items, changes),
            Source::Each(_)
            | Source::Bound { .. }
            | Source::Yields { .. }
            | Source::Object(..)
            | Source::Next { .. }
            | Source::Async { .. } => {
                unreachable!("only `push` can do this")
            }
            Source::Zip(_, ref parts) => {
                let (mut first, mut others): (Option<Val>, Vec<High>) = (None, vec![]);
                for part in parts {
                    match self.end_of(part, changes) {
                        High::Fixed(end) => {
                            first = Some(first.map_or(end, |first| {
                                let is_less = self.compare_ints(Order::Lt, end, first);
                                self.emit(Op::Select(is_less, end, first), Type::Int)
                            }));
                        }
                        other => others.push(other),
                    }
                }
                match first {
                    Some(end) if others.is_empty() => High::Fixed(end),
                    first => High::First(first.map(High::Fixed).into_iter().chain(others).collect()),
                }
            }
        }
    }

    /// `[item for target in items if test]`
    pub fn comprehension(&mut self, id: ExprId) -> Val {
        let tree = self.program.tree;
        let Expr::Comprehension { each, test, item, .. } = tree[id] else { unreachable!("nothing else is one") };
        let Expr::Each { target, items } = tree[each] else { unreachable!("this is always its first part") };
        let ty = self.list_type(id);
        if let (Some(_), count) = self.way_of(id) {
            return self.collect_parts(&Source::Each(id), ty, count.into());
        }
        let is_more = matches!(tree[item], Expr::Comprehension { gives: Gives::Inner, .. });
        if test.is_some() || is_more || !self.sets_in(id).is_empty() {
            return self.collect(ty, &Source::Each(id), &Mutations::default(), |_, item| item);
        }
        let changes = self.changes_of(each, id);
        let source = self.source_for(items, Some(&changes));
        self.collect(ty, &source, &changes, |b, value| b.item_for(each, target, value, item))
    }

    /// The value of `item` while the name after `for` stands for `value`.
    fn item_for(&mut self, each: ExprId, target: Name, value: Val, item: ExprId) -> Val {
        let names = self.enter_names(each, target, value);
        let value = self.value(item);
        self.leave_each(names);
        value
    }

    /// Gives a value to the name after a `for`, or its parts to several names. Returns how
    /// many names that are.
    pub fn enter_names(&mut self, each: ExprId, target: Name, value: Val) -> usize {
        self.enter_each(each, target, value);
        let value = self.plain(each, value);
        self.wholes.push((each, Some(value)));
        let before = self.apart.len();
        // The names of the parts of an item come right after it.
        let tree = self.program.tree;
        let parts = tree.exprs[each.index() + 1..].iter().zip(each.index() + 1..);
        let mut names = 1;
        let is_part = |expr: &Expr| {
            matches!(expr, Expr::Part { .. } | Expr::PartOfMany { .. } | Expr::OtherParts { .. } | Expr::Bind { .. })
        };
        for (expr, id) in parts.take_while(|(expr, _)| is_part(expr)) {
            if let Expr::Bind { target, value } = *expr {
                let value = self.value(value);
                self.enter_each(ExprId::new(id), target, value);
                names += 1;
            }
        }
        self.apart.truncate(before);
        self.wholes.pop();
        names
    }

    /// Makes a list for `count` variables of what a comprehension gives away.
    pub fn collect_parts(&mut self, source: &Source, ty: Type, count: u16) -> Val {
        let zero = self.int(0);
        let list = self.new_list(ty, zero);
        let mut changes = Mutations::default();
        changes.own.push((list, self.number_of(list, What::Part(Part::Length))));
        self.go_over(source, &[], &changes, &mut |b, item, _, _| {
            if count > 0 {
                let (found, wanted) = (b.part(Part::Length, list), b.int(count.into()));
                let has_room = b.compare_ints(Order::Lt, found, wanted);
                b.is_as_many(has_room, None, wanted, false);
            }
            b.append(list, item);
            vec![]
        });
        self.with_all_items(list)
    }

    /// A tuple of any length whose parts have the form that another type wants.
    pub fn other_row(&mut self, row: Val, wanted: Type) -> Val {
        let (item, new_item) = (self.item_type(row), self.item_of_type(wanted));
        if item == new_item {
            return row;
        }
        self.collect(wanted, &Source::List(row), &Mutations::default(), |b, part| b.fit(part, new_item))
    }

    /// Makes a list of what `body` makes of each item.
    fn collect(
        &mut self,
        ty: Type,
        source: &Source,
        changes: &Mutations,
        mut body: impl FnMut(&mut Builder<'_, 'c, 'a>, Val) -> Val,
    ) -> Val {
        let end = if self.has_places(source) { Some(self.end_of(source, changes)) } else { None };
        let Some(High::Fixed(length)) = end else {
            let mut changes = changes.clone();
            let zero = self.int(0);
            let list = self.new_list(ty, zero);
            changes.own.push((list, self.number_of(list, What::Part(Part::Length))));
            self.go_over(source, &[], &changes, &mut |b, item, _, _| {
                let item = body(b, item);
                b.append(list, item);
                vec![]
            });
            return self.with_all_items(list);
        };
        let length = match source {
            Source::List(_) | Source::Steps { .. } | Source::Back { .. } => length,
            Source::Map { .. } | Source::BackMap { .. } => length,
            _ => self.at_least_zero(length),
        };
        let list = self.new_list(ty, length);
        self.clean(list);
        self.go_over(source, &[], changes, &mut |b, item, round, _| {
            let item = body(b, item);
            b.fill(list, round.expect("the source has places"), item);
            vec![]
        });
        self.with_all_items(list)
    }

    pub fn append(&mut self, list: Val, value: Val) {
        let length = self.part(Part::Length, list);
        let room = self.emit(Op::Part(Part::Room, list), Type::Int);
        let is_full = self.compare_ints(Order::Eq, length, room);
        let (full, go_on) = (self.new_block(), self.new_block());
        self.end(End::Branch(is_full, self.target(full), self.target(go_on)));
        self.start(full);
        self.routine(Routine::ListGrow, &[list], Type::Nothing);
        self.end(End::Jump(self.target(go_on)));
        self.start(go_on);
        self.forget(list, What::Part(Part::Items));
        self.remember(list, What::Part(Part::Length), length);
        self.fill(list, length, value);
        let one = self.int(1);
        let longer = self.emit(Op::Binary(Binary::Add, length, one), Type::Int);
        self.emit(Op::SetLength(list, longer), Type::Nothing);
        let items = self.part(Part::Items, list);
        self.forget(list, What::Part(Part::Length));
        self.remember(list, What::Part(Part::Length), longer);
        self.remember(list, What::Part(Part::Items), items);
    }

    /// Takes the last item out of a list.
    fn pop(&mut self, list: Val) -> Val {
        let length = self.part(Part::Length, list);
        let zero = self.int(0);
        let holds = self.compare_ints(Order::Gt, length, zero);
        self.check_list(list, holds, Failure::PopFromEmpty);
        let one = self.int(1);
        let last = self.emit(Op::Binary(Binary::Sub, length, one), Type::Int);
        let items = self.part(Part::Items, list);
        let item = self.item(list, last);
        self.set_length(list, last);
        self.remember(list, What::Part(Part::Items), items);
        if self.holds_objects(self.f.ty(item)) { self.release(item) } else { item }
    }

    /// Does something that can change the size of a list. A `bytearray` only allows that while
    /// there is no `memoryview` of it.
    pub fn resize<T>(&mut self, list: Val, change: impl FnOnce(&mut Self) -> T) -> T {
        let checked = self.program.checked;
        let resized = checked.viewed.as_ref().map(|viewed| viewed.resized);
        let Type::Ref(shape) = self.f.ty(list) else { return change(self) };
        let is_bytes = matches!(self.program.layouts().get(shape.0 as usize), Some(Layout::List(Type::Byte)));
        // Without a call that can be reached, nobody ever makes a view.
        let resized = resized.filter(|f| is_bytes && self.program.can_run(*f));
        let Some(resized) = resized else { return change(self) };
        let before = self.length(list);
        let result = change(self);
        if self.reachable {
            self.call_function(resized, &[list, before]);
        }
        result
    }

    pub fn list_method(&mut self, id: ExprId, method: ListMethod, list: Val, args: &[Arg]) -> Option<Val> {
        self.resize(list, |b| b.list_method_alone(id, method, list, args))
    }

    fn list_method_alone(&mut self, id: ExprId, method: ListMethod, list: Val, args: &[Arg]) -> Option<Val> {
        match method {
            ListMethod::Sort => {
                self.with_function_and(args, "reverse", |b, by| b.sort_in_place(id, list, by));
                return None;
            }
            ListMethod::Extend => {
                self.extend(list, args[0].value);
                return None;
            }
            _ => {}
        }
        let args: Vec<Val> = args.iter().map(|a| self.side(a.value)).collect();
        if self.tuple_parts(self.f.ty(list)).is_some() {
            return Some(self.look_in_parts(method, list, args[0]));
        }
        match method {
            ListMethod::Append => self.append(list, args[0]),
            ListMethod::Pop => {
                if let Some(&index) = args.first() {
                    let index = self.widen(index);
                    self.routine(Routine::ListLast, &[list, index], Type::Nothing);
                }
                return Some(self.pop(list));
            }
            ListMethod::Insert => {
                let index = self.widen(args[0]);
                if self.has_bytes(self.f.ty(list)) {
                    self.byte(args[1], ONE_BYTE);
                }
                let place = self.routine(Routine::ListOpen, &[list, index], Type::Int);
                self.forget(list, What::Part(Part::Length));
                self.fill(list, place, args[1]);
            }
            ListMethod::Index | ListMethod::Remove => {
                let is_index = method == ListMethod::Index;
                if self.has_bytes(self.f.ty(list)) {
                    self.byte(args[0], ONE_BYTE);
                }
                let mut between = self.everywhere();
                between.iter_mut().zip(&args[1..]).for_each(|(place, &given)| *place = self.widen(given));
                let (found, one) = (self.place_of(list, args[0], between), self.int(1));
                let holds = self.answer(found, true);
                self.check_list(list, holds, if is_index { Failure::NotInList } else { Failure::NothingToRemove });
                let place = self.emit(Op::Binary(Binary::Sub, found, one), Type::Int);
                if is_index {
                    return Some(place);
                }
                self.take_out(list, place);
            }
            ListMethod::Count => return Some(self.count(list, args[0])),
            ListMethod::Clear => {
                self.routine(Routine::ListClear, &[list], Type::Nothing);
                self.forget(list, What::Part(Part::Length));
            }
            ListMethod::Copy => return Some(self.copy_of(list, self.list_type(id))),
            ListMethod::Reverse => _ = self.routine(Routine::ListReverse, &[list], Type::Nothing),
            ListMethod::Sort | ListMethod::Extend => unreachable!("handled above"),
        }
        None
    }

    /// `parts.count(value)` or `parts.index(value)`, for a tuple with a known number of parts.
    fn look_in_parts(&mut self, method: ListMethod, tuple: Val, wanted: Val) -> Val {
        if method != ListMethod::Count && self.asks_in_turn(wanted, tuple) {
            let [place, none] = [self.first_part(wanted, tuple, 0), self.int(-1)];
            let is_there = self.compare_ints(Order::Ne, place, none);
            self.check_saying(is_there, Failure::NotInList, "tuple.index(x): x not in tuple");
            return place;
        }
        let (tests, unclear) = self.equal_to_parts(wanted, tuple);
        self.has_no_nan(unclear);
        let mut found = self.int(0);
        if method == ListMethod::Count {
            for (_, test) in tests {
                let one = self.widen(test);
                found = self.emit(Op::Binary(Binary::Add, found, one), Type::Int);
            }
            return found;
        }
        let all: Vec<Val> = tests.iter().map(|test| test.1).collect();
        let holds = self.combine(Binary::Or, &all);
        self.check_saying(holds, Failure::NotInList, "tuple.index(x): x not in tuple");
        // The first one counts, so it is looked at last.
        for (index, test) in tests.into_iter().rev() {
            let place = self.int(index.into());
            found = self.emit(Op::Select(test, place, found), Type::Int);
        }
        found
    }

    /// Whether a value is each of the parts of a tuple, without those that it can never be, and
    /// whether that depends on two NaN being the same object.
    fn equal_to_parts(&mut self, item: Val, tuple: Val) -> (Vec<(u32, Val)>, Option<Val>) {
        let count = self.tuple_parts(self.f.ty(tuple)).map_or(0, |parts| parts.len()) as u32;
        let (mut tests, mut unclear) = (vec![], vec![]);
        let asks_part = self.asks_in_turn(item, tuple);
        for index in 0..count {
            let part = self.field(tuple, index);
            if self.could_match(item, part) {
                let (a, b) = if asks_part { (part, item) } else { (item, part) };
                let found = self.matches(a, b, true);
                tests.push((index, found.equal));
                unclear.extend(found.unclear);
            }
        }
        let unclear = (!unclear.is_empty()).then(|| self.combine(Binary::Or, &unclear));
        (tests, unclear)
    }

    /// Whether an `__eq__` that gets a value or the parts of a tuple could tell if that happened
    /// after a part that is equal.
    fn asks_in_turn(&self, item: Val, tuple: Val) -> bool {
        [item, tuple].iter().any(|&value| self.program.can_notice_asking(self.f.ty(value)))
    }

    /// The place of the first part of a tuple that is equal to a value, or -1.
    fn first_part(&mut self, item: Val, tuple: Val, from: u32) -> Val {
        let count = self.tuple_parts(self.f.ty(tuple)).map_or(0, |parts| parts.len()) as u32;
        if from == count {
            return self.int(-1);
        }
        let part = self.field(tuple, from);
        if !self.could_match(item, part) {
            return self.first_part(item, tuple, from + 1);
        }
        let is_it = self.is_same_item(part, item);
        self.either(is_it, |b| b.int(from.into()), |b| b.first_part(item, tuple, from + 1))
    }

    /// Python also finds an object that is the same one, equal or not.
    fn has_no_nan(&mut self, unclear: Option<Val>) {
        if let Some(unclear) = unclear {
            let clear = self.not(unclear);
            self.check(clear, Failure::NanInList);
        }
    }

    /// Takes an item out of a list, whose place is known to be right.
    fn take_out(&mut self, list: Val, place: Val) {
        self.routine(Routine::ListLast, &[list, place], Type::Nothing);
        self.pop(list);
    }

    /// `del list[index]`
    pub fn delete(&mut self, list: Val, index: Val) {
        let place = self.index(list, index, Failure::AssignOutOfRange);
        self.resize(list, |b| b.take_out(list, place));
    }

    /// How many items are equal to a value.
    fn count(&mut self, list: Val, wanted: Val) -> Val {
        let ty = self.item_type(list);
        if let Some(found) = self.look_for_none(wanted, ty, 0, &mut |b, wanted| b.count(list, wanted)) {
            return found;
        }
        let wanted = self.fit(wanted, ty);
        if ty == Type::Float {
            // This stops where Python's answer depends on more than the value.
            let [start, stop] = self.everywhere();
            self.routine(Routine::ListHasFloat, &[list, wanted, start, stop], Type::Int);
        }
        let start = self.int(0);
        self.go_over(&Source::List(list), &[start], &Mutations::default(), &mut |b, item, _, count| {
            let is_equal = match b.is_union(item) || b.is_union(wanted) {
                true => b.equal_unions(CompareOp::Eq, item, wanted, true),
                false => b.compare(CompareOp::Eq, item, wanted),
            };
            let one = b.widen(is_equal);
            vec![b.emit(Op::Binary(Binary::Add, count[0], one), Type::Int)]
        })[0]
    }

    /// The argument with this name.
    fn named(&self, args: &[Arg], name: &str) -> Option<ExprId> {
        let tree = self.program.tree;
        args.iter().find(|a| a.name.is_some_and(|n| tree.name(n) == name)).map(|a| a.value)
    }

    /// Computes the `key` and another argument, in the order in which they are written.
    fn with_function_and<T>(
        &mut self,
        args: &[Arg],
        other: &str,
        code: impl FnOnce(&mut Self, (Option<ExprId>, Option<Val>)) -> T,
    ) -> T {
        let (key, other) = (self.named(args, "key"), self.named(args, other));
        let is_first = key.is_none() || other < key;
        let before = other.filter(|_| is_first).map(|other| self.side(other));
        let Some(key) = key else { return code(self, (None, before)) };
        self.with_function(key, |b| {
            let after = other.filter(|_| !is_first).map(|other| b.side(other));
            code(b, (Some(key), before.or(after)))
        })
    }

    /// `list.sort()`. While that runs, the list is empty for everybody else.
    fn sort_in_place(&mut self, id: ExprId, list: Val, by: (Option<ExprId>, Option<Val>)) {
        if !self.can_look_at(id, list, by.0) {
            return self.sort(id, list, by);
        }
        let hidden = self.routine(Routine::ListHide, &[list], self.f.ty(list));
        let change = |b: &mut Self| {
            b.forget(list, What::Part(Part::Length));
            b.forget(list, What::Part(Part::Items));
        };
        change(self);
        let is_same = self.while_changed(
            |b| b.sort(id, hidden, by),
            |b| {
                let is_same = b.routine(Routine::ListShow, &[list, hidden], Type::Bool);
                change(b);
                is_same
            },
        );
        self.check(is_same, Failure::ListChanged);
    }

    /// Whether a `key` or a method that compares could look at the list that they sort.
    fn can_look_at(&self, id: ExprId, list: Val, key: Option<ExprId>) -> bool {
        let (tree, program) = (self.program.tree, self.program);
        let Type::Ref(shape) = self.f.ty(list) else { unreachable!("this is a list") };
        let asks = |ty: Type| [Hook::Before, Hook::Equal].iter().any(|&hook| program.can_ask(hook, ty));
        let Some(key) = key else { return asks(self.keys_of(id, self.item_type(list))) };
        let (_, target, item) = self.key_of(key);
        let has_it = |id: ExprId| match program.machine(program.checked.types[id.index()].into()) {
            Type::Ref(all) | Type::Value(all) => program.shapes.reach[all.0 as usize].has(shape.0.into()),
            _ => false,
        };
        asks(self.keys_of(key, program.ty(item)))
            || self.runs_code(item)
            || (tree.first_of(item)..=item.index())
                .map(ExprId::new)
                .any(|id| !matches!(tree[id], Expr::Name(name) if name == target.sym) && has_it(id))
    }

    /// Sorts a list by itself or by its `key`.
    fn sort(&mut self, id: ExprId, list: Val, (key, reverse): (Option<ExprId>, Option<Val>)) {
        let checked = self.program.checked;
        let by = match (checked.helpers.get(&Place::Whole(key.unwrap_or(id))), key) {
            (Some(helper), _) => Some(helper.wanted),
            (None, Some(key)) => checked.known.item(checked.ty(key)),
            (None, None) => None,
        };
        let keys = by.map_or(list, |by| {
            let ty = self.program.forms.machine(checked, checked.known.list_with(by));
            let changes = self.changes_of_key(id, key);
            self.collect(ty, &Source::List(list), &changes, |b, item| b.by_key(id, key, item))
        });
        let is_forward = reverse.is_none_or(|reverse| self.f.op(reverse) == Op::Bool(false));
        let is_plain = matches!(self.item_type(list), Type::Int | Type::Float | Type::Bool);
        if by.is_none() && is_forward && is_plain {
            self.routine(Routine::ListSort, &[list], Type::Nothing);
        } else {
            let reverse = reverse.map(|reverse| self.widen(reverse)).unwrap_or_else(|| self.int(0));
            self.routine(Routine::ListSortBy, &[list, keys, reverse], Type::Nothing);
        }
    }

    /// The parts of a `key`: what gives an item its name, that name, and the value.
    fn key_of(&self, key: ExprId) -> (ExprId, Name, ExprId) {
        let tree = self.program.tree;
        let Expr::Comprehension { each, item, .. } = tree[key] else { unreachable!("the parser makes this") };
        let Expr::Each { target, .. } = tree[each] else { unreachable!("this is always its first part") };
        (each, target, item)
    }

    /// By what the items of a call are put in order: its `key` or themselves, and for an `Any`
    /// what the library makes of that.
    fn by_key(&mut self, id: ExprId, key: Option<ExprId>, value: Val) -> Val {
        let by = key.map_or(value, |key| {
            let (each, target, item) = self.key_of(key);
            match self.way_of(key).0 {
                Some(Way::Lambda) => self.framed(LAMBDA, |b| b.item_for(each, target, value, item)),
                _ => self.item_for(each, target, value, item),
            }
        });
        self.helped(Place::Whole(key.unwrap_or(id)), &[by]).unwrap_or(by)
    }

    /// The type of that, for a call or a `key` that gives this type.
    fn keys_of(&self, id: ExprId, found: Type) -> Type {
        let helper = self.program.checked.helpers.get(&Place::Whole(id));
        helper.map_or(found, |helper| self.program.machine(Some(helper.wanted)))
    }

    fn changes_of_key(&mut self, id: ExprId, key: Option<ExprId>) -> Mutations {
        match key {
            Some(key) => self.changes_of(self.key_of(key).0, key),
            None if self.program.checked.helpers.contains_key(&Place::Whole(id)) => {
                self.changes_in(id.index()..id.index() + 1, 0..0, None)
            }
            None => Mutations::default(),
        }
    }

    /// `whole[start:stop:step]`
    pub fn slice(&mut self, id: ExprId, whole: Val, index: ExprId) -> Val {
        let tree = self.program.tree;
        let wanted = self.program.ty(id);
        let whole = self.as_row(whole, wanted).unwrap_or(whole);
        if let Some(parts) = self.tuple_parts(self.f.ty(whole)) {
            let places = tree.slice_of(index, parts.len()).expect("the checker made a row of the others");
            let parts: Vec<Val> = places.into_iter().map(|place| self.field(whole, place as u32)).collect();
            return self.tuple(wanted, &parts);
        }
        let bounds = self.bounds(index);
        self.slice_between(whole, bounds, wanted)
    }

    fn slice_between(&mut self, whole: Val, bounds: [Val; 3], wanted: Type) -> Val {
        let ty = self.f.ty(whole);
        if self.is_union(whole) {
            return self.each_choice(whole, &mut |b, part| {
                let part = b.slice_between(part, bounds, b.f.ty(part));
                b.fit(part, ty)
            });
        }
        let routine = if self.is_text(whole) { Routine::TextSlice } else { Routine::ListSlice };
        let [start, stop, step] = bounds;
        let part = self.routine(routine, &[whole, start, stop, step], if ty.is_ref() { wanted } else { ty });
        self.become_like(part, whole);
        part
    }

    /// `list[index]` for anything that has items, but for a tuple whose parts have different types.
    pub fn item_at(&mut self, list: Val, (index, id): (Val, ExprId), wanted: Type) -> Val {
        if self.is_union(list) {
            return self.each_choice(list, &mut |b, list| {
                let item = b.item_at(list, (index, id), wanted);
                b.fit(item, wanted)
            });
        }
        if self.is_map(list) {
            let place = self.place_of_key(list, index, id);
            let value = self.value_at(list, place);
            return self.fit(value, wanted);
        }
        if let Some(parts) = self.tuple_parts(self.f.ty(list)) {
            // The checker wants a plain number for these.
            let place = self.known_int(index).expect("it was written like that");
            return self.field(list, if place < 0 { parts.len() as i64 + place } else { place } as u32);
        }
        let failure = if self.is_text(list) { Failure::TextOutOfRange } else { Failure::IndexOutOfRange };
        let place = self.index(list, index, failure);
        self.item(list, place)
    }

    /// The part of a tuple that has this number, in the form that all parts have in common.
    pub fn any_part(&mut self, id: ExprId, (tuple, from): (Val, ExprId), index: Val) -> Val {
        let count = self.tuple_parts(self.f.ty(tuple)).map_or(0, |parts| parts.len()) as u32;
        let parts: Vec<Val> = (0..count).map(|at| self.field(tuple, at)).collect();
        let (checked, ty) = (self.program.checked, self.program.ty(id));
        let list = checked.known.each_part(checked.ty(from)).and_then(|part| checked.known.list_with(part));
        // Written out numbers can be a table in the program.
        let is_number = |&part: &Val| matches!(self.f.op(part), Op::Int(_) | Op::Float(_) | Op::Bool(_));
        if parts.iter().all(is_number) {
            let list = self.list_of(self.program.machine(list), &parts);
            let length = self.part(Part::Length, list);
            let place = self.place_in_tuple(length, index);
            return self.item(list, place);
        }
        let length = self.int(count.into());
        let place = self.place_in_tuple(length, index);
        self.part_between(place, &parts, 0, ty)
    }

    fn place_in_tuple(&mut self, length: Val, index: Val) -> Val {
        let (place, holds) = self.place_below(length, index);
        self.check_saying(holds, Failure::IndexOutOfRange, "tuple index out of range");
        place
    }

    /// The one of these parts that has the number `place`, if the first of them has the number `from`.
    fn part_between(&mut self, place: Val, parts: &[Val], from: usize, ty: Type) -> Val {
        if let &[part] = parts {
            return self.fit(part, ty);
        }
        let (first, second) = parts.split_at(parts.len() / 2);
        let middle = self.int((from + first.len()) as i64);
        let is_below = self.compare_ints(Order::Lt, place, middle);
        self.either(
            is_below,
            |b| b.part_between(place, first, from, ty),
            |b| b.part_between(place, second, from + first.len(), ty),
        )
    }

    /// `list[start:stop:step] = more`, or `del list[start:stop:step]`
    pub fn replace(&mut self, list: Val, more: Option<Val>, [start, stop, step]: [Val; 3]) {
        let ty = self.f.ty(list);
        let more = match more {
            Some(more) => self.as_replacement(more, ty),
            None => self.emit(Op::Null, ty),
        };
        self.resize(list, |b| {
            b.routine(Routine::ListReplace, &[list, more, start, stop, step], Type::Nothing);
            b.forget(list, What::Part(Part::Length));
            b.forget(list, What::Part(Part::Items));
        });
    }

    /// The items of a list, a tuple, a `range` or a text for a part of a list with this type.
    fn as_replacement(&mut self, more: Val, ty: Type) -> Val {
        let found = self.f.ty(more);
        if let Some(parts) = self.tuple_parts(found) {
            let parts: Vec<Val> = (0..parts.len() as u32).map(|index| self.field(more, index)).collect();
            return self.list_of(ty, &parts);
        }
        let known = &self.program.checked.known;
        let range = known.range.filter(|&class| found == self.program.machine(Some(Ty::Class(class))));
        if let Some(class) = range {
            let source = self.numbers_of(more, class, Span::default());
            return self.as_list(ty, &source);
        }
        if self.has_bytes(ty) || found != ty { self.as_list(ty, &Source::List(more)) } else { more }
    }

    /// The numbers in `start:stop:step`, or in a `slice`.
    pub fn bounds(&mut self, index: ExprId) -> [Val; 3] {
        let tree = self.program.tree;
        let given = match (tree[index], self.program.checked.ty(index)) {
            (Expr::Slice(bounds), _) => {
                let bounds = &tree.items[bounds.range()];
                [0, 1, 2].map(|at| self.value_or_nothing(bounds[at]))
            }
            (_, Ty::Class(class)) => {
                let object = self.side(index);
                // The order of its attributes in the library.
                [0, 1, 2].map(|at| Some(self.get(object, class, at)))
            }
            _ => unreachable!("nothing else is a slice"),
        };
        self.bounds_with(given)
    }

    fn bounds_with(&mut self, bounds: [Option<Val>; 3]) -> [Val; 3] {
        // Each with a test if it can be `None`, which is the same as one that is left out.
        let mut given = [None; 3];
        for (given, bound) in given.iter_mut().zip(bounds) {
            *given = bound.map(|value| match self.is_maybe(self.f.ty(value)) {
                _ if self.is_union(value) => {
                    let is_there = self.is_none(value, false);
                    let whole = |b: &mut Self| b.each_number(value, Type::Int, &mut |b, value| b.widen(value));
                    (self.either(is_there, whole, |b| b.int(0)), Some(is_there))
                }
                Some(_) => {
                    let (is_there, value) = (self.field(value, 0), self.field(value, 1));
                    (self.widen(value), Some(is_there))
                }
                None => (self.widen(value), None),
            });
        }
        let or_else = |b: &mut Self, bound: Option<(Val, Option<Val>)>, other: &mut dyn FnMut(&mut Self) -> Val| {
            let Some((value, is_there)) = bound else { return other(b) };
            let Some(is_there) = is_there else { return value };
            let other = other(b);
            b.emit(Op::Select(is_there, value, other), Type::Int)
        };
        let step = or_else(self, given[2], &mut |b| b.int(1));
        // What is left out is as far as it goes, and which end that is depends on the step.
        let open = |b: &mut Self, at_start: bool| {
            let [low, high] = [i64::MIN, i64::MAX].map(|end| b.int(end));
            match b.known_int(step) {
                Some(step) if (step < 0) == at_start => high,
                Some(_) => low,
                None => {
                    let zero = b.int(0);
                    let is_back = b.compare_ints(Order::Lt, step, zero);
                    let (back, forward) = if at_start { (high, low) } else { (low, high) };
                    b.emit(Op::Select(is_back, back, forward), Type::Int)
                }
            }
        };
        let start = or_else(self, given[0], &mut |b| open(b, true));
        let stop = or_else(self, given[1], &mut |b| open(b, false));
        self.not_zero(step, Failure::ZeroSliceStep);
        [start, stop, step]
    }

    /// A new list with what is between two places of this one.
    pub fn rest_of(&mut self, list: Val, [start, stop]: [Val; 2], ty: Type) -> Val {
        let (own, step) = (self.f.ty(list), self.int(1));
        let is_like_it = self.look_same(own, ty);
        let rest = self.routine(Routine::ListSlice, &[list, start, stop, step], if is_like_it { ty } else { own });
        if !is_like_it {
            return self.as_list(ty, &Source::List(rest));
        }
        self.become_like(rest, list);
        rest
    }

    pub fn length_of_list(&self, list: Val) -> (Val, u32) {
        (list, self.number_of(list, What::Part(Part::Length)))
    }

    pub fn extend(&mut self, list: Val, more: ExprId) {
        let source = self.source(more);
        self.extend_with(list, &source);
        self.forget(list, What::Part(Part::Length));
    }

    fn extend_with(&mut self, list: Val, source: &Source) {
        match *source {
            Source::List(more) if self.f.ty(more) == self.f.ty(list) || self.have_bytes(more, list) => {
                self.routine(Routine::ListExtend, &[list, more], Type::Nothing);
            }
            Source::OneOf { whole, back: None, .. }
                if let Some(all) = self.choices(self.f.ty(whole))
                    && let Some(place) = all.iter().position(|&ty| ty == self.f.ty(list)) =>
            {
                // It can be the same list, which only counts as it was before.
                let tag = self.tag(whole);
                let is_same = self.has_tag(tag, self.f.ty(list));
                let same = |b: &mut Self| {
                    let more = b.choice(whole, place);
                    b.extend_with(list, &Source::List(more));
                    b.int(0)
                };
                let other = |b: &mut Self| {
                    b.append_each(list, source);
                    b.int(0)
                };
                self.either(is_same, same, other);
            }
            _ => self.append_each(list, source),
        }
    }

    fn append_each(&mut self, list: Val, source: &Source) {
        let changes = Mutations { own: vec![self.length_of_list(list)], ..Mutations::default() };
        self.go_over(source, &[], &changes, &mut |b, item, _, _| {
            b.append(list, item);
            vec![]
        });
    }

    /// `list *= count`
    pub fn repeat_in_place(&mut self, list: Val, count: ExprId) {
        let count = self.value(count);
        let count = self.widen(count);
        let all = self.routine(Routine::ListRepeat, &[list, count], self.f.ty(list));
        let everything = self.bounds_with([None; 3]);
        self.replace(list, Some(all), everything);
    }

    /// `list + list` and `list * count`
    pub fn list_operator(&mut self, op: BinaryOp, left: Val, right: Val, whole: Type) -> Val {
        if op == BinaryOp::Add {
            let types = [left, right].map(|side| self.f.ty(side));
            let left = self.as_row(left, types[1]).unwrap_or(left);
            let right = self.as_row(right, types[0]).unwrap_or(right);
            let both = self.routine(Routine::ListConcat, &[left, right], whole);
            self.become_like(both, left);
            return both;
        }
        let is_number = matches!(self.f.ty(right), Type::Int | Type::Bool);
        let (list, count) = if is_number { (left, right) } else { (right, left) };
        let list = self.as_row(list, whole).unwrap_or(list);
        let count = self.widen(count);
        self.routine(Routine::ListRepeat, &[list, count], self.f.ty(list))
    }

    /// `item in list`, or `item not in list`
    pub fn contains(&mut self, item: Val, list: Val, is: bool) -> Val {
        if self.is_union(list) {
            let op = if is { CompareOp::In } else { CompareOp::NotIn };
            return self.each_choice(list, &mut |b, list| b.compare(op, item, list));
        }
        if self.tuple_parts(self.f.ty(list)).is_some() {
            if self.asks_in_turn(item, list) {
                let [place, none] = [self.first_part(item, list, 0), self.int(-1)];
                return self.compare_ints(if is { Order::Ne } else { Order::Eq }, place, none);
            }
            let (tests, unclear) = self.equal_to_parts(item, list);
            let tests: Vec<Val> = tests.into_iter().map(|test| test.1).collect();
            let found = self.combine(Binary::Or, &tests);
            if let Some(unclear) = unclear {
                // Where another part is equal, that is all the same.
                let clear = self.not(unclear);
                let clear = self.emit(Op::Binary(Binary::Or, found, clear), Type::Bool);
                self.check(clear, Failure::NanInList);
            }
            return if is { found } else { self.emit(Op::Unary(Unary::Not, found), Type::Bool) };
        }
        let wanted = if self.is_map(list) { self.key_type(list) } else { self.item_type(list) };
        let types = self.choices(self.f.ty(item)).unwrap_or_default();
        let is_asked = types.iter().any(|&ty| self.only_known_later(ty, wanted))
            || self.is_map(list) && self.asks_for_hash(self.f.ty(item));
        if self.is_union(item) && self.choices(wanted).is_none() && !is_asked {
            let found = self.union_in(item, wanted, &mut |b, item| b.contains(item, list, true));
            return if is { found } else { self.not(found) };
        }
        if self.is_map(list) {
            return self.contains_key(item, list, is);
        }
        if self.have_bytes(item, list) {
            let [start, one] = [0, 1].map(|number| self.int(number));
            let end = self.part(Part::Length, list);
            let place = self.routine(Routine::BytesFind, &[list, item, start, end, start], Type::Int);
            let found = self.emit(Op::Binary(Binary::Add, place, one), Type::Int);
            return self.answer(found, is);
        }
        if self.has_bytes(self.f.ty(list)) {
            self.byte(item, ONE_BYTE);
        }
        let between = self.everywhere();
        let found = self.place_of(list, item, between);
        self.answer(found, is)
    }

    /// Whether something can be equal to something of another type because of the class that one of
    /// them has while the program runs.
    pub(crate) fn only_known_later(&self, ty: Type, other: Type) -> bool {
        let program = self.program;
        ty != other
            && (program.has_equals(ty) || program.has_equals(other) || program.related_strangers([ty, other]).is_some())
            && self.can_match(ty, other)
    }

    /// Whether both have bytes.
    fn have_bytes(&self, a: Val, b: Val) -> bool {
        self.has_bytes(self.f.ty(a)) && self.has_bytes(self.f.ty(b))
    }

    /// Looks for a value that can be `None` among items of another type. `None` is the same one in
    /// every type, so it is the `None` of the items, or `nowhere` if they are never `None`. Everything
    /// else is looked for without it. Nothing if the items can have such a value as it is.
    pub fn look_for_none(
        &mut self,
        value: Val,
        item: Type,
        nowhere: i64,
        find: &mut dyn FnMut(&mut Self, Val) -> Val,
    ) -> Option<Val> {
        let ty = self.f.ty(value);
        let sure = self.is_maybe(ty)?;
        if ty == item || self.choices(item).is_some_and(|all| all.contains(&sure)) {
            return None;
        }
        let (there, nothing) = (self.new_block(), self.new_block());
        let is_there = self.field(value, 0);
        self.end(End::Branch(is_there, self.target(there), self.target(nothing)));
        self.start(there);
        let value = self.fit(value, sure);
        let one = (find(self, value), self.block);
        self.start(nothing);
        let other = if self.can_be_none(item) {
            let none = self.zero(item);
            find(self, none)
        } else {
            self.int(nowhere)
        };
        Some(self.meet_with_value(&[(one.1, one.0), (self.block, other)]))
    }

    /// The two places that have the whole list between them.
    fn everywhere(&mut self) -> [Val; 2] {
        [self.int(0), self.int(i64::MAX)]
    }

    /// Where between two places in a list an item is, plus one, or 0.
    fn place_of(&mut self, list: Val, item: Val, between: [Val; 2]) -> Val {
        let wanted = self.item_type(list);
        if let Some(place) = self.look_for_none(item, wanted, 0, &mut |b, item| b.place_of(list, item, between)) {
            return place;
        }
        let (routine, item) = match wanted {
            // What the items can't have would become a `None` here.
            _ if let Some(from) = self.choices(self.f.ty(item))
                && self.choices(wanted).is_none_or(|to| !from.iter().all(|ty| to.contains(ty))) =>
            {
                (Routine::ListHasObject, self.boxed(item))
            }
            Type::Float => (Routine::ListHasFloat, item),
            Type::Value(_) => {
                let item = self.fit(item, wanted);
                (Routine::ListHasObject, self.boxed(item))
            }
            // A union of many types is on the heap.
            Type::Ref(_) if self.choices(wanted).is_some() => (Routine::ListHasObject, self.fit(item, wanted)),
            Type::Ref(_) => (Routine::ListHasObject, self.as_row(item, wanted).unwrap_or_else(|| self.boxed(item))),
            _ => (Routine::ListHasInt, self.widen(item)),
        };
        self.routine(routine, &[list, item, between[0], between[1]], Type::Int)
    }

    /// Whether two values can be equal at all, which depends on their types.
    fn could_match(&self, a: Val, b: Val) -> bool {
        let (a, b) = (self.f.ty(a), self.f.ty(b));
        self.can_be_none(a) && self.can_be_none(b) || self.can_match(a, b)
    }

    /// The same for two types, without `None`.
    pub fn can_match(&self, a: Type, b: Type) -> bool {
        if let Some(choices) = self.choices(a) {
            return choices.iter().any(|&a| self.can_match(a, b));
        }
        if self.choices(b).is_some() {
            return self.can_match(b, a);
        }
        let [a, b] = [a, b].map(|ty| self.is_maybe(ty).unwrap_or(ty));
        let is_number = |ty: Type| matches!(ty, Type::Int | Type::Float | Type::Bool);
        if a == b || is_number(a) && is_number(b) {
            return true;
        }
        if self.program.has_own_equals(a)
            || self.program.has_own_equals(b)
            || self.program.related_strangers([a, b]).is_some()
        {
            return true;
        }
        let plain = [a, b].map(|ty| self.program.plain_types(ty));
        if plain.iter().any(|all| !all.is_empty()) {
            let [a, b] =
                [(a, &plain[0]), (b, &plain[1])].map(|(ty, all)| if all.is_empty() { vec![ty] } else { all.clone() });
            return a.iter().any(|&a| b.iter().any(|&b| self.can_match(a, b)));
        }
        let (Type::Ref(x) | Type::Value(x), Type::Ref(y) | Type::Value(y)) = (a, b) else { return false };
        let layouts = self.program.layouts();
        match [x, y].map(|shape| &layouts[shape.0 as usize]) {
            _ if self.has_bytes(a) || self.has_bytes(b) => self.has_bytes(a) && self.has_bytes(b),
            [Layout::Tuple(a), Layout::Tuple(b)] => a.len() == b.len(),
            // Their items can be of other types, and still be equal.
            [Layout::Tuple(_) | Layout::Row(_), Layout::Tuple(_) | Layout::Row(_)] => true,
            [Layout::List(_), Layout::List(_)] => true,
            [Layout::Dict(..), Layout::Dict(..)] => true,
            [Layout::Set(_), Layout::Set(_)] => true,
            _ => false,
        }
    }

    fn length(&mut self, list: Val) -> Val {
        match self.tuple_parts(self.f.ty(list)) {
            Some(parts) => self.int(parts.len() as i64),
            None => self.part(if self.is_map(list) { Part::Used } else { Part::Length }, list),
        }
    }

    pub fn list_builtin(&mut self, id: ExprId, builtin: Builtin, args: &[Arg]) -> Val {
        let Some((first, others)) = args.split_first() else { return self.list_builtin_of(id, builtin, args) };
        self.with_first_source(first.value, others, |b| b.list_builtin_of(id, builtin, args))
    }

    fn list_builtin_of(&mut self, id: ExprId, builtin: Builtin, args: &[Arg]) -> Val {
        let Some(first) = args.first().map(|a| a.value) else {
            return self.literal(self.list_type(id), &[]);
        };
        if let Builtin::List | Builtin::Tuple | Builtin::Bytes | Builtin::ByteArray = builtin {
            let ty = self.list_type(id);
            if self.tuple_parts(ty).is_some() {
                return self.value(first);
            }
            return match self.source(first) {
                // Nobody can change it, so there is no need for a second one.
                Source::List(list) if self.is_row(ty) && self.f.ty(list) == ty => list,
                source => self.as_list(ty, &source),
            };
        }
        if builtin == Builtin::Len {
            let list = self.list_value(first);
            if !self.is_union(list) {
                return self.length(list);
            }
            let ty = self.program.checked.ty(first);
            return self.value_by_type(list, ty, &mut |b, found| match found {
                Some((object, Ty::Class(class))) => {
                    let length = b.ask(class, Sym::LEN, object, &[]);
                    b.valid_length(length, class)
                }
                Some((list, _)) => b.length(list),
                None => unreachable!("the checker made sure of it"),
            });
        }
        let source = match builtin {
            Builtin::Sum | Builtin::Max | Builtin::Min if args.len() == 1 => self.source_of_numbers(first),
            _ => self.source(first),
        };
        if let Builtin::Sorted = builtin {
            return self.with_function_and(args, "reverse", |b, by| {
                let copy = b.as_list(b.list_type(id), &source);
                b.sort(id, copy, by);
                copy
            });
        }
        if let Builtin::All | Builtin::Any = builtin {
            return self.find(&source, builtin == Builtin::Any, first);
        }
        let item = self.item_of(first);
        if let Builtin::Sum = builtin {
            let start = args.get(1).map(|start| self.value(start.value));
            let wanted = self.program.ty(id);
            if let (Some(all), Type::Ref(_)) = (start, wanted) {
                // Nobody else has the list that this starts with. A tuple can be anywhere.
                let is_list = matches!(self.program.tree[args[1].value], Expr::List(_));
                let all = if is_list { all } else { self.fit(all, wanted) };
                let all = if is_list { all } else { self.copy_of(all, wanted) };
                let changes = Mutations { own: vec![self.length_of_list(all)], ..Mutations::default() };
                self.go_over(&source, &[], &changes, &mut |b, more, _, _| {
                    let more = b.fit(more, wanted);
                    _ = b.routine(Routine::ListExtend, &[all, more], Type::Nothing);
                    vec![]
                });
                self.forget(all, What::Part(Part::Length));
                return all;
            }
            if self.choices(item).is_some() {
                return self.sum_numbers(&source, start, self.program.ty(id));
            }
            let start = match start {
                None if self.program.checked.any_zero.contains(&id) => Some(self.constant(crate::Constant::Float(0.0))),
                start => start,
            };
            let plain = self.program.checked.plain_items.get(&first).copied();
            let is_float = item == Type::Float || self.program.ty(id) == Type::Float;
            let add_up = if is_float { Self::sum_floats } else { Self::sum };
            return add_up(self, &source, start, plain);
        }
        let failure = if builtin == Builtin::Max { Failure::EmptyMaximum } else { Failure::EmptyMinimum };
        self.with_function_and(args, "default", |b, (key, default)| {
            if let (Source::List(list), None, None) = (&source, key, default)
                && !b.program.checked.helpers.contains_key(&Place::Whole(id))
            {
                return b.best(builtin, *list, Some(failure));
            }
            let (is_there, best) = b.best_by(builtin, id, &source, (item, key));
            let Some(default) = default else {
                b.check(is_there, failure);
                return best;
            };
            let ty = b.program.ty(id);
            let (best, default) = (b.fit(best, ty), b.fit(default, ty));
            b.emit(Op::Select(is_there, best, default), ty)
        })
    }

    /// What `sum`, `max` and `min` go over. A comprehension in brackets gives its numbers away one
    /// by one, because nobody can tell whether there ever was a list.
    fn source_of_numbers(&mut self, items: ExprId) -> Source {
        let is_list = matches!(self.program.tree[items], Expr::Comprehension { gives: Gives::List, .. });
        let is_number = matches!(self.item_of(items), Type::Int | Type::Float | Type::Bool);
        if is_list && is_number { Source::Each(items) } else { self.source(items) }
    }

    /// The type of what a loop over an expression gives.
    pub fn item_of(&self, id: ExprId) -> Type {
        self.program.machine(self.given_by(id))
    }

    fn given_by(&self, id: ExprId) -> Option<Ty> {
        let checked = self.program.checked;
        if let Some(&Iteration { start, by }) = checked.iterators.get(&id) {
            // Either a generator gives them, or one `__next__` after the other.
            let method = |class: u16, name: Sym| checked.known.classes[class as usize].method(name);
            let function = match (by, start) {
                (Some(by), _) => method(by, Sym::NEXT)?,
                (None, Start::Method(class, name)) => checked.known.generator_for(self.program.tree, class, name)?,
                (None, Start::By(function)) => function,
            };
            let returns = checked.signatures[function as usize].returns?;
            return if by.is_none() { checked.known.item(returns) } else { Some(returns) };
        }
        let (whole, known) = (checked.ty(id), &checked.known);
        if matches!(whole, Ty::Class(class) if known.range == Some(class)) {
            return Some(Ty::Int);
        }
        let other = || known.each_part(whole).or_else(|| known.item_in(whole));
        if whole == Ty::Str { Some(whole) } else { known.item(whole).or_else(other) }
    }

    /// The items of anything that a loop can go over, as a list that nobody changes.
    pub fn as_items(&mut self, id: ExprId, ty: Type) -> Val {
        match self.source(id) {
            Source::List(list) if !self.is_text(list) && self.reads_as(self.f.ty(list), ty) => list,
            source => self.as_list(ty, &source),
        }
    }

    /// The same for members of an enum, with the values that a function gives.
    pub fn values_of_members(&mut self, id: ExprId, ty: Type, function: u32) -> Val {
        let source = self.source(id);
        self.collect(ty, &source, &Mutations::default(), |b, member| {
            b.call_function(function, &[member]).expect("it is a text")
        })
    }

    /// A copy has as many items as the list itself. If that can be a tuple, only `ty` says what
    /// the copy is.
    fn copy_of(&mut self, list: Val, ty: Type) -> Val {
        let length = self.part(Part::Length, list);
        let Type::Ref(shape) = ty else { unreachable!("a list is an object") };
        let number = self.int(shape.0.into());
        let copy = self.routine(Routine::ListCopy, &[list, number], ty);
        self.remember(copy, What::Part(Part::Length), length);
        copy
    }

    /// Gives a copy the shape that its type says, if that isn't the one of the original.
    pub fn become_like(&mut self, copy: Val, original: Val) {
        if let ty @ Type::Ref(shape) = self.f.ty(copy)
            && ty != self.f.ty(original)
        {
            let number = self.int(shape.0.into());
            self.routine(Routine::ListBecome, &[copy, number], Type::Nothing);
        }
    }

    /// `list(source)`
    pub fn as_list(&mut self, ty: Type, source: &Source) -> Val {
        if let Source::List(list) = *source
            && !self.is_text(list)
            && self.look_same(self.f.ty(list), ty)
        {
            return self.copy_of(list, ty);
        }
        self.collect(ty, source, &Mutations::default(), |_, item| item)
    }

    /// Whether any item is true, or whether all are. Stops where that is clear.
    fn find(&mut self, source: &Source, any: bool, items: ExprId) -> Val {
        let ty = self.given_by(items).unwrap_or(Ty::Unknown);
        // Leaves the loop with the answer, like a `break`.
        let (after, tries) = (self.new_block(), self.tries.len());
        let decided = self.constant(crate::Constant::Bool(any));
        // What a `:=` inside sets can be read afterwards.
        self.give_sets_a_value(items);
        let sets = self.sets_in(items);
        let answer = |b: &mut Builder<'_, 'c, 'a>, answer: Val| {
            let args: Vec<Val> = [answer].into_iter().chain(b.values(&sets)).collect();
            b.list(&args)
        };
        self.go_over(source, &[], &Mutations::default(), &mut |b, item, _, _| {
            let is_true = b.is_true(item, ty);
            let go_on = b.new_block();
            let (go_on_at, stop) = (b.target(go_on), Target { block: after, args: answer(b, decided) });
            let is_free = b.tries.len() == tries;
            let leave = if is_free { stop } else { Target { block: b.new_block(), args: List::default() } };
            b.end(if any { End::Branch(is_true, leave, go_on_at) } else { End::Branch(is_true, go_on_at, leave) });
            if !is_free {
                b.start(leave.block);
                let mark = b.mark();
                b.leave_tries(tries);
                if b.reachable {
                    b.end(End::Jump(stop));
                }
                b.go_back(mark);
            }
            b.start(go_on);
            vec![]
        });
        let otherwise = self.constant(crate::Constant::Bool(!any));
        let args = answer(self, otherwise);
        let types: Vec<Type> = self.values(&sets).into_iter().map(|value| self.f.ty(value)).collect();
        self.end(End::Jump(Target { block: after, args }));
        self.start(after);
        let answer = self.param(Type::Bool);
        for (&slot, ty) in sets.iter().zip(types) {
            let value = self.param(ty);
            self.set(slot, value);
        }
        answer
    }

    /// `sum(source, start)`
    fn sum(&mut self, source: &Source, start: Option<Val>, plain: Option<u32>) -> Val {
        let start = start.map(|start| self.widen(start)).unwrap_or_else(|| self.int(0));
        self.go_over(source, &[start], &Mutations::default(), &mut |b, item, _, sum| {
            let item = b.counted_as(item, plain);
            let item = b.widen(item);
            vec![b.emit(Op::Binary(Binary::CheckedAdd, sum[0], item), Type::Int)]
        })[0]
    }

    /// The number that a member of an enum is, which the function `plain` gives.
    fn counted_as(&mut self, item: Val, plain: Option<u32>) -> Val {
        plain.map_or(item, |plain| self.call_function(plain, &[item]).expect("it returns a number"))
    }

    /// The same for floats. Without any, and without a start, Python's answer is an `int`.
    fn sum_floats(&mut self, source: &Source, start: Option<Val>, plain: Option<u32>) -> Val {
        let has_start = self.constant(crate::Constant::Bool(start.is_some()));
        let start = match start {
            Some(start) => self.float(start),
            None => self.constant(crate::Constant::Float(0.0)),
        };
        if let (&Source::List(list), None) = (source, plain) {
            if self.f.op(has_start) == Op::Bool(false) {
                let length = self.part(Part::Length, list);
                let is_float = self.answer(length, true);
                self.check(is_float, Failure::EmptySum);
            }
            return self.routine(Routine::ListSum, &[list, start], Type::Float);
        }
        let lost = self.constant(crate::Constant::Float(0.0));
        let end = self.go_over(source, &[start, lost, has_start], &Mutations::default(), &mut |b, item, _, state| {
            let item = b.counted_as(item, plain);
            let item = b.float(item);
            let [next, lost] = b.add_float(state[0], state[1], item);
            vec![next, lost, b.constant(crate::Constant::Bool(true))]
        });
        if self.f.op(has_start) == Op::Bool(false) {
            self.check(end[2], Failure::EmptySum);
        }
        self.routine(Routine::SumEnd, &end[..2], Type::Float)
    }

    /// Whether a whole number has room in a `long` of C, if that has fewer bits than ours. After a
    /// start or an item without room, CPython doesn't keep track of what rounding loses.
    fn is_long(&mut self, number: Val) -> Option<Val> {
        if !cfg!(windows) {
            return None;
        }
        let (least, most) = (self.int(i32::MIN.into()), self.int(i32::MAX.into()));
        let (low, high) = (self.compare_ints(Order::Ge, number, least), self.compare_ints(Order::Le, number, most));
        Some(self.emit(Op::Binary(Binary::And, low, high), Type::Bool))
    }

    /// Adds what rounding has lost to a sum, unless CPython doesn't keep track of that.
    fn end_of_sum(&mut self, sum: Val, lost: Val, keeps_track: Option<Val>) -> Val {
        let nothing = self.constant(crate::Constant::Float(0.0));
        let lost = keeps_track.map_or(lost, |keeps| self.emit(Op::Select(keeps, lost, nothing), Type::Float));
        self.routine(Routine::SumEnd, &[sum, lost], Type::Float)
    }

    /// One more item of a sum of floats. Keeps track of what rounding loses, as Python does.
    fn add_float(&mut self, sum: Val, lost: Val, item: Val) -> [Val; 2] {
        let float = |b: &mut Self, op, x, y| b.emit(Op::Binary(op, x, y), Type::Float);
        let next = float(self, Binary::Add, sum, item);
        let sizes = [sum, item].map(|v| self.emit(Op::Unary(Unary::Absolute, v), Type::Float));
        let is_larger = self.emit(Op::Compare(Order::Ge, sizes[0], sizes[1]), Type::Bool);
        let large = self.emit(Op::Select(is_larger, sum, item), Type::Float);
        let small = self.emit(Op::Select(is_larger, item, sum), Type::Float);
        let rest = float(self, Binary::Sub, large, next);
        let rest = float(self, Binary::Add, rest, small);
        [next, float(self, Binary::Add, lost, rest)]
    }

    /// The same for values that are an `int` or a `float`: whole numbers until the first `float`.
    fn sum_numbers(&mut self, source: &Source, start: Option<Val>, wanted: Type) -> Val {
        let nothing = self.constant(crate::Constant::Float(0.0));
        let (mut whole, mut sum, mut is_float) = (self.int(0), nothing, self.constant(crate::Constant::Bool(false)));
        match start {
            Some(start) if self.f.ty(start) == Type::Float => {
                (sum, is_float) = (start, self.constant(crate::Constant::Bool(true)));
            }
            Some(start) => whole = self.widen(start),
            None => {}
        }
        // A start that is a `bool` isn't a number for CPython here.
        let is_number = start.is_none_or(|start| self.f.ty(start) != Type::Bool);
        let keeps_track =
            if is_number { self.is_long(whole) } else { Some(self.constant(crate::Constant::Bool(false))) };
        let first: Vec<Val> = [whole, sum, nothing, is_float].into_iter().chain(keeps_track).collect();
        let end = self.go_over(source, &first, &Mutations::default(), &mut |b, item, _, state| {
            let &[whole, sum, lost, was_float, ref keeps_track @ ..] = state else {
                unreachable!("it starts with four")
            };
            let found = b.tag(item);
            let types = b.choices(b.f.ty(item)).expect("it is a union");
            let (mut own, mut value, mut is_float) = (b.int(0), nothing, b.constant(crate::Constant::Bool(false)));
            for (place, &ty) in types.iter().enumerate() {
                let part = b.choice(item, place);
                let is_it = b.has_tag(found, ty);
                if ty == Type::Float {
                    is_float = is_it;
                } else {
                    let part = b.widen(part);
                    own = b.emit(Op::Select(is_it, part, own), Type::Int);
                }
                let part = b.float(part);
                value = b.emit(Op::Select(is_it, part, value), Type::Float);
            }
            // The whole numbers stay as they are after the first `float`.
            let zero = b.int(0);
            let own = b.emit(Op::Select(was_float, zero, own), Type::Int);
            let next_whole = b.emit(Op::Binary(Binary::CheckedAdd, whole, own), Type::Int);
            let so_far = b.float(whole);
            let first = b.emit(Op::Binary(Binary::Add, so_far, value), Type::Float);
            let first = b.emit(Op::Select(is_float, first, sum), Type::Float);
            let [next, next_lost] = b.add_float(sum, lost, value);
            let next = b.emit(Op::Select(was_float, next, first), Type::Float);
            let next_lost = b.emit(Op::Select(was_float, next_lost, lost), Type::Float);
            let is_float = b.emit(Op::Binary(Binary::Or, was_float, is_float), Type::Bool);
            let mut next = vec![next_whole, next, next_lost, is_float];
            for &so_far in keeps_track {
                next.push(match b.is_long(own) {
                    Some(is_long) => b.emit(Op::Binary(Binary::And, so_far, is_long), Type::Bool),
                    None => so_far,
                });
            }
            next
        });
        let keeps_track = end.get(4).copied();
        if !matches!(wanted, Type::Value(_)) {
            // The items are an `int` or a `bool`, or it starts with a `float`.
            let is_whole = wanted == Type::Int;
            return if is_whole { end[0] } else { self.end_of_sum(end[1], end[2], keeps_track) };
        }
        let as_float = |b: &mut Self| {
            let sum = b.end_of_sum(end[1], end[2], keeps_track);
            b.fit(sum, wanted)
        };
        self.either(end[3], as_float, |b| b.fit(end[0], wanted))
    }

    /// The smallest or the largest item of a list. The first one wins a tie.
    pub fn best(&mut self, builtin: Builtin, list: Val, failure: Option<Failure>) -> Val {
        let (length, zero, one) = (self.part(Part::Length, list), self.int(0), self.int(1));
        if let Some(failure) = failure {
            let holds = self.compare_ints(Order::Gt, length, zero);
            self.check(holds, failure);
        }
        let first = self.item(list, zero);
        let better = |b: &mut Self, index: Val, best: &[Val]| {
            let next = b.item(list, index);
            vec![b.better(builtin, best[0], next)]
        };
        self.rounds(one, High::Fixed(length), &[first], &Mutations::default(), better)[0]
    }

    /// The same for anything else and by a `key`, and whether there is an item at all.
    fn best_by(
        &mut self,
        builtin: Builtin,
        id: ExprId,
        source: &Source,
        (item, key): (Type, Option<ExprId>),
    ) -> (Val, Val) {
        let changes = self.changes_of_key(id, key);
        let by = self.keys_of(key.unwrap_or(id), key.map_or(item, |key| self.item_of(key)));
        let start = [self.constant(crate::Constant::Bool(false)), self.zero(item), self.zero(by)];
        let choose = |b: &mut Self| {
            b.go_over(source, &start, &changes, &mut |b, next, _, state| {
                let next_by = b.by_key(id, key, next);
                let is_new = b.is_first_or_better(builtin, state[0], state[2], next_by);
                let is_there = b.constant(crate::Constant::Bool(true));
                let best = b.emit(Op::Select(is_new, next, state[1]), item);
                let best_by = if next_by == next { best } else { b.emit(Op::Select(is_new, next_by, state[2]), by) };
                vec![is_there, best, best_by]
            })
        };
        let end = match key {
            Some(key) => self.with_function(key, choose),
            None => choose(self),
        };
        (end[0], end[1])
    }

    fn is_first_or_better(&mut self, builtin: Builtin, is_there: Val, best: Val, next: Val) -> Val {
        if !self.holds_objects(self.f.ty(best)) {
            let (better, is_first) = (self.is_better(builtin, best, next), self.not(is_there));
            return self.emit(Op::Binary(Binary::Or, is_first, better), Type::Bool);
        }
        // Without a best one so far, there is nothing to compare with.
        let (compare, after) = (self.new_block(), self.new_block());
        let yes = self.constant(crate::Constant::Bool(true));
        let first = Target { block: after, args: self.list(&[yes]) };
        self.end(End::Branch(is_there, self.target(compare), first));
        self.start(compare);
        let better = self.is_better(builtin, best, next);
        let args = self.list(&[better]);
        self.end(End::Jump(Target { block: after, args }));
        self.start(after);
        self.param(Type::Bool)
    }

    fn enter_each(&mut self, each: ExprId, target: Name, value: Val) {
        let number = self.program.checked.each[&each];
        self.locals.shadow(target.sym, number);
        self.scope.each.push((target.sym, number));
        self.set(self.scope.base + number, value);
    }

    pub fn leave_each(&mut self, names: usize) {
        for (_, number) in self.scope.each.split_off(self.scope.each.len() - names) {
            self.set(self.scope.base + number, UNSET);
        }
        self.re_enter();
    }
}

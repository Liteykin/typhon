//! Objects of generic classes whose call leaves something open, such as `defaultdict(list)`.
//! What is done with them later says the rest, as it does for `[]` and `{}`.

use super::*;
use crate::generics::{Found, Pair, none_of};
use typhon_syntax::{Arg, BinaryOp, Gives, Item, List, StandsFor};

/// Where such a call ends in the text, which stands for all objects that it makes.
type Place = u32;

#[derive(Clone, PartialEq)]
struct Open {
    generic: u32,
    /// What the arguments say.
    found: Found,
    /// The type parameter whose values a function between the brackets makes, and with which call
    /// it does that: `defaultdict(lambda: defaultdict(int))`.
    makes: Option<(Sym, Place)>,
    /// The type parameters that such functions return, with what stands for their results.
    results: Vec<(Sym, Slot)>,
    at: Span,
}

/// One step from something to what is in it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Level {
    /// An item of a list, or of anything else that a loop goes over.
    Item,
    /// A value of a dictionary.
    Value,
    /// This part of a tuple.
    Part(usize),
}

/// Where such an object is: `[deque() for _ in range(3)]` has one as its item.
#[derive(Clone)]
struct Inside {
    place: Place,
    /// The last one is the first step from the outside.
    levels: Vec<Level>,
    /// Whether the call is right there.
    is_direct: bool,
}

impl Inside {
    /// The same for something with this one in it.
    fn with(mut self, level: Level) -> Inside {
        self.levels.push(level);
        self
    }

    /// The same for what is in this one.
    fn step(mut self, level: Level) -> Option<Inside> {
        self.is_direct = false;
        (self.levels.pop()? == level).then_some(self)
    }
}

#[derive(Default)]
pub(super) struct Opens {
    calls: BTreeMap<Place, Open>,
    /// What this round has seen about each type parameter.
    seen: HashMap<(Place, Sym), Evidence>,
    /// What has one of these objects.
    of: BTreeMap<Slot, Place>,
    /// What has one somewhere in it.
    within: BTreeMap<Slot, (Place, Vec<Level>)>,
    /// What gets one right from its call, so that the type has to be written there.
    direct: HashSet<Slot>,
    /// The calls whose objects can be in the same place have to make the same.
    same: HashMap<Place, Place>,
    /// What an earlier round found out.
    solved: HashMap<Place, Vec<Ty>>,
    /// Those where only the use of an item says something about it.
    guessed: HashSet<Place>,
    /// Whether something met for the first time.
    pub is_new: bool,
}

/// What a round reads of what the ones before found out.
#[derive(Clone, PartialEq)]
pub(super) struct Solved {
    calls: BTreeMap<Place, Open>,
    of: BTreeMap<Slot, Place>,
    within: BTreeMap<Slot, (Place, Vec<Level>)>,
    direct: HashSet<Slot>,
    same: HashMap<Place, Place>,
    solved: HashMap<Place, Vec<Ty>>,
}

const LIST: Sym = Sym::of(Builtin::List);
const DICT: Sym = Sym::of(Builtin::Dict);
const SET: Sym = Sym::of(Builtin::Set);
const INT: Sym = Sym::of(Builtin::Int);
const FLOAT: Sym = Sym::of(Builtin::Float);
const STR: Sym = Sym::of(Builtin::Str);
const BOOL: Sym = Sym::of(Builtin::Bool);

/// How many such calls can be inside of each other.
const DEEPEST: usize = 4;

impl Opens {
    fn root(&self, mut place: Place) -> Place {
        while let Some(&other) = self.same.get(&place) {
            place = other;
        }
        place
    }

    pub fn start_round(&mut self) {
        self.seen.clear();
        self.guessed.clear();
        self.is_new = false;
    }

    /// What the rounds so far found out.
    pub fn solved(&self) -> Solved {
        let Opens { calls, of, within, direct, same, solved, .. } = self;
        let (calls, of, within) = (calls.clone(), of.clone(), within.clone());
        Solved { calls, of, within, direct: direct.clone(), same: same.clone(), solved: solved.clone() }
    }

    pub fn start_with(&mut self, start: Solved) {
        let Solved { calls, of, within, direct, same, solved } = start;
        let Opens { seen, guessed, is_new, .. } = std::mem::take(self);
        *self = Opens { calls, seen, of, within, direct, same, solved, guessed, is_new };
    }
}

impl Clues {
    /// The call that made what is in a slot, if that left something open.
    fn opened(&self, slot: Slot) -> Option<Place> {
        let place = *self.opens.of.get(&self.root(slot))?;
        self.opens.calls.contains_key(&place).then(|| self.opens.root(place))
    }

    /// The same for something that can have it somewhere in it.
    fn inside(&self, slot: Slot) -> Option<Inside> {
        if let Some(place) = self.opened(slot) {
            return Some(Inside { place, levels: vec![], is_direct: false });
        }
        let (place, levels) = self.opens.within.get(&self.root(slot))?;
        let is_there = self.opens.calls.contains_key(place);
        is_there.then(|| Inside { place: self.opens.root(*place), levels: levels.clone(), is_direct: false })
    }

    /// Whether a slot has an object of a class whose name is known. Then nothing has to be
    /// guessed from how it is used.
    pub(super) fn is_opened(&self, slot: Slot) -> bool {
        !self.opens.calls.is_empty() && self.inside(slot).is_some()
    }

    /// Whether what is done with such an object proves its type.
    pub(super) fn is_proven(&self, slot: Slot) -> bool {
        let place = self.inside(slot).map(|inside| inside.place);
        place.is_some_and(|place| self.opens.solved.contains_key(&place) && !self.opens.guessed.contains(&place))
    }

    pub(super) fn needs_opened(&self, slot: Slot) -> bool {
        self.is_opened(slot) && self.opens.direct.contains(&slot)
    }
}

impl Checker<'_, '_> {
    /// The arguments of this call say what `found` has about the type parameters.
    #[cold]
    pub(crate) fn note_open(&mut self, id: ExprId, generic: u32, found: &Found, args: &[Arg]) {
        let (place, at) = (self.tree.span(id).hi, self.callee_span(id));
        let mut open = Open { generic, found: found.clone(), makes: None, results: vec![], at };
        for (sym, value) in self.functions_given(generic, args) {
            let Some(place) = found.iter().position(|found| found.0 == sym) else { continue };
            let mut made = value;
            if let Expr::Closure { function, .. } = self.tree[value] {
                let code = &self.tree.functions[function as usize];
                let StmtKind::Return(Some(value)) = self.tree[code.body.0].kind else { continue };
                open.results.push((sym, self.slot_named(code.name)));
                made = value;
            }
            let ty = match self.tree[made] {
                Expr::Name(LIST) => Ty::Empty(Kind::List),
                Expr::Name(DICT) => Ty::Empty(Kind::Dict),
                Expr::Name(SET) => Ty::Empty(Kind::Set),
                Expr::Name(INT) => Ty::Int,
                Expr::Name(FLOAT) => Ty::Float,
                Expr::Name(STR) => Ty::Str,
                Expr::Name(BOOL) => Ty::Bool,
                // `defaultdict(Counter)`
                Expr::Name(name) if let Use::Class(class) = self.out.scope.get(name) => {
                    if let Some(generic) = self.tree.classes[class as usize].generic {
                        self.note_open(made, generic, &none_of(&self.tree.generics[generic as usize].params), &[]);
                        open.makes = Some((sym, self.tree.span(made).hi));
                    }
                    continue;
                }
                _ => match (self.out.types[made.index()], self.out.known.kind(self.out.types[made.index()])) {
                    (_, Some(kind)) => Ty::Empty(kind),
                    (ty @ (Ty::Int | Ty::Float | Ty::Str | Ty::Bool), _) => ty,
                    _ => {
                        open.makes = self.made_at(made).map(|place| (sym, place));
                        continue;
                    }
                },
            };
            open.found[place].1.get_or_insert(ty);
        }
        if let Some(clues) = &mut self.clues {
            clues.opens.calls.insert(place, open);
        }
    }

    /// By now the arguments say everything.
    pub(crate) fn forget_open(&mut self, id: ExprId) {
        let place = self.tree.span(id).hi;
        if let Some(clues) = &mut self.clues {
            clues.opens.calls.remove(&place);
        }
    }

    /// The arguments for parameters like `Callable[[], V]`, each with its `V`.
    fn functions_given(&mut self, generic: u32, args: &[Arg]) -> Vec<(Sym, ExprId)> {
        let tree = self.tree;
        let Some(init) = self.methods_named(generic, "__init__").first().copied() else { return vec![] };
        let gives = |mut ty: ExprId| {
            if let Expr::Binary(_, either, _) = tree[ty] {
                ty = either;
            }
            let Expr::Item { object, index } = tree[ty] else { return None };
            let (Expr::Name(Sym::CALLABLE), Expr::Tuple(parts)) = (tree[object], tree[index]) else { return None };
            match tree[*tree.items[parts.range()].last()?] {
                Expr::Name(sym) => Some(sym),
                _ => None,
            }
        };
        let pairs = self.pairs_of(&tree.params(&tree.functions[init as usize])[1..], args);
        let given = |pair: Pair| Some((self.param_through(generic, init, gives(pair.wanted)?)?, pair.value?));
        pairs.into_iter().filter_map(given).collect()
    }

    /// The methods of a generic class with a name, which it can have from its base. The library can
    /// have several versions.
    fn methods_named(&self, generic: u32, name: &str) -> Vec<u32> {
        let tree = self.tree;
        let Item::Class(class) = tree.generics[generic as usize].item else { return vec![] };
        let (from, to) = tree.classes[class as usize].methods;
        let is_it = |&method: &u32| {
            let code = &tree.functions[method as usize];
            code.class == Some(class) && tree.name(code.name) == name
        };
        let own: Vec<u32> = (from..to).filter(is_it).collect();
        match self.generic_base(generic) {
            Some((base, _)) if own.is_empty() => self.methods_named(base, name),
            _ => own,
        }
    }

    /// The generic class below which another one is, and the types in the brackets there.
    fn generic_base(&self, generic: u32) -> Option<(u32, ExprId)> {
        let tree = self.tree;
        let Item::Class(class) = tree.generics[generic as usize].item else { return None };
        let class = &tree.classes[class as usize];
        let Use::Class(base) = self.out.scope.get(class.base?.sym) else { return None };
        Some((tree.classes[base as usize].generic?, class.base_types?))
    }

    /// The call that made the object which is the value of an expression.
    fn made_at(&self, id: ExprId) -> Option<Place> {
        self.made_in(id).filter(|inside| inside.levels.is_empty()).map(|inside| inside.place)
    }

    /// The call that made an object somewhere in the value of an expression.
    fn made_in(&self, id: ExprId) -> Option<Inside> {
        let tree = self.tree;
        let clues = self.clues.as_ref().filter(|clues| !clues.opens.calls.is_empty())?;
        let items = |list: List| tree.items[list.range()].iter().copied();
        match tree[id] {
            Expr::Name(_) | Expr::Attribute { .. } => clues.inside(self.slot_of(id)?.0),
            Expr::Call { .. } | Expr::Method { .. } => {
                let place = tree.span(id).hi;
                if clues.opens.calls.contains_key(&place) {
                    return Some(Inside { place: clues.opens.root(place), levels: vec![], is_direct: true });
                }
                self.taken_from(id)
                    .or_else(|| clues.inside(self.slot_named(tree.functions[self.called_by(id)? as usize].name)))
            }
            Expr::Item { object, index } => {
                let inside = self.made_in(object)?;
                match inside.levels.last() {
                    Some(&Level::Part(part)) => {
                        inside.step(Level::Part(part)).filter(|_| tree.literal_int(index) == i64::try_from(part).ok())
                    }
                    Some(_) if self.out.is_slice(tree, index) => Some(inside),
                    Some(&level) => inside.step(level),
                    None => {
                        let place = clues.opens.calls[&inside.place].makes?.1;
                        let place = clues.opens.calls.contains_key(&place).then(|| clues.opens.root(place))?;
                        Some(Inside { place, levels: vec![], is_direct: false })
                    }
                }
            }
            Expr::Part { of, index, .. } => self.made_in(of)?.step(Level::Part(index.into())),
            Expr::Operand { of, count: 1, .. } => self.made_in(of),
            Expr::IfElse { then, other, .. } => self.made_in(then).or_else(|| self.made_in(other)),
            Expr::Or(list) => items(list).find_map(|item| self.made_in(item)),
            Expr::List(list) | Expr::Set(list) => {
                items(list).find_map(|item| self.made_in(item)).map(|inside| inside.with(Level::Item))
            }
            Expr::Tuple(list) => {
                let mut items = items(list).enumerate();
                items.find_map(|(part, item)| Some(self.made_in(item)?.with(Level::Part(part))))
            }
            Expr::Dict(list) => {
                let entries = tree.items[list.range()].chunks(2).filter(|e| !matches!(tree[e[0]], Expr::Spread(_)));
                let mut values = entries.map(|entry| entry[1]);
                values.find_map(|value| self.made_in(value)).map(|inside| inside.with(Level::Value))
            }
            Expr::Comprehension { gives, item, .. } => match gives {
                Gives::Dict => Some(self.made_in(item)?.step(Level::Part(1))?.with(Level::Value)).map(|mut inside| {
                    inside.is_direct = true;
                    inside
                }),
                Gives::List | Gives::Set | Gives::Each(_) => Some(self.made_in(item)?.with(Level::Item)),
                _ => None,
            },
            // `[deque()] * 3`
            Expr::Binary(BinaryOp::Mul, left, _) => self.made_in(left),
            _ => None,
        }
    }

    /// What a method of a list or a dictionary gives, or a function that goes over one.
    fn taken_from(&self, id: ExprId) -> Option<Inside> {
        let first = |args: List| self.made_in(self.tree.args[args.range()].first()?.value);
        match self.tree[id] {
            Expr::Method { name, args } => {
                let inside = first(args)?;
                match (self.tree.symbols.name(name), inside.levels.last()?) {
                    ("get" | "setdefault" | "pop", Level::Value) => inside.step(Level::Value),
                    ("pop" | "popleft", Level::Item) => inside.step(Level::Item),
                    ("values", Level::Value) => Some(inside.step(Level::Value)?.with(Level::Item)),
                    ("items", Level::Value) => Some(inside.step(Level::Value)?.with(Level::Part(1)).with(Level::Item)),
                    ("copy", _) => Some(inside),
                    _ => None,
                }
            }
            Expr::Call { callee, args } => {
                let Use::Builtin(builtin) = self.out.scope.get(callee) else { return None };
                let inside = |arg: &Arg| self.made_in(arg.value)?.step(Level::Item);
                match builtin {
                    Builtin::List | Builtin::Sorted | Builtin::Reversed | Builtin::Tuple => {
                        Some(first(args)?.step(Level::Item)?.with(Level::Item))
                    }
                    Builtin::Enumerate => Some(first(args)?.step(Level::Item)?.with(Level::Part(1)).with(Level::Item)),
                    Builtin::Zip => {
                        let mut args = self.tree.args[args.range()].iter().enumerate();
                        args.find_map(|(part, arg)| Some(inside(arg)?.with(Level::Part(part)).with(Level::Item)))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The function or method that a call certainly means.
    fn called_by(&self, id: ExprId) -> Option<u32> {
        match self.tree[id] {
            Expr::Call { callee, .. } => match self.out.scope.get(callee) {
                Use::Function(function) => Some(function),
                _ => None,
            },
            Expr::Method { name, args } => {
                let object = self.tree.args[args.range()][0].value;
                self.out.known.class(self.out.known.sure(self.out.types[object.index()]))?.method(name)
            }
            _ => None,
        }
    }

    /// A slot gets this value.
    pub(super) fn note_opened(&mut self, slot: Slot, value: ExprId) {
        match self.tree[value] {
            Expr::IfElse { then, other, .. } => {
                return [then, other].into_iter().for_each(|value| self.note_opened(slot, value));
            }
            Expr::Or(items) => {
                return self.tree.items[items.range()].iter().for_each(|&value| self.note_opened(slot, value));
            }
            _ => {}
        }
        if let Some(inside) = self.made_in(value) {
            self.note_inside(slot, inside);
        }
    }

    /// The variable of a loop over this gets each item.
    pub(super) fn note_opened_items(&mut self, slot: Slot, items: ExprId) {
        if let Some(inside) = self.made_in(items).and_then(|inside| inside.step(Level::Item)) {
            self.note_inside(slot, inside);
        }
    }

    /// `queues.append(deque())`
    pub(super) fn note_opened_method(&mut self, object: ExprId, method: &str, args: &[Arg]) {
        let (value, level) = match (method, args) {
            ("append" | "appendleft" | "add", [item]) | ("insert", [_, item]) => (item, Level::Item),
            ("setdefault", [_, item]) => (item, Level::Value),
            _ => return,
        };
        if let Some(mut inside) = self.made_in(value.value) {
            inside.is_direct = false;
            self.note_put(object, inside.with(level));
        }
    }

    /// `queues[key] = deque()`
    pub(super) fn note_opened_put(&mut self, object: ExprId, value: ExprId) {
        let level = match self.out.known.kind(self.out.types[object.index()]) {
            Some(Kind::Dict) => Level::Value,
            Some(_) => Level::Item,
            None => return,
        };
        if let Some(mut inside) = self.made_in(value) {
            inside.is_direct = false;
            self.note_put(object, inside.with(level));
        }
    }

    fn note_put(&mut self, object: ExprId, inside: Inside) {
        match self.tree[object] {
            Expr::Name(_) | Expr::Attribute { .. } => {
                if let Some((slot, _)) = self.slot_of(object) {
                    self.note_inside(slot, inside);
                }
            }
            Expr::Item { object, .. } => {
                let is_dict = self.out.known.kind(self.out.types[object.index()]) == Some(Kind::Dict);
                self.note_put(object, inside.with(if is_dict { Level::Value } else { Level::Item }));
            }
            _ => {}
        }
    }

    fn note_inside(&mut self, slot: Slot, Inside { place, levels, is_direct }: Inside) {
        let Some(clues) = &mut self.clues else { return };
        let root = clues.root(slot);
        let known = clues.inside(slot);
        let opens = &mut clues.opens;
        if is_direct {
            opens.direct.insert(slot);
        }
        match known {
            None if levels.is_empty() => {
                opens.of.insert(root, place);
                opens.is_new = true;
            }
            None => {
                opens.within.insert(root, (place, levels));
                opens.is_new = true;
            }
            Some(before)
                if before.place != place
                    && before.levels == levels
                    && opens.calls.get(&before.place).is_some_and(|b| b.generic == opens.calls[&place].generic) =>
            {
                opens.same.insert(before.place.max(place), before.place.min(place));
                opens.is_new = true;
            }
            _ => {}
        }
    }

    /// Notes what these values, which a method gets, say about the type parameters.
    fn learn_open(&mut self, place: Place, method: u32, pairs: Vec<Pair>, at: Span) {
        let Some(generic) = self.clues.as_ref().and_then(|clues| Some(clues.opens.calls.get(&place)?.generic)) else {
            return;
        };
        let found = self.found_through(generic, method, pairs);
        let Some(clues) = &mut self.clues else { return };
        for (sym, ty) in found {
            if let Some(ty) = ty {
                clues.opens.seen.entry((place, sym)).or_default().add(ty, at);
            }
        }
    }

    /// What the values for a method say about the type parameters of a class. If the method belongs
    /// to a base, as in `class Queue[T](_Queue[T])`, they say something about those of the base first.
    fn found_through(&mut self, generic: u32, method: u32, pairs: Vec<Pair>) -> Found {
        let tree = self.tree;
        let mut found = none_of(&tree.generics[generic as usize].params);
        if self.is_method_of(generic, method) {
            pairs.into_iter().for_each(|pair| self.find_in(pair.wanted, pair.found, pair.value, &mut found));
        } else if let Some((base, written)) = self.generic_base(generic) {
            let above = self.found_through(base, method, pairs);
            self.find_through_base(base, written, &above, &mut found);
        }
        found
    }

    /// The type parameter of a class that this one of the class with the method stands for: with
    /// `class Swap[V, K](defaultdict[V, K])`, the `V` of a `defaultdict` is the `K` of a `Swap`.
    fn param_through(&self, generic: u32, method: u32, name: Sym) -> Option<Sym> {
        if self.is_method_of(generic, method) {
            return Some(name);
        }
        let (base, written) = self.generic_base(generic)?;
        let name = self.param_through(base, method, name)?;
        let params = &self.tree.generics[base as usize].params;
        let place = params.iter().position(|param| param.name.sym == name)?;
        // After a `*Ts`, nothing stands at the same place.
        let is_single = params.iter().all(|param| param.stands_for != StandsFor::Types);
        match self.tree[*self.tree.each_type(written).get(place).filter(|_| is_single)?] {
            Expr::Name(name) => Some(name),
            _ => None,
        }
    }

    /// Whether a method is written in this class, and not in a base.
    fn is_method_of(&self, generic: u32, method: u32) -> bool {
        matches!(self.tree.generics[generic as usize].item, Item::Class(class)
            if self.tree.functions[method as usize].class == Some(class))
    }

    /// `object.method(...)`. Returns whether the object is one of these.
    pub(super) fn note_open_method(&mut self, object: ExprId, method: &str, args: &[Arg]) -> bool {
        let Some(place) = self.made_at(object) else { return false };
        let generic = self.clues.as_ref().expect("it has the place").opens.calls[&place].generic;
        for method in self.methods_named(generic, method) {
            let pairs = self.pairs_of(&self.tree.params(&self.tree.functions[method as usize])[1..], args);
            self.learn_open(place, method, pairs, self.tree.span(object));
        }
        true
    }

    /// `object += value`
    pub(super) fn note_open_change(&mut self, object: ExprId, value: ExprId) -> bool {
        let Some(place) = self.made_at(object) else { return false };
        let generic = self.clues.as_ref().expect("it has the place").opens.calls[&place].generic;
        for method in self.methods_named(generic, "__iadd__") {
            let wanted = self.tree.params(&self.tree.functions[method as usize])[1].ty;
            let found = self.out.types[value.index()];
            let pair = wanted.map(|wanted| Pair { wanted, found, value: Some(value) });
            self.learn_open(place, method, pair.into_iter().collect(), self.tree.span(value));
        }
        true
    }

    /// `object[index]`, and what is there if this says it. Returns whether the object is one of
    /// these.
    pub(crate) fn note_open_item(&mut self, object: ExprId, index: ExprId, item: Option<Ty>) -> bool {
        let Some(place) = self.made_at(object) else { return false };
        let generic = self.clues.as_ref().expect("it has the place").opens.calls[&place].generic;
        let mut methods = self.methods_named(generic, "__setitem__");
        if methods.is_empty() {
            methods = self.methods_named(generic, "__getitem__");
        }
        for method in methods {
            let params = self.tree.params(&self.tree.functions[method as usize]);
            let (key, value) = (params[1].ty, params.get(2).and_then(|param| param.ty));
            let key = key.map(|wanted| Pair { wanted, found: self.out.types[index.index()], value: None });
            let item = value.zip(item).map(|(wanted, found)| Pair { wanted, found, value: None });
            self.learn_open(place, method, key.into_iter().chain(item).collect(), self.tree.span(object));
        }
        true
    }

    /// What an item of such an object is, as far as its call says that.
    pub(crate) fn item_of_open(&self, object: ExprId) -> Option<Ty> {
        let place = self.made_at(object)?;
        self.found_for_items(&self.clues.as_ref()?.opens.calls[&place])?.1
    }

    /// The type parameter that the items of such an object have, with what is known about it.
    fn found_for_items(&self, open: &Open) -> Option<(Sym, Option<Ty>)> {
        let method = *self.methods_named(open.generic, "__getitem__").first()?;
        let Expr::Name(item) = self.tree[self.tree.functions[method as usize].returns?] else { return None };
        let item = self.param_through(open.generic, method, item)?;
        open.found.iter().copied().find(|found| found.0 == item)
    }

    /// The same if only the use of an item says something about it. The call knows better.
    pub(super) fn note_open_hint(&mut self, object: ExprId, index: ExprId, item: Ty) -> bool {
        let Some(place) = self.made_at(object) else { return false };
        let open = &self.clues.as_ref().expect("it has the place").opens.calls[&place];
        let there = self.found_for_items(open).or(open.found.last().copied()).and_then(|found| found.1);
        let is_known = open.makes.is_some() || there.is_some_and(|ty| self.out.known.is_complete(ty));
        // `groups[key].append(item)`, where the call says that it is a list
        let is_sure = there.is_some_and(|there| self.out.known.kind(there) == self.out.known.kind(item));
        if let (false, Some(clues)) = (is_known || is_sure, &mut self.clues) {
            clues.opens.guessed.insert(place);
        }
        self.note_open_item(object, index, (!is_known).then_some(item))
    }

    /// Something else expects this type of the object. Returns whether it is one of these.
    pub(super) fn note_open_wanted(&mut self, id: ExprId, wanted: Ty) -> bool {
        let Some(place) = self.made_at(id) else { return false };
        let generic = self.clues.as_ref().expect("it has the place").opens.calls[&place].generic;
        if let Ty::Class(class) = self.out.known.sure(wanted)
            && let Some(types) = self.types_as(class, generic)
            && let Some(clues) = &mut self.clues
        {
            for (param, ty) in self.tree.generics[generic as usize].params.iter().zip(types) {
                let seen = clues.opens.seen.entry((place, param.name.sym)).or_default();
                seen.add(ty, self.tree.span(id));
            }
        }
        true
    }

    /// Whatever is known completely by now has a type of its own.
    pub(super) fn note_opens(&mut self) {
        let Some(clues) = self.clues.as_ref().filter(|clues| !clues.opens.calls.is_empty()) else { return };
        let within = clues.opens.within.keys().filter_map(|&slot| Some((None, clues.inside(slot)?.place)));
        let of = clues.opens.of.keys().filter_map(|&slot| Some((Some(slot), clues.opened(slot)?)));
        let mut solved: HashMap<Place, Option<Ty>> = HashMap::default();
        for (slot, place) in of.chain(within).collect::<Vec<_>>() {
            let ty = match solved.get(&place) {
                Some(&ty) => ty,
                None => {
                    let ty = self.solve_open(place, 0);
                    solved.insert(place, ty);
                    ty
                }
            };
            if let (Some(slot), Some(ty)) = (slot, ty) {
                let at = self.clues.as_ref().expect("checked above").opens.calls[&place].at;
                self.note(slot, ty, at);
            }
        }
    }

    /// The class for a call, if an earlier round found out what is done with its object.
    pub(crate) fn solved_open(&mut self, id: ExprId, generic: u32) -> Option<Item> {
        let opens = &self.clues.as_ref()?.opens;
        let types = opens.solved.get(&opens.root(self.tree.span(id).hi))?.clone();
        let item = self.instance(self.callee_span(id), generic, types)?;
        self.open.retain(|open| open.id != id);
        Some(item)
    }

    fn solve_open(&mut self, place: Place, depth: usize) -> Option<Ty> {
        let opens = &self.clues.as_ref()?.opens;
        let place = opens.root(place);
        let open = opens.calls.get(&place).filter(|_| depth < DEEPEST)?.clone();
        // All calls that make the same have a say.
        let group = opens.calls.iter().filter(|(other, _)| opens.root(**other) == place);
        let seeds: Vec<Found> = group.map(|(_, open)| open.found.clone()).collect();
        let before = opens.solved.get(&place).cloned();
        let mut types = vec![];
        for (index, &(sym, _)) in open.found.iter().enumerate() {
            if let Some((_, made)) = open.makes.filter(|makes| makes.0 == sym) {
                types.push(self.solve_open(made, depth + 1)?);
                continue;
            }
            let seen = self.clues.as_ref()?.opens.seen.get(&(place, sym));
            let seen: Vec<Ty> = seen.into_iter().flat_map(|seen| seen.seen.iter().map(|seen| seen.0)).collect();
            let seeds = seeds.iter().filter_map(|found| found.get(index)?.1);
            let all = seeds.chain(seen).try_fold(Ty::Unknown, |all, ty| Some(self.out.known.blend(all, ty)?.0));
            if all.is_none() {
                // `stack.push(1)` and `stack.push("a")`: a union may be the answer.
                self.clues.as_mut()?.clashes = true;
            }
            let ty = all.filter(|&ty| self.out.known.is_complete(ty) && ty != Ty::None);
            // A clash is no reason to go on with what was known before it.
            types.push(ty.or_else(|| before.as_ref()?.get(index).copied().filter(|_| all.is_some()))?);
        }
        for &(sym, slot) in &open.results {
            if let Some(index) = open.found.iter().position(|found| found.0 == sym) {
                self.note(slot, types[index], open.at);
            }
        }
        let item = self.instance(open.at, open.generic, types.clone());
        self.clues.as_mut()?.opens.solved.insert(place, types);
        match item? {
            Item::Class(class) => Some(Ty::Class(class as u16)),
            Item::Function(_) => None,
        }
    }
}

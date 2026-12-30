//! Hints: what code does with a value says something about its type. They only count where no
//! fact does.

use super::*;
use typhon_syntax::{BinaryOp, ClassKind, CompareOp, UnaryOp};

/// How one thing comes from another one that nobody knows the type of either.
#[derive(Clone, Copy)]
pub(super) enum Way {
    /// `a = b`
    Same,
    /// `for a in b`, or `a = b[0]`
    Item,
    /// `a, c = b`: which part of how many it is.
    Part(u16, u16),
    /// `for a in zip(b, c)`, or `enumerate(b)`: which part of `a` comes from there.
    PartOfItem(usize),
    /// `for a in b.items()`
    Entry,
}

/// What `slot` is says something about what `whole` is.
#[derive(Clone)]
pub(super) struct Origin {
    slot: Slot,
    whole: Slot,
    way: Way,
    at: Span,
}

impl Clues {
    /// What code does with a part says something about the whole.
    pub(super) fn trace_hints(&mut self) {
        let origins = std::mem::take(&mut self.origins);
        for hints in [&mut self.hints, &mut self.weak] {
            // What is known about the parts of something, even if that isn't all of them.
            let mut parts: HashMap<Slot, Vec<Ty>> = HashMap::default();
            // Those that come from others are further down in the text.
            for &Origin { slot, whole, way, at } in origins.iter().rev() {
                let known = self.known.get(&slot).copied().filter(|&ty| self.types.is_complete(ty));
                let found = hints.get(&slot).and_then(|hints| hints.all(&mut self.types)).or(known);
                let part = |types: &Types, index: usize| {
                    let all = found.and_then(|ty| types.parts(ty)).or(parts.get(&slot).map(|parts| &parts[..]));
                    all?.get(index).copied().filter(|&ty| ty != Ty::Unknown)
                };
                let ty = match way {
                    Way::Same => found,
                    Way::Item => found.map(|ty| self.types.list_of(ty)),
                    Way::Part(index, count) => found.and_then(|ty| {
                        let all = parts.entry(whole).or_insert_with(|| vec![Ty::Unknown; count as usize]);
                        *all.get_mut(index as usize)? = ty;
                        (!all.contains(&Ty::Unknown)).then(|| self.types.tuple_of(all.clone()))
                    }),
                    Way::PartOfItem(index) => part(&self.types, index).map(|ty| self.types.list_of(ty)),
                    Way::Entry => match [0, 1].map(|index| part(&self.types, index)) {
                        // Most dictionaries go from a text to something.
                        [key, Some(value)] => Some(self.types.dict_of(key.unwrap_or(Ty::Str), value)),
                        _ => None,
                    },
                };
                if let Some(ty) = ty {
                    hints.entry(whole).or_default().add(ty, at);
                }
            }
        }
    }
}

impl Checker<'_, '_> {
    /// Notes that a loop gives a variable what is in something else.
    pub(crate) fn note_items(&mut self, number: u32, whole: ExprId) {
        let variable = &self.variables[number as usize];
        let (slot, at) = (self.slot_of_variable(variable), name_at(self.source, variable.first));
        self.note_items_of(slot, whole, at);
        self.note_opened_items(slot, whole);
    }

    fn note_items_of(&mut self, slot: Slot, whole: ExprId, at: Span) {
        let args = match self.tree[whole] {
            Expr::Call { args, .. } | Expr::Method { args, .. } => &self.tree.args[args.range()],
            _ => return self.note_way(slot, whole, Way::Item, at),
        };
        let Some(first) = args.first().map(|arg| arg.value) else { return };
        match self.tree[whole] {
            Expr::Call { callee, .. } => match self.out.scope.get(callee) {
                Use::Builtin(Builtin::Enumerate) => self.note_way(slot, first, Way::PartOfItem(1), at),
                Use::Builtin(Builtin::Zip) => {
                    let args = args.iter().enumerate();
                    args.for_each(|(index, arg)| self.note_way(slot, arg.value, Way::PartOfItem(index), at));
                }
                Use::Builtin(Builtin::Reversed | Builtin::Sorted | Builtin::List | Builtin::Set) => {
                    self.note_items_of(slot, first, at);
                }
                _ => {}
            },
            Expr::Method { name, .. } if self.tree.symbols.name(name) == "items" => {
                self.note_way(slot, first, Way::Entry, at);
            }
            _ => {}
        }
    }

    /// Notes that a variable of a comprehension is a part of its item.
    pub(crate) fn note_bound(&mut self, number: u32, value: ExprId) {
        let variable = &self.variables[number as usize];
        let (slot, at) = (self.slot_of_variable(variable), name_at(self.source, variable.first));
        self.note_origin(slot, value, at);
        self.note_opened(slot, value);
    }

    /// Notes where the value of a variable comes from.
    pub(super) fn note_origin(&mut self, slot: Slot, value: ExprId, at: Span) {
        match self.tree[value] {
            Expr::Name(_) | Expr::Attribute { .. } => self.note_way(slot, value, Way::Same, at),
            Expr::Part { of, index, count } => self.note_way(slot, of, Way::Part(index, count), at),
            Expr::Item { object, index } if self.out.types[index.index()] == Ty::Int => {
                self.note_way(slot, object, Way::Item, at);
            }
            _ => {}
        }
    }

    fn note_way(&mut self, slot: Slot, whole: ExprId, way: Way, at: Span) {
        if !self.out.known.is_complete(self.out.types[whole.index()])
            && let Some((whole, _)) = self.slot_of(whole)
            && whole != slot
            && let Some(clues) = &mut self.clues
        {
            clues.origins.push(Origin { slot, whole, way, at });
        }
    }

    /// Whether something without a type is a dictionary, going by what else the code does with it.
    pub(super) fn is_looked_up(&self, object: ExprId, index: ExprId) -> bool {
        let (Some((slot, _)), Some(clues)) = (self.slot_of(object), &self.clues) else { return false };
        let has_dict = |hints: &Evidence| hints.seen.iter().any(|seen| self.out.known.kind(seen.0) == Some(Kind::Dict));
        let is_tested = matches!(self.tree[index], Expr::Name(key) if clues.looked_for.contains(&(slot, key)));
        is_tested || [&clues.hints, &clues.weak].iter().any(|hints| hints.get(&slot).is_some_and(has_dict))
    }

    /// What a built-in function takes most of the time.
    #[cold]
    pub(crate) fn hint_taken(&mut self, builtin: Builtin, args: &[(ExprId, Ty)]) {
        let ty = match builtin {
            Builtin::Chr | Builtin::Hex | Builtin::Oct | Builtin::Bin | Builtin::Abs => Ty::Int,
            Builtin::Round => Ty::Float,
            Builtin::Ord | Builtin::Int | Builtin::Float => Ty::Str,
            Builtin::Sum => self.out.known.list_of(Ty::Int),
            _ => return,
        };
        if let Some(&(value, _)) = args.first() {
            self.hint_likely(value, ty);
        }
    }

    /// What goes somewhere that takes many types, but one of them most of the time.
    pub(crate) fn hint_likely(&mut self, value: ExprId, ty: Ty) {
        if self.clues.is_some() && self.out.types[value.index()] == Ty::Unknown {
            self.hint_at(value, ty, true);
        }
    }

    /// If only one class has something with this name, the object is probably one of those.
    pub(crate) fn hint_member(&mut self, object: ExprId, name: &str) {
        let has = |class: u16| {
            let known = &self.out.known.classes[class as usize];
            known
                .fields
                .iter()
                .map(|field| field.name.sym)
                .chain(known.methods.iter().map(|method| method.0))
                .any(|sym| self.tree.symbols.name(sym) == name)
        };
        let all = self.out.known.prelude..self.out.known.classes.len() as u16;
        let all = all.filter(|&class| self.out.known.classes[class as usize].kind == ClassKind::Written);
        let all = all.filter(|&class| self.out.known.as_written(class) == class);
        let first = |class: u16| self.out.known.classes[class as usize].base.is_none_or(|base| !has(base));
        let mut firsts = all.filter(|&class| has(class) && first(class));
        if let (Some(class), None) = (firsts.next(), firsts.next()) {
            self.hint(object, Ty::Class(class));
        }
    }

    /// Both sides of an operator usually have the same type.
    pub(crate) fn hint_both(&mut self, left: ExprId, right: ExprId, op: Option<BinaryOp>) {
        let is_unknown = |id: ExprId| self.out.types[id.index()] == Ty::Unknown;
        if op == Some(BinaryOp::Pow) && is_unknown(left) && matches!(self.tree[right], Expr::Float(_)) {
            // `n ** 0.5` says nothing about `n`.
            return self.hint_at(left, Ty::Int, true);
        }
        if let Some(op) = op.filter(|&op| is_unknown(left) && is_unknown(right) && is_for_numbers(op)) {
            let ty = if op == BinaryOp::Div { Ty::Float } else { Ty::Int };
            return [left, right].into_iter().for_each(|id| self.hint_at(id, ty, true));
        }
        for (id, other) in [(left, right), (right, left)] {
            let (ty, known) = (self.out.types[id.index()], self.out.types[other.index()]);
            if !is_open(ty) || matches!(known, Ty::Unknown | Ty::Mixed | Ty::Type(_) | Ty::Each(_)) {
                continue;
            }
            let hint = match (op, known) {
                // Dividing makes most sense with fractions.
                (Some(BinaryOp::Div), _) => return self.hint_at(id, Ty::Float, true),
                (Some(BinaryOp::Mod), Ty::Str) => return,
                (Some(BinaryOp::Mul), Ty::Int) => return self.hint_at(id, Ty::Int, true),
                (Some(BinaryOp::Mul), Ty::Str | Ty::List(_)) => Ty::Int,
                (Some(_), Ty::None) => return,
                (_, Ty::Bool) => Ty::Int,
                (_, known) => known,
            };
            self.hint(id, hint);
        }
    }

    pub(crate) fn hint(&mut self, id: ExprId, ty: Ty) {
        self.hint_at(id, ty, false);
    }

    pub(super) fn hint_at(&mut self, id: ExprId, ty: Ty, is_weak: bool) {
        if self.clues.is_none() || ty == Ty::Unknown {
            return;
        }
        let at = self.tree.span(id);
        match self.tree[id] {
            _ if self.note_open_wanted(id, ty) => {}
            Expr::Item { object, index } if self.note_open_hint(object, index, ty) => {}
            Expr::Name(_) | Expr::Attribute { .. } => {
                let Some((slot, _)) = self.slot_of(id) else { return };
                let ty = self.of_one(slot, ty);
                if let (true, Some(clues)) = (ty != Ty::Unknown, &mut self.clues) {
                    let hints = if is_weak { &mut clues.weak } else { &mut clues.hints };
                    hints.entry(slot).or_default().add(ty, at);
                }
            }
            Expr::Operand { of, count: 1, .. } => self.hint_at(of, ty, is_weak),
            Expr::Or(items) => {
                self.tree.items[items.range()].iter().for_each(|&item| self.hint_at(item, ty, is_weak));
            }
            Expr::IfElse { then, other, .. } => {
                for item in [then, other] {
                    if !self.out.known.is_complete(self.out.types[item.index()]) {
                        self.hint_at(item, ty, is_weak);
                    }
                }
            }
            // What somebody expects of a call.
            Expr::Call { callee, .. } if let Use::Function(function) = self.out.scope.get(callee) => {
                self.hint_result(function, ty, at);
            }
            // A function inside of this one, or any other in a variable.
            Expr::Call { callee, .. } => {
                let known = self.slot_of_name(callee).and_then(|(slot, _)| self.known_here(slot));
                if let Some(Ty::Class(class)) = known
                    && self.tree.classes[class as usize].kind == ClassKind::Function
                {
                    self.hint_result(self.tree.classes[class as usize].methods.0, ty, at);
                }
            }
            Expr::Method { name, args } => {
                let object = self.tree.args[args.range()][0].value;
                let class = self.out.known.class(self.out.known.sure(self.out.types[object.index()]));
                if let Some(function) = class.and_then(|class| class.method(name)) {
                    self.hint_result(function, ty, at);
                }
            }
            // A part of a text is a text.
            Expr::Item { object, index } if self.out.is_slice(self.tree, index) => {
                self.hint_at(object, ty, is_weak);
            }
            Expr::Item { object, index } if self.out.types[object.index()] == Ty::Unknown => {
                let whole = self.whole_with(object, index, ty);
                self.hint_at(object, whole, is_weak);
            }
            // Numbers mostly come from numbers.
            Expr::Binary(op, left, right) if ty.is_number() => {
                let ty = if op == BinaryOp::Div { Ty::Float } else { ty };
                for item in [left, right] {
                    if self.out.types[item.index()] == Ty::Unknown {
                        self.hint_at(item, ty, true);
                    }
                }
            }
            Expr::Unary(UnaryOp::Neg | UnaryOp::Pos, inner) => self.hint_at(inner, ty, is_weak),
            _ => {}
        }
    }

    fn hint_result(&mut self, function: u32, ty: Ty, at: Span) {
        let function = &self.tree.functions[function as usize];
        let slot = self.slot_named(function.name);
        if let Some(clues) = self.clues.as_mut().filter(|_| function.returns.is_none()) {
            clues.weak.entry(slot).or_default().add(ty, at);
        }
    }

    /// Whoever tests a number for `None` is ready for that, even if it never comes.
    fn note_tested(&mut self, value: ExprId) {
        let ty = self.out.types[value.index()];
        let is_there = ty != Ty::Unknown && self.out.known.sure(ty) == ty;
        let (Expr::Name(_), Some((slot, number)), Some(clues)) =
            (&self.tree[value], self.slot_of(value), &mut self.clues)
        else {
            return;
        };
        // What a function has just set itself certainly isn't `None`.
        if is_there && (number.is_none() || clues.params.contains(&slot)) {
            clues.widened.entry(slot).or_default().add(Ty::None, self.tree.span(value));
        }
    }

    /// Two lists can only be equal if they have the same type, and so can all others that
    /// have items. Often one of them just doesn't have a `None` this time.
    fn note_equal(&mut self, left: ExprId, right: ExprId) {
        let (l, r) = (self.out.types[left.index()], self.out.types[right.index()]);
        let known = &mut self.out.known;
        if l != r
            && known.kind(l).is_some()
            && known.kind(l) == known.kind(r)
            // What isn't the same will never be equal, which a union would only hide.
            && let Some((both, _)) = known.unmixed(|known| known.blend(l, r))
            && known.is_complete(both)
        {
            for (side, _) in [(left, l), (right, r)].into_iter().filter(|side| side.1 != both) {
                if let (Some((slot, _)), Some(clues)) = (self.slot_of(side), &mut self.clues) {
                    clues.widened.entry(slot).or_default().add(both, self.tree.span(side));
                }
            }
        }
    }

    /// `left op right`, where one side may be a parameter that nobody knows.
    pub(crate) fn hint_compared(&mut self, op: CompareOp, left: ExprId, right: ExprId) {
        match op {
            CompareOp::Is | CompareOp::IsNot => {
                if matches!(self.tree[right], Expr::NoneValue) {
                    self.hint(left, Ty::None);
                    self.note_tested(left);
                }
            }
            CompareOp::In | CompareOp::NotIn => {
                let whole = self.out.types[right.index()];
                let item = if whole == Ty::Str { Some(whole) } else { self.out.known.item(whole) };
                // `key in whole`, and `whole[key]` somewhere else
                if let (Ty::Unknown, Expr::Name(key), Some((slot, _)), Some(clues)) =
                    (whole, self.tree[left], self.slot_of(right), &mut self.clues)
                {
                    clues.looked_for.insert((slot, key));
                }
                if let (Ty::Unknown | Ty::None, Some(item)) = (self.out.types[left.index()], item) {
                    self.hint(left, item);
                }
            }
            _ => {
                if matches!(op, CompareOp::Eq | CompareOp::Ne) {
                    self.note_equal(left, right);
                }
                self.hint_both(left, right, None);
            }
        }
    }
}

/// Whether an operator mostly has numbers on both sides. `+` joins as often as it adds.
fn is_for_numbers(op: BinaryOp) -> bool {
    use BinaryOp::*;
    matches!(op, Sub | Mul | Div | FloorDiv | Mod | Pow)
}

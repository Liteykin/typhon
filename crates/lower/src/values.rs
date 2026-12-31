//! Expressions. They keep Python's order: left to right, and each value once.

use crate::Constant;
use crate::build::{Builder, Join, UNSET};
use typhon_base::{Source, Span};
use typhon_check::{Kind, Place, Plain, Ty};
use typhon_ir::*;
use typhon_syntax::{BinaryOp, Builtin, CompareOp, Expr, ExprId, Fit, Gives, Name, Sym, UnaryOp};

impl Builder<'_, '_, '_> {
    pub fn value(&mut self, id: ExprId) -> Val {
        if let Some(value) = self.computed(id) {
            return value.expect("only `None` has no value");
        }
        if let Expr::Place = self.program.tree[id] {
            return self.place_of_call();
        }
        if let Some(class) = self.held(id) {
            return class;
        }
        let value = self.before_cast(id);
        let checked = self.program.checked;
        if let Some(&found) = checked.held.get(&id) {
            return self.held_value(value, found);
        }
        match checked.casts.get(&id) {
            Some(cast) => self.at(self.program.tree.span(id), |b| b.cast_any(value, cast, checked.ty(id))),
            // It can only ever be `None`, even if something else could be where it comes from or goes.
            None if checked.ty(id) == Ty::None => self.nothing(),
            None => value,
        }
    }

    /// The value of an expression, which can still be an `Any` where its place wants something else.
    pub fn before_cast(&mut self, id: ExprId) -> Val {
        let tree = self.program.tree;
        let shown = tree.shown.iter().find(|shown| shown.0 == id);
        let span = shown.map_or_else(|| tree.span(id), |shown| shown.1);
        let value = self.at(span, |b| b.expression(id));
        let value = self.plain(id, value);
        let checked = self.program.checked;
        if let Some(viewed) = &checked.viewed {
            if viewed.fleeting.contains(&id) {
                self.call_function(viewed.let_go, &[value]);
            }
            self.passed.extend(viewed.calls.get(&id).map(|&call| (call, value)));
        }
        value
    }

    /// A member of an enum can stand for its value, a `NamedTuple` for a plain tuple, and any object
    /// for the number that it says it is.
    pub fn plain(&mut self, id: ExprId, value: Val) -> Val {
        let (function, wanted) = match self.program.checked.plain.get(&id) {
            None => return value,
            Some(&(Plain::Asked(name), Ty::Class(class))) => {
                return self.dispatch(class, name, value, &[]).expect("it returns a number");
            }
            Some(&(Plain::Instead(function), _)) => {
                self.release(value);
                return self.call_function(function, &[]).expect("it returns a list");
            }
            Some(&(Plain::By(function), _)) => (function, self.program.machine(Some(self.program.checked.ty(id)))),
            Some(&(_, ty)) => return self.all_plain(value, ty, self.program.checked.ty(id)),
        };
        let plain = |b: &mut Self, member| b.call_function(function, &[member]).expect("it returns something");
        if !matches!(self.program.checked.ty(id), Ty::Maybe(_)) {
            return plain(self, value);
        }
        let is_there = self.is_none(value, false);
        let there = |b: &mut Self| {
            let member = b.is_maybe(b.f.ty(value)).map_or(value, |_| b.field(value, 1));
            let plain = plain(b, member);
            b.fit(plain, wanted)
        };
        self.either(is_there, there, |b| b.zero(wanted))
    }

    /// The same for a value that can be of several classes, or already be plain.
    fn all_plain(&mut self, value: Val, ty: Ty, wanted: Ty) -> Val {
        let (known, plain) = (&self.program.checked.known, wanted);
        let wanted = self.program.machine(Some(wanted));
        let object = |b: &mut Self, object: Val, class: u16| {
            const ITSELF: u32 = u32::MAX;
            let ask = |b: &mut Self, method: u32| {
                let plain = match method {
                    ITSELF => object,
                    _ => b.call_function(method, &[object]).expect("it returns something"),
                };
                Some(b.fit(plain, wanted))
            };
            let method = |class: u16| known.method_for(class, plain).unwrap_or(ITSELF);
            b.by_class(class, object, method, ask).expect("each one is something")
        };
        if let Ty::Class(class) = ty {
            return object(self, value, class);
        }
        self.value_by_type(value, ty, &mut |b, found| match found {
            Some((value, Ty::Class(class))) => object(b, value, class),
            Some((value, _)) => b.fit(value, wanted),
            None => b.zero(wanted),
        })
    }

    /// The value of an expression, or nothing if it is `None`.
    pub fn value_or_nothing(&mut self, id: ExprId) -> Option<Val> {
        if self.program.checked.ty(id) == Ty::None {
            self.effect(id);
            return None;
        }
        Some(self.value(id))
    }

    /// Runs an expression for what it does, and ignores its value.
    pub fn effect(&mut self, id: ExprId) {
        if self.computed(id).is_some() {
            return;
        }
        let tree = self.program.tree;
        let result = match tree[id] {
            Expr::Str(_) | Expr::NoneValue | Expr::Operand { .. } => None,
            Expr::Call { callee, args } => self.at(tree.span(id), |b| b.call(id, callee, args)),
            Expr::Method { name, args } => self.at(tree.span(id), |b| b.method(id, name, args)),
            Expr::Apply(args) => self.at(tree.span(id), |b| b.apply(id, args)),
            _ => Some(self.value(id)),
        };
        if let Some(value) = result.filter(|_| self.reachable && self.is_measured()) {
            self.keep(value);
        }
    }

    pub fn or_none(&mut self, value: Option<Val>) -> Val {
        value.unwrap_or_else(|| self.nothing())
    }

    fn expression(&mut self, id: ExprId) -> Val {
        let (tree, checked) = (self.program.tree, self.program.checked);
        if let Some(value) = self.program.constant(id) {
            return self.constant(value);
        }
        match tree[id] {
            Expr::Str(text) => {
                let written = &self.program.checked.patterns[&id];
                let pattern = self.literal_text(&*tree.texts[text as usize]);
                let (flags, code) = (self.int(written.flags.into()), self.literal_text(&*written.code));
                let (all_flags, names) = (self.int(written.all_flags.into()), self.literal_text(&*written.names));
                let made = self.call_function(written.maker, &[pattern, flags, code, all_flags, names]);
                made.expect("it returns the object")
            }
            Expr::Bytes(text) => {
                let (text, one_by_one) = (self.literal_text(&*tree.texts[text as usize]), self.int(0));
                self.routine(Routine::BytesOf, &[text, one_by_one], self.program.ty(id))
            }
            Expr::Float(_) | Expr::Bool(_) => unreachable!("these are constants"),
            // Whatever isn't a constant needs more than 64 bits.
            Expr::Int(value) => self.huge(value.to_string()),
            Expr::HugeInt(text) => self.huge(tree.texts[text as usize].to_string()),
            Expr::Each { .. } | Expr::Bind { .. } | Expr::Slice(_) | Expr::Show { .. } | Expr::Spread(_) => {
                unreachable!("the checker rejects these as values")
            }
            Expr::Join(items) => {
                let mut pieces = vec![];
                self.pieces(items, true, &mut pieces);
                self.text_of(pieces)
            }
            Expr::Fill { items, values, .. } => {
                let mut pieces = vec![];
                let values = self.filled(items, values, true, &mut pieces);
                let text = self.text_of(pieces);
                self.let_go_of(&values);
                text
            }
            Expr::Operand { of, index, .. } => {
                let whole = self.value(of);
                let is_tuple = matches!(self.program.checked.ty(of), Ty::Tuple(_));
                if is_tuple { self.field(whole, index.into()) } else { whole }
            }
            Expr::Tuple(items) => {
                let (ty, items) = (self.program.ty(id), &tree.items[items.range()]);
                if self.program.checked.ty(id) == Ty::Empty(Kind::Tuple) {
                    // It is only added to other tuples, where it makes no difference.
                    return self.int(0);
                }
                if self.tuple_parts(ty).is_none() {
                    return self.literal(ty, items);
                }
                let mut parts = vec![];
                for &item in items {
                    let Expr::Spread(more) = tree[item] else {
                        parts.push(self.side(item));
                        continue;
                    };
                    let more = self.side(more);
                    let count = self.tuple_parts(self.f.ty(more)).map_or(0, <[Type]>::len) as u32;
                    parts.extend((0..count).map(|index| self.field(more, index)));
                }
                self.tuple(ty, &parts)
            }
            Expr::Part { of, index, count } => self.part_of(id, of, index, count),
            Expr::PartOfMany { of, index, least } => {
                let whole = self.whole(of, 0);
                if let Some(parts) = self.tuple_parts(self.f.ty(whole)) {
                    let index = if index < 0 { parts.len() as i32 + index as i32 } else { index as i32 };
                    return self.field(whole, index as u32);
                }
                if index == 0 {
                    self.has_parts(of, whole, least, true);
                }
                let mut place = self.int(index.into());
                if index < 0 {
                    let length = self.part(Part::Length, whole);
                    place = self.emit(Op::Binary(Binary::Add, length, place), Type::Int);
                }
                self.item(whole, place)
            }
            Expr::OtherParts { of, before, after } => {
                let (whole, ty) = (self.whole(of, 0), self.program.ty(id));
                if let Some(parts) = self.tuple_parts(self.f.ty(whole)) {
                    let mine = before as usize..parts.len() - after as usize;
                    let values: Vec<Val> = mine.map(|index| self.field(whole, index as u32)).collect();
                    return self.list_of(ty, &values);
                }
                if before == 0 {
                    self.has_parts(of, whole, after, true);
                }
                let (first, length, after) =
                    (self.int(before.into()), self.part(Part::Length, whole), self.int(after.into()));
                let end = self.emit(Op::Binary(Binary::Sub, length, after), Type::Int);
                self.rest_of(whole, [first, end], ty)
            }
            Expr::Pause { how, value } => self.at(tree.span(id), |b| b.stop_for(id, how, value)),
            Expr::NoneValue => self.nothing(),
            Expr::IsMain => self.constant(Constant::Bool(true)),
            Expr::Place => self.place_of_call(),
            Expr::Name(sym) if self.scope.sources.iter().any(|source| source.0 == sym) => {
                self.as_items(id, self.program.ty(id))
            }
            Expr::Name(sym) => {
                let name = Name { sym, at: tree.span(id).lo };
                let value = self.read(name);
                if checked.nothings.contains(&id) {
                    // The variable could have something for another `@overload`.
                    return self.zero(self.program.ty(id));
                }
                if self.was_tested(id) {
                    self.not_none(value, self.none_again(id), "");
                }
                self.as_known(id, value)
            }
            Expr::Unary(UnaryOp::Not, _) | Expr::Compare(..) | Expr::Chain(_) => self.truth(id),
            Expr::Unary(op, inner) if let Ty::Class(class) = self.program.checked.ty(inner) => {
                let name = match op {
                    UnaryOp::Neg => Sym::NEG,
                    UnaryOp::Pos => Sym::POS,
                    _ => Sym::INVERT,
                };
                let value = self.value(inner);
                self.ask(class, name, value, &[])
            }
            Expr::Unary(op, inner) => {
                let value = self.value(inner);
                let whole = self.program.ty(id);
                self.each_number(value, whole, &mut |b, value| b.unary(op, value))
            }
            Expr::Binary(..) => self.operators(id),
            Expr::SetName { target, value } => {
                let value = self.value(value);
                self.write_variable(target, value);
                value
            }
            Expr::Take { target, value } => {
                let before = self.apart.len();
                let value = self.value(value);
                self.apart.truncate(before);
                self.write_variable(target, value);
                self.constant(Constant::Bool(true))
            }
            Expr::Fits { value, .. } if let Some(others) = self.program.checked.asked_too.get(&id) => {
                let wanted: Vec<Ty> = [Ty::BuiltIn(Builtin::Dict)].into_iter().chain(others.iter().copied()).collect();
                self.is_one_of_these(value, &wanted)
            }
            Expr::Fits { value, how, parts } => self.fits(value, how, parts),
            Expr::And(_) | Expr::Or(_) | Expr::IfElse { .. } if !self.sets_in(id).is_empty() => {
                self.choice_with_sets(id)
            }
            Expr::And(items) | Expr::Or(items) => {
                // `a and b` is `a` when that decides the answer, and `b` otherwise.
                let is_and = matches!(tree[id], Expr::And(_));
                let (last, first) = tree.items[items.range()].split_last().expect("`and` has two sides");
                let mut ends = vec![];
                let after = self.new_block();
                for &item in first {
                    let ty = self.program.ty(id);
                    let (value, test) = match self.value_or_nothing(item) {
                        // It is tested before it gets the type of the whole, which may not
                        // know `None` any more.
                        Some(value) => {
                            let test = self.is_true(value, self.program.checked.ty(item));
                            (self.fit_choice(value, ty), test)
                        }
                        None => (self.zero(ty), self.constant(Constant::Bool(false))),
                    };
                    let next = self.new_block();
                    let args = self.list(&[value]);
                    let (go_on, stop) = (self.target(next), Target { block: after, args });
                    ends.push(value);
                    self.end(if is_and { End::Branch(test, go_on, stop) } else { End::Branch(test, stop, go_on) });
                    self.start(next);
                }
                let value = self.value_like(*last, id);
                let args = self.list(&[value]);
                self.end(End::Jump(Target { block: after, args }));
                self.start(after);
                self.param(self.f.ty(value))
            }
            Expr::IfElse { test, then, other } => {
                let is_value =
                    |id| matches!(tree[id], Expr::Name(_) | Expr::NoneValue) || self.program.constant(id).is_some();
                if is_value(then) && is_value(other) && self.is_simple(test) {
                    let test = self.truth(test);
                    let (yes, no) = (self.value_like(then, id), self.value_like(other, id));
                    return self.emit(Op::Select(test, yes, no), self.f.ty(yes));
                }
                let (yes, no) = (self.new_block(), self.new_block());
                let (to_yes, to_no) = (self.target(yes), self.target(no));
                self.branch(test, to_yes, to_no);
                self.start(yes);
                let first = self.value_like(then, id);
                let first = (self.block, first);
                self.start(no);
                let second = self.value_like(other, id);
                let second = (self.block, second);
                self.meet_with_value(&[first, second])
            }
            Expr::Call { callee, args } => {
                let value = self.call(id, callee, args).map(|answer| self.guarded(id, answer));
                self.or_none(value)
            }
            Expr::Method { name, args } => {
                let value = self.method(id, name, args).map(|answer| self.guarded(id, answer));
                self.or_none(value)
            }
            Expr::Apply(args) => {
                let value = self.apply(id, args);
                self.or_none(value)
            }
            Expr::Closure { function, defaults } => self.closure(function, defaults),
            Expr::Skip(_) => unreachable!("only the checker goes past it"),
            Expr::Attribute { object, name } if checked.by_class.contains_key(&id) => {
                self.of_its_class(id, object, name, &[])
            }
            Expr::Attribute { object, name } => {
                let value = self.attribute(object, name);
                if self.f.op(value) == Op::Null {
                    return value;
                }
                if self.was_tested(id) {
                    self.not_none(value, self.none_again(id), "");
                }
                self.as_known(id, value)
            }
            Expr::Item { object, index } => {
                let list = self.sure(object, Failure::NoneItems, "'NoneType' object is not subscriptable");
                if !matches!(checked.ty(object), Ty::Class(_)) && checked.is_slice(tree, index) {
                    return self.slice(id, list, index);
                }
                if let Some(parts) = self.tuple_parts(self.f.ty(list)) {
                    let part = match tree.literal_int(index) {
                        Some(at) => self.field(list, if at < 0 { parts.len() as i64 + at } else { at } as u32),
                        None => {
                            let index = self.side(index);
                            self.any_part(id, (list, object), index)
                        }
                    };
                    return self.as_tested(id, part);
                }
                let method = checked.get_item(index);
                let at = index;
                let index = match tree.literal_int(index) {
                    Some(place) => self.int(place),
                    None => self.side(index),
                };
                if let Ty::Class(class) = self.program.checked.ty(object) {
                    return self.ask(class, method, list, &[index]);
                }
                if self.is_map(list) {
                    let place = self.place_of_item(list, index, at);
                    let value = self.value_at(list, place);
                    return self.as_tested(id, value);
                }
                let whole = self.declared(id).map_or(self.program.ty(id), |ty| self.program.machine(Some(ty)));
                let item = self.item_at(list, (index, at), whole);
                self.as_tested(id, item)
            }
            Expr::List(items) => self.literal(self.program.ty(id), &tree.items[items.range()]),
            Expr::Dict(items) => self.dict_display(self.program.ty(id), &tree.items[items.range()]),
            Expr::Set(items) => self.set_display(self.program.ty(id), &tree.items[items.range()], true),
            Expr::Comprehension { gives: gives @ (Gives::Set | Gives::Dict), .. } => self.map_comprehension(id, gives),
            Expr::Comprehension { .. } => self.comprehension(id),
        }
    }

    /// Whether a value has the form that a pattern wants.
    fn fits(&mut self, id: ExprId, how: Fit, parts: u16) -> Val {
        let ty = self.program.checked.ty(id);
        let value = self.value(id);
        let has_parts = |b: &mut Self, value: Val| match how {
            Fit::Exactly | Fit::AtLeast if b.tuple_parts(b.f.ty(value)).is_none() => {
                let (length, wanted) = (b.part(Part::Length, value), b.int(parts.into()));
                b.compare_ints(if how == Fit::Exactly { Order::Eq } else { Order::Ge }, length, wanted)
            }
            // The type says it all.
            _ => b.constant(Constant::Bool(true)),
        };
        if self.is_union(value) {
            let known = &self.program.checked.known;
            let fitting = known.fitting(ty, how, parts);
            let tests: Vec<Val> =
                fitting.iter().map(|&wanted| self.if_of(value, ty, wanted, |b, value| has_parts(b, value))).collect();
            return self.combine(Binary::Or, &tests);
        }
        let Ty::Maybe(_) = ty else { return has_parts(self, value) };
        let is_there = self.is_none(value, false);
        let (yes, no) = (self.new_block(), self.new_block());
        self.end(End::Branch(is_there, self.target(yes), self.target(no)));
        self.start(yes);
        let sure = self.fit(value, self.program.machine(Some(self.program.checked.known.sure(ty))));
        let found = has_parts(self, sure);
        let found = (self.block, found);
        self.start(no);
        let nothing = self.constant(Constant::Bool(false));
        self.meet_with_value(&[found, (self.block, nothing)])
    }

    /// Gives every variable that only a `:=` in this expression sets some value, for the case
    /// that it never gets there. The checker makes sure that nobody reads it then.
    pub fn give_sets_a_value(&mut self, id: ExprId) {
        let tree = self.program.tree;
        if tree.named.is_empty() {
            return;
        }
        for set in tree.named_in(tree.first_of(id), id.index() + 1) {
            let (target, _) = tree.named_by(set);
            if let Some(slot) = self.slot(target)
                && self.vars[slot as usize] == UNSET
            {
                let value = self.zero(self.variable_type(target));
                self.set(slot, value);
            }
        }
    }

    /// The variables that a `:=` in this expression sets, except those in memory.
    pub fn sets_in(&mut self, id: ExprId) -> Vec<u32> {
        let tree = self.program.tree;
        if tree.named.is_empty() {
            return vec![];
        }
        let sets = tree.named_in(tree.first_of(id), id.index() + 1);
        let slots: Vec<u32> = sets.filter_map(|set| self.slot(tree.named_by(set).0)).collect();
        self.distinct(slots.into_iter())
    }

    /// `a and b`, `a or b` or `a if test else b`, where some of the parts set variables.
    fn choice_with_sets(&mut self, id: ExprId) -> Val {
        let tree = self.program.tree;
        let ty = self.program.ty(id);
        // A part can be sure that one before it has set something, just from its value.
        self.give_sets_a_value(id);
        // The value is one more of the variables that can differ where the ways meet. In code that
        // never runs, none of them gets there.
        let nothing = self.zero(ty);
        self.with_slots(&[nothing], |b, whole| {
            let mut join = Join { slots: b.sets_in(id), jumps: vec![] };
            join.slots.push(whole[0]);
            match tree[id] {
                Expr::And(items) | Expr::Or(items) => {
                    let is_and = matches!(tree[id], Expr::And(_));
                    let (last, first) = tree.items[items.range()].split_last().expect("`and` has two sides");
                    for &item in first {
                        let (value, test) = match b.value_or_nothing(item) {
                            Some(value) => {
                                let test = b.is_true(value, b.program.checked.ty(item));
                                (b.fit_choice(value, ty), test)
                            }
                            None => (b.zero(ty), b.constant(Constant::Bool(false))),
                        };
                        b.set(whole[0], value);
                        let (next, stop) = (b.new_block(), b.new_block());
                        let (go_on, stop_here) = (b.target(next), b.target(stop));
                        let is_going_on = if is_and { (go_on, stop_here) } else { (stop_here, go_on) };
                        b.end(End::Branch(test, is_going_on.0, is_going_on.1));
                        b.start(stop);
                        b.jump_to(&mut join);
                        b.start(next);
                    }
                    let value = b.value_like(*last, id);
                    b.set(whole[0], value);
                    b.jump_to(&mut join);
                }
                Expr::IfElse { test, then, other } => {
                    let (mut yes, mut no) = (Join::of(&join.slots), Join::of(&join.slots));
                    b.decide(test, &mut yes, &mut no);
                    let start = b.mark();
                    for (way, part) in [(yes, then), (no, other)] {
                        b.meet(way);
                        // With a test like `1 or …`, only one of them can happen.
                        if b.reachable {
                            let value = b.value_like(part, id);
                            b.set(whole[0], value);
                            b.jump_to(&mut join);
                        }
                        b.go_back(start);
                    }
                }
                _ => unreachable!("nothing else is one"),
            }
            b.meet(join);
        })[0]
    }

    /// What was computed before, for something that is used several times.
    pub fn computed(&self, id: ExprId) -> Option<Option<Val>> {
        self.wholes.iter().rev().find(|whole| whole.0 == id).map(|whole| whole.1)
    }

    /// The type of the list that takes the items of what is taken apart, if it isn't one itself.
    pub fn is_apart(&self, of: ExprId) -> Option<Ty> {
        let checked = self.program.checked;
        match self.program.tree[of] {
            Expr::Name(name) if self.scope.sources.iter().any(|source| source.0 == name) => Some(checked.ty(of)),
            _ => checked.apart.get(&of).copied(),
        }
    }

    /// The value of what is taken apart, computed only once for all of its parts. `count` says
    /// how many there have to be, or is 0.
    fn whole(&mut self, of: ExprId, count: u16) -> Val {
        let checked = self.program.checked;
        let Some(list) = self.is_apart(of) else { return self.value(of) };
        if let Some(&(_, list)) = self.apart.iter().rev().find(|apart| apart.0 == of) {
            return list;
        }
        let ty = self.program.forms.machine(checked, Some(list));
        let source = self.source(of);
        // Python says how many keys a dictionary has if it has too many.
        let count = if let Ty::Dict(_) = checked.ty(of) { 0 } else { count };
        let list = self.at(self.targets_of(of), |b| b.collect_parts(&source, ty, count));
        self.apart.push((of, list));
        list
    }

    /// The targets that get the parts of a value. That is where Python takes it apart.
    fn targets_of(&self, of: ExprId) -> Span {
        self.targets.filter(|targets| targets.0 == of).map_or(self.program.tree.span(of), |targets| targets.1)
    }

    /// Looks if a list has as many items as there should be, or at least that many.
    fn has_parts(&mut self, of: ExprId, list: Val, count: u16, or_more: bool) {
        let (length, count) = (self.part(Part::Length, list), self.int(count.into()));
        let is_right = self.compare_ints(if or_more { Order::Ge } else { Order::Eq }, length, count);
        // `a, b = zip(*rows)` has a list here, where Python has something that gives the parts.
        let tree = self.program.tree;
        let is_zip = matches!(tree[of], Expr::Call { callee, .. } if tree.symbols.name(callee) == "zip");
        let is_less = is_zip.then(|| self.compare_ints(Order::Le, length, count));
        let found = match is_less {
            Some(is_less) => {
                let unknown = self.int(i64::MAX);
                self.emit(Op::Select(is_less, length, unknown), Type::Int)
            }
            None => length,
        };
        self.at(self.targets_of(of), |b| b.is_as_many(is_right, Some(found), count, or_more));
    }

    /// Fails if not. A generator that gives too many doesn't tell how many it `found`.
    pub fn is_as_many(&mut self, is_right: Val, found: Option<Val>, count: Val, or_more: bool) {
        let (wrong, go_on) = (self.new_block(), self.new_block());
        self.end(End::Branch(is_right, self.target(go_on), self.target(wrong)));
        self.start(wrong);
        let or_more = self.int(or_more as i64);
        let found = found.unwrap_or_else(|| self.int(i64::MAX));
        let args = self.list(&[found, count, or_more]);
        self.emit(Op::Runtime(Routine::NotAsMany, args), Type::Nothing);
        self.end(End::Never);
        self.start(go_on);
    }

    fn part_of(&mut self, id: ExprId, of: ExprId, index: u16, count: u16) -> Val {
        let whole = self.whole(of, count);
        if self.is_union(whole) {
            // The checker made sure that all of them are tuples with that many parts.
            let ty = self.program.ty(id);
            return self.value_by_type(whole, self.program.checked.ty(of), &mut |b, found| match found {
                Some((tuple, _)) => {
                    let part = b.field(tuple, index.into());
                    b.fit(part, ty)
                }
                None => b.zero(ty),
            });
        }
        if self.tuple_parts(self.f.ty(whole)).is_some() {
            return self.field(whole, index.into());
        }
        if index == 0 {
            self.has_parts(of, whole, count, false);
        }
        let place = self.int(index.into());
        self.item(whole, place)
    }

    /// A value that has the type of a larger expression, where it may be a plain `None`.
    fn value_like(&mut self, id: ExprId, whole: ExprId) -> Val {
        let ty = self.program.ty(whole);
        match self.value_or_nothing(id) {
            Some(value) => self.fit_choice(value, ty),
            None => self.zero(ty),
        }
    }

    /// One of several values with one type for all. A list of objects of a class below, which a
    /// parameter such as `Iterable[A]` takes as it is, meets lists of other ones here.
    fn fit_choice(&mut self, value: Val, wanted: Type) -> Val {
        let value = self.fit(value, wanted);
        let is_list = |ty| {
            let Type::Ref(shape) = ty else { return false };
            matches!(self.program.layouts().get(shape.0 as usize), Some(Layout::List(_) | Layout::Row(_)))
        };
        let have = self.f.ty(value);
        if have != wanted && is_list(have) && is_list(wanted) {
            return self.emit(Op::Unary(Unary::Known, value), wanted);
        }
        value
    }

    fn huge(&mut self, digits: String) -> Val {
        let text = self.text(digits);
        self.emit(Op::Huge(text), Type::Int)
    }

    /// `a + b + c + …` can be very long, so this goes down the left side in a loop.
    fn operators(&mut self, id: ExprId) -> Val {
        let tree = self.program.tree;
        let (mut spine, mut at) = (vec![], id);
        while let (Expr::Binary(op, left, right), None) = (tree[at], self.repeated(at)) {
            spine.push((op, right, at));
            at = left;
        }
        let first = match self.repeated(at) {
            Some(parts) => self.at(tree.span(at), |b| b.repeat_item(b.program.ty(at), parts)),
            None => self.value(at),
        };
        let mut next = spine.iter().rev().skip(1).map(|&(_, right, id)| [right, id]).collect::<Vec<_>>().into_iter();
        spine.into_iter().rev().fold(first, |left, (op, right, id)| {
            let checked = self.program.checked;
            // `10 ** digits * x`
            let other = next.next().filter(|&[other, whole]| checked.ty(other) == checked.ty(whole));
            let ty = other.map(|[other, _]| self.program.ty(other)).filter(|&ty| self.has_fractions(ty));
            if let (BinaryOp::Pow, Some(ty), true) = (op, ty, self.is_open_power(id)) {
                return self.at(tree.span(id), |b| {
                    let power = b.value(right);
                    b.power_or_fraction(left, power, |b, value| b.fit(value, ty))
                });
            }
            if let Some(special) = checked.special(Place::Whole(id)) {
                return self.at(tree.span(id), |b| {
                    let value = b.value(right);
                    b.operate(special, left, value, [Ty::Unknown, Ty::Unknown])
                });
            }
            if let (BinaryOp::Add, Ty::Str, Some((between, items))) = (op, checked.ty(id), self.joined(right)) {
                return self.at(tree.span(id), |b| {
                    let between = b.value(between);
                    b.join_each(Some(left), between, items)
                });
            }
            self.at(tree.span(id), |b| b.operator(op, left, right, b.program.ty(id)))
        })
    }

    /// `left op right`, where the right side hasn't been computed yet.
    /// `whole` is the type of the result.
    pub fn operator(&mut self, op: BinaryOp, left: Val, right: ExprId, whole: Type) -> Val {
        // `2 ** -1` is a float in Python, while `2 ** 1` is an int.
        let negative = op == BinaryOp::Pow && self.program.tree.literal_int(right).is_some_and(|p| p < 0);
        if self.has_fractions(whole)
            && self.is_open_power(right)
            && let Expr::Binary(_, base, power) = self.program.tree[right]
        {
            let (base, power) = (self.value(base), self.value(power));
            return self.power_or_fraction(base, power, |b, right| {
                b.both_numbers(left, right, whole, &mut |b, left, right| b.arithmetic(op, left, right, false))
            });
        }
        let right = self.value(right);
        let parts = [left, right].map(|v| self.tuple_parts(self.f.ty(v)).map(|parts| parts.len() as u32));
        let is_empty = |v: Val| op == BinaryOp::Add && self.f.ty(v) == Type::Int;
        let parts = match parts {
            [None, second @ Some(_)] if is_empty(left) => [Some(0), second],
            [first @ Some(_), None] if is_empty(right) => [first, Some(0)],
            parts => parts,
        };
        if let [Some(first), Some(second)] = parts {
            let mut both: Vec<Val> = (0..first).map(|index| self.field(left, index)).collect();
            both.extend((0..second).map(|index| self.field(right, index)).collect::<Vec<_>>());
            // Where the sum goes, tuples of any length can be.
            let is_row = self.tuple_parts(whole).is_none();
            return if is_row { self.list_of(whole, &both) } else { self.tuple(whole, &both) };
        }
        if self.is_union(left) || self.is_union(right) {
            return self
                .both_numbers(left, right, whole, &mut |b, left, right| b.arithmetic(op, left, right, negative));
        }
        if self.is_text(left) || self.is_text(right) {
            return self.text_operator(op, left, right);
        }
        if self.is_map(left) {
            let both = self.map_operator(op, left, right, whole);
            self.become_like(both, left);
            return both;
        }
        if self.f.ty(left).is_ref() || self.f.ty(right).is_ref() || self.is_row(whole) {
            return self.list_operator(op, left, right, whole);
        }
        self.arithmetic(op, left, right, negative)
    }

    /// A bool counts as 0 or 1 in arithmetic.
    pub fn widen(&mut self, value: Val) -> Val {
        match (self.f.ty(value), self.f.op(value)) {
            (_, Op::Bool(value)) => self.int(value as i64),
            (Type::Bool, _) => self.emit(Op::Unary(Unary::BoolToInt, value), Type::Int),
            _ => value,
        }
    }

    pub fn float(&mut self, value: Val) -> Val {
        let value = self.widen(value);
        match (self.f.ty(value), self.f.op(value)) {
            (_, Op::Int(value)) => self.emit(Op::Float(value as f64), Type::Float),
            (Type::Int, _) => self.emit(Op::Unary(Unary::IntToFloat, value), Type::Float),
            _ => value,
        }
    }

    /// `bool(value)` and `not value`. After `a or b` has asked the object it finds, they ask it once
    /// more.
    pub fn truth_of_whole(&mut self, id: ExprId) -> Val {
        let ty = self.program.checked.ty(id);
        if matches!(self.program.tree[id], Expr::And(_) | Expr::Or(_)) && self.asks_truth(ty) {
            let value = self.value(id);
            return self.is_true(value, ty);
        }
        self.truth(id)
    }

    /// Whether an expression counts as true.
    pub fn truth(&mut self, id: ExprId) -> Val {
        let tree = self.program.tree;
        match tree[id] {
            Expr::Unary(UnaryOp::Not, inner) => {
                let inner = self.truth_of_whole(inner);
                self.not(inner)
            }
            Expr::Compare(op, left, right) if let Some(same) = self.compare_classes(op, left, right) => same,
            Expr::Compare(op, left, right) if matches!(self.program.checked.ty(right), Ty::Each(_)) => {
                self.at(tree.span(id), |b| b.is_in_source(left, right, op == CompareOp::In))
            }
            Expr::Compare(op, left, right) => {
                let (l, r) = (self.side(left), self.side(right));
                self.at(tree.span(id), |b| b.compare_sides(op, (l, left), (r, right)))
            }
            Expr::And(items) | Expr::Or(items) if self.all_simple(id) => {
                let op = if matches!(tree[id], Expr::And(_)) { Binary::And } else { Binary::Or };
                let items: Vec<Val> = tree.items[items.range()].iter().map(|&i| self.truth(i)).collect();
                self.combine(op, &items)
            }
            Expr::Chain(links) if self.all_simple(id) => {
                let links: Vec<_> = tree.links[links.range()].iter().map(|&(op, v)| (op, (self.side(v), v))).collect();
                let tests: Vec<Val> = links.windows(2).map(|w| self.compare_sides(w[1].0, w[0].1, w[1].1)).collect();
                self.combine(Binary::And, &tests)
            }
            Expr::And(_) | Expr::Or(_) if !self.sets_in(id).is_empty() => self.decided(id),
            Expr::And(_) | Expr::Or(_) | Expr::Chain(_) => {
                let (yes, no) = (self.new_block(), self.new_block());
                let (to_yes, to_no) = (self.target(yes), self.target(no));
                self.branch(id, to_yes, to_no);
                self.start(yes);
                let first = (yes, self.constant(Constant::Bool(true)));
                self.start(no);
                let second = (no, self.constant(Constant::Bool(false)));
                self.meet_with_value(&[first, second])
            }
            // An earlier test may not hold any more, and this asks again.
            Expr::Attribute { object, name }
                if self.was_tested(id)
                    && let Some(declared) = self.declared(id)
                    && self.program.checked.known.sure(declared) == self.program.checked.ty(id) =>
            {
                let value = self.at(tree.span(id), |b| b.attribute(object, name));
                self.is_true(value, declared)
            }
            _ => match self.value_or_nothing(id) {
                Some(value) => self.is_true(value, self.program.checked.ty(id)),
                None => self.constant(Constant::Bool(false)),
            },
        }
    }

    /// One side of a comparison. A plain `None` has no type of its own there.
    pub fn side(&mut self, id: ExprId) -> Val {
        let value = self.value_or_nothing(id);
        self.or_none(value)
    }

    pub fn combine(&mut self, op: Binary, tests: &[Val]) -> Val {
        let (first, rest) = tests.split_first().expect("there is at least one test");
        rest.iter().fold(*first, |all, &next| self.emit(Op::Binary(op, all, next), Type::Bool))
    }

    pub fn not(&mut self, value: Val) -> Val {
        // Only for ints: a float that isn't a number is neither below nor above another.
        if let Op::Compare(order, a, b) = self.f.op(value)
            && self.f.ty(a) != Type::Float
        {
            return self.emit(Op::Compare(order.opposite(), a, b), Type::Bool);
        }
        self.emit(Op::Unary(Unary::Not, value), Type::Bool)
    }

    pub fn is_true(&mut self, value: Val, ty: Ty) -> Val {
        if ty == Ty::None {
            return self.constant(Constant::Bool(false));
        }
        if self.is_union(value) {
            return self.value_by_type(value, ty, &mut |b, found| match found {
                Some((value, ty)) => b.is_true(value, ty),
                None => b.constant(Constant::Bool(false)),
            });
        }
        if let Some(class) = self.has_own_truth(ty) {
            return self.own_truth(class, value, ty);
        }
        match self.f.ty(value) {
            Type::Int => {
                let zero = self.int(0);
                self.compare_ints(Order::Ne, value, zero)
            }
            Type::Float => {
                let zero = self.constant(Constant::Float(0.0));
                self.emit(Op::Compare(Order::Ne, value, zero), Type::Bool)
            }
            Type::Ref(_) => self.is_there(value, ty),
            whole @ Type::Value(_) => match self.is_maybe(whole) {
                Some(inner) => {
                    let (is_there, inner) = (self.field(value, 0), self.fit(value, inner));
                    let is_true = self.is_true(inner, self.program.checked.known.sure(ty));
                    self.emit(Op::Binary(Binary::And, is_there, is_true), Type::Bool)
                }
                None => self.constant(Constant::Bool(true)),
            },
            _ => value,
        }
    }

    /// `None` and an empty list count as false, and any other object as true.
    fn is_there(&mut self, value: Val, ty: Ty) -> Val {
        let (sure, always) = (self.program.checked.known.sure(ty), !matches!(ty, Ty::Maybe(_)));
        if self.program.checked.known.parts(sure).is_some_and(<[Ty]>::is_empty) {
            return self.constant(Constant::Bool(false));
        }
        if self.program.checked.known.kind(sure).is_none() && sure != Ty::Str {
            return if always { self.constant(Constant::Bool(true)) } else { self.is_none(value, false) };
        }
        let has_items = |b: &mut Self| {
            if b.is_text(value) {
                return b.has_letters(value);
            }
            let part = if b.is_map(value) { Part::Used } else { Part::Length };
            let (length, zero) = (b.part(part, value), b.int(0));
            b.compare_ints(Order::Ne, length, zero)
        };
        if always {
            return has_items(self);
        }
        let is_there = self.is_none(value, false);
        let (before, there, after) = (self.block, self.new_block(), self.new_block());
        let no = self.list(&[is_there]);
        self.end(End::Branch(is_there, self.target(there), Target { block: after, args: no }));
        debug_assert_ne!(before, there);
        self.start(there);
        let answer = has_items(self);
        let args = self.list(&[answer]);
        self.end(End::Jump(Target { block: after, args }));
        self.start(after);
        self.param(Type::Bool)
    }

    pub fn compare_ints(&mut self, order: Order, left: Val, right: Val) -> Val {
        self.emit(Op::Compare(order, left, right), Type::Bool)
    }

    fn is_member(&self, value: Val) -> bool {
        let ty = self.f.ty(value);
        let Type::Value(shape) = self.is_maybe(ty).unwrap_or(ty) else { return false };
        matches!(self.program.layouts()[shape.0 as usize], Layout::Class { .. })
    }

    /// The enums that an object can be a member of. With a base, a member is an object on the heap,
    /// and there can be several for the same one.
    fn enums_of(&self, object: Val) -> Vec<u16> {
        let Type::Ref(shape) = self.f.ty(object) else { return vec![] };
        let Some(class) = self.program.class_with(shape) else { return vec![] };
        let family = self.program.checked.known.family(class);
        family.filter(|&class| self.program.tree.classes[class as usize].members > 0).collect()
    }

    fn can_be_same_member(&self, left: Val, right: Val) -> bool {
        let enums = self.enums_of(left);
        !enums.is_empty() && self.enums_of(right).iter().any(|class| enums.contains(class))
    }

    /// `left is right`, if both can be a member of the same enum.
    fn is_same_member(&mut self, left: Val, right: Val) -> Val {
        let same = self.emit(Op::Compare(Order::Eq, left, right), Type::Bool);
        let (enums, others) = (self.enums_of(left), self.enums_of(right));
        let class_of = |b: &Self, object: Val| {
            let Type::Ref(shape) = b.f.ty(object) else { unreachable!("it has an address") };
            b.program.class_with(shape).expect("only classes have members")
        };
        let classes = [left, right].map(|object| class_of(self, object));
        let of = |class: u16| if others.contains(&class) { class.into() } else { u32::MAX };
        let no = |b: &mut Self| b.constant(Constant::Bool(false));
        self.either(
            same,
            |b| b.constant(Constant::Bool(true)),
            |b| {
                let answer = b.by_class(classes[0], left, of, |b, class| {
                    let class = class as u16;
                    if !enums.contains(&class) {
                        return Some(no(b));
                    }
                    let test = b.is_instance(right, classes[1], &[class]);
                    let shape = b.program.shape_of_class(class);
                    let number = |b: &mut Self| {
                        let [left, right] = [left, right].map(|member| b.get_part(member, shape, 0));
                        b.compare_ints(Order::Eq, left, right)
                    };
                    Some(b.either(test, number, no))
                });
                answer.expect("every class has an answer")
            },
        )
    }

    /// Whether these have different types, and can be equal because of what one of them stands for
    /// or because of its `__eq__`.
    pub fn has_stand_in(&self, a: Val, b: Val) -> bool {
        let types = [self.f.ty(a), self.f.ty(b)];
        types[0] != types[1]
            && (types.iter().any(|&ty| self.program.has_equals(ty)) || self.program.related_strangers(types).is_some())
    }

    /// Whether those two are equal.
    pub fn equal_with_stand_in(&mut self, a: Val, b: Val) -> Val {
        self.equal_besides_none(a, b, |build, a, b| {
            match build.program.related_strangers([a, b].map(|v| build.f.ty(v))) {
                Some(sides) => build.partial_equality(Sym::EQ, (a, Ty::Class(sides[0])), (b, Ty::Class(sides[1]))),
                None => build.equal_plain(a, b),
            }
        })
    }

    /// The same if one of them stands for something, or if only one of them is an object.
    pub fn equal_plain(&mut self, a: Val, b: Val) -> Val {
        // What stands for something never asks further.
        let is_plain = |v: Val| !self.program.plain_types(self.f.ty(v)).is_empty();
        let is_first = is_plain(a) || !is_plain(b) && self.program.has_equals(self.f.ty(a));
        let (object, other) = if is_first { (a, b) } else { (b, a) };
        self.equal_besides_none(object, other, |build, object, other| build.equal_to_object(object, other))
    }

    /// The same for an object that is there, which decides it.
    pub fn equal_to_object(&mut self, object: Val, other: Val) -> Val {
        let exact = self.program.telling_objects(self.f.ty(other)).filter(|_| self.f.op(other) != Op::Null);
        self.as_plain(object, Some(other), Constant::Bool(false), &mut |build, plain| {
            let compare = |b: &mut Self| match b.can_match(b.f.ty(plain), b.f.ty(other)) {
                true => b.compare(CompareOp::Eq, plain, other),
                false => b.constant(Constant::Bool(false)),
            };
            let Some((class, all)) = &exact else { return compare(build) };
            let is_one = build.is_instance(other, *class, all);
            build.either(is_one, |b| b.never_asked(), compare)
        })
    }

    /// Does something with the number, the text or the tuple that an object is. If it is none and
    /// has an `__eq__` for others, that gets the `other` value. Without both, the answer is `no`.
    pub fn as_plain(
        &mut self,
        object: Val,
        other: Option<Val>,
        no: Constant,
        each: &mut dyn FnMut(&mut Self, Val) -> Val,
    ) -> Val {
        let program = self.program;
        let known = &program.checked.known;
        let (Type::Ref(shape) | Type::Value(shape)) = self.f.ty(object) else { unreachable!("it is one") };
        let class = program.class_with(shape).expect("it has a class");
        let of = |c: u16| {
            let class = &known.classes[c as usize];
            let asked = class.method(Sym::EQ).filter(|_| other.is_some() && program.asks_about_others(c));
            asked.or_else(|| class.plain()).unwrap_or(u32::MAX)
        };
        let is_plain = |method: u32| {
            let class = program.tree.functions[method as usize].class;
            class.is_some_and(|class| known.classes[class as usize].plain() == Some(method))
        };
        let answer = self.by_class(class, object, of, |b, method| match (method, other) {
            (u32::MAX, _) => Some(b.constant(no)),
            (method, _) if !program.can_run(method) => Some(b.never_asked()),
            (method, Some(other)) if !is_plain(method) => Some(b.ask_about_other(method, object, other)),
            // What is equal to an object of the library doesn't have to be equal to its plain value.
            _ if let Some(own) = program.own_equality(method).filter(|_| other.is_some()) => {
                Some(b.as_plain_inside(own, object, other, each))
            }
            _ => {
                let plain = b.call_function(method, &[object]).expect("it returns something");
                let is_library = |c: u16| Source::is_library(program.tree.classes[c as usize].file as usize);
                Some(match program.checked.signatures[method as usize].returns {
                    Some(Ty::Class(inside)) if is_library(inside) => b.as_plain_inside(inside, plain, other, each),
                    _ => each(b, plain),
                })
            }
        });
        answer.expect("every path has an answer")
    }

    /// What only unused code asks for, or what nobody can answer, has no code.
    fn never_asked(&mut self) -> Val {
        let never = self.constant(Constant::Bool(false));
        self.check(never, Failure::OtherEqual);
        never
    }

    /// The same for what is in an object of a class below one of the library. That has exactly this
    /// class.
    fn as_plain_inside(
        &mut self,
        class: u16,
        object: Val,
        other: Option<Val>,
        each: &mut dyn FnMut(&mut Self, Val) -> Val,
    ) -> Val {
        let program = self.program;
        let known = &program.checked.known;
        let mut whole = |b: &mut Self| {
            let Some(method) = known.classes[class as usize].plain() else {
                // A complex number can be equal to other numbers itself.
                let equal = known.classes[class as usize].method(Sym::EQ);
                return match equal.zip(other).filter(|_| program.asks_about_others(class)) {
                    Some((equal, _)) if !program.can_run(equal) => b.never_asked(),
                    Some((equal, other)) => b.ask_about_other(equal, object, other),
                    None => b.constant(Constant::Bool(false)),
                };
            };
            if !program.can_run(method) {
                return b.never_asked();
            }
            let plain = b.call_function(method, &[object]).expect("it returns something");
            each(b, plain)
        };
        let declared = other.and_then(|other| match self.f.ty(other) {
            Type::Ref(shape) | Type::Value(shape) => Some((other, program.class_with(shape)?)),
            _ => None,
        });
        let equal = known.classes[class as usize].method(Sym::EQ);
        let (Some(equal), Some((other, declared))) = (equal, declared) else { return whole(self) };
        // Two of them can have more in common than what they are for others, like an order.
        const ITSELF: u32 = u32::MAX - 1;
        let returns = |method: u32| program.checked.signatures[method as usize].returns;
        let is_inside = |&method: &u32| returns(method) == Some(Ty::Class(class));
        let of = |c: u16| match known.is_below(c, class) {
            true => ITSELF,
            false => known.classes[c as usize].plain().filter(is_inside).unwrap_or(u32::MAX),
        };
        let answer = self.by_class(declared, other, of, |b, method| {
            if method == u32::MAX {
                return Some(whole(b));
            }
            let other = match method {
                _ if !program.can_run(equal) => return Some(b.never_asked()),
                ITSELF => other,
                method if !program.can_run(method) => return Some(b.never_asked()),
                method => b.call_function(method, &[other]).expect("it returns something"),
            };
            Some(b.ask_for_equality(equal, object, other, |b| b.constant(Constant::Bool(false))))
        });
        answer.expect("every path has an answer")
    }

    /// Asks an `__eq__` about something that isn't an object, if it can take that.
    fn ask_about_other(&mut self, method: u32, object: Val, other: Val) -> Val {
        let ty = self.f.ty(other);
        let program = self.program;
        let is_none = self.f.op(other) == Op::Null;
        let takes_it = |&&version: &&u32| {
            if is_none {
                return matches!(program.checked.signatures[version as usize].params[1], Ty::Maybe(_));
            }
            let takes = program.whole.signatures[version as usize].params[1];
            let sure = self.is_maybe(takes).unwrap_or(takes);
            takes == ty || sure == ty || self.choices(sure).is_some_and(|all| all.contains(&ty))
        };
        let others = program.checked.equalities.get(&method).into_iter().flatten();
        if let Some(&version) = [&method].into_iter().chain(others).find(takes_it) {
            return self.ask_for_equality(version, object, other, |b| b.constant(Constant::Bool(false)));
        }
        let checked = program.checked;
        let class = program.tree.functions[method as usize].class.expect("it is a method") as u16;
        if program.answer_for_others(class) == Some(false) {
            return self.constant(Constant::Bool(false));
        }
        // Then the value that the object stands for would decide.
        let is_left_open =
            checked.declines.contains_key(&method) && checked.known.classes[class as usize].plain().is_some();
        let kinds = program.kinds_refused(method);
        if !is_left_open && program.is_always_plain(ty) && kinds & kind::ALL != kind::ALL {
            // Its test can hold for what the other object stands for.
            return match checked.strangers.get(&method).is_some_and(|stranger| stranger.is_exact) {
                true => self.never_asked(),
                false => self.as_plain(other, None, Constant::Bool(false), &mut |build, plain| {
                    build.ask_about_other(method, object, plain)
                }),
            };
        }
        if is_left_open || kinds & program.kind_of(ty) != 0 {
            let never = self.constant(Constant::Bool(false));
            self.check(never, Failure::OtherEqual);
        } else if kinds & kind::ASKED != 0 {
            let none = self.zero(program.whole.signatures[method as usize].params[1]);
            return self.ask_for_equality(method, object, none, |b| b.constant(Constant::Bool(false)));
        }
        self.constant(Constant::Bool(false))
    }

    pub fn compare(&mut self, op: CompareOp, left: Val, right: Val) -> Val {
        if let CompareOp::Is | CompareOp::IsNot = op
            && (self.is_union(left) || self.is_union(right))
        {
            let same = self.same_unions(left, right);
            return if op == CompareOp::Is { same } else { self.not(same) };
        }
        if let CompareOp::Eq | CompareOp::Ne = op
            && !self.is_union(left)
            && !self.is_union(right)
            && self.has_stand_in(left, right)
        {
            let equal = self.equal_with_stand_in(left, right);
            return if op == CompareOp::Eq { equal } else { self.not(equal) };
        }
        if let CompareOp::Eq | CompareOp::Ne = op
            && self.are_unlike(left, right)
        {
            return self.constant(Constant::Bool(op == CompareOp::Ne));
        }
        if let CompareOp::Eq | CompareOp::Ne = op
            && let Some(equal) = self.equal_to_row(left, right).or_else(|| self.equal_to_row(right, left))
        {
            return if op == CompareOp::Eq { equal } else { self.not(equal) };
        }
        if !matches!(op, CompareOp::In | CompareOp::NotIn) {
            // Only one of them has a length that the types know.
            if let Some(left) = self.as_row(left, self.f.ty(right)) {
                return self.compare(op, left, right);
            }
            if let Some(right) = self.as_row(right, self.f.ty(left)) {
                return self.compare(op, left, right);
            }
        }
        let positive = match op {
            CompareOp::Eq | CompareOp::Ne => Some(CompareOp::Eq),
            CompareOp::Is | CompareOp::IsNot => Some(CompareOp::Is),
            _ => None,
        };
        if let Some(positive) = positive
            && (self.is_union(left) || self.is_union(right))
        {
            let equal = self.equal_unions(positive, left, right, false);
            return if op == positive { equal } else { self.not(equal) };
        }
        let is_value = |v| matches!(self.f.ty(v), Type::Value(_));
        let has_value = is_value(left) || is_value(right);
        match op {
            CompareOp::Is | CompareOp::IsNot if self.f.op(right) == Op::Null && !self.f.ty(left).is_ref() => {
                return self.is_none(left, op == CompareOp::Is);
            }
            CompareOp::Is | CompareOp::IsNot if self.f.op(left) == Op::Null && !self.f.ty(right).is_ref() => {
                return self.is_none(right, op == CompareOp::Is);
            }
            // Only the members of an enum can be compared like that without being on the heap.
            CompareOp::Is | CompareOp::IsNot if self.is_member(left) || self.is_member(right) => {
                return self.equal_values(left, right, op == CompareOp::Is);
            }
            CompareOp::Is | CompareOp::IsNot if has_value => {
                let same = self.same_part(left, right);
                return if op == CompareOp::Is { same } else { self.not(same) };
            }
            CompareOp::Eq | CompareOp::Ne if has_value => return self.equal_values(left, right, op == CompareOp::Eq),
            CompareOp::Is | CompareOp::IsNot if self.can_be_same_member(left, right) => {
                let same = self.is_same_member(left, right);
                return if op == CompareOp::Is { same } else { self.not(same) };
            }
            CompareOp::Is | CompareOp::IsNot
                if [left, right].iter().all(|&v| self.f.op(v) != Op::Null)
                    && [left, right].iter().any(|&v| self.is_shared_function(v)) =>
            {
                let args = [left, right];
                let same = self.routine(Routine::SameFunction, &args, Type::Int);
                return self.answer(same, op == CompareOp::Is);
            }
            CompareOp::Is | CompareOp::IsNot => {
                let order = if op == CompareOp::Is { Order::Eq } else { Order::Ne };
                return self.emit(Op::Compare(order, left, right), Type::Bool);
            }
            CompareOp::In | CompareOp::NotIn if self.is_text(right) => {
                return self.text_contains(left, right, op == CompareOp::In);
            }
            CompareOp::In | CompareOp::NotIn => return self.contains(left, right, op == CompareOp::In),
            CompareOp::Eq | CompareOp::Ne => {}
            _ if self.is_map(left) => return self.compare_sets(op, left, right),
            _ if self.is_ordered(self.f.ty(left)) => return self.order_tuples(order_of(op), left, right),
            _ => {}
        }
        if self.is_union(left) || self.is_union(right) {
            return self.both_numbers(left, right, Type::Bool, &mut |b, left, right| b.compare(op, left, right));
        }
        if self.is_text(left) && self.is_text(right) {
            return self.compare_texts(op, left, right);
        }
        if self.f.ty(left).is_ref() {
            return self.equal(left, right, op == CompareOp::Eq);
        }
        self.order_numbers(order_of(op), left, right)
    }

    /// Whether a value can be a function like `len`, which each place that mentions it makes anew.
    fn is_shared_function(&self, value: Val) -> bool {
        let Type::Ref(shape) = self.f.ty(value) else { return false };
        matches!(
            self.program.layouts().get(shape.0 as usize),
            Some(Layout::Class { equality: layout::Equality::Method(_), .. })
        )
    }

    /// Compares two numbers of any type.
    pub fn order_numbers(&mut self, order: Order, left: Val, right: Val) -> Val {
        if (self.f.ty(left), self.f.ty(right)) == (Type::Bool, Type::Bool) && matches!(order, Order::Eq | Order::Ne) {
            return self.emit(Op::Compare(order, left, right), Type::Bool);
        }
        let (left, right) = (self.widen(left), self.widen(right));
        let types = (self.f.ty(left), self.f.ty(right));
        // An int that is exactly a float needs no care.
        let is_exact = |v: Val| self.known_int(v).is_some_and(|int| int.unsigned_abs() <= 1 << 53);
        let (left, right) = match types {
            (Type::Int, Type::Float) if is_exact(left) => (self.float(left), right),
            (Type::Float, Type::Int) if is_exact(right) => (left, self.float(right)),
            _ => (left, right),
        };
        let op = match (self.f.ty(left), self.f.ty(right)) {
            (Type::Int, Type::Float) => Op::CompareMixed(order, left, right),
            (Type::Float, Type::Int) => Op::CompareMixed(order.flipped(), right, left),
            _ => Op::Compare(order, left, right),
        };
        self.emit(op, Type::Bool)
    }

    /// `-value` and the like, for a number.
    fn unary(&mut self, op: UnaryOp, value: Val) -> Val {
        let value = self.widen(value);
        match op {
            UnaryOp::Neg if self.f.ty(value) == Type::Float => self.emit(Op::Unary(Unary::Negate, value), Type::Float),
            UnaryOp::Neg => {
                let zero = self.int(0);
                self.emit(Op::Binary(Binary::CheckedSub, zero, value), Type::Int)
            }
            UnaryOp::Invert => {
                let ones = self.int(-1);
                self.emit(Op::Binary(Binary::Xor, value, ones), Type::Int)
            }
            UnaryOp::Pos | UnaryOp::Not => value,
        }
    }

    pub fn arithmetic(&mut self, op: BinaryOp, left: Val, right: Val, negative_power: bool) -> Val {
        use BinaryOp::*;
        let types = (self.f.ty(left), self.f.ty(right));
        let plain = match op {
            And => Some(Binary::And),
            Or => Some(Binary::Or),
            Xor => Some(Binary::Xor),
            _ => None,
        };
        if let ((Type::Bool, Type::Bool), Some(plain)) = (types, plain) {
            return self.emit(Op::Binary(plain, left, right), Type::Bool);
        }
        let (left, right) = (self.widen(left), self.widen(right));
        match (op, self.f.op(right)) {
            (Div | FloorDiv | Mod, Op::Int(by)) if by != 0 => self.works(Failure::DivideByZero),
            (Div | FloorDiv | Mod, Op::Float(by)) if by != 0.0 => self.works(Failure::DivideByZero),
            (Shl | Shr, Op::Int(0..)) => self.works(Failure::NegativeShift),
            _ => {}
        }
        let float = types.0 == Type::Float || types.1 == Type::Float;
        if float || negative_power {
            let (left, right) = (self.float(left), self.float(right));
            return self.floats(op, left, right);
        }
        if op == Div {
            // Rounds once, from the exact result, even for numbers beyond 2 ** 53.
            if self.known_int(right).is_none_or(|b| b == 0) {
                let zero = self.int(0);
                let holds = self.compare_ints(Order::Ne, right, zero);
                self.check(holds, Failure::DivideByZero);
            }
            return self.emit(Op::Binary(Binary::Ratio, left, right), Type::Float);
        }
        self.ints(op, left, right)
    }

    fn floats(&mut self, op: BinaryOp, a: Val, b: Val) -> Val {
        if matches!(op, BinaryOp::Div | BinaryOp::FloorDiv | BinaryOp::Mod)
            && !matches!(self.f.op(b), Op::Float(value) if value != 0.0)
        {
            let zero = self.constant(Constant::Float(0.0));
            let holds = self.emit(Op::Compare(Order::Ne, b, zero), Type::Bool);
            self.check(holds, Failure::DivideByZero);
        }
        let routine = |b: &mut Self, routine, args: [Val; 2]| {
            let args = b.list(&args);
            b.emit(Op::Runtime(routine, args), Type::Float)
        };
        let plain = match op {
            BinaryOp::Add => Binary::Add,
            BinaryOp::Sub => Binary::Sub,
            BinaryOp::Mul => Binary::Mul,
            BinaryOp::Div => Binary::Div,
            BinaryOp::FloorDiv => return routine(self, Routine::FloorDivide, [a, b]),
            BinaryOp::Mod => return routine(self, Routine::Remainder, [a, b]),
            BinaryOp::Pow => return routine(self, Routine::PowerFloats, [a, b]),
            _ => unreachable!("the checker rejects bit operations on floats"),
        };
        self.emit(Op::Binary(plain, a, b), Type::Float)
    }

    /// Whether these are numbers of which some can be floats.
    fn has_fractions(&self, ty: Type) -> bool {
        let is_number = |ty: &Type| matches!(ty, Type::Int | Type::Float | Type::Bool);
        ty == Type::Float || self.choices(ty).is_some_and(|all| all.contains(&Type::Float) && all.iter().all(is_number))
    }

    /// Whether this is a power of ints that is a float for some exponents. Where a float is
    /// needed anyway, that is no problem.
    fn is_open_power(&self, id: ExprId) -> bool {
        let Expr::Binary(BinaryOp::Pow, base, power) = self.program.tree[id] else { return false };
        let is_whole = |id| matches!(self.program.checked.ty(id), Ty::Int | Ty::Bool);
        [id, base, power].into_iter().all(is_whole) && self.program.tree.literal_int(power).is_none()
    }

    /// `base ** power`, and what is done with it as an int or as a float.
    fn power_or_fraction(&mut self, base: Val, power: Val, then: impl Fn(&mut Self, Val) -> Val) -> Val {
        let (base, power, zero) = (self.widen(base), self.widen(power), self.int(0));
        let is_whole = self.compare_ints(Order::Ge, power, zero);
        let whole = |b: &mut Self| {
            let whole = b.routine(Routine::PowerInts, &[base, power], Type::Int);
            then(b, whole)
        };
        self.either(is_whole, whole, |b| {
            let (base, power) = (b.float(base), b.float(power));
            let fraction = b.floats(BinaryOp::Pow, base, power);
            then(b, fraction)
        })
    }

    /// An exponent below zero makes a float, and its type says that it doesn't.
    fn check_power(&mut self, a: Val, b: Val) {
        let zero = self.int(0);
        let is_whole = self.compare_ints(Order::Ge, b, zero);
        let is_number = self.compare_ints(Order::Ne, a, zero);
        let holds = self.combine(Binary::Or, &[is_whole, is_number]);
        self.check(holds, Failure::ZeroToNegativePower);
        self.check(is_whole, Failure::FractionResult);
    }

    /// Picks the cheapest correct form when a number is known.
    fn ints(&mut self, op: BinaryOp, a: Val, b: Val) -> Val {
        let (left, right) = (self.known_int(a), self.known_int(b));
        if let (Some(left), Some(right)) = (left, right)
            && let Some(result) = fold(op, left, right)
        {
            return self.int(result);
        }
        let power_of_two = right.filter(|r| *r > 0 && r.count_ones() == 1);
        let mut emit = |op, a, b| self.emit(Op::Binary(op, a, b), Type::Int);
        match (op, right) {
            (BinaryOp::Add | BinaryOp::Sub | BinaryOp::Or | BinaryOp::Xor | BinaryOp::Shr | BinaryOp::Shl, Some(0)) => {
                a
            }
            (BinaryOp::Mul | BinaryOp::FloorDiv | BinaryOp::Pow, Some(1)) => a,
            (BinaryOp::Add, _) => emit(Binary::CheckedAdd, a, b),
            (BinaryOp::Sub, _) => emit(Binary::CheckedSub, a, b),
            (BinaryOp::Mul, _) => emit(Binary::CheckedMul, a, b),
            (BinaryOp::And, _) => emit(Binary::And, a, b),
            (BinaryOp::Or, _) => emit(Binary::Or, a, b),
            (BinaryOp::Xor, _) => emit(Binary::Xor, a, b),
            (BinaryOp::FloorDiv | BinaryOp::Mod, _) if power_of_two.is_some() => {
                // Shifting and masking round down, just as Python does.
                let size = power_of_two.expect("just checked");
                let (op, by) = match op {
                    BinaryOp::FloorDiv => (Binary::Shr, size.trailing_zeros() as i64),
                    _ => (Binary::And, size - 1),
                };
                let by = self.int(by);
                self.emit(Op::Binary(op, a, by), Type::Int)
            }
            (BinaryOp::FloorDiv, _) => emit(Binary::CheckedFloorDiv, a, b),
            (BinaryOp::Mod, _) => emit(Binary::Mod, a, b),
            (BinaryOp::Shl, _) => emit(Binary::CheckedShl, a, b),
            (BinaryOp::Shr, Some(0..=63)) => emit(Binary::Shr, a, b),
            (BinaryOp::Shr, _) => emit(Binary::CheckedShr, a, b),
            // Beyond that, only the powers of 0, 1 and -1 fit.
            (BinaryOp::Pow, Some(by @ 2..64)) => {
                let bits = (0..by.ilog2()).rev().map(|bit| by >> bit & 1 == 1);
                bits.fold(a, |power, is_odd| {
                    let square = emit(Binary::CheckedMul, power, power);
                    if is_odd { emit(Binary::CheckedMul, square, a) } else { square }
                })
            }
            (BinaryOp::Pow, _) => {
                self.check_power(a, b);
                self.routine(Routine::PowerInts, &[a, b], Type::Int)
            }
            (BinaryOp::MatMul | BinaryOp::DivMod, _) => unreachable!("only classes have it"),
            (BinaryOp::Div, _) => unreachable!("handled above, because it gives a float"),
        }
    }
}

fn order_of(op: CompareOp) -> Order {
    match op {
        CompareOp::Eq => Order::Eq,
        CompareOp::Ne => Order::Ne,
        CompareOp::Lt => Order::Lt,
        CompareOp::Le => Order::Le,
        CompareOp::Gt => Order::Gt,
        CompareOp::Ge => Order::Ge,
        _ => unreachable!("this isn't about an order"),
    }
}

/// The result of an operation on two known numbers, if it has one.
fn fold(op: BinaryOp, a: i64, b: i64) -> Option<i64> {
    match op {
        BinaryOp::Add => a.checked_add(b),
        BinaryOp::Sub => a.checked_sub(b),
        BinaryOp::Mul => a.checked_mul(b),
        BinaryOp::And => Some(a & b),
        BinaryOp::Or => Some(a | b),
        BinaryOp::Xor => Some(a ^ b),
        BinaryOp::Shr if b >= 0 => Some(a >> b.min(63)),
        BinaryOp::Shl if (0..63).contains(&b) => a.checked_mul(1 << b),
        BinaryOp::Pow => u32::try_from(b).ok().and_then(|b| a.checked_pow(b)),
        BinaryOp::FloorDiv | BinaryOp::Mod if b != 0 => {
            let (quotient, rest) = (a.checked_div(b)?, a.checked_rem(b)?);
            let down = rest != 0 && (rest < 0) != (b < 0);
            Some(if op == BinaryOp::Mod { rest + if down { b } else { 0 } } else { quotient - down as i64 })
        }
        _ => None,
    }
}

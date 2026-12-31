//! Objects: how they are made, their attributes, and `None`.

use crate::Constant;
use crate::build::{Builder, What};
use crate::forms::Compared;
use crate::shapes;
use typhon_base::Span;
use typhon_check::{Place, Ty, Use};
use typhon_ir::layout::FIELDS;
use typhon_ir::*;
use typhon_syntax::{CompareOp, Expr, ExprId, Sym};

impl<'b, 'c> Builder<'b, 'c, '_> {
    /// The value of an expression whose type says that it isn't `None`. A test may have
    /// told the checker so, long before. Then `failure` is what happens if that isn't true
    /// any more.
    pub fn sure(&mut self, id: ExprId, failure: Failure, text: &str) -> Val {
        let tree = self.program.tree;
        if let Some(Some(value)) = self.computed(id) {
            return value;
        }
        if let Some(cast) = self.program.checked.casts.get(&id)
            && !matches!(tree[id], Expr::Place)
        {
            // An error is about the whole of `value.name`, which is the current place.
            let value = self.before_cast(id);
            return self.cast_any(value, cast, self.program.checked.ty(id));
        }
        if let Expr::Name(sym) = tree[id]
            && self.was_tested(id)
        {
            let value = self.read(typhon_syntax::Name { sym, at: tree.span(id).lo });
            self.not_none(value, failure, text);
            let value = self.as_known(id, value);
            return self.plain(id, value);
        }
        let Expr::Attribute { object, name } = tree[id] else {
            let value = self.value(id);
            if !self.program.checked.presumed.contains(&id) {
                return value;
            }
            self.not_none(value, failure, text);
            return self.fit(value, self.program.ty(id));
        };
        let value = self.at(tree.span(id), |b| b.attribute(object, name));
        if self.was_tested(id) {
            self.not_none(value, failure, text);
        }
        let value = self.as_known(id, value);
        self.plain(id, value)
    }

    /// Whether other functions can set a variable to `None`.
    pub fn is_shared(&self, name: Sym) -> bool {
        self.outer(name).is_some_and(|ty| matches!(ty, Ty::Maybe(_)))
    }

    /// The type of a variable that other functions can set.
    pub fn outer(&self, name: Sym) -> Option<Ty> {
        let checked = self.program.checked;
        let variable = match self.locals.resolve(&checked.scope, name) {
            Use::Global(number) => &checked.module[number as usize],
            Use::Local(number) => &self.own_variables()[number as usize],
            _ => return None,
        };
        variable.ty.filter(|_| variable.outer)
    }

    /// Whether an attribute could be `None`, and only a test says that it isn't. The same
    /// goes for a variable that other functions can set.
    pub fn was_tested(&self, id: ExprId) -> bool {
        let (tree, checked) = (self.program.tree, self.program.checked);
        match tree[id] {
            Expr::Name(_) if checked.presumed.contains(&id) => true,
            Expr::Name(sym) => self.is_shared(sym) && !matches!(checked.ty(id), Ty::Maybe(_) | Ty::None),
            Expr::Attribute { .. } | Expr::Item { .. } => {
                matches!(self.declared(id), Some(Ty::Maybe(_)))
                    && !matches!(self.program.own_type(id), Ty::Maybe(_) | Ty::None)
            }
            _ => false,
        }
    }

    /// What happens if such a value is `None` after all.
    pub fn none_again(&self, id: ExprId) -> Failure {
        if self.program.checked.presumed.contains(&id) { Failure::NoneFound } else { Failure::NoneAgain }
    }

    pub fn not_none(&mut self, value: Val, failure: Failure, text: &str) {
        let holds = self.is_none(value, false);
        let text = (!text.is_empty()).then(|| self.text(text.to_string()));
        self.emit(Op::Check(holds, failure, text), Type::Nothing);
    }

    /// Whether a value is `None`, or whether it isn't.
    pub fn is_none(&mut self, value: Val, is: bool) -> Val {
        if let ty @ Type::Value(_) = self.f.ty(value) {
            if self.choices(ty).is_some() {
                let (found, none) = (self.field(value, 0), self.int(0));
                return self.compare_ints(if is { Order::Eq } else { Order::Ne }, found, none);
            }
            if self.is_maybe(ty).is_none() {
                return self.constant(Constant::Bool(!is));
            }
            let is_there = self.field(value, 0);
            if let Op::Bool(is_there) = self.f.op(is_there) {
                return self.constant(Constant::Bool(is_there != is));
            }
            return if is { self.emit(Op::Unary(Unary::Not, is_there), Type::Bool) } else { is_there };
        }
        if let Type::Int | Type::Float | Type::Bool = self.f.ty(value) {
            return self.constant(Constant::Bool(!is));
        }
        if self.f.op(value) == Op::Null {
            return self.constant(Constant::Bool(is));
        }
        let null = self.emit(Op::Null, self.f.ty(value));
        self.emit(Op::Compare(if is { Order::Eq } else { Order::Ne }, value, null), Type::Bool)
    }

    /// Whether a type has room for `None`.
    pub fn can_be_none(&self, ty: Type) -> bool {
        ty.is_ref() || self.is_maybe(ty).is_some() || self.choices(ty).is_some()
    }

    /// For a type that can be `None` without being an object: what it is otherwise.
    pub fn is_maybe(&self, ty: Type) -> Option<Type> {
        let Type::Value(shape) = ty else { return None };
        if let Layout::Maybe(ty) = self.program.layouts()[shape.0 as usize] { Some(ty) } else { None }
    }

    pub fn holds_objects(&self, ty: Type) -> bool {
        shapes::holds_objects(self.program.layouts(), ty)
    }

    /// The types of what is in a tuple.
    pub fn tuple_parts(&self, ty: Type) -> Option<&'b [Type]> {
        let (Type::Value(shape) | Type::Ref(shape)) = ty else { return None };
        let program: &'b crate::Program = self.program;
        if let Some(Layout::Tuple(parts)) = program.layouts().get(shape.0 as usize) { Some(parts) } else { None }
    }

    /// How many parts say which of two values comes first, for a tuple or a data class.
    pub fn ordered_parts(&self, ty: Type) -> Option<usize> {
        let (Type::Value(shape) | Type::Ref(shape)) = ty else { return None };
        match self.program.layouts().get(shape.0 as usize)? {
            Layout::Tuple(parts) => Some(parts.len()),
            Layout::Class { shown, .. } => Some(*shown as usize),
            _ => None,
        }
    }

    /// Whether the parts of such a value say which of two comes first.
    pub fn is_ordered(&self, ty: Type) -> bool {
        let (Type::Value(shape) | Type::Ref(shape)) = ty else { return false };
        let is_list = matches!(self.program.layouts().get(shape.0 as usize), Some(Layout::List(_) | Layout::Row(_)));
        is_list || self.ordered_parts(ty).is_some()
    }

    /// Whether only a routine can compare two values, because they have objects inside, or
    /// something with a method for that.
    fn needs_routine(&self, ty: Type) -> bool {
        match ty {
            Type::Ref(_) => true,
            Type::Value(shape) => {
                if self.choices(ty).is_some() {
                    return true;
                }
                let has_method =
                    |hooked: &crate::Hooked| hooked.hook == Hook::Equal && hooked.shapes.contains(&shape.0);
                let fields = self.program.layouts()[shape.0 as usize].fields();
                self.program.hooks.iter().any(has_method) || fields.into_iter().any(|ty| self.needs_routine(ty))
            }
            _ => false,
        }
    }

    /// `(a, b, c)`, or anything else whose parts are all there at once.
    pub fn tuple(&mut self, ty: Type, parts: &[Val]) -> Val {
        let Type::Ref(shape) = ty else {
            let Type::Value(shape) = ty else { unreachable!("this is the type of a tuple") };
            return self.group(shape, parts);
        };
        let object = self.new_object(shape, Type::Ref(shape));
        for (index, &part) in parts.iter().enumerate() {
            self.set_part(object, shape, index as u32, part, true);
        }
        object
    }

    /// Puts parts together, which can have several parts themselves.
    pub fn group(&mut self, shape: Shape, parts: &[Val]) -> Val {
        let types = self.program.layouts()[shape.0 as usize].fields();
        let parts: Vec<Val> = parts.iter().zip(types).map(|(&part, ty)| self.fit(part, ty)).collect();
        let parts = self.list(&parts);
        self.emit(Op::Group(parts), Type::Value(shape))
    }

    /// The part of a value with this number.
    pub fn field(&mut self, value: Val, index: u32) -> Val {
        if let Op::Group(parts) = self.f.op(value) {
            return self.f.list(parts)[index as usize];
        }
        if self.program.forms.is_nothing(self.f.ty(value), index) {
            return self.nothing();
        }
        let shape = match self.f.ty(value) {
            Type::Value(shape) => shape,
            // Only a tuple with many parts is an object.
            Type::Ref(shape) => return self.get_part(value, shape, index),
            _ => unreachable!("nothing else has parts"),
        };
        let layouts = self.program.layouts();
        let types = layouts[shape.0 as usize].fields();
        let first = types[..index as usize].iter().map(|&ty| layout::width(layouts, ty)).sum();
        self.emit(Op::Field(value, first), types[index as usize])
    }

    /// What is in a place that nobody reads, and `None` where there can be one.
    pub fn zero(&mut self, ty: Type) -> Val {
        match ty {
            Type::Float => self.constant(Constant::Float(0.0)),
            Type::Bool => self.constant(Constant::Bool(false)),
            Type::Ref(_) => self.emit(Op::Null, ty),
            Type::Value(shape) => {
                let types = self.program.layouts()[shape.0 as usize].fields();
                let parts: Vec<Val> = types.into_iter().map(|ty| self.zero(ty)).collect();
                self.group(shape, &parts)
            }
            _ => self.int(0),
        }
    }

    /// The same value in the form that a place with this type wants. Where the type can be
    /// `None` and the value isn't, or the other way round, something else belongs there.
    pub fn fit(&mut self, value: Val, wanted: Type) -> Val {
        let have = self.f.ty(value);
        if have == wanted {
            return value;
        }
        // What is always `None` looks like a text, also where no text can be.
        let takes_text = match self.choices(wanted) {
            Some(types) => self.choice_for(Type::Text, types).is_some(),
            None => wanted.is_ref(),
        };
        if self.f.op(value) == Op::Null || have == Type::Text && !takes_text {
            return self.zero(wanted);
        }
        if let Some(value) = self.fit_union(value, wanted) {
            return value;
        }
        match (self.is_maybe(have), self.is_maybe(wanted), wanted) {
            (from, Some(inner), Type::Value(shape)) => {
                let (is_there, value) = match from {
                    Some(_) => (self.field(value, 0), self.field(value, 1)),
                    None => (self.constant(Constant::Bool(true)), value),
                };
                let value = self.fit(value, inner);
                return self.group(shape, &[is_there, value]);
            }
            (Some(inner), ..) if self.is_row(wanted) => {
                let is_there = self.field(value, 0);
                let sure = |b: &mut Self| {
                    let value = b.field(value, 1);
                    debug_assert_eq!(b.f.ty(value), inner);
                    b.fit(value, wanted)
                };
                return self.either(is_there, sure, |b| b.zero(wanted));
            }
            // The checker knows that it isn't `None`.
            (Some(_), ..) => {
                let value = self.field(value, 1);
                return self.fit(value, wanted);
            }
            // The functions of the library take any number for a float.
            (.., Type::Float) if matches!(have, Type::Int | Type::Bool) => return self.float(value),
            (.., Type::Int) if have == Type::Bool => return self.widen(value),
            _ => {}
        }
        if let Some(value) = self.as_function(value, wanted) {
            return value;
        }
        let (from, to) = (self.tuple_parts(have), self.tuple_parts(wanted));
        let is_row = self.is_row(wanted);
        if !is_row && (from.is_none() || to.is_none()) || from.is_none() && !self.is_row(have) {
            // The types of objects only differ in code that never runs.
            let is_other = have.is_ref() && wanted.is_ref() && !wanted.takes(have) && !self.f.is_mixed(wanted);
            return if is_other { self.emit(Op::Unary(Unary::Known, value), wanted) } else { value };
        }
        // A tuple of the same length, with parts that can be `None` where they couldn't before,
        // or one of any length.
        let convert = |b: &mut Self| {
            b.converting.push((have, wanted));
            let new = match (from, to) {
                (None, _) => b.other_row(value, wanted),
                (_, None) => b.as_row(value, wanted).expect("it is a tuple"),
                (Some(from), Some(to)) => {
                    let parts: Vec<Val> = (0..from.len() as u32).map(|index| b.field(value, index)).collect();
                    debug_assert_eq!(from.len(), to.len());
                    b.tuple(wanted, &parts)
                }
            };
            b.converting.pop();
            new
        };
        if !have.is_ref() {
            return convert(self);
        }
        let is_there = self.is_none(value, false);
        let (there, nothing) = (self.new_block(), self.new_block());
        self.end(End::Branch(is_there, self.target(there), self.target(nothing)));
        self.start(there);
        let new = convert(self);
        let new = (self.block, new);
        self.start(nothing);
        let zero = self.zero(wanted);
        self.meet_with_value(&[new, (nothing, zero)])
    }

    /// Whether these are tuples of any length.
    pub fn is_row(&self, ty: Type) -> bool {
        matches!(ty, Type::Ref(shape) if matches!(self.program.layouts().get(shape.0 as usize), Some(Layout::Row(_))))
    }

    /// A tuple whose length the types know, where one of any length is expected.
    pub fn as_row(&mut self, value: Val, wanted: Type) -> Option<Val> {
        let count = self.tuple_parts(self.f.ty(value))?.len();
        if !self.is_row(wanted) {
            return None;
        }
        let parts: Vec<Val> = (0..count as u32).map(|index| self.field(value, index)).collect();
        Some(self.list_of(wanted, &parts))
    }

    /// Whether a tuple whose length the types know is equal to one of any length that has items of
    /// another type.
    pub fn equal_to_row(&mut self, tuple: Val, row: Val) -> Option<Val> {
        let parts = self.tuple_parts(self.f.ty(tuple))?;
        if !self.is_row(self.f.ty(row)) {
            return None;
        }
        // If the other one can have these items, too, they are compared as one of that type. Items
        // that can be such tuples themselves would never come to an end here.
        let item = self.item_type(row);
        let can_have = |&part: &Type| part == item || self.choices(item).is_some_and(|all| all.contains(&part));
        let is_like_it = parts.iter().all(can_have);
        if is_like_it && !self.f.ty(tuple).is_ref() {
            return None;
        }
        let count = parts.len() as u32;
        Some(self.equal_besides_none(tuple, row, |b, tuple, row| {
            if is_like_it {
                let tuple = b.as_row(tuple, b.f.ty(row)).expect("it is a tuple");
                return b.compare(CompareOp::Eq, tuple, row);
            }
            let (length, wanted) = (b.part(Part::Length, row), b.int(count.into()));
            let same = b.compare_ints(Order::Eq, length, wanted);
            b.either(same, |b| b.equal_from(tuple, row, 0..count), |b| b.constant(Constant::Bool(false)))
        }))
    }

    fn equal_from(&mut self, tuple: Val, row: Val, mut places: std::ops::Range<u32>) -> Val {
        let Some(place) = places.next() else { return self.constant(Constant::Bool(true)) };
        let index = self.int(place.into());
        let (part, item) = (self.field(tuple, place), self.item(row, index));
        let equal = self.is_same_item(part, item);
        match places.is_empty() {
            true => equal,
            false => self.either(equal, |b| b.equal_from(tuple, row, places), |b| b.constant(Constant::Bool(false))),
        }
    }

    /// The value of an expression in the form that the checker has found out about by now.
    pub fn as_known(&mut self, id: ExprId, value: Val) -> Val {
        let now = self.program.own_type(id);
        if let Some(declared) = self.declared(id) {
            self.still_has(value, declared, now);
        }
        if now == Ty::None { value } else { self.fit(value, self.program.ty(id)) }
    }

    /// An item, which a test may have said more about than the type of all items.
    pub fn as_tested(&mut self, id: ExprId, value: Val) -> Val {
        let value = match self.declared(id) {
            Some(declared) => self.fit(value, self.program.machine(Some(declared))),
            None => value,
        };
        if self.was_tested(id) {
            self.not_none(value, Failure::NoneAgain, "");
        }
        self.as_known(id, value)
    }

    /// The same value as an object, for a routine that wants to look at it.
    pub fn boxed(&mut self, value: Val) -> Val {
        let Type::Value(shape) = self.f.ty(value) else { return value };
        let object = self.new_object(shape, Type::Ref(shape));
        self.emit(Op::Set(object, FIELDS, value), Type::Nothing);
        object
    }

    pub fn new_object(&mut self, shape: Shape, ty: Type) -> Val {
        let number = self.int(shape.0.into());
        let args = self.list(&[number]);
        self.emit(Op::Runtime(Routine::New, args), ty)
    }

    /// Whether two values are equal. There is one `None` for all types, so two of them always are.
    /// `there` compares the values without the possibility of `None`.
    pub fn equal_besides_none(&mut self, a: Val, b: Val, there: impl FnOnce(&mut Self, Val, Val) -> Val) -> Val {
        if ![a, b].iter().any(|&v| self.asks_about_none(v)) {
            return self.same_besides_none(a, b, there);
        }
        let tests = [a, b].map(|v| self.is_none(v, false));
        let inside = |build: &mut Self| build.without_none(a, b, there);
        let first = |build: &mut Self| build.either(tests[1], inside, |build| build.equal_to_none(a));
        self.either(tests[0], first, |build| build.equal_to_none(b))
    }

    /// The same where no `__eq__` is asked, because it is about the same object or there is none.
    pub fn same_besides_none(&mut self, a: Val, b: Val, there: impl FnOnce(&mut Self, Val, Val) -> Val) -> Val {
        let tests = [a, b].map(|v| self.is_none(v, false));
        let inside = |build: &mut Self| build.without_none(a, b, there);
        for (test, other, value) in [(tests[0], tests[1], b), (tests[1], tests[0], a)] {
            match self.f.op(test) {
                Op::Bool(true) => return self.either(other, inside, |build| build.constant(Constant::Bool(false))),
                Op::Bool(false) => return self.is_none(value, true),
                _ => {}
            }
        }
        let both = self.both(tests[0], tests[1]);
        let any = self.any(tests[0], tests[1]);
        self.either(both, inside, |build| build.not(any))
    }

    /// Whether a value is equal to `None`. Only an `__eq__` of the program can say that of something else.
    pub fn equal_to_none(&mut self, value: Val) -> Val {
        if !self.asks_about_none(value) {
            return self.is_none(value, true);
        }
        let yes = |build: &mut Self| build.constant(Constant::Bool(true));
        if let Some(types) = self.choices(self.f.ty(value)) {
            let places: Vec<usize> = (0..types.len()).filter(|&at| self.program.can_say_none(types[at])).collect();
            let found = self.tag(value);
            return self.holds_in((value, found), &places, Type::Text, Constant::Bool(false), &mut |build, part| {
                let Some(part) = part else { return yes(build) };
                build.equal_to_none(part)
            });
        }
        let is_none = self.is_none(value, true);
        self.either(is_none, yes, |build| {
            let none = build.nothing();
            if build.program.answers_whether_equal(build.f.ty(value)) {
                return build.ask_whether_equal(value, none, true);
            }
            build.without_none(value, none, |build, object, none| build.equal_to_object(object, none))
        })
    }

    /// Whether an `__eq__` of the program can be asked whether a value is equal to `None`.
    fn asks_about_none(&self, value: Val) -> bool {
        let ty = self.f.ty(value);
        let sure = self.is_maybe(ty).unwrap_or(ty);
        let types = self.choices(sure).unwrap_or(std::slice::from_ref(&sure));
        types.iter().any(|&ty| self.program.can_say_none(ty))
    }

    /// Compares two values that are known to be there, in the types for that.
    fn without_none(&mut self, a: Val, b: Val, there: impl FnOnce(&mut Self, Val, Val) -> Val) -> Val {
        let [a, b] = [a, b].map(|v| self.is_maybe(self.f.ty(v)).map_or(v, |sure| self.fit(v, sure)));
        there(self, a, b)
    }

    /// Whether two values are equal, of which at least one has several parts.
    pub fn equal_values(&mut self, left: Val, right: Val, is: bool) -> Val {
        for (value, other) in [(left, right), (right, left)] {
            if self.f.op(value) == Op::Null {
                let equal = self.equal_to_none(other);
                return if is { equal } else { self.not(equal) };
            }
        }
        if [left, right].iter().any(|&v| self.needs_routine(self.f.ty(v))) {
            let equal = self.equal_in_steps(left, right);
            return if is { equal } else { self.not(equal) };
        }
        let Match { equal, unclear } = self.matches(left, right, false);
        if let Some(unclear) = unclear {
            let clear = self.not(unclear);
            self.check(clear, Failure::NanInList);
        }
        if is { equal } else { self.not(equal) }
    }

    /// The same for values with objects inside. Those are only looked at if the rest is equal.
    fn equal_in_steps(&mut self, a: Val, b: Val) -> Val {
        let types = [a, b].map(|v| self.f.ty(v));
        let no = |b: &mut Self| b.constant(Constant::Bool(false));
        if types.iter().any(|&ty| self.is_maybe(ty).is_some()) {
            return self.equal_besides_none(a, b, |build, a, b| build.compare(CompareOp::Eq, a, b));
        }
        let is_plain = |ty| matches!(ty, Type::Value(_)) && !self.program.can_ask_itself(Hook::Equal, ty);
        let (true, Type::Value(shape)) = (types.into_iter().all(is_plain), types[0]) else {
            let (a, b) = (self.boxed(a), self.boxed(b));
            return self.equal(a, b, true);
        };
        let Some(count) = self.same_count(shape, types[1]) else { return self.add(Op::Bool(false), Type::Bool) };
        let parts: Vec<(Val, Val)> = (0..count).map(|index| (self.field(a, index), self.field(b, index))).collect();
        // An `__eq__` can notice that it isn't asked because of a later part, or is in spite of an
        // earlier one.
        if types.iter().any(|&ty| self.program.can_notice_asking(ty)) {
            return self.equal_in_turn(&parts, None);
        }
        let (objects, others): (Vec<_>, Vec<_>) = parts.into_iter().partition(|&(a, b)| self.is_object_pair(a, b));
        let others = others.into_iter().map(|(a, b)| self.matches(a, b, true)).collect();
        let Match { equal, unclear } = self.all_match(others);
        let could_be = unclear.map_or(equal, |unclear| self.any(equal, unclear));
        self.either(could_be, |b| b.equal_in_turn(&objects, unclear), no)
    }

    fn is_object_pair(&self, a: Val, b: Val) -> bool {
        self.needs_routine(self.f.ty(a)) && !self.is_union(a) && !self.is_union(b)
    }

    /// Whether pairs of values are equal, one after the other.
    fn equal_in_turn(&mut self, pairs: &[(Val, Val)], unclear: Option<Val>) -> Val {
        let Some((&(a, b), rest)) = pairs.split_first() else {
            if let Some(unclear) = unclear {
                let clear = self.not(unclear);
                self.check(clear, Failure::NanInList);
            }
            return self.constant(Constant::Bool(true));
        };
        let part = match self.is_object_pair(a, b) {
            true => Match { equal: self.compare(CompareOp::Eq, a, b), unclear: None },
            false => self.matches(a, b, true),
        };
        if rest.is_empty() && unclear.is_none() && part.unclear.is_none() {
            return part.equal;
        }
        let could_be = part.unclear.map_or(part.equal, |here| self.any(part.equal, here));
        let unclear = part.unclear.map_or(unclear, |here| Some(unclear.map_or(here, |other| self.any(other, here))));
        self.either(could_be, |b| b.equal_in_turn(rest, unclear), |b| b.constant(Constant::Bool(false)))
    }

    /// Whether something in a list or the like is this value.
    pub fn is_same_item(&mut self, a: Val, b: Val) -> Val {
        if self.is_object_pair(a, b) {
            return self.compare(CompareOp::Eq, a, b);
        }
        let Match { equal, unclear } = self.matches(a, b, true);
        if let Some(unclear) = unclear {
            let clear = self.not(unclear);
            self.check(clear, Failure::NanInList);
        }
        equal
    }

    /// Compares two values part by part. `inside` says whether they are parts themselves.
    pub fn matches(&mut self, a: Val, b: Val, inside: bool) -> Match {
        let types = (self.f.ty(a), self.f.ty(b));
        if [a, b].iter().any(|&v| self.f.op(v) == Op::Null) || !self.can_match(types.0, types.1) {
            let equal = self.equal_besides_none(a, b, |build, _, _| build.constant(Constant::Bool(false)));
            return Match { equal, unclear: None };
        }
        if self.is_union(a) || self.is_union(b) {
            let equal = self.equal_unions(CompareOp::Eq, a, b, inside);
            let floats = if inside { (self.float_in(a), self.float_in(b)) } else { (None, None) };
            let unclear = floats.0.zip(floats.1).map(|(a, b)| self.are_nan(a, b));
            return Match { equal, unclear };
        }
        let maybes = (self.is_maybe(types.0), self.is_maybe(types.1));
        if maybes == (None, None) && self.has_stand_in(a, b) {
            return Match { equal: self.equal_with_stand_in(a, b), unclear: None };
        }
        match (types, maybes) {
            (_, (Some(x), Some(y))) => {
                // Both are there and equal, or none of them is there.
                let there = (self.field(a, 0), self.field(b, 0));
                let (x, y) = (self.fit(a, x), self.fit(b, y));
                let both = self.both(there.0, there.1);
                let parts = self.matches(x, y, inside);
                let equal = self.both(both, parts.equal);
                let any = self.any(there.0, there.1);
                let none = self.not(any);
                let equal = self.any(none, equal);
                Match { equal, unclear: parts.unclear.map(|unclear| self.both(both, unclear)) }
            }
            (_, (Some(_), None)) => self.matches(b, a, inside),
            (_, (None, Some(y))) => {
                if types.0.is_ref() || self.program.has_own_equals(y) {
                    let equal = self.equal_besides_none(a, b, |build, a, b| build.compare(CompareOp::Eq, a, b));
                    return Match { equal, unclear: None };
                }
                let (there, value) = (self.field(b, 0), self.fit(b, y));
                let parts = self.matches(a, value, inside);
                let unclear = parts.unclear.map(|unclear| self.both(there, unclear));
                Match { equal: self.both(there, parts.equal), unclear }
            }
            ((Type::Value(shape), Type::Value(_)), _) => {
                let Some(count) = self.same_count(shape, types.1) else {
                    return Match { equal: self.add(Op::Bool(false), Type::Bool), unclear: None };
                };
                let program = self.program;
                let class = program.class_with(shape).filter(|_| types.0 == types.1);
                let places = match class.map(|class| &program.forms.compared[class as usize]) {
                    Some(Compared::Fields(places)) => places.clone(),
                    _ => (0..count).collect(),
                };
                let parts: Vec<Match> = places
                    .into_iter()
                    .map(|index| {
                        let (a, b) = (self.field(a, index), self.field(b, index));
                        self.matches(a, b, true)
                    })
                    .collect();
                self.all_match(parts)
            }
            _ => {
                let equal = self.compare(CompareOp::Eq, a, b);
                let unclear = (inside && types == (Type::Float, Type::Float)).then(|| self.are_nan(a, b));
                Match { equal, unclear }
            }
        }
    }

    /// Whether one of two values is a number or a tuple, and the other one can never be equal to that.
    /// The checker only looks at the types of whole values, so the parts of two tuples can be like
    /// this. Neither a number nor a tuple is ever `None`, which is equal to itself in every type.
    pub fn are_unlike(&self, a: Val, b: Val) -> bool {
        let types = [a, b].map(|v| self.f.ty(v));
        let is_there = |&ty: &Type| match ty {
            Type::Int | Type::Float | Type::Bool => true,
            Type::Value(_) => self.tuple_parts(ty).is_some(),
            _ => false,
        };
        types.iter().any(is_there) && !self.can_match(types[0], types[1])
    }

    /// How many parts both values have. Tuples of different lengths are never equal.
    fn same_count(&self, shape: Shape, other: Type) -> Option<u32> {
        let count = |shape: Shape| self.program.layouts()[shape.0 as usize].fields().len();
        let Type::Value(other) = other else { return None };
        (count(shape) == count(other)).then_some(count(shape) as u32)
    }

    /// Python takes an object as equal to itself, and for NaN that can't be known here.
    fn are_nan(&mut self, a: Val, b: Val) -> Val {
        let [x, y] = [a, b].map(|v| self.emit(Op::Compare(Order::Ne, v, v), Type::Bool));
        self.both(x, y)
    }

    /// Whether all parts match.
    fn all_match(&mut self, parts: Vec<Match>) -> Match {
        let mut all = None;
        for part in &parts {
            all = Some(all.map_or(part.equal, |all| self.both(all, part.equal)));
        }
        let equal = all.unwrap_or_else(|| self.constant(Constant::Bool(true)));
        // It is unclear if the only difference is NaN against NaN.
        let (mut same, mut any) = (None, None);
        for part in parts {
            let could_be = part.unclear.map_or(part.equal, |unclear| {
                any = Some(any.map_or(unclear, |any| self.any(any, unclear)));
                self.any(part.equal, unclear)
            });
            same = Some(same.map_or(could_be, |same| self.both(same, could_be)));
        }
        Match { equal, unclear: any.zip(same).map(|(any, same)| self.both(any, same)) }
    }

    /// Whether a tuple comes before another one. The first part that isn't equal decides.
    pub fn order_tuples(&mut self, order: Order, left: Val, right: Val) -> Val {
        let types = [left, right].map(|v| self.f.ty(v));
        if let [Some(few), Some(many)] = types.map(|ty| self.tuple_parts(ty).map(<[Type]>::len))
            && few != many
        {
            return self.order_uneven(order, (left, few), (right, many));
        }
        if types.iter().any(|&ty| self.needs_routine(ty)) {
            let (left, right) = (self.boxed(left), self.boxed(right));
            let order = self.int(order as i64);
            let args = self.list(&[left, right, order]);
            let found = self.emit(Op::Runtime(Routine::InOrder, args), Type::Int);
            return self.answer(found, true);
        }
        let count = self.ordered_parts(types[0]).expect("the checker only allows those here") as u32;
        let parts: Vec<(Val, Val)> = (0..count).map(|i| (self.field(left, i), self.field(right, i))).collect();
        let equal = self.equal_parts(&parts);
        let strict = match order {
            Order::Le => Order::Lt,
            Order::Ge => Order::Gt,
            order => order,
        };
        let one = |b: &mut Self, order: Order, (x, y): (Val, Val)| match b.ordered_parts(b.f.ty(x)) {
            Some(_) => b.order_tuples(order, x, y),
            None => b.order_numbers(order, x, y),
        };
        let mut parts = parts.into_iter().zip(equal).rev();
        let (last, _) = parts.next().expect("no tuple is empty");
        let mut answer = one(self, order, last);
        for (part, equal) in parts {
            let here = one(self, strict, part);
            answer = self.emit(Op::Select(equal, answer, here), Type::Bool);
        }
        answer
    }

    /// Which parts of two tuples are equal, for those that come after equal ones only.
    fn equal_parts(&mut self, parts: &[(Val, Val)]) -> Vec<Val> {
        // Up to a part, everything is equal, or it could be.
        let (mut reached, mut unclear) = (self.constant(Constant::Bool(true)), None);
        let mut equal = vec![];
        for &(a, b) in parts {
            let part = self.matches(a, b, true);
            if let Some(here) = part.unclear {
                let here = self.both(reached, here);
                unclear = Some(unclear.map_or(here, |any| self.any(any, here)));
            }
            reached = self.both(reached, part.equal);
            equal.push(part.equal);
        }
        if let Some(unclear) = unclear {
            let clear = self.not(unclear);
            self.check(clear, Failure::NanInList);
        }
        equal
    }

    /// The same for tuples of which one has more parts, and comes after the other one if there is
    /// no other difference: `sys.version_info >= (3, 10)`.
    fn order_uneven(&mut self, order: Order, (left, few): (Val, usize), (right, many): (Val, usize)) -> Val {
        let op = match order {
            Order::Lt | Order::Le => CompareOp::Lt,
            _ => CompareOp::Gt,
        };
        let mut answer = self.constant(Constant::Bool((few < many) == (op == CompareOp::Lt)));
        let both = 0..few.min(many) as u32;
        let parts: Vec<(Val, Val)> = both.map(|i| (self.field(left, i), self.field(right, i))).collect();
        let equal = self.equal_parts(&parts);
        for ((a, b), equal) in parts.into_iter().zip(equal).rev() {
            let here = self.compare(op, a, b);
            answer = self.emit(Op::Select(equal, answer, here), Type::Bool);
        }
        answer
    }

    fn any(&mut self, a: Val, b: Val) -> Val {
        self.emit(Op::Binary(Binary::Or, a, b), Type::Bool)
    }

    fn both(&mut self, a: Val, b: Val) -> Val {
        self.emit(Op::Binary(Binary::And, a, b), Type::Bool)
    }

    /// Takes over an object from the place where it was. Nobody uses it, so it goes away
    /// if it has no other owner.
    pub fn release(&mut self, old: Val) -> Val {
        self.emit(Op::Unary(Unary::Moved, old), self.f.ty(old))
    }

    /// Sets an attribute or an item to a value that was computed before.
    pub fn put(&mut self, place: ExprId, value: Val) {
        let tree = self.program.tree;
        self.at(tree.span(place), |b| match tree[place] {
            Expr::Attribute { .. } => b.put_attribute(place, value),
            Expr::Item { object, index } if let Some(&function) = b.program.checked.sets.get(&place) => {
                b.put_in_dictionary(function, (object, index), value);
            }
            Expr::Item { object, index } => {
                if b.program.checked.helpers.contains_key(&Place::Stored(place)) {
                    let values = [b.side(object), b.side(index), value];
                    b.helped(Place::Stored(place), &values);
                    return;
                }
                let text = "'NoneType' object does not support item assignment";
                let list = b.sure(object, Failure::NoneItems, text);
                let checked = b.program.checked;
                if matches!(checked.ty(object), Ty::List(_)) && checked.is_slice(tree, index) {
                    let bounds = b.bounds(index);
                    return b.replace(list, Some(value), bounds);
                }
                let (at, index) = (index, b.side(index));
                if b.is_union(list) {
                    return b.put_in_each(list, b.program.checked.ty(object), (at, index), value);
                }
                if let Ty::Class(class) = b.program.checked.ty(object) {
                    let method = b.program.checked.item_method(at, Sym::SET_ITEM);
                    b.dispatch(class, method, list, &[Some(index), Some(value)]);
                    return;
                }
                if b.is_map(list) {
                    b.stays_whole(b.program.checked.ty(object), at);
                    return b.set_key(list, index, value);
                }
                let index = b.index(list, index, Failure::AssignOutOfRange);
                b.set_item(list, index, value);
            }
            _ => unreachable!("the parser only allows attributes and items"),
        });
    }

    /// What goes into a list or a dictionary that can be of several types. An `Any` has to be what
    /// this one takes, and the checker made sure of all others.
    fn as_inside(&mut self, value: Val, wanted: Ty) -> Val {
        if !self.is_for_any() {
            return self.fit(value, self.program.machine(Some(wanted)));
        }
        let any = self.program.checked.known.any().expect("there is an `Any`");
        let value = self.fit(value, self.program.machine(Some(any)));
        self.cast_value(value, any, wanted, Failure::OtherAny)
    }
    /// Whether this is code of the library that does something with an `Any`.
    pub fn is_for_any(&self) -> bool {
        let code = self.program.tree.functions.get(self.scope.function as usize);
        code.is_some_and(|code| code.file as usize == typhon_base::Source::ANY)
    }

    /// `list[index] = value` for such a list or dictionary.
    fn put_in_each(&mut self, whole: Val, ty: Ty, (at, index): (ExprId, Val), value: Val) {
        let known = &self.program.checked.known;
        self.by_type(whole, ty, &mut |b, found| {
            let (list, ty) = found.expect("the checker made sure of it");
            if let Some((key, item)) = known.entry(ty) {
                b.stays_whole(ty, at);
                let (key, item) = (b.as_inside(index, key), b.as_inside(value, item));
                b.set_key(list, key, item);
            } else {
                let item = b.as_inside(value, known.item(ty).expect("it is a list"));
                let index = b.index(list, index, Failure::AssignOutOfRange);
                b.set_item(list, index, item);
            }
            None
        });
    }

    /// `list.append(value)` for a list that comes from an `Any`.
    pub fn append_to_each(&mut self, whole: Val, ty: Ty, value: Val) {
        let known = &self.program.checked.known;
        self.by_type(whole, ty, &mut |b, found| {
            let (list, ty) = found.expect("the checker made sure of it");
            let item = b.as_inside(value, known.item(ty).expect("it is a list"));
            b.append(list, item);
            None
        });
    }

    /// Makes sure that nobody changes a `TypedDict` without knowing its keys. The program can't,
    /// and the library can, once it has one as an `Any`.
    pub fn stays_whole(&mut self, ty: Ty, key: ExprId) {
        let checked = self.program.checked;
        if checked.known.is_record(checked.known.sure(ty)) && !matches!(self.program.tree[key], Expr::Str(_)) {
            let never = self.constant(Constant::Bool(false));
            let text = self.text("changing a `TypedDict` that is an `Any` is not supported yet".to_string());
            self.emit(Op::Check(never, Failure::NotYet, Some(text)), Type::Nothing);
        }
    }

    /// What a method that sets something gets after `op= value`.
    pub fn changed_value(&mut self, old: Val, place: ExprId, op: typhon_syntax::BinaryOp, right: ExprId) -> Val {
        match self.change_specially(old, place, right) {
            Some(new) => new,
            None if self.changes_itself(old) => {
                self.change_object(op, old, right);
                old
            }
            None => self.operator(op, old, right, self.f.ty(old)),
        }
    }

    /// `place op= value`
    pub fn change(&mut self, place: ExprId, op: typhon_syntax::BinaryOp, right: ExprId) {
        let tree = self.program.tree;
        let whole = self.place.span;
        // Reading and writing happens at the place, and the rest in the whole statement.
        self.at(tree.span(place), |b| b.change_at(place, op, right, whole));
    }

    fn change_at(&mut self, place: ExprId, op: typhon_syntax::BinaryOp, right: ExprId, whole: Span) {
        let tree = self.program.tree;
        match tree[place] {
            Expr::Attribute { .. } => self.at(whole, |b| b.change_attribute(place, op, right)),
            Expr::Item { object, index } => {
                if self.program.checked.helpers.contains_key(&Place::Stored(place)) {
                    let (object, index) = (self.side(object), self.side(index));
                    let old = self.helped(Place::Whole(place), &[object, index]).expect("it is read first");
                    let new = self.at(whole, |b| b.changed_value(old, place, op, right));
                    self.helped(Place::Stored(place), &[object, index, new]);
                    return;
                }
                let list = self.sure(object, Failure::NoneItems, "'NoneType' object is not subscriptable");
                let checked = self.program.checked;
                let (method, set) = (checked.get_item(index), checked.item_method(index, Sym::SET_ITEM));
                let index = self.side(index);
                if let Ty::Class(class) = self.program.checked.ty(object) {
                    let old = self.ask(class, method, list, &[index]);
                    let new = self.at(whole, |b| b.changed_value(old, place, op, right));
                    self.dispatch(class, set, list, &[Some(index), Some(new)]);
                    return;
                }
                if self.is_map(list) {
                    return self.change_value(list, index, op, right, (place, whole));
                }
                let id = place;
                let mut place = self.index(list, index, Failure::IndexOutOfRange);
                let old = self.item(list, place);
                let old = self.as_tested(id, old);
                if let Some(new) = self.at(whole, |b| b.change_specially(old, id, right)) {
                    let place = self.index(list, index, Failure::AssignOutOfRange);
                    return self.set_item(list, place, new);
                }
                let length = self.recall(list, What::Part(Part::Length));
                // Whether the list still has all of its items, as far as anybody knows.
                let is_whole = |b: &mut Self| length.is_some() && b.recall(list, What::Part(Part::Length)) == length;
                if self.changes_itself(old) {
                    self.at(whole, |b| b.change_object(op, old, right));
                    if self.runs_code(right) || !is_whole(self) {
                        let place = self.index(list, index, Failure::AssignOutOfRange);
                        self.set_item(list, place, old);
                    }
                    return;
                }
                let (new, is_empty) = match self.is_text(old) {
                    true => self.at(whole, |b| b.grow(old, right, op)),
                    false => (self.at(whole, |b| b.operator(op, old, right, b.f.ty(old))), false),
                };
                if !is_whole(self) {
                    place = self.index(list, index, Failure::AssignOutOfRange);
                }
                if is_empty { self.fill(list, place, new) } else { self.set_item(list, place, new) }
            }
            _ => unreachable!("the parser only allows attributes and items"),
        }
    }

    /// `map[key] op= value`
    fn change_value(
        &mut self,
        map: Val,
        key: Val,
        op: typhon_syntax::BinaryOp,
        right: ExprId,
        (id, whole): (ExprId, Span),
    ) {
        let Expr::Item { index, .. } = self.program.tree[id] else { unreachable!("it is one of a dictionary") };
        let mut place = self.place_of_item(map, key, index);
        let old = self.value_at(map, place);
        let old = self.as_tested(id, old);
        if let Some(new) = self.at(whole, |b| b.change_specially(old, id, right)) {
            return self.set_key(map, key, new);
        }
        if self.changes_itself(old) {
            self.at(whole, |b| b.change_object(op, old, right));
            if self.runs_code(right) || !self.is_known_place(map, key, place) {
                self.set_key(map, key, old);
            }
            return;
        }
        let (new, is_empty) = match self.is_text(old) {
            true => self.at(whole, |b| b.grow(old, right, op)),
            false => (self.at(whole, |b| b.operator(op, old, right, b.f.ty(old))), false),
        };
        if !self.is_known_place(map, key, place) {
            place = self.place_again(map, key);
        }
        self.set_value(map, place, new, is_empty);
    }

    /// Whether `object op= value` changes the object. Nobody can change a text or a tuple.
    pub fn changes_itself(&self, object: Val) -> bool {
        self.f.ty(object).is_ref() && !self.is_text(object) && !self.is_row(self.f.ty(object))
    }

    /// Whether computing `value` may give a variable another object. Python sets what
    /// `variable op= value` has changed afterwards, so that is the one it keeps.
    pub fn may_replace(&self, variable: Sym, value: ExprId) -> bool {
        let tree = self.program.tree;
        let checked = self.program.checked;
        let is_outer = match self.locals.resolve(&checked.scope, variable) {
            Use::Global(number) => checked.module[number as usize].outer,
            Use::Local(number) => self.own_variables()[number as usize].outer,
            _ => false,
        };
        let mut sets = tree.named_in(tree.first_of(value), value.index() + 1);
        sets.any(|set| tree.named_by(set).0.sym == variable) || is_outer && self.runs_code(value)
    }

    /// Whether computing a value runs code of the program that could change anything.
    pub fn runs_code(&self, value: ExprId) -> bool {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let is_plain = |id: ExprId| !matches!(checked.known.sure(checked.ty(id)), Ty::Class(_) | Ty::Function(_));
        (tree.first_of(value)..=value.index()).map(ExprId::new).any(|id| match tree[id] {
            Expr::SetName { .. } | Expr::Apply(_) => true,
            Expr::Call { callee, args } => {
                callee.builtin().is_none() || !tree.args[args.range()].iter().all(|arg| is_plain(arg.value))
            }
            Expr::Method { args, .. } => !is_plain(tree.args[args.start as usize].value),
            _ => [Place::Whole(id), Place::Compared(id)].into_iter().any(|place| self.is_special(place)),
        })
    }

    /// Whether a method or a function of the library does what is written here.
    pub fn is_special(&self, place: Place) -> bool {
        let checked = self.program.checked;
        checked.special(place).is_some() || checked.helpers.contains_key(&place)
    }

    /// `object op= value` for something that changes itself.
    pub fn change_object(&mut self, op: typhon_syntax::BinaryOp, object: Val, more: ExprId) {
        match op {
            _ if self.is_map(object) => self.change_map(op, object, more),
            typhon_syntax::BinaryOp::Mul => self.repeat_in_place(object, more),
            _ => self.resize(object, |b| b.extend(object, more)),
        }
    }

    /// Whether two objects are equal, or whether they aren't.
    pub fn equal(&mut self, left: Val, right: Val, is: bool) -> Val {
        let order = if is { Order::Eq } else { Order::Ne };
        let Type::Ref(shape) = self.f.ty(left) else { unreachable!("the checker compares objects with objects") };
        let is_asked =
            self.program.hooks.iter().any(|h| h.hook == Hook::Equal && self.program.shape_of_class(h.class) == shape);
        if !is_asked && (self.f.op(left) == Op::Null || self.f.op(right) == Op::Null) {
            return self.is_none(if self.f.op(left) == Op::Null { right } else { left }, is);
        }
        if self.is_text(left) && self.is_text(right) {
            return self.compare_texts(if is { CompareOp::Eq } else { CompareOp::Ne }, left, right);
        }
        // Something can be below a class without `__eq__` that has one, or that compares its parts.
        let known = &self.program.checked.known;
        let by_value = |class: u16| known.classes[class as usize].is_compared_by_value();
        let class = self.program.class_with(shape);
        if let Some(Layout::Class { equality: layout::Equality::Identity, .. }) =
            self.program.layouts().get(shape.0 as usize)
            && !class.is_some_and(|class| known.family(class).any(by_value))
        {
            // Without `__eq__`, an object is only equal to itself.
            return self.emit(Op::Compare(order, left, right), Type::Bool);
        }
        self.ask_whether_equal(left, right, is)
    }

    /// Lets the runtime compare two objects, which knows the `__eq__` of each class.
    fn ask_whether_equal(&mut self, left: Val, right: Val, is: bool) -> Val {
        let args = self.list(&[left, right]);
        let equal = self.emit(Op::Runtime(Routine::Equal, args), Type::Int);
        self.answer(equal, is)
    }

    /// Turns the 0 or 1 of a routine into a bool, or into the opposite.
    pub fn answer(&mut self, value: Val, is: bool) -> Val {
        let zero = self.int(0);
        self.compare_ints(if is { Order::Ne } else { Order::Eq }, value, zero)
    }
}

/// What comparing two values found out.
pub struct Match {
    pub equal: Val,
    /// Whether they only differ in numbers that are NaN on both sides.
    pub unclear: Option<Val>,
}

//! Values that can have one of several types, like `int | str`.
//!
//! For the machine, that is a tag and what the value is, in a place that similar types share
//! ([`Layout::Union`]). All of it is in registers, so nothing goes to the heap just because its
//! type isn't certain.
//! Whatever such a value is used for looks at the tag first, and then does what it would have
//! done for that type alone.

use crate::build::Builder;
use crate::special::Own;
use crate::text::Piece;
use crate::{Constant, Program};
use typhon_check::{About, Cast, Guard, Kind, Ty};
use typhon_ir::layout::{FIELDS, slot, tag};
use typhon_ir::*;
use typhon_syntax::{Builtin, CompareOp, Detail, ExprId, Fact};

/// What a value turned out to be: a value of a type, or `None`.
type Found = Option<(Val, Ty)>;

impl Program<'_, '_> {
    /// Whether tuples of other forms can become ones of this type when the program runs, and
    /// then, whether that has to say no to `None`. The runtime only knows families of classes.
    fn takes_tuples(&self, ty: Ty) -> Option<bool> {
        let known = &self.checked.known;
        let parts = |ty: Ty| match known.parts(ty) {
            Some(parts) => Some(parts.to_vec()),
            None => known.item(ty).map(|item| vec![item]),
        };
        let mut open = if known.is_tuple(ty) { parts(ty)? } else { return None };
        let (mut takes_none, mut is_strict) = (false, false);
        while let Some(ty) = open.pop() {
            match ty {
                _ if known.is_any(ty) => takes_none = true,
                Ty::Maybe(_) if known.sure(ty).is_number() => {}
                Ty::Maybe(_) if known.sure(ty) == Ty::Str => takes_none = true,
                Ty::Class(class) if known.root(class) == class => is_strict = true,
                Ty::Str | Ty::List(_) | Ty::Dict(_) | Ty::Set(_) | Ty::Tuple(_) => {
                    is_strict = true;
                    if known.is_tuple(ty) {
                        open.extend(parts(ty)?);
                    }
                }
                ty if ty.is_number() => {}
                _ => return None,
            }
        }
        // It either says no to all of them, or to none.
        (!takes_none || !is_strict).then_some(is_strict)
    }
}

impl<'b> Builder<'b, '_, '_> {
    /// The types that a value of a union can have.
    pub fn choices(&self, ty: Type) -> Option<&'b [Type]> {
        let (Type::Value(shape) | Type::Ref(shape)) = ty else { return None };
        let program: &'b Program = self.program;
        if let Some(Layout::Union(_, types)) = program.layouts().get(shape.0 as usize) { Some(types) } else { None }
    }

    pub fn is_union(&self, value: Val) -> bool {
        self.choices(self.f.ty(value)).is_some()
    }

    /// Says which type a value has, and 0 if it is `None`.
    pub fn tag(&mut self, value: Val) -> Val {
        if !self.f.ty(value).is_ref() {
            return self.field(value, 0);
        }
        let is_there = self.is_none(value, false);
        self.either(is_there, |b| b.field(value, 0), |b| b.int(0))
    }

    /// What a value is if it has the type with this number.
    pub fn choice(&mut self, value: Val, place: usize) -> Val {
        let (own, types) = self.union_of(self.f.ty(value));
        let part = self.field(value, slot(own, types, place) as u32);
        self.in_place(part, types[place])
    }

    /// The same value for a place that several types share, or from there.
    fn in_place(&mut self, value: Val, ty: Type) -> Val {
        match (self.f.ty(value), ty) {
            (have, _) if have == ty => value,
            (Type::Bool, Type::Int) => self.emit(Op::Unary(Unary::BoolToInt, value), ty),
            (Type::Int, Type::Bool) => {
                let zero = self.int(0);
                self.compare_ints(Order::Ne, value, zero)
            }
            _ => self.emit(Op::Unary(Unary::Known, value), ty),
        }
    }

    fn union_of(&self, ty: Type) -> (Shape, &'b [Type]) {
        let (Type::Value(own) | Type::Ref(own)) = ty else { unreachable!("the caller asked") };
        (own, self.choices(ty).expect("the caller asked"))
    }

    pub fn has_tag(&mut self, found: Val, ty: Type) -> Val {
        let wanted = self.int(tag(ty));
        self.compare_ints(Order::Eq, found, wanted)
    }

    /// Whether all values of a type can be converted to another one, part by part.
    fn can_become(&self, ty: Type, other: Type) -> bool {
        self.parts_become(ty, other, &mut self.converting.clone())
    }

    /// The tuples in an `object` can have more of them inside. Whoever comes to the same two types
    /// again on the way there would never get to the end, so that isn't a way.
    fn parts_become(&self, ty: Type, other: Type, asked: &mut Vec<(Type, Type)>) -> bool {
        if ty == other {
            return true;
        }
        if asked.contains(&(ty, other)) {
            return false;
        }
        asked.push((ty, other));
        let can = self.each_becomes(ty, other, &mut |ty, other| self.parts_become(ty, other, asked));
        asked.pop();
        can
    }

    /// Asks `becomes` for everything that a value of the first type consists of or can be.
    fn each_becomes(&self, ty: Type, other: Type, becomes: &mut dyn FnMut(Type, Type) -> bool) -> bool {
        if let Some(sure) = self.is_maybe(other) {
            return becomes(self.is_maybe(ty).unwrap_or(ty), sure);
        }
        if let Some(to) = self.choices(other) {
            let mut fits = |ty: Type| to.contains(&ty) || to.iter().any(|&other| becomes(ty, other));
            return match self.choices(ty) {
                Some(from) => from.iter().all(|&ty| fits(ty)),
                None => fits(self.is_maybe(ty).unwrap_or(ty)),
            };
        }
        let row = |ty: Type| match ty {
            Type::Ref(shape) => match self.program.layouts()[shape.0 as usize] {
                Layout::Row(item) => Some(item),
                _ => None,
            },
            _ => None,
        };
        if let Some(item) = row(other) {
            return match row(ty) {
                Some(ty) => becomes(ty, item),
                None => self.tuple_parts(ty).is_some_and(|parts| parts.iter().all(|&ty| becomes(ty, item))),
            };
        }
        match (self.tuple_parts(ty), self.tuple_parts(other)) {
            (Some(from), Some(to)) if from.len() == to.len() => {
                from.iter().zip(to).all(|(&ty, &other)| becomes(ty, other))
            }
            _ => false,
        }
    }

    /// Whether a value could be one of another type because the checker knows more about it than its
    /// own type says, such as that it isn't `None`.
    fn could_be(&self, ty: Type, other: Type) -> bool {
        let is_row = self.is_row(other) && self.tuple_parts(ty).is_some();
        if ty.is_ref() && other.is_ref() || is_row || self.can_become(ty, other) {
            return true;
        }
        if let Some(from) = self.choices(ty) {
            return from.iter().any(|&ty| self.could_be(ty, other));
        }
        if let Some(to) = self.choices(other) {
            return to.iter().any(|&other| self.could_be(ty, other));
        }
        if let (Some(from), Some(to)) = (self.tuple_parts(ty), self.tuple_parts(other)) {
            return self.are_close(from, to);
        }
        match (self.is_maybe(ty), self.is_maybe(other)) {
            (None, None) => matches!((ty, other), (Type::Int | Type::Bool, Type::Float)),
            (from, to) => self.could_be(from.unwrap_or(ty), to.unwrap_or(other)),
        }
    }

    fn are_close(&self, from: &[Type], to: &[Type]) -> bool {
        from.len() == to.len() && from.iter().zip(to).all(|(&ty, &other)| self.could_be(ty, other))
    }

    /// Where a type has its place in a union, or one that a value of it can be converted to.
    pub fn choice_for(&self, ty: Type, types: &[Type]) -> Option<usize> {
        let same = types.iter().position(|&other| other == ty);
        same.or_else(|| types.iter().position(|&other| self.can_become(ty, other))).or_else(|| {
            let from = self.tuple_parts(ty);
            let is_close = |&other: &Type| {
                let is_tuple = self.is_row(other) && (from.is_some() || self.is_row(ty))
                    || from.zip(self.tuple_parts(other)).is_some_and(|(from, to)| self.are_close(from, to));
                is_tuple && !self.converting.contains(&(ty, other))
            };
            // An object with a `__call__` goes where functions go.
            let is_object = match ty {
                Type::Ref(shape) => matches!(self.program.layouts()[shape.0 as usize], Layout::Class { .. }),
                _ => false,
            };
            let function = self.program.functions().map(Type::Ref);
            types.iter().position(is_close).or_else(|| match Some(ty) == function {
                // What a test has left of the functions is such an object.
                true => types.iter().position(|&other| self.program.is_called(other)),
                false => types.iter().position(|&other| is_object && Some(other) == function),
            })
        })
    }

    /// The same value in the form of another type, if one of both is a union.
    pub fn fit_union(&mut self, value: Val, wanted: Type) -> Option<Val> {
        let have = self.f.ty(value);
        match (self.choices(have), self.choices(wanted)) {
            (None, None) => None,
            (None, Some(to)) => {
                let (value, is_there) = match self.is_maybe(have) {
                    Some(sure) => {
                        let is_there = self.field(value, 0);
                        (self.fit(value, sure), Some(is_there))
                    }
                    None if have.is_ref() => (value, Some(self.is_none(value, false))),
                    None => (value, None),
                };
                let place = self.choice_for(self.f.ty(value), to).expect("the checker found one");
                Some(self.enter_union(value, is_there, wanted, place))
            }
            (Some(from), None) => Some(self.leave_union(value, from, wanted)),
            (Some(from), Some(to)) => {
                // Whatever has no place there isn't there. The checker made sure of it.
                let places: Vec<usize> = (0..from.len()).filter(|&i| self.choice_for(from[i], to).is_some()).collect();
                let is_same = places.iter().all(|&place| to.contains(&from[place]));
                if is_same && !have.is_ref() && !wanted.is_ref() {
                    // Each place gets what is in the same one here.
                    let ((old, _), (own, _)) = (self.union_of(have), self.union_of(wanted));
                    let mut parts = vec![None; self.program.layouts()[own.0 as usize].fields().len()];
                    parts[0] = Some(self.field(value, 0));
                    for (place, ty) in to.iter().enumerate() {
                        let into = slot(own, to, place);
                        if let (None, Some(same)) = (parts[into], from.iter().position(|other| other == ty)) {
                            parts[into] = Some(self.field(value, slot(old, from, same) as u32));
                        }
                    }
                    return Some(self.union_with(wanted, &parts));
                }
                let found = self.tag(value);
                Some(self.convert(value, found, &places, wanted))
            }
        }
    }

    /// Goes through the types that a value can have, until one is right.
    fn convert(&mut self, value: Val, found: Val, places: &[usize], wanted: Type) -> Val {
        let Some((&place, rest)) = places.split_first() else { return self.zero(wanted) };
        let from = self.choices(self.f.ty(value)).expect("it is one");
        let is_it = self.has_tag(found, from[place]);
        let here = |b: &mut Self| {
            let part = b.choice(value, place);
            let to = b.choices(wanted).expect("it is one");
            let place = b.choice_for(b.f.ty(part), to).expect("just found");
            b.enter_union(part, None, wanted, place)
        };
        self.either(is_it, here, |b| b.convert(value, found, rest, wanted))
    }

    /// Goes through the types that a value can have, each of which can become the wanted one.
    fn leave_any(&mut self, value: Val, found: Val, places: &[usize], wanted: Type) -> Val {
        let Some((&place, rest)) = places.split_first() else { return self.zero(wanted) };
        let from = self.choices(self.f.ty(value)).expect("it is one");
        let is_it = self.has_tag(found, from[place]);
        let here = |b: &mut Self| {
            let part = b.choice(value, place);
            b.fit(part, wanted)
        };
        self.either(is_it, here, |b| b.leave_any(value, found, rest, wanted))
    }

    /// An object that is known to be of a class, for a place that takes one like that.
    pub fn enter_as(&mut self, object: Val, class: u16, wanted: Type) -> Val {
        let Some(types) = self.choices(wanted) else { return self.fit(object, wanted) };
        let own = self.program.machine(Some(Ty::Class(class)));
        let place = self.choice_for(own, types).expect("the checker found one");
        self.enter_union(object, None, wanted, place)
    }

    /// Puts a value into one of the places of a union.
    fn enter_union(&mut self, value: Val, is_there: Option<Val>, wanted: Type, place: usize) -> Val {
        if let (Some(is_there), true) = (is_there, wanted.is_ref()) {
            return self.either(is_there, |b| b.enter_union(value, None, wanted, place), |b| b.zero(wanted));
        }
        let types = self.choices(wanted).expect("it is one");
        let mut found = self.int(tag(types[place]));
        if let Some(is_there) = is_there {
            let none = self.int(0);
            found = self.emit(Op::Select(is_there, found, none), Type::Int);
        }
        let own = self.union_of(wanted).0;
        let into = slot(own, types, place);
        let mut parts = vec![None; self.program.layouts()[own.0 as usize].fields().len()];
        (parts[0], parts[into]) = (Some(found), Some(self.fit(value, types[place])));
        self.union_with(wanted, &parts)
    }

    /// A value of a union with this in its places.
    fn union_with(&mut self, ty: Type, parts: &[Option<Val>]) -> Val {
        let (Type::Value(own) | Type::Ref(own)) = ty else { unreachable!("it is a union") };
        let places = self.program.layouts()[own.0 as usize].fields().into_iter().zip(parts);
        let parts: Vec<Val> = places
            .map(|(ty, part)| match *part {
                Some(part) => self.in_place(part, ty),
                None => self.zero(ty),
            })
            .collect();
        let parts = self.list(&parts);
        let value = self.emit(Op::Group(parts), Type::Value(own));
        if ty.is_ref() { self.boxed(value) } else { value }
    }

    /// The value itself, once it is known which type it has. That can still be `None`.
    fn leave_union(&mut self, value: Val, from: &[Type], wanted: Type) -> Val {
        let sure = self.is_maybe(wanted).unwrap_or(wanted);
        let has_same = from.contains(&sure);
        let places = (0..from.len()).filter(|&place| match has_same {
            true => self.can_become(from[place], sure),
            false => self.choice_for(from[place], &[sure]).is_some(),
        });
        let places: Vec<usize> = places.collect();
        // Only code that never runs wants something else.
        let Some(&place) = places.first() else { return self.zero(wanted) };
        if places.len() > 1 {
            // `tuple[str, int] | tuple[str, float]` becomes a `tuple[str, int | float]`, and what is a
            // tuple in an `object` can be a `tuple[object, ...]` or have a form of its own.
            let found = self.tag(value);
            return self.leave_any(value, found, &places, wanted);
        }
        let part = |b: &mut Self| {
            let part = b.choice(value, place);
            if sure == wanted {
                return b.fit(part, wanted);
            }
            let found = b.field(value, 0);
            let (is_there, part) = (b.has_tag(found, from[place]), b.fit(part, sure));
            let Type::Value(shape) = wanted else { unreachable!("objects say themselves if they are `None`") };
            b.group(shape, &[is_there, part])
        };
        if !self.f.ty(value).is_ref() {
            return part(self);
        }
        let is_there = self.is_none(value, false);
        self.either(is_there, part, |b| b.zero(wanted))
    }

    /// `cast(int, value)`, which has to be true here.
    pub fn cast(&mut self, id: ExprId, wanted: Ty) -> Val {
        let value = self.value(id);
        self.cast_value(value, self.program.checked.ty(id), wanted, Failure::OtherCast)
    }

    /// Takes a value for something else than its type says.
    pub fn cast_value(&mut self, value: Val, found: Ty, wanted: Ty, failure: Failure) -> Val {
        let sure = self.program.checked.known.sure(wanted);
        if let Ty::ClassOf(class) = sure
            && let Some(value) = self.cast_class(value, (found, wanted), class, failure)
        {
            return value;
        }
        let [ty, own] = [wanted, sure].map(|ty| self.program.machine(Some(ty)));
        if let Some(is_strict) = self.program.takes_tuples(sure)
            && let Some((is_other, tuple)) = self.other_tuple(value, own, 1 + is_strict as i64)
        {
            return self.either(
                is_other,
                |b| {
                    let is_there = b.is_none(tuple, false);
                    b.check(is_there, failure);
                    let tuple = b.unboxed(tuple, own);
                    b.fit(tuple, ty)
                },
                |b| b.cast_same(value, found, wanted, failure),
            );
        }
        self.cast_same(value, found, wanted, failure)
    }

    fn cast_same(&mut self, value: Val, found: Ty, wanted: Ty, failure: Failure) -> Val {
        if let Some(holds) = self.has_type(value, found, wanted) {
            self.check(holds, failure);
        }
        let ty = self.program.machine(Some(wanted));
        self.fit(value, ty)
    }

    /// The answer of a function with `TypeIs` or `TypeGuard`, which has to be right.
    pub fn guarded(&mut self, id: ExprId, answer: Val) -> Val {
        let Some(&Guard { value, ty, is_sure }) = self.program.checked.guards.get(&id) else { return answer };
        let object = self.value(value);
        if let Some(holds) = self.has_type(object, self.program.checked.ty(value), ty) {
            let no = self.emit(Op::Unary(Unary::Not, answer), Type::Bool);
            let is_right = self.combine(Binary::Or, &[no, holds]);
            self.check(is_right, Failure::OtherClass);
            if is_sure {
                let is_other = self.emit(Op::Unary(Unary::Not, holds), Type::Bool);
                let is_right = self.combine(Binary::Or, &[answer, is_other]);
                self.check(is_right, Failure::OtherClass);
            }
        }
        answer
    }

    /// Takes an `Any` for something else. What the library does with everything that doesn't fit
    /// is an exception, or a value that does.
    pub fn cast_any(&mut self, value: Val, cast: &Cast, wanted: Ty) -> Val {
        let ty = self.program.machine(Some(wanted));
        let mut stand_ins = self.program.checked.stand_ins(cast.found, wanted);
        let Some((function, about)) = cast.other else {
            stand_ins.retain(|class| self.program.checked.taken_plain.contains(class));
            let other = |b: &mut Self| b.cast_value(value, cast.found, wanted, Failure::OtherAny);
            return if stand_ins.is_empty() {
                other(self)
            } else {
                self.stand_in(value, cast.found, &stand_ins, ty, &other)
            };
        };
        let Some(holds) = self.has_type(value, cast.found, wanted) else { return self.fit(value, ty) };
        let other = |b: &mut Self| {
            let mut args = vec![value];
            match about {
                About::Nothing => {}
                About::Name(name) => args.push(b.literal_text(b.program.tree.symbols.name(name))),
                About::Format(format) => args.push(b.literal_text(format.parts())),
            }
            match b.call_function(function, &args) {
                Some(other) => b.fit(other, ty),
                None => b.zero(ty),
            }
        };
        self.either(holds, |b| b.fit(value, ty), |b| b.stand_in(value, cast.found, &stand_ins, ty, &other))
    }

    /// What an object of one of these classes stands for, or something else for all others.
    fn stand_in(
        &mut self,
        value: Val,
        found: Ty,
        classes: &[u16],
        wanted: Type,
        other: &dyn Fn(&mut Self) -> Val,
    ) -> Val {
        let known = &self.program.checked.known;
        // Classes that aren't enums are together at one place.
        let all = known.choices(known.sure(found));
        let place_of = |of: u16| all.iter().position(|&ty| matches!(ty, Ty::Class(all) if known.is_below(of, all)));
        let Some((place, whole)) = classes.first().and_then(|&class| {
            let place = place_of(class)?;
            Some((place, if let Ty::Class(whole) = all[place] { whole } else { class }))
        }) else {
            return other(self);
        };
        let (here, others): (Vec<u16>, Vec<u16>) = classes.iter().partition(|&&class| place_of(class) == Some(place));
        let is_here = match self.choices(self.f.ty(value)) {
            Some(types) => {
                let tag = self.tag(value);
                self.has_tag(tag, types[place])
            }
            None => self.is_none(value, false),
        };
        let of_class = |b: &mut Self| {
            let object = if b.choices(b.f.ty(value)).is_some() { b.choice(value, place) } else { value };
            let of = |class: u16| if here.contains(&class) { known.plain_method(class) } else { u32::MAX };
            let plain = b.by_class(whole, object, of, |b, method| match method {
                u32::MAX => Some(other(b)),
                _ => {
                    let plain = b.call_function(method, &[object]).expect("it returns something");
                    Some(b.fit(plain, wanted))
                }
            });
            plain.expect("every path has a value")
        };
        self.either(is_here, of_class, |b| b.stand_in(value, found, &others, wanted, other))
    }

    /// Makes sure that a value still has the type that a test found, if other code could have put
    /// something else in its place.
    pub fn still_has(&mut self, value: Val, declared: Ty, now: Ty) {
        if let Some(holds) = self.has_member(value, declared, now) {
            self.check(holds, Failure::OtherClass);
        }
    }

    /// The value of a union in the form of a type for tuples, if it is a tuple of another form:
    /// whether it is one, and an object that is `None` if it doesn't fit.
    pub fn other_tuple(&mut self, value: Val, wanted: Type, form: i64) -> Option<(Val, Val)> {
        let (Type::Ref(shape) | Type::Value(shape)) = wanted else { return None };
        let is_tuple = |b: &Self, ty: Type| b.tuple_parts(ty).is_some() || b.is_row(ty) && !b.has_bytes(ty);
        let types = self.choices(self.f.ty(value)).filter(|_| is_tuple(self, wanted))?;
        let places: Vec<usize> =
            (0..types.len()).filter(|&at| types[at] != wanted && is_tuple(self, types[at])).collect();
        if places.is_empty() {
            return None;
        }
        let found = self.tag(value);
        let tests: Vec<Val> = places.iter().map(|&at| self.has_tag(found, types[at])).collect();
        let is_other = self.combine(Binary::Or, &tests);
        let object = Type::Ref(shape);
        let mut tuple = self.zero(object);
        for (at, is_it) in places.into_iter().zip(tests) {
            let before = tuple;
            let convert = |b: &mut Self| {
                let tuple = b.choice(value, at);
                let args = [b.boxed(tuple), b.int(shape.0.into()), b.int(form)];
                b.routine(Routine::TupleAs, &args, object)
            };
            tuple = self.either(is_it, convert, |_| before);
        }
        Some((is_other, tuple))
    }

    /// What is in an object that a routine has made, in the form that its type has here.
    pub fn unboxed(&mut self, object: Val, ty: Type) -> Val {
        match ty {
            Type::Value(_) => self.emit(Op::Get(object, FIELDS), ty),
            _ => object,
        }
    }

    /// Whether a value has another type than its own says. Nothing if every one has.
    fn has_type(&mut self, value: Val, found: Ty, wanted: Ty) -> Option<Val> {
        let known = &self.program.checked.known;
        let mut tests = vec![];
        if matches!(found, Ty::Maybe(_)) && !matches!(wanted, Ty::Maybe(_)) {
            tests.push(self.is_none(value, false));
        }
        if let (Ty::Class(found), Ty::Class(sure)) = (known.sure(found), known.sure(wanted))
            && found != sure
            && !known.is_below(found, sure)
        {
            let holds = match wanted {
                Ty::Maybe(_) => {
                    let is_there = self.is_none(value, false);
                    let is_it = |b: &mut Self| b.is_instance(value, found, &[sure]);
                    self.either(is_there, is_it, |b| b.constant(Constant::Bool(true)))
                }
                _ => self.is_instance(value, found, &[sure]),
            };
            tests.push(holds);
        }
        tests.extend(self.has_member(value, found, wanted));
        if tests.is_empty() { None } else { Some(self.combine(Binary::And, &tests)) }
    }

    /// Whether a union has one of some of its types now.
    fn has_member(&mut self, value: Val, declared: Ty, now: Ty) -> Option<Val> {
        let known = &self.program.checked.known;
        let Ty::Union(_) = known.sure(declared) else { return None };
        if declared == now || known.sure(declared) == known.sure(now) {
            return None;
        }
        let all = known.choices(known.sure(declared));
        if let [_] = all[..] {
            // A list of itself, which has a name but no other choice.
            return None;
        }
        let from = self.choices(self.f.ty(value)).expect("its type says so");
        let found = self.tag(value);
        let mut tests = vec![];
        for ty in known.choices(known.sure(now)) {
            let machine = self.program.machine(Some(ty));
            let Some(place) = from.iter().position(|&ty| ty == machine) else { continue };
            let has_tag = self.has_tag(found, machine);
            tests.push(match (ty, all[place]) {
                // All classes of a union have the same tag, except for enums.
                (Ty::Class(wanted), Ty::Class(class)) if wanted != class && !known.is_below(class, wanted) => {
                    let is_it = |b: &mut Self| {
                        let object = b.choice(value, place);
                        b.is_instance(object, class, &[wanted])
                    };
                    self.either(has_tag, is_it, |b| b.constant(Constant::Bool(false)))
                }
                _ => has_tag,
            });
        }
        if tests.is_empty() && !matches!(now, Ty::Maybe(_) | Ty::None | Ty::Unknown) {
            return Some(self.constant(Constant::Bool(false)));
        }
        if let Ty::Maybe(_) | Ty::None = now {
            let none = self.int(0);
            tests.push(self.compare_ints(Order::Eq, found, none));
        }
        if tests.is_empty() { None } else { Some(self.combine(Binary::Or, &tests)) }
    }

    /// Whether a value has one certain type, and something holds for it then.
    pub fn if_of(&mut self, value: Val, ty: Ty, wanted: Ty, test: impl FnOnce(&mut Self, Val) -> Val) -> Val {
        let known = &self.program.checked.known;
        let place = known.choices(known.sure(ty)).iter().position(|&ty| ty == wanted).expect("the checker found it");
        let types = self.choices(self.f.ty(value)).expect("it is one");
        let found = self.tag(value);
        let is_it = self.has_tag(found, types[place]);
        self.either(
            is_it,
            |b| {
                let value = b.choice(value, place);
                test(b, value)
            },
            |b| b.constant(Constant::Bool(false)),
        )
    }

    /// Does something for each type that a value can have, if it has that type.
    pub fn by_type(
        &mut self,
        value: Val,
        ty: Ty,
        each: &mut dyn FnMut(&mut Self, Found) -> Option<Val>,
    ) -> Option<Val> {
        let known = &self.program.checked.known;
        let sure = known.sure(ty);
        let (types, places) = (known.choices(sure), self.choices(self.f.ty(value)).expect("its type says so"));
        let class_at = |place: usize| if let Ty::ClassOf(class) = types[place] { Some((place, class)) } else { None };
        let classes: Vec<(usize, u16)> = (0..types.len()).filter_map(class_at).collect();
        self.by_place(value, places, sure != ty, &mut |b, place| match types.get(place as usize) {
            Some(Ty::ClassOf(_)) if classes.len() > 1 => {
                // All classes are numbers, so the number says which type it is.
                let part = b.choice(value, place as usize);
                let mut shapes: Vec<u16> = classes.iter().flat_map(|&(_, class)| b.shapes_of(class, part)).collect();
                shapes.sort_unstable();
                shapes.dedup();
                if shapes.is_empty() {
                    // This is code for a value that is never here.
                    return each(b, Some((part, types[place as usize])));
                }
                let place_of = |class: u16| {
                    let found = classes.iter().find(|&&(_, base)| known.is_below(class, base));
                    found.expect("it is in one of the families").0 as u32
                };
                b.by_shape(part, &shapes, &place_of, |b, place| each(b, Some((part, types[place as usize]))))
            }
            Some(&ty) => {
                let part = b.choice(value, place as usize);
                each(b, Some((part, ty)))
            }
            None => each(b, None),
        })
    }

    /// The same by the numbers of the types. `None` comes after all of them. Of those that look
    /// the same, only the first one counts.
    fn by_place(
        &mut self,
        value: Val,
        types: &[Type],
        can_be_none: bool,
        each: &mut dyn FnMut(&mut Self, u32) -> Option<Val>,
    ) -> Option<Val> {
        let (found, mut ends) = (self.tag(value), vec![]);
        let is_first = |place: usize| !types[..place].contains(&types[place]);
        let last = (0..types.len()).rfind(|&place| is_first(place));
        for (place, &ty) in types.iter().enumerate().filter(|&(place, _)| is_first(place)) {
            let is_last = Some(place) == last && !can_be_none;
            let next = self.new_block();
            if !is_last {
                let (here, is_it) = (self.new_block(), self.has_tag(found, ty));
                self.end(End::Branch(is_it, self.target(here), self.target(next)));
                self.start(here);
            }
            let value = each(self, place as u32);
            ends.extend(self.reachable.then_some((self.block, value)));
            if !is_last {
                self.start(next);
            }
        }
        if can_be_none {
            let value = each(self, types.len() as u32);
            ends.extend(self.reachable.then_some((self.block, value)));
        }
        self.join_ends(ends)
    }

    /// Does the same with a value of a union, whatever it is.
    pub fn each_choice(&mut self, value: Val, each: &mut dyn FnMut(&mut Self, Val) -> Val) -> Val {
        let types = self.choices(self.f.ty(value)).expect("it is one");
        let mut at = |b: &mut Self, place: u32| {
            let part = b.choice(value, place as usize);
            Some(each(b, part))
        };
        self.by_place(value, types, false, &mut at).expect("each type gives one")
    }

    /// The same for something that always has a value.
    pub fn value_by_type(&mut self, value: Val, ty: Ty, each: &mut dyn FnMut(&mut Self, Found) -> Val) -> Val {
        self.by_type(value, ty, &mut |b, found| Some(each(b, found))).expect("each type gives one")
    }

    /// The name of the class of a value.
    pub fn type_name(&mut self, value: Val, ty: Ty) -> Val {
        let program = self.program;
        let known = &program.checked.known;
        let name = match ty {
            Ty::Class(_) | Ty::Function(_) if known.is_function(ty) => {
                return self.about_type_of_function(value, ty, Detail::Name, Type::Text);
            }
            Ty::Class(_) if let Some(held) = known.held.filter(|_| known.is_held(ty)) => {
                return self.call_function(held.namer, &[value]).expect("it returns the name");
            }
            Ty::Class(class) if self.is_mixed(class) => {
                let of_class = |b: &mut Self, value, held| b.type_name(value, held);
                return self.if_held((class, value), of_class, |b| b.name_of_object(value, class));
            }
            Ty::Class(class) => return self.name_of_object(value, class),
            Ty::Maybe(_) if !self.is_union(value) => {
                let sure = known.sure(ty);
                let is_there = self.is_none(value, false);
                let there = |b: &mut Self| {
                    let value = b.fit(value, b.program.machine(Some(sure)));
                    b.type_name(value, sure)
                };
                return self.either(is_there, there, |b| b.literal_text("NoneType"));
            }
            Ty::Maybe(_) | Ty::Union(_) => {
                return self.value_by_type(value, ty, &mut |b, found| match found {
                    // All functions look the same in a union.
                    Some((value, found)) if known.is_function(found) => {
                        b.about_type_of_function(value, ty, Detail::Name, Type::Text)
                    }
                    Some((value, ty)) => b.type_name(value, ty),
                    None => b.literal_text("NoneType"),
                });
            }
            ty => self.program.plain_type_name(ty),
        };
        self.literal_text(name)
    }

    fn name_of_object(&mut self, value: Val, class: u16) -> Val {
        let program = self.program;
        let is_plain = matches!(self.f.ty(value), Type::Value(_));
        let shapes = if is_plain { vec![] } else { self.shapes_of(class, value) };
        // Python can have another name for it, or one that nobody knows here.
        let is_other = |class: u16| {
            let name = program.tree.name(program.tree.classes[class as usize].name);
            !matches!(program.about_class(class, Detail::Name), Fact::Text(text) if text == name)
        };
        if is_other(class) || shapes.iter().any(|&shape| is_other(program.class_of_shape(shape))) {
            return self.by_fact(class, value, Type::Text, |class| program.about_class(class, Detail::Name));
        }
        let class = match shapes[..] {
            [] => class,
            [shape] => program.class_of_shape(shape),
            _ => return self.routine(Routine::NameOf, &[value], Type::Text),
        };
        self.literal_text(program.tree.name(program.tree.classes[class as usize].name))
    }

    /// Does something for a number, whichever type of a union it has. `whole` is the type of the
    /// result.
    pub fn each_number(&mut self, value: Val, whole: Type, each: &mut dyn FnMut(&mut Self, Val) -> Val) -> Val {
        let Some(types) = self.choices(self.f.ty(value)) else {
            let result = each(self, value);
            return self.fit(result, whole);
        };
        let mut at = |b: &mut Self, place: u32| {
            let part = b.choice(value, place as usize);
            let result = each(b, part);
            Some(b.fit(result, whole))
        };
        self.by_place(value, types, false, &mut at).expect("each type gives one")
    }

    /// The same for two numbers.
    pub fn both_numbers(
        &mut self,
        left: Val,
        right: Val,
        whole: Type,
        each: &mut dyn FnMut(&mut Self, Val, Val) -> Val,
    ) -> Val {
        self.each_number(left, whole, &mut |b, left| b.each_number(right, whole, &mut |b, right| each(b, left, right)))
    }

    /// The float that a value is, if it can be one. For anything else, that is 0.
    pub fn float_in(&mut self, value: Val) -> Option<Val> {
        let ty = self.f.ty(value);
        let Some(types) = self.choices(ty) else { return (ty == Type::Float).then_some(value) };
        let place = types.iter().position(|&ty| ty == Type::Float)?;
        if !ty.is_ref() {
            return Some(self.choice(value, place));
        }
        let is_there = self.is_none(value, false);
        Some(self.either(is_there, |b| b.choice(value, place), |b| b.zero(Type::Float)))
    }

    /// Everything that code meets which takes a value apart, if it would find the same type inside of
    /// it again and so have no end. `follows` tells what it takes apart of what is behind an address.
    fn circle(&self, ty: Type, follows: impl Fn(&Layout) -> bool) -> Option<Vec<Shape>> {
        let layouts = self.program.layouts();
        let taken_apart = |ty: Type| match ty {
            Type::Value(shape) => Some(shape),
            Type::Ref(shape) if layouts.get(shape.0 as usize).is_some_and(&follows) => Some(shape),
            _ => None,
        };
        let leads_back = |shape: &Shape| self.program.shapes.circles.has(shape.0.into());
        let start = taken_apart(ty).filter(leads_back)?;
        let (mut seen, mut next, mut is_circle) = (vec![start], 0, false);
        while let Some(&shape) = seen.get(next) {
            for inside in layouts[shape.0 as usize].contents().into_iter().filter_map(taken_apart) {
                is_circle |= inside == start;
                if !seen.contains(&inside) {
                    seen.push(inside);
                }
            }
            next += 1;
        }
        is_circle.then_some(seen)
    }

    /// Whether code that hashes each part of a value has no end, so that the runtime has to do it.
    pub fn has_no_end(&self, ty: Type) -> bool {
        self.circle(ty, |layout| matches!(layout, Layout::Union(..))).is_some()
    }

    /// The same for code that compares two values. The runtime compares two tuples behind addresses,
    /// but for one of any length and one whose length the types know, code looks at each item.
    fn compare_without_end(&self, types: [Type; 2]) -> bool {
        if types.iter().all(|&ty| self.has_no_end(ty)) {
            return true;
        }
        let is_row = |layout: &Layout| matches!(layout, Layout::Row(item) if *item != Type::Byte);
        let follows = |layout: &Layout| layout.is_tuple() || matches!(layout, Layout::Union(..)) || is_row(layout);
        let [Some(a), Some(b)] = types.map(|ty| self.circle(ty, follows)) else { return false };
        let has = |circle: &[Shape], is_it: fn(&Layout) -> bool| {
            circle.iter().any(|shape| is_it(&self.program.layouts()[shape.0 as usize]))
        };
        has(&a, is_row) && has(&b, Layout::is_tuple) || has(&b, is_row) && has(&a, Layout::is_tuple)
    }

    /// Whether two values are equal, or the same object, if one of them is of a union. `inside` says
    /// whether they are parts of something else, where the same object is always equal to itself.
    pub fn equal_unions(&mut self, op: CompareOp, left: Val, right: Val, inside: bool) -> Val {
        for (value, other) in [(left, right), (right, left)] {
            if self.f.op(value) == Op::Null {
                return if op == CompareOp::Eq { self.equal_to_none(other) } else { self.is_none(other, true) };
            }
        }
        let is_first = self.is_union(left);
        let (value, other) = if is_first { (left, right) } else { (right, left) };
        // The runtime takes two values at one address as equal, which a NaN isn't. Code for one step
        // always has an end, as what follows is inside.
        if inside && self.compare_without_end([left, right].map(|v| self.f.ty(v))) {
            let (left, right) = (self.boxed(left), self.boxed(right));
            return self.equal(left, right, op == CompareOp::Eq);
        }
        self.holds_for(value, self.f.ty(other), Constant::Bool(false), &mut |b, found| match found {
            Some(part) => {
                let (left, right) = if is_first { (part, other) } else { (other, part) };
                if inside && op == CompareOp::Eq && b.is_union(other) {
                    return b.equal_unions(op, left, right, inside);
                }
                match b.program.equality_of([left, right].map(|v| b.f.ty(v))) {
                    Some((special, sides)) if !inside && op == CompareOp::Eq => {
                        let test = b.is_none(other, false);
                        let ask = |b: &mut Self| b.operate(special, left, right, sides);
                        b.either(test, ask, |b| b.compare(op, left, right))
                    }
                    _ => b.compare(op, left, right),
                }
            }
            None if op == CompareOp::Eq => b.equal_to_none(other),
            None => b.is_none(other, true),
        })
    }

    /// Whether two values are the same object, if one of them is of a union.
    pub fn same_unions(&mut self, left: Val, right: Val) -> Val {
        for (value, other) in [(left, right), (right, left)] {
            if self.f.op(value) == Op::Null {
                return self.is_none(other, true);
            }
        }
        let (value, other) = if self.is_union(left) { (left, right) } else { (right, left) };
        let types = self.choices(self.f.ty(value)).expect("one of them is a union");
        let wanted = self.f.ty(other);
        let places: Vec<usize> = (0..types.len()).filter(|&place| self.shares_objects(types[place], wanted)).collect();
        let found = self.tag(value);
        self.holds_in((value, found), &places, wanted, Constant::Bool(false), &mut |b, part| match part {
            Some(part) if b.is_union(other) => b.same_unions(part, other),
            Some(part) => b.same_part(part, other),
            None => b.is_none(other, true),
        })
    }

    /// Whether something of the type `a` can be the same object as something of another type.
    fn shares_objects(&self, a: Type, b: Type) -> bool {
        if let Some(choices) = self.choices(b) {
            return choices.iter().any(|&b| self.shares_objects(a, b));
        }
        let b = self.is_maybe(b).unwrap_or(b);
        a == b || self.is_tuple(a) && self.is_tuple(b)
    }

    fn is_tuple(&self, ty: Type) -> bool {
        self.tuple_parts(ty).is_some() || self.is_row(ty)
    }

    /// The same for two values with one type each, which can be the same object.
    pub fn same_part(&mut self, part: Val, other: Val) -> Val {
        if [part, other].iter().any(|&v| self.is_maybe(self.f.ty(v)).is_some()) {
            return self.same_besides_none(part, other, |build, part, other| build.same_part(part, other));
        }
        let differs = match self.f.ty(part) {
            // There is one `True`, and one of each member of an enum.
            Type::Bool => return self.compare(CompareOp::Eq, part, other),
            ty if self.is_tuple(ty) => self.constant(Constant::Bool(false)),
            Type::Value(_) => return self.compare(CompareOp::Is, part, other),
            Type::Int | Type::Text => self.compare(CompareOp::Ne, part, other),
            Type::Float => {
                let differs = self.compare(CompareOp::Ne, part, other);
                let [one, two] = [part, other].map(|value| self.compare(CompareOp::Eq, value, value));
                let are_numbers = self.emit(Op::Binary(Binary::And, one, two), Type::Bool);
                self.emit(Op::Binary(Binary::And, differs, are_numbers), Type::Bool)
            }
            _ => return self.compare(CompareOp::Is, part, other),
        };
        self.check(differs, Failure::SameValue);
        self.constant(Constant::Bool(false))
    }

    /// `value is True`: `1` is equal to it, but not the same.
    pub fn is_the_bool(&mut self, value: Val, wanted: Val) -> Val {
        let types = self.choices(self.f.ty(value)).expect("the caller asked");
        let places: Vec<usize> = (0..types.len()).filter(|&place| types[place] == Type::Bool).collect();
        let found = self.tag(value);
        self.holds_in((value, found), &places, Type::Bool, Constant::Bool(false), &mut |b, part| {
            let part = part.expect("only the places for a `bool`");
            b.compare(CompareOp::Eq, part, wanted)
        })
    }

    /// `value in list`, if the items can't have all the types that the value can have.
    pub fn union_in(&mut self, value: Val, item: Type, each: &mut dyn FnMut(&mut Self, Val) -> Val) -> Val {
        self.as_item(value, item, Constant::Bool(false), each)
    }

    /// Does something with a value that is equal to a value of a union and has another type.
    /// `no` is the answer if there is none.
    pub fn as_item(
        &mut self,
        value: Val,
        item: Type,
        no: Constant,
        each: &mut dyn FnMut(&mut Self, Val) -> Val,
    ) -> Val {
        let sure = self.is_maybe(item).unwrap_or(item);
        if let Some((is_other, tuple)) = self.other_tuple(value, sure, 0) {
            let is_there = self.is_none(tuple, false);
            let convert = |b: &mut Self| {
                let same = b.unboxed(tuple, sure);
                let same = b.fit(same, item);
                each(b, same)
            };
            let found = self.either(is_there, convert, |b| b.constant(no));
            return self.either(is_other, |_| found, |b| b.as_same_item(value, item, no, each));
        }
        self.as_same_item(value, item, no, each)
    }

    fn as_same_item(
        &mut self,
        value: Val,
        item: Type,
        no: Constant,
        each: &mut dyn FnMut(&mut Self, Val) -> Val,
    ) -> Val {
        self.holds_for(value, item, no, &mut |b, found| {
            let part = found.unwrap_or_else(|| b.zero(item));
            b.same_item(part, item, no, each)
        })
    }

    /// The same for a value that has a single type.
    fn same_item(&mut self, part: Val, item: Type, no: Constant, each: &mut dyn FnMut(&mut Self, Val) -> Val) -> Val {
        let is_whole = |ty: Type| matches!(ty, Type::Int | Type::Bool);
        // `1` is in `[1.0]`, but only if both are exactly the same number.
        let mut if_same = |b: &mut Self, same: Val| {
            let is_same = b.order_numbers(Order::Eq, part, same);
            b.either(is_same, |b| each(b, same), |b| b.constant(no))
        };
        match (self.f.ty(part), item) {
            (own, _) if let Some(sure) = self.is_maybe(item).filter(|_| own != item) => {
                self.same_item(part, sure, no, &mut |b, same| {
                    let same = b.fit(same, item);
                    each(b, same)
                })
            }
            (own, Type::Float) if is_whole(own) => {
                let same = self.float(part);
                if_same(self, same)
            }
            (Type::Int | Type::Float, Type::Bool) => {
                let zero = self.int(0);
                let same = self.order_numbers(Order::Ne, part, zero);
                if_same(self, same)
            }
            (Type::Float, Type::Int) => {
                // Only what fits into 64 bits can become an int, which NaN doesn't.
                let limit = -(i64::MIN as f64);
                let ends = [-limit, limit].map(|end| self.constant(Constant::Float(end)));
                let tests =
                    [self.order_numbers(Order::Ge, part, ends[0]), self.order_numbers(Order::Lt, part, ends[1])];
                let fits = self.combine(Binary::And, &tests);
                let convert = |b: &mut Self| {
                    let same = b.emit(Op::Unary(Unary::Truncate, part), Type::Int);
                    if_same(b, same)
                };
                self.either(fits, convert, |b| b.constant(no))
            }
            (own, _) if own != item && self.program.has_equals(item) => {
                // Nothing here finds the member or the named tuple that is equal to it.
                let never = self.constant(Constant::Bool(false));
                self.check(never, Failure::OtherAny);
                self.constant(no)
            }
            (own, _) if own != item && !self.program.plain_types(own).is_empty() => {
                self.as_plain(part, None, no, &mut |b, plain| match b.can_match(b.f.ty(plain), item) {
                    true => b.same_item(plain, item, no, each),
                    false => b.constant(no),
                })
            }
            (own, _) if own != item && (item == Type::Text || !item.is_ref()) && self.program.has_equals(own) => {
                // Nor what its own `__eq__` would find.
                let never = self.constant(Constant::Bool(false));
                self.check(never, Failure::OtherAny);
                self.constant(no)
            }
            // This is a tuple of another form.
            (own, Type::Value(_)) if own != item => self.constant(no),
            (own, _) if own != item && self.is_row(item) => self.constant(no),
            _ => each(self, part),
        }
    }

    /// Whether something holds for a value of a union, which it only can if it has one of the types
    /// that something of the type `other` could be equal to.
    fn holds_for(
        &mut self,
        value: Val,
        other: Type,
        no: Constant,
        each: &mut dyn FnMut(&mut Self, Option<Val>) -> Val,
    ) -> Val {
        let types = self.choices(self.f.ty(value)).expect("the caller asked");
        let places: Vec<usize> = (0..types.len()).filter(|&place| self.can_match(types[place], other)).collect();
        let found = self.tag(value);
        self.holds_in((value, found), &places, other, no, each)
    }

    pub fn holds_in(
        &mut self,
        (value, found): (Val, Val),
        places: &[usize],
        other: Type,
        no: Constant,
        each: &mut dyn FnMut(&mut Self, Option<Val>) -> Val,
    ) -> Val {
        let Some((&place, rest)) = places.split_first() else {
            if !other.is_ref() && self.is_maybe(other).is_none() && self.choices(other).is_none() {
                return self.constant(no);
            }
            let none = self.int(0);
            let is_none = self.compare_ints(Order::Eq, found, none);
            return self.either(is_none, |b| each(b, None), |b| b.constant(no));
        };
        let ty = self.choices(self.f.ty(value)).expect("it is one")[place];
        let is_it = self.has_tag(found, ty);
        // Only one of both runs, but both need it.
        let each = std::cell::RefCell::new(each);
        let here = |b: &mut Self| {
            let part = b.choice(value, place);
            each.borrow_mut()(b, Some(part))
        };
        self.either(is_it, here, |b| b.holds_in((value, found), rest, other, no, &mut **each.borrow_mut()))
    }

    /// The classes that a test wants. Some of those an object can have are a tuple, for example.
    pub fn wanted_classes(&self, declared: u16, wanted: &[Ty], is_one: &dyn Fn(Ty, Builtin) -> bool) -> Vec<u16> {
        let known = &self.program.checked.known;
        let of = |wanted: &Ty| match *wanted {
            Ty::Type(class) => vec![class],
            Ty::BuiltIn(b) => known.family(declared).filter(|&class| is_one(Ty::Class(class), b)).collect(),
            _ => vec![],
        };
        wanted.iter().flat_map(of).collect()
    }

    /// Whether a value has one of the types, or is of one of the classes, that a test wants.
    pub fn union_test(&mut self, value: Val, ty: Ty, wanted: &[Ty]) -> Val {
        let known = &self.program.checked.known;
        self.union_test_by(value, ty, wanted, &|ty, builtin| known.is_built_in(ty, builtin))
    }

    /// The same, where `is_one` says what counts as one of a built-in type.
    pub fn union_test_by(&mut self, value: Val, ty: Ty, wanted: &[Ty], is_one: &dyn Fn(Ty, Builtin) -> bool) -> Val {
        let known = &self.program.checked.known;
        let places = self.choices(self.f.ty(value)).expect("its type says so");
        let found = self.tag(value);
        let mut tests = vec![];
        let choices = known.choices(known.sure(ty));
        for (index, &choice) in choices.iter().enumerate() {
            let is_built_in = |wanted: &Ty| matches!(*wanted, Ty::BuiltIn(b) if is_one(choice, b)) || *wanted == choice;
            if wanted.iter().any(is_built_in) {
                tests.push(self.has_tag(found, places[index]));
            } else if let Ty::Function(_) = choice {
                // All functions look the same in a union, so one test asks for each of them.
                let is_same = |at: usize| matches!(choices[at], Ty::Function(_)) && places[at] == places[index];
                if (0..index).any(is_same) {
                    continue;
                }
                let is_it = self.has_tag(found, places[index]);
                let here = |b: &mut Self| {
                    let function = b.choice(value, index);
                    let shapes = b.all_takers(function);
                    b.is_called(function, shapes, wanted)
                };
                tests.push(self.either(is_it, here, |b| b.constant(Constant::Bool(false))));
            } else if let Ty::Class(declared) = choice {
                let classes = self.wanted_classes(declared, wanted, is_one);
                if !known.family(declared).any(|c| classes.iter().any(|&wanted| known.is_below(c, wanted))) {
                    continue;
                }
                let is_it = self.has_tag(found, places[index]);
                let here = |b: &mut Self| {
                    let object = b.choice(value, index);
                    b.is_instance(object, declared, &classes)
                };
                tests.push(self.either(is_it, here, |b| b.constant(Constant::Bool(false))));
            }
        }
        if tests.is_empty() { self.constant(Constant::Bool(false)) } else { self.combine(Binary::Or, &tests) }
    }

    /// Writes a value like one of the type that it has.
    pub fn write_by_type(&mut self, Own { value, ty, is_repr }: Own, after: &str) {
        self.by_type(value, ty, &mut |b, found| {
            let piece = match found {
                Some((value, ty)) => b.piece(value, ty, is_repr),
                None => Piece::Text("None".into()),
            };
            b.write(vec![piece, Piece::Text(after.into())]);
            None
        });
    }
}

impl Program<'_, '_> {
    /// What Python calls a type of its own.
    pub fn plain_type_name(&self, ty: Ty) -> &'static str {
        let known = &self.checked.known;
        match ty {
            Ty::None => "NoneType",
            Ty::Int => "int",
            Ty::Float => "float",
            Ty::Bool => "bool",
            Ty::Str => "str",
            ty if known.is_tuple(ty) => "tuple",
            _ => match known.kind(ty) {
                Some(Kind::Tuple) => "tuple",
                Some(Kind::List) => "list",
                Some(Kind::Dict) => "dict",
                Some(Kind::Set) => "set",
                Some(Kind::Bytes) => "bytes",
                Some(Kind::ByteArray) => "bytearray",
                None => unreachable!("the checker allows no other values"),
            },
        }
    }
}

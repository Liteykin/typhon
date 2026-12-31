//! Objects of classes: how they are made, their attributes, and which method a call means.

use crate::attributes::NO_PLACE;
use crate::build::{Builder, What};
use crate::calls::Callee;
use crate::{Constant, Program};
use std::collections::HashMap;
use typhon_base::Set;
use typhon_check::{Member, Ty, Types};
use typhon_ir::layout::{self, FIELDS};
use typhon_ir::*;
use typhon_syntax::{Arg, ClassKind, Expr, ExprId, List as Range, MethodKind, Param, Protocol, Sym};

/// Where the shape of an object starts in its header.
pub const SHAPE: i64 = 48;

/// Some shapes, from the first to the last one, and what to do for them.
type Stretch = (u16, u16, usize);

impl Program<'_, '_> {
    /// Whether a class only stands for others.
    fn is_union(&self, class: u16) -> bool {
        let class = &self.checked.known.classes[class as usize];
        class.kind == ClassKind::Union || class.protocol != Protocol::No
    }

    /// Where an attribute of a union is in the objects of each class.
    fn place_in(&self, union: u16, index: u32) -> impl Fn(u16) -> u32 {
        let known = &self.checked.known;
        move |class| {
            // Without any objects, it is as good as the first one.
            let first = || known.classes[union as usize].of.first().copied().unwrap_or(union);
            let class = if class == union { first() } else { class };
            self.offset(self.shape_of_class(class), known.field_in(union, index, class))
        }
    }

    /// The type of an attribute or of a part of a tuple, by its number.
    fn field_type(&self, shape: Shape, index: u32) -> Type {
        match &self.layouts()[shape.0 as usize] {
            Layout::Class { fields, .. } => fields[index as usize].1,
            layout => layout.fields()[index as usize],
        }
    }

    /// How far an attribute is from the start of its object.
    pub fn offset(&self, shape: Shape, index: u32) -> u32 {
        let before = (0..index).map(|i| layout::width(self.layouts(), self.field_type(shape, i)));
        FIELDS + 8 * before.sum::<u32>()
    }

    /// The shapes of the objects that a class and those below it really have.
    pub(crate) fn made(&self, class: u16) -> impl Iterator<Item = u16> {
        let made = self.checked.known.family(class).filter(|&c| self.errors.made.has(c.into()));
        made.map(|c| self.shape_of_class(c).0)
    }

    /// Which objects get to each method: those whose class doesn't have another one of that
    /// name, and those of the methods that call it with `super()`.
    pub(crate) fn find_selves(&self) -> Vec<Vec<u16>> {
        let (tree, classes) = (self.tree, &self.checked.known.classes);
        let mut selves = vec![vec![]; tree.functions.len() + 1];
        if classes.iter().all(|c| c.base.is_none()) {
            return selves;
        }
        let method_of = |class: u16, name: Sym| {
            let class = &classes[class as usize];
            if name == Sym::DUNDER_INIT { class.init } else { class.method(name) }
        };
        let above = |class: u16, name: Sym| {
            let base = &classes[classes[class as usize].base? as usize];
            if name == Sym::DUNDER_INIT { base.init.or(base.method(Sym::POST_INIT)) } else { base.method(name) }
        };
        let given_to_super = |object: ExprId| match tree[object] {
            Expr::Call { args, .. } => tree.args[args.range()].get(1).map(|arg| arg.value),
            _ => None,
        };
        // Which method hands its own object to which other one.
        let mut hands_on: Vec<(u32, u32)> = vec![];
        for (number, function) in (0..).zip(&tree.functions) {
            let takes_object = Types::takes_object(tree, number) && self.makes[number as usize].is_none();
            let Some(class) = function.class.filter(|_| takes_object).map(|class| class as u16) else { continue };
            let gets = |c: &u16| method_of(self.class_of_shape(*c), function.name.sym) == Some(number);
            add(&mut selves[number as usize], self.made(class).filter(gets));
            let own = tree.params(function).first().map(|param| param.name.sym);
            let body = &tree.stmts[function.body.0.0 as usize..function.body.1.0 as usize];
            let is_set_again = body.iter().any(|stmt| stmt.kind.sets().is_some_and(|(name, _)| Some(name.sym) == own));
            for expr in &tree.exprs[function.exprs.0 as usize..function.exprs.1 as usize] {
                let (object, name) = match *expr {
                    Expr::Attribute { object, name } => (object, name),
                    Expr::Method { name, args } => (tree.args[args.start as usize].value, name),
                    _ => continue,
                };
                let called = match self.checked.ty(object) {
                    Ty::Super(class) if given_to_super(object).is_none() => above(class, name),
                    Ty::Type(base) if name == Sym::DUNDER_INIT => {
                        let base = &classes[base as usize];
                        base.init.or(base.method(Sym::POST_INIT))
                    }
                    _ => continue,
                };
                match called {
                    Some(called) if is_set_again => add(&mut selves[called as usize], self.made(class)),
                    called => hands_on.extend(called.map(|called| (number, called))),
                }
            }
        }
        // `A.method(object)`, `A.method` as a value and `super(A, object)` can get any object of the class.
        for expr in &tree.exprs {
            let (class, name) = match *expr {
                Expr::Attribute { object, name } => (object, name),
                Expr::Method { name, args } => (tree.args[args.start as usize].value, name),
                _ => continue,
            };
            if let Ty::Super(above_this) = self.checked.ty(class)
                && let Some(called) = above(above_this, name)
                && let Ty::Class(given) = given_to_super(class).map_or(Ty::Unknown, |given| self.checked.ty(given))
            {
                add(&mut selves[called as usize], self.made(given));
            }
            if let Ty::Type(class) = self.checked.ty(class)
                && name != Sym::DUNDER_INIT
                && let Some(called) = classes[class as usize].method(name)
                && Types::takes_object(tree, called)
            {
                let given = match *expr {
                    Expr::Method { args, .. } => tree.args[args.range()].get(1).map(|arg| arg.value),
                    _ => None,
                };
                let given = given.map(|given| self.checked.known.sure(self.checked.ty(given)));
                let class = if let Some(Ty::Class(given)) = given { given } else { class };
                add(&mut selves[called as usize], self.made(class));
            }
        }
        // A base comes before the classes below it, so its methods have lower numbers.
        hands_on.sort_unstable_by_key(|&(from, _)| std::cmp::Reverse(from));
        loop {
            let mut is_done = true;
            for &(from, to) in &hands_on {
                let from = selves[from as usize].clone();
                let before = selves[to as usize].len();
                add(&mut selves[to as usize], from);
                is_done &= selves[to as usize].len() == before;
            }
            if is_done {
                return selves;
            }
        }
    }
}

/// Puts numbers to others, in order and each only once.
fn add(all: &mut Vec<u16>, more: impl IntoIterator<Item = u16>) {
    all.extend(more);
    all.sort_unstable();
    all.dedup();
}

impl<'b, 'c> Builder<'b, 'c, '_> {
    /// The class of an object, as far as the checker knows it.
    pub fn class_of(&self, object: ExprId) -> u16 {
        match self.program.checked.ty(object) {
            Ty::Class(class) | Ty::Type(class) | Ty::ClassOf(class) => class,
            _ => unreachable!("the checker only allows attributes of objects"),
        }
    }

    pub fn member(&self, class: u16, name: Sym) -> Member {
        self.program.checked.known.classes[class as usize].member(name).expect("the checker found this")
    }

    /// `object.name`
    pub fn attribute(&mut self, object: ExprId, name: Sym) -> Val {
        let checked = self.program.checked;
        if let Some(value) = self.detail(object, name) {
            return value;
        }
        match checked.ty(object) {
            Ty::Super(class) => {
                let function = checked.known.property_above(class, name).expect("the checker found it");
                let itself = self.behind_super(object);
                let value = self.call_function(function, &[itself]);
                let value = self.of_own_class(function, class, value);
                return self.or_none(value);
            }
            Ty::Int | Ty::Bool | Ty::Float => return self.part_of_number(object, name),
            _ => {}
        }
        if checked.known.has_text_arguments(self.program.tree, checked.ty(object), name) {
            return self.error_arguments(object);
        }
        let class = self.class_of(object);
        let member = self.member(class, name);
        if let Member::Shared(_) = member
            && let Some(owner) = self.owner_class(object)
        {
            return self.read_owner(owner, name);
        }
        if let Member::Field(index) = member
            && let Some(slot) = self.made_slot(object, index)
        {
            return self.vars[slot as usize];
        }
        let object = self.owner(object, name, "");
        match member {
            Member::Field(index) => {
                self.need_attribute(object, class, index, false);
                self.get(object, class, index)
            }
            Member::Method(_) if self.program.is_union(class) => self.any_member(class, name, object),
            Member::Method(function) => {
                let value = self.dispatch(class, name, object, &[]);
                let value = self.of_own_class(function, class, value);
                self.or_none(value)
            }
            Member::Shared(_) => self.shared(class, name, object),
        }
    }

    /// `object.name` where that can be a property for one class and an attribute for another.
    fn any_member(&mut self, class: u16, name: Sym, object: Val) -> Val {
        let known = &self.program.checked.known;
        let of = |c: u16| {
            let first = || known.classes[class as usize].of.first().copied().unwrap_or(class);
            let c = if c == class { first() } else { c };
            match known.classes[c as usize].member(name).expect("all of them have it") {
                Member::Method(function) => function << 2,
                Member::Field(index) if known.can_lack(c, index) => u32::from(c) << 2 | 2,
                Member::Field(index) => self.program.offset(self.program.shape_of_class(c), index) << 2 | 1,
                Member::Shared(_) => unreachable!("the checker wants a type for each object"),
            }
        };
        let Member::Method(property) = self.member(class, name) else { unreachable!("the caller has seen it") };
        let ty = self.program.whole.signatures[property as usize].returns;
        let value = self.by_class(class, object, of, |b, found| {
            let value = match (found & 3, found >> 2) {
                (0, function) => b.call_function(function, &[object])?,
                (1, offset) => b.emit(Op::Get(object, offset), ty?),
                (_, class) => {
                    let Member::Field(index) = b.member(class as u16, name) else { unreachable!("seen above") };
                    b.need_attribute(object, class as u16, index, false);
                    b.get(object, class as u16, index)
                }
            };
            Some(b.fit(value, ty?))
        });
        self.or_none(value)
    }

    /// The object whose attribute or method is needed. A test may have said which class it
    /// has, and other code may have put something else in its place since then.
    pub fn owner(&mut self, id: ExprId, name: Sym, why: &str) -> Val {
        let text = format!("'NoneType' object has no attribute '{}'{why}", self.program.tree.symbols.name(name));
        let object = self.sure(id, Failure::NoneAttribute, &text);
        let checked = self.program.checked;
        if let Ty::Class(class) = checked.ty(id)
            && let Some(Ty::Class(declared)) = self.declared(id).map(|ty| checked.known.sure(ty))
            && declared != class
        {
            let holds = self.is_instance(object, declared, &[class]);
            self.check(holds, Failure::OtherClass);
        }
        object
    }

    /// The type of a place that other code can change after a test of it.
    pub fn declared(&self, id: ExprId) -> Option<Ty> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        match tree[id] {
            Expr::Name(sym) => self.outer(sym).or_else(|| checked.of_a_kind.get(&id).copied()),
            Expr::Item { object, index } => {
                let known = &checked.known;
                let ty = match known.sure(checked.ty(object)) {
                    dict @ Ty::Dict(_) => {
                        let key = if let Expr::Str(text) = tree[index] { Some(text) } else { None };
                        known.item_with(dict, key.map(|text| &tree.texts[text as usize][..]))
                    }
                    list @ Ty::List(_) if !checked.is_slice(tree, index) => known.item(list),
                    Ty::Union(_) => checked.of_a_kind.get(&id).copied(),
                    tuple => {
                        let (parts, at) = (known.parts(tuple)?, tree.literal_int(index)?);
                        parts.get(if at < 0 { at + parts.len() as i64 } else { at } as usize).copied()
                    }
                };
                // Nobody can say more about the others.
                ty.filter(|ty| matches!(ty, Ty::Maybe(_) | Ty::Union(_) | Ty::Class(_)))
            }
            Expr::Attribute { object, name } => {
                let (Ty::Class(class) | Ty::Type(class) | Ty::ClassOf(class)) = checked.known.sure(checked.ty(object))
                else {
                    return None;
                };
                let class = &checked.known.classes[class as usize];
                match class.member(name)? {
                    Member::Field(index) => class.fields[index as usize].ty,
                    Member::Method(function) => checked.signatures[function as usize].returns,
                    Member::Shared(variable) => checked.module[variable as usize].ty,
                }
            }
            _ => None,
        }
    }

    /// Where an attribute of the value that is being made right now is, if `object` is that.
    fn made_slot(&self, object: ExprId, index: u32) -> Option<u32> {
        let (made, tree) = (self.scope.made?, self.program.tree);
        let itself = tree.params(&tree.functions[self.scope.function as usize])[0].name.sym;
        matches!(tree[object], Expr::Name(name) if name == itself).then_some(made + index)
    }

    pub fn field_type(&self, shape: Shape, index: u32) -> Type {
        self.program.field_type(shape, index)
    }

    pub fn get(&mut self, object: Val, class: u16, index: u32) -> Val {
        if let Type::Value(_) = self.f.ty(object) {
            return self.field(object, index);
        }
        if let Some((shape, index)) = self.settled(object, class, index) {
            return self.get_part(object, shape, index);
        }
        let shape = self.program.shape_of_class(class);
        if self.program.forms.is_nothing(Type::Ref(shape), index) {
            return self.nothing();
        }
        let place = self.program.place_in(class, index);
        let ty = self.field_type(shape, index);
        let get = |b: &mut Self, at: u32| Some(b.emit(Op::Get(object, at), ty));
        self.by_class(class, object, place, get).expect("it has a value")
    }

    /// If all objects that can be here have an attribute at the same place, the shape of one of
    /// them, and its number there.
    fn settled(&self, object: Val, class: u16, index: u32) -> Option<(Shape, u32)> {
        let known = &self.program.checked.known;
        if !known.is_spread(class) {
            return Some((self.program.shape_of_class(class), index));
        }
        if self.program.is_union(class) {
            return None;
        }
        let all = self.shapes_of(class, object).into_iter();
        let mut all = all.map(|shape| (Shape(shape), known.field_in(class, index, self.program.class_of_shape(shape))));
        let what = |(shape, index): (Shape, u32)| self.what_field(shape, index);
        let first = all.next()?;
        all.all(|other| what(other) == what(first)).then_some(first)
    }

    /// Sets an attribute of an object of a class. If this isn't the `first` time, the object that
    /// was there before has one owner less.
    pub fn set_field(&mut self, object: Val, class: u16, index: u32, value: Val, first: bool) {
        if let Some((shape, index)) = self.settled(object, class, index) {
            return self.set_part(object, shape, index, value, first);
        }
        let ty = self.field_type(self.program.shape_of_class(class), index);
        let value = self.fit(value, ty);
        let old = (self.holds_objects(ty) && !first).then(|| self.get(object, class, index));
        let place = self.program.place_in(class, index);
        self.by_class(class, object, place, |b, at| {
            b.emit(Op::Set(object, at, value), Type::Nothing);
            None
        });
        self.forget_field(object, class, index);
        if let Some(old) = old {
            self.release(old);
        }
    }

    /// Forgets an attribute whose place depends on the class of the object.
    fn forget_field(&mut self, object: Val, class: u16, index: u32) {
        for (part, index) in self.program.checked.known.places_of(class, index) {
            let what = self.what_field(self.program.shape_of_class(part), index);
            self.forget(object, what);
        }
    }

    /// The same for any object on the heap.
    pub fn get_part(&mut self, object: Val, shape: Shape, index: u32) -> Val {
        if self.program.forms.is_nothing(Type::Ref(shape), index) {
            return self.nothing();
        }
        let what = self.what_field(shape, index);
        if let Some(value) = self.recall(object, what) {
            return value;
        }
        let value = self.emit(Op::Get(object, self.offset(shape, index)), self.field_type(shape, index));
        self.remember(object, what, value);
        value
    }

    /// An attribute, with the first class that has it. Another one can have something else
    /// at the same place.
    fn what_field(&self, shape: Shape, index: u32) -> What {
        let classes = &self.program.checked.known.classes;
        let has_it = |&c: &u16| classes[c as usize].fields.len() > index as usize;
        let class = Some(self.program.class_of_shape(shape.0)).filter(|&c| (c as usize) < classes.len());
        let first = std::iter::successors(class, |&c| classes[c as usize].base.filter(has_it)).last();
        What::Field { index, of: first.map_or(shape.0, |first| self.program.shape_of_class(first).0) }
    }

    pub fn offset(&self, shape: Shape, index: u32) -> u32 {
        self.program.offset(shape, index)
    }

    /// Sets an attribute. If this isn't the `first` time, the object that was there before
    /// has one owner less.
    pub fn set_part(&mut self, object: Val, shape: Shape, index: u32, value: Val, first: bool) {
        let ty = self.field_type(shape, index);
        let (is_ref, value) = (self.holds_objects(ty), self.fit(value, ty));
        let has_old = is_ref && !first && !self.program.forms.is_nothing(Type::Ref(shape), index);
        let old = has_old.then(|| self.get_part(object, shape, index));
        self.emit(Op::Set(object, self.offset(shape, index), value), Type::Nothing);
        let what = self.what_field(shape, index);
        self.forget(object, what);
        if !is_ref {
            // An object is read again instead, because then it is on loan.
            self.remember(object, what, value);
        }
        if let Some(old) = old {
            self.release(old);
        }
    }

    /// `object.name = value`, with a value that was computed before.
    pub fn put_attribute(&mut self, place: ExprId, value: Val) {
        let tree = self.program.tree;
        let Expr::Attribute { object, name } = tree[place] else { unreachable!("this is an attribute") };
        if let Some(&function) = self.program.checked.sets.get(&place) {
            let object = self.owner(object, name, NO_PLACE);
            self.call_function(function, &[object, value]);
            return;
        }
        let class = self.class_of(object);
        let index = match self.member(class, name) {
            Member::Field(index) => index,
            Member::Shared(_) => {
                let owner = self.owner_class(object).expect("objects would have it themselves");
                return self.write_owner(owner, name, value);
            }
            Member::Method(_) => {
                let setter = tree.setter(name).expect("the checker found it");
                let object = self.owner(object, name, NO_PLACE);
                self.dispatch(class, setter, object, &[Some(value)]);
                return;
            }
        };
        if let Some(slot) = self.made_slot(object, index) {
            return self.make(slot, index, value);
        }
        let object = self.owner(object, name, NO_PLACE);
        let first = self.program.checked.first_sets.contains(&place);
        if !first {
            self.note_lack(object, class, index, false);
        }
        self.set_field(object, class, index, value, first);
        self.forget_arguments(class, index, object, place);
        self.note_order(place, object);
    }

    /// Sets an attribute of the value that is being made.
    fn make(&mut self, slot: u32, index: u32, value: Val) {
        let class = self.program.makes[self.scope.function as usize].expect("this function makes a value");
        let value = self.fit(value, self.field_type(self.program.shape_of_class(class), index));
        self.set(slot, value);
    }

    /// `object.name op= value`
    pub fn change_attribute(&mut self, place: ExprId, op: typhon_syntax::BinaryOp, right: ExprId) {
        let tree = self.program.tree;
        let Expr::Attribute { object, name } = tree[place] else { unreachable!("this is an attribute") };
        let class = self.class_of(object);
        let checked = self.program.checked;
        if [&checked.gets, &checked.sets, &checked.notes].into_iter().any(|all| all.contains_key(&place)) {
            return self.change_by_hook(place, op, right);
        }
        let member = self.member(class, name);
        if let Member::Method(_) = member {
            let setter = tree.setter(name).expect("the checker found it");
            let object = self.owner(object, name, "");
            let old = self.ask(class, name, object, &[]);
            let new = self.changed_value(old, place, op, right);
            self.dispatch(class, setter, object, &[Some(new)]);
            return;
        }
        let slot = if let Member::Field(index) = member { self.made_slot(object, index) } else { None };
        let of_class = if let Member::Shared(_) = member { self.owner_class(object) } else { None };
        let in_place = of_class.is_none_or(|owner| self.is_in_place(owner, name));
        let (old, owner) = match (member, slot) {
            (Member::Shared(_), _) => (self.read_owner(of_class.expect("it is a class"), name), None),
            (_, Some(slot)) => (self.vars[slot as usize], None),
            (Member::Field(index), None) => {
                let object = self.owner(object, name, "");
                self.at(tree.span(place), |b| b.need_attribute(object, class, index, false));
                let old = self.get(object, class, index);
                if self.was_tested(place) {
                    self.not_none(old, Failure::NoneAgain, "");
                }
                (old, Some(object))
            }
            (Member::Method(_), None) => unreachable!("seen above"),
        };
        // What the test before said doesn't go for the new value.
        let whole = self.f.ty(old);
        let old = self.as_known(place, old);
        let set = |b: &mut Self, new: Val| match (member, slot) {
            (Member::Shared(_), _) => b.write_owner(of_class.expect("it is a class"), name, new),
            (Member::Field(index), Some(slot)) => b.make(slot, index, new),
            (Member::Field(index), None) => {
                b.gets_own(owner.expect("found above"), class, index);
                b.set_field(owner.expect("found above"), class, index, new, false);
            }
            (Member::Method(_), _) => unreachable!("a method is no attribute"),
        };
        if let Some(new) = self.change_specially(old, place, right) {
            return set(self, new);
        }
        if self.changes_itself(old) {
            self.change_object(op, old, right);
            if !in_place || self.runs_code(right) {
                set(self, old);
            }
            return;
        }
        let (new, is_empty) = match self.is_text(old) && slot.is_none() && in_place {
            true => self.grow(old, right, op),
            false => (self.operator(op, old, right, whole), false),
        };
        match (member, slot) {
            (Member::Shared(variable), _) if is_empty => _ = self.emit(Op::Store(variable, new), Type::Nothing),
            (Member::Shared(_), _) => self.write_owner(of_class.expect("it is a class"), name, new),
            (Member::Field(index), Some(slot)) => self.make(slot, index, new),
            (Member::Field(index), None) => {
                let object = owner.expect("found above");
                self.gets_own(object, class, index);
                self.set_field(object, class, index, new, is_empty);
            }
            (Member::Method(_), None) => unreachable!("the checker doesn't allow that"),
            (Member::Method(_), Some(_)) => unreachable!("a method is no attribute"),
        }
    }

    /// The value of a module variable that always has the same one. It looks like all that would fit,
    /// because who reads it expects that.
    pub fn constant_of(&mut self, number: u32) -> Option<Val> {
        let value = self.program.constants[number as usize]?;
        let value = self.constant(value);
        Some(self.fit(value, self.program.whole.globals[number as usize]))
    }

    pub fn read_global(&mut self, number: u32) -> Val {
        if let Some(value) = self.constant_of(number) {
            return value;
        }
        if self.program.checked.module[number as usize].shared || self.scope.function != self.program.module() {
            return self.emit(Op::Load(number), self.program.whole.globals[number as usize]);
        }
        self.vars[number as usize]
    }

    pub fn write_global(&mut self, number: u32, value: Val) {
        let ty = self.program.whole.globals[number as usize];
        let value = self.fit(value, ty);
        let old = self.holds_objects(ty).then(|| self.emit(Op::Load(number), ty));
        self.emit(Op::Store(number, value), Type::Nothing);
        if let Some(old) = old {
            self.release(old);
        }
    }

    /// The shapes of objects that a value of a class can be.
    pub fn shapes_of(&self, class: u16, object: Val) -> Vec<u16> {
        let all = match self.f.ty(object) {
            // It is a class itself, which doesn't need any objects.
            Type::Int => self.program.checked.known.family(class).map(|c| self.program.shape_of_class(c).0).collect(),
            _ => self.program.made(class).collect(),
        };
        let mut shapes = self.possible(object, all);
        // Code that never runs can expect something else than what was made right here.
        let known = &self.program.checked.known;
        let is_below = |shape: u16| self.program.class_with(Shape(shape)).is_some_and(|c| known.is_below(c, class));
        shapes.retain(|&shape| is_below(shape));
        shapes
    }

    /// The ones of some shapes that a value can have, as far as this place knows.
    pub fn possible(&self, object: Val, mut shapes: Vec<u16>) -> Vec<u16> {
        match self.f.op(object) {
            // It was made right here.
            Op::Runtime(Routine::New | Routine::NewError, args)
                if let Op::Int(shape) = self.f.op(self.f.list(args)[0]) =>
            {
                return vec![shape as u16];
            }
            Op::Whole(shape) => return vec![shape.0],
            Op::Int(shape) => return vec![shape as u16],
            _ => {}
        }
        for (_, known) in self.selves.iter().filter(|(value, _)| *value == object) {
            let mut among = Set::default();
            known.iter().for_each(|&shape| among.insert(shape.into()));
            shapes.retain(|&shape| among.has(shape.into()));
        }
        // An object that is used as a function is still what it was before.
        if let (Op::Group(same), Type::Ref(_)) = (self.f.op(object), self.f.ty(object)) {
            let before = self.f.list(same)[0];
            if let Type::Ref(shape) = self.f.ty(before)
                && let Some(class) = self.program.class_with(shape)
            {
                let known = &self.program.checked.known;
                shapes.retain(|&shape| known.is_below(self.program.class_of_shape(shape), class));
            }
            return self.possible(before, shapes);
        }
        shapes.sort_unstable();
        shapes
    }

    /// The number of the shape that an object says it has.
    pub fn shape(&mut self, object: Val) -> Val {
        if self.f.ty(object) == Type::Int {
            return object;
        }
        let header = self.emit(Op::Get(object, 0), Type::Int);
        let shift = self.int(SHAPE);
        self.emit(Op::Binary(Binary::Shr, header, shift), Type::Int)
    }

    /// Does what `of` says for the class of an object. Each different answer only gets one
    /// piece of code.
    pub fn by_class(
        &mut self,
        class: u16,
        object: Val,
        of: impl Fn(u16) -> u32,
        mut each: impl FnMut(&mut Self, u32) -> Option<Val>,
    ) -> Option<Val> {
        let shapes = if let Type::Value(_) = self.f.ty(object) { vec![] } else { self.shapes_of(class, object) };
        if shapes.is_empty() {
            // Either there is only one, or no object like this will ever exist.
            return each(self, of(class));
        }
        self.by_shape(object, &shapes, &of, each)
    }

    /// The same for an object that has one of these shapes.
    pub fn by_shape(
        &mut self,
        object: Val,
        shapes: &[u16],
        of: &impl Fn(u16) -> u32,
        mut each: impl FnMut(&mut Self, u32) -> Option<Val>,
    ) -> Option<Val> {
        // Each answer has the shapes that lead to it.
        let mut answers: Vec<(u32, Vec<u16>)> = vec![];
        let mut known = HashMap::new();
        let mut stretches: Vec<Stretch> = vec![];
        for &shape in shapes {
            let answer = of(self.program.class_of_shape(shape));
            let index = *known.entry(answer).or_insert_with(|| {
                answers.push((answer, vec![]));
                answers.len() - 1
            });
            answers[index].1.push(shape);
            match stretches.last_mut() {
                Some(last) if last.2 == index => last.1 = shape,
                _ => stretches.push((shape, shape, index)),
            }
        }
        if let [(answer, _)] = answers[..] {
            return each(self, answer);
        }
        let (shape, count) = (self.shape(object), answers.len());
        let blocks: Vec<Block> = answers.iter().map(|_| self.new_block()).collect();
        self.search(shape, &stretches, &blocks);
        let mut ends = vec![];
        // Each class gets the same share of the room for code in place of calls.
        let (before, all) = (self.scope.room, self.room());
        for (index, ((answer, here), &block)) in answers.into_iter().zip(&blocks).enumerate() {
            let size = self.f.ops.len();
            self.scope.room = Some(size + all.saturating_sub(size) / (count - index));
            self.start(block);
            self.selves.push((object, here));
            let value = each(self, answer);
            self.selves.pop();
            match self.reachable {
                true => ends.push((self.block, value)),
                false => self.end(End::Never),
            }
        }
        self.scope.room = before;
        self.join_ends(ends)
    }

    /// Continues where several paths meet, which all have a value or all have none. If there is no
    /// path at all, nothing after this ever runs.
    pub fn join_ends(&mut self, ends: Vec<(Block, Option<Val>)>) -> Option<Val> {
        if ends.is_empty() {
            let dead = self.new_block();
            self.start_dead(dead);
            self.reachable = false;
            return None;
        }
        let values: Vec<(Block, Val)> = ends.iter().filter_map(|e| Some((e.0, e.1?))).collect();
        if values.len() == ends.len() {
            return Some(self.meet_with_value(&values));
        }
        self.meet_without_value(ends.iter().map(|e| e.0));
        None
    }

    /// Goes to the block for a shape, in as few steps as possible.
    pub fn search(&mut self, shape: Val, stretches: &[Stretch], blocks: &[Block]) {
        if let [(.., index)] = stretches {
            return self.end(End::Jump(self.target(blocks[*index])));
        }
        let (low, high) = stretches.split_at(stretches.len() / 2);
        let limit = self.int(high[0].0.into());
        let is_low = self.compare_ints(Order::Lt, shape, limit);
        let next = |b: &mut Self, part: &[Stretch]| match part {
            [(.., index)] => (blocks[*index], false),
            _ => (b.new_block(), true),
        };
        let (yes, no) = (next(self, low), next(self, high));
        self.end(End::Branch(is_low, self.target(yes.0), self.target(no.0)));
        for ((block, is_open), part) in [(yes, low), (no, high)] {
            if is_open {
                self.start(block);
                self.search(shape, part, blocks);
            }
        }
    }

    /// Whether an object is one of some classes, or of a class below one of them.
    pub fn is_instance(&mut self, object: Val, declared: u16, classes: &[u16]) -> Val {
        let shapes = if let Type::Value(_) = self.f.ty(object) {
            vec![self.program.shape_of_class(declared).0]
        } else {
            self.shapes_of(declared, object)
        };
        self.is_among(object, shapes, classes)
    }

    /// Whether a function with one of these shapes is an object of one of the classes, which has a
    /// `__call__` then.
    pub fn is_called(&mut self, function: Val, shapes: Vec<u16>, wanted: &[Ty]) -> Val {
        let classes: Vec<u16> =
            wanted.iter().filter_map(|&ty| if let Ty::Type(class) = ty { Some(class) } else { None }).collect();
        if shapes.is_empty() {
            // Nothing ever gets here.
            return self.constant(Constant::Bool(false));
        }
        self.is_among(function, shapes, &classes)
    }

    fn is_among(&mut self, object: Val, shapes: Vec<u16>, classes: &[u16]) -> Val {
        let known = &self.program.checked.known;
        let is_wanted = |shape: u16| classes.iter().any(|&c| known.is_below(self.program.class_of_shape(shape), c));
        // Stretches of shapes that all are wanted, or all aren't.
        let mut stretches: Vec<(u16, u16, bool)> = vec![];
        for shape in shapes {
            match stretches.last_mut() {
                Some(last) if last.2 == is_wanted(shape) => last.1 = shape,
                _ => stretches.push((shape, shape, is_wanted(shape))),
            }
        }
        let count = |is: bool| stretches.iter().filter(|s| s.2 == is).count();
        if count(false) == 0 || count(true) == 0 {
            return self.constant(Constant::Bool(count(false) == 0));
        }
        // Looking for what is there less often takes fewer steps.
        let is = count(true) <= count(false);
        let ends = (stretches[0].0, stretches[stretches.len() - 1].1);
        let shape = self.shape(object);
        let mut found = None;
        for &(low, high, _) in stretches.iter().filter(|s| s.2 == is) {
            let [low_limit, high_limit] = [low, high].map(|v| self.int(v.into()));
            let here = if low == high {
                self.compare_ints(Order::Eq, shape, low_limit)
            } else if low == ends.0 {
                self.compare_ints(Order::Le, shape, high_limit)
            } else if high == ends.1 {
                self.compare_ints(Order::Ge, shape, low_limit)
            } else {
                let (from, to) =
                    (self.compare_ints(Order::Ge, shape, low_limit), self.compare_ints(Order::Le, shape, high_limit));
                self.emit(Op::Binary(Binary::And, from, to), Type::Bool)
            };
            found = Some(found.map_or(here, |all| self.emit(Op::Binary(Binary::Or, all, here), Type::Bool)));
        }
        let found = found.expect("there is at least one");
        if is { found } else { self.emit(Op::Unary(Unary::Not, found), Type::Bool) }
    }

    /// `isinstance(value, classes)`
    pub fn instance_test(&mut self, args: &[Arg]) -> Val {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let all = match tree[args[1].value] {
            Expr::Tuple(items) => &tree.items[items.range()],
            _ => &[args[1].value],
        };
        if let Ty::ClassOf(class) = checked.ty(args[1].value) {
            return self.is_one_of(args[0].value, class, args[1].value);
        }
        let others = checked.asked_too.get(&args[1].value).into_iter().flatten().copied();
        let written = all.iter().flat_map(|&id| checked.known.with_built_in(checked.ty(id)));
        self.is_one_of_these(args[0].value, &written.chain(others).collect::<Vec<Ty>>())
    }

    /// Whether a value has one of these types.
    pub fn is_one_of_these(&mut self, id: ExprId, wanted: &[Ty]) -> Val {
        let checked = self.program.checked;
        let ty = checked.ty(id);
        let value = self.value(id);
        if self.is_union(value) {
            return self.union_test(value, ty, wanted);
        }
        let is_one = |ty: Ty, builtin| checked.known.is_built_in(ty, builtin);
        let is_built_in =
            wanted.iter().any(|&wanted| matches!(wanted, Ty::BuiltIn(b) if is_one(ty, b)) || wanted == ty);
        let declared = match checked.known.opened(checked.known.sure(ty)) {
            Ty::Class(declared) if !is_built_in => declared,
            Ty::Function(number) if !is_built_in && !matches!(ty, Ty::Maybe(_)) => {
                return self.is_called(value, self.takers(number, value), wanted);
            }
            _ => {
                return match ty {
                    Ty::Maybe(_) if is_built_in => self.is_none(value, false),
                    _ => self.constant(Constant::Bool(is_built_in)),
                };
            }
        };
        let classes = self.wanted_classes(declared, wanted, &is_one);
        let Ty::Maybe(_) = ty else { return self.is_instance(value, declared, &classes) };
        let is_there = self.is_none(value, false);
        let (yes, no) = (self.new_block(), self.new_block());
        self.end(End::Branch(is_there, self.target(yes), self.target(no)));
        self.start(yes);
        let object = self.fit(value, self.program.machine(Some(Ty::Class(declared))));
        let found = self.is_instance(object, declared, &classes);
        let found = (self.block, found);
        self.start(no);
        let nothing = self.constant(Constant::Bool(false));
        self.meet_with_value(&[found, (self.block, nothing)])
    }

    /// `Name(...)`
    pub fn construct(&mut self, id: ExprId, class: u16, args: &[Arg]) -> Val {
        let checked = self.program.checked;
        if checked.known.is_exception(class) {
            return self.new_exception(class, args);
        }
        let known = &checked.known.classes[class as usize];
        if let Some(new) = known.method(Sym::NEW) {
            return self.construct_by_new(id, class, new, args);
        }
        let init = checked.inits.get(&(id, class)).copied().or(known.init);
        let start = checked.starts.get(&(id, class)).copied();
        let (callee, taken) = self.taken_by(class, init);
        let values = self.arguments(callee, &taken, args);
        self.construct_with(class, (init, start), values)
    }

    /// Makes an object of a class, with the values that its `__init__` or its attributes get.
    /// The second one of the functions gives it what its class has as its base.
    fn construct_with(
        &mut self,
        class: u16,
        (init, start): (Option<u32>, Option<(u32, bool)>),
        mut values: Vec<Val>,
    ) -> Val {
        let known = &self.program.checked.known.classes[class as usize];
        if let Some(init) = init
            && self.program.makes[init as usize].is_some()
        {
            return self.call_function(init, &values).expect("it makes a value");
        }
        let post = known.method(Sym::POST_INIT).filter(|_| known.init.is_none() && known.taken.is_some());
        if known.init.is_none() {
            // What isn't a parameter has a default.
            for field in &known.fields[values.len()..] {
                let ty = self.program.machine(field.ty);
                values.push(match field.default {
                    Some(default) => self.value(default),
                    None => self.zero(ty),
                });
            }
        }
        let shape = self.program.shape_of_class(class);
        if let Type::Value(_) = self.program.machine(Some(Ty::Class(class))) {
            let value = self.group(shape, &values);
            if let Some(post) = post {
                self.call_function(post, &[value]);
            }
            return value;
        }
        let object = self.new_object(shape, self.program.machine(Some(Ty::Class(class))));
        let Some(init) = init else {
            for (index, value) in values.into_iter().enumerate() {
                self.set_part(object, shape, index as u32, value, true);
            }
            self.note_begin(class, object);
            self.note_complete(class, object);
            if let Some(post) = post {
                self.call_function(post, &[object]);
            }
            return object;
        };
        // If an exception leaves `__init__`, what is there so far goes away.
        let leaves = self.program.passes(init) || self.program.objects.raises(init);
        for (index, field) in (0..).zip(&known.fields) {
            let ty = self.field_type(shape, index);
            let is_empty =
                || leaves && self.holds_objects(ty) || self.program.objects.empty[class as usize].contains(&index);
            let first = match field.default {
                Some(default) => self.value(default),
                None if is_empty() => self.zero(ty),
                None => continue,
            };
            self.set_part(object, shape, index, first, true);
        }
        if let Some((start, takes_value)) = start {
            let tree = self.program.tree;
            let params = tree.params(&tree.functions[start as usize]).get(1..).unwrap_or_default();
            let mut all = vec![object];
            if takes_value {
                all.push(values[0]);
            }
            all.extend(self.arguments(Callee::Function(start), &params[takes_value as usize..], &[]));
            self.call_function(start, &all);
        }
        values.insert(0, object);
        self.note_begin(class, object);
        self.call_function(init, &values);
        self.note_complete(class, object);
        object
    }

    /// From here on, the `__del__` of a new object runs before it goes away.
    pub(crate) fn note_begin(&mut self, class: u16, object: Val) {
        self.note_if_ending(class, object, Routine::Begins);
    }

    /// Its `__init__` is over.
    pub(crate) fn note_complete(&mut self, class: u16, object: Val) {
        self.note_if_ending(class, object, Routine::Completes);
    }

    fn note_if_ending(&mut self, class: u16, object: Val, routine: Routine) {
        if self.program.checked.known.ends(class) {
            self.routine(routine, &[object], Type::Nothing);
        }
    }

    /// `replace(object, name=value)`
    fn replaced(&mut self, class: u16, object: ExprId, args: &[Arg]) -> Val {
        let object = self.value(object);
        let known = &self.program.checked.known.classes[class as usize];
        let shape = self.program.shape_of_class(class);
        let tree = self.program.tree;
        let field = |name: Sym| known.fields.iter().position(|f| f.name.sym == name).map(|at| at as u32);
        // What makes an object takes these attributes, and each `InitVar`, which is none.
        let taken: Vec<Param> = match known.init {
            Some(init) => tree.params(&tree.functions[init as usize])[1..].to_vec(),
            None => known.fields[..known.taken.unwrap_or(0) as usize].iter().map(|f| f.as_param()).collect(),
        };
        let mut values: Vec<Option<Val>> = vec![None; taken.len()];
        for arg in args {
            let name = arg.name.expect("the checker wants names").sym;
            let place = taken.iter().position(|taken| taken.name.sym == name).expect("the checker found it");
            let value = self.value(arg.value);
            let ty = match field(name) {
                Some(field) => self.field_type(shape, field),
                None => self.program.type_of_param(&taken[place]),
            };
            values[place] = Some(self.fit(value, ty));
        }
        let get = |(value, param): (Option<Val>, &Param)| match (value, field(param.name.sym)) {
            (Some(value), _) => value,
            (None, Some(field)) => self.get(object, class, field),
            (None, None) => {
                let default = self.value(param.default.expect("the checker asks for the others"));
                self.fit(default, self.program.type_of_param(param))
            }
        };
        let values: Vec<Val> = values.into_iter().zip(&taken).map(get).collect();
        // The new one has the class of the old one.
        let ty = self.program.machine(Some(Ty::Class(class)));
        let made = self.by_class(class, object, u32::from, |b, class| {
            let init = b.program.checked.known.classes[class as usize].init;
            let made = b.construct_with(class as u16, (init, None), values.clone());
            Some(b.fit(made, ty))
        });
        made.expect("every path makes one")
    }

    /// `super().__init__(...)`, where `object` is the one that is being made.
    fn init_of_base(&mut self, id: ExprId, base: Option<u16>, object: Val, args: &[Arg]) {
        let tree = self.program.tree;
        let known = &self.program.checked.known;
        let takes_nothing = |base: u16| {
            let base = &known.classes[base as usize];
            base.init.is_none() && base.taken.is_none()
        };
        let options = args.iter().find(|arg| arg.name.is_some_and(|name| name.sym == Sym::OTHERS));
        if let Some(options) = options.filter(|_| base.is_none_or(takes_nothing)) {
            let map = self.list_value(options.value);
            let (count, none) = (self.part(Part::Used, map), self.int(0));
            let holds = self.compare_ints(Order::Eq, count, none);
            let text = "object.__init__() takes exactly one argument (the instance to initialize)";
            let text = self.text(text.into());
            self.emit(Op::Check(holds, Failure::WrongNames, Some(text)), Type::Nothing);
        }
        let Some(base) = base.filter(|&base| !self.program.checked.known.is_fixed(base)) else { return };
        if self.program.checked.known.takes_anything(base) {
            return self.init_exception(base, object, args);
        }
        let known = &self.program.checked.known.classes[base as usize];
        if self.program.checked.sees_group.has(id.index() as u32) {
            args.iter().for_each(|arg| _ = self.side(arg.value));
            return;
        }
        if let Some(init) = self.program.checked.inits.get(&(id, base)).copied().or(known.init) {
            let params = tree.params(&tree.functions[init as usize]);
            let mut values = self.arguments(Callee::Function(init), params.get(1..).unwrap_or_default(), args);
            values.insert(0, object);
            self.call_function(init, &values);
            return;
        }
        let Some(count) = known.taken else { return };
        let params: Vec<Param> = known.fields[..count as usize].iter().map(|f| f.as_param()).collect();
        let values = self.arguments(Callee::Init(base), &params, args);
        for (index, value) in values.into_iter().enumerate() {
            // The object got the defaults before.
            let first = known.fields[index].default.is_none();
            self.set_part(object, self.program.shape_of_class(base), index as u32, value, first);
        }
        if let Some(post) = known.method(Sym::POST_INIT) {
            self.call_function(post, &[object]);
        }
    }

    /// Calls the method that the class of an object has, with arguments by their position.
    pub fn dispatch(&mut self, class: u16, name: Sym, object: Val, given: &[Option<Val>]) -> Option<Val> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let first = checked.known.classes[class as usize].method(name).expect("the checker found it");
        let returns = self.program.whole.signatures[self.declining(class, name).unwrap_or(first) as usize].returns;
        let of = |c: u16| {
            let alike = checked.alike.get(&(c, first)).copied();
            alike.or(checked.known.classes[c as usize].method(name)).expect("classes below have it too")
        };
        self.by_class(class, object, of, |b, function| {
            let code = &tree.functions[function as usize];
            if code.remarks.is_abstract {
                // No class without this method has objects.
                b.f.is_unused |=
                    checked.known.family(class).all(|c| tree.functions[of(c) as usize].remarks.is_abstract);
                return b.never(returns);
            }
            let values = b.complete(function, class, object, given);
            match (b.call_function(function, &values), returns) {
                (Some(value), Some(returns)) => Some(b.fit(value, returns)),
                // This one always returns `None`, where others can have something else.
                (None, Some(returns)) if b.reachable => Some(b.zero(returns)),
                (value, _) => value,
            }
        })
    }

    /// `object.name(...)` for an object of a class, a class or `super()`.
    pub fn own_method(&mut self, id: ExprId, object: ExprId, name: Sym, args: &[Arg]) -> Option<Val> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let (class, is_object) = match checked.ty(object) {
            Ty::Type(class) | Ty::ClassOf(class) if name == Sym::NEW => return self.make_empty(Some(class), args),
            Ty::Super(class) => {
                let base = checked.known.classes[class as usize].base;
                if name == Sym::NEW {
                    return self.make_empty(base, args);
                }
                let itself = self.behind_super(object);
                if name == Sym::DUNDER_INIT {
                    self.init_of_base(id, base, itself, args);
                    return None;
                }
                let function = checked.known.classes[base.expect("the checker found it") as usize].method(name);
                let function = function.expect("the checker found this method");
                let value = self.call_directly(function, Some(itself), args);
                return self.of_own_class(function, class, value);
            }
            Ty::Type(class) if name == Sym::DUNDER_INIT => {
                let itself = self.vars[self.scope.base as usize];
                self.init_of_base(id, Some(class), itself, &args[1..]);
                return None;
            }
            Ty::Type(class) => (class, false),
            _ => (self.class_of(object), true),
        };
        if is_object && checked.known.classes[class as usize].replaces(name) {
            return Some(self.replaced(class, object, args));
        }
        let Member::Method(function) = self.member(class, name) else {
            // It is an attribute that has a function.
            let value = self.attribute(object, name);
            let declared = checked.known.classes[class as usize].fields.iter().find(|field| field.name.sym == name);
            let can_be_none = declared.is_none_or(|field| matches!(field.ty, Some(Ty::Maybe(_))));
            if can_be_none && !matches!(checked.called[&id], Ty::Maybe(_)) {
                self.not_none(value, Failure::NoneItems, "'NoneType' object is not callable");
            }
            return self.call_value(id, value, args);
        };
        let code = &tree.functions[function as usize];
        if is_object && code.kind == MethodKind::Property {
            let value = self.attribute(object, name);
            return self.call_value(id, value, args);
        }
        if !is_object {
            let itself = self.class_of_method(function, class);
            let value = self.call_directly(function, itself, args);
            return self.of_own_class(function, class, value);
        }
        let object = match checked.ty(object) {
            Ty::ClassOf(_) => self.class_value(object),
            _ => self.at(checked.members.get(&id).copied().unwrap_or(tree.span(id)), |b| b.owner(object, name, "")),
        };
        let skip = (code.kind != MethodKind::Static) as usize;
        let given = self.given(Callee::Function(function), &tree.params(code)[skip..], args);
        let value = self.dispatch(class, name, object, &given);
        self.options = None;
        self.of_own_class(function, class, value)
    }

    /// What `super()` calls the methods of its base with.
    pub fn behind_super(&mut self, object: ExprId) -> Val {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let Expr::Call { args, .. } = tree[object] else { unreachable!("the checker found a call") };
        let Some(&Arg { value, .. }) = tree.args[args.range()].get(1) else {
            return self.vars[self.scope.base as usize];
        };
        match checked.ty(value) {
            Ty::Type(class) => self.int(self.program.shape_of_class(class).0.into()),
            Ty::ClassOf(_) => self.class_value(value),
            _ => self.value(value),
        }
    }

    /// All that a method gets, with the defaults of what isn't given.
    pub fn complete(&mut self, function: u32, class: u16, object: Val, given: &[Option<Val>]) -> Vec<Val> {
        let tree = self.program.tree;
        let code = &tree.functions[function as usize];
        let mut values = if Types::takes_object(tree, function) { vec![object] } else { vec![] };
        if self.program.picks[function as usize] {
            values.push(self.picked(object, class));
        }
        let skip = (code.class.is_some() && code.kind != MethodKind::Static) as usize;
        let options = self.options;
        self.names_fit(Callee::Function(function), &tree.params(code)[skip..], given, None);
        let params = &tree.params(code)[skip..];
        for (position, param) in params.iter().enumerate() {
            values.push(match given.get(position).copied().flatten() {
                Some(value) => value,
                None => {
                    let default = self.default_of(function, object, param);
                    self.left_out(params, position, given.last().copied().flatten(), default)
                }
            });
        }
        // Each class that the object can have has a function of its own.
        self.options = options;
        values
    }

    /// Calls a method that doesn't depend on the class of an object.
    pub(crate) fn call_directly(&mut self, function: u32, object: Option<Val>, args: &[Arg]) -> Option<Val> {
        let values = self.arguments_with(function, object, args);
        self.call_function(function, &values)
    }

    /// `object.name(...)`
    pub fn method(&mut self, id: ExprId, name: Sym, args: Range) -> Option<Val> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let (object, args) = tree.args[args.range()].split_first().expect("the object comes first");
        let (object, ty) = (object.value, checked.ty(object.value));
        if name == Sym::NEW && ty == Ty::Unknown {
            // It is `object` itself.
            return self.make_empty(None, args);
        }
        if checked.by_class.contains_key(&id) {
            return Some(self.of_its_class(id, object, name, args));
        }
        if name == Sym::ENTER && matches!(tree[object], Expr::Name(name) if checked.managers.contains_key(&name)) {
            // The variable has what the generator gave.
            return Some(self.value(object));
        }
        match ty {
            Ty::Class(_) | Ty::Type(_) | Ty::ClassOf(_) | Ty::Super(_) => {
                let value = self.own_method(id, object, name, args)?;
                let wanted = self.program.ty(id);
                if checked.wanted.contains(&id) {
                    let is_there = self.is_none(value, false);
                    self.is_wanted(is_there);
                    return Some(self.fit(value, wanted));
                }
                if name.is_operator() && self.f.ty(value) != wanted {
                    // Nothing is left to try for a call by name.
                    let holds = self.is_none(value, false);
                    match wanted {
                        Type::Bool => {
                            let text = self.text("NotImplemented should not be used in a boolean context".to_string());
                            self.emit(Op::Check(holds, Failure::WrongType, Some(text)), Type::Nothing);
                        }
                        _ => self.check(holds, Failure::NoOperator),
                    }
                    return Some(self.fit(value, wanted));
                }
                return Some(value);
            }
            _ => {}
        }
        let name = tree.symbols.name(name);
        let text = format!("'NoneType' object has no attribute '{name}'");
        let place = checked.members.get(&id).copied().unwrap_or(tree.span(id));
        let object = self.at(place, |b| b.sure(object, Failure::NoneAttribute, &text));
        let known = "the checker knows this method";
        match ty {
            Ty::Str => Some(self.text_method(id, name, object, args)),
            Ty::Int | Ty::Bool | Ty::Float => Some(self.number_method(name, object)),
            Ty::Dict(_) => self.dict_method(id, typhon_check::DictMethod::named(name).expect(known), object, args),
            Ty::Set(_) => self.set_method(typhon_check::SetMethod::named(name).expect(known), object, args),
            Ty::Union(_) => {
                // Only the library does that, and only `append`.
                let item = self.side(args[0].value);
                self.append_to_each(object, ty, item);
                None
            }
            _ => self.list_method(id, typhon_check::ListMethod::named(name).expect(known), object, args),
        }
    }

    /// `number.real` is the number itself, and `number.numerator` too.
    fn part_of_number(&mut self, object: ExprId, name: Sym) -> Val {
        let number = self.value(object);
        let is_float = self.f.ty(number) == Type::Float;
        match self.program.tree.symbols.name(name) {
            "imag" if is_float => self.constant(Constant::Float(0.0)),
            "imag" => self.constant(Constant::Int(0)),
            "denominator" => self.constant(Constant::Int(1)),
            _ if is_float => number,
            _ => self.widen(number),
        }
    }

    fn number_method(&mut self, name: &str, number: Val) -> Val {
        match (name, self.f.ty(number)) {
            ("is_integer", Type::Float) => {
                // Only a finite number has no distance to itself.
                let (floor, distance) = (
                    self.emit(Op::Unary(Unary::Floor, number), Type::Float),
                    self.emit(Op::Binary(Binary::Sub, number, number), Type::Float),
                );
                let zero = self.constant(Constant::Float(0.0));
                let is_whole = self.emit(Op::Compare(Order::Eq, floor, number), Type::Bool);
                let is_finite = self.emit(Op::Compare(Order::Eq, distance, zero), Type::Bool);
                self.emit(Op::Binary(Binary::And, is_whole, is_finite), Type::Bool)
            }
            ("is_integer", _) => self.constant(Constant::Bool(true)),
            _ => {
                let op = if name == "bit_length" { Unary::BitLength } else { Unary::BitCount };
                let number = self.widen(number);
                self.emit(Op::Unary(op, number), Type::Int)
            }
        }
    }
}

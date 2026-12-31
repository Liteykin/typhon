//! Operators and built-in functions that call methods with special names.

use crate::Constant;
use crate::build::Builder;
use crate::text::Piece;
use typhon_base::Source;
use typhon_check::{Helper, Place, Special, Ty, Types};
use typhon_ir::*;
use typhon_syntax::{CompareOp, ExprId, Sym};

/// The methods that say how to show an object, for `str` and for `repr`.
#[derive(Clone, Copy)]
pub struct Own {
    pub value: Val,
    pub ty: Ty,
    pub is_repr: bool,
}

/// The question to one of two objects whether both are equal, or aren't if that is the name.
#[derive(Clone, Copy)]
struct Question {
    name: Sym,
    sides: [(Val, u16); 2],
    next: usize,
}

/// The method that a class has for `==`, or for `!=`.
fn equality_of(known: &Types, name: Sym) -> impl Fn(u16) -> u32 {
    move |class| {
        let class = &known.classes[class as usize];
        class.method(name).or_else(|| class.method(Sym::EQ)).unwrap_or(u32::MAX)
    }
}

impl Builder<'_, '_, '_> {
    /// The value of whichever path a test takes.
    pub fn either(&mut self, test: Val, yes: impl FnOnce(&mut Self) -> Val, no: impl FnOnce(&mut Self) -> Val) -> Val {
        match self.f.op(test) {
            Op::Bool(true) => return yes(self),
            Op::Bool(false) => return no(self),
            _ => {}
        }
        let (first, second) = (self.new_block(), self.new_block());
        self.end(End::Branch(test, self.target(first), self.target(second)));
        self.start(first);
        let one = yes(self);
        let one = (self.block, one, self.reachable);
        self.start(second);
        let other = no(self);
        let ends = [one, (self.block, other, self.reachable)];
        let open: Vec<(Block, Val)> = ends.iter().filter(|e| e.2).map(|e| (e.0, e.1)).collect();
        if open.is_empty() {
            let dead = self.new_block();
            self.start_dead(dead);
            self.reachable = false;
            return other;
        }
        self.meet_with_value(&open)
    }

    /// The value of a method that is called with all of its arguments, which is `None` if it has none.
    pub fn ask(&mut self, class: u16, name: Sym, object: Val, args: &[Val]) -> Val {
        let args: Vec<Option<Val>> = args.iter().map(|&arg| Some(arg)).collect();
        let found = self.dispatch(class, name, object, &args);
        self.or_none(found)
    }

    /// What a path has as its text, which can be one already.
    pub fn text_of_path(&mut self, path: Val, ty: Ty) -> Val {
        match ty {
            Ty::Str => path,
            Ty::Class(class) => self.ask(class, Sym::FSPATH, path, &[]),
            _ => self.value_by_type(path, ty, &mut |b, found| {
                let (path, ty) = found.expect("`None` is no path");
                b.text_of_path(path, ty)
            }),
        }
    }

    /// The bytes in a buffer, which can be some already.
    pub fn bytes_of_buffer(&mut self, buffer: Val, ty: Ty, (wanted, bytes_given): (Ty, u32)) -> Val {
        // CPython asks for a view of everything that is only read.
        const FULL_READ_ONLY: i64 = 284;
        let form = self.program.machine(Some(wanted));
        match ty {
            _ if self.program.checked.known.has_bytes(ty) => self.fit(buffer, form),
            Ty::Class(class) => {
                let flags = self.constant(Constant::Int(FULL_READ_ONLY));
                let view = self.ask(class, Sym::BUFFER, buffer, &[flags]);
                let bytes = self.call_function(bytes_given, &[view]).expect("it returns bytes");
                self.fit(bytes, form)
            }
            _ => self.value_by_type(buffer, ty, &mut |b, found| {
                let (buffer, ty) = found.expect("`None` has no bytes");
                b.bytes_of_buffer(buffer, ty, (wanted, bytes_given))
            }),
        }
    }

    /// `left op right`, where one of them has a method for it. `sides` are the types of both.
    pub fn operate(&mut self, special: Special, left: Val, right: Val, sides: [Ty; 2]) -> Val {
        let is_equality = matches!(special.name, Sym::EQ | Sym::NE);
        let result = match is_equality {
            true if special.is_partial || self.program.meets_foreign(special.name, sides) => {
                self.partial_equality(special.name, (left, sides[0]), (right, sides[1]))
            }
            true => self.own_equality(special, (left, sides[0]), (right, sides[1])),
            false => self.in_turn(special, left, right),
        };
        self.let_go_of(&[left, right]);
        if special.is_not { self.not(result) } else { result }
    }

    /// `==`, where each side can be `None`.
    fn own_equality(&mut self, special: Special, (left, l): (Val, Ty), (right, r): (Val, Ty)) -> Val {
        let known = &self.program.checked.known;
        let sure = [l, r].map(|ty| self.program.machine(Some(known.sure(ty))));
        let is_same = |b: &mut Self, is: bool| b.constant(Constant::Bool(is == (special.name == Sym::EQ)));
        if !matches!(l, Ty::Maybe(_)) {
            let there = |b: &mut Self| {
                let right = b.fit(right, sure[1]);
                b.in_turn(special, left, right)
            };
            if !matches!(r, Ty::Maybe(_)) {
                return there(self);
            }
            // The other side has no method if it is `None`.
            let test = self.is_none(right, false);
            let alone = match special.is_swapped {
                true => special.other.map(|(class, name)| Special::new(class, name)),
                false => Some(Special { other: None, ..special }),
            };
            return self.either(test, there, |b| match alone {
                Some(alone) => b.in_turn(alone, left, right),
                None => is_same(b, false),
            });
        }
        let test = self.is_none(left, false);
        self.either(
            test,
            |b| {
                let left = b.fit(left, sure[0]);
                b.own_equality(special, (left, known.sure(l)), (right, r))
            },
            |b| {
                let turned = match special.other {
                    Some((class, name)) => Some(Special { is_swapped: true, ..Special::new(class, name) }),
                    None => special.is_swapped.then_some(special),
                };
                let ask = |b: &mut Self| {
                    let Some(turned) = turned else { return is_same(b, false) };
                    let right = b.fit(right, sure[1]);
                    b.in_turn(turned, left, right)
                };
                if !matches!(r, Ty::Maybe(_)) {
                    return ask(b);
                }
                let test = b.is_none(right, true);
                b.either(test, |b| is_same(b, true), ask)
            },
        )
    }

    /// `==` or `!=` between objects of which only some have a method for it.
    pub fn partial_equality(&mut self, name: Sym, (left, l): (Val, Ty), (right, r): (Val, Ty)) -> Val {
        let sides = [(left, l), (right, r)];
        for (index, (value, ty)) in sides.into_iter().enumerate() {
            if let Ty::Maybe(_) = ty {
                let sure = self.program.checked.known.sure(ty);
                let test = self.is_none(value, false);
                return self.either(
                    test,
                    |b| {
                        let mut sides = sides;
                        sides[index] = (b.fit(value, b.program.machine(Some(sure))), sure);
                        b.partial_equality(name, sides[0], sides[1])
                    },
                    |b| b.is_like_none(name, sides[1 - index]),
                );
            }
        }
        let class = |ty: Ty| self.program.checked.known.class_number(ty).expect("only objects have methods");
        let (left, right) = ((left, class(l)), (right, class(r)));
        let test = self.is_first((right.1, right.0), (left.1, left.0), None);
        let ask = |b: &mut Self, sides| b.ask_who_can(Question { name, sides, next: 0 }, false);
        self.either(test, |b| ask(b, [right, left]), |b| ask(b, [left, right]))
    }

    /// Asks two objects whether they are equal, starting with one of them. Without an answer, it
    /// is the one that Python has for all objects.
    fn ask_who_can(&mut self, question: Question, was_asked: bool) -> Val {
        let Question { name, sides, next } = question;
        let Some(&(object, class)) = sides.get(next) else {
            let [left, right] = sides.map(|side| self.boxed(side.0));
            let equal = match was_asked {
                true => self.emit(Op::Compare(Order::Eq, left, right), Type::Bool),
                false => self.equal(left, right, true),
            };
            return self.answer_to(name, Sym::EQ, equal);
        };
        let known = &self.program.checked.known;
        let (other, of) = (sides[1 - next], equality_of(known, name));
        let class_of = |function: u32| self.program.tree.functions[function as usize].class;
        let is_plain = |function: u32| class_of(function).is_some_and(|c| known.classes[c as usize].plain().is_some());
        let answer = self.by_class(class, object, of, |b, function| {
            Some(match function {
                u32::MAX => b.ask_who_can(Question { next: next + 1, ..question }, was_asked),
                // It is equal to others that stand for the same, and only knows its own class.
                _ if is_plain(function) => {
                    let own = class_of(function).expect("only classes have those");
                    let is_own = b.is_instance(other.0, other.1, &[own as u16]);
                    let ask = |b: &mut Self| b.ask_one(question, function, other.0);
                    b.either(is_own, ask, |b| {
                        let is_like_it = |class: &u16| known.classes[*class as usize].plain().is_some();
                        let all: Vec<u16> = known.family(other.1).filter(is_like_it).collect();
                        if all.is_empty() {
                            return b.without_answer(question);
                        }
                        let stands = b.is_instance(other.0, other.1, &all);
                        let compare = |b: &mut Self| b.equal_plain(object, other.0);
                        let equal = b.either(stands, compare, |b| b.constant(Constant::Bool(false)));
                        let yes = |b: &mut Self| b.constant(Constant::Bool(name == Sym::EQ));
                        b.either(equal, yes, |b| b.without_answer(question))
                    })
                }
                _ => {
                    let takes = b.program.checked.signatures[function as usize].params[1];
                    if takes == Ty::Unknown || known.fits(Ty::Class(other.1), takes) {
                        return Some(b.ask_one(question, function, other.0));
                    }
                    let classes = |&function: &u32| {
                        let takes = b.program.checked.signatures[function as usize].params[1];
                        let all = known.choices(known.sure(takes)).into_iter().filter_map(|ty| known.class_number(ty));
                        all.map(|class| (function, class)).collect::<Vec<_>>()
                    };
                    let others = b.program.checked.equalities.get(&function).into_iter().flatten();
                    let all: Vec<(u32, u16)> = [&function].into_iter().chain(others).flat_map(classes).collect();
                    b.ask_if_it_takes(question, function, &all)
                }
            })
        });
        answer.expect("every path has an answer")
    }

    /// What the answer of a method means, which can be an `__eq__` for `!=`.
    fn answer_to(&mut self, name: Sym, own: Sym, answer: Val) -> Val {
        if name == own { answer } else { self.not(answer) }
    }

    fn without_answer(&mut self, question: Question) -> Val {
        self.ask_who_can(Question { next: question.next + 1, ..question }, true)
    }

    fn ask_one(&mut self, question: Question, function: u32, other: Val) -> Val {
        let Question { name, sides, next } = question;
        let mut classes = self.program.checked.known.classes.iter();
        let own = if classes.any(|c| c.method(Sym::NE) == Some(function)) { Sym::NE } else { Sym::EQ };
        let found = self.answer_of(function, sides[next], other);
        if !self.program.checked.declines.contains_key(&function) {
            let class = self.program.tree.functions[function as usize].class.expect("it is a method") as u16;
            let (object, declared) = sides[1 - next];
            // `None` has no answer of its own.
            let knows = match self.f.op(object) != Op::Null && self.program.leaves_strangers(function) {
                true => self.is_instance(object, declared, &[class]),
                false => self.constant(Constant::Bool(true)),
            };
            if self.f.op(knows) == Op::Bool(true) {
                return self.answer_to(name, own, found);
            }
            let is_over = self.combine(Binary::Or, &[found, knows]);
            return self.either(is_over, |b| b.answer_to(name, own, found), |b| b.without_answer(question));
        }
        let test = self.is_none(found, false);
        let there = |b: &mut Self| {
            let found = b.fit(found, Type::Bool);
            b.answer_to(name, own, found)
        };
        self.either(test, there, |b| b.without_answer(question))
    }

    /// Asks a method that only takes objects of some classes: these, each in one of its versions.
    fn ask_if_it_takes(&mut self, question: Question, function: u32, classes: &[(u32, u16)]) -> Val {
        let (other, declared) = question.sides[1 - question.next];
        let Some((&(version, class), rest)) = classes.split_first() else {
            return self.never_equal(question, function);
        };
        let test = self.is_instance(other, declared, &[class]);
        let ask = |b: &mut Self| {
            let wanted = b.program.whole.signatures[version as usize].params[1];
            let other = b.enter_as(other, class, wanted);
            b.ask_one(question, version, other)
        };
        self.either(test, ask, |b| b.ask_if_it_takes(question, function, rest))
    }

    /// What a method says about something that this version can't give it.
    fn never_equal(&mut self, question: Question, function: u32) -> Val {
        let kinds = self.program.kinds_refused(function);
        if kinds & kind::OBJECT != 0 {
            let tree = self.program.tree;
            // Nothing in the code asks what a routine wants to know.
            let is_asked = self.f.frames[0].function != HOOK;
            let place = if is_asked { self.place.span } else { tree.name_span(tree.functions[function as usize].name) };
            self.at(place, |b| {
                let never = b.constant(Constant::Bool(false));
                b.check(never, Failure::OtherEqual);
            });
        } else if kinds & kind::ASKED != 0 {
            let none = self.zero(self.program.whole.signatures[function as usize].params[1]);
            return self.ask_one(question, function, none);
        }
        match self.program.leaves_strangers(function) {
            true => self.without_answer(question),
            false => self.constant(Constant::Bool(question.name != Sym::EQ)),
        }
    }

    /// What an `__eq__` or `__ne__` returns, which can have more parameters with a default.
    pub fn answer_of(&mut self, function: u32, (object, class): (Val, u16), other: Val) -> Val {
        let values = self.complete(function, class, object, &[Some(other)]);
        self.call_function(function, &values).expect("the checker wants a value here")
    }

    /// What a `__hash__` returns, which can have parameters with a default.
    pub fn hash_by(&mut self, function: u32, object: Val) -> Option<Val> {
        let class = self.program.tree.functions[function as usize].class.expect("it is a method") as u16;
        let values = self.complete(function, class, object, &[]);
        self.call_function(function, &values)
    }

    /// Calls an `__eq__`. `unknown` is for `NotImplemented`.
    pub fn ask_for_equality(
        &mut self,
        function: u32,
        object: Val,
        other: Val,
        unknown: impl FnOnce(&mut Self) -> Val,
    ) -> Val {
        let class = self.program.tree.functions[function as usize].class.expect("it is a method") as u16;
        let found = self.answer_of(function, (object, class), other);
        if !self.program.checked.declines.contains_key(&function) {
            return found;
        }
        let test = self.is_none(found, false);
        self.either(test, |b| b.fit(found, Type::Bool), unknown)
    }

    /// `object == None` or `object != None`, where only some objects have a method for that.
    pub fn is_like_none(&mut self, name: Sym, (value, ty): (Val, Ty)) -> Val {
        let none = |b: &mut Self| b.constant(Constant::Bool(name == Sym::EQ));
        if let Ty::Maybe(_) = ty {
            let sure = self.program.checked.known.sure(ty);
            let test = self.is_none(value, true);
            return self.either(test, none, |b| {
                let value = b.fit(value, b.program.machine(Some(sure)));
                b.is_like_none(name, (value, sure))
            });
        }
        let class = self.program.checked.known.class_number(ty).expect("only objects have methods");
        // `None` itself has no answer, so this is the last one to ask.
        let nothing = self.zero(self.program.machine(Some(ty)));
        let question = Question { name, sides: [(nothing, class), (value, class)], next: 1 };
        let no = |b: &mut Self| b.constant(Constant::Bool(name != Sym::EQ));
        let of = equality_of(&self.program.checked.known, name);
        let answer = self.by_class(class, value, of, |b, function| {
            if function == u32::MAX {
                return Some(no(b));
            }
            let takes = b.program.checked.signatures[function as usize].params[1];
            Some(match takes {
                Ty::Maybe(_) => {
                    let none = b.zero(b.program.machine(Some(takes)));
                    b.ask_one(question, function, none)
                }
                _ => b.never_equal(question, function),
            })
        });
        answer.expect("every path has an answer")
    }

    /// Asks one side, and the other one if the first doesn't know. A class below the one of
    /// the other side is always asked first.
    fn in_turn(&mut self, special: Special, left: Val, right: Val) -> Val {
        let can_turn = special.can_turn || special.name.is_comparison();
        let Some((class, name)) = special.other.filter(|_| can_turn) else {
            return self.attempt(special, left, right, false);
        };
        let of = special.can_turn.then_some(name);
        let test = self.is_first((class, right), (special.class, left), of);
        let turned =
            Special { is_swapped: true, other: Some((special.class, special.name)), ..Special::new(class, name) };
        self.either(test, |b| b.attempt(turned, left, right, false), |b| b.attempt(special, left, right, false))
    }

    /// Whether the class of an object has the class of another one above it, which is why it is
    /// asked first. For most operators, it needs a method of its own for that.
    fn is_first(&mut self, (class, object): (u16, Val), (other, above): (u16, Val), name: Option<Sym>) -> Val {
        let known = &self.program.checked.known;
        let no = |b: &mut Self| b.constant(Constant::Bool(false));
        if object == above || known.root(class) != known.root(other) || !self.f.ty(object).is_ref() {
            return no(self);
        }
        let shapes = self.shapes_of(class, object);
        let classes: Vec<u16> = shapes.iter().map(|&shape| self.program.class_of_shape(shape)).collect();
        let goes_first = |below: u16, c: u16| match name {
            Some(name) => known.goes_first(below, c, name),
            None => below != c && known.is_below(below, c),
        };
        // Only what is above one of them matters.
        let of = |c: u16| match classes.iter().any(|&below| goes_first(below, c)) {
            true => c.into(),
            false => u32::MAX,
        };
        let answer = self.by_class(other, above, of, |b, above| match above {
            u32::MAX => Some(no(b)),
            _ => {
                let mut first = classes.clone();
                first.retain(|&below| goes_first(below, above as u16));
                Some(b.is_instance(object, class, &first))
            }
        });
        answer.expect("every path has an answer")
    }

    /// `is_second` tells that the other side has had its turn.
    fn attempt(&mut self, special: Special, left: Val, right: Val, is_second: bool) -> Val {
        let (object, other) = if special.is_swapped { (right, left) } else { (left, right) };
        let found = self.ask(special.class, special.name, object, &[other]);
        if self.declining(special.class, special.name).is_none() {
            return found;
        }
        let checked = self.program.checked;
        let function =
            checked.known.classes[special.class as usize].method(special.name).expect("the checker found it");
        let wanted = self.program.machine(checked.signatures[function as usize].returns);
        let test = self.is_none(found, false);
        self.either(
            test,
            |b| b.fit(found, wanted),
            |b| match special.other {
                Some((class, name)) => {
                    let is_swapped = !special.is_swapped;
                    b.attempt(Special { is_swapped, ..Special::new(class, name) }, left, right, true)
                }
                None => match b.by_built_in(special, (left, right), is_second, wanted) {
                    Some(found) => found,
                    None => b.nobody_knows(special, left, right, wanted),
                },
            },
        )
    }

    /// Both sides returned `NotImplemented`.
    fn nobody_knows(&mut self, special: Special, left: Val, right: Val, wanted: Type) -> Val {
        if let Sym::EQ | Sym::NE = special.name {
            let order = if special.name == Sym::EQ { Order::Eq } else { Order::Ne };
            let are_objects = [left, right].iter().all(|&v| self.f.ty(v).is_ref());
            return match are_objects && self.f.ty(left) == self.f.ty(right) {
                true => self.emit(Op::Compare(order, left, right), Type::Bool),
                false => self.constant(Constant::Bool(special.name == Sym::NE)),
            };
        }
        let holds = self.constant(Constant::Bool(false));
        self.check(holds, Failure::NoOperator);
        self.zero(wanted)
    }

    /// A method of a class or of one below it that can return `NotImplemented`.
    pub fn declining(&self, class: u16, name: Sym) -> Option<u32> {
        let checked = self.program.checked;
        if checked.declines.is_empty() {
            return None;
        }
        let mut all = checked.known.family(class).filter_map(|c| checked.known.classes[c as usize].method(name));
        all.find(|function| checked.declines.contains_key(function))
    }

    /// A comparison whose right side is `id`.
    pub fn compare_sides(&mut self, op: CompareOp, (left, l): (Val, ExprId), (right, r): (Val, ExprId)) -> Val {
        let checked = self.program.checked;
        if let Some(found) = self.helped(Place::Compared(r), &[left, right]) {
            return if op == CompareOp::NotIn { self.not(found) } else { found };
        }
        match checked.special(Place::Compared(r)) {
            Some(special) => self.operate(special, left, right, [checked.ty(l), checked.ty(r)]),
            None => {
                // There is only one `True` and one `False`.
                let is_bool = matches!(self.program.tree[r], typhon_syntax::Expr::Bool(_));
                if is_bool && matches!(op, CompareOp::Is | CompareOp::IsNot) && self.is_union(left) {
                    let is_it = self.is_the_bool(left, right);
                    return if op == CompareOp::Is { is_it } else { self.not(is_it) };
                }
                let op = match op {
                    CompareOp::Is if is_bool => CompareOp::Eq,
                    CompareOp::IsNot if is_bool => CompareOp::Ne,
                    op => op,
                };
                self.compare(op, left, right)
            }
        }
    }

    /// What the library has for an operator with an `Any`, if this is one.
    pub fn helped(&mut self, place: Place, values: &[Val]) -> Option<Val> {
        let checked = self.program.checked;
        let &Helper { function, wanted } = checked.helpers.get(&place)?;
        let found = self.call_function(function, values);
        let found = self.or_none(found);
        let returns = checked.signatures[function as usize].returns.expect("the checker knows it");
        Some(if returns == wanted { found } else { self.cast_value(found, returns, wanted, Failure::OtherAny) })
    }

    /// `place op= right`, if a method does that. `old` is what is there.
    pub fn change_specially(&mut self, old: Val, place: ExprId, right: ExprId) -> Option<Val> {
        let checked = self.program.checked;
        if checked.helpers.contains_key(&Place::Changed(right)) {
            let value = self.side(right);
            return self.helped(Place::Changed(right), &[old, value]);
        }
        let special = checked.special(Place::Changed(right))?;
        let value = self.value(right);
        Some(self.operate(special, old, value, [checked.ty(place), checked.ty(right)]))
    }

    /// Whether a class or one below it says when its objects count as true.
    pub fn has_own_truth(&self, ty: Ty) -> Option<u16> {
        let known = &self.program.checked.known;
        let class = known.class_number(ty)?;
        known.family(class).any(|c| known.truth_method(c).is_some()).then_some(class)
    }

    /// Whether a method of the program says if a value of this type counts as true.
    pub fn asks_truth(&self, ty: Ty) -> bool {
        self.program.checked.known.alternatives(ty).into_iter().any(|ty| self.has_own_truth(ty).is_some())
    }

    pub fn own_truth(&mut self, class: u16, value: Val, ty: Ty) -> Val {
        if let Ty::Maybe(_) = ty {
            let test = self.is_none(value, false);
            let sure = self.program.machine(Some(Ty::Class(class)));
            return self.either(
                test,
                |b| {
                    let value = b.fit(value, sure);
                    b.own_truth(class, value, Ty::Class(class))
                },
                |b| b.constant(Constant::Bool(false)),
            );
        }
        let known = &self.program.checked.known;
        let of =
            |c: u16| known.truth_method(c).and_then(|name| known.classes[c as usize].method(name)).unwrap_or(u32::MAX);
        let answer = self.by_class(class, value, of, |b, function| {
            if function == u32::MAX {
                return Some(b.constant(Constant::Bool(true)));
            }
            let found = b.call_function(function, &[value]).expect("it has a value");
            if b.f.ty(found) == Type::Bool {
                return Some(found);
            }
            let length = b.valid_length(found, class);
            let zero = b.int(0);
            Some(b.compare_ints(Order::Ne, length, zero))
        });
        answer.expect("every path has an answer")
    }

    /// The result of `__len__`, which Python doesn't let be negative. The library knows that.
    pub fn valid_length(&mut self, length: Val, class: u16) -> Val {
        let is_library = Source::is_library(self.program.tree.classes[class as usize].file as usize);
        if !is_library && self.known_int(length).is_none_or(|length| length < 0) {
            let zero = self.int(0);
            let holds = self.compare_ints(Order::Ge, length, zero);
            self.check(holds, Failure::NegativeLength);
        }
        length
    }

    /// `len(object)` and the like.
    pub fn own_number(&mut self, class: u16, name: Sym, object: ExprId) -> Val {
        let value = self.value(object);
        let found = self.ask(class, name, value, &[]);
        if name == Sym::LEN { self.valid_length(found, class) } else { found }
    }

    /// `hash(value)`
    pub fn hash(&mut self, id: ExprId) -> Val {
        match self.value_or_nothing(id) {
            Some(value) => self.hash_of(value, self.program.checked.ty(id)),
            None => self.int(HASH_OF_NONE),
        }
    }

    fn hash_of(&mut self, value: Val, ty: Ty) -> Val {
        let known = &self.program.checked.known;
        if self.is_union(value) {
            if self.has_no_end(self.f.ty(value)) {
                let value = self.boxed(value);
                return self.routine(Routine::HashObject, &[value], Type::Int);
            }
            return self.value_by_type(value, ty, &mut |b, found| match found {
                Some((value, ty)) => b.hash_of(value, ty),
                None => b.int(HASH_OF_NONE),
            });
        }
        match ty {
            Ty::Int | Ty::Bool => {
                let value = self.widen(value);
                self.routine(Routine::HashInt, &[value], Type::Int)
            }
            Ty::Float => self.routine(Routine::HashFloat, &[value], Type::Int),
            Ty::None => self.int(HASH_OF_NONE),
            Ty::Maybe(_) => {
                let sure = self.program.machine(Some(known.sure(ty)));
                let test = self.is_none(value, false);
                let there = |b: &mut Self| {
                    let value = b.fit(value, sure);
                    b.hash_of(value, known.sure(ty))
                };
                self.either(test, there, |b| b.int(HASH_OF_NONE))
            }
            // The runtime goes through one that isn't in registers. It could contain itself.
            Ty::Tuple(_) if let Type::Value(shape) = self.f.ty(value) => {
                self.hash_of_parts(value, shape, known.parts(ty).unwrap_or_default().to_vec())
            }
            Ty::Class(class) => {
                const BY_PARTS: u32 = 1 << 31;
                const BY_VALUE: u32 = 1 << 30;
                let of = |c: u16| {
                    let class = &known.classes[c as usize];
                    let by_parts = if class.has_equality() { BY_PARTS | u32::from(c) } else { u32::MAX };
                    // A member that is a number or a text has the hash of that.
                    let by_value = || class.plain().filter(|_| class.is_value()).map(|method| BY_VALUE | method);
                    class.method(Sym::HASH).or_else(by_value).unwrap_or(by_parts)
                };
                let found = self.by_class(class, value, of, |b, found| {
                    if found == u32::MAX {
                        return Some(b.routine(Routine::HashObject, &[value], Type::Int));
                    }
                    if found & (BY_PARTS | BY_VALUE) == BY_VALUE {
                        let method = found & !BY_VALUE;
                        let plain = b.call_function(method, &[value])?;
                        let ty = b.program.checked.signatures[method as usize].returns;
                        return Some(b.hash_of(plain, ty.expect("it says what it returns")));
                    }
                    if found & BY_PARTS == 0 {
                        let found = b.hash_by(found, value)?;
                        let found = b.widen(found);
                        return Some(b.routine(Routine::HashGiven, &[found], Type::Int));
                    }
                    let class = (found & !BY_PARTS) as u16;
                    // The runtime goes through one that can contain another one like it, unless it is in registers.
                    let is_object = matches!(b.f.ty(value), Type::Ref(_));
                    if is_object && b.program.shapes.circles.has(known.root_shape(class).into()) {
                        return Some(b.routine(Routine::HashObject, &[value], Type::Int));
                    }
                    // Python does the same as for a tuple of the attributes.
                    let shape = b.program.shape_of_class(class);
                    let class = &known.classes[class as usize];
                    let shown = &class.fields[..class.shown.unwrap_or(0) as usize];
                    Some(b.hash_of_parts(value, shape, shown.iter().filter_map(|f| f.ty).collect()))
                });
                found.expect("every path has a hash")
            }
            _ => self.routine(Routine::HashObject, &[value], Type::Int),
        }
    }

    fn hash_of_parts(&mut self, value: Val, shape: Shape, types: Vec<Ty>) -> Val {
        let mut all = self.int(HASH_START);
        for (index, &ty) in types.iter().enumerate() {
            let part = match self.f.ty(value) {
                Type::Ref(_) => self.get_part(value, shape, index as u32),
                _ => self.field(value, index as u32),
            };
            let part = self.hash_of(part, ty);
            all = self.routine(Routine::HashPart, &[all, part], Type::Int);
        }
        let count = self.int(types.len() as i64);
        self.routine(Routine::HashEnd, &[all, count], Type::Int)
    }

    /// A value for a text. If its class says how to show it, that code runs when the piece
    /// is written.
    pub fn piece(&mut self, value: Val, ty: Ty, is_repr: bool) -> Piece {
        let known = &self.program.checked.known;
        if let Ty::ClassOf(class) = known.sure(ty) {
            return self.piece_of_class(class, value);
        }
        if self.is_union(value) {
            return Piece::AnyOf(Own { value, ty, is_repr });
        }
        if let Some(class) = known.class_number(ty)
            && known.family(class).any(|c| known.text_method(c, is_repr).is_some())
        {
            return Piece::Own(Own { value, ty, is_repr });
        }
        if let Ty::Function(number) = ty
            && known.takers[number as usize].iter().any(|&class| known.text_method(class, is_repr).is_some())
        {
            return Piece::Own(Own { value, ty, is_repr });
        }
        match ty {
            Ty::Str if !is_repr => Piece::Same(value),
            _ if is_repr => Piece::Quoted(value, false),
            _ => Piece::Value(value),
        }
    }

    /// The text that an object makes of itself.
    pub fn own_text(&mut self, Own { value, ty, is_repr }: Own) -> Val {
        let known = &self.program.checked.known;
        let of = |c: u16| known.text_method(c, is_repr).unwrap_or(u32::MAX);
        if let Ty::Function(number) = ty {
            let shapes = self.takers(number, value);
            if shapes.is_empty() {
                return self.literal_text("");
            }
            let text = self.by_shape(value, &shapes, &of, |b, function| b.text_by(value, function));
            return text.unwrap_or_else(|| self.literal_text(""));
        }
        let class = known.class_number(ty).expect("only objects have methods");
        let sure = self.program.machine(Some(Ty::Class(class)));
        if let Ty::Maybe(_) = ty {
            let test = self.is_none(value, false);
            return self.either(
                test,
                |b| {
                    let value = b.fit(value, sure);
                    b.own_text(Own { value, ty: Ty::Class(class), is_repr })
                },
                |b| b.literal_text("None"),
            );
        }
        let text = self.by_class(class, value, of, |b, function| b.text_by(value, function));
        // Without a class that it can be, nothing gets here.
        text.unwrap_or_else(|| self.literal_text(""))
    }

    /// The text that this method gives, or the usual one without a method.
    fn text_by(&mut self, value: Val, function: u32) -> Option<Val> {
        match function {
            u32::MAX => Some(self.text_of(vec![Piece::Value(value)])),
            _ => self.call_function(function, &[value]),
        }
    }
}

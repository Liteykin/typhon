//! `object.name` and `object.name(...)`, where the class of the object decides what that is.

use crate::Constant;
use crate::build::Builder;
use typhon_check::{Member, Ty};
use typhon_ir::*;
use typhon_syntax::{Arg, BinaryOp, ExprId, Side, Sym};

impl Builder<'_, '_, '_> {
    /// Finds out which class the object has, and asks that one.
    pub fn of_its_class(&mut self, id: ExprId, object: ExprId, name: Sym, args: &[Arg]) -> Val {
        let checked = self.program.checked;
        let (ty, gives) = (checked.ty(object), self.program.ty(id));
        let other = checked.by_class[&id].other;
        let itself = match ty {
            Ty::Class(_) => self.owner(object, name, ""),
            _ => self.value(object),
        };
        let given: Vec<(Val, Ty)> = args.iter().map(|arg| (self.side(arg.value), checked.ty(arg.value))).collect();
        let has_it = |c: u16| checked.known.classes[c as usize].member(name).is_some();
        // All classes of a union have the same place in it.
        let place = self.is_union(itself).then(|| checked.known.choices(checked.known.sure(ty))).and_then(|all| {
            all.iter()
                .enumerate()
                .find_map(|(place, &ty)| if let Ty::Class(class) = ty { Some((place, class)) } else { None })
        });
        let (value, class) = match (place, ty) {
            (Some((place, class)), _) => (self.choice(itself, place), class),
            (None, Ty::Class(class)) => (itself, class),
            _ => return self.nobody(itself, name, other, gives),
        };
        let with: Vec<u16> = self.classes_of(class, value).into_iter().filter(|&c| has_it(c)).collect();
        let holds = match self.choices(self.f.ty(itself)) {
            Some(types) => {
                let tag = self.tag(itself);
                let is_object = self.has_tag(tag, types[place.expect("it is one").0]);
                let no = Constant::Bool(false);
                self.either(is_object, |b| b.is_instance(value, class, &with), |b| b.constant(no))
            }
            None => self.is_instance(value, class, &with),
        };
        let ask = |b: &mut Self| b.ask_class(class, value, name, &given, checked.ty(id));
        self.either(holds, ask, |b| b.nobody(itself, name, other, gives))
    }

    /// The classes that an object can have.
    fn classes_of(&self, class: u16, object: Val) -> Vec<u16> {
        match self.f.ty(object) {
            Type::Value(_) => vec![class],
            _ => self.shapes_of(class, object).into_iter().map(|shape| self.program.class_of_shape(shape)).collect(),
        }
    }

    /// The answer for a value without this name.
    fn nobody(&mut self, value: Val, name: Sym, other: Option<u32>, gives: Type) -> Val {
        if let Some(function) = other {
            let name = self.literal_text(self.program.tree.symbols.name(name));
            self.rarely(|b| b.call_function(function, &[value, name]));
        }
        self.zero(gives)
    }

    fn ask_class(&mut self, class: u16, object: Val, name: Sym, given: &[(Val, Ty)], gives: Ty) -> Val {
        let checked = self.program.checked;
        let known = &checked.known;
        let wanted = self.program.machine(Some(gives));
        let first = || known.classes[class as usize].of.first().copied().unwrap_or(class);
        // The method, or the first class that has the attribute.
        let of = |c: u16| {
            let c = if c == class { first() } else { c };
            match known.classes[c as usize].member(name) {
                Some(Member::Method(function)) => function << 2,
                Some(Member::Shared(_)) => u32::from(c) << 2 | 1,
                Some(field) => {
                    let bases = std::iter::successors(Some(c), |&c| known.classes[c as usize].base);
                    let owner = bases.take_while(|&c| known.classes[c as usize].member(name) == Some(field)).last();
                    u32::from(owner.unwrap_or(c)) << 2 | 2
                }
                None => u32::MAX,
            }
        };
        let is_right = BinaryOp::ALL.iter().any(|&op| Sym::binary(op, Side::Right) == name);
        let answer = self.by_class(class, object, of, |b, found| {
            let number = found >> 2;
            let (value, ty) = match found & 3 {
                0 if is_right => {
                    // Python doesn't ask the right side if it has the class of the left one.
                    let is_same = b.has_same_class((object, class), given[0]);
                    let ask = |b: &mut Self| b.ask_method(number, class, object, given, gives);
                    return Some(b.either(is_same, |b| b.zero(wanted), ask));
                }
                0 => return Some(b.ask_method(number, class, object, given, gives)),
                1 => b.shared_by(number as u16, name),
                2 => {
                    let owner = number as u16;
                    let Some(Member::Field(index)) = known.classes[owner as usize].member(name) else {
                        unreachable!("it is an attribute")
                    };
                    b.need_attribute(object, owner, index, false);
                    let ty = known.classes[owner as usize].fields[index as usize].ty.expect("it was checked");
                    let slot = b.program.offset(b.program.shape_of_class(owner), index);
                    let machine = b.program.machine(Some(ty));
                    (b.emit(Op::Get(object, slot), machine), ty)
                }
                _ => return Some(b.zero(wanted)),
            };
            Some(b.cast_value(value, ty, gives, Failure::OtherAny))
        });
        answer.expect("every path has an answer")
    }

    fn ask_method(&mut self, function: u32, class: u16, object: Val, given: &[(Val, Ty)], gives: Ty) -> Val {
        let checked = self.program.checked;
        let signature = &checked.signatures[function as usize];
        let values: Vec<Option<Val>> = given
            .iter()
            .zip(&signature.params[1..])
            .map(|(&(value, ty), &wanted)| Some(self.cast_value(value, ty, wanted, Failure::OtherAny)))
            .collect();
        let values = self.complete(function, class, object, &values);
        let returns = checked.declines.get(&function).copied().or(signature.returns).unwrap_or(Ty::None);
        match self.call_function(function, &values) {
            Some(found) => self.cast_value(found, returns, gives, Failure::OtherAny),
            None => self.zero(self.program.machine(Some(gives))),
        }
    }

    /// Whether an object and another value have the same class.
    fn has_same_class(&mut self, (object, class): (Val, u16), (other, ty): (Val, Ty)) -> Val {
        if self.is_union(other) {
            return self.value_by_type(other, ty, &mut |b, found| match found {
                Some(other) => b.has_same_class((object, class), other),
                None => b.constant(Constant::Bool(false)),
            });
        }
        match ty {
            Ty::Class(_) if [object, other].iter().all(|&value| self.f.ty(value).is_ref()) => {
                let [one, two] = [object, other].map(|value| self.shape(value));
                self.compare_ints(Order::Eq, one, two)
            }
            Ty::Class(other) => {
                let is_same = !self.f.ty(object).is_ref() && other == class;
                self.constant(Constant::Bool(is_same))
            }
            _ => self.constant(Constant::Bool(false)),
        }
    }
}

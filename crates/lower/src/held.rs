//! Classes in places that take anything, which are objects of the library.

use crate::Program;
use crate::build::Builder;
use typhon_check::Ty;
use typhon_ir::{Failure, Op, Order, Type, Val};
use typhon_syntax::{Builtin, ClassKind, Detail, Expr, ExprId, Fact, Item, Protocol, Sym};

/// What the object for a class is made of.
struct Parts {
    number: i64,
    text: String,
    /// The name, the name with what is around it, and the module.
    names: [String; 3],
    /// The numbers of the class itself and of all above it, each between two spaces.
    above: String,
    /// The name of its own class, or nothing if that isn't known.
    kind: String,
}

impl Program<'_, '_> {
    /// What the object for a class of the program or the library is made of. There is nothing for a
    /// class that Python does in another way.
    fn parts_of_class(&self, class: u16) -> Option<Parts> {
        let known = &self.checked.known;
        if known.is_held(Ty::Class(class)) || known.any_class == Some(class) {
            return Some(parts_of(Builtin::Type.name()));
        }
        let known = [Detail::Name, Detail::Qualified, Detail::Module].map(|what| match self.about_class(class, what) {
            Fact::Text(text) => Some(text),
            _ => None,
        });
        let [Some(name), Some(qualified), Some(module)] = known else { return None };
        let mut all: Vec<i64> = self.checked.known.above(class).map(|above| self.number_of(above)).collect();
        all.push(number_of(OBJECT));
        let is_protocol = self.tree.classes[class as usize].protocol != Protocol::No;
        let kind = self.tree.name_of_kind(class.into());
        Some(Parts {
            number: self.number_of(class),
            text: self.text_of_class(self.written_class(class)),
            names: [name, qualified, module],
            above: above(&all),
            kind: if is_protocol { String::new() } else { kind.unwrap_or_default().into() },
        })
    }

    /// Python only knows the class that others are copies of.
    fn written_class(&self, class: u16) -> u16 {
        let generic = self.tree.classes[class as usize].generic;
        match generic.map(|generic| self.tree.generics[generic as usize].item) {
            Some(Item::Class(written)) => written as u16,
            _ => self.checked.known.as_written(class),
        }
    }

    /// Whether this is the `object` of the library.
    fn is_object(&self, class: u16) -> bool {
        let tree = self.tree;
        u32::from(class) < tree.prelude.classes && tree.name(tree.classes[class as usize].name) == OBJECT
    }

    fn number_of(&self, class: u16) -> i64 {
        match self.checked.known.classes[class as usize].for_built_in {
            Some(builtin) => number_of(builtin.name()),
            None if self.is_object(class) => number_of(OBJECT),
            None => self.written_class(class).into(),
        }
    }
}

const OBJECT: &str = "object";

/// The classes without code that have a number like those that are built in.
const OTHERS: [&str; 2] = [OBJECT, "NoneType"];

/// The number of a class that is built in. It is below zero, where no other class is.
fn number_of(name: &str) -> i64 {
    let others = OTHERS.iter().position(|&other| other == name).map(|at| Builtin::ALL.len() + at);
    let place = others.or_else(|| Builtin::ALL.iter().position(|builtin| builtin.name() == name));
    -1 - place.expect("these are all") as i64
}

/// What the object for such a class is made of.
fn parts_of(name: &str) -> Parts {
    let mut all = vec![number_of(name), number_of(OBJECT)];
    all.extend((name == Builtin::Bool.name()).then(|| number_of(Builtin::Int.name())));
    Parts {
        number: all[0],
        text: format!("<class '{name}'>"),
        names: [name.into(), name.into(), "builtins".into()],
        above: above(&all),
        kind: Builtin::Type.name().into(),
    }
}

fn above(all: &[i64]) -> String {
    all.iter().map(|number| format!(" {number} ")).collect()
}

impl Builder<'_, '_, '_> {
    /// The object for a class that is only written there, or for the class of some value.
    pub fn held(&mut self, id: ExprId) -> Option<Val> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let &found = checked.held.get(&id)?;
        match (found, tree[id]) {
            (Ty::BuiltIn(_) | Ty::Mixed, Expr::Call { callee: Sym::TYPE, args }) => {
                let of = tree.args[args.start as usize].value;
                Some(match self.value_or_nothing(of) {
                    Some(value) => self.held_type(value, checked.ty(of)),
                    None => self.held_as(Some(parts_of("NoneType"))),
                })
            }
            (Ty::BuiltIn(builtin), _) => Some(self.held_as(Some(parts_of(builtin.name())))),
            (Ty::Type(class), _) => Some(self.held_as(self.program.parts_of_class(class))),
            _ => None,
        }
    }

    /// The object for a class that only the running program knows.
    pub fn held_value(&mut self, value: Val, found: Ty) -> Val {
        let (Ty::ClassOf(class), false) = (found, self.is_maybe(self.f.ty(value)).is_some()) else {
            let sure = self.program.checked.known.sure(found);
            let is_there = self.is_none(value, false);
            let there = |b: &mut Self| {
                let value = b.fit(value, Type::Int);
                b.held_value(value, sure)
            };
            let object = self.type_of_held();
            return self.either(is_there, there, |b| b.zero(object));
        };
        self.for_class(class, value, |b, class| b.held_as(b.program.parts_of_class(class)))
    }

    fn type_of_held(&self) -> Type {
        let held = self.program.checked.known.held.expect("the checker asked for it");
        self.program.machine(Some(Ty::Class(held.class)))
    }

    /// Whether an object with this type can be one that stands for a class, or another one.
    pub fn is_mixed(&self, class: u16) -> bool {
        let known = &self.program.checked.known;
        known.held.is_some_and(|held| held.class != class && known.is_below(held.class, class))
    }

    /// Does one thing with an object that stands for a class, and another one with all others.
    pub fn if_held(
        &mut self,
        (class, value): (u16, Val),
        then: impl FnOnce(&mut Self, Val, Ty) -> Val,
        other: impl FnOnce(&mut Self) -> Val,
    ) -> Val {
        let held = self.program.checked.known.held.expect("the checker asked for it").class;
        let is_it = self.is_instance(value, class, &[held]);
        let own = |b: &mut Self| {
            let object = b.fit(value, b.type_of_held());
            then(b, object, Ty::Class(held))
        };
        self.either(is_it, own, other)
    }

    /// The object for the class of a value.
    fn held_type(&mut self, value: Val, ty: Ty) -> Val {
        let known = &self.program.checked.known;
        match ty {
            _ if known.is_function(ty) => self.refuse_held("keeping the type of a function is not supported yet"),
            Ty::Class(class) if self.is_mixed(class) => self.if_held(
                (class, value),
                |b, value, held| b.held_type(value, held),
                |b| b.for_class(class, value, |b, class| b.held_as(b.program.parts_of_class(class))),
            ),
            Ty::Class(class) if known.held.is_none_or(|held| held.class != class) => {
                self.for_class(class, value, |b, class| b.held_as(b.program.parts_of_class(class)))
            }
            Ty::Class(_) => {
                let typer = known.held.expect("this is one").typer;
                let kind = parts_of(Builtin::Type.name());
                let free = -1 - (Builtin::ALL.len() + OTHERS.len()) as i64;
                let args = [value, self.int(kind.number), self.literal_text(kind.above), self.int(free)];
                self.call_function(typer, &args).expect("it returns the object")
            }
            Ty::ClassOf(_) | Ty::Type(_) | Ty::BuiltIn(_) => {
                self.refuse_held("keeping the type of a class is not supported yet")
            }
            Ty::Maybe(_) if !self.is_union(value) => {
                let sure = known.sure(ty);
                let is_there = self.is_none(value, false);
                let there = |b: &mut Self| {
                    let value = b.fit(value, b.program.machine(Some(sure)));
                    b.held_type(value, sure)
                };
                self.either(is_there, there, |b| b.held_as(Some(parts_of("NoneType"))))
            }
            Ty::Maybe(_) | Ty::Union(_) => self.value_by_type(value, ty, &mut |b, found| match found {
                Some((value, ty)) => b.held_type(value, ty),
                None => b.held_as(Some(parts_of("NoneType"))),
            }),
            ty => self.held_as(Some(parts_of(self.program.plain_type_name(ty)))),
        }
    }

    /// Takes a value that can be the object for a class for that class, which has to be `class` or one
    /// below it. There is nothing for a value that can't be such an object.
    pub fn cast_class(&mut self, value: Val, types: (Ty, Ty), class: u16, failure: Failure) -> Option<Val> {
        let ((found, wanted), known) = (types, &self.program.checked.known);
        let held = known.held?;
        let can_be = |&ty: &Ty| matches!(ty, Ty::Class(class) if known.is_below(held.class, class));
        if !known.choices(known.sure(found)).iter().any(can_be) {
            return None;
        }
        let object = if let Ty::Maybe(_) = wanted { held.maybe } else { Ty::Class(held.class) };
        let object = self.cast_value(value, found, object, failure);
        let ty = self.program.machine(Some(wanted));
        let there = |b: &mut Self| {
            let shape = b.shape_for_held(object, held.class, class, failure);
            b.fit(shape, ty)
        };
        if ty == Type::Int {
            return Some(there(self));
        }
        let is_there = self.is_none(object, false);
        Some(self.either(is_there, there, |b| b.zero(ty)))
    }

    /// The number that a class has while the program runs.
    fn shape_for_held(&mut self, object: Val, held: u16, class: u16, failure: Failure) -> Val {
        let (tree, known) = (self.program.tree, &self.program.checked.known);
        let fields = &known.classes[held as usize].fields;
        let place = fields.iter().position(|field| tree.name(field.name) == "_number").expect("the library has it");
        let number = self.get(object, held, place as u32);
        let none = self.int(-1);
        let mut shape = none;
        for one in known.family(class).filter(|&one| known.classes[one as usize].kind == ClassKind::Written) {
            let own = self.int(self.program.number_of(one));
            let is_it = self.emit(Op::Compare(Order::Eq, number, own), Type::Bool);
            let before = shape;
            shape = self.either(is_it, |b| b.int(b.program.shape_of_class(one).0.into()), |_| before);
        }
        let is_one = self.emit(Op::Compare(Order::Ne, shape, none), Type::Bool);
        self.check(is_one, failure);
        shape
    }

    fn held_as(&mut self, parts: Option<Parts>) -> Val {
        let Some(parts) = parts else {
            return self.refuse_held("what Python knows about this class is not supported yet");
        };
        let maker = self.program.checked.known.held.expect("the checker asked for it").maker;
        let mut values = vec![self.int(parts.number), self.literal_text(parts.text)];
        values.extend(parts.names.map(|name| self.literal_text(name)));
        values.extend([parts.above, parts.kind].map(|text| self.literal_text(text)));
        self.call_function(maker, &values).expect("it returns the object")
    }

    fn refuse_held(&mut self, why: &str) -> Val {
        self.fails(Failure::NotYet, why);
        let object = self.type_of_held();
        self.zero(object)
    }
}

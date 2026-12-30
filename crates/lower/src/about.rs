//! `f.__name__`, `C.__doc__` and the like: what Python knows about each class and function.

use crate::build::Builder;
use crate::{Constant, Program};
use std::cell::RefCell;
use typhon_check::{Origin, Ty};
use typhon_ir::{Failure, Op, Routine, Type, Val};
use typhon_syntax::{Arg, ClassKind, Detail, ExprId, Fact, Name, Sym};

/// What somebody asks a function that is a value.
#[derive(Clone, Copy)]
struct Asked {
    what: Detail,
    wanted: Type,
    /// Whether an object asks it that stands for this function, such as the one of `lru_cache`.
    is_behind: bool,
}

impl Program<'_, '_> {
    pub fn about_class(&self, class: u16, what: Detail) -> Fact {
        self.tree.about_class(&self.tree.classes[class as usize], what)
    }

    fn about_origin(&self, origin: Origin, what: Detail) -> Fact {
        origin.about(self.tree, self.checked, what)
    }

    /// What is known about the type of a function that has this class.
    fn about_kind(&self, class: u16, what: Detail) -> Fact {
        if self.tree.classes[class as usize].kind != ClassKind::Function {
            return match self.checked.wrapped(self.tree, class) {
                Some(_) => Fact::Unknown,
                None => self.about_class(class, what),
            };
        }
        let is_partial = || self.tree.is_partial(self.tree.classes[class as usize].methods.0);
        match (self.kind_of_function(class), what) {
            (None, Detail::Name | Detail::Qualified) if is_partial() => Fact::Text("partial".into()),
            (None, Detail::Module) if is_partial() => Fact::Text("functools".into()),
            (None, _) | (_, Detail::Doc) => Fact::Unknown,
            (_, Detail::Module) => Fact::Text("builtins".into()),
            (Some(kind), _) => Fact::Text(kind.into()),
        }
    }

    /// Under which name a function has what `@wraps` gave it.
    fn given_by_wraps(&self, class: u16, what: Detail) -> Option<Sym> {
        let callee = self.checked.known.callee(class)?;
        self.tree.functions[callee.function as usize].remarks.renamed[what as usize]
    }
}

impl Builder<'_, '_, '_> {
    /// `object.__name__` and the others, if that isn't an attribute like all others.
    pub fn detail(&mut self, object: ExprId, name: Sym) -> Option<Val> {
        let (program, what) = (self.program, Detail::named(name)?);
        let &(origin, ty) = program.checked.details.get(&object)?;
        if ty == Ty::None {
            if origin.is_none() {
                self.value_or_nothing(object);
            }
            return Some(self.or_none(None));
        }
        let wanted = program.machine(Some(ty));
        Some(match (origin, program.checked.ty(object)) {
            (Some(Origin::Method(class, name)), _) => {
                let value = self.object_of_method(object);
                self.detail_of_method(value, class, name, what, wanted)
            }
            (Some(Origin::Function(function)), _)
                if let Some(name) = program.tree.functions[function as usize].remarks.renamed[what as usize] =>
            {
                let given = self.read(Name { sym: name, at: 0 });
                self.fit(given, wanted)
            }
            (Some(origin), _) => self.fact(program.about_origin(origin, what), wanted),
            (_, Ty::Type(class)) => self.fact(program.about_class(class, what), wanted),
            (_, Ty::BuiltIn(builtin)) => self.fact(program.about_origin(Origin::BuiltIn(builtin), what), wanted),
            (_, Ty::ClassOf(class)) => {
                let value = self.class_value(object);
                self.by_fact(class, value, wanted, |class| program.about_class(class, what))
            }
            (_, ty) => {
                let value = self.value(object);
                match ty {
                    Ty::Class(class) if let Some(place) = program.checked.wrapped(program.tree, class) => {
                        self.detail_of_wrapped(value, class, place, Asked { what, wanted, is_behind: false })
                    }
                    Ty::Class(class) if !program.checked.known.is_function(ty) => {
                        self.by_fact(class, value, wanted, |class| program.about_class(class, what))
                    }
                    _ => self.detail_of_function(value, ty, Asked { what, wanted, is_behind: false }),
                }
            }
        })
    }

    /// `type(value).__name__` and the others
    pub fn detail_of_type(&mut self, args: &[Arg]) -> Val {
        let (id, program) = (args[0].value, self.program);
        let (value, ty) = (self.side(id), program.checked.ty(id));
        match Detail::asked(program.tree, args) {
            Detail::Name => self.type_name(value, ty),
            what => {
                let wanted = program.checked.details.get(&id).map_or(Ty::Str, |detail| detail.1);
                match wanted {
                    Ty::None => self.or_none(None),
                    _ => self.about_type(value, ty, what, program.machine(Some(wanted))),
                }
            }
        }
    }

    fn about_type(&mut self, value: Val, ty: Ty, what: Detail, wanted: Type) -> Val {
        let (program, known) = (self.program, &self.program.checked.known);
        match ty {
            Ty::Class(class) if !known.is_function(ty) => {
                self.by_fact(class, value, wanted, |class| program.about_class(class, what))
            }
            Ty::Maybe(_) if !self.is_union(value) => {
                let sure = known.sure(ty);
                let is_there = self.is_none(value, false);
                let there = |b: &mut Self| {
                    let value = b.fit(value, program.machine(Some(sure)));
                    b.about_type(value, sure, what, wanted)
                };
                self.either(is_there, there, |b| b.about_type(value, Ty::None, what, wanted))
            }
            Ty::Class(_) | Ty::Function(_) => self.about_type_of_function(value, ty, what, wanted),
            Ty::Maybe(_) | Ty::Union(_) => self.value_by_type(value, ty, &mut |b, found| match found {
                // All functions look the same in a union.
                Some((value, found)) if known.is_function(found) => b.about_type_of_function(value, ty, what, wanted),
                Some((value, ty)) => b.about_type(value, ty, what, wanted),
                None => b.about_type(value, Ty::None, what, wanted),
            }),
            _ => match what {
                Detail::Module => self.fact(Fact::Text("builtins".into()), wanted),
                Detail::Doc => self.fact(Fact::Unknown, wanted),
                Detail::Name | Detail::Qualified => self.type_name(value, ty),
            },
        }
    }

    /// The same for a function, or for all functions that a union can hold.
    pub fn about_type_of_function(&mut self, value: Val, ty: Ty, what: Detail, wanted: Type) -> Val {
        let (program, facts) = (self.program, RefCell::new(vec![]));
        let of = |class: u16| number_of(&facts, program.about_kind(class, what));
        let shapes = self.functions_in(ty, value);
        let found = self.by_shape(value, &shapes, &of, |b, number| {
            let fact = facts.borrow()[number as usize].clone();
            Some(b.fact(fact, wanted))
        });
        found.unwrap_or_else(|| self.zero(wanted))
    }

    /// The object in `object.method.__name__`.
    fn object_of_method(&mut self, method: ExprId) -> Val {
        let typhon_syntax::Expr::Attribute { object, .. } = self.program.tree[method] else {
            unreachable!("only an attribute is a method of an object")
        };
        self.value(object)
    }

    fn detail_of_method(&mut self, object: Val, class: u16, name: Sym, what: Detail, wanted: Type) -> Val {
        let program = self.program;
        self.by_fact(class, object, wanted, |class| program.about_origin(Origin::Method(class, name), what))
    }

    /// Finds the answer for the class of an object. Each different one only gets one piece of code.
    pub fn by_fact(&mut self, class: u16, value: Val, wanted: Type, about: impl Fn(u16) -> Fact) -> Val {
        let facts = RefCell::new(vec![]);
        let number = |class: u16| number_of(&facts, about(class));
        let answer = |b: &mut Self, number: u32| {
            let fact = facts.borrow()[number as usize].clone();
            Some(b.fact(fact, wanted))
        };
        self.by_class(class, value, number, answer).expect("each of them has one")
    }

    fn fact(&mut self, fact: Fact, wanted: Type) -> Val {
        match fact {
            Fact::Text(text) => {
                let text = self.literal_text(text);
                self.fit(text, wanted)
            }
            Fact::Nothing => self.zero(wanted),
            Fact::Missing(problem) => {
                let never = self.constant(Constant::Bool(false));
                let text = self.text(problem);
                self.emit(Op::Check(never, Failure::NoAttribute, Some(text)), Type::Nothing);
                self.zero(wanted)
            }
            Fact::Unknown | Fact::Own => {
                self.fails(Failure::NotYet, "what Python knows about this class or function is not supported yet");
                self.zero(wanted)
            }
        }
    }

    /// The same for a function that is a value.
    fn detail_of_function(&mut self, value: Val, ty: Ty, asked: Asked) -> Val {
        let (program, what) = (self.program, asked.what);
        let number = match ty {
            Ty::Class(class) => return self.detail_in(class, value, asked),
            Ty::Function(number) => number,
            _ => unreachable!("the checker only allows functions"),
        };
        let shapes = self.takers(number, value);
        // These need the function itself.
        const OPEN: u32 = 1 << 16;
        let is_open = |class: u16| {
            program.given_by_wraps(class, what).is_some()
                || program.checked.wrapped(program.tree, class).is_some()
                || matches!(program.checked.origin(program.tree, class), Some(Origin::Method(..)))
        };
        let about = |class: u16| {
            let origin = program.checked.origin(program.tree, class);
            origin.map_or(Fact::Unknown, |origin| program.about_origin(origin, what))
        };
        let has_own_name = |class: u16| !is_open(class) && matches!(about(class), Fact::Text(_));
        if what == Detail::Name && shapes.iter().all(|&shape| has_own_name(program.class_of_shape(shape))) {
            return self.routine(Routine::NameOf, &[value], Type::Text);
        }
        let facts = RefCell::new(vec![]);
        let of = |class: u16| match is_open(class) {
            true => OPEN + u32::from(class),
            false => number_of(&facts, about(class)),
        };
        let found = self.by_shape(value, &shapes, &of, |b, number| {
            Some(match number.checked_sub(OPEN) {
                Some(class) => b.detail_in(class as u16, value, asked),
                None => {
                    let fact = facts.borrow()[number as usize].clone();
                    b.told_by(fact, asked)
                }
            })
        });
        found.expect("each of them has one")
    }

    /// The same for an object that stands for the function in one of its attributes.
    fn detail_of_wrapped(&mut self, value: Val, class: u16, place: u32, asked: Asked) -> Val {
        if asked.is_behind {
            // One such object in another one could go on without an end.
            return self.fact(Fact::Unknown, asked.wanted);
        }
        let function = self.get(value, class, place);
        let ty = self.program.checked.known.classes[class as usize].fields[place as usize].ty;
        self.detail_of_function(function, ty.expect("the library says it"), Asked { is_behind: true, ..asked })
    }

    /// The same for a function of this class.
    fn detail_in(&mut self, class: u16, value: Val, asked: Asked) -> Val {
        let (program, Asked { what, wanted, .. }) = (self.program, asked);
        if let Some(name) = program.given_by_wraps(class, what) {
            let fields = &program.checked.known.classes[class as usize].fields;
            let given = match fields.iter().position(|field| field.name.sym == name) {
                Some(index) => self.get(value, class, index as u32),
                None => self.read(Name { sym: name, at: 0 }),
            };
            return self.fit(given, wanted);
        }
        if let Some(place) = program.checked.wrapped(program.tree, class) {
            return self.detail_of_wrapped(value, class, place, asked);
        }
        match program.checked.origin(program.tree, class) {
            Some(Origin::Method(of, name)) => {
                let object = self.get(value, class, 0);
                self.detail_of_method(object, of, name, what, wanted)
            }
            Some(origin) => self.told_by(program.about_origin(origin, what), asked),
            None => self.fact(Fact::Unknown, wanted),
        }
    }

    /// The same as [`Builder::fact`]. Python copies what is there to the object in front, so that
    /// is the one without it.
    fn told_by(&mut self, fact: Fact, asked: Asked) -> Val {
        let fact = match fact {
            Fact::Missing(_) if asked.is_behind => {
                let name = self.program.tree.symbols.name(asked.what.sym());
                Fact::Missing(format!("'functools._lru_cache_wrapper' object has no attribute '{name}'"))
            }
            fact => fact,
        };
        self.fact(fact, asked.wanted)
    }
}

/// The place of an answer among all that are different.
fn number_of(facts: &RefCell<Vec<Fact>>, fact: Fact) -> u32 {
    let mut facts = facts.borrow_mut();
    let place = facts.iter().position(|known| *known == fact);
    place.unwrap_or_else(|| {
        facts.push(fact);
        facts.len() - 1
    }) as u32
}

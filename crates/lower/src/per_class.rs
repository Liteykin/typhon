//! Attributes that belong to classes. What a class doesn't have itself, its bases have.

use crate::build::Builder;
use crate::{Constant, Program};
use typhon_check::{Member, Ty};
use typhon_ir::*;
use typhon_syntax::{ExprId, Sym};

/// Whose attribute some code reads or sets.
#[derive(Clone, Copy)]
pub enum Owner {
    /// This class.
    Known(u16),
    /// This class or one below it, whichever the value says.
    Class(u16, Val),
}

impl Program<'_, '_> {
    /// The variable of an attribute where a class or one of its bases defines it.
    fn root(&self, class: u16, name: Sym) -> u32 {
        match self.checked.known.classes[class as usize].member(name) {
            Some(Member::Shared(variable)) => variable,
            _ => unreachable!("classes below have it too"),
        }
    }

    /// The closest class with a place of its own, starting with this one.
    fn closest(&self, class: u16, root: u32) -> Option<(u16, u32)> {
        let (known, per_class) = (&self.checked.known, &self.checked.per_class);
        let mut bases = std::iter::successors(Some(class), |&class| known.classes[class as usize].base);
        bases.find_map(|class| Some((class, per_class.place(known.as_written(class), root)?)))
    }

    /// Whether an attribute always has a value, and only one place.
    fn is_plain(&self, class: u16, root: u32) -> bool {
        let checked = self.checked;
        let can_lack = checked.never_set.contains(&root) || checked.module[root as usize].loose.is_some();
        !can_lack && self.closest(class, root).is_none()
    }
}

impl<'b, 'c> Builder<'b, 'c, '_> {
    /// `object.name` for something that belongs to its class.
    pub fn shared(&mut self, class: u16, name: Sym, object: Val) -> Val {
        self.shared_of(class, name, object, |class| format!("'{class}' object"))
    }

    /// The same for one class of several, with the type of what it has.
    pub fn shared_by(&mut self, class: u16, name: Sym) -> (Val, Ty) {
        let ty = self.program.checked.module[self.program.root(class, name) as usize].ty.expect("it was checked");
        (self.read_place(class, name, &|class| format!("'{class}' object")), ty)
    }

    fn shared_of(&mut self, class: u16, name: Sym, object: Val, words: impl Fn(&str) -> String) -> Val {
        let program = self.program;
        // Classes with the same value need no test, but a message names each of them.
        let of = |class: u16| match program.root(class, name) {
            root if program.is_plain(class, root) => root << 1,
            _ => u32::from(class) << 1 | 1,
        };
        let ty = program.machine(program.checked.module[program.root(class, name) as usize].ty);
        let value = self.by_class(class, object, of, |b, found| {
            let value = match found & 1 {
                0 => b.read_global(found >> 1),
                _ => b.read_place((found >> 1) as u16, name, &words),
            };
            Some(b.fit(value, ty))
        });
        value.expect("it has a value")
    }

    /// What a class finds under a name. `words` says who lacks it, if there is nothing.
    fn read_place(&mut self, class: u16, name: Sym, words: &dyn Fn(&str) -> String) -> Val {
        let program = self.program;
        let root = program.root(class, name);
        self.look(Some(class), root, &|| {
            let who = words(&program.tree.name_of_class(program.checked.known.classes[class as usize].name));
            format!("{who} has no attribute '{}'", program.tree.symbols.name(name))
        })
    }

    fn look(&mut self, class: Option<u16>, root: u32, lacks: &dyn Fn() -> String) -> Val {
        let (program, checked) = (self.program, self.program.checked);
        let own = class.and_then(|class| program.closest(class, root));
        if own.is_none() && checked.never_set.contains(&root) {
            let (never, text) = (self.constant(Constant::Bool(false)), self.text(lacks()));
            self.emit(Op::Check(never, Failure::NoAttribute, Some(text)), Type::Nothing);
            return self.zero(program.machine(checked.module[root as usize].ty));
        }
        let place = own.map_or(root, |(_, place)| place);
        let value = self.read_global(place);
        if checked.module[place as usize].loose.is_none() {
            return value;
        }
        let is_set = self.field(value, 0);
        match own {
            Some((class, _)) => {
                let base = checked.known.classes[class as usize].base;
                self.either(is_set, |b| b.field(value, 1), |b| b.look(base, root, lacks))
            }
            None => {
                let text = self.text(lacks());
                self.emit(Op::Check(is_set, Failure::NoAttribute, Some(text)), Type::Nothing);
                self.field(value, 1)
            }
        }
    }

    /// The class in `Name.name` or `cls.name`.
    pub fn owner_class(&mut self, object: ExprId) -> Option<Owner> {
        match self.program.checked.ty(object) {
            Ty::Type(class) => Some(Owner::Known(class)),
            Ty::ClassOf(class) => Some(Owner::Class(class, self.class_value(object))),
            _ => None,
        }
    }

    /// `Name.name` or `cls.name`
    pub fn read_owner(&mut self, owner: Owner, name: Sym) -> Val {
        let words = |class: &str| format!("type object '{class}'");
        match owner {
            Owner::Class(class, value) => self.shared_of(class, name, value, words),
            Owner::Known(class) => match self.program.root(class, name) {
                root if self.program.is_plain(class, root) => self.read_global(root),
                _ => self.read_place(class, name, &words),
            },
        }
    }

    /// `Name.name = value` or `cls.name = value`
    pub fn write_owner(&mut self, owner: Owner, name: Sym, value: Val) {
        match owner {
            Owner::Known(class) => self.write_place(class, name, value),
            Owner::Class(class, number) => {
                self.by_class(class, number, u32::from, |b, class| {
                    b.write_place(class as u16, name, value);
                    None
                });
            }
        }
    }

    fn write_place(&mut self, class: u16, name: Sym, value: Val) {
        let (program, checked) = (self.program, self.program.checked);
        let root = program.root(class, name);
        let place = checked.per_class.place(class, root).unwrap_or(root);
        let variable = &checked.module[place as usize];
        let value = self.fit(value, program.machine(variable.ty));
        let value = match variable.loose {
            Some(loose) => self.with_flag(program.machine(Some(loose)), true, value),
            None => value,
        };
        self.write_global(place, value);
    }

    /// Whether `op=` can work right in the variable of this attribute.
    pub fn is_in_place(&self, owner: Owner, name: Sym) -> bool {
        matches!(owner, Owner::Known(class) if self.program.is_plain(class, self.program.root(class, name)))
    }
}

//! Attributes that an object can lack. Each has a hidden one beside it that says so.

use crate::Constant;
use crate::attributes::NO_PLACE;
use crate::build::Builder;
use typhon_check::Member;
use typhon_ir::*;
use typhon_syntax::{ExprId, Sym};

impl Builder<'_, '_, '_> {
    /// Whether an object lacks an attribute, if one with this class can. `is_own` asks for objects
    /// that show the one of their class, too.
    fn lacks(&mut self, object: Val, class: u16, index: u32, is_own: bool) -> Option<Val> {
        let known = &self.program.checked.known;
        if !(known.can_miss(class, index) || is_own && known.can_lack(class, index)) {
            return None;
        }
        let says = self.by_class(class, object, u32::from, |b, part| {
            let part = part as u16;
            let has_value = !is_own && known.value_in(class, index, part).is_some();
            Some(match known.lack_in(class, index, part).filter(|_| !has_value) {
                Some(lack) => b.get(object, part, lack.at),
                None => b.constant(Constant::Bool(false)),
            })
        });
        says.filter(|&says| self.f.op(says) != Op::Bool(false))
    }

    /// Raises an exception if an object lacks the attribute that code reads or deletes.
    pub fn need_attribute(&mut self, object: Val, class: u16, index: u32, is_delete: bool) {
        let Some(lacks) = self.lacks(object, class, index, is_delete) else { return };
        let (tree, known) = (self.program.tree, &self.program.checked.known);
        let name = known.classes[class as usize].fields[index as usize].name.sym;
        let text = tree.symbols.name(name);
        let text_of = |class: u32| match is_delete && tree.has_slots(known.first_with(class as u16, name).into()) {
            true => text.to_string(),
            false => {
                let class = tree.name_of_class(known.classes[class as usize].name);
                format!("'{class}' object has no attribute '{text}'")
            }
        };
        if let [_, _, ..] = self.shapes_of(class, object)[..] {
            // Only the message asks for the class.
            return self.only_if(lacks, |b| {
                b.rarely(|b| {
                    b.by_class(class, object, u32::from, |b, class| {
                        let never = b.constant(Constant::Bool(false));
                        let text = b.text(text_of(class));
                        b.emit(Op::Check(never, Failure::NoAttribute, Some(text)), Type::Nothing);
                        None
                    })
                });
            });
        }
        let only = self.shapes_of(class, object).first().map_or(class, |&shape| self.program.class_of_shape(shape));
        let is_there = self.not(lacks);
        let text = self.text(text_of(only.into()));
        self.emit(Op::Check(is_there, Failure::NoAttribute, Some(text)), Type::Nothing);
    }

    /// Notes whether an object lacks an attribute from here on.
    pub fn note_lack(&mut self, object: Val, class: u16, index: u32, is_gone: bool) {
        let known = &self.program.checked.known;
        if !known.can_lack(class, index) {
            return;
        }
        self.by_class(class, object, u32::from, |b, part| {
            if let Some(lack) = known.lack_in(class, index, part as u16) {
                let is_gone = b.constant(Constant::Bool(is_gone));
                b.set_part(object, b.program.shape_of_class(part as u16), lack.at, is_gone, true);
            }
            None
        });
    }

    /// `object.name op= value` gives an object its own attribute if it only had the one of its class.
    pub fn gets_own(&mut self, object: Val, class: u16, index: u32) {
        if self.is_in_class(class, index) {
            self.note_lack(object, class, index, false);
        }
    }

    /// Whether some class of such an object has a value for those without their own.
    fn is_in_class(&self, class: u16, index: u32) -> bool {
        let known = &self.program.checked.known;
        known.family(class).any(|part| known.value_in(class, index, part).is_some())
    }

    /// `del object.name`
    pub fn delete_attribute(&mut self, place: ExprId, object: ExprId, name: Sym) {
        let class = self.class_of(object);
        let Some(Member::Field(index)) = self.program.checked.known.classes[class as usize].member(name) else {
            unreachable!("the checker only allows attributes of objects")
        };
        let object = self.owner(object, name, NO_PLACE);
        self.need_attribute(object, class, index, true);
        self.note_lack(object, class, index, true);
        let ty = self.field_type(self.program.shape_of_class(class), index);
        let known = &self.program.checked.known;
        if self.is_in_class(class, index) {
            // The object shows what its class has from here on.
            self.by_class(class, object, u32::from, |b, part| {
                let value = match known.value_in(class, index, part as u16) {
                    Some(value) => b.value(value),
                    None => b.zero(ty),
                };
                let value = b.fit(value, ty);
                b.set_field(object, part as u16, known.field_in(class, index, part as u16), value, false);
                None
            });
        } else if self.holds_objects(ty) {
            let nothing = self.zero(ty);
            self.set_field(object, class, index, nothing, false);
        }
        self.note_order(place, object);
    }
}

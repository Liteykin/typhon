//! Attributes that an object can lack. Each has a hidden one beside it that says so.

use crate::Constant;
use crate::attributes::NO_PLACE;
use crate::build::Builder;
use typhon_abi::near::{ONLY_SHOWN, instead};
use typhon_check::{Member, Near};
use typhon_ir::*;
use typhon_syntax::{ExprId, Sym};

impl<'c> Builder<'_, 'c, '_> {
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
        let shapes = self.shapes_of(class, object);
        if shapes.len() < 2 {
            let only = shapes.first().map_or(class, |&shape| self.program.class_of_shape(shape));
            let (text, near) = self.about_lack(object, (class, only), index, is_delete);
            if near.first().is_none_or(|near| near.index.is_none()) {
                let is_there = self.not(lacks);
                return self.fail_unless(is_there, &text, near.first());
            }
        }
        // Only the message asks for the class.
        self.only_if(lacks, |b| {
            b.rarely(|b| {
                b.by_class(class, object, u32::from, |b, part| {
                    let (text, near) = b.about_lack(object, (class, part as u16), index, is_delete);
                    let mut near = near.iter().peekable();
                    while let Some(maybe) = near.next_if(|near| near.index.is_some()) {
                        let lacks = maybe.index.and_then(|index| b.lacks(object, part as u16, index, true));
                        let never = b.constant(Constant::Bool(false));
                        b.fail_unless(lacks.unwrap_or(never), &text, Some(maybe));
                    }
                    let never = b.constant(Constant::Bool(false));
                    b.fail_unless(never, &text, near.next());
                    None
                })
            });
        });
    }

    /// The message about an object of the class `part` without an attribute of `class`, and what
    /// may have been meant instead.
    fn about_lack(&self, object: Val, (class, part): (u16, u16), index: u32, is_delete: bool) -> (String, &'c [Near]) {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let known = &checked.known;
        let name = known.classes[class as usize].fields[index as usize].name.sym;
        let text = tree.symbols.name(name);
        if is_delete && tree.has_slots(known.first_with(part, name).into()) {
            return (text.to_string(), &[]);
        }
        let is_self = self.is_self(object);
        let near = checked.near.get(&(part, name, is_self)).map_or(&[][..], |near| near);
        let class = tree.name_of_class(known.classes[part as usize].name);
        (format!("'{class}' object has no attribute '{text}'"), near)
    }

    /// Whether a value is the `self` of the method that this is in.
    fn is_self(&self, object: Val) -> bool {
        let tree = self.program.tree;
        let params =
            tree.functions.get(self.scope.function as usize).map(|function| &tree.params[function.params.range()]);
        let is_named = params.and_then(|params| params.first()).is_some_and(|param| tree.name(param.name) == "self");
        is_named && self.vars.get(self.scope.base as usize) == Some(&object)
    }

    /// Raises an `AttributeError`, for which a traceback also shows what was probably meant.
    pub fn fail_unless(&mut self, is_there: Val, text: &str, near: Option<&Near>) {
        let name = text.rsplit('\'').nth(1).unwrap_or_default();
        let near = near.map_or(String::new(), |near| format!("{ONLY_SHOWN}{}", instead(&near.name, name)));
        let text = self.text(format!("{text}{near}"));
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

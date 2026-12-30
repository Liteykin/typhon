//! `object.name op= value` for classes that decide themselves what an attribute is. The functions for
//! that are written by the checker.

use crate::build::Builder;
use typhon_check::Member;
use typhon_ir::Val;
use typhon_syntax::{BinaryOp, Expr, ExprId};

/// What Python says after the name of an attribute that an object has no place for.
pub const NO_PLACE: &str = " and no __dict__ for setting new attributes";

impl Builder<'_, '_, '_> {
    /// Gets the old value, or sets the new one, with a function that asks the methods of the class.
    pub fn change_by_hook(&mut self, place: ExprId, op: BinaryOp, right: ExprId) {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let Expr::Attribute { object, name } = tree[place] else { unreachable!("this is an attribute") };
        let class = self.class_of(object);
        if let (Some(&get), Some(&set), None) =
            (checked.gets.get(&place), checked.sets.get(&place), checked.known.classes[class as usize].member(name))
        {
            let object = self.value(object);
            let old = self.call_function(get, &[object]).expect("it gives the old value");
            let new = self.changed_value(old, place, op, right);
            let wanted = checked.signatures[set as usize].params.last().copied();
            let new = self.fit(new, self.program.machine(wanted));
            self.call_function(set, &[object, new]);
            return;
        }
        let member = self.member(class, name);
        let object = self.owner(object, name, "");
        let old = match (checked.gets.get(&place), member) {
            (Some(&function), _) => self.call_function(function, &[object]).expect("it gives the old value"),
            (None, Member::Field(index)) => {
                self.at(tree.span(place), |b| b.need_attribute(object, class, index, false));
                self.get(object, class, index)
            }
            (None, _) => self.ask(class, name, object, &[]),
        };
        let new = self.changed_value(old, place, op, right);
        match (checked.sets.get(&place), member) {
            (Some(&function), _) => {
                let wanted = checked.signatures[function as usize].params.last().copied();
                let new = self.fit(new, self.program.machine(wanted));
                self.call_function(function, &[object, new]);
            }
            (None, Member::Field(index)) => {
                self.gets_own(object, class, index);
                self.set_field(object, class, index, new, false);
            }
            (None, _) => {
                let setter = tree.setter(name).expect("the checker found it");
                self.dispatch(class, setter, object, &[Some(new)]);
            }
        }
        self.note_order(place, object);
    }

    /// `x.__dict__[index] = value`, where a function finds the place in the object.
    pub fn put_in_dictionary(&mut self, function: u32, (dictionary, index): (ExprId, ExprId), value: Val) {
        let tree = self.program.tree;
        let Expr::Call { args, .. } = tree[dictionary] else { unreachable!("it is the call for `__dict__`") };
        let object = self.side(tree.args[args.start as usize].value);
        let mut given = vec![object];
        // A name that is known before the program runs is part of the function.
        if tree.params(&tree.functions[function as usize]).len() > 2 {
            given.push(self.side(index));
        }
        given.push(value);
        self.call_function(function, &given);
    }

    /// Notes that an object got or lost an attribute here, if somebody asks for their order.
    pub fn note_order(&mut self, place: ExprId, object: Val) {
        if let Some(&function) = self.program.checked.notes.get(&place) {
            self.call_function(function, &[object]);
        }
    }
}

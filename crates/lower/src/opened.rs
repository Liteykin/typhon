//! When files and connections close, and when the `__del__` of an object runs or a weak reference to
//! it ends. An object usually goes away after its last use. These have to stay for as long as a
//! variable has them, because others can see whether they are still there. The same holds for classes
//! of the library that finish something when nobody needs them any more, and for objects whose `id`
//! the program asks for: no other object can have the same one in the meantime.

use crate::Program;
use crate::build::{Builder, UNSET};
use typhon_base::{Set, Source};
use typhon_check::{Ty, Variable};
use typhon_ir::layout::exception;
use typhon_ir::*;
use typhon_syntax::{Name, Sym};

/// The classes of the library whose objects close a file when they go away.
const FILES: [&str; 4] = ["TextIOWrapper", "BufferedReader", "BufferedWriter", "BufferedRandom"];

impl Program<'_, '_> {
    /// Whether an object does something at its end. Generators have their own rules for that.
    fn finishes(&self, class: u16) -> bool {
        let known = &self.checked.known;
        known.classes[class as usize].method(Sym::GIVE_UP).is_some() && !known.waits.contains_key(&class)
    }

    /// The shapes of all objects that are files or lead to some.
    pub fn find_opened(&self) -> Set {
        let is_file = |&class: &u16| {
            let code = &self.tree.classes[class as usize];
            let is_open = code.file as usize == Source::IO && FILES.contains(&self.tree.name(code.name));
            (is_open || self.finishes(class)) && self.is_made(class)
        };
        // A variable has the shape of the first base, whatever the object really is.
        let shape = |class: u16| self.checked.known.root_shape(class).into();
        let mut files: Vec<u32> = (0..self.tree.prelude.classes as u16).filter(is_file).map(shape).collect();
        files.extend(self.checked.told_apart.iter().filter_map(|&ty| match self.machine(Some(ty)) {
            Type::Ref(shape) => Some(u32::from(shape.0)),
            _ => None,
        }));
        let mut opened = self.leading_to(&files);
        opened.add_all(&self.ending);
        opened
    }

    /// The shapes of all objects that end in a way that others can see, or lead to some.
    pub fn find_ending(&self) -> Set {
        let ends: Vec<u32> = self.with_del().map(|class| self.checked.known.root_shape(class).into()).collect();
        let mut ending = self.leading_to(&ends);
        if let (Type::Ref(anything), false) = (Type::Object, ends.is_empty()) {
            ending.insert(anything.0.into());
        }
        ending
    }

    /// What can be the end of an object with a `__del__` or a weak reference to it.
    pub fn find_last(&self) -> Ends {
        if !self.ends {
            return Ends::default();
        }
        let (known, Shapes { reach, circles, .. }) = (&self.checked.known, &self.shapes);
        let leading = |wanted: &Set| {
            let mut found = Set::default();
            (0..).zip(reach).filter(|(_, all)| all.meets(wanted)).for_each(|(shape, _)| found.insert(shape));
            found
        };
        let shapes_of = |classes: &mut dyn Iterator<Item = u16>| {
            let mut found = Set::default();
            for class in classes {
                found.insert(known.root_shape(class).into());
                found.insert(self.shape_of_class(class).0.into());
            }
            found
        };
        let errors: Vec<u16> = (0..known.classes.len() as u16).filter(|&class| known.is_exception(class)).collect();
        let all_errors = shapes_of(&mut errors.iter().copied());
        let ends = shapes_of(&mut self.with_del());
        // An exception that others know can only lead back to itself through what its class adds.
        let leads_back = |&class: &u16| {
            let own = self.layouts()[self.shape_of_class(class).0 as usize].contents().into_iter();
            own.skip(exception::COUNT).any(|ty| match ty {
                Type::Ref(shape) | Type::Value(shape) => reach[shape.0 as usize].meets(&all_errors),
                _ => false,
            })
        };
        let in_circles = leading(&ends).meets(circles) || errors.iter().any(leads_back);
        let mut wanted = all_errors;
        wanted.add_all(&ends);
        let mut shapes = leading(&wanted);
        if let Type::Ref(anything) = Type::Object {
            shapes.insert(anything.0.into());
        }
        Ends { shapes, in_circles }
    }

    fn leading_to(&self, wanted: &[u32]) -> Set {
        let mut found = Set::default();
        if !wanted.is_empty() {
            let leads_to_one = |all: &Set| wanted.iter().any(|&shape| all.has(shape));
            let shapes = (0..).zip(&self.shapes.reach).filter(|(_, all)| leads_to_one(all));
            // Nobody waits for what is in an exception, which goes away after its `except` anyway.
            let is_exception =
                |shape: u32| self.class_with(Shape(shape as u16)).is_some_and(|c| self.checked.known.is_exception(c));
            let is_wanted = |shape: u32| wanted.contains(&shape) || !is_exception(shape);
            shapes.filter(|(shape, _)| is_wanted(*shape)).for_each(|(shape, _)| found.insert(shape));
        }
        found
    }

    /// Whether a function has a variable for an object with a `__del__`.
    pub fn keeps_ending(&self, function: u32) -> bool {
        let variables = self.checked.functions.get(function as usize);
        let is_ending = |ty: Option<Ty>| matches!(self.machine(ty), Type::Ref(shape) | Type::Value(shape) if self.ending.has(shape.0.into()));
        self.ends && variables.is_some_and(|all| all.iter().any(|v| is_ending(v.loose.or(v.ty))))
    }
}

impl Builder<'_, '_, '_> {
    /// Makes sure that the file of an object isn't closed before this point.
    pub fn keep_open(&mut self, value: Val) {
        self.each_open(value, false, Routine::KeepOpen);
    }

    /// The end of a call that keeps its arguments until then. Python starts with the last one.
    pub fn let_go_of(&mut self, args: &[Val]) {
        if self.program.ends && self.reachable {
            args.iter().rev().for_each(|&arg| self.each_open(arg, true, Routine::KeepOpen));
        }
    }

    /// Calls a routine with each object in a value that can have a file or a `__del__`, or only with
    /// the latter.
    fn each_open(&mut self, value: Val, ends: bool, routine: Routine) {
        if value == UNSET {
            return;
        }
        let wanted = if ends { &self.program.ending } else { &self.program.opened };
        match self.f.ty(value) {
            Type::Ref(shape) if wanted.has(shape.0.into()) => {
                self.routine(routine, &[value], Type::Nothing);
            }
            Type::Value(shape) if wanted.has(shape.0.into()) => {
                let layout = &self.program.layouts()[shape.0 as usize];
                let (last, is_tuple) = (layout.fields().len() as u32 - 1, layout.is_tuple());
                for index in 0..=last {
                    // A tuple lets go of its last item first.
                    let part = self.field(value, if is_tuple { last - index } else { index });
                    self.each_open(part, ends, routine);
                }
            }
            _ => {}
        }
    }

    /// Leaves what the variables of the current function have to the exception that leaves it. The
    /// traceback has them in Python.
    pub fn leave_behind(&mut self) {
        let base = self.scope.base as usize;
        for number in (0..self.own_variables().len()).rev() {
            if self.is_named(&self.own_variables()[number]) && base + number < self.vars.len() {
                self.each_open(self.vars[base + number], true, Routine::LeaveBehind);
            }
        }
    }

    /// The variables that [`Builder::leave_behind`] is about.
    pub fn slots_left_behind(&self) -> Vec<u32> {
        let base = self.scope.base as usize;
        let variables = if self.program.ends { self.own_variables() } else { &[] };
        let is_kept = |(number, variable): &(usize, &Variable)| {
            let is_later = variable.shared || variable.cell.is_some() || variable.loose.is_some();
            let is_there = self.vars.get(base + number).is_some_and(|&value| value != UNSET || !is_later);
            is_there && self.is_named(variable) && self.can_end(self.program.machine(variable.ty))
        };
        variables.iter().enumerate().filter(is_kept).map(|(number, _)| (base + number) as u32).collect()
    }

    /// Lets an object do what its `__del__` says. Nobody can catch an exception from there, so it is
    /// only printed.
    pub fn end_object(&mut self, class: u16, object: Val) {
        if !self.program.checked.ends_early.has(class.into()) {
            let was_complete = self.routine(Routine::WasComplete, &[], Type::Bool);
            let text = self
                .text("looking at an object in its `__del__` after its `__init__` failed is not supported yet".into());
            self.emit(Op::Check(was_complete, Failure::NotYet, Some(text)), Type::Nothing);
        }
        let method = self.program.checked.known.classes[class as usize].method(Sym::DEL).expect("it has one");
        let name = self.program.full_name(method);
        self.ignoring(&format!("Exception ignored while calling deallocator <function {name}>:\n"), |b| {
            b.call_function(method, &[object]);
        });
    }

    /// Tells the runtime what the variables of all modules have when the program ends.
    pub fn hand_over_variables(&mut self) {
        let checked = self.program.checked;
        for number in self.in_order(&checked.module) {
            let variable = &checked.module[number];
            let ty = self.program.whole.globals[number];
            if !variable.shared || !self.is_named(variable) || !self.can_end(ty) {
                continue;
            }
            let value = self.emit(Op::Load(number as u32), ty);
            let value = if variable.loose.is_some() { self.field(value, 1) } else { value };
            let object = self.boxed(value);
            self.routine(Routine::IsLast, &[object], Type::Nothing);
        }
    }

    /// Whether an object of this type can have one with a `__del__`.
    pub fn can_end(&self, ty: Type) -> bool {
        matches!(ty, Type::Ref(shape) | Type::Value(shape) if self.program.ending.has(shape.0.into()))
    }

    /// Whether an object of this type can have a file.
    pub fn can_be_open(&self, ty: Type) -> bool {
        matches!(ty, Type::Ref(shape) | Type::Value(shape) if self.program.opened.has(shape.0.into()))
    }

    /// Gives the variables that will have files an empty value from the start. Then every path
    /// leads the file to the end of the function, even if only one of them opens it.
    pub fn prepare_opened(&mut self, params: usize) {
        for number in params..self.own_variables().len() {
            let variable = &self.own_variables()[number];
            let is_elsewhere = variable.shared || variable.cell.is_some() || variable.loose.is_some();
            if !self.is_named(variable) {
                continue;
            }
            let (ty, slot) = (self.program.machine(variable.ty), self.scope.base as usize + number);
            if !is_elsewhere && self.can_be_open(ty) && self.vars[slot] == UNSET {
                self.vars[slot] = self.zero(ty);
            }
        }
    }

    /// A name that gets values of several types is a single variable in Python, but one for each type
    /// here. So when one of them gets a value, the others let go of what they have.
    pub fn empty_others(&mut self, name: Name) {
        for other in self.namesakes(name) {
            let nothing = self.without_value(other).unwrap_or_else(|| self.zero(self.variable_type(other)));
            self.keep_in_variable(other, nothing);
        }
    }

    /// The other variables of the current function with the same name, if it matters when they change.
    pub fn namesakes(&self, name: Name) -> Vec<Name> {
        if !self.program.ends {
            return vec![];
        }
        let (tree, first) = (self.program.tree, self.program.tree.first_life(name.sym));
        let is_one = |v: &&Variable| {
            v.sym != name.sym && tree.first_life(v.sym) == first && self.can_end(self.program.machine(v.ty))
        };
        self.own_variables().iter().filter(is_one).map(|v| Name { sym: v.sym, at: v.first }).collect()
    }

    /// The same for all variables of the current function. Python starts with the last one.
    pub fn keep_all_open(&mut self) {
        if self.program.opened != Set::default() {
            let base = self.scope.base as usize;
            for number in self.in_order(self.own_variables()).into_iter().rev() {
                if self.is_named(&self.own_variables()[number]) {
                    self.keep_open(self.vars[base + number]);
                }
            }
        }
    }

    /// The numbers of variables in the order of Python, where all with the same name are one.
    fn in_order(&self, variables: &[Variable]) -> Vec<usize> {
        let place = |&number: &usize| {
            let sym = variables[number].sym;
            let first = self.program.tree.first_life(sym);
            let is_first = |variable: &Variable| variable.sym == first;
            if first == sym { number } else { variables.iter().position(is_first).unwrap_or(number) }
        };
        let mut order: Vec<usize> = (0..variables.len()).collect();
        order.sort_by_key(place);
        order
    }

    /// Whether the program can still use a variable later. It can't if a comprehension has it, or
    /// if it only has a value until that is taken apart.
    fn is_named(&self, variable: &Variable) -> bool {
        let name = self.program.tree.symbols.name(variable.sym);
        !variable.hidden && name.chars().all(|c| c == '_' || c.is_alphanumeric())
    }
}

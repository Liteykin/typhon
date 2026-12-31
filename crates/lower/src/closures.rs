//! Functions as values: how they are made, what they take along, and how they are called.
//!
//! What a function takes along are the attributes of its object. As long as everybody knows
//! which function it is, a few of them are just values in registers, and a call goes straight
//! to it. An object on the heap is only needed where any of several functions can be.

use crate::build::Builder;
use crate::calls::Callee;
use crate::{Constant, Program};
use typhon_check::{Model, Ty, Use, Variable};
use typhon_ir::layout::FIELDS;
use typhon_ir::*;
use typhon_syntax::{Arg, ClassKind, Expr, ExprId, Function as Code, Given, MethodKind, Name, Param, StmtKind, Sym};

/// Where a variable lives.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Home {
    /// In [`Builder::vars`].
    Slot(u32),
    /// In memory, as a variable of the module.
    Module(u32),
    /// In an object that several functions have in common, which is in this slot.
    Cell { slot: u32, class: u16, is_own: bool },
}

impl Program<'_, '_> {
    /// What Python calls the type of the functions of a class, if that is certain.
    pub fn kind_of_function(&self, class: u16) -> Option<&'static str> {
        let tree = self.tree;
        let is_library = |file: u32| typhon_base::Source::is_library(file as usize);
        let code = &tree.functions[tree.classes[class as usize].methods.0 as usize];
        if !code.remarks.is_hidden || !code.inner.is_some_and(|inner| inner.is_alone) {
            return (!is_library(code.file)).then_some("function");
        }
        // It only calls what stands in the place of a value.
        let StmtKind::Return(Some(call)) = tree[code.body.0].kind else { return None };
        match tree[call] {
            Expr::Method { name, args } => {
                let of = self.checked.ty(tree.args[args.start as usize].value);
                let class = match of {
                    Ty::Class(class) | Ty::Type(class) | Ty::ClassOf(class) => class,
                    Ty::BuiltIn(_) => return None,
                    _ => return Some("builtin_function_or_method"),
                };
                let function = self.checked.known.classes[class as usize].method(name)?;
                let code = &tree.functions[function as usize];
                let has_object = match code.kind {
                    MethodKind::Static => false,
                    MethodKind::Class => true,
                    MethodKind::Object | MethodKind::Property => matches!(of, Ty::Class(_)),
                };
                (!is_library(code.file)).then_some(if has_object { "method" } else { "function" })
            }
            Expr::Call { callee, .. } => match self.checked.scope.get(callee) {
                Use::Class(_) => Some("type"),
                Use::Function(function) => (!is_library(tree.functions[function as usize].file)).then_some("function"),
                _ => None,
            },
            _ => None,
        }
    }

    /// The type of a parameter. In a `lambda`, nobody writes it down.
    pub fn type_of_param(&self, param: &Param) -> Type {
        self.machine(Some(self.ty_of_param(param)))
    }

    /// The same for the checker's type.
    pub fn ty_of_param(&self, param: &Param) -> Ty {
        // Only the signature knows what is written as `int | None`.
        let Some(ty) = param.ty.map(|ty| self.own_type(ty)).filter(|&ty| ty != Ty::Unknown) else {
            let mut functions = self.tree.functions.iter().zip(&self.checked.signatures);
            let place = |code: &Code| self.tree.params(code).iter().position(|p| p.name == param.name);
            let found = functions.find_map(|(code, signature)| Some(signature.params[place(code)?]));
            // A class can have a parameter for each of its attributes.
            let mut fields = self.checked.known.classes.iter().flat_map(|class| &class.fields);
            let found = found.or_else(|| fields.find(|field| field.name == param.name)?.ty);
            return found.expect("some function or class has it");
        };
        ty
    }

    /// The shape that all functions have in common, if there are any that are values.
    pub(crate) fn functions(&self) -> Option<Shape> {
        self.checked.known.shape(Ty::Function(0)).filter(|_| !self.checked.known.takers.is_empty()).map(Shape)
    }

    /// Whether objects with this type are used as functions somewhere.
    pub(crate) fn is_called(&self, ty: Type) -> bool {
        let known = &self.checked.known;
        let mut takers = known.takers.iter().flatten().map(|&class| Ty::Class(class));
        takers.any(|class| !known.is_function(class) && self.machine(Some(class)) == ty)
    }

    /// Whether a shape is the one of a function's objects.
    pub(crate) fn is_function(&self, shape: Shape) -> bool {
        self.class_with(shape)
            .is_some_and(|class| self.checked.known.classes[class as usize].kind == ClassKind::Function)
    }
}

impl Builder<'_, '_, '_> {
    pub fn home(&self, name: Sym) -> Home {
        let checked = self.program.checked;
        match self.locals.resolve(&checked.scope, name) {
            Use::Local(number) => {
                let slot = self.scope.base + number;
                let cell = self.own_variables()[number as usize].cell;
                cell.map_or(Home::Slot(slot), |class| Home::Cell {
                    slot,
                    class: class as u16,
                    is_own: !self.is_taken(self.scope.function, number),
                })
            }
            Use::Global(number) if checked.module[number as usize].shared => Home::Module(number),
            Use::Global(number) => Home::Slot(number),
            _ => unreachable!("only variables can be set"),
        }
    }

    /// The variables of the current function, or of the module if this is its code.
    pub fn own_variables(&self) -> &[Variable] {
        let checked = self.program.checked;
        checked.functions.get(self.scope.function as usize).unwrap_or(&checked.module)
    }

    /// Where a variable is, if only the current function has it.
    pub fn slot(&self, name: Name) -> Option<u32> {
        if let Home::Slot(slot) = self.home(name.sym) { Some(slot) } else { None }
    }

    /// Whether a function got a variable from the one around it.
    fn is_taken(&self, function: u32, number: u32) -> bool {
        let code = &self.program.tree.functions[function as usize];
        code.inner.is_some_and(|inner| (code.params.len..code.params.len + inner.taken.len).contains(&number))
    }

    fn is_late(&self, class: u16) -> bool {
        self.program.checked.late.has(class.into())
    }

    pub fn read_cell(&mut self, name: Sym, slot: u32, class: u16, is_own: bool) -> Val {
        let (cell, shape) = (self.vars[slot as usize], self.program.shape_of_class(class));
        let is_loose = || match self.locals.get(name) {
            Some(number) => self.own_variables()[number as usize].loose.is_some(),
            None => false,
        };
        if is_own && is_loose() {
            let is_set = self.get_part(cell, shape, 1);
            self.has_to_be_set(Name { sym: name, at: self.place.span.lo }, is_set);
        } else if !is_own && self.is_late(class) {
            let is_set = self.get_part(cell, shape, 1);
            let name = self.program.tree.symbols.name(name);
            let text = format!(
                "cannot access free variable '{name}' where it is not associated with a value in enclosing scope"
            );
            let text = self.text(text);
            self.emit(Op::Check(is_set, Failure::NotSet, Some(text)), Type::Nothing);
        }
        self.get_part(cell, shape, 0)
    }

    pub fn write_cell(&mut self, slot: u32, class: u16, value: Val) {
        let (cell, shape) = (self.vars[slot as usize], self.program.shape_of_class(class));
        self.set_part(cell, shape, 0, value, false);
        if self.is_late(class) {
            let yes = self.constant(Constant::Bool(true));
            self.set_part(cell, shape, 1, yes, false);
        }
    }

    /// Python takes the name of an exception away again after its `except`.
    pub fn empty_cell(&mut self, slot: u32, class: u16) {
        let (cell, shape) = (self.vars[slot as usize], self.program.shape_of_class(class));
        let nothing = self.zero(self.field_type(shape, 0));
        self.set_part(cell, shape, 0, nothing, false);
        let no = self.constant(Constant::Bool(false));
        self.set_part(cell, shape, 1, no, false);
    }

    /// Gives a function what it has taken along, and makes the cells of its own variables.
    /// Its parameters are there already.
    pub fn enter_taken(&mut self, function: u32) {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let params = tree.functions.get(function as usize).map_or(0, |code| code.params.len as usize);
        for number in 0..self.own_variables().len() {
            let variable = &self.own_variables()[number];
            if variable.loose.is_some()
                && !variable.hidden
                && let name = variable.name()
                && let Some(slot) = self.slot(name)
                && let Some(nothing) = self.without_value(name)
            {
                let is_param = number < params;
                self.vars[slot as usize] =
                    if is_param { self.with_name_set(name, self.vars[slot as usize]) } else { nothing };
            }
        }
        self.prepare_opened(params);
        let Some(code) = tree.functions.get(function as usize) else { return };
        let base = self.scope.base as usize;
        let (count, taken) = (code.params.len, code.inner.map_or(0, |inner| inner.taken.len));
        if let (1.., Some(class)) = (taken, code.object) {
            let object = self.vars[base];
            for index in 0..taken {
                let value = self.get(object, class as u16, index);
                let is_measured = self.program.measured.has(function);
                self.vars[base + (count + index) as usize] = if is_measured { self.hide(value) } else { value };
            }
        }
        for cell in &tree.taken[code.cells.range()] {
            let (Some(class), Some(number)) = (cell.cell, self.locals.get(cell.name.sym)) else { continue };
            let is_param = number < count;
            let (shape, ty) =
                (self.program.shape_of_class(class as u16), self.program.machine(Some(Ty::Class(class as u16))));
            let first = match is_param {
                true => self.vars[base + number as usize],
                false => self.zero(self.field_type(shape, 0)),
            };
            let object = self.new_object(shape, ty);
            self.set_part(object, shape, 0, first, true);
            if self.is_late(class as u16) {
                let is_set = self.constant(Constant::Bool(is_param));
                self.set_part(object, shape, 1, is_set, true);
            }
            self.vars[base + number as usize] = object;
        }
        debug_assert!(checked.functions.len() > function as usize);
    }

    /// `def` inside of other code, or `lambda`: the function with all that it needs later.
    pub fn closure(&mut self, function: u32, defaults: typhon_syntax::List) -> Val {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let code = &tree.functions[function as usize];
        let (inner, class) = (code.inner.expect("it is inside"), code.object.expect("it is a value"));
        // Python computes the defaults before anything else.
        let defaults: Vec<Val> =
            tree.items[defaults.range()].iter().skip(1).step_by(2).map(|&value| self.side(value)).collect();
        let mut parts = vec![];
        for (taken, ty) in tree.taken[inner.taken.range()].iter().zip(&checked.taken[inner.taken.range()]) {
            let value = match self.home(taken.name.sym) {
                Home::Cell { slot, .. } if taken.cell.is_some() => self.vars[slot as usize],
                _ => self.read(taken.name),
            };
            parts.push(self.fit(value, self.program.machine(*ty)));
        }
        parts.extend(defaults);
        let (shape, ty) =
            (self.program.shape_of_class(class as u16), self.program.machine(Some(Ty::Class(class as u16))));
        // Somebody compares it, and each run of a `def` makes another function.
        if parts.is_empty() && ty.is_ref() && !code.remarks.is_hidden && code.remarks.operator.is_none() {
            return self.new_object(shape, ty);
        }
        self.function_object(class as u16, &parts)
    }

    /// The object of a function that has these attributes.
    pub fn function_object(&mut self, class: u16, parts: &[Val]) -> Val {
        let (shape, ty) = (self.program.shape_of_class(class), self.program.machine(Some(Ty::Class(class))));
        if let Type::Value(_) = ty {
            return self.group(shape, parts);
        }
        if parts.is_empty() {
            return self.emit(Op::Whole(shape), ty);
        }
        let object = self.new_object(shape, ty);
        for (index, &part) in (0..).zip(parts) {
            self.set_part(object, shape, index, part, true);
        }
        object
    }

    /// The same function where any other can be too, or where everybody knows that it is this one.
    pub fn as_function(&mut self, value: Val, wanted: Type) -> Option<Val> {
        match (self.f.ty(value), wanted) {
            (Type::Value(shape), Type::Ref(_)) if self.program.is_function(shape) => {
                let object = self.new_object(shape, wanted);
                self.emit(Op::Set(object, FIELDS, value), Type::Nothing);
                Some(object)
            }
            (Type::Ref(_), Type::Value(shape)) if self.program.is_function(shape) => {
                let count = self.program.layouts()[shape.0 as usize].fields().len() as u32;
                let parts: Vec<Val> = (0..count).map(|index| self.get_part(value, shape, index)).collect();
                Some(self.group(shape, &parts))
            }
            // An object with a `__call__` is a function too, or was one until now.
            (Type::Ref(from), Type::Ref(to))
                if [from, to].into_iter().any(|shape| Some(shape) == self.program.functions()) =>
            {
                Some(self.emit(Op::Unary(Unary::Known, value), wanted))
            }
            _ => None,
        }
    }

    /// The shapes of all functions that can be anywhere, and of all objects that are used as one.
    pub fn all_takers(&self, object: Val) -> Vec<u16> {
        let known = &self.program.checked.known;
        // Not every function goes through a type for functions.
        let functions = (0..known.classes.len() as u16).filter(|&class| known.is_function(Ty::Class(class)));
        let all = known.takers.iter().flatten().copied().chain(functions);
        let made = all.filter(|&class| self.program.is_made(class));
        let mut shapes: Vec<u16> = made.map(|class| self.program.shape_of_class(class).0).collect();
        shapes.sort_unstable();
        shapes.dedup();
        self.possible(object, shapes)
    }

    /// The shapes of the functions that can be in a place with this type.
    pub fn takers(&self, number: u16, object: Val) -> Vec<u16> {
        let takers = self.program.checked.known.takers[number as usize].iter();
        let made = takers.filter(|&&class| self.program.is_made(class));
        self.possible(object, made.map(|&class| self.program.shape_of_class(class).0).collect())
    }

    /// What a parameter is that a call leaves out. A function that isn't at the top of a module
    /// has taken that along, unless it is a constant.
    pub fn default_of(&mut self, function: u32, object: Val, param: &Param) -> Option<Val> {
        let tree = self.program.tree;
        let default = param.default?;
        let code = &tree.functions[function as usize];
        if let (Expr::Name(name), Some(class), Some(_)) = (tree[default], code.object, code.inner) {
            let fields = &self.program.checked.known.classes[class as usize].fields;
            if let Some(index) = fields.iter().position(|field| field.name.sym == name) {
                return Some(self.get(object, class as u16, index as u32));
            }
        }
        Some(self.value_of_default(default))
    }

    /// `value(...)` for a function, or for an object that has `__call__`.
    pub fn call_value(&mut self, id: ExprId, value: Val, args: &[Arg]) -> Option<Val> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        match checked.called[&id] {
            ty if checked.known.is_held(ty) => self.call_held(id, value, args),
            ty @ Ty::Class(class) => {
                let object = self.fit(value, self.program.machine(Some(ty)));
                let function = checked.known.classes[class as usize].method(Sym::CALL).expect("the checker found it");
                let code = &tree.functions[function as usize];
                let given =
                    self.given(Callee::Function(function), &tree.params(code)[code.class.is_some() as usize..], args);
                let value = self.dispatch(class, Sym::CALL, object, &given);
                self.options = None;
                value
            }
            Ty::Function(number) => self.call_any(number, value, args),
            Ty::ClassOf(class) => Some(self.construct_any(id, class, value, args)),
            ty if checked.known.classes_of(ty).is_none() => self.call_unclear(id, value, ty, args),
            ty @ Ty::Union(_) => {
                let wanted = self.program.ty(id);
                Some(self.value_by_type(value, ty, &mut |b, found| {
                    let Some((value, Ty::ClassOf(class))) = found else { unreachable!("the checker made sure of it") };
                    let object = b.construct_any(id, class, value, args);
                    b.fit(object, wanted)
                }))
            }
            _ => unreachable!("the checker only allows calls of these"),
        }
    }

    /// The same for anything that isn't just a name or an attribute. It is the first of `args`.
    pub fn apply(&mut self, id: ExprId, args: typhon_syntax::List) -> Option<Val> {
        let (callee, args) = self.program.tree.args[args.range()].split_first().expect("what is called comes first");
        let value = self.value(callee.value);
        self.call_value(id, value, args)
    }

    /// `value(...)` for any function with a type.
    fn call_any(&mut self, number: u16, object: Val, args: &[Arg]) -> Option<Val> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let signed = checked.known.signed(Ty::Function(number)).expect("this is the type of functions");
        let object = self.fit(object, self.program.machine(Some(Ty::Function(number))));
        let values = self.all_arguments(signed.like, &signed.params, args);
        let returns = (signed.returns != Ty::None).then(|| self.program.machine(Some(signed.returns)));
        let shapes = self.takers(number, object);
        if shapes.is_empty() {
            // No function like this will ever exist.
            self.f.is_unused = true;
            return self.never(returns);
        }
        self.by_shape(object, &shapes, &|class| class.into(), |b, class| {
            let class = class as u16;
            let function = checked.known.callee(class).expect("it is a function").function;
            let code = &tree.functions[function as usize];
            let hidden = code.class.is_some() as usize;
            let mut all = vec![object; hidden];
            let mut given = values.iter().copied();
            // There is one value for each parameter already, if they are those of this function.
            let is_own = signed.like.is_some_and(|like| like.is_whole(function));
            for param in &tree.params(code)[hidden..] {
                let next = match param.given {
                    _ if is_own => given.next(),
                    Given::All => {
                        let rest: Vec<Val> = given.by_ref().collect();
                        Some(b.whole_of(function, &rest))
                    }
                    Given::Rest => {
                        let rest: Vec<Val> = given.by_ref().collect();
                        Some(b.list_of(b.program.type_of_param(param), &rest))
                    }
                    Given::Parts => {
                        let ty = b.program.type_of_param(param);
                        let count = b.tuple_parts(ty).expect("the checker knows all of them").len();
                        let rest: Vec<Val> = given.by_ref().take(count).collect();
                        Some(b.tuple(ty, &rest))
                    }
                    Given::ByName | Given::Here => None,
                    Given::Others => Some(b.map_of(b.program.type_of_param(param), None)),
                    _ => given.next(),
                };
                all.push(match next {
                    Some(value) => value,
                    None => b.default_of(function, object, param).expect("the checker counted the arguments"),
                });
            }
            let value = b.call_function(function, &all);
            let ty = returns?;
            if !b.reachable {
                return value.or_else(|| Some(b.zero(ty)));
            }
            Some(match value {
                Some(value) => b.fit(value, ty),
                None => b.zero(ty),
            })
        })
    }

    /// One value for each parameter of a function that takes what `like` takes.
    pub fn all_arguments(&mut self, like: Option<Model>, types: &[Ty], args: &[Arg]) -> Vec<Val> {
        let tree = self.program.tree;
        let mut values: Vec<Val> = vec![];
        if let Some(like) = like.filter(|_| !tree.passes_all(args)) {
            let code = &tree.functions[like.function as usize];
            let (first, args) = args.split_at(like.more);
            values.extend(first.iter().map(|arg| self.value(arg.value)));
            let params = &tree.params(code)[code.class.is_some() as usize + like.left_out..];
            values.extend(self.arguments(Callee::Function(like.function), params, args));
        } else {
            for arg in args {
                if let Expr::Spread(items) = tree[arg.value] {
                    values.extend(self.parts_of(items));
                } else {
                    values.push(self.value(arg.value));
                }
            }
        }
        for (value, &ty) in values.iter_mut().zip(types) {
            *value = self.fit(*value, self.program.machine(Some(ty)));
        }
        values
    }

    /// All parts of the tuple in `f(*items)`.
    pub fn parts_of(&mut self, items: ExprId) -> Vec<Val> {
        let whole = self.value(items);
        let count = self.tuple_parts(self.f.ty(whole)).expect("the checker allows only tuples").len();
        (0..count as u32).map(|index| self.field(whole, index)).collect()
    }

    /// The `args` of a function with `*args: P.args`, from one value for each parameter.
    pub fn whole_of(&mut self, function: u32, values: &[Val]) -> Val {
        let ty = *self.program.whole.signatures[function as usize].params.last().expect("it has this one");
        self.tuple(ty, values)
    }

    /// Goes on after a place that nothing gets to, with a value that nobody sees.
    pub fn never(&mut self, returns: Option<Type>) -> Option<Val> {
        self.end(End::Never);
        let dead = self.new_block();
        self.start_dead(dead);
        self.end(End::Never);
        returns.map(|ty| self.zero(ty))
    }
}

//! `__new__`, and objects that nobody has filled in yet.

use crate::build::Builder;
use crate::calls::Callee;
use typhon_check::Ty;
use typhon_ir::*;
use typhon_syntax::{Arg, Expr, ExprId, Param, Sym};

impl Builder<'_, '_, '_> {
    /// `object.__new__(cls)`, `super().__new__(cls, ...)` and `Name.__new__(cls, ...)`. The search
    /// for the method starts with the class `above`.
    pub fn make_empty(&mut self, above: Option<u16>, args: &[Arg]) -> Option<Val> {
        let checked = self.program.checked;
        let (own, rest) = args.split_first().expect("the checker wants a class");
        let (class, kind) = match checked.ty(own.value) {
            Ty::Type(class) => (class, self.int(self.program.shape_of_class(class).0.into())),
            Ty::ClassOf(class) => (class, self.class_value(own.value)),
            _ => unreachable!("the checker wants a class"),
        };
        if let Some(function) = above.and_then(|above| checked.known.classes[above as usize].method(Sym::NEW)) {
            let object = self.call_directly(function, Some(kind), rest);
            return self.of_own_class(function, class, object);
        }
        Some(self.for_any_class(class, kind, Self::empty_object))
    }

    /// An object that only has what its class says about it.
    fn empty_object(&mut self, class: u16) -> Val {
        let known = &self.program.checked.known.classes[class as usize];
        let shape = self.program.shape_of_class(class);
        let object = self.new_object(shape, self.program.machine(Some(Ty::Class(class))));
        for (index, field) in (0..).zip(&known.fields) {
            let ty = self.field_type(shape, index);
            // What a call makes is only for `__init__`.
            let default = field.default.filter(|&id| !matches!(self.program.tree[id], Expr::Call { .. }));
            let first = match default {
                Some(default) => self.value(default),
                None => self.zero(ty),
            };
            self.set_part(object, shape, index, first, true);
        }
        self.note_begin(class, object);
        self.note_complete(class, object);
        object
    }

    /// What making an object of a class takes, and who fills it in.
    pub fn taken_by(&self, class: u16, init: Option<u32>) -> (Callee, Vec<Param>) {
        let (tree, known) = (self.program.tree, &self.program.checked.known.classes[class as usize]);
        match init {
            Some(init) => {
                let params = tree.params(&tree.functions[init as usize]).get(1..);
                (Callee::Function(init), params.unwrap_or_default().to_vec())
            }
            None => {
                let fields = &known.fields[..known.taken.unwrap_or(0) as usize];
                (Callee::Init(class), fields.iter().map(|field| field.as_param()).collect())
            }
        }
    }

    /// `Name(...)` for a class with a `__new__`.
    pub fn construct_by_new(&mut self, id: ExprId, class: u16, new: u32, args: &[Arg]) -> Val {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let has_init = |class: u16| {
            let known = &checked.known.classes[class as usize];
            known.init.is_some() || known.taken.is_some()
        };
        let before = self.wholes.len();
        if has_init(class) {
            // Both get the same arguments, which are only computed once.
            for arg in args {
                let value = if let Expr::Spread(items) = tree[arg.value] { items } else { arg.value };
                let computed = self.value_or_nothing(value);
                self.wholes.push((value, computed));
            }
        }
        let kind = self.class_of_method(new, class);
        let object = self.call_directly(new, kind, args).unwrap_or_else(|| self.emit(Op::Null, Type::Text));
        let Some(Ty::Class(found)) = checked.signatures[new as usize].returns else {
            self.wholes.truncate(before);
            return object;
        };
        let init = |class: u16| checked.known.classes[class as usize].init;
        if checked.gives_new.contains(&new) {
            let object = self.fit(object, self.program.machine(Some(Ty::Class(class))));
            if has_init(class) && self.reachable {
                self.fill_in(class, object, args);
            }
            self.wholes.truncate(before);
            return object;
        }
        let is_below = checked.known.is_below(class, found);
        if is_below && class != found && self.reachable {
            let holds = self.is_instance(object, found, &[class]);
            self.check(holds, Failure::NotOwnClass);
        }
        let ty = if is_below { class } else { found };
        let object = self.fit(object, self.program.machine(Some(Ty::Class(ty))));
        if self.reachable {
            // Python calls the `__init__` of whatever class the object has.
            let of = |part: u16| match () {
                () if !checked.known.is_below(part, class) => u32::MAX,
                () if part != class && init(part) == init(class) => class.into(),
                () => part.into(),
            };
            self.by_class(ty, object, of, |b, part| {
                if part == u32::MAX || !has_init(part as u16) {
                    return None;
                }
                if checked.no_init.contains(&(id, part as u16)) {
                    let text = "calling an `__init__` that takes other arguments is not supported yet";
                    b.fails(Failure::NotYet, text);
                    return None;
                }
                let object = b.fit(object, b.program.machine(Some(Ty::Class(part as u16))));
                b.fill_in(part as u16, object, args);
                None
            });
        }
        self.wholes.truncate(before);
        object
    }

    /// Does what `__init__` does for an object that is there already.
    fn fill_in(&mut self, class: u16, object: Val, args: &[Arg]) {
        let known = &self.program.checked.known.classes[class as usize];
        let (callee, taken) = self.taken_by(class, known.init);
        let mut values = self.arguments(callee, &taken, args);
        if let Some(init) = known.init {
            values.insert(0, object);
            self.call_function(init, &values);
            return;
        }
        for field in &known.fields[values.len()..] {
            values.push(self.value(field.default.expect("nothing else sets it")));
        }
        for (index, value) in (0..).zip(values) {
            self.set_field(object, class, index, value, false);
            self.note_lack(object, class, index, false);
        }
        if let Some(post) = known.method(Sym::POST_INIT) {
            self.call_function(post, &[object]);
        }
    }
}

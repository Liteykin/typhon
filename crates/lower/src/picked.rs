//! Classes as values. Such a value is the number of the shape that objects of the class have, so
//! choosing a method for it works like choosing one for an object.

use crate::build::Builder;
use crate::forms::name_of_class;
use crate::text::Piece;
use crate::{Constant, Program};
use typhon_check::{Checked, Ty};
use typhon_ir::{Failure, Op, Order, Type, Val};
use typhon_syntax::{Arg, Builtin, ClassKind, CompareOp, Expr, ExprId, MethodKind, Sym, Tree};

/// Whether a function is a class method.
pub fn is_of_class(tree: &Tree, function: u32) -> bool {
    tree.functions.get(function as usize).is_some_and(|f| f.kind == MethodKind::Class)
}

/// For each function, whether it needs to be told which class it was called on. Most class methods
/// belong to a class that nothing is based on, or never look at it.
pub fn which_pick(tree: &Tree, checked: &Checked) -> Vec<bool> {
    let looks = |(number, code): (u32, &typhon_syntax::Function)| {
        let Some(class) = code.class.filter(|_| is_of_class(tree, number)) else { return false };
        let Some(own) = tree.params(code).first() else { return false };
        checked.known.family(class as u16).nth(1).is_some()
            && tree.exprs[code.exprs.0 as usize..code.exprs.1 as usize].iter().any(|expr| match *expr {
                Expr::Name(name) => name == own.name.sym,
                Expr::Call { callee, .. } => callee == own.name.sym || callee == Sym::of(Builtin::Super),
                _ => false,
            })
    };
    (0..).zip(&tree.functions).map(looks).collect()
}

impl Program<'_, '_> {
    /// How Python writes a class.
    pub fn text_of_class(&self, class: u16) -> String {
        let class = &self.tree.classes[class as usize];
        if class.is_enum() {
            let kind = if class.is_flag { "flag" } else { "enum" };
            return format!("<{kind} '{}'>", self.tree.name(class.name));
        }
        format!("<class '{}'>", name_of_class(self.tree, class))
    }
}

impl Builder<'_, '_, '_> {
    /// The class of an object, or of a value that is a class already.
    pub fn picked(&mut self, value: Val, class: u16) -> Val {
        match self.f.ty(value) {
            Type::Int => value,
            Type::Value(_) => self.int(self.program.shape_of_class(class).0.into()),
            _ => match self.shapes_of(class, value)[..] {
                [shape] => self.int(shape.into()),
                _ => self.shape(value),
            },
        }
    }

    /// What `Name.method()` tells a class method about its class. Any other method gets its object
    /// as an argument, if it has one.
    pub fn class_of_method(&mut self, function: u32, class: u16) -> Option<Val> {
        let shape = self.program.shape_of_class(class).0;
        is_of_class(self.program.tree, function).then(|| self.int(shape.into()))
    }

    /// The result of a method of `class`. If one of its bases has the method and promises `Self`,
    /// that is an object of this class, which nobody has tested yet.
    pub fn of_own_class(&mut self, function: u32, class: u16, value: Option<Val>) -> Option<Val> {
        let tree = self.program.tree;
        let code = &tree.functions[function as usize];
        let base = code.class.filter(|&base| base != class.into() && code.returns.is_some_and(|ty| tree.is_own(ty)));
        let (Some(base), Some(object), true) = (base, value, self.reachable) else { return value };
        let is_own = |b: &mut Self| b.is_instance(object, base as u16, &[class]);
        let holds = match self.program.checked.signatures[function as usize].returns {
            Some(Ty::Maybe(_)) => {
                let is_none = self.is_none(object, true);
                self.either(is_none, |b| b.constant(Constant::Bool(true)), is_own)
            }
            _ => is_own(self),
        };
        self.check(holds, Failure::NotOwnClass);
        value
    }

    /// The value of an expression that is certainly a class.
    pub fn class_value(&mut self, id: ExprId) -> Val {
        let value = self.value(id);
        self.fit(value, Type::Int)
    }

    /// `type(value)`, for an object.
    pub fn type_of(&mut self, id: ExprId) -> Val {
        let value = self.value(id);
        match self.program.checked.ty(id) {
            Ty::Class(class) => self.picked(value, class),
            // It is only compared with something that needs no value.
            _ => self.int(0),
        }
    }

    /// Does something for whatever class a value is.
    pub fn for_class(&mut self, class: u16, value: Val, mut each: impl FnMut(&mut Self, u16) -> Val) -> Val {
        self.by_class(class, value, |c| c.into(), |b, class| Some(each(b, class as u16))).expect("it has a value")
    }

    pub fn piece_of_class(&mut self, class: u16, value: Val) -> Piece {
        let text = |b: &mut Self, value: Val| {
            b.for_class(class, value, |b, class| b.literal_text(b.program.text_of_class(class)))
        };
        if self.is_maybe(self.f.ty(value)).is_none() {
            return Piece::Same(text(self, value));
        }
        let is_there = self.is_none(value, false);
        let there = |b: &mut Self| {
            let value = b.fit(value, Type::Int);
            text(b, value)
        };
        Piece::Same(self.either(is_there, there, |b| b.literal_text("None")))
    }

    /// `kind(...)`
    pub fn construct_any(&mut self, id: ExprId, class: u16, value: Val, args: &[Arg]) -> Val {
        self.for_any_class(class, value, |b, class| {
            if b.program.checked.unmade.contains(&(id, class)) {
                b.fails(Failure::NotYet, "calling this class of the library with these arguments is not supported yet");
                let ty = b.program.machine(Some(Ty::Class(class)));
                return b.never(Some(ty)).expect("it has a type");
            }
            b.construct(id, class, args)
        })
    }

    /// Makes an object of whatever class a value is.
    pub fn for_any_class(&mut self, class: u16, value: Val, mut make: impl FnMut(&mut Self, u16) -> Val) -> Val {
        let wanted = self.program.machine(Some(Ty::Class(class)));
        let value = self.fit(value, Type::Int);
        let made = self.by_class(
            class,
            value,
            |c| c.into(),
            |b, class| {
                let class = class as u16;
                let (tree, known) = (b.program.tree, &b.program.checked.known);
                if known.is_hidden_class(tree, class) {
                    b.fails(Failure::NotYet, "making another object of this class of the library is not supported yet");
                    return b.never(Some(wanted));
                }
                if tree.classes[class as usize].kind == ClassKind::Written && known.missing(tree, class).is_none() {
                    let object = make(b, class);
                    return Some(b.fit(object, wanted));
                }
                let mut names: Vec<&str> =
                    known.all_missing(tree, class).into_iter().map(|f| b.program.name(f)).collect();
                names.sort_unstable();
                let text = format!(
                    "Can't instantiate abstract class {} without an implementation for abstract method{} '{}'",
                    tree.name(tree.classes[class as usize].name),
                    if names.len() == 1 { "" } else { "s" },
                    names.join("', '")
                );
                b.fails(Failure::NoObjects, &text);
                b.never(Some(wanted))
            },
        );
        // What comes after this is there, even if nothing ever gets to it.
        self.reachable = true;
        made.unwrap_or_else(|| self.zero(wanted))
    }

    /// `isinstance(value, kind)`
    pub fn is_one_of(&mut self, id: ExprId, class: u16, kind: ExprId) -> Val {
        let ty = self.program.checked.ty(id);
        let (value, kind) = (self.value(id), self.class_value(kind));
        let Ty::Class(declared) = self.program.checked.known.sure(ty) else {
            return self.constant(Constant::Bool(false));
        };
        let (is_there, machine) = (self.is_none(value, false), self.program.machine(Some(Ty::Class(declared))));
        self.either(
            is_there,
            |b| {
                let object = b.fit(value, machine);
                b.for_class(class, kind, |b, class| b.is_instance(object, declared, &[class]))
            },
            |b| b.constant(Constant::Bool(false)),
        )
    }

    /// `issubclass(kind, base)`, where `base` can also be a tuple.
    pub fn subclass_test(&mut self, kind: ExprId, base: ExprId) -> Val {
        let checked = self.program.checked;
        let (declared, value) = match checked.ty(kind) {
            Ty::Type(class) => (class, self.int(self.program.shape_of_class(class).0.into())),
            Ty::ClassOf(class) => (class, self.class_value(kind)),
            _ => unreachable!("the checker only allows these"),
        };
        if let Ty::ClassOf(class) = checked.ty(base) {
            let base = self.class_value(base);
            return self.for_class(class, base, |b, class| b.is_instance(value, declared, &[class]));
        }
        let class = |ty: &Ty| if let Ty::Type(class) = *ty { Some(class) } else { None };
        let classes: Vec<u16> = checked.asked_too.get(&base).into_iter().flatten().filter_map(class).collect();
        self.is_instance(value, declared, &classes)
    }

    /// `==` or `is` between two classes, if this is one of those.
    pub fn compare_classes(&mut self, op: CompareOp, left: ExprId, right: ExprId) -> Option<Val> {
        let checked = self.program.checked;
        let is = matches!(op, CompareOp::Is | CompareOp::Eq);
        if !is && !matches!(op, CompareOp::IsNot | CompareOp::Ne) {
            return None;
        }
        // The objects for classes are compared like all others.
        if [left, right].iter().any(|&id| checked.known.is_held(checked.ty(id))) {
            return None;
        }
        let of = |id: ExprId| match self.program.tree[id] {
            Expr::Call { callee: Sym::TYPE, args } => Some(self.program.tree.args[args.start as usize].value),
            _ => None,
        };
        let is_class =
            |id: ExprId| matches!(checked.ty(id), Ty::Type(_) | Ty::ClassOf(_) | Ty::BuiltIn(_)) || of(id).is_some();
        if !is_class(left) || !is_class(right) {
            // One side can be several classes, or `None`.
            let is_one = |id: ExprId| matches!(checked.ty(id), Ty::Type(_) | Ty::ClassOf(_));
            let is_open = |id: ExprId| !is_one(id) && checked.known.classes_of(checked.ty(id)).is_some();
            if !(is_open(left) && is_one(right) || is_one(left) && is_open(right)) {
                return None;
            }
            let sides = [left, right].map(|id| match checked.ty(id) {
                Ty::Type(class) => self.int(self.program.shape_of_class(class).0.into()),
                _ => self.value(id),
            });
            let (value, class) = if is_one(right) { (sides[0], sides[1]) } else { (sides[1], sides[0]) };
            let is_there = self.is_none(value, false);
            let same = self.either(
                is_there,
                |b| {
                    let value = if b.is_union(value) { b.choice(value, 0) } else { b.fit(value, Type::Int) };
                    b.compare_ints(Order::Eq, value, class)
                },
                |b| b.constant(Constant::Bool(false)),
            );
            return Some(if is { same } else { self.not(same) });
        }
        let open = [(left, right), (right, left)]
            .into_iter()
            .find_map(|(side, other)| Some((of(side).filter(|_| checked.ty(side) == Ty::Mixed)?, other)));
        let same = match open {
            Some((value, class)) => self.is_exactly(value, class),
            None => {
                let sides = [left, right].map(|id| match (checked.ty(id), of(id)) {
                    (Ty::Type(class), _) => Some(self.int(self.program.shape_of_class(class).0.into())),
                    (Ty::ClassOf(_), _) => Some(self.class_value(id)),
                    (_, Some(value)) => {
                        self.value_or_nothing(value);
                        None
                    }
                    _ => None,
                });
                match (sides, checked.ty(left), checked.ty(right)) {
                    ([Some(left), Some(right)], ..) => self.compare_ints(Order::Eq, left, right),
                    (_, Ty::BuiltIn(left), Ty::BuiltIn(right)) => self.constant(Constant::Bool(left == right)),
                    _ => self.constant(Constant::Bool(false)),
                }
            }
        };
        Some(if is { same } else { self.not(same) })
    }

    /// Whether a value that can have several types has exactly this one.
    fn is_exactly(&mut self, id: ExprId, class: ExprId) -> Val {
        let checked = self.program.checked;
        let ty = checked.ty(id);
        let no = Constant::Bool(false);
        let value = self.value(id);
        let wanted = checked.ty(class);
        // For `isinstance`, a `bool` is an `int` and the member of a `StrEnum` is a `str`, but those
        // aren't their classes. No object of a class has a built-in one.
        let is_one = |ty: Ty, builtin: Builtin| {
            let is_other = matches!(ty, Ty::Class(_)) || (ty, builtin) == (Ty::Bool, Builtin::Int);
            !is_other && checked.known.is_built_in(ty, builtin)
        };
        if self.is_union(value) {
            return match wanted {
                Ty::Type(class) => {
                    let of_class = |ty: &Ty| matches!(*ty, Ty::Class(c) if checked.known.is_below(class, c));
                    let choices = checked.known.choices(checked.known.sure(ty));
                    let Some(place) = choices.iter().position(of_class) else { return self.constant(no) };
                    let Ty::Class(declared) = choices[place] else { unreachable!("it was just found") };
                    let tag = self.tag(value);
                    let tagged = self.choices(self.f.ty(value)).expect("its type says so")[place];
                    let is_it = self.has_tag(tag, tagged);
                    let exact = self.int(self.program.shape_of_class(class).0.into());
                    self.either(
                        is_it,
                        |b| {
                            let object = b.choice(value, place);
                            let found = b.picked(object, declared);
                            b.compare_ints(Order::Eq, found, exact)
                        },
                        |b| b.constant(no),
                    )
                }
                _ => self.union_test_by(value, ty, &[wanted], &is_one),
            };
        }
        let is_there = self.is_none(value, false);
        let Ty::Class(declared) = checked.known.sure(ty) else {
            let is_it = matches!(wanted, Ty::BuiltIn(b) if is_one(checked.known.sure(ty), b));
            return if is_it { is_there } else { self.constant(no) };
        };
        let exact = match wanted {
            Ty::Type(class) => self.int(self.program.shape_of_class(class).0.into()),
            Ty::ClassOf(_) => self.class_value(class),
            _ => return self.constant(no),
        };
        let machine = self.program.machine(Some(Ty::Class(declared)));
        self.either(
            is_there,
            |b| {
                let object = b.fit(value, machine);
                let found = b.picked(object, declared);
                b.compare_ints(Order::Eq, found, exact)
            },
            |b| b.constant(no),
        )
    }

    /// Fails here in any case, with this text.
    pub fn fails(&mut self, failure: Failure, text: &str) {
        let never = self.constant(Constant::Bool(false));
        let text = self.text(text.to_string());
        self.emit(Op::Check(never, failure, Some(text)), Type::Nothing);
    }
}

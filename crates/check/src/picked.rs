//! Classes as values: `type[Name]`, `type(value)`, and `cls` in a class method. Which class such
//! a value is, is only known while the program runs.

use crate::walk::Checker;
use crate::{Kind, Member, Ty, Types, Use};
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, Builtin, ClassKind, CompareOp, Expr, ExprId, MethodKind, Protocol, Sym};

impl Types {
    /// Whether a value can't be a class.
    pub(crate) fn is_plain_value(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Int | Ty::Float | Ty::Bool | Ty::Str | Ty::None | Ty::Class(_)) || self.kind(ty).is_some()
    }

    /// The class that printing a value would show somewhere inside of it.
    pub(crate) fn shows_class(&self, ty: Ty) -> Option<u16> {
        let (mut open, mut seen, mut unions) = (vec![ty], vec![], vec![]);
        while let Some(ty) = open.pop() {
            match ty {
                Ty::ClassOf(class) => return Some(class),
                Ty::Maybe(_) => open.push(self.sure(ty)),
                Ty::List(_) | Ty::Set(_) => open.extend(self.item(ty)),
                Ty::Dict(_) => open.extend(self.entry(ty).into_iter().flat_map(<[Ty; 2]>::from)),
                Ty::Tuple(_) => open.extend(self.parts(ty).unwrap_or_default()),
                Ty::Union(_) => self.open_union(ty, &mut unions, &mut open),
                Ty::Class(class) if !seen.contains(&class) => {
                    seen.push(class);
                    for class in self.family(class).filter(|&c| self.text_method(c, true).is_none()) {
                        let class = &self.classes[class as usize];
                        open.extend(class.fields.iter().take(class.shown.unwrap_or(0).into()).filter_map(|f| f.ty));
                    }
                }
                _ => {}
            }
        }
        None
    }
}

impl Checker<'_, '_> {
    /// Whether a value can stand for a class.
    pub(crate) fn can_be_picked(&self, class: u16) -> bool {
        let code = &self.tree.classes[class as usize];
        matches!(code.kind, ClassKind::Written | ClassKind::Union)
            && code.generic.is_none()
            && code.protocol == Protocol::No
    }

    /// `type(value)`
    pub(crate) fn type_of(&mut self, id: ExprId, args: &[Arg]) -> Ty {
        let &[Arg { value, name: None }] = args else {
            self.report(Diagnostic::unsupported("making a class with `type` is", self.tree.span(id)));
            return Ty::Unknown;
        };
        self.value(value);
        let ty = self.settle(value);
        self.asks_class(id, ty, None);
        match ty {
            Ty::Unknown => Ty::Unknown,
            Ty::Class(class) if self.can_be_picked(class) => Ty::ClassOf(class),
            // It can only be compared.
            Ty::Maybe(_) | Ty::Union(_) | Ty::None => Ty::Mixed,
            Ty::Int => Ty::BuiltIn(Builtin::Int),
            Ty::Float => Ty::BuiltIn(Builtin::Float),
            Ty::Bool => Ty::BuiltIn(Builtin::Bool),
            Ty::Str => Ty::BuiltIn(Builtin::Str),
            ty if self.out.known.is_tuple(ty) => Ty::BuiltIn(Builtin::Tuple),
            ty => match self.out.known.kind(ty) {
                Some(Kind::Dict) => Ty::BuiltIn(Builtin::Dict),
                Some(Kind::Set) => Ty::BuiltIn(Builtin::Set),
                Some(Kind::Bytes) => Ty::BuiltIn(Builtin::Bytes),
                Some(Kind::ByteArray) => Ty::BuiltIn(Builtin::ByteArray),
                Some(_) => Ty::BuiltIn(Builtin::List),
                None => {
                    let what = format!("the type of {} is", self.a(ty));
                    self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
                    Ty::Unknown
                }
            },
        }
    }

    /// Reports `return Shape()` in a method that promises `Self`: for an object of a class below,
    /// that isn't one of its own class.
    pub(crate) fn is_of_own_class(&mut self, value: ExprId, declared: ExprId) {
        let Some(function) = self.current.map(|f| &self.tree.functions[f as usize]) else { return };
        let (Some(class), Expr::Call { callee, .. }) = (function.class, self.tree[value]) else { return };
        let Use::Class(made) = self.out.scope.get(callee) else { return };
        if !self.tree.is_own(declared) || !self.out.known.is_below(made, class as u16) {
            return;
        }
        let Some(below) = self.out.known.family(class as u16).nth(1) else { return };
        let [below, made] = [below, made].map(|class| self.a(Ty::Class(class)));
        let title = format!("`Self` can be {below}, and this is always {made}");
        let kind = match (function.kind, self.tree.params(function).first()) {
            (MethodKind::Class, Some(own)) => self.tree.name(own.name).to_string(),
            (_, Some(own)) => format!("type({})", self.tree.name(own.name)),
            _ => return,
        };
        let span = self.callee_span(value);
        let problem = Diagnostic::new("E0201", title, span, "").also(self.tree.span(declared), "declared here");
        self.report(problem.fix("make one of the same class", vec![(span, kind)]));
    }

    /// What is between the parentheses of `type(value)`.
    pub(crate) fn typed_value(&self, id: ExprId) -> Option<ExprId> {
        match self.tree[id] {
            Expr::Call { callee: Sym::TYPE, args } if args.len == 1 => Some(self.tree.args[args.start as usize].value),
            _ => None,
        }
    }

    /// `type(x)` where only its text counts, for something whose class is no value.
    pub(crate) fn shows_type(&mut self, id: ExprId) {
        if let Some(ty) = self.becomes_text_of_type(id, id) {
            self.out.types[id.index()] = ty;
        }
    }

    /// Puts the text of `type(x)` in the place of an expression.
    pub(crate) fn becomes_text_of_type(&mut self, id: ExprId, type_of: ExprId) -> Option<Ty> {
        let value = self.typed_value(type_of)?;
        let (Ty::BuiltIn(_) | Ty::Mixed) = self.out.types[type_of.index()] else { return None };
        self.becomes_library_call_with(id, "_text_of_type", Source::FUNCTIONS, &[value])
    }

    /// Checks `==` and `is` between two classes, such as `type(a) is type(b)`. Returns whether
    /// that is what this comparison is.
    pub(crate) fn compares_classes(&mut self, op: CompareOp, left: ExprId, right: ExprId) -> bool {
        if !matches!(op, CompareOp::Is | CompareOp::IsNot | CompareOp::Eq | CompareOp::Ne) {
            return false;
        }
        if self.holds_compared(left, right) | self.holds_compared(right, left) {
            return false;
        }
        let sides = [(left, right), (right, left)].map(|(side, other)| {
            let is_open = self.out.types[side.index()] == Ty::Mixed;
            (side, self.typed_value(side).filter(|_| is_open), self.out.types[other.index()])
        });
        let is_class = |id: ExprId| {
            let ty = self.out.types[id.index()];
            matches!(ty, Ty::Type(_) | Ty::ClassOf(_) | Ty::BuiltIn(_)) || self.typed_value(id).is_some()
        };
        if !is_class(left) || !is_class(right) {
            return [(left, right), (right, left)].into_iter().any(|(side, other)| {
                let is_one = matches!(self.out.types[other.index()], Ty::Type(_) | Ty::ClassOf(_));
                is_one && self.out.known.classes_of(self.out.types[side.index()]).is_some()
            });
        }
        for (side, open, other) in sides {
            let Some(value) = open else { continue };
            let ty = self.out.types[value.index()];
            let is_one = matches!(self.out.known.sure(ty), Ty::Class(_)) && matches!(other, Ty::ClassOf(_));
            if !is_one && !matches!(other, Ty::Type(_) | Ty::BuiltIn(_) | Ty::Unknown) {
                let what = format!("comparing the class of {} with this is", self.a(ty));
                self.report(Diagnostic::unsupported(&what, self.tree.span(side)));
            }
        }
        true
    }

    /// `kind(...)` makes an object of any class that `kind` can be, so the arguments have to fit all.
    pub(crate) fn construct_any(&mut self, id: ExprId, class: u16, args: &[Arg]) -> Ty {
        let callee = match self.tree[id] {
            Expr::Apply(all) => self.tree.span(self.tree.args[all.start as usize].value),
            _ => self.callee_span(id),
        };
        let object = match self.tree[id] {
            Expr::Apply(all) => Some(self.tree.args[all.start as usize].value),
            _ => None,
        };
        let ty = Ty::ClassOf(class);
        if let Some(ty) = self.finds_member(id, object, ty).or_else(|| self.goes_into_enum(callee, ty)) {
            return ty;
        }
        let known = &self.out.known;
        let has_objects = |&c: &u16| {
            self.tree.classes[c as usize].kind == ClassKind::Written
                && known.missing(self.tree, c).is_none()
                && !known.is_hidden_class(self.tree, c)
        };
        let family: Vec<u16> = known.family(class).filter(has_objects).collect();
        for of in family {
            if self.unicode_base(of).is_some() {
                // A function of the library makes these, which takes the place of the whole call.
                self.out.unmade.insert((id, of));
                continue;
            }
            let before = self.problems.len();
            self.is_picked = true;
            self.construct(id, of, args);
            self.is_picked = false;
            if u32::from(of) < self.tree.prelude.classes && of != class && self.problems.len() > before {
                // Hardly anybody means it, so the program only stops if it gets there.
                self.problems.truncate(before);
                self.out.unmade.insert((id, of));
                continue;
            }
            if self.problems.len() > before {
                if of != class
                    && let Some(problem) = self.problems.pop()
                {
                    let what = self.source.snippet(self.callee_span(id));
                    let name = self.out.known.name(Ty::Class(of));
                    self.problems.push(problem.help(format!("`{what}` can be `{name}` here")));
                }
                break;
            }
        }
        Ty::Class(class)
    }

    /// `kind.name(...)`: only methods that need no object work like that.
    pub(crate) fn method_of_any(&mut self, id: ExprId, class: u16, name: Sym, args: &[Arg]) -> Ty {
        let object = args[0].value;
        if let Some(Member::Method(function)) = self.out.known.classes[class as usize].member(name)
            && !matches!(self.tree.functions[function as usize].kind, MethodKind::Static | MethodKind::Class)
        {
            let what = format!("calling `{}` like this is", self.tree.symbols.name(name));
            let problem = Diagnostic::unsupported(&what, self.member_span(object, name));
            self.report(problem.help("call it on an object"));
            return Ty::Unknown;
        }
        let family: Vec<u16> = self.out.known.family(class).collect();
        family.into_iter().for_each(|class| self.runs_by_name(class));
        self.own_method(id, class, name, args)
    }
}

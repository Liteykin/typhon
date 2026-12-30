//! Enums as values. No class can be below an enum with members, so a value of the type
//! `type[Color]` is always `Color` itself. Whatever goes over it gets a list of its members.

use crate::asked::Reply;
use crate::types::Member;
use crate::walk::Checker;
use crate::{Plain, Ty, Use};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{Arg, BinaryOp, CompareOp, Expr, ExprId, Given, List, Param, Sym, UnaryOp};

/// What a parameter of the library does with an enum.
#[derive(Clone, Copy, PartialEq)]
enum Wants {
    Members,
    Class,
    Neither,
}

impl Checker<'_, '_> {
    /// The enum with members that a value can only be.
    pub(crate) fn only_enum(&self, ty: Ty) -> Option<u16> {
        let (Ty::ClassOf(class) | Ty::Type(class)) = ty else { return None };
        (self.tree.classes[class as usize].members > 0).then_some(class)
    }

    /// Something goes over the members of an enum that is a value, so the list of them comes in its
    /// place. Returns the type of that list.
    pub(crate) fn members_instead(&mut self, id: ExprId) -> Option<Ty> {
        let ty = self.out.types[id.index()];
        let class = self.only_enum(ty)?;
        let name = self.tree.classes[class as usize].name.sym;
        let list = self.tree.member_lists.iter().find(|of| of.0 == name)?.1;
        let Use::Function(list) = self.out.scope.get(list) else { return None };
        let all = self.out.signatures[list as usize].returns?;
        self.note_call(id, list);
        self.out.plain.insert(id, (Plain::Instead(list), ty));
        self.out.types[id.index()] = all;
        Some(all)
    }

    /// The functions of the library that go over an argument also take an enum itself.
    pub(crate) fn members_for(&mut self, function: u32, args: &[Arg], skip: usize) {
        if self.has_enum(args) {
            let all = [function].into_iter().chain(self.versions_after(function));
            self.members_for_any(all.map(|function| (function, skip)).collect(), args);
        }
    }

    /// The same for a class, whose object can also come from a function with its name.
    pub(crate) fn members_for_class(&mut self, class: u16, args: &[Arg]) {
        if self.has_enum(args) {
            let init = self.out.known.classes[class as usize].init.or_else(|| self.written_init(class));
            let inits = init.into_iter().chain(init.into_iter().flat_map(|init| self.versions_after(init)));
            let mut all: Vec<_> = inits.map(|init| (init, 1)).collect();
            all.extend(self.makers_of(class).into_iter().map(|maker| (maker, 0)));
            self.members_for_any(all, args);
        }
    }

    /// The `__init__` of a class with type parameters, before anybody knows types for them.
    fn written_init(&self, class: u16) -> Option<u32> {
        let class = &self.tree.classes[class as usize];
        let is_init = |&method: &u32| self.code_of(method).name.sym == Sym::DUNDER_INIT;
        (class.methods.0..class.methods.1).find(is_init).or_else(|| match self.out.scope.get(class.base?.sym) {
            Use::Class(base) => self.written_init(base),
            _ => None,
        })
    }

    fn has_enum(&self, args: &[Arg]) -> bool {
        args.iter().any(|arg| self.only_enum(self.out.types[self.without_star(arg).index()]).is_some())
    }

    fn without_star(&self, arg: &Arg) -> ExprId {
        if let Expr::Spread(items) = self.tree[arg.value] { items } else { arg.value }
    }

    /// `all` are the functions that the call can mean, with the number of parameters that come
    /// before its first argument.
    fn members_for_any(&mut self, mut all: Vec<(u32, usize)>, args: &[Arg]) {
        all.retain(|&(function, _)| Source::is_library(self.source.file_of(self.code_of(function).name.at)));
        for (place, arg) in args.iter().enumerate() {
            let id = self.without_star(arg);
            if self.only_enum(self.out.types[id.index()]).is_none() {
                continue;
            }
            let wants = |wanted: Wants| {
                all.iter().any(|&(function, skip)| self.what_it_wants(function, place + skip, arg) == wanted)
            };
            if id != arg.value || wants(Wants::Members) && !wants(Wants::Class) {
                self.members_instead(id);
            }
        }
    }

    fn what_it_wants(&self, function: u32, place: usize, arg: &Arg) -> Wants {
        let params = self.tree.params(self.code_of(function));
        let is_rest = |param: &Param| matches!(param.given, Given::Rest);
        let param = match arg.name {
            Some(name) => params.iter().find(|param| self.tree.symbols.look_same(param.name.sym, name.sym)),
            None => params.iter().take(place + 1).find(|param| is_rest(param)).or(params.get(place)),
        };
        param.and_then(|param| param.ty).map_or(Wants::Neither, |ty| self.wants_members(ty))
    }

    fn wants_members(&self, ty: ExprId) -> Wants {
        let name = match self.tree[ty] {
            Expr::Name(name) => name,
            Expr::Item { object, .. } if let Expr::Name(name) = self.tree[object] => name,
            Expr::Binary(BinaryOp::Or, left, right) => {
                let both = [left, right].map(|side| self.wants_members(side));
                let has = |wanted: Wants| both.contains(&wanted);
                return if has(Wants::Class) {
                    Wants::Class
                } else if has(Wants::Members) {
                    Wants::Members
                } else {
                    Wants::Neither
                };
            }
            _ => return Wants::Neither,
        };
        match name {
            Sym::ITERABLE | Sym::ITER | Sym::COLLECTION => Wants::Members,
            Sym::OBJECT | Sym::ANY | Sym::CALLABLE | Sym::TYPE => Wants::Class,
            _ if self.is_type_param(ty) => Wants::Class,
            _ if self.tree.symbols.name(name) == "Iterator" => Wants::Members,
            _ => Wants::Neither,
        }
    }

    /// `kinds["RED"]`, `kinds(1)` and `kinds.RED` for an enum with members that is a value.
    pub(crate) fn finds_member(&mut self, id: ExprId, object: Option<ExprId>, ty: Ty) -> Option<Ty> {
        let class = self.only_enum(ty)?;
        let name = self.tree.classes[class as usize].name.sym;
        let is_sure = match (object, &self.tree[id]) {
            (Some(object), _) => self.can_go(object),
            (None, &Expr::Call { callee, .. }) => self.is_always_set(callee, id),
            // `self.kinds(1)`
            (None, &Expr::Method { name, args }) => {
                self.is_plain_field(self.tree.args[args.start as usize].value, name)
            }
            _ => false,
        };
        let &(_, find, by_name) = self.tree.finders.iter().find(|of| of.0 == name).filter(|_| is_sure)?;
        let args = match self.tree[id] {
            Expr::Item { index, .. } => {
                self.lessons.replies.push(Reply::Call { id, callee: by_name, arg: index });
                None
            }
            Expr::Attribute { name: asked, .. } => {
                let object = object.filter(|_| self.is_member_of(class, asked))?;
                self.lessons.replies.push(Reply::Text(object, asked));
                return Some(self.answer(Reply::Call { id, callee: by_name, arg: object }, Ty::Unknown));
            }
            Expr::Call { args, .. } => Some(args),
            Expr::Apply(args) | Expr::Method { args, .. } => Some(List { start: args.start + 1, len: args.len - 1 }),
            _ => return None,
        };
        let object = object.or(match self.tree[id] {
            Expr::Method { args, .. } => Some(self.tree.args[args.start as usize].value),
            _ => None,
        });
        if let Some(args) = args {
            if args.len != 1 {
                let title = format!("`{}(...)` takes the value of a member", self.tree.symbols.name(name));
                self.report(Diagnostic::new("E0205", title, self.tree.span(id), ""));
                return Some(Ty::Unknown);
            }
            self.lessons.replies.push(Reply::Becomes(id, Expr::Call { callee: find, args }));
        }
        if let Some(object) = object {
            self.lessons.replies.push(Reply::Becomes(object, Expr::NoneValue));
        }
        self.lessons.is_new = true;
        Some(Ty::Unknown)
    }

    pub(crate) fn is_flag(&self, ty: Ty) -> bool {
        self.only_enum(ty).is_some_and(|class| self.tree.classes[class as usize].is_flag)
    }

    /// `mode in kinds` for a `Flag`, which has each object of its class, also a combined one.
    pub(crate) fn is_in_flag(&mut self, id: ExprId, op: CompareOp, left: ExprId, right: ExprId) -> bool {
        let (CompareOp::In | CompareOp::NotIn) = op else { return false };
        let Some(class) = self.only_enum(self.out.types[right.index()]) else { return false };
        let class = &self.tree.classes[class as usize];
        if !class.is_flag || !self.can_go(right) {
            return false;
        }
        let Some(&(_, _, has)) = self.tree.member_lists.iter().find(|of| of.0 == class.name.sym) else { return false };
        if op == CompareOp::In {
            self.lessons.replies.push(Reply::Becomes(right, Expr::NoneValue));
            self.answer(Reply::Call { id, callee: has, arg: left }, Ty::Bool);
        } else {
            self.lessons.replies.push(Reply::Call { id: right, callee: has, arg: left });
            self.answer(Reply::Becomes(id, Expr::Unary(UnaryOp::Not, right)), Ty::Bool);
        }
        true
    }

    fn is_member_of(&self, class: u16, name: Sym) -> bool {
        self.tree.members[self.tree.classes[class as usize].names.range()].iter().any(|member| member.0.sym == name)
    }

    /// Whether an enum that is a value has no such member.
    pub(crate) fn lacks_member(&self, ty: Ty, name: Sym) -> bool {
        let is_plain = !self.tree.symbols.name(name).starts_with('_');
        self.only_enum(ty).is_some_and(|class| is_plain && !self.is_member_of(class, name))
    }

    /// Whether nobody would notice if an expression didn't run.
    fn can_go(&self, id: ExprId) -> bool {
        match self.tree[id] {
            Expr::Name(name) => self.is_always_set(name, id),
            Expr::Call { callee: Sym::TYPE, args: List { start, len: 1 } } => {
                self.can_go(self.tree.args[start as usize].value)
            }
            Expr::Attribute { object, name } => self.is_plain_field(object, name),
            _ => false,
        }
    }

    /// The same for `object.name`, which is only an attribute that is always there.
    fn is_plain_field(&self, object: ExprId, name: Sym) -> bool {
        let Ty::Class(class) = self.out.types[object.index()] else { return false };
        let class = &self.out.known.classes[class as usize];
        let is_there = |member| matches!(member, Member::Field(at) if class.fields[at as usize].lack.is_none());
        class.member(name).is_some_and(is_there) && self.can_go(object)
    }

    /// Whether a variable has a value whenever this is read.
    fn is_always_set(&self, name: Sym, id: ExprId) -> bool {
        match self.locals.resolve(&self.out.scope, name) {
            Use::Class(_) => true,
            Use::Local(_) => !self.out.unset.contains_key(&self.tree.span(id).lo),
            Use::Global(_) => self.current.is_none() && !self.out.unset.contains_key(&self.tree.span(id).lo),
            _ => false,
        }
    }

    /// What a program does with an enum as a value that isn't possible yet.
    pub(crate) fn goes_into_enum(&mut self, span: Span, ty: Ty) -> Option<Ty> {
        let (Ty::ClassOf(class) | Ty::Type(class)) = ty else { return None };
        let is_enum = |class: u16| self.tree.classes[class as usize].is_enum();
        if !self.out.known.family(class).any(is_enum) {
            return None;
        }
        let problem = Diagnostic::unsupported("going into an enum that is a value is", span);
        self.report(problem.help("write the name of the enum there"));
        Some(Ty::Unknown)
    }
}

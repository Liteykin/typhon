//! What a program asks about classes and attributes: `getattr`, `hasattr`, `setattr`, `delattr`
//! and `issubclass`.
//!
//! All classes are known before the program starts. So if the name of the attribute is written
//! there, the call is often another way to write `object.name`, or the answer is known.

use crate::by_name::{How, What};
use crate::types::Member;
use crate::walk::Checker;
use crate::{Origin, Ty};
use std::borrow::Cow;
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, Builtin, Detail, Expr, ExprId, List, MethodKind, Stmt, StmtId, StmtKind, Sym, Tree, listed};

/// What such a call is for the next look.
pub(crate) enum Reply {
    /// `object.name`, with the name as one of [`Tree::texts`].
    Attribute {
        id: ExprId,
        object: ExprId,
        name: u32,
    },
    /// `object.name = value`
    Set {
        stmt: StmtId,
        id: ExprId,
        object: ExprId,
        name: u32,
        value: ExprId,
    },
    /// `del object.name`
    Delete {
        stmt: StmtId,
        id: ExprId,
        object: ExprId,
        name: u32,
    },
    /// The same as another expression.
    Same(ExprId, ExprId),
    Name(ExprId, Sym),
    Becomes(ExprId, Expr),
    Bool(ExprId, bool),
    /// The name as a text.
    Text(ExprId, Sym),
    /// The call of a function with one argument.
    Call {
        id: ExprId,
        callee: Sym,
        arg: ExprId,
    },
}

impl Reply {
    pub fn apply(self, tree: &mut Tree) {
        let attribute = |tree: &mut Tree, id: ExprId, object: ExprId, name: u32| {
            let Cow::Borrowed(text) = tree.texts[name as usize] else { unreachable!("it is as it was written") };
            tree.exprs[id.index()] = Expr::Attribute { object, name: tree.symbols.known(text) };
        };
        match self {
            Reply::Attribute { id, object, name } => attribute(tree, id, object, name),
            Reply::Set { stmt, id, object, name, value } => {
                attribute(tree, id, object, name);
                tree.stmts[stmt.0 as usize].kind = StmtKind::Put { place: id, value };
            }
            Reply::Delete { stmt, id, object, name } => {
                attribute(tree, id, object, name);
                tree.stmts[stmt.0 as usize].kind = StmtKind::Delete(id);
            }
            Reply::Same(id, other) => tree.exprs[id.index()] = tree.exprs[other.index()],
            Reply::Name(id, name) => tree.exprs[id.index()] = Expr::Name(name),
            Reply::Becomes(id, expr) => tree.exprs[id.index()] = expr,
            Reply::Bool(id, answer) => tree.exprs[id.index()] = Expr::Bool(answer),
            Reply::Text(id, name) => {
                let text = tree.keep_text(tree.symbols.name(name).to_string());
                tree.exprs[id.index()] = Expr::Str(text);
            }
            Reply::Call { id, callee, arg } => {
                tree.args.push(Arg { name: None, value: arg });
                let args = List { start: tree.args.len() as u32 - 1, len: 1 };
                tree.exprs[id.index()] = Expr::Call { callee, args };
            }
        }
    }
}

/// Which objects of a class have an attribute.
#[derive(PartialEq)]
enum Has {
    All,
    None,
}

fn args_of(tree: &Tree, call: ExprId) -> List {
    let Expr::Call { args, .. } = tree[call] else { unreachable!("it is a call") };
    args
}

impl Checker<'_, '_> {
    /// The type of a call of a function that nobody has defined, if it is one of these.
    #[cold]
    pub(crate) fn asks(&mut self, id: ExprId, callee: Sym, args: &[Arg]) -> Option<Ty> {
        if args.iter().any(|arg| arg.name.is_some()) {
            return None;
        }
        let values: Vec<ExprId> = args.iter().map(|arg| arg.value).collect();
        match (self.tree.symbols.name(callee), &values[..]) {
            ("getattr", &[object, text]) => {
                let ty = self.settle(object);
                let name = self.name_in_text(text);
                if name.is_some_and(|name| self.tree.texts[name as usize] == "__class__") {
                    let args = List { len: 1, ..args_of(self.tree, id) };
                    return Some(self.answer(Reply::Becomes(id, Expr::Call { callee: Sym::TYPE, args }), Ty::Unknown));
                }
                let is_cached = |class: u16| self.out.wrapped(self.tree, class).is_some();
                let is_plain =
                    |name: u32| self.has(ty, name).is_some() || !matches!(ty, Ty::Class(class) if !is_cached(class));
                if let Some(name) = name.filter(|&name| is_plain(name)) {
                    return Some(self.answer(Reply::Attribute { id, object, name }, Ty::Unknown));
                }
                self.by_name(id, What::Get, How::Hooked, &values)
            }
            ("getattr", &[object, text, default]) => {
                let object_type = self.settle(object);
                let default_type = self.value(default);
                let name = self.name_in_text(text);
                match name.and_then(|name| Some((self.has(object_type, name)?, name))) {
                    Some((Has::All, name)) if self.is_quiet(default) => {
                        self.lessons.last_replies.push(Reply::Attribute { id, object, name });
                        Some(Ty::Unknown)
                    }
                    Some((Has::None, _)) if self.is_quiet(object) => {
                        self.lessons.last_replies.push(Reply::Same(id, default));
                        Some(default_type)
                    }
                    Some((Has::None, _)) => {
                        self.becomes_library_call_with(id, "_second", Source::FUNCTIONS, &[object, default])
                    }
                    _ => self.by_name(id, What::GetOr, How::Hooked, &values),
                }
            }
            ("setattr", &[object, text, value]) => {
                let Some((stmt, name)) = self.statement_of(id).zip(self.name_in_text(text)) else {
                    return self.by_name(id, What::Set, How::Hooked, &values);
                };
                self.value(object);
                self.value(value);
                Some(self.answer(Reply::Set { stmt, id, object, name, value }, Ty::Unknown))
            }
            ("delattr", &[object, text]) => {
                let Some((stmt, name)) = self.statement_of(id).zip(self.name_in_text(text)) else {
                    return self.by_name(id, What::Delete, How::Hooked, &values);
                };
                self.value(object);
                Some(self.answer(Reply::Delete { stmt, id, object, name }, Ty::Unknown))
            }
            ("hasattr", &[object, text]) => {
                let ty = self.settle(object);
                let name = self.name_in_text(text);
                let Some(answer) = name.and_then(|name| self.has(ty, name)).map(|has| has == Has::All) else {
                    return self.by_name(id, What::Has, How::Hooked, &values);
                };
                if self.is_quiet(object) {
                    self.lessons.last_replies.push(Reply::Bool(id, answer));
                    return Some(Ty::Bool);
                }
                self.lessons.last_replies.push(Reply::Bool(text, answer));
                self.becomes_library_call_at_last(id, "_second", Source::FUNCTIONS, &[object, text])?;
                Some(Ty::Bool)
            }
            ("is_dataclass()", &[object, _]) => {
                let ty = self.settle(object);
                let Some(is_data) = self.has_table(ty).filter(|_| self.is_quiet(object)) else {
                    return self.by_name(id, What::Has, How::Raw, &values);
                };
                self.lessons.last_replies.push(Reply::Bool(id, is_data));
                Some(Ty::Bool)
            }
            ("fields()", &[object, table, _]) => {
                let ty = self.settle(object);
                match (self.has_table(ty), self.name_in_text(table)) {
                    _ if ty == Ty::Unknown => Some(Ty::Unknown),
                    (Some(true), Some(name)) => Some(self.answer(Reply::Attribute { id, object, name }, Ty::Unknown)),
                    (Some(false), _) => {
                        let title = "`fields` needs a data class or an object of one";
                        let label = format!("this is {}", self.a(ty));
                        self.report(Diagnostic::new("E0203", title, self.tree.span(object), &label));
                        Some(Ty::Unknown)
                    }
                    _ => self.by_name(id, What::GetOr, How::Hooked, &values),
                }
            }
            ("issubclass", &[class, base]) => {
                let reply = match self.known_subclass(class, base) {
                    Some(answer) => Reply::Bool(id, answer),
                    None => {
                        let start = self.tree.args.iter().position(|arg| arg.value == class)? as u32;
                        let args = List { start, len: 2 };
                        Reply::Becomes(id, Expr::Call { callee: Sym::of(Builtin::Below), args })
                    }
                };
                Some(self.answer(reply, Ty::Bool))
            }
            (name, _) => {
                let wanted = match name {
                    "getattr" => "2 or 3",
                    "setattr" => "3",
                    "hasattr" | "delattr" => "2",
                    _ => return None,
                };
                let title = format!("`{name}` takes {wanted} arguments, not {}", args.len());
                self.report(Diagnostic::new("E0205", title, self.tree.span(id), ""));
                Some(Ty::Unknown)
            }
        }
    }

    /// What `object.__setattr__` and the like do. The type of the object is known already, and `own` is
    /// its name where only `super()` stands there.
    pub(crate) fn by_python(
        &mut self,
        id: ExprId,
        what: What,
        how: How,
        values: &[ExprId],
        (ty, own): (Ty, Option<Sym>),
    ) -> Option<Ty> {
        let object = values[0];
        if ty == Ty::Unknown || values[1..].iter().any(|&value| self.value(value) == Ty::Unknown) {
            return Some(Ty::Unknown);
        }
        let written = self.statement_of(id).zip(self.name_in_text(values[1])).filter(|_| what != What::Get);
        let returns = match written {
            Some((stmt, name)) => {
                if how == How::Raw {
                    self.lessons.raw.insert(id);
                }
                self.answer(
                    match values.get(2) {
                        Some(&value) => Reply::Set { stmt, id, object, name, value },
                        None => Reply::Delete { stmt, id, object, name },
                    },
                    Ty::Unknown,
                )
            }
            None => self.by_name_for(id, what, how, values, ty)?,
        };
        if let Some(own) = own {
            self.answer(Reply::Name(object, own), Ty::Unknown);
        }
        Some(returns)
    }

    pub(crate) fn answer(&mut self, answer: Reply, ty: Ty) -> Ty {
        self.lessons.replies.push(answer);
        self.lessons.is_new = true;
        ty
    }

    /// Whether the compiler wrote this function.
    pub(crate) fn is_hidden_code(&self) -> bool {
        self.current.is_some_and(|function| self.tree.functions[function as usize].remarks.is_hidden)
    }

    pub(crate) fn name_in_text(&self, name: ExprId) -> Option<u32> {
        let Expr::Str(text) = self.tree[name] else { return None };
        let is_letter = |c: char| c.is_alphanumeric() || c == '_';
        let Cow::Borrowed(written) = self.tree.texts[text as usize] else { return None };
        (written.chars().all(is_letter) && !written.starts_with(|c: char| c.is_ascii_digit())).then_some(text)
    }

    /// Whether nothing happens when an expression is computed, so that it can be left out.
    fn is_quiet(&self, id: ExprId) -> bool {
        self.tree.exprs[self.tree.first_of(id)..=id.index()].iter().all(|expr| {
            matches!(
                expr,
                Expr::Int(_)
                    | Expr::Float(_)
                    | Expr::Bool(_)
                    | Expr::NoneValue
                    | Expr::Str(_)
                    | Expr::Bytes(_)
                    | Expr::Name(_)
                    | Expr::Attribute { .. }
                    | Expr::List(_)
                    | Expr::Dict(_)
                    | Expr::Set(_)
                    | Expr::Tuple(_)
                    | Expr::Unary(..)
            )
        })
    }

    /// The statement that is nothing but this expression.
    fn statement_of(&self, id: ExprId) -> Option<StmtId> {
        let is_it = |stmt: &Stmt| matches!(stmt.kind, StmtKind::Expr(other) if other == id);
        self.tree.stmts.iter().position(is_it).map(|at| StmtId(at as u32))
    }

    /// Whether only the next look knows what a class has, because it has a base with type parameters.
    pub(crate) fn lacks_base(&self, ty: Ty) -> bool {
        let known = &self.out.known;
        let is_open = |class: u16| {
            self.tree.classes[class as usize].base.is_some() && known.classes[class as usize].base.is_none()
        };
        matches!(ty, Ty::Class(class) if known.above(class).any(is_open))
    }

    /// `isinstance(value, type)`. The type of the value says that, unless it can be anything.
    pub(crate) fn asks_for_type(&mut self, id: ExprId, value: ExprId, classes: ExprId, ty: Ty) -> Ty {
        let is_class = |ty: &Ty| matches!(ty, Ty::Type(_) | Ty::ClassOf(_) | Ty::BuiltIn(_));
        let parts = self.out.known.alternatives(ty);
        if let Some(held) = self.out.known.held.filter(|held| parts.contains(&Ty::Class(held.class))) {
            let name = self.tree.classes[held.class as usize].name.sym;
            self.lessons.replies.push(Reply::Name(classes, name));
            self.lessons.is_new = true;
            return Ty::Bool;
        }
        let answer = parts.first().map(is_class).filter(|&first| parts.iter().all(|part| is_class(part) == first));
        match answer.filter(|_| self.is_quiet(value)) {
            _ if ty == Ty::Unknown => {}
            Some(answer) => self.lessons.last_replies.push(Reply::Bool(id, answer)),
            None => {
                let what = format!("asking whether {} is a class is", self.a(ty));
                self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
            }
        }
        Ty::Bool
    }

    /// Whether a value is a data class or an object of one, if that is the same for all of its type.
    fn has_table(&self, ty: Ty) -> Option<bool> {
        let known = &self.out.known;
        if ty == Ty::Unknown || known.anything(ty).is_some() {
            return None;
        }
        let has = |class: u16| {
            let mut names = known.classes[class as usize].members();
            names.any(|name| self.tree.symbols.name(name) == "__dataclass_fields__")
        };
        let of_part = |ty: Ty| match ty {
            Ty::Class(class) | Ty::ClassOf(class) if has(class) => Some(true),
            Ty::Class(class) | Ty::ClassOf(class) => (!known.family(class).any(has)).then_some(false),
            Ty::Type(class) => Some(has(class)),
            _ => Some(false),
        };
        let mut parts = known.alternatives(ty).into_iter().map(of_part);
        let first = parts.next()??;
        parts.all(|part| part == Some(first)).then_some(first)
    }

    /// Whether objects of this type have an attribute, if that is the same for all of them.
    fn has(&self, ty: Ty, name: u32) -> Option<Has> {
        let Ty::Class(class) = ty else { return None };
        if self.is_parsed(ty) {
            return None;
        }
        let (tree, known) = (self.tree, &self.out.known);
        let text = &*tree.texts[name as usize];
        if [Sym::GET_ATTR, Sym::GET_ATTRIBUTE].into_iter().any(|hook| self.has_hook(ty, hook)) {
            return None;
        }
        if self.lacks_base(ty) {
            return None;
        }
        let names_of = |class: u16| {
            let base = known.built_in_base(class).and_then(|base| known.classes[base as usize].for_built_in);
            base.map_or_else(|| self.names_of_python(class), |base| listed::of_type(base.name()))
        };
        let is_name = matches!(Detail::in_text(text), Some(Detail::Name | Detail::Qualified));
        if is_name && self.out.wrapped(tree, class).is_some() {
            // It has the one of its function, which can be an object without one.
            return None;
        }
        let is_built_in = |class: u16| names_of(class).is_some_and(|names| names.contains(&text));
        if is_built_in(class) {
            return Some(Has::All);
        }
        // Python gives all objects some that no class here has.
        if text.starts_with("__") {
            // Of any other function, only the running program knows whether it is an object.
            let is_written =
                known.is_function(ty) && !matches!(self.out.origin(tree, class), None | Some(Origin::Object(_)));
            let has_it = is_written && Detail::in_text(text).is_some();
            return has_it.then_some(Has::All);
        }
        let is_it = |&name: &Sym| tree.symbols.name(name) == text && !tree.apart.contains(&name);
        let find = |class: u16| known.classes[class as usize].members().find(is_it);
        let Some(name) = find(class) else {
            let is_plain =
                self.classes_of(ty).is_some() && !known.family(class).any(|class| self.takes_any_name(class));
            let has_none = |class: u16| find(class).is_none() && !is_built_in(class);
            return (is_plain && known.family(class).all(has_none)).then_some(Has::None);
        };
        let is_there = match known.classes[class as usize].member(name)? {
            Member::Field(at) => {
                !known.can_miss(class, at) && (self.has_class_value(class, at) || !self.is_deleted_somewhere(name))
            }
            // A property can raise an `AttributeError` itself.
            Member::Method(function) => tree.functions[function as usize].kind != MethodKind::Property,
            Member::Shared(_) => !self.asks_descriptor(ty, name),
        };
        is_there.then_some(Has::All)
    }
}

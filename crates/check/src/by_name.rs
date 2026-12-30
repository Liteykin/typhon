//! `getattr`, `hasattr`, `setattr` and `delattr` where the name is only known while the program
//! runs, or where only some of the objects have the attribute. The compiler writes a function
//! that compares the name with those that the classes have.

use crate::Ty;
use crate::errors::is_of_errors;
use crate::listed::Listed;
use crate::types::Member;
use crate::walk::Checker;
use crate::written::{Answer, Asked};
use std::borrow::Cow;
use std::collections::BTreeSet;
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{
    BinaryOp, Builtin, ClassKind, Detail, Do, Expr, ExprId, Like, MethodKind, Name, Say, StmtKind, Sym, listed,
};

/// What happens with the attribute.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum What {
    Get,
    /// `getattr` with a value for objects without the attribute
    GetOr,
    Has,
    Set,
    Delete,
    /// Fills a dictionary with all attributes, for `vars`
    Attributes,
    /// Fills a list with their names, for `dir`
    Names,
    /// Fills a dictionary with the fields of a data class, and returns whether it is one
    Data,
    /// Notes that the object has it since the other ones
    Note,
    /// Notes that the object doesn't have it any more
    Forget,
    /// Makes another object of the same class, for `copy`
    Copy,
    /// Calls a class that is an `Any`
    Make,
}

/// Who has a say in what happens.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum How {
    /// First the class, with methods like `__getattr__`
    Hooked,
    /// Only what Python itself does, which `object.__setattr__` and the like give
    Raw,
    /// Only what the object itself has, which is what `object.__dict__` holds
    Own,
}

/// What the program says about the name.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Named {
    Exactly(String),
    /// Any text with these parts in it, where the first one starts it and the last one ends it.
    Like(Vec<String>),
}

impl Named {
    fn anything() -> Named {
        Named::Like(vec![String::new(), String::new()])
    }

    pub fn can_be(&self, name: &str) -> bool {
        match self {
            Named::Exactly(text) => text == name,
            Named::Like(parts) => {
                let [first, middle @ .., last] = &parts[..] else { return true };
                let Some(rest) = name.strip_prefix(&**first).and_then(|rest| rest.strip_suffix(&**last)) else {
                    return false;
                };
                let mut rest = Some(rest);
                middle.iter().for_each(|part| rest = rest.and_then(|rest| Some(rest.split_once(&**part)?.1)));
                rest.is_some()
            }
        }
    }

    /// Whether this is about the table that only data classes have.
    fn is_table(&self) -> bool {
        matches!(self, Named::Exactly(text) if text == "__dataclass_fields__")
    }

    /// Whether this can be the name of something that Python itself gives to all objects.
    pub(crate) fn can_be_special(&self) -> bool {
        match self {
            Named::Exactly(text) => text.starts_with("__"),
            Named::Like(parts) => {
                let is_start = |part: &str| part.starts_with("__") || "__".starts_with(part);
                is_start(&parts[0]) && parts.last().is_none_or(|last| last.ends_with("__") || "__".ends_with(&**last))
            }
        }
    }
}

/// An attribute as the program knows it, with the name that Python has for it.
pub(crate) struct Known {
    text: String,
    pub name: Sym,
    member: Member,
}

impl Known {
    pub(crate) fn is_method(&self) -> bool {
        matches!(self.member, Member::Method(_))
    }
}

/// The parts that all these functions are made of.
pub(crate) struct Parts {
    pub what: What,
    pub how: How,
    pub name: Say,
    /// The new value, or the one for objects without the attribute.
    pub last: Say,
}

pub(crate) const OBJECT: Say = Say::Param(0);

impl Checker<'_, '_> {
    /// `getattr(object, name)` and the others, if it takes a function to find out.
    pub(crate) fn by_name(&mut self, id: ExprId, what: What, how: How, values: &[ExprId]) -> Option<Ty> {
        let ty = self.settle(values[0]);
        self.by_name_for(id, what, how, values, ty)
    }

    /// The same for an object with this type.
    pub(crate) fn by_name_for(
        &mut self,
        id: ExprId,
        what: What,
        how: How,
        values: &[ExprId],
        object: Ty,
    ) -> Option<Ty> {
        if self.lacks_base(object) {
            return Some(Ty::Unknown);
        }
        let is_enum = |&ty: &Ty| {
            let (Ty::Class(class) | Ty::Type(class) | Ty::ClassOf(class)) = ty else { return false };
            self.tree.classes[class as usize].is_enum()
        };
        if matches!(what, What::Set | What::Delete)
            && let Some(&ty) = self.out.known.alternatives(object).iter().find(|ty| is_enum(ty))
        {
            let what = format!("changing {} by a name is", self.a(ty));
            self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
            return Some(Ty::Unknown);
        }
        let name = self.possible_names(values[1]);
        if self.is_parsed(object)
            && let Some(ty) = self.argument_by_name(id, what, &name, values)
        {
            return Some(ty);
        }
        let mut args = vec![values[0]];
        if let Named::Like(_) = name {
            args.push(values[1]);
        }
        args.extend(&values[2..]);
        let mut types = vec![object];
        types.extend(args[1..].iter().map(|&arg| self.value(arg)));
        if let Named::Like(_) = name
            && !matches!(types[1], Ty::Str | Ty::Unknown)
        {
            self.fit(args[1], Ty::Str, None);
            return Some(Ty::Unknown);
        }
        let takes = self.taken_by_name(what, &name, &types);
        Some(self.call_written(id, Asked { what, how, name, takes }, &args))
    }

    /// What the program says about a name before it runs.
    pub(crate) fn possible_names(&self, id: ExprId) -> Named {
        match self.tree[id] {
            Expr::Str(text) => Named::Exactly(self.tree.texts[text as usize].clone().into_owned()),
            Expr::Name(name) => self.only_value(name).map_or(Named::anything(), |value| match self.tree[value] {
                Expr::Name(_) => Named::anything(),
                _ => self.possible_names(value),
            }),
            Expr::Join(_) | Expr::Binary(BinaryOp::Add, ..) => {
                let mut parts = vec![String::new()];
                self.text_parts(id, &mut parts);
                match <[String; 1]>::try_from(parts) {
                    Ok([only]) => Named::Exactly(only),
                    Err(parts) => Named::Like(parts),
                }
            }
            _ => Named::anything(),
        }
    }

    /// Adds the parts of a text that are written there. Something else starts another part.
    fn text_parts(&self, id: ExprId, parts: &mut Vec<String>) {
        match self.tree[id] {
            Expr::Str(text) => {
                let last = parts.last_mut().expect("there is always one");
                last.push_str(&self.tree.texts[text as usize]);
            }
            Expr::Binary(BinaryOp::Add, left, right) => {
                self.text_parts(left, parts);
                self.text_parts(right, parts);
            }
            Expr::Join(all) => {
                self.tree.items[all.range()].iter().for_each(|&part| self.text_parts(part, parts));
            }
            _ => parts.push(String::new()),
        }
    }

    /// The value of a variable of this function that only one statement sets.
    fn only_value(&self, name: Sym) -> Option<ExprId> {
        let code = &self.tree.functions[self.current? as usize];
        let is_param = self.tree.params(code).iter().any(|param| param.name.sym == name);
        let own = &self.tree.stmts[code.body.0.0 as usize..code.body.1.0 as usize];
        let mut values = own.iter().filter_map(|stmt| match stmt.kind {
            StmtKind::Assign { target, value } if target.sym == name => Some(value),
            _ => None,
        });
        let only = values.next().filter(|_| values.next().is_none() && !is_param)?;
        let sets = own.iter().filter(|stmt| stmt.kind.sets().is_some_and(|(target, _)| target.sym == name));
        (sets.count() == 1).then_some(only)
    }

    /// The types of the parameters, for these arguments.
    pub(crate) fn taken_by_name(&mut self, what: What, name: &Named, types: &[Ty]) -> Vec<Ty> {
        let mut takes = types.to_vec();
        if what == What::GetOr
            && let Some(&Ty::Empty(kind)) = types.last()
        {
            let found = self.types_by_name(types[0], name);
            let same = found.iter().copied().find(|&ty| self.out.known.kind(ty) == Some(kind));
            let settled = same.unwrap_or_else(|| self.out.known.settled(Ty::Empty(kind)));
            *takes.last_mut().expect("it has a default") = settled;
        }
        for ty in takes.iter_mut().filter(|ty| !matches!(ty, Ty::Type(_))) {
            *ty = self.out.known.widened(*ty);
        }
        takes
    }

    /// The types of all attributes that a name can stand for.
    fn types_by_name(&mut self, object: Ty, name: &Named) -> Vec<Ty> {
        let mut found = vec![];
        for class in self.classes_by_name(object) {
            for known in self.known_names(class, name) {
                let ty = self.type_by_name(class, known.member);
                found.extend(ty.filter(|ty| !found.contains(ty)));
            }
            if !self.members_by_name(class, name).is_empty() && !found.contains(&Ty::Class(class)) {
                found.push(Ty::Class(class));
            }
        }
        found
    }

    /// The classes of the program whose objects a value can be, each before those above it.
    pub(crate) fn classes_by_name(&self, object: Ty) -> Vec<u16> {
        let classes = |ty| match ty {
            Ty::Type(class) => vec![class],
            Ty::ClassOf(class) => self.out.known.family(class).collect(),
            Ty::Class(class) if self.tree.classes[class as usize].is_enum() => self.out.known.family(class).collect(),
            Ty::Class(class) if self.out.known.is_held(ty) => vec![class],
            Ty::Class(class) => self.classes_of(ty).unwrap_or_else(|| {
                // Named tuples and the classes of the library have attributes, too.
                let is_one = |&class: &u16| self.out.known.classes[class as usize].kind == ClassKind::Written;
                self.out.known.family(class).filter(is_one).collect()
            }),
            _ => vec![],
        };
        let mut all: Vec<u16> = self.out.known.alternatives(object).into_iter().flat_map(classes).collect();
        all.sort_by_key(|&class| std::cmp::Reverse(self.bases_of(class).count()));
        all.dedup();
        all
    }

    /// The attributes of a class that a name can stand for.
    pub(crate) fn known_names(&self, class: u16, name: &Named) -> Vec<Known> {
        self.known_members(class, name, false)
    }

    /// The same, where `is_own` asks for the attributes behind each `@cached_property`, too.
    fn known_members(&self, class: u16, asked: &Named, is_own: bool) -> Vec<Known> {
        let (tree, known) = (self.tree, &self.out.known.classes[class as usize]);
        // What the library calls its own things starts with `_`. Only a name that is written there
        // brings the others along.
        let is_plain = |name: &str| !name.starts_with('_') && matches!(asked, Named::Exactly(_));
        let is_library = |name: Name| Source::is_library(self.source.file_of(name.at)) && !is_plain(tree.name(name));
        let is_written = |span: Span, sym: Sym| self.source.snippet(span) == tree.symbols.name(sym);
        let mut all = vec![];
        let mut add = |text: Cow<str>, name_of: Sym, member: Member| {
            let is_other = |other: &Known| other.text != text;
            if asked.can_be(&text) && all.iter().all(is_other) {
                all.push(Known { text: text.into_owned(), name: name_of, member });
            }
        };
        for (at, field) in known.fields.iter().enumerate() {
            let is_behind = !is_own && tree.apart.contains(&field.name.sym);
            if !known.is_hidden(at) && !is_behind && !is_library(field.name) {
                add(tree.full_name(field.name), field.name.sym, Member::Field(at as u32));
            }
        }
        for &(sym, function) in &known.methods {
            let name = tree.functions[function as usize].name;
            // Nobody has written these where they are.
            if self.lessons.arguments.is_made(sym, function) {
                add(tree.symbols.name(sym).into(), sym, Member::Method(function));
            }
            let text = tree.symbols.name(sym);
            let is_shown = match is_library(name) {
                true => self.out.known.is_exception(class) && (is_of_errors(text) || !text.starts_with('_')),
                false => !is_special(text),
            };
            let is_set = || tree.set_by_init.iter().any(|set| set.0 == function);
            if !tree.apart.contains(&sym) && is_shown && (is_written(tree.name_span(name), sym) || is_set()) {
                add(tree.full_name(name), sym, Member::Method(function));
            }
            if tree.classes[class as usize].is_enum() && [Sym::NAME, Sym::VALUE].contains(&sym) {
                let text = tree.symbols.name(sym);
                add(text.into(), sym, Member::Method(function));
                add(format!("_{text}_").into(), sym, Member::Method(function));
            }
        }
        for &(sym, variable) in &known.shared {
            let text = tree.symbols.name(sym);
            if !is_special(text) || asked.is_table() {
                add(text.into(), sym, Member::Shared(variable));
            }
        }
        all
    }

    /// The members of an enum that a name can stand for. Each member has all others too.
    pub(crate) fn members_by_name(&self, class: u16, name: &Named) -> Vec<&str> {
        let names = &self.tree.members[self.tree.classes[class as usize].names.range()];
        names.iter().map(|member| self.tree.name(member.0)).filter(|text| name.can_be(text)).collect()
    }

    /// What happens if the name is that of a member.
    pub(crate) fn code_for_member(&self, parts: &Parts, class: u16, name: &Named) -> Option<Do> {
        let names = self.members_by_name(class, name);
        let enum_name = self.tree.classes[class as usize].name.sym;
        let find = self.tree.finders.iter().find(|of| of.0 == enum_name).filter(|_| !names.is_empty())?.2;
        let then = match parts.what {
            What::Has => Say::Bool(true),
            _ => Say::Call(find, vec![parts.name.clone()]),
        };
        let is_one = match name {
            Named::Exactly(_) => Say::Bool(true),
            Named::Like(_) => {
                Say::Call(self.library_name("_is_among"), vec![parts.name.clone(), Say::Text(names.join(" "))])
            }
        };
        Some(Do::If(is_one, vec![Do::Return(then)]))
    }

    /// The type of a method that the class itself gives, which takes the object as well.
    fn type_with_object(&mut self, class: u16, member: Member) -> Option<Ty> {
        let bound = self.type_by_name(class, member)?;
        let signed = self.out.known.signed(bound)?.clone();
        let params = [&[Ty::Class(class)], &signed.params[..]].concat();
        Some(self.out.known.function_of(params, signed.returns))
    }

    /// The type of a value that such an attribute has, or nothing if it can't be a value yet.
    fn type_by_name(&mut self, class: u16, member: Member) -> Option<Ty> {
        match member {
            Member::Field(at) => self.out.known.classes[class as usize].fields[at as usize].ty,
            Member::Shared(variable) => self.out.module.get(variable as usize).and_then(|variable| variable.ty),
            Member::Method(function) if self.tree.functions[function as usize].kind == MethodKind::Property => {
                Some(self.result_of(function, class))
            }
            Member::Method(function) => {
                let code = &self.tree.functions[function as usize];
                let is_plain = |param: &typhon_syntax::Param| !param.takes_many() && param.default.is_none();
                if code.generic.is_some() || !self.tree.params(code).iter().all(is_plain) {
                    return None;
                }
                let skipped = usize::from(code.kind != MethodKind::Static);
                let returns = self.result_of(function, class);
                let params = self.out.signatures[function as usize].params[skipped..].to_vec();
                Some(self.out.known.function_of(params, returns))
            }
        }
    }

    /// Whether a method can be a value that nobody has said the type of.
    fn can_be_value(&self, function: u32) -> bool {
        let code = &self.tree.functions[function as usize];
        code.generic.is_none() && !code.remarks.is_overload
    }

    /// The one type for all of these, which is `Any` if they have nothing in common.
    pub(crate) fn one_type(&mut self, types: &[Ty]) -> Ty {
        let can_be_none = types.iter().any(|ty| matches!(ty, Ty::None | Ty::Maybe(_)));
        let mut others: Vec<Ty> = vec![];
        for &ty in types.iter().filter(|&&ty| ty != Ty::None) {
            let ty = self.out.known.sure(ty);
            if !others.contains(&ty) {
                others.push(ty);
            }
        }
        match (&others[..], can_be_none) {
            (&[ty], false) => ty,
            (&[ty], true) => self.out.known.maybe(ty),
            _ => self.whatever(Sym::ANY),
        }
    }

    /// What such a function returns, and what is in it.
    pub(crate) fn answer_for(&mut self, asked: &Asked, span: Span) -> Answer {
        let Asked { what, how, name, takes } = asked;
        match what {
            What::Attributes => return Ok((takes[1], self.fill_attributes(takes[0]))),
            What::Data => return Ok((Ty::Bool, self.fill_fields(takes[0]))),
            What::Names => return Ok((takes[1], self.fill_names(takes[0]))),
            What::Note | What::Forget => return Ok((Ty::None, self.note_in_order(asked))),
            What::Copy => return Ok((takes[0], self.code_to_copy(takes[0], span)?)),
            What::Make => return Ok((self.whatever(Sym::ANY), self.code_to_make(asked))),
            _ => self.note_extras_of(asked),
        }
        let (name_to_say, last) = match name {
            Named::Exactly(text) => (Say::Text(text.clone()), Say::Param(1)),
            Named::Like(_) => (Say::Param(1), Say::Param(2)),
        };
        // A parameter that can only be `None` has no value to give back.
        let last = if takes.last() == Some(&Ty::None) { Say::None } else { last };
        let parts = Parts { what: *what, how: *how, name: name_to_say, last };
        let returns = self.returned_by_name(asked);
        let mut body = vec![];
        let is_class = self.is_one_of_classes(takes[0]);
        let is_type = |ty: Ty| matches!(ty, Ty::Type(_) | Ty::ClassOf(_));
        if !is_class && self.out.known.alternatives(takes[0]).into_iter().any(is_type) {
            return Err(self.unnamed(takes[0], span));
        }
        let classes = self.classes_by_name(takes[0]);
        for (at, &class) in classes.iter().enumerate() {
            if self.out.known.is_held(Ty::Class(class)) {
                let code = self.code_for_held(asked, &parts);
                body.push(Do::If(self.test_for(takes[0], class), code));
                continue;
            }
            let above = self.bases_of(class).skip(1).find(|above| !is_class && classes[at..].contains(above));
            let (mut found, is_all) = self.frozen_by_name(&parts, class, is_class);
            if is_all {
                body.push(Do::If(self.test_for(takes[0], class), found));
                continue;
            }
            if let Some((hook, code)) = self.hooked(&parts, class, is_class) {
                if above.is_none_or(|above| self.differs(class, above, hook)) {
                    body.push(Do::If(self.test_for(takes[0], class), code));
                }
                continue;
            }
            for known in self.names_for(*how, class, name) {
                // A class above it does the same for this one.
                if above.is_none_or(|above| self.differs(class, above, known.name))
                    || self.has_own_owner(class, known.name)
                {
                    found.extend(self.code_by_name(&parts, class, &known, asked));
                }
            }
            if *how != How::Own {
                found.extend(self.code_for_member(&parts, class, name));
            }
            if found.is_empty() {
                continue;
            }
            body.push(Do::If(self.test_for(takes[0], class), found));
        }
        if *how != How::Own && !name.is_table() {
            self.built_in_names(asked, &parts, span, &mut body)?;
        }
        body.extend(self.code_without(asked, &parts));
        Ok((returns, body))
    }

    /// The attributes of a class that this can be about.
    pub(crate) fn names_for(&self, how: How, class: u16, name: &Named) -> Vec<Known> {
        let mut all = self.known_members(class, name, how == How::Own);
        if how == How::Own {
            all.retain(|known| matches!(known.member, Member::Field(_)));
        }
        all
    }

    /// Whether only the members of an enum have this attribute, and not the enum.
    fn is_of_member(&self, class: u16, name: Sym) -> bool {
        self.tree.classes[class as usize].is_enum() && [Sym::NAME, Sym::VALUE].contains(&name)
    }

    /// Whether the value is an object of this class, or the class itself.
    pub(crate) fn test_for(&self, object: Ty, class: u16) -> Say {
        let name = self.out.known.classes[class as usize].name.sym;
        match object {
            Ty::Type(_) => Say::Bool(true),
            _ if self.is_one_of_classes(object) => OBJECT.is(Say::Name(name)),
            _ => OBJECT.is_a(name),
        }
    }

    /// Whether a value is always a class itself.
    pub(crate) fn is_one_of_classes(&self, ty: Ty) -> bool {
        self.out.known.alternatives(ty).into_iter().all(|ty| matches!(ty, Ty::Type(_) | Ty::ClassOf(_)))
    }

    /// Whether a class says something else about an attribute than the one above it.
    pub(crate) fn differs(&self, class: u16, above: u16, name: Sym) -> bool {
        let known = &self.out.known.classes;
        match (known[class as usize].member(name), known[above as usize].member(name)) {
            (Some(Member::Field(_)), Some(Member::Field(_))) => false,
            (Some(Member::Method(own)), Some(Member::Method(other))) => {
                let kind = |function: u32| self.tree.functions[function as usize].kind;
                kind(own) != kind(other)
            }
            (Some(Member::Shared(own)), Some(Member::Shared(other))) => own != other,
            (own, other) => own.is_some() || other.is_some(),
        }
    }

    /// The types that reading such an attribute can have, or nothing if only an `Any` can hold them.
    fn found_by_name(&mut self, asked: &Asked) -> Option<Vec<Ty>> {
        let (mut found, mut is_any) = (vec![], false);
        let is_class = self.is_one_of_classes(asked.takes[0]);
        for class in self.classes_by_name(asked.takes[0]) {
            if self.out.known.is_held(Ty::Class(class)) {
                for class in self.lessons.held.clone().into_iter().filter(|ty| matches!(ty, Ty::Type(_))) {
                    let asked = Asked { takes: vec![class], ..asked.clone() };
                    match self.found_by_name(&asked) {
                        Some(types) => found.extend(types),
                        None => is_any = true,
                    }
                }
                continue;
            }
            let mut own = vec![];
            for known in self.names_for(asked.how, class, &asked.name) {
                if is_class && self.is_of_member(class, known.name) {
                    continue;
                }
                let ty = match self.descriptor(class, known.name) {
                    Some(found) => {
                        self.given_by_descriptor(found, if is_class { Ty::Type(class) } else { Ty::Class(class) })
                    }
                    None if is_class && self.is_plain_method(&known) => self.type_with_object(class, known.member),
                    None => self.type_by_name(class, known.member),
                };
                is_any |= ty.is_none();
                own.extend(ty);
            }
            if !self.members_by_name(class, &asked.name).is_empty() {
                own.push(Ty::Class(class));
            }
            let hooks = if is_class { vec![] } else { self.found_by_hooks(asked.how, class, &asked.name) };
            // What the class says about the attribute goes for an `Any` that such a method returns.
            let is_known = !own.is_empty() && matches!(asked.name, Named::Exactly(_));
            is_any |= !is_class && !is_known && self.takes_any_name(class);
            found.extend(own);
            found.extend(hooks.into_iter().filter(|&ty| !(is_known && self.out.known.is_any(ty))));
        }
        (!is_any).then_some(found)
    }

    fn returned_by_name(&mut self, asked: &Asked) -> Ty {
        match asked.what {
            What::Has => Ty::Bool,
            What::Get | What::GetOr => {
                let Some(mut found) = self.found_by_name(asked) else { return self.whatever(Sym::ANY) };
                if found.contains(&Ty::Unknown) {
                    return Ty::Unknown;
                }
                if found.is_empty() && asked.name.is_table() {
                    return Ty::None;
                }
                if let Named::Exactly(name) = &asked.name
                    && let Some(detail) = Detail::in_text(name)
                {
                    found.extend(self.type_of_detail(asked.takes[0], detail));
                }
                if asked.what == What::GetOr {
                    found.extend(asked.takes.last());
                }
                if found.is_empty() { self.whatever(Sym::ANY) } else { self.one_type(&found) }
            }
            _ => Ty::None,
        }
    }

    /// Whether this is a method that needs an object.
    pub(crate) fn is_plain_method(&self, known: &Known) -> bool {
        matches!(known.member, Member::Method(function) if self.code_of(function).kind == MethodKind::Object)
    }

    /// What happens if the attribute has this name.
    pub(crate) fn code_by_name(&mut self, parts: &Parts, class: u16, known: &Known, asked: &Asked) -> Vec<Do> {
        let then = self.code_for(parts, class, known, asked);
        match asked.name {
            Named::Exactly(_) => then,
            Named::Like(_) => vec![Do::If(parts.name.clone().equals(&known.text), then)],
        }
    }

    /// What happens if the object has this attribute.
    fn code_for(&mut self, parts: &Parts, class: u16, known: &Known, asked: &Asked) -> Vec<Do> {
        if let Some(found) = self.descriptor(class, known.name).filter(|_| parts.how != How::Own) {
            return self.code_for_descriptor(found, (parts, asked), (class, known.name));
        }
        let is_class = self.is_one_of_classes(asked.takes[0]);
        let owner = if is_class { Say::Name(self.out.known.classes[class as usize].name.sym) } else { OBJECT };
        let attribute = || owner.clone().attribute(known.name);
        let lack = match known.member {
            Member::Field(at) if is_class => {
                let field = &self.out.known.classes[class as usize].fields[at as usize];
                // Python has something in the class that finds each part of a tuple and each slot.
                let is_found = self.tree.classes[class as usize].like != Like::Nothing || self.has_slots(class);
                return match field.default.or(is_found.then_some(ExprId::PLACEHOLDER)) {
                    Some(_) => vec![self.refuse_by_name(&format!("finding `{}` of a class by a name", known.text))],
                    None => vec![],
                };
            }
            Member::Field(at) if self.has_class_value(class, at) => self.own_mark(parts.how, class, known.name, at),
            Member::Field(at) => self.out.known.classes[class as usize].hidden(at as usize),
            _ => None,
        };
        let is_property = |function: u32| self.tree.functions[function as usize].kind == MethodKind::Property;
        let property = matches!(known.member, Member::Method(function) if is_property(function));
        if is_class && self.is_of_member(class, known.name) {
            return vec![];
        }
        if is_class && (property || !matches!(parts.what, What::Get | What::GetOr | What::Has)) {
            return vec![self.refuse_by_name(&format!("finding `{}` of a class by a name", known.text))];
        }
        if let (How::Own, Some(hidden)) = (parts.how, lack)
            && parts.what != What::Set
        {
            let then = match parts.what {
                What::Has => vec![Do::Return(Say::Bool(true))],
                What::Delete => vec![Do::Delete(OBJECT, known.name), Do::Return(Say::None)],
                _ => vec![Do::Return(attribute())],
            };
            return vec![Do::If(Say::Not(Box::new(OBJECT.attribute(hidden))), then)];
        }
        let error = self.class_symbol("AttributeError");
        match parts.what {
            What::Get | What::GetOr => {
                if let Member::Method(function) = known.member
                    && !property
                    && !self.can_be_value(function)
                {
                    return vec![self.refuse_by_name(&format!("finding `{}` by a name", known.text))];
                }
                let found = Do::Return(attribute());
                match (self.otherwise(parts, class, is_class), lack) {
                    (Some(other), Some(hidden)) => vec![Do::If(OBJECT.attribute(hidden), other), found],
                    (Some(other), None) if property => vec![Do::Try(vec![found], error, other)],
                    _ => vec![found],
                }
            }
            What::Has => {
                let other = self.otherwise(parts, class, is_class).expect("there is always an answer");
                let found = Do::Return(Say::Bool(true));
                match lack {
                    Some(hidden) => vec![Do::If(OBJECT.attribute(hidden), other), found],
                    None if property => vec![Do::Try(vec![Do::Say(attribute()), found], error, other)],
                    None => vec![found],
                }
            }
            What::Set => {
                let given = *asked.takes.last().expect("it has a value");
                vec![self.set_by_name(parts, class, known, given), Do::Return(Say::None)]
            }
            What::Delete => {
                let then = match known.member {
                    Member::Field(_) => Do::Delete(OBJECT, known.name),
                    // A statement like this calls the method that `@name.deleter` made.
                    _ if property && self.deleter(class, known.name).is_some() => Do::Delete(OBJECT, known.name),
                    _ if property => self.fail_by_name("_no_deleter", class, &known.text),
                    _ => return vec![],
                };
                vec![then, Do::Return(Say::None)]
            }
            _ => vec![],
        }
    }

    fn set_by_name(&mut self, parts: &Parts, class: u16, known: &Known, given: Ty) -> Do {
        let of_class = &self.out.known.classes[class as usize];
        let is_frozen = of_class.data.is_some_and(|data| data.frozen);
        let wanted = match known.member {
            Member::Field(at) if !is_frozen || parts.how != How::Hooked => of_class.fields[at as usize].ty,
            Member::Method(function) if self.tree.functions[function as usize].kind == MethodKind::Property => {
                let setter = self.tree.setter(known.name).and_then(|setter| of_class.method(setter));
                match setter {
                    Some(setter) => self.out.signatures[setter as usize].params.get(1).copied(),
                    None => return self.fail_by_name("_no_setter", class, &known.text),
                }
            }
            _ => None,
        };
        let put = Do::Put(OBJECT, known.name, parts.last.clone());
        match wanted {
            Some(wanted) => self.set_if_fits((given, wanted), parts, &known.text, put),
            None => self.refuse_by_name(&format!("setting `{}` by a name", known.text)),
        }
    }

    /// Sets an attribute if the value has the type that it wants, as far as that can be tested.
    pub(crate) fn set_if_fits(&self, (given, wanted): (Ty, Ty), parts: &Parts, name: &str, put: Do) -> Do {
        let types = &self.out.known;
        if wanted == Ty::Unknown || types.fits(given, wanted) || types.anything(given).is_some() {
            return put;
        }
        let refuse = self.refuse_by_name(&format!("giving `{name}` a value of another type"));
        match self.test_of(&parts.last, wanted).filter(|_| types.can_overlap(given, wanted)) {
            Some(test) => Do::Both(Box::new(Do::If(test, vec![put, Do::Return(Say::None)])), Box::new(refuse)),
            None => refuse,
        }
    }

    /// Whether a value has a type, if `isinstance` can tell.
    fn test_of(&self, value: &Say, ty: Ty) -> Option<Say> {
        match self.out.known.sure(ty) {
            Ty::Class(class) if self.classes_of(ty).is_some() => {
                Some(value.clone().is_a(self.out.known.classes[class as usize].name.sym))
            }
            Ty::Class(_) => None,
            ty => self.out.known.builtin_of(ty).map(|builtin| value.clone().is_a(Sym::of(builtin))),
        }
    }

    /// Calls a function of the library that raises an error about a class and a name.
    fn fail_by_name(&self, function: &str, class: u16, name: &str) -> Do {
        let class = self.tree.symbols.name(self.out.known.classes[class as usize].name.sym);
        Do::Say(Say::Call(self.library_name(function), vec![Say::Text(class.into()), Say::Text(name.into())]))
    }

    /// Stops the program where Python would go on.
    pub(crate) fn refuse_by_name(&self, what: &str) -> Do {
        let text = Say::Text(format!("{what} is not supported yet"));
        let stop = Say::Call(self.library_name("RefuseLater"), vec![Say::Bool(false), text]);
        Do::Both(Box::new(Do::Say(stop)), Box::new(Do::Say(Say::Call(self.library_name("_refused"), vec![]))))
    }

    pub(crate) fn class_symbol(&self, name: &str) -> Sym {
        let is_it = |class: &&typhon_syntax::Class| self.tree.name(class.name) == name;
        self.tree.classes.iter().find(is_it).expect("the library has it").name.sym
    }

    /// Adds what the types of Python have, and what it gives to all objects.
    fn built_in_names(
        &mut self,
        asked: &Asked,
        parts: &Parts,
        span: Span,
        body: &mut Vec<Do>,
    ) -> Result<(), Diagnostic> {
        let object = asked.takes[0];
        let mut special = vec![];
        let mut has_functions = self.gives_method(asked);
        // What finds an object that stands for a function.
        let mut stands = None;
        // The objects that can be called without being a function.
        let mut called = vec![];
        for ty in self.out.known.alternatives(object) {
            let (names, test): (Listed, Say) = match ty {
                Ty::Class(class) | Ty::Type(class) | Ty::ClassOf(class)
                    if self.tree.classes[class as usize].is_enum() =>
                {
                    for class in self.classes_by_name(ty) {
                        special.push((self.test_for(ty, class), self.names_of_enum(class, matches!(ty, Ty::Class(_)))));
                    }
                    continue;
                }
                Ty::Type(_) | Ty::ClassOf(_) if !asked.name.can_be_special() && !asked.name.can_be("mro") => continue,
                Ty::Class(_) if !asked.name.can_be_special() || self.out.known.is_held(ty) => continue,
                Ty::Class(_) | Ty::Function(_) if self.out.known.is_function(ty) => {
                    has_functions = true;
                    continue;
                }
                Ty::Class(class) if self.out.wrapped(self.tree, class).is_some() => {
                    let test = OBJECT.is_a(self.out.known.classes[class as usize].name.sym);
                    let names = self.names_of_python(class).ok_or_else(|| self.unnamed(ty, span))?;
                    stands = Some(test.clone());
                    (names.into_iter().map(String::from).collect(), test)
                }
                Ty::Class(class) if let Some(names) = self.names_of_python(class) => {
                    let test = OBJECT.is_a(self.out.known.classes[class as usize].name.sym);
                    (names.into_iter().map(String::from).collect(), test)
                }
                // Hardly any value is one of these, so the program only stops if it gets there.
                Ty::Class(class) if self.out.known.is_any(object) && self.classes_of(ty).is_none() => {
                    let what = format!("asking {} for an attribute by its name", self.a(ty));
                    let test = OBJECT.is_a(self.out.known.classes[class as usize].name.sym);
                    body.push(Do::If(test, vec![self.refuse_by_name(&what)]));
                    continue;
                }
                Ty::Class(_) => {
                    for class in self.classes_of(ty).ok_or_else(|| self.unnamed(ty, span))? {
                        let known = &self.out.known.classes[class as usize];
                        if !has_functions && known.method(Sym::CALL).is_some() {
                            called.push(OBJECT.is_a(known.name.sym));
                        }
                        let mut names = self.names_of_class(class, true).ok_or_else(|| self.unnamed(ty, span))?;
                        for known in self.known_names(class, &asked.name) {
                            names.remove(&known.text);
                        }
                        special.push((OBJECT.is_a(self.out.known.classes[class as usize].name.sym), names));
                    }
                    continue;
                }
                Ty::Type(_) | Ty::ClassOf(_) => {
                    for class in self.classes_by_name(ty) {
                        let mut names = self.names_of_class(class, false).ok_or_else(|| self.unnamed(ty, span))?;
                        names.extend(listed::TYPE.split(' ').map(String::from));
                        special.push((self.test_for(ty, class), names));
                    }
                    continue;
                }
                _ => {
                    let builtin = self.out.known.builtin_of(ty).ok_or_else(|| self.unnamed(ty, span))?;
                    let names = listed::of_type(builtin.name()).ok_or_else(|| self.unnamed(ty, span))?;
                    (names.into_iter().map(String::from).collect(), OBJECT.is_a(Sym::of(builtin)))
                }
            };
            special.push((test, names));
        }
        // Each function has a type of its own, and one test finds them all.
        let function = OBJECT.is_a(Sym::of(Builtin::Callable));
        if has_functions && asked.name.can_be_special() {
            special.push((function.clone(), listed::FUNCTION.split(' ').map(String::from).collect()));
        }
        let is_open = matches!(asked.name, Named::Like(_));
        for (test, names) in special {
            let names: Vec<String> = names.into_iter().filter(|name| asked.name.can_be(name)).collect();
            let is_among =
                || Say::Call(self.library_name("_is_among"), vec![parts.name.clone(), Say::Text(names.join(" "))]);
            let then = match (parts.what, is_open) {
                _ if names.is_empty() => continue,
                (What::Get | What::GetOr | What::Has, false) if let Some(detail) = Detail::in_text(&names[0]) => {
                    let (attribute, error) = (OBJECT.attribute(detail.sym()), self.class_symbol("AttributeError"));
                    let found = match parts.what {
                        What::Has => vec![Do::Say(attribute), Do::Return(Say::Bool(true))],
                        _ => vec![Do::Return(attribute)],
                    };
                    let can_lack = test == function || stands.as_ref() == Some(&test);
                    // Where a function goes, there can also be an object with a `__call__`.
                    match parts.what {
                        What::Has if can_lack => {
                            vec![Do::Try(found, error, vec![Do::Return(Say::Bool(false))])]
                        }
                        What::GetOr if can_lack => {
                            vec![Do::Try(found, error, vec![Do::Return(parts.last.clone())])]
                        }
                        What::Has => vec![Do::Return(Say::Bool(true))],
                        _ => found,
                    }
                }
                (What::Has, false) => vec![Do::Return(Say::Bool(true))],
                (_, false) => {
                    let what = format!("`{}` of {} by its name is", names[0], self.a(object));
                    return Err(Diagnostic::unsupported(&what, span));
                }
                (What::Has, true) => vec![Do::If(is_among(), vec![Do::Return(Say::Bool(true))])],
                _ => {
                    let what = self.refuse_by_name("finding what Python itself gives an object by its name");
                    vec![Do::If(is_among(), vec![what])]
                }
            };
            let others = if test == function { std::mem::take(&mut called) } else { vec![] };
            let then = others.into_iter().fold(then, |then, other| vec![Do::If(Say::Not(Box::new(other)), then)]);
            body.push(Do::If(test, then));
        }
        Ok(())
    }

    /// What Python itself gives to an enum or to its members.
    fn names_of_enum(&self, class: u16, is_member: bool) -> BTreeSet<String> {
        let code = &self.tree.classes[class as usize];
        let plain = match code.like {
            Like::Int { .. } => "int",
            Like::Text { .. } => "str",
            Like::Float => "float",
            _ => "",
        };
        let mut all: BTreeSet<&str> = listed::OBJECT.split(' ').collect();
        all.extend(listed::of_type(plain).unwrap_or_default());
        all.extend(if is_member { listed::MEMBER } else { listed::ENUM }.split(' '));
        if code.is_flag {
            all.extend(listed::FLAG.split(' '));
        }
        let own = self.known_names(class, &Named::anything());
        let is_other = |name: &&str| own.iter().all(|known| known.text != **name);
        all.into_iter().filter(is_other).map(String::from).collect()
    }

    /// Whether what is found can be a method, which is a function among the values of an `Any`.
    fn gives_method(&mut self, asked: &Asked) -> bool {
        let is_held = |class: u16| self.out.known.is_held(Ty::Class(class));
        self.out.known.is_any(asked.takes[0])
            && matches!(asked.what, What::Get | What::GetOr)
            && self.classes_by_name(asked.takes[0]).into_iter().any(|class| {
                if is_held(class) {
                    return self.gives_method_of_held(asked);
                }
                let is_method = |known: &Known| match known.member {
                    Member::Method(function) => self.code_of(function).kind != MethodKind::Property,
                    _ => false,
                };
                self.names_for(asked.how, class, &asked.name).iter().any(is_method)
            })
    }

    fn unnamed(&self, ty: Ty, span: Span) -> Diagnostic {
        let what = format!("asking {} for an attribute by its name is", self.a(ty));
        Diagnostic::unsupported(&what, span).help("it works for objects of the classes in the program")
    }

    /// What happens if the object has no such attribute.
    fn code_without(&self, asked: &Asked, parts: &Parts) -> Vec<Do> {
        let mut all = self.code_for_extras(asked, parts);
        all.extend(self.asked_last(asked, parts));
        all.extend(self.code_for_missing(asked, parts));
        all
    }

    /// What reads an attribute of an `Any` if it is none of the classes that can be asked by name,
    /// but another type has something with this name.
    fn read_by_others(&self, asked: &Asked) -> Vec<Do> {
        let (How::Hooked, Named::Exactly(name)) = (asked.how, &asked.name) else { return vec![] };
        let (tree, known) = (self.tree, &self.out.known);
        let mut body = vec![];
        for ty in known.alternatives(asked.takes[0]).into_iter().filter(|&ty| self.classes_by_name(ty).is_empty()) {
            match ty {
                Ty::Class(class) => {
                    let class = &known.classes[class as usize];
                    let fields = class.fields.iter().map(|field| field.name.sym);
                    let others = class.methods.iter().map(|method| method.0);
                    let mut all = fields.chain(others).chain(class.shared.iter().map(|shared| shared.0));
                    let found = all.find(|&sym| tree.symbols.name(sym) == name);
                    let is_it = OBJECT.is_a(class.name.sym);
                    body.extend(found.map(|sym| Do::If(is_it, vec![Do::Return(OBJECT.attribute(sym))])));
                }
                _ if let Some(builtin) = known.builtin_of(ty)
                    && listed::of_type(builtin.name()).is_some_and(|names| names.contains(&&**name)) =>
                {
                    let what = format!("reading `{name}` of `{}` as an `Any`", builtin.name());
                    body.push(Do::If(OBJECT.is_a(Sym::of(builtin)), vec![self.refuse_by_name(&what)]));
                }
                _ => {}
            }
        }
        body
    }

    fn code_for_missing(&self, asked: &Asked, parts: &Parts) -> Vec<Do> {
        if parts.how == How::Own {
            return self.missing_in_dictionary(asked, parts);
        }
        let kind = match asked.takes[0] {
            ty if self.is_one_of_classes(ty) => {
                return match parts.what {
                    What::Has => vec![Do::Return(Say::Bool(false))],
                    What::GetOr => vec![Do::Return(parts.last.clone())],
                    _ => {
                        let args = vec![OBJECT.attribute(Sym::DUNDER_NAME), parts.name.clone()];
                        vec![Do::Say(Say::Call(self.library_name("_missing_in_class"), args))]
                    }
                };
            }
            // Python adds the module to the names of the types that it has in C.
            Ty::Class(class) if self.out.wrapped(self.tree, class).is_some() => {
                Say::Text("functools._lru_cache_wrapper".into())
            }
            _ => Say::Call(Sym::of(Builtin::Named), vec![OBJECT]),
        };
        match parts.what {
            What::Has => vec![Do::Return(Say::Bool(false))],
            What::GetOr => vec![Do::Return(parts.last.clone())],
            What::Get | What::Delete => {
                let mut all = if parts.what == What::Get { self.read_by_others(asked) } else { vec![] };
                let classes = self.classes_by_name(asked.takes[0]).into_iter();
                for class in classes.filter(|&class| parts.what == What::Delete && !self.has_dictionary(class)) {
                    let slots = self.bases_of(class).flat_map(|class| self.slots(class).unwrap_or_default());
                    let empty =
                        |slot: &str| Do::Say(Say::Call(self.library_name("_empty"), vec![Say::Text(slot.into())]));
                    let slots = slots.filter(|slot| asked.name.can_be(slot));
                    let mut then: Vec<Do> =
                        slots.map(|slot| Do::If(parts.name.clone().equals(slot), vec![empty(slot)])).collect();
                    let args = vec![kind.clone(), parts.name.clone()];
                    then.push(Do::Say(Say::Call(self.library_name("_no_place"), args)));
                    all.push(Do::If(OBJECT.is_a(self.out.known.classes[class as usize].name.sym), then));
                }
                let missing = |names: Option<&Listed>| {
                    let own = |name: &&String| !name.starts_with("__");
                    let names: Vec<&str> = names.into_iter().flatten().filter(own).map(String::as_str).collect();
                    let args = vec![kind.clone(), parts.name.clone(), Say::Text(names.join(" "))];
                    Do::Say(Say::Call(self.library_name("_missing"), args))
                };
                let listed = self.listed_names(asked.takes[0]).unwrap_or_default();
                match &listed[..] {
                    [(_, names)] => all.push(missing(Some(names))),
                    _ => {
                        for (class, names) in &listed {
                            if let Some(class) = *class {
                                all.push(Do::If(self.test_for(asked.takes[0], class), vec![missing(Some(names))]));
                            }
                        }
                        all.push(missing(None));
                    }
                }
                all
            }
            What::Set => vec![Do::Say(Say::Call(self.library_name("_no_place"), vec![kind, parts.name.clone()]))],
            _ => vec![],
        }
    }
}

pub(crate) fn is_special(name: &str) -> bool {
    name.starts_with("__") && name.ends_with("__")
}

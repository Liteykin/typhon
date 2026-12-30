//! Classes that decide themselves what `object.name` does: `__getattr__`, `__getattribute__`,
//! `__setattr__` and `__delattr__`. Each such place calls a function that the compiler writes, which
//! asks the methods in the order that Python has.

use crate::asked::Reply;
use crate::by_name::{How, Named, OBJECT, Parts, What, is_special};
use crate::descriptors::has_descriptors;
use crate::types::Member;
use crate::walk::Checker;
use crate::written::Asked;
use crate::{Ty, Types};
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, Do, Expr, ExprId, MethodKind, Say, StmtKind, Sym, Tree};

/// The methods that have a say.
const HOOKS: [Sym; 4] = [Sym::GET_ATTR, Sym::GET_ATTRIBUTE, Sym::SET_ATTR, Sym::DELETE_ATTR];

/// Whether a method with this name gets the name of an attribute first.
pub(crate) fn takes_name(name: Sym) -> bool {
    HOOKS.contains(&name)
}

/// Whether any class of a program has one of these.
pub(crate) fn has_hooks(tree: &Tree) -> bool {
    tree.functions.iter().any(|code| code.class.is_some() && HOOKS.contains(&code.name.sym)) || has_descriptors(tree)
}

impl Types {
    pub(crate) fn has(&self, class: u16, name: Sym) -> bool {
        self.classes[class as usize].method(name).is_some()
    }
}

/// `object.hook(...)`
fn ask(hook: &'static str, args: Vec<Say>) -> Say {
    OBJECT.method(hook, args)
}

impl Checker<'_, '_> {
    /// Whether the code around this point looks past these methods, because a function that the
    /// compiler wrote has asked them already.
    pub(crate) fn is_past_hooks(&self) -> bool {
        let is_written = |function: u32| {
            let outer = self.tree.functions[function as usize].inner.and_then(|inner| inner.outer);
            self.lessons.written.has(function) || outer.is_some_and(|outer| self.lessons.written.has(outer))
        };
        self.current.is_some_and(is_written)
    }

    /// Whether nothing but the place of an attribute matters here.
    pub(crate) fn is_raw(&self, place: ExprId) -> bool {
        self.lessons.raw.contains(&place) || self.tree.own_attributes.contains(&place) || self.is_past_hooks()
    }

    /// Whether objects with this type have a say in how an attribute is read.
    fn finds_itself(&self, object: Ty, name: Sym) -> bool {
        let known = &self.out.known;
        let is_object = |&ty: &Ty| matches!(ty, Ty::Class(_));
        if known.held.is_some() && !self.is_past_hooks() && self.reads_held(object, name) {
            return true;
        }
        if !self.has_hooks || self.is_past_hooks() {
            return false;
        }
        if self.asks_descriptor(object, name) {
            return true;
        }
        if is_special(self.tree.symbols.name(name))
            || !matches!(object, Ty::Class(_) | Ty::Union(_))
            || !known.alternatives(object).iter().all(is_object)
        {
            return false;
        }
        let finds = |class: u16| {
            let has_answer = known.has(class, Sym::GET_ATTR);
            has_answer && self.can_be_missing(class, name)
                || known.has(class, Sym::GET_ATTRIBUTE)
                || self.can_be_extra(class, name)
                || self.descriptor(class, name).is_some()
        };
        let is_known = |class: u16| known.classes[class as usize].member(name).is_some() || finds(class);
        let all = known.alternatives(object);
        all.iter().filter_map(|&ty| known.class_number(ty)).all(is_known)
            && self.classes_by_name(object).into_iter().any(finds)
    }

    /// Whether Python can fail to find an attribute of an object with this class.
    fn can_be_missing(&self, class: u16, name: Sym) -> bool {
        match self.out.known.classes[class as usize].member(name) {
            Some(Member::Field(at)) => {
                let field = &self.out.known.classes[class as usize].fields[at as usize];
                field.lack.is_some() && field.default.is_none()
            }
            Some(Member::Method(function)) => self.tree.functions[function as usize].kind == MethodKind::Property,
            Some(Member::Shared(_)) => self.asks_descriptor(Ty::Type(class), name),
            None => true,
        }
    }

    /// Whether some object with this type has a method for this.
    pub(crate) fn has_hook(&self, object: Ty, hook: Sym) -> bool {
        self.has_hooks
            && matches!(object, Ty::Class(_) | Ty::Union(_))
            && self.classes_by_name(object).into_iter().any(|class| self.out.known.has(class, hook))
    }

    /// Reports `object.__dict__` or `object.__class__` where the `__getattribute__` of a class would
    /// have to give that.
    pub(crate) fn is_asked_first(&mut self, id: ExprId, object: Ty, name: &str) -> bool {
        let span = self.tree.span(id);
        if !self.has_hook(object, Sym::GET_ATTRIBUTE) || self.is_past_hooks() || self.source.is_built_in(span) {
            return false;
        }
        let what = format!("`{name}` of an object whose class has a `__getattribute__` is");
        self.report(Diagnostic::unsupported(&what, span));
        true
    }

    /// `object.name`, if the class of the object has a say in that.
    pub(crate) fn read_by_hook(&mut self, id: ExprId, object: ExprId, name: Sym) -> Option<Ty> {
        if self.is_behind_proxy(id, object) {
            return Some(Ty::Unknown);
        }
        if self.tree.own_attributes.contains(&id) && self.is_asked_first(id, self.out.types[object.index()], "__dict__")
        {
            return Some(Ty::Unknown);
        }
        if self.is_only_own(id, true) {
            return Some(self.read_own(id, object, name));
        }
        if !self.has_hooks && self.out.known.held.is_none() || self.tree.own_attributes.contains(&id) {
            return None;
        }
        let ty = self.out.types[object.index()];
        if self.is_new(object)
            && let Ty::Class(class) = ty
            && let Some(Member::Field(at)) = self.out.known.classes[class as usize].member(name)
            && self.out.known.has(class, Sym::GET_ATTR)
        {
            let is_set = self.building.as_ref().is_some_and(|new| self.flow.has(new.first + at));
            if is_set && ![Sym::GET_ATTRIBUTE, Sym::SET_ATTR].into_iter().any(|hook| self.has_hook(ty, hook)) {
                return None;
            }
            self.note_lack(class, name, true);
        }
        if !self.finds_itself(ty, name) {
            return None;
        }
        if self.is_new(object) {
            self.let_out(self.tree.span(object));
        }
        if !self.check_class_read(id, ty, name) {
            return Some(Ty::Unknown);
        }
        let asked = self.asked_for(What::Get, How::Hooked, name, vec![ty]);
        if let StmtKind::Change { place, .. } = self.tree[self.at].kind
            && place == id
        {
            // The old value comes from there, and the statement still needs to know its place.
            let (function, returns) = self.function_for(asked, self.tree.span(id))?;
            self.out.gets.insert(id, function);
            self.note_call(id, function);
            return Some(returns);
        }
        Some(self.call_written(id, asked, &[object]))
    }

    pub(crate) fn asked_for(&mut self, what: What, how: How, name: Sym, types: Vec<Ty>) -> Asked {
        let class = self.classes_by_name(types[0]).first().copied();
        let known = &self.out.known;
        let own = class.and_then(|class| {
            let class = &known.classes[class as usize];
            Some(match class.member(name)? {
                Member::Field(at) => self.tree.full_name(class.fields[at as usize].name).into_owned(),
                Member::Method(function) => {
                    self.tree.full_name(self.tree.functions[function as usize].name).into_owned()
                }
                Member::Shared(_) => return None,
            })
        });
        let name = Named::Exactly(own.unwrap_or_else(|| self.tree.symbols.name(name).into()));
        let takes = self.taken_by_name(what, &name, &types);
        Asked { what, how, name, takes }
    }

    /// `object.name(...)`, if the class of the object says what `object.name` is, or if this calls
    /// one of its methods for that directly.
    pub(crate) fn method_by_hook(&mut self, id: ExprId, name: Sym, args: &[Arg]) -> Option<Ty> {
        if self.is_behind_proxy(id, args[0].value) {
            return Some(Ty::Unknown);
        }
        let what = match name {
            Sym::GET_ATTRIBUTE => What::Get,
            Sym::SET_ATTR => What::Set,
            Sym::DELETE_ATTR => What::Delete,
            Sym::OWN_DIR => return self.names_by_python(id, args),
            // Python looks for this method in the class.
            Sym::REPLACED => return None,
            _ => return self.call_by_hook(id, name, args),
        };
        self.call_hook(id, what, name, args)
    }

    pub(crate) fn call_by_hook(&mut self, id: ExprId, name: Sym, args: &[Arg]) -> Option<Ty> {
        let object = args[0].value;
        let ty = self.out.types[object.index()];
        // Among several types, each has a branch of its own.
        if !self.finds_itself(ty, name) || !self.out.known.is_held(ty) && self.reads_held(ty, name) {
            return None;
        }
        let slot = ExprId::new(object.index() + 1);
        if !matches!(self.tree[slot], Expr::Skip(_)) {
            let what = "calling what `__getattr__` or `__getattribute__` finds is";
            self.report(Diagnostic::unsupported(what, self.tree.span(id)));
            return Some(Ty::Unknown);
        }
        if self.is_new(object) {
            self.let_out(self.tree.span(object));
        }
        let asked = self.asked_for(What::Get, How::Hooked, name, vec![ty]);
        if !asked.takes.contains(&Ty::Unknown) {
            self.call_written(slot, asked, &[object]);
            let span = self.tree.span(object).to(self.member_span(object, name));
            self.lessons.found_methods.push((id, slot, span));
        }
        Some(Ty::Unknown)
    }

    /// `object.__setattr__(self, name, value)`, `super().__setattr__(name, value)` and the like, where
    /// no class of the program says what that does.
    fn call_hook(&mut self, id: ExprId, what: What, hook: Sym, args: &[Arg]) -> Option<Ty> {
        let first = args[0].value;
        let has = |class: u16| self.out.known.has(class, hook);
        let is_object = matches!(self.tree[first], Expr::Name(Sym::OBJECT));
        let (values, object) = match self.out.types[first.index()] {
            _ if is_object => (&args[1..], None),
            Ty::Type(class) if !has(class) => (&args[1..], None),
            Ty::Class(class) if !has(class) => (args, None),
            Ty::Super(class) if !self.out.known.classes[class as usize].base.is_some_and(has) => (args, Some(class)),
            _ => return None,
        };
        let wanted = if what == What::Set { 3 } else { 2 };
        if values.len() != wanted
            || values.iter().any(|arg| arg.name.is_some() || matches!(self.tree[arg.value], Expr::Spread(_)))
        {
            let title = format!(
                "`{}` takes the object, a name{}",
                self.tree.symbols.name(hook),
                match what {
                    What::Set => " and a value",
                    _ => "",
                }
            );
            self.report(Diagnostic::new("E0205", title, self.tree.span(id), ""));
            return Some(Ty::Unknown);
        }
        let values: Vec<ExprId> = values.iter().map(|arg| arg.value).collect();
        let own = match object {
            Some(_) => Some(self.own_name()?),
            None => None,
        };
        let ty = object.map_or_else(|| self.value(values[0]), Ty::Class);
        // A frozen data class has such a method, too, which refuses.
        let changes = matches!(what, What::Set | What::Delete);
        let frozen = |class: u16| {
            let mut above = self.bases_of(class);
            above.any(|class| self.tree.classes[class as usize].data.is_some_and(|data| data.frozen))
        };
        let is_frozen = match (self.out.types[args[0].value.index()], ty) {
            (Ty::Super(class), _) => self.out.known.classes[class as usize].base.is_some_and(frozen),
            (_, Ty::Class(class)) => !is_object && frozen(class),
            _ => false,
        };
        if changes && is_frozen && object.is_some() {
            let what = "calling this method of a frozen class is";
            let problem = Diagnostic::unsupported(what, self.tree.span(id));
            let method = self.tree.symbols.name(hook);
            self.report(problem.help(format!("`object.{method}(self, ...)` changes the object")));
            return Some(Ty::Unknown);
        }
        // Only the method that Python itself has can go on to one of a class below.
        let is_own = matches!(self.tree[first], Expr::Name(_)) && !is_object && self.has_hook(ty, hook);
        let how = if is_own || changes && is_frozen { How::Hooked } else { How::Raw };
        self.by_python(id, what, how, &values, (ty, own))
    }

    /// `super().__dir__()` and `object.__dir__(self)` in a `__dir__`, whose result gets sorted.
    fn names_by_python(&mut self, id: ExprId, args: &[Arg]) -> Option<Ty> {
        let first = args[0].value;
        let has = |class: u16| self.out.known.has(class, Sym::OWN_DIR);
        let object = match (self.out.types[first.index()], args) {
            _ if self.current.is_none_or(|current| self.tree.functions[current as usize].name.sym != Sym::OWN_DIR) => {
                None
            }
            (_, &[_, Arg { value, .. }]) if matches!(self.tree[first], Expr::Name(Sym::OBJECT)) => Some(value),
            (Ty::Super(class), [_]) if !self.out.known.classes[class as usize].base.is_some_and(has) => {
                let own = self.own_name()?;
                self.lessons.replies.push(Reply::Name(first, own));
                Some(first)
            }
            _ => None,
        };
        let known = &self.out.known;
        let is_missing =
            known.class(self.out.types[first.index()]).is_some_and(|class| class.method(Sym::OWN_DIR).is_none());
        if object.is_none() && (is_missing || matches!(self.tree[first], Expr::Name(Sym::OBJECT))) {
            let what = "`__dir__` of an object whose class has none of its own is";
            let problem = Diagnostic::unsupported(what, self.tree.span(id));
            self.report(problem.help("`dir` lists the names in order"));
            return Some(Ty::Unknown);
        }
        self.becomes_library_call_with(id, "_dir_by_python", Source::VALUES, &[object?])
    }

    /// The first parameter of the method around this point.
    fn own_name(&self) -> Option<Sym> {
        let code = &self.tree.functions[self.current? as usize];
        let is_method = code.class.is_some() && code.inner.is_none() && code.kind == MethodKind::Object;
        is_method.then(|| self.tree.params(code)[0].name.sym)
    }

    /// The fields of all frozen data classes above a class, each with the class that it is frozen in.
    pub(crate) fn frozen_fields(&self, class: u16) -> Vec<(Sym, u16)> {
        let data = |class: u16| self.tree.classes[class as usize].data;
        let mut all = vec![];
        for frozen in self.bases_of(class).filter(|&above| data(above).is_some_and(|data| data.frozen)) {
            for above in self.bases_of(frozen).filter(|&above| data(above).is_some()) {
                let own = &self.tree.params[self.tree.classes[above as usize].fields.range()];
                all.extend(own.iter().map(|field| (field.name.sym, frozen)));
            }
        }
        all
    }

    /// What setting or deleting an attribute by its name does for a class that is a frozen data
    /// class or below one, and whether that is everything. Objects of a plain class below one can
    /// still change what is no field.
    pub(crate) fn frozen_by_name(&self, parts: &Parts, class: u16, is_class: bool) -> (Vec<Do>, bool) {
        let known = &self.out.known;
        let changes = matches!(parts.what, What::Set | What::Delete) && parts.how == How::Hooked && !is_class;
        if !changes || known.has(class, Sym::SET_ATTR) {
            return (vec![], false);
        }
        let fields = self.frozen_fields(class);
        let is_frozen = |class: u16| known.classes[class as usize].data.is_some_and(|data| data.frozen);
        if fields.is_empty() && !is_frozen(class) {
            return (vec![], false);
        }
        let action = if parts.what == What::Set { "assign to" } else { "delete" };
        let args = vec![Say::Text(action.into()), parts.name.clone()];
        let refuse = Do::Say(Say::Call(self.function_in("dataclasses", "_frozen"), args));
        let mut all = vec![];
        if is_frozen(class) {
            let plain: Vec<u16> = known.family(class).filter(|&below| !is_frozen(below)).collect();
            if plain.is_empty() {
                return (vec![refuse], true);
            }
            all.push(plain.into_iter().fold(refuse.clone(), |then, below| {
                let name = known.classes[below as usize].name.sym;
                Do::If(Say::Not(Box::new(OBJECT.is_a(name))), vec![then])
            }));
        }
        for text in fields.into_iter().map(|field| self.tree.symbols.name(field.0)) {
            all.push(Do::If(parts.name.clone().equals(text), vec![refuse.clone()]));
        }
        (all, false)
    }

    /// Where a class has none of these methods, `object.name` does what Python itself does.
    pub(crate) fn hooked(&self, parts: &Parts, class: u16, is_class: bool) -> Option<(Sym, Vec<Do>)> {
        let has = |hook: Sym| self.out.known.has(class, hook);
        if parts.how != How::Hooked || is_class {
            return None;
        }
        let name = parts.name.clone();
        let error = self.class_symbol("AttributeError");
        let (hook, code) = match parts.what {
            What::Get | What::GetOr | What::Has => {
                let read = self.with_answer(parts, ask("__getattribute__", vec![name]));
                let code = match self.otherwise(parts, class, is_class) {
                    Some(other) => vec![Do::Try(read, error, other)],
                    None => read,
                };
                (Sym::GET_ATTRIBUTE, code)
            }
            What::Set => {
                let set = ask("__setattr__", vec![name, parts.last.clone()]);
                (Sym::SET_ATTR, vec![Do::Say(set), Do::Return(Say::None)])
            }
            What::Delete => (Sym::DELETE_ATTR, vec![Do::Say(ask("__delattr__", vec![name])), Do::Return(Say::None)]),
            _ => return None,
        };
        has(hook).then_some((hook, code))
    }

    /// Gives back what was found, or that it is there.
    pub(crate) fn with_answer(&self, parts: &Parts, found: Say) -> Vec<Do> {
        match parts.what {
            What::Has => vec![Do::Say(found), Do::Return(Say::Bool(true))],
            _ => vec![Do::Return(found)],
        }
    }

    /// What reading an attribute gives if the object doesn't have it, or nothing if that raises the
    /// error of Python.
    pub(crate) fn otherwise(&self, parts: &Parts, class: u16, is_class: bool) -> Option<Vec<Do>> {
        let last = match parts.what {
            What::Has => Some(vec![Do::Return(Say::Bool(false))]),
            What::GetOr => Some(vec![Do::Return(parts.last.clone())]),
            _ => None,
        };
        if parts.how != How::Hooked || is_class || !self.out.known.has(class, Sym::GET_ATTR) {
            return last;
        }
        let found = self.with_answer(parts, ask("__getattr__", vec![parts.name.clone()]));
        Some(match last {
            Some(last) => vec![Do::Try(found, self.class_symbol("AttributeError"), last)],
            None => found,
        })
    }

    /// Asks `__getattr__` after all names have been tried.
    pub(crate) fn asked_last(&self, asked: &Asked, parts: &Parts) -> Vec<Do> {
        let is_read = matches!(parts.what, What::Get | What::GetOr | What::Has);
        if !is_read || parts.how != How::Hooked || matches!(asked.takes[0], Ty::Type(_) | Ty::ClassOf(_)) {
            return vec![];
        }
        let classes = self.classes_by_name(asked.takes[0]);
        let has = |class: u16| self.out.known.has(class, Sym::GET_ATTR);
        let is_first = |&class: &u16| {
            has(class) && !self.bases_of(class).skip(1).any(|above| classes.contains(&above) && has(above))
        };
        let code = |class: u16| {
            self.otherwise(parts, class, false).map(|code| Do::If(self.test_for(asked.takes[0], class), code))
        };
        classes.iter().copied().filter(is_first).filter_map(code).collect()
    }

    /// The types of what these methods return for an attribute.
    pub(crate) fn found_by_hooks(&mut self, how: How, class: u16, name: &Named) -> Vec<Ty> {
        if how != How::Hooked || !self.has_hooks {
            return vec![];
        }
        let is_there = match name {
            Named::Exactly(_) => {
                self.known_names(class, name).first().is_some_and(|known| !self.can_be_missing(class, known.name))
            }
            Named::Like(_) => false,
        };
        let hooks = [Sym::GET_ATTRIBUTE, Sym::GET_ATTR];
        let asked = &hooks[..if is_there { 1 } else { 2 }];
        let methods = asked.iter().filter_map(|&hook| self.out.known.classes[class as usize].method(hook));
        let methods: Vec<u32> = methods.collect();
        methods.into_iter().map(|method| self.result_of(method, class)).collect()
    }

    /// Whether setting an attribute here calls `__setattr__`, or whether only some dictionary has a
    /// place for it.
    pub(crate) fn sets_by_hook(&self, place: ExprId) -> bool {
        let Expr::Attribute { object, name } = self.tree[place] else { return false };
        let ty = self.out.types[object.index()];
        self.has_hooks
            && !self.is_past_hooks()
            && !self.tree.own_attributes.contains(&place)
            && !self.is_of_library(place, name)
            && (!self.lessons.raw.contains(&place) && self.has_hook(ty, Sym::SET_ATTR)
                || self.is_kept_extra(object, name)
                || self.changes_descriptor(place))
    }

    /// Whether this is what an object of the library has for itself, which no program can mention.
    fn is_of_library(&self, place: ExprId, name: Sym) -> bool {
        self.tree.symbols.name(name).starts_with('_') && self.source.is_built_in(self.tree.span(place))
    }

    /// Whether `object.name` is in the hidden dictionary of the object, if it is there at all.
    fn is_kept_extra(&self, object: ExprId, name: Sym) -> bool {
        let Ty::Class(class) = self.out.types[object.index()] else { return false };
        self.can_be_extra(class, name) && !self.is_own_object(object, class)
    }

    /// Whether an object has a place of its own for what stands left of `=`.
    pub(crate) fn is_field(&self, place: ExprId) -> bool {
        let Expr::Attribute { object, name } = self.tree[place] else { return false };
        let class = self.out.known.class(self.out.types[object.index()]);
        class.is_some_and(|class| matches!(class.member(name), Some(Member::Field(_))))
    }

    /// `object.name = value` for a class with `__setattr__`. The attribute still has the type that
    /// its first value gives it.
    pub(crate) fn put_by_hook(&mut self, place: ExprId, value: ExprId) {
        let Expr::Attribute { object, name } = self.tree[place] else { return };
        let ty = self.out.types[object.index()];
        let is_field = self.is_field(place);
        if is_field {
            self.put_plain(place, value);
        }
        self.forget_place(place);
        let of_descriptor = self.out.known.class_number(ty).and_then(|class| self.taken_by_descriptor(class, name));
        let is_asked = !self.lessons.raw.contains(&place) && self.has_hook(ty, Sym::SET_ATTR);
        if let (false, Ty::Class(class)) = (is_asked, ty)
            && !self.check_change(place, (class, name), Sym::SET)
        {
            return;
        }
        if !is_asked && of_descriptor.is_none() {
            self.value(value);
            let given = self.settle(value);
            self.out.types[place.index()] = given;
            return self.store_by_hook(place, (object, name), given);
        }
        let wanted = of_descriptor.filter(|_| !is_asked).unwrap_or_else(|| self.set_by(ty));
        let field = self.out.types[place.index()];
        let given = match field {
            _ if is_field && field != Ty::Unknown => field,
            _ if self.fit(value, wanted, None) => self.settle(value),
            _ => return,
        };
        if !self.out.known.fits(given, wanted) && self.out.known.anything(wanted).is_none() {
            return self.mismatch(value, given, wanted, None);
        }
        self.store_by_hook(place, (object, name), given);
    }

    /// What the `__setattr__` of a class takes, or one below it.
    fn set_by(&self, object: Ty) -> Ty {
        let classes = self.classes_by_name(object).into_iter();
        let method = classes.filter_map(|class| self.out.known.classes[class as usize].method(Sym::SET_ATTR)).last();
        method.and_then(|method| self.out.signatures[method as usize].params.get(2).copied()).unwrap_or(Ty::Unknown)
    }

    /// Notes the function that sets an attribute to a value of this type.
    fn store_by_hook(&mut self, place: ExprId, (object, name): (ExprId, Sym), given: Ty) {
        let ty = self.out.types[object.index()];
        if self.is_new(object) {
            self.let_out(self.tree.span(object));
        }
        if let Ty::Class(class) = ty
            && self.is_field(place)
        {
            // Nobody knows whether the method does what its name says.
            self.note_lack(class, name, true);
        }
        let how = if self.lessons.raw.contains(&place) { How::Raw } else { How::Hooked };
        let asked = self.asked_for(What::Set, how, name, vec![ty, given]);
        if let Some((function, _)) = self.function_for(asked, self.tree.span(place)) {
            self.out.sets.insert(place, function);
            self.note_call(place, function);
        }
    }

    /// Whether this is an attribute that a `SimpleNamespace` keeps in its dictionary.
    pub(crate) fn changes_space(&self, place: ExprId) -> bool {
        let Expr::Attribute { object, name } = self.tree[place] else { return false };
        let class = self.out.known.class_number(self.out.types[object.index()]);
        class.is_some_and(|class| {
            self.is_namespace_below(class) && self.out.known.classes[class as usize].member(name).is_none()
        })
    }

    /// The same after `object.name op= value` for a place that the object has.
    pub(crate) fn change_by_hook(&mut self, place: ExprId) {
        let Expr::Attribute { object, name } = self.tree[place] else { return };
        let Some(class) = self.out.known.class_number(self.out.types[object.index()]) else { return };
        let known = &self.out.known.classes[class as usize];
        let given = match known.member(name) {
            Some(Member::Field(at)) => known.fields[at as usize].ty.unwrap_or(Ty::Unknown),
            _ => self.taken_by_descriptor(class, name).unwrap_or(self.out.types[place.index()]),
        };
        self.store_by_hook(place, (object, name), given);
    }

    /// `del object.name` for a class with `__delattr__`. Returns whether it is one.
    pub(crate) fn delete_by_hook(&mut self, place: ExprId, object: ExprId, name: Sym) -> bool {
        let ty = self.out.types[object.index()];
        let is_extra = self.has_hooks && self.is_kept_extra(object, name);
        let is_asked = !self.is_raw(place) && self.has_hook(ty, Sym::DELETE_ATTR);
        if self.is_past_hooks() || !is_asked && !is_extra && !self.changes_descriptor(place) {
            return false;
        }
        self.forget_place(place);
        if let (false, Ty::Class(class)) = (is_asked, ty)
            && !self.check_change(place, (class, name), Sym::DELETE)
        {
            return true;
        }
        if self.is_new(object) {
            self.let_out(self.tree.span(object));
        }
        let how = if self.lessons.raw.contains(&place) { How::Raw } else { How::Hooked };
        let asked = self.asked_for(What::Delete, how, name, vec![ty]);
        if !asked.takes.contains(&Ty::Unknown) {
            self.call_written(place, asked, &[object]);
            self.lessons.as_calls.push(self.at);
        }
        true
    }
}

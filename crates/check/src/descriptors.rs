//! Descriptors: objects that a class has as attributes, and that say themselves what `object.name`
//! does, with `__get__`, `__set__` and `__delete__`. Reading, setting and deleting such a name calls
//! a function that the compiler writes, which asks them in the order that Python has.

use crate::asked::Reply;
use crate::by_name::{OBJECT, Parts, What};
use crate::types::Member;
use crate::walk::Checker;
use crate::written::Asked;
use crate::{Signature, Ty, Use};
use typhon_base::Diagnostic;
use typhon_syntax::{Builtin, Do, Expr, ExprId, Name, Say, Shared, StmtKind, Sym, Tree};

const METHODS: [Sym; 3] = [Sym::GET, Sym::SET, Sym::DELETE];

/// Whether any class of a program has one of these methods.
pub(crate) fn has_descriptors(tree: &Tree) -> bool {
    tree.functions.iter().any(|code| code.class.is_some() && METHODS.contains(&code.name.sym))
}

/// What the class of a descriptor can do.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Descriptor {
    class: u16,
    get: Option<u32>,
    set: Option<u32>,
    delete: Option<u32>,
}

impl Descriptor {
    /// Whether it comes before what the object itself has under that name.
    pub fn comes_first(&self) -> bool {
        self.set.is_some() || self.delete.is_some()
    }
}

impl Checker<'_, '_> {
    fn descriptor_of(&self, ty: Ty) -> Option<Descriptor> {
        let Ty::Class(class) = ty else { return None };
        let [get, set, delete] = METHODS.map(|name| self.out.known.classes[class as usize].method(name));
        (get.is_some() || set.is_some() || delete.is_some()).then_some(Descriptor { class, get, set, delete })
    }

    /// What a class has under a name, if that is a descriptor.
    pub(crate) fn descriptor(&self, class: u16, name: Sym) -> Option<Descriptor> {
        if !self.has_descriptors {
            return None;
        }
        let Some(Member::Shared(variable)) = self.out.known.classes[class as usize].member(name) else { return None };
        self.descriptor_in(variable)
    }

    fn descriptor_in(&self, variable: u32) -> Option<Descriptor> {
        let all = if self.out.module.is_empty() { &self.variables } else { &self.out.module };
        self.descriptor_of(all.get(variable as usize)?.ty?)
    }

    /// Whether `object.name` asks a descriptor. The object can be a class, too.
    pub(crate) fn asks_descriptor(&self, object: Ty, name: Sym) -> bool {
        self.has_descriptors
            && match object {
                Ty::Type(class) => self.descriptor(class, name).is_some_and(|found| found.get.is_some()),
                Ty::ClassOf(class) | Ty::Class(class) => {
                    self.out.known.family(class).any(|class| self.descriptor(class, name).is_some())
                }
                _ => false,
            }
    }

    /// Whether a class has a descriptor under this name, so that nothing that sets it on an object
    /// makes an attribute of the object. Nobody knows the types of values that early.
    pub(crate) fn is_descriptor(&self, class: usize, shared: &Shared) -> bool {
        if !self.has_descriptors {
            return false;
        }
        let made = match self.tree[shared.value] {
            Expr::Call { callee, .. } => match self.out.scope.get(callee) {
                Use::Class(class) => Some(class),
                _ => None,
            },
            _ => None,
        };
        made.is_some_and(|made| {
            let own = |&class: &u16| self.tree.classes[class as usize].methods;
            let is_one = |f: u32| METHODS.contains(&self.tree.functions[f as usize].name.sym);
            self.bases_of(made).any(|class| (own(&class).0..own(&class).1).any(is_one))
        }) || self.lessons.descriptors.contains(&(class, shared.name.sym))
    }

    /// Whether a class or one above it has a descriptor under this name.
    pub(crate) fn has_descriptor_above(&self, class: usize, name: Sym) -> bool {
        self.has_descriptors
            && self.bases_of(class as u16).any(|class| {
                let all = &self.tree.shared[self.tree.classes[class as usize].shared.range()];
                let is_it = |shared: &&Shared| !shared.is_default && shared.name.sym == name;
                all.iter().find(is_it).is_some_and(|shared| self.is_descriptor(class.into(), shared))
            })
    }

    /// Remembers which values of a class are descriptors, once their types are known.
    pub(crate) fn note_descriptors(&mut self, class: usize) {
        if !self.has_descriptors {
            return;
        }
        for shared in &self.tree.shared[self.tree.classes[class].shared.range()] {
            let Use::Global(variable) = self.out.scope.get(shared.target.sym) else { continue };
            let Some(ty) = self.variables[variable as usize].ty else { continue };
            self.check_same_methods(ty, shared.value);
            if self.descriptor_of(ty).is_none() {
                continue;
            }
            if let Some(found) = self.descriptor_of(ty)
                && !shared.is_default
            {
                self.check_descriptor(found, class as u16, shared.name);
            }
            let is_field = matches!(self.out.known.classes[class].member(shared.name.sym), Some(Member::Field(_)));
            if shared.is_default || is_field && self.is_descriptor(class, shared) {
                let what = "a descriptor under the name of an attribute that objects have is";
                self.report(Diagnostic::unsupported(what, self.tree.name_span(shared.name)));
            } else if !self.is_descriptor(class, shared) {
                self.lessons.descriptors.insert((class, shared.name.sym));
                self.lessons.is_new = true;
            }
        }
    }

    /// Checks the values that code sets for classes.
    pub(crate) fn check_values_of_classes(&mut self) {
        if !self.has_descriptors {
            return;
        }
        for stmt in &self.tree.stmts {
            let (StmtKind::Put { place, value } | StmtKind::PutSame { place, value }) = stmt.kind else { continue };
            if let Expr::Attribute { object, name } = self.tree[place]
                && let Ty::Type(class) | Ty::ClassOf(class) = self.out.types[object.index()]
            {
                self.check_same_methods(self.out.types[place.index()], value);
                let is_mixed = |above| self.has_other_types_below(above, name) && self.has_places_below(above, name);
                if self.bases_of(class).any(is_mixed) {
                    let what = "setting a descriptor for one class, where others have one of another type, is";
                    self.report(Diagnostic::unsupported(what, self.tree.span(place)));
                }
            }
        }
    }

    /// Reports a value that has other methods of descriptors than the type of its place says.
    fn check_same_methods(&mut self, place: Ty, value: ExprId) {
        let methods = |ty: Ty| self.descriptor_of(ty).map(|d| [d.get, d.set, d.delete].map(|method| method.is_some()));
        let ty = self.out.types[value.index()];
        let is_made = matches!(self.tree[value], Expr::Call { callee, .. }
            if matches!(self.out.scope.get(callee), Use::Class(_)));
        let family = |ty: Ty| match ty {
            Ty::Class(class) if !is_made => self.out.known.family(class).map(Ty::Class).collect(),
            _ => vec![ty],
        };
        let all = self.out.known.alternatives(ty).into_iter().flat_map(family);
        let Some(other) = all.into_iter().find(|&ty| methods(ty) != methods(place)) else { return };
        if place != Ty::Unknown && ty != Ty::Unknown {
            let what = format!("{} where the type is {} is", self.a(other), self.a(place));
            let problem = Diagnostic::unsupported(&what, self.tree.span(value));
            self.report(problem.help("only one of the two has these methods of a descriptor"));
        }
    }

    /// In `@overload`s of `__get__`, the one for an `object` only gets those that are there. The one
    /// for `None` is about the class itself.
    pub(crate) fn takes_object(&mut self, function: u32, signature: &mut Signature) {
        let code = self.code_of(function);
        let is_one = self.has_descriptors && code.remarks.is_overload && self.name_of_first(function) == Sym::GET;
        if let (true, Some(object), Some(ty)) = (is_one, self.tree.params(code).get(1), signature.params.get_mut(1))
            && !self.is_nothing(object)
        {
            *ty = self.out.known.sure(*ty);
        }
    }

    /// Takes out the call that tells a value the name that it has in a class, if it doesn't want to
    /// know that.
    pub(crate) fn has_no_name(&mut self, call: ExprId, value: ExprId) -> bool {
        let ty = self.out.types[value.index()];
        let is_wanted = self.out.known.special(ty, Sym::SET_NAME).is_some();
        if is_wanted || !self.tree.set_names.contains(&call) {
            return false;
        }
        if ty != Ty::Unknown {
            self.answer(Reply::Bool(call, true), Ty::None);
        }
        true
    }

    /// What reading such an attribute gives, for an object or for the class itself.
    pub(crate) fn given_by_descriptor(&mut self, found: Descriptor, object: Ty) -> Option<Ty> {
        let Some(get) = found.get else { return Some(Ty::Class(found.class)) };
        let is_class = matches!(object, Ty::Type(_) | Ty::ClassOf(_));
        let takes = |function: u32| {
            if self.is_nothing(self.tree.params(self.code_of(function)).get(1)?) {
                return Some(is_class);
            }
            let wanted = self.out.signatures[function as usize].params.get(1).copied()?;
            Some(self.can_take(if is_class { Ty::None } else { object }, wanted))
        };
        let all: Vec<u32> = [get].into_iter().chain(self.versions_after(get)).collect();
        let function = all.into_iter().find(|&function| takes(function) == Some(true)).unwrap_or(get);
        if self.tree.functions[function as usize].generic.is_some() {
            return None;
        }
        Some(self.result_of(function, found.class))
    }

    /// Whether a parameter can get a value. An `object` can be anything, even if no value of this
    /// type has come there yet.
    fn can_take(&self, given: Ty, wanted: Ty) -> bool {
        let is_any = |ty: Ty| self.out.known.anything(ty).is_some();
        let is_class = matches!(given, Ty::ClassOf(_)) && self.out.known.is_held(self.out.known.sure(wanted));
        wanted == Ty::Unknown || self.out.known.fits(given, wanted) || is_any(wanted) || is_class
    }

    /// Whether a `__get__` works for the class itself.
    fn takes_nothing(&self, get: u32) -> bool {
        let takes = |function: u32| {
            let object = self.out.signatures[function as usize].params.get(1).copied().unwrap_or(Ty::Unknown);
            self.can_take(Ty::None, object)
        };
        [get].into_iter().chain(self.versions_after(get)).any(takes)
    }

    /// Reports `Class.name` if the descriptor there only wants objects.
    pub(crate) fn check_class_read(&mut self, id: ExprId, object: Ty, name: Sym) -> bool {
        let (Ty::Type(class) | Ty::ClassOf(class)) = object else { return true };
        let Some(get) = self.descriptor(class, name).and_then(|found| found.get) else { return true };
        if self.tree.classes[class as usize].generic.is_some() {
            let what = "reading a descriptor of a class with type parameters without an object is";
            self.report(Diagnostic::unsupported(what, self.tree.span(id)));
            return false;
        }
        if self.takes_nothing(get) {
            return true;
        }
        let title = format!("`{}` asks `__get__` without an object", self.source.snippet(self.tree.span(id)));
        let label = "this can't be `None`";
        let at = self
            .tree
            .params(self.code_of(get))
            .get(1)
            .map_or(self.code_of(get).header, |param| self.tree.name_span(param.name));
        self.report(Diagnostic::new("E0201", title, self.tree.span(id), "").also(at, label));
        false
    }

    /// Checks that a descriptor can work with the objects of a class that has it.
    fn check_descriptor(&mut self, found: Descriptor, class: u16, at: Name) {
        let object = Ty::Class(class);
        let wrong = [found.get, found.set, found.delete].into_iter().flatten().find_map(|function| {
            let takes = |place: usize, given: Ty| {
                let wanted = |function: u32| self.out.signatures[function as usize].params.get(place).copied();
                let mut all = [function].into_iter().chain(self.versions_after(function)).filter_map(wanted);
                all.any(|wanted| self.can_take(given, wanted))
            };
            let class = self.written_number(class) as u16;
            let owner = Some(function) == found.get && !takes(2, Ty::ClassOf(class));
            (owner || !takes(1, object)).then_some((function, if owner { 2 } else { 1 }))
        });
        let Some((function, place)) = wrong else { return };
        let code = self.code_of(function);
        let owner = self.tree.name_of_class(self.tree.classes[class as usize].name);
        let title = format!("`{}` of this descriptor isn't for `{owner}`", self.tree.name(code.name));
        let param = self.tree.params(code)[place];
        let wanted = self.a(self.out.signatures[function as usize].params[place]);
        let problem = Diagnostic::new("E0201", title, self.tree.name_span(at), "");
        self.report(problem.also(self.tree.name_span(param.name), format!("this takes {wanted}")));
    }

    /// What `object.name = value` takes for such an attribute.
    pub(crate) fn taken_by_descriptor(&self, class: u16, name: Sym) -> Option<Ty> {
        let set = self.descriptor(class, name)?.set?;
        self.out.signatures[set as usize].params.get(2).copied()
    }

    /// What happens to an attribute that a class has a descriptor for.
    pub(crate) fn code_for_descriptor(
        &self,
        found: Descriptor,
        (parts, asked): (&Parts, &Asked),
        (class, name): (u16, Sym),
    ) -> Vec<Do> {
        let is_class = matches!(asked.takes[0], Ty::Type(_) | Ty::ClassOf(_));
        let is_mixed = !is_class && self.has_other_types_below(class, name);
        if is_mixed && self.has_places_below(class, name) {
            return vec![self.refuse_by_name("setting a descriptor for one class and another type below it")];
        }
        let itself = || {
            let is_known = is_class || is_mixed;
            let owner = if is_known { Say::Name(self.out.known.classes[class as usize].name.sym) } else { OBJECT };
            owner.attribute(name)
        };
        if is_class && matches!(parts.what, What::Set | What::Delete) {
            return vec![self.refuse_by_name("changing a class by a name")];
        }
        if is_class && found.get.is_some_and(|get| !self.takes_nothing(get)) {
            let what = format!("finding `{}` of a class by a name", self.tree.symbols.name(name));
            return vec![self.refuse_by_name(&what)];
        }
        // What the object itself has under this name.
        let own = || match self.out.known.extras(class) {
            Some(hidden) if !is_class => self.in_dictionary(parts, hidden),
            _ => vec![],
        };
        let missing = |method: &str| {
            vec![Do::Say(Say::Call(self.library_name("_no_descriptor"), vec![Say::Text(method.into())]))]
        };
        let done = |call: Say| vec![Do::Say(call), Do::Return(Say::None)];
        match parts.what {
            What::Get | What::GetOr | What::Has => {
                let read = match found.get {
                    Some(_) if is_class => itself().method("__get__", vec![Say::None, OBJECT]),
                    Some(_) => itself().method("__get__", vec![OBJECT, self.owner_for(class)]),
                    None => itself(),
                };
                let then = self.with_answer(parts, read);
                let then = match self.otherwise(parts, class, is_class) {
                    Some(other) if found.get.is_some() => {
                        vec![Do::Try(then, self.class_symbol("AttributeError"), other)]
                    }
                    _ => then,
                };
                let comes_first = found.comes_first() && found.get.is_some();
                if comes_first { then } else { own().into_iter().chain(then).collect() }
            }
            What::Set if let Some(set) = found.set => {
                let wanted = self.out.signatures[set as usize].params.get(2).copied().unwrap_or(Ty::Unknown);
                let given = *asked.takes.last().expect("it has a value");
                let put = Do::Say(itself().method("__set__", vec![OBJECT, parts.last.clone()]));
                let text = self.tree.symbols.name(name);
                vec![self.set_if_fits((given, wanted), parts, text, put), Do::Return(Say::None)]
            }
            What::Delete if found.delete.is_some() => done(itself().method("__delete__", vec![OBJECT])),
            What::Set if found.comes_first() => missing("__set__"),
            What::Delete if found.comes_first() => missing("__delete__"),
            What::Set | What::Delete => own(),
            _ => vec![],
        }
    }

    /// Whether a class below has a descriptor of another type under a name.
    fn has_other_types_below(&self, class: u16, name: Sym) -> bool {
        let class_of = |class: u16| self.descriptor(class, name).map(|found| found.class);
        self.out.known.family(class).any(|below| class_of(below) != class_of(class))
    }

    /// Whether code sets the descriptor of a class below that has none of its own.
    fn has_places_below(&self, class: u16, name: Sym) -> bool {
        let Some(Member::Shared(root)) = self.out.known.classes[class as usize].member(name) else { return false };
        self.out.known.family(class).skip(1).any(|below| self.out.per_class.place(below, root).is_some())
    }

    /// The class of an object, as Python knows it: without the types of its type parameters.
    fn owner_for(&self, class: u16) -> Say {
        match self.tree.classes[class as usize].generic {
            Some(_) => Say::Name(self.tree.classes[self.written_number(class) as usize].name.sym),
            None => Say::Call(Sym::of(Builtin::Type), vec![OBJECT]),
        }
    }

    /// Whether a function has to tell the objects of a class from those of the ones above it,
    /// because a descriptor gets another class for them.
    pub(crate) fn has_own_owner(&self, class: u16, name: Sym) -> bool {
        self.descriptor(class, name).is_some_and(|found| found.get.is_some())
            && self.bases_of(class).any(|class| self.tree.classes[class as usize].generic.is_some())
    }

    /// Reports a descriptor that has no method for what a statement does with an attribute.
    /// Returns whether there is one, or a value of the object itself.
    pub(crate) fn check_change(&mut self, place: ExprId, (class, name): (u16, Sym), method: Sym) -> bool {
        let Some(found) = self.descriptor(class, name) else { return true };
        let is_there = if method == Sym::SET { found.set.is_some() } else { found.delete.is_some() };
        if is_there || !found.comes_first() && (method == Sym::SET || self.out.known.extras(class).is_some()) {
            return true;
        }
        let what = if method == Sym::SET { "set" } else { "delete" };
        let title = format!("nobody can {what} `{}`", self.source.snippet(self.tree.span(place)));
        let descriptor = self.tree.name_of_class(self.tree.classes[found.class as usize].name);
        let label = format!("`{descriptor}` has no `{}`", self.tree.symbols.name(method));
        self.report(Diagnostic::new("E0303", title, self.tree.span(place), label));
        false
    }

    /// Whether what stands left of `=` or after `del` asks a descriptor.
    pub(crate) fn changes_descriptor(&self, place: ExprId) -> bool {
        let Expr::Attribute { object, name } = self.tree[place] else { return false };
        let ty = self.out.types[object.index()];
        matches!(ty, Ty::Class(_)) && self.asks_descriptor(ty, name)
    }
}

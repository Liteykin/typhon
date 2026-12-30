//! Weak references: which objects can have some, and which classes have to tell them about their end.

use crate::walk::Checker;
use crate::{Kind, Ty};
use typhon_base::{Diagnostic, Set, Source, Span};
use typhon_syntax::{Class, ClassKind, Expr, ExprId, Item, Like, Name, Protocol};

impl Checker<'_, '_> {
    /// Notes the classes of all objects that a weak reference in the program can lead to.
    pub(crate) fn note_weak(&mut self) {
        let Some(file) = self.source.files().iter().position(|file| file.module == "weakref") else { return };
        let mut references = self.tree.classes.iter().filter(|class| self.is_reference(class));
        let Some(generic) = references.find_map(|class| class.generic) else {
            return;
        };
        let mut weak = Set::default();
        for item in self.lessons.instances.of(generic) {
            if let (Item::Class(number), Some(&[Ty::Class(class)])) = (item, self.lessons.instances.types(item))
                && self.out.made.has(number)
            {
                self.out.known.family(class).for_each(|class| weak.insert(class.into()));
            }
        }
        self.out.known.weak = weak;
        self.out.known.weak_end = self.library_function("_ended", file);
        for &method in &self.tree.weak_methods {
            if let Expr::Attribute { object, name } = self.tree[method]
                && self.out.types[object.index()] != Ty::Unknown
                && self.is_method(object, name).is_none()
            {
                let text = self.tree.symbols.name(name);
                self.report(Diagnostic::new(
                    "E0201",
                    "`WeakMethod` needs a method of an object",
                    self.tree.span(method),
                    format!("`{text}` isn't one"),
                ));
            }
        }
    }

    /// Whether this is the class of weak references, for one type or for all.
    pub(crate) fn is_reference(&self, class: &Class) -> bool {
        self.source.files()[class.file as usize].module == "weakref" && self.tree.name(class.name) == "ReferenceType"
    }

    /// Whether an object is a proxy, so that `object.name` means the object behind it. The next look
    /// has the call that gets it.
    pub(crate) fn is_behind_proxy(&mut self, id: ExprId, object: ExprId) -> bool {
        let slot = ExprId::new(object.index() + 1);
        let Ty::Class(class) = self.out.types[object.index()] else { return false };
        if !self.tree.has_proxies || !matches!(self.tree[slot], Expr::Skip(_)) || !self.is_proxy(class) {
            return false;
        }
        let file = self.source.file_of(self.tree.classes[class as usize].name.at);
        if self.becomes_library_call_with(slot, "_behind", file, &[object]).is_some() && !self.lessons.is_early {
            self.lessons.proxies.push((id, slot));
        }
        true
    }

    /// Reports `isinstance(proxy, Node)`, which is about the object behind the proxy.
    pub(crate) fn ask_proxy(&mut self, ty: Ty, classes: ExprId) {
        let is_proxy = |ty: Ty| matches!(ty, Ty::Class(class) | Ty::Type(class) if self.is_proxy(class));
        let tested = self.tested_classes(classes);
        if self.out.known.alternatives(ty).into_iter().any(is_proxy) && !tested.into_iter().all(is_proxy) {
            let problem = Diagnostic::unsupported("asking for the class behind a proxy is", self.tree.span(classes));
            self.report(problem.help("a `weakref.ref` gives the object itself"));
        }
    }

    fn is_proxy(&self, class: u16) -> bool {
        let class = &self.tree.classes[class as usize];
        class.generic.is_some()
            && self.source.is_built_in(self.tree.name_span(class.name))
            && self.tree.name(class.name) == "ProxyType"
    }

    /// Whether there can be a weak reference to a value of a type. If not, this was reported.
    pub(crate) fn check_weak(&mut self, span: Span, param: Name, ty: Ty) -> bool {
        if !self.source.is_built_in(self.tree.name_span(param)) {
            return true;
        }
        let known = &self.out.known;
        let never = "Python has no weak references to these";
        let problem = match ty {
            Ty::Class(class) => {
                let code = &self.tree.classes[class as usize];
                let has_place = |class: u16| self.slots(class).is_some_and(|slots| slots.contains(&"__weakref__"));
                let is_open = |class: u16| !self.tree.has_slots(class.into()) || has_place(class);
                let own = &known.classes[class as usize];
                let is_plain = own.kind == ClassKind::Written && own.protocol == Protocol::No;
                if !is_plain || code.members > 0 || known.is_exception(class) || Source::is_library(code.file as usize)
                {
                    Diagnostic::unsupported(&format!("a weak reference to {} is", self.a(ty)), span)
                } else if code.like == Like::Tuple || !known.above(class).any(is_open) {
                    let title = format!("there can't be a weak reference to {}", self.a(ty));
                    let help = match code.like {
                        Like::Tuple => never,
                        _ => "a class without `__slots__` can have some",
                    };
                    Diagnostic::new("E0201", title, span, "").help(help)
                } else {
                    return true;
                }
            }
            Ty::Unknown => return true,
            Ty::Maybe(_) => {
                Diagnostic::new("E0203", format!("this is {}, and `None` has no weak references", self.a(ty)), span, "")
                    .help("check first that it isn't `None`")
            }
            Ty::Int | Ty::Float | Ty::Bool | Ty::Str | Ty::None => {
                Diagnostic::new("E0201", format!("there can't be a weak reference to {}", self.a(ty)), span, "")
                    .help(never)
            }
            _ if known.is_tuple(ty)
                || matches!(
                    known.kind(ty),
                    Some(Kind::List | Kind::Dict | Kind::Tuple | Kind::Bytes | Kind::ByteArray)
                ) =>
            {
                Diagnostic::new("E0201", format!("there can't be a weak reference to {}", self.a(ty)), span, "")
                    .help(never)
            }
            _ => Diagnostic::unsupported(&format!("a weak reference to {} is", self.a(ty)), span),
        };
        self.report(problem);
        false
    }
}

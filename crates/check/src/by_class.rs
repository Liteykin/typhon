//! `object.name` and `object.name(...)`, where the class of the object decides what that is.
//!
//! For an object that can have one of several classes, a name can stand for methods that take
//! and give different types. The program asks for the class then, and calls what belongs to it.

use crate::walk::Checker;
use crate::{Member, Ty};
use typhon_base::Source;
use typhon_syntax::{Arg, ClassKind, ExprId, Given, MethodKind, Sym};

/// What such an expression needs.
#[derive(Clone, Debug)]
pub struct ByClass {
    /// All methods that it can call.
    pub functions: Vec<u32>,
    /// The function of the library that raises an exception for everything without such a name.
    /// If there is none, the answer is `None`.
    pub other: Option<u32>,
}

impl Checker<'_, '_> {
    /// Whether an object has one of several classes that don't have the same for a name.
    pub(crate) fn has_different(&self, object: ExprId, name: Sym) -> bool {
        let Ty::Class(class) = self.out.types[object.index()] else { return false };
        let class = &self.out.known.classes[class as usize];
        class.kind == ClassKind::Union && class.member(name).is_none()
    }

    /// `object.__add__(other)` in the library's functions for an `Any`: the method of its class.
    pub(crate) fn ask_inside(&mut self, id: ExprId, object: ExprId, name: Sym, args: &[Arg]) -> Option<Ty> {
        let is_special = self.tree.symbols.name(name).starts_with("__");
        let known = &self.out.known;
        let is_open = matches!(known.sure(self.out.types[object.index()]), Ty::Union(_) | Ty::Class(_));
        if !is_special || !is_open || self.source.file_of(self.tree.span(id).lo) != Source::ANY {
            return None;
        }
        let known = &self.out.known;
        let has_it = |ty: &Ty| matches!(*ty, Ty::Class(c) if known.classes[c as usize].method(name).is_some());
        let mut all = known.alternatives(known.sure(self.out.types[object.index()]));
        all.retain(has_it);
        let any = self.whatever(Sym::ANY);
        let functions = self.ask_classes(id, &all, name, Some(args), true).map_or(vec![], |found| found.0);
        args.iter().for_each(|arg| _ = self.fit(arg.value, any, None));
        let can_miss = name.is_operator() || name == Sym::FORMAT;
        let other = (!can_miss).then(|| self.find_helper("_no_attribute").expect("the library has it"));
        other.inspect(|&other| self.note_use(id, other));
        self.out.endless.remove(&id);
        self.out.by_class.insert(id, ByClass { functions, other });
        Some(any)
    }

    /// The same in a program, for an object that has one of several classes. `None` if they
    /// don't all have something like this. Then, there is an error.
    pub(crate) fn ask_all(&mut self, id: ExprId, object: ExprId, name: Sym, args: Option<&[Arg]>) -> Option<Ty> {
        let Ty::Class(class) = self.out.types[object.index()] else { return None };
        let is_any = self.out.casts.get(&object).is_some_and(|cast| self.out.known.is_any(cast.found));
        let all = self.out.known.alternatives(Ty::Class(class));
        let (functions, gives) = self.ask_classes(id, &all, name, args, is_any)?;
        for (place, arg) in args.unwrap_or_default().iter().enumerate() {
            if arg.name.is_some() {
                return None;
            }
            let wanted = |&function: &u32| self.out.signatures[function as usize].params[place + 1];
            let first = wanted(functions.first()?);
            let is_same = functions.iter().all(|function| wanted(function) == first);
            if !is_same && !is_any {
                return None;
            }
            let wanted = if is_same { first } else { self.whatever(Sym::ANY) };
            self.fit(arg.value, wanted, None);
        }
        self.out.by_class.insert(id, ByClass { functions, other: None });
        Some(gives)
    }

    /// Whether a method can be called like this without a closer look at the arguments.
    pub(crate) fn can_ask(&self, function: u32, count: usize) -> bool {
        let code = &self.tree.functions[function as usize];
        let params = &self.tree.params(code)[1..];
        let is_plain = params.iter().all(|p| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace));
        let has_all = count <= params.len() && params[count..].iter().all(|p| p.default.is_some());
        is_plain && has_all && code.generic.is_none() && !code.yields && !code.remarks.is_version
    }

    /// What gets an `Any` for an `object` can get everything that an `Any` can be.
    fn any_for(&mut self, function: u32) {
        let takes = |ty: &&Ty| self.out.known.anything(**ty) == Some(Sym::OBJECT);
        if self.out.signatures[function as usize].params.iter().skip(1).any(|ty| takes(&ty)) {
            let whole = self.whatever(Sym::ANY);
            self.out.known.alternatives(whole).into_iter().for_each(|ty| self.learn_anything(Sym::OBJECT, ty));
        }
    }

    /// What all these classes have under a name, and what comes out.
    fn ask_classes(
        &mut self,
        id: ExprId,
        classes: &[Ty],
        name: Sym,
        args: Option<&[Arg]>,
        is_any: bool,
    ) -> Option<(Vec<u32>, Ty)> {
        let tree = self.tree;
        let (mut functions, mut gives) = (vec![], vec![]);
        for &ty in classes {
            let Ty::Class(class) = ty else { return None };
            let found = match (self.out.known.classes[class as usize].member(name)?, args) {
                (Member::Method(function), _) => {
                    let code = &tree.functions[function as usize];
                    let is_right = match code.kind {
                        MethodKind::Property => args.is_none(),
                        MethodKind::Object => args.is_some(),
                        _ => false,
                    };
                    if !is_right || !self.can_ask(function, args.map_or(0, <[_]>::len)) {
                        return None;
                    }
                    self.note_calls(id, class, name, function);
                    if is_any {
                        self.any_for(function);
                    }
                    functions.extend(self.out.known.implementations(tree, class, name));
                    self.result_of(function, class)
                }
                (Member::Field(index), None) => {
                    self.out.known.classes[class as usize].fields[index as usize].ty.unwrap_or(Ty::Unknown)
                }
                (Member::Shared(variable), None) if self.exists(variable) => {
                    if self.current.is_some() {
                        self.out.module[variable as usize].shared = true;
                    }
                    self.shared_type(variable)
                }
                _ => return None,
            };
            if !gives.contains(&found) {
                gives.push(found);
            }
        }
        functions.sort_unstable();
        functions.dedup();
        if !functions.iter().all(|&function| tree.functions[function as usize].remarks.never_ends) {
            // Only some of the classes have a method that never ends.
            self.out.endless.remove(&id);
        }
        if gives.contains(&Ty::Unknown) || gives.iter().any(|ty| matches!(ty, Ty::Each(_))) {
            return Some((functions, Ty::Unknown));
        }
        let gives = match gives[..] {
            [one] => one,
            _ if is_any => {
                for &ty in &gives {
                    self.out.known.alternatives(ty).into_iter().for_each(|ty| self.learn_anything(Sym::ANY, ty));
                }
                self.whatever(Sym::ANY)
            }
            _ => self.union_of(&gives),
        };
        Some((functions, gives))
    }
}

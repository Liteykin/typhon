//! Type parameters. Every call says what `T` is, mostly by its arguments. For each set of types
//! there is a function or a class of its own, and one look at the program finds out which ones
//! the next look needs.

use crate::converted::is_converted;
use crate::lessons::Lesson;
use crate::protocols::Anything;
use crate::walk::Checker;
use crate::{Kind, Ty, Use};
use std::collections::{HashMap, HashSet};
use typhon_base::{Diagnostic, Span};
use typhon_syntax::{
    Arg, Builtin, ClassKind, Expr, ExprId, Generic, Given, Item, List, MethodKind, Param, StandsFor, StmtKind, Sym,
    Tree, TypeParam,
};

/// How often something with type parameters can need itself with other types.
const DEEPEST: u32 = 20;

/// What is known about type parameters so far.
pub(crate) type Found = Vec<(Sym, Option<Ty>)>;

/// The functions and classes that were made for some types.
#[derive(Default)]
pub(crate) struct Instances {
    /// For each of them, its types and how many others led to it.
    types: HashMap<Item, (Vec<Ty>, u32)>,
    known: HashMap<(u32, Vec<Ty>), Item>,
    /// In the order in which they were made.
    all: Vec<(u32, Item)>,
    /// What the next look needs.
    wanted: Vec<(u32, Vec<Ty>, u32, Span)>,
    /// Where the program first asked for each of them.
    asked: HashMap<Item, Span>,
    /// The names that mean one of these.
    pub meant: HashMap<ExprId, Item>,
    /// Calls whose place wants something wider than their arguments say, and what that is.
    places: HashMap<ExprId, Ty>,
    /// Whether this look found one of them.
    has_new_place: bool,
    /// Calls of something that only exists from the next look on.
    pub early: HashSet<ExprId>,
    /// Calls that the compiler wrote for certain types, so they mean just the function they name.
    pub exact: HashSet<ExprId>,
    /// Calls where nothing says a type, because there isn't a single value of it.
    without: HashSet<ExprId>,
    /// Those that nobody uses. Their types are only an example.
    unused: HashSet<Item>,
}

impl Instances {
    pub fn types(&self, item: Item) -> Option<&[Ty]> {
        self.types.get(&item).map(|found| &*found.0)
    }

    pub fn is_new(&self) -> bool {
        !self.wanted.is_empty() || self.has_new_place
    }

    /// All that were made of the same function or class.
    pub fn of(&self, generic: u32) -> impl Iterator<Item = Item> {
        self.all.iter().filter(move |made| made.0 == generic).map(|made| made.1)
    }

    /// Says which types a function was made for.
    pub fn give(&mut self, generic: u32, item: Item, types: Vec<Ty>) {
        if self.types.insert(item, (types, 0)).is_none() {
            self.all.push((generic, item));
        }
    }

    /// Adds what this look found out about to the tree. Returns whether that was something.
    pub fn apply(&mut self, tree: &mut Tree) -> bool {
        self.has_new_place = false;
        self.early.clear();
        let before = self.all.len();
        for (generic, types, depth, span) in std::mem::take(&mut self.wanted) {
            if self.known.contains_key(&(generic, types.clone())) {
                continue;
            }
            let written = tree.generics[generic as usize].item;
            let is_taken = self.types.contains_key(&written) || is_converted(tree, written);
            let item = if is_taken { tree.copy(generic) } else { written };
            self.types.insert(item, (types.clone(), depth));
            self.asked.insert(item, span);
            self.known.insert((generic, types), item);
            self.all.push((generic, item));
        }
        self.write_names(tree);
        self.all.len() > before
    }

    /// Lets each call have the name of what it means.
    pub fn write_names(&self, tree: &mut Tree) {
        for (&id, &item) in &self.meant {
            let name = match item {
                Item::Function(number) => tree.functions[number as usize].name.sym,
                Item::Class(number) => tree.classes[number as usize].name.sym,
            };
            let expr = &mut tree.exprs[id.index()];
            match expr {
                Expr::Call { callee: was, .. } | Expr::Method { name: was, .. } | Expr::Name(was) => *was = name,
                // It isn't there any more.
                Expr::NoneValue => {}
                _ => unreachable!("nothing else has a name of its own"),
            }
        }
    }
}

/// A call that leaves something open. What it is for can say more.
pub(crate) struct Open {
    pub id: ExprId,
    generic: u32,
    found: Found,
    doubts: Doubts,
    /// For `Stack.of(...)`, where the class stands and which method that is.
    method: Option<(ExprId, u32)>,
}

/// Why the arguments of a call may not say enough.
#[derive(Default)]
struct Doubts {
    /// Where the program asks for the function of the library that the call is in.
    asked: Option<Span>,
    /// Whether one of them has a type that nobody knows.
    is_vague: bool,
    /// One that has nothing to do with the type of its parameter, and that type.
    odd: Option<(ExprId, ExprId)>,
    /// Functions without types of their own, and the types of their parameters.
    lambdas: Vec<(Ty, ExprId)>,
    /// The type parameters that got a `None`.
    nones: Vec<Sym>,
    /// Those of them for something that only has `None` inside, which can stay like that.
    inside: Vec<Sym>,
    /// Those that got something like `[]`, and what that is if nothing else says it.
    empty: Vec<(Sym, Ty)>,
}

/// An argument for a parameter with this type.
pub(crate) struct Pair {
    pub wanted: ExprId,
    pub found: Ty,
    /// If it is one whole expression.
    pub value: Option<ExprId>,
}

impl<'t> Checker<'t, '_> {
    /// Gets ready to look at a function or a class. Returns whether all type parameters there
    /// stand for something.
    #[inline]
    pub(crate) fn enter_types(&mut self, item: Item) -> bool {
        self.leave_types();
        self.tree.generics.is_empty() || {
            self.entered = Some(item);
            self.enter_generic(item, false)
        }
    }

    pub(crate) fn leave_types(&mut self) {
        self.given.clear();
        self.entered = None;
    }

    fn enter_generic(&mut self, item: Item, is_outside: bool) -> bool {
        let (tree, mut at, mut is_outside) = (self.tree, item, is_outside);
        loop {
            if !std::mem::take(&mut is_outside)
                && let Some(generic) = tree.generic(at)
            {
                let Some(types) = self.lessons.instances.types(at) else { return false };
                let params = tree.generics[generic as usize].params.iter();
                self.given.extend(params.map(|param| param.name.sym).zip(types.iter().copied()));
            }
            at = match at {
                Item::Function(number) => {
                    let code = &tree.functions[number as usize];
                    match (code.inner, code.class) {
                        (Some(inner), _) => match inner.outer {
                            Some(outer) => Item::Function(outer),
                            None => return true,
                        },
                        (None, Some(class)) => Item::Class(class),
                        // It may make a default for each object.
                        (None, None) => match tree.maker_of(number) {
                            Some(class) => Item::Class(class),
                            None => return true,
                        },
                    }
                }
                Item::Class(number) => {
                    let class = &tree.classes[number as usize];
                    match class.kind {
                        ClassKind::Function => Item::Function(class.methods.0),
                        _ => return true,
                    }
                }
            };
        }
    }

    /// What a name stands for if it is a type parameter.
    #[inline]
    pub(crate) fn type_given(&self, name: Sym) -> Option<Ty> {
        self.given.iter().find(|given| given.0 == name).map(|given| given.1)
    }

    /// `Stack[int]` or `Stack` in a type.
    pub(crate) fn class_in_type(&mut self, span: Span, class: u16, types: Option<ExprId>) -> Ty {
        let tree = self.tree;
        let Some(generic) = tree.classes[class as usize].generic else {
            // `ExceptionGroup[ValueError]` says what is inside, but a group can always have others in it.
            let is_group =
                matches!(tree.name(tree.classes[class as usize].name), "ExceptionGroup" | "BaseExceptionGroup")
                    && types.is_some_and(|types| match self.annotation(types, false) {
                        Ty::Class(inner) => self.out.known.is_exception(inner),
                        _ => false,
                    });
            let bases = std::iter::successors(Some(class), |&class| self.out.known.classes[class as usize].base);
            let asks_class = bases.into_iter().any(|class| {
                let (first, end) = tree.classes[class as usize].methods;
                tree.functions[first as usize..end as usize].iter().any(|code| code.name.sym == Sym::CLASS_GETITEM)
            });
            if types.is_some_and(|types| !self.is_of_text(class, types)) && !is_group && !asks_class {
                let title = match self.out.known.name(Ty::Class(class)) {
                    name if name.ends_with("ExceptionGroup") => {
                        format!("{} only has exceptions in it", self.a(Ty::Class(class)))
                    }
                    name => format!("`{name}` has no type parameters"),
                };
                self.report(Diagnostic::new("E0204", title, span, ""));
            }
            return Ty::Class(class);
        };
        let params = &tree.generics[generic as usize].params;
        let Some(types) = types else {
            // Inside of the class, its name alone is its own type.
            if let Some(own) = params.iter().map(|param| self.type_given(param.name.sym)).collect() {
                return self.class_with(span, generic, own);
            }
            return self.class_with_types(span, generic, &[]);
        };
        self.class_with_types(span, generic, &tree.each_type(types))
    }

    fn class_with_types(&mut self, span: Span, generic: u32, written: &[ExprId]) -> Ty {
        let tree = self.tree;
        let params = &tree.generics[generic as usize].params;
        let can_be_nothing = self.can_give_nothing(generic);
        let mut types = self.types_for(params, written, can_be_nothing).unwrap_or_default();
        let is_enough = types.len() >= written.len().min(params.len()) && written.len() <= params.len()
            || params.iter().any(|param| param.stands_for == StandsFor::Types)
                && (!types.is_empty() || written.is_empty());
        let rest = params.get(types.len()..).unwrap_or_default();
        if !is_enough || rest.iter().any(|param| param.default.is_none()) {
            let item = tree.generics[generic as usize].item;
            let is_only_base = matches!(item, Item::Class(class) if tree.is_only_base(class));
            let name = tree.name(self.name_of_item(item)).trim_start_matches(|c| c == '_' && is_only_base);
            // These have more or fewer types in Python than in the library here.
            let usual = match (item, name) {
                (Item::Class(class), _) if class >= tree.prelude.classes => None,
                (_, "Generator" | "AsyncGenerator") => Some("int"),
                (_, "Coroutine") => Some("Any, Any, int"),
                _ => None,
            };
            let names: Vec<&str> = params.iter().map(|param| tree.name(param.name)).collect();
            let title = match (written.len(), params.len()) {
                (0, _) if usual.is_some() => format!("`{name}` needs the types of what is in it"),
                (0, 1) => format!("`{name}` needs the type of its `{}`", names[0]),
                (0, _) => format!("`{name}` needs types for its {}", names.join(", ")),
                (_, count) => {
                    let types = if count == 1 { "type" } else { "types" };
                    format!("`{name}` has {count} {types}, not {}", written.len())
                }
            };
            let example = usual.map_or_else(|| vec!["int"; params.len()].join(", "), str::to_string);
            let problem = Diagnostic::new("E0204", title, span, "");
            self.report(problem.help(format!("for example, `{name}[{example}]`")));
            return Ty::Unknown;
        }
        let defaults: Vec<ExprId> = rest.iter().filter_map(|param| param.default).collect();
        types.extend(self.types_in(&defaults, can_be_nothing));
        self.class_with(span, generic, types)
    }

    pub(crate) fn class_with(&mut self, span: Span, generic: u32, types: Vec<Ty>) -> Ty {
        match self.instance(span, generic, types) {
            Some(Item::Class(class)) => Ty::Class(class as u16),
            _ => Ty::Unknown,
        }
    }

    fn name_of_item(&self, item: Item) -> typhon_syntax::Name {
        match item {
            Item::Function(number) => self.tree.functions[number as usize].name,
            Item::Class(number) => self.tree.classes[number as usize].name,
        }
    }

    /// What the type parameters of a class stand for.
    pub(crate) fn types_given_to(&self, class: u16) -> &[Ty] {
        self.lessons.instances.types(Item::Class(class.into())).unwrap_or_default()
    }

    /// The one for these types. If there is none yet, the next look has it.
    pub(crate) fn instance(&mut self, span: Span, generic: u32, mut types: Vec<Ty>) -> Option<Item> {
        let tree = self.tree;
        if types.iter().any(|&ty| ty != Ty::None && !self.out.known.is_complete(ty)) {
            return None;
        }
        let of = &tree.generics[generic as usize];
        for (param, ty) in of.params.iter().zip(&mut types) {
            if !self.fit_param(span, of, param, ty) {
                return None;
            }
        }
        if let Some(&item) = self.lessons.instances.known.get(&(generic, types.clone())) {
            return Some(item);
        }
        let around = self.current.map(Item::Function).and_then(|item| self.lessons.instances.types.get(&item));
        let depth = around.map_or(0, |around| around.1 + 1);
        if depth > DEEPEST {
            let name = tree.name(self.name_of_item(of.item));
            let what = format!("`{name}` with a new type for each `{name}` inside of it is");
            self.report(Diagnostic::unsupported(&what, span));
            return None;
        }
        if let Some(shared) = tree.shared_by_all(generic)
            && (!shared.is_default || self.lessons.instances.types.contains_key(&of.item))
        {
            let what = format!("`{}`, which all types have in common, is", tree.name(shared.name));
            let ty = shared.ty.expect("it has a type parameter in it");
            let problem = Diagnostic::unsupported(&what, tree.name_span(shared.name));
            self.report(problem.also(tree.span(ty), "but this depends on them"));
            return None;
        }
        let span = self.asked_at(span);
        self.lessons.instances.wanted.push((generic, types, depth, span));
        None
    }

    /// Whether a function has a parameter with exactly this type.
    fn is_parameter(&self, item: Item, ty: Sym) -> bool {
        let Item::Function(function) = item else { return false };
        let is_it = |param: &Param| param.ty.is_some_and(|id| matches!(self.tree[id], Expr::Name(sym) if sym == ty));
        self.tree.params(self.code_of(function)).iter().any(is_it)
    }

    /// Whether a type is one that a parameter allows. Of several choices, it takes the one that
    /// the type fits.
    fn fit_param(&mut self, span: Span, of: &Generic, param: &TypeParam, ty: &mut Ty) -> bool {
        let tree = self.tree;
        let choices: Vec<Ty> = param.choices.iter().map(|&choice| self.annotation(choice, false)).collect();
        self.anything = Anything::Fits;
        let bound = param.bound.map(|bound| self.annotation(bound, false));
        self.anything = Anything::Unclear;
        if tree.name(param.name) == "Weak" && !self.check_weak(span, param.name, *ty) {
            *ty = Ty::Unknown;
            return false;
        }
        if bound.is_some_and(|bound| self.has_all_of(*ty, bound)) {
            return true;
        }
        let fits = |choice: &&Ty| self.out.known.fits(*ty, **choice);
        let found = if choices.is_empty() { bound.iter().find(fits) } else { choices.iter().find(fits) };
        // The library gets the bytes out of a buffer.
        let is_library = self.source.is_built_in(tree.name_span(param.name));
        let has_bytes = |choice: &&Ty| is_library && self.out.known.kind(**choice) == Some(Kind::Bytes);
        let is_buffer = || self.out.known.special(*ty, Sym::BUFFER).is_some();
        let found = found.or_else(|| choices.iter().find(has_bytes).filter(|_| is_buffer()));
        // An object with a built-in type as its base stands for one of that. Where a function goes
        // over several of them, it gets the objects themselves.
        let plain = self.is_based(*ty).then(|| self.plain_type(*ty));
        let found = found.or_else(|| choices.iter().find(|&&choice| plain == Some(choice)));
        if found.is_some() && is_library && plain.is_some() && !self.is_parameter(of.item, param.name.sym) {
            return true;
        }
        match found {
            Some(&choice) if !choices.is_empty() => *ty = choice,
            None if bound.is_some() || !choices.is_empty() => {
                let all: Vec<String> = bound.iter().chain(&choices).map(|&ty| self.a(ty)).collect();
                let all: Vec<&str> = all.iter().map(String::as_str).collect();
                let name = tree.name(self.name_of_item(of.item));
                let wanted = typhon_base::listed(&all, "or");
                let title = match self.source.is_built_in(tree.name_span(param.name)) {
                    true => format!("`{name}` needs {wanted} here"),
                    false => format!("the `{}` of `{name}` has to be {wanted}", tree.name(param.name)),
                };
                let label = format!("here it is {}", self.a(*ty));
                let problem = Diagnostic::new("E0201", title, span, label);
                let problem = problem.also(tree.name_span(param.name), "declared here");
                let problem = match (*ty, bound) {
                    (Ty::Class(_), Some(bound)) => self.why_not(problem, *ty, bound),
                    _ => problem,
                };
                self.report(problem);
                *ty = Ty::Unknown;
                return false;
            }
            _ => {}
        }
        true
    }

    /// What messages call the classes that were made for some types.
    pub(crate) fn name_instances(&mut self) {
        for index in 0..self.lessons.instances.all.len() {
            let item = self.lessons.instances.all[index].1;
            if let (Item::Class(class), Some(types)) = (item, self.lessons.instances.types(item)) {
                let generic = self.tree.generic(item).expect("it was made of one");
                let types = self.types_side_by_side(&self.tree.generics[generic as usize].params, types);
                let mut types: Vec<String> = types.iter().map(|&ty| self.out.known.name(ty)).collect();
                let name = self.tree.classes[class as usize].name;
                if self.tree.name(name) == "Coroutine" && self.source.is_built_in(self.tree.name_span(name)) {
                    // Python wants two more, which say nothing here.
                    types.splice(0..0, ["Any".into(), "Any".into()]);
                }
                self.out.known.classes[class as usize].text += &format!("[{}]", types.join(", "));
            }
        }
    }

    /// Gives some types to what nobody uses, so that somebody looks at it at all.
    pub(crate) fn try_unused(&mut self) {
        let tree = self.tree;
        if self.lessons.is_new || self.clues.is_some() {
            return;
        }
        for (number, generic) in tree.generics.iter().enumerate() {
            let (place, own) = match generic.item {
                Item::Function(function) => (function, tree.prelude.functions),
                Item::Class(class) => (class, tree.prelude.classes),
            };
            if place < own || self.lessons.instances.types(generic.item).is_some() {
                continue;
            }
            self.given.clear();
            if !self.enter_generic(generic.item, true) {
                continue;
            }
            let mut types = vec![];
            for param in &generic.params {
                types.push(match (param.stands_for, param.choices.first(), param.bound) {
                    (StandsFor::Params, ..) => self.out.known.function_of(vec![], Ty::None),
                    (StandsFor::Types, ..) => self.out.known.tuple_of(vec![Ty::Int]),
                    (_, Some(&ty), _) | (_, None, Some(ty)) => self.annotation(ty, false),
                    (_, None, None) => Ty::Int,
                });
            }
            let span = tree.name_span(self.name_of_item(generic.item));
            self.lessons.instances.wanted.push((number as u32, types, 0, span));
            self.lessons.instances.unused.insert(generic.item);
        }
        self.given.clear();
    }

    /// The generic function or class that this is in.
    fn current_item(&self) -> Option<Item> {
        match self.entered? {
            Item::Function(function) => {
                let code = &self.tree.functions[function as usize];
                if code.generic.is_some() { self.entered } else { code.class.map(Item::Class) }
            }
            class => Some(class),
        }
    }

    /// The place in the program that is why this is looked at. Nobody can change the library.
    pub(crate) fn asked_at(&self, span: Span) -> Span {
        let is_split = || self.current.is_some_and(|at| self.tree.functions[at as usize].remarks.is_split);
        if !self.source.is_built_in(span) && !is_split() {
            return span;
        }
        let by_item = || self.lessons.instances.asked.get(&self.current_item()?).copied();
        self.asking.or_else(by_item).unwrap_or(span)
    }

    /// Whether a problem only means that a class of the library has no order or no text for
    /// these types. Then it is one as soon as somebody wants that.
    pub(crate) fn is_only_missing(&mut self, span: Span) -> bool {
        let Some(current) = self.current.filter(|_| self.source.is_built_in(span)) else { return false };
        let name = self.tree.functions[current as usize].name.sym;
        let is_order = matches!(name, Sym::LT | Sym::LE | Sym::GT | Sym::GE) || self.tree.symbols.name(name) == "sort";
        let can_miss = !self.given.is_empty() && (is_order || name == Sym::REPR || name == Sym::STR);
        if can_miss {
            self.lessons.is_new |= self.lessons.missing.insert(current);
        }
        can_miss
    }

    /// Whether a class of the library only lacks a method because of the types that it is for.
    pub(crate) fn has_missing(&self, ty: Ty, name: Sym) -> bool {
        let Ty::Class(class) = ty else { return false };
        let above: Vec<u32> = self.out.known.above(class).map(u32::from).collect();
        self.lessons.missing.iter().any(|&function| {
            let code = &self.tree.functions[function as usize];
            code.name.sym == name && code.class.is_some_and(|class| above.contains(&class))
        })
    }

    /// The `__hash__` of the library that this is in, which only exists for what can be a key.
    pub(crate) fn hash_around(&self, id: ExprId) -> Option<u32> {
        let is_hash = |&function: &u32| self.tree.functions[function as usize].name.sym == Sym::HASH;
        let is_for_types = !self.given.is_empty() && self.source.is_built_in(self.tree.span(id));
        self.current.filter(is_hash).filter(|_| is_for_types)
    }

    /// The same for a problem that only exists if there are objects of some class.
    pub(crate) fn report_if_made(&mut self, class: u16, problem: Diagnostic) {
        // Nobody can make an object of an abstract class.
        if self.out.known.missing(self.tree, class).is_none() && !self.is_only_missing(problem.main.span) {
            let problem = self.explain_await(problem);
            self.if_made.push((class, problem));
        }
    }

    /// What the type parameters of a class of the library stand for.
    pub(crate) fn types_in_library(&self, ty: Ty) -> &[Ty] {
        let Some(class) = self.out.known.class_number(ty) else { return &[] };
        let name = self.tree.classes[class as usize].name;
        let is_library = self.source.is_built_in(self.tree.name_span(name));
        self.lessons.instances.types(Item::Class(class.into())).filter(|_| is_library).unwrap_or_default()
    }

    /// What a problem in the code of something generic has to say about its types.
    pub(crate) fn explain_given(&self, problem: Diagnostic) -> Diagnostic {
        let Some(said) = self.said_by(&problem, &self.given) else { return problem };
        let is_unused = self.current_item().is_some_and(|item| self.lessons.instances.unused.contains(&item));
        problem.note(match is_unused {
            true => format!("nobody uses this yet, so {said} here, just to try it"),
            false => format!("{said} here"),
        })
    }

    /// The type of `list[int]()`.
    pub(crate) fn container_of(&mut self, builtin: Builtin, types: ExprId) -> Ty {
        let given = self.tree.each_type(types);
        let given: Vec<Ty> = given.into_iter().map(|ty| self.annotation(ty, false)).collect();
        let known = &mut self.out.known;
        match (builtin, &given[..]) {
            (_, given) if given.contains(&Ty::Unknown) => Ty::Unknown,
            (Builtin::List, &[item]) => known.list_of(item),
            (Builtin::Set, &[item]) => known.set_of(item),
            (Builtin::Dict, &[key, value]) => known.dict_of(key, value),
            (Builtin::Tuple, _) => known.tuple_of(given),
            _ => {
                let title = format!("`{}` can't have {} types", builtin.name(), given.len());
                self.report(Diagnostic::new("E0204", title, self.tree.span(types), ""));
                Ty::Unknown
            }
        }
    }

    /// How somebody would write a type at this point, with type parameters where they fit.
    pub(crate) fn written_name(&self, ty: Ty) -> String {
        let mut text = self.out.known.name(ty);
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        for &(name, given) in &self.given {
            let given = self.out.known.name(given);
            let mut from = 0;
            while let Some(at) = text[from..].find(&given).map(|at| at + from) {
                let end = at + given.len();
                from = end;
                if !text[..at].ends_with(is_word) && !text[end..].starts_with(is_word) {
                    let name = self.tree.symbols.name(name);
                    text.replace_range(at..end, name);
                    from = at + name.len();
                }
            }
        }
        text
    }

    /// The same for the arguments of a call.
    pub(crate) fn explain_call(&self, problem: Diagnostic, item: Item) -> Diagnostic {
        let (Some(generic), Some(types)) = (self.tree.generic(item), self.lessons.instances.types(item)) else {
            return problem;
        };
        let params = self.tree.generics[generic as usize].params.iter().map(|param| param.name.sym);
        match self.said_by(&problem, &params.zip(types.iter().copied()).collect::<Vec<_>>()) {
            Some(said) => problem.note(format!("{said} in this call")),
            None => problem,
        }
    }

    /// What type parameters stand for, as far as a problem mentions it.
    fn said_by(&self, problem: &Diagnostic, given: &[(Sym, Ty)]) -> Option<String> {
        let tree = self.tree;
        let mut said: Vec<String> = vec![];
        for &(name, ty) in given {
            let quoted = format!("`{}`", self.out.known.name(ty));
            let texts = std::iter::once(&problem.title).chain(std::iter::once(&problem.main.text));
            if texts.chain(problem.others.iter().map(|label| &label.text)).any(|text| text.contains(&quoted)) {
                said.push(format!("`{}` is {}", tree.symbols.name(name), self.a(ty)));
            }
        }
        if said.is_empty() { None } else { Some(said.join(" and ")) }
    }

    /// Whether nobody wrote this one.
    pub(crate) fn is_copy(&self, item: Item) -> bool {
        matches!(item, Item::Class(class) if self.tree.classes[class as usize].copy_of.is_some())
            || self.tree.generic(item).is_some_and(|generic| self.tree.generics[generic as usize].item != item)
    }

    /// A function or a class with its copies, which are there as soon as that is.
    pub(crate) fn with_copies(&self, item: Item) -> Vec<Item> {
        if self.is_copy(item) {
            return vec![];
        }
        let mut all = vec![item];
        if let Some(generic) = self.tree.generic(item) {
            all.extend(self.lessons.instances.of(generic).filter(|&other| other != item));
        }
        if let Item::Class(class) = item
            && self.tree.has_copies
        {
            let is_it = |&other: &u32| self.tree.classes[other as usize].copy_of == Some(class);
            all.extend((0..self.tree.classes.len() as u32).filter(is_it).map(Item::Class));
        }
        all
    }

    pub(crate) fn define_with_copies(&mut self, function: u32, at: u32) {
        if self.is_timed(function) {
            // It is a value where the text is, and this only comes after the rest of the program.
            return;
        }
        self.defined[function as usize] = at;
        if self.tree.functions[function as usize].generic.is_some() {
            for item in self.with_copies(Item::Function(function)) {
                if let Item::Function(copy) = item {
                    self.defined[copy as usize] = at;
                }
            }
        }
    }

    /// The function that a call of a generic one means. Until there is one, returns what is known
    /// about the type of the result.
    pub(crate) fn generic_function(&mut self, id: ExprId, function: u32, args: &[Arg], skip: usize) -> Result<u32, Ty> {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        if self.lessons.instances.exact.contains(&id) {
            return Ok(function);
        }
        let generic = code.generic.expect("the caller has checked it");
        let outside = std::mem::take(&mut self.given);
        self.enter_generic(Item::Function(function), true);
        if let Some(ty) = self.check_vars(id, function, args) {
            self.given = outside;
            return Err(ty);
        }
        let mut pairs = self.pairs_of(&tree.params(code)[skip..], args);
        if tree.generics[generic as usize].params.iter().any(|param| !param.choices.is_empty()) {
            pairs.retain(|pair| !matches!(pair.found, Ty::Empty(_)));
        }
        let mut found = none_of(&tree.generics[generic as usize].params);
        // `Counter[str](...)` can be a function that makes one.
        if let (Some(types), Some(returns)) = (tree.types_given(id), code.returns)
            && let Expr::Item { object, .. } = tree[returns]
            && let Expr::Name(class) = tree[object]
            && let Use::Class(class) = self.out.scope.get(class)
            && let Some(generic) = tree.classes[class as usize].generic
        {
            let made = self.class_with_types(tree.span(types), generic, &tree.each_type(types));
            self.find_in(returns, made, None, &mut found);
        }
        let doubts = self.find_types(pairs, &mut found);
        if let Some(ty) = self.convert_any(id, function, args) {
            self.given = outside;
            return Err(ty);
        }
        let of = found.len().checked_sub(2).and_then(|place| found[place].1);
        let by_type = self.type_of_converted(id, function, args, of);
        if by_type == Some(Ty::Unknown) {
            // That was reported.
            found.iter_mut().for_each(|found| found.1 = found.1.or(by_type));
        }
        let by_type = by_type.or_else(|| self.type_of_groups(id, function, args));
        if let Some(ty) = by_type.or_else(|| self.type_for_json(function, args))
            && let Some(last) = found.last_mut()
        {
            last.1 = Some(ty);
        }
        self.find_in_place(id, Item::Function(function), &mut found);
        if let Some(types) = self.types_of_argument(id, function, args, found[0].1.filter(|_| found.len() > 1)) {
            let start = types.len() - found.len();
            found.iter_mut().zip(&types[start..]).for_each(|(found, &ty)| found.1 = Some(ty));
        }
        let result = self.finish_call(Open { id, generic, found, doubts, method: None });
        self.given = outside;
        match result {
            Ok(Item::Function(number)) => Ok(number),
            Ok(Item::Class(_)) => unreachable!("it is a function"),
            Err(ty) => Err(ty),
        }
    }

    /// The class that a call of a generic one makes an object of.
    pub(crate) fn generic_class(&mut self, id: ExprId, class: u16, args: &[Arg]) -> Option<u16> {
        let tree = self.tree;
        let generic = tree.classes[class as usize].generic.expect("the caller has checked it");
        if self.current.is_some_and(|function| self.lessons.written.has(function)) {
            // The compiler wrote the name of the very class there.
            return Some(class);
        }
        let item = match tree.types_given(id) {
            Some(types) => match self.class_with_types(tree.span(types), generic, &tree.each_type(types)) {
                Ty::Class(class) => Item::Class(class.into()),
                _ => return None,
            },
            None => {
                let outside = std::mem::take(&mut self.given);
                let (mut found, doubts) = self.types_of_object(class, args);
                if self.clues.is_some() && outside.is_empty() {
                    self.note_open(id, generic, &found, args);
                }
                self.find_in_place(id, Item::Class(class.into()), &mut found);
                let result = self.finish_call(Open { id, generic, found, doubts, method: None });
                self.given = outside;
                match result {
                    Ok(item) => {
                        if self.clues.is_some() {
                            self.forget_open(id);
                        }
                        item
                    }
                    Err(_) => self.solved_open(id, generic)?,
                }
            }
        };
        self.lessons.instances.meant.insert(id, item);
        if let Item::Class(class) = item { Some(class as u16) } else { None }
    }

    /// The class that `Stack.of(...)` means. Its method can say that with what it takes.
    pub(crate) fn class_of_method(&mut self, id: ExprId, class: u16, name: Sym, args: &[Arg]) -> Result<u16, Ty> {
        let tree = self.tree;
        let of = &tree.classes[class as usize];
        let generic = of.generic.expect("the caller has checked it");
        let own = || (of.methods.0..of.methods.1).find(|&method| tree.functions[method as usize].name.sym == name);
        let Some(method) = self.out.known.classes[class as usize].method(name).or_else(own) else { return Ok(class) };
        let code = &tree.functions[method as usize];
        let outside = std::mem::take(&mut self.given);
        let mut found = none_of(&tree.generics[generic as usize].params);
        let count = found.len();
        if let Some(own) = code.generic {
            found.extend(none_of(&tree.generics[own as usize].params));
        }
        let skip = usize::from(code.kind != MethodKind::Static);
        let pairs = self.pairs_of(&tree.params(code)[skip..], &args[1..]);
        let doubts = self.find_types(pairs, &mut found);
        found.truncate(count);
        // What the method doesn't even mention can be anything.
        let types = tree.params(code).iter().filter_map(|param| param.ty).chain(code.returns);
        let is_mentioned = types.into_iter().any(|ty| tree.mentions(ty, &tree.generics[generic as usize].params));
        if !is_mentioned {
            let types = self.lessons.instances.types(Item::Class(class.into()));
            let types = types.map_or_else(|| vec![Ty::Int; count], <[Ty]>::to_vec);
            found.iter_mut().zip(types).for_each(|(found, ty)| found.1 = Some(ty));
        }
        let method = Some((args[0].value, method));
        let result = self.finish_call(Open { id, generic, found, doubts, method });
        self.given = outside;
        match result {
            Ok(Item::Class(class)) => Ok(class as u16),
            Ok(Item::Function(_)) => unreachable!("it is a class"),
            Err(ty) => Err(ty),
        }
    }

    /// `print(sort([]))`: nothing says what the items are, because there are none. Then every type
    /// does the same, so this is one that the function allows.
    fn any_allowed(&mut self, param: &TypeParam) -> Ty {
        if param.stands_for == StandsFor::Types {
            return self.out.known.tuple_of(vec![]);
        }
        let anything = std::mem::replace(&mut self.anything, Anything::Fits);
        let bound = param.bound.or(param.choices.first().copied()).map(|ty| self.annotation(ty, false));
        self.anything = anything;
        bound.filter(|&bound| !self.has_all_of(Ty::Int, bound)).unwrap_or(Ty::Int)
    }

    /// Finds the one for the types that a call has, or notes what is open.
    fn finish_call(&mut self, open: Open) -> Result<Item, Ty> {
        let Open { id, generic, mut found, mut doubts, method } = open;
        let tree = self.tree;
        let of = &tree.generics[generic as usize];
        let is_library = matches!(of.item, Item::Function(function) if function < tree.prelude.functions);
        for (param, found) in of.params.iter().zip(&mut found) {
            if let (StandsFor::Types, Some(ty)) = (param.stands_for, found.1) {
                found.1 = Some(self.settle_several(ty));
            }
            if found.1.is_none() && self.lessons.instances.without.contains(&id) {
                let ty = self.any_allowed(param);
                let is_free = param.bound.is_none() && param.choices.is_empty();
                let has_none = is_free && doubts.nones.contains(&param.name.sym);
                let empty = doubts.empty.iter().find(|empty| is_free && empty.0 == param.name.sym);
                let ty = empty.map_or(ty, |empty| empty.1);
                found.1 = Some(if has_none { self.out.known.maybe(ty) } else { ty });
            }
            if let (None, Some(&first), true) = (found.1, param.choices.first(), is_library) {
                // In `b"".join([])`, nothing says it, and it makes no difference.
                found.1 = Some(self.annotation(first, false));
            }
            if let (None, Some(default)) = (found.1, param.default) {
                found.1 = Some(self.annotation(default, false));
            }
        }
        let types: Option<Vec<Ty>> = found.iter().map(|found| found.1).collect();
        let Some(types) = types else {
            let place = self.callee_span(id);
            doubts.asked = Some(self.asked_at(place)).filter(|&asked| asked != place);
            self.open.push(Open { id, generic, found, doubts, method });
            return Err(Ty::Unknown);
        };
        if let Some(item) = self.instance(self.callee_span(id), generic, types) {
            self.lessons.instances.meant.insert(method.map_or(id, |method| method.0), item);
            return Ok(item);
        }
        self.lessons.instances.early.insert(method.map_or(id, |method| method.0));
        // What depends on the result can go on.
        let returns = match (of.item, method) {
            (Item::Function(function), _) | (_, Some((_, function))) => tree.functions[function as usize].returns,
            _ => None,
        };
        let Some(returns) = returns else { return Err(Ty::Unknown) };
        let asking = self.asked_at(self.callee_span(id));
        let before = self.asking.replace(asking);
        let ty = self.with_types(returns, &found);
        self.asking = before;
        Err(ty.unwrap_or(Ty::Unknown))
    }

    /// The type that an annotation means with what is known so far, unless that isn't enough.
    fn with_types(&mut self, ty: ExprId, found: &Found) -> Option<Ty> {
        if self.mentions_open(ty, found) { None } else { Some(self.with_all(found, |this| this.annotation(ty, true))) }
    }

    /// Whether a type parameter that nothing is known about yet is in an annotation.
    fn mentions_open(&self, ty: ExprId, found: &Found) -> bool {
        let is_it = |expr: &Expr| matches!(*expr, Expr::Name(s) if found.contains(&(s, None)));
        self.tree.exprs[self.tree.first_of(ty)..=ty.index()].iter().any(is_it)
    }

    /// Reads something while type parameters stand for these types.
    fn with_all<T>(&mut self, found: &Found, read: impl FnOnce(&mut Self) -> T) -> T {
        let count = self.given.len();
        self.given.extend(found.iter().filter_map(|found| Some((found.0, found.1?))));
        let result = read(self);
        self.given.truncate(count);
        result
    }

    /// Which argument goes to a parameter of which type.
    pub(crate) fn pairs_of(&mut self, params: &[Param], args: &[Arg]) -> Vec<Pair> {
        let tree = self.tree;
        let (mut pairs, mut position) = (vec![], 0);
        // What comes after that goes to another function.
        let all = params.iter().position(|param| param.given == Given::All);
        let (params, args) = match all {
            Some(all) => (&params[..all], args.get(..all).unwrap_or(args)),
            None => (params, args),
        };
        let rest = params.iter().position(|param| param.given == Given::Rest);
        let others = params.iter().position(|param| param.given == Given::Others);
        let several = params.iter().position(|param| param.given == Given::Parts);
        let mut all = vec![];
        for arg in args {
            let mut ty = self.out.types[arg.value.index()];
            let place = match arg.name {
                None => Some(rest.map_or(position, |rest| position.min(rest))),
                Some(name) if name.sym == Sym::OTHERS => {
                    ty = self.out.known.entry(ty).map_or(Ty::Unknown, |entry| entry.1);
                    others
                }
                Some(name) => {
                    let named = params.iter().position(|param| tree.symbols.look_same(param.name.sym, name.sym));
                    named.or(others)
                }
            };
            if let (None, Expr::Spread(items)) = (arg.name, tree[arg.value]) {
                let ty = self.out.types[items.index()];
                let parts = self.out.known.parts(ty).map(<[Ty]>::to_vec);
                let parts = parts.or_else(|| self.out.known.item(ty).map(|item| vec![item])).unwrap_or_default();
                for found in parts {
                    if several.is_some_and(|several| position >= several) {
                        all.push(found);
                        continue;
                    }
                    let place = rest.map_or(position, |rest| position.min(rest));
                    if let Some(wanted) = params.get(place).and_then(|param| param.ty) {
                        pairs.push(Pair { wanted, found, value: None });
                    }
                    position += 1;
                }
                continue;
            }
            if arg.name.is_none() && several.is_some_and(|several| position >= several) {
                all.push(ty);
                continue;
            }
            position += 1;
            if let Some(wanted) = place.and_then(|place| params.get(place)?.ty) {
                pairs.push(Pair { wanted, found: ty, value: Some(arg.value) });
            }
        }
        if let Some(wanted) = several.and_then(|several| params[several].ty) {
            pairs.push(Pair { wanted, found: self.out.known.tuple_of(all), value: None });
        }
        pairs
    }

    fn find_types(&mut self, pairs: Vec<Pair>, found: &mut Found) -> Doubts {
        let is_vague = pairs.iter().any(|pair| self.out.known.is_vague(pair.found));
        let known: Vec<_> = pairs.iter().filter_map(|pair| Some((pair.value?, pair.wanted, pair.found))).collect();
        // What a function takes and returns is only known after everything else.
        let (functions, plain): (Vec<Pair>, Vec<Pair>) = pairs.into_iter().partition(|pair| {
            let is_named = matches!(pair.found, Ty::BuiltIn(_) | Ty::Type(_)) && self.takes_function(pair.wanted);
            is_named || self.out.known.is_function(pair.found)
        });
        let (nothing, some): (Vec<&Pair>, Vec<&Pair>) =
            plain.iter().partition(|pair| matches!(pair.found, Ty::Empty(_)));
        for pair in some {
            self.find_in(pair.wanted, pair.found, pair.value, found);
        }
        // `Box(None)` is one for something that can also be `None`. Its place says for what.
        let mut nones = vec![];
        for pair in plain.iter().filter(|pair| pair.found == Ty::None) {
            if let Expr::Name(name) = self.tree[pair.wanted] {
                nones.push(name);
                found.iter_mut().filter(|found| **found == (name, Some(Ty::None))).for_each(|found| found.1 = None);
            }
        }
        // The same for what is in the `{"a": None}` of `Box({"a": None})`.
        let mut inside = vec![];
        let is_open = |pair: &Pair| pair.found != Ty::None && !self.out.known.is_complete(pair.found);
        if plain.iter().any(is_open) {
            for found in found.iter_mut().filter(|found| found.1 == Some(Ty::None)) {
                nones.push(found.0);
                inside.push(found.0);
                found.1 = None;
            }
        }
        // What is in the `[]` of `f([])` makes no difference if nothing else says it.
        let mut empty = vec![];
        for pair in &plain {
            if let Expr::Name(name) = self.tree[pair.wanted]
                && (self.out.known.kind(pair.found).is_some() || matches!(pair.found, Ty::Tuple(_)))
                && !self.out.known.is_complete(pair.found)
            {
                empty.push((name, self.out.known.settled(pair.found)));
            }
        }
        let mut lambdas = vec![];
        for pair in functions {
            let ty = pair.value.map_or(pair.found, |value| self.value(value));
            self.find_in(pair.wanted, ty, pair.value, found);
            if let Ty::Lambda(_) = ty {
                lambdas.push((ty, pair.wanted));
            }
        }
        // Something empty leaves it to the other arguments, if one of them says it.
        let mut left = found.clone();
        for pair in nothing {
            if self.mentions_open(pair.wanted, found) {
                self.find_in(pair.wanted, pair.found, pair.value, &mut left);
            }
        }
        let is_open = |name: Sym| !nones.contains(&name) && !empty.iter().any(|empty| empty.0 == name);
        for (found, left) in found.iter_mut().zip(left).filter(|(found, _)| is_open(found.0)) {
            found.1 = found.1.or(left.1);
        }
        let is_odd = |&(_, wanted, ty): &(ExprId, ExprId, Ty)| {
            self.out.known.is_complete(ty) && self.mentions_open(wanted, found)
        };
        let odd = known.into_iter().find(is_odd);
        Doubts { asked: None, is_vague, odd: odd.map(|odd| (odd.0, odd.1)), lambdas, nones, inside, empty }
    }

    fn takes_function(&self, ty: ExprId) -> bool {
        match self.tree[ty] {
            Expr::Binary(_, either, other) => self.takes_function(either) || self.takes_function(other),
            Expr::Item { object, .. } => matches!(self.tree[object], Expr::Name(Sym::CALLABLE)),
            _ => false,
        }
    }

    /// Finds out what type parameters stand for, if something has a type with them in it.
    pub(crate) fn find_in(&mut self, wanted: ExprId, ty: Ty, value: Option<ExprId>, found: &mut Found) {
        const LIST: Sym = Sym::of(Builtin::List);
        const SET: Sym = Sym::of(Builtin::Set);
        const DICT: Sym = Sym::of(Builtin::Dict);
        const TUPLE: Sym = Sym::of(Builtin::Tuple);
        let tree = self.tree;
        let ty = match tree[wanted] {
            Expr::Item { object, .. }
                if let Expr::Name(name) = tree[object]
                    && matches!(name.concrete().unwrap_or(name), LIST | SET | DICT | Sym::MAPPING)
                    && self.is_based(ty) =>
            {
                self.plain_type(ty)
            }
            _ => ty,
        };
        let known = &mut self.out.known;
        match tree[wanted] {
            _ if ty == Ty::Unknown => {}
            Expr::Spread(_) => {
                if let Some(parts) = known.parts(ty).map(<[Ty]>::to_vec) {
                    self.find_several(wanted, &parts, found);
                }
            }
            Expr::Name(name) => {
                let Some(place) = found.iter().position(|found| found.0 == name) else { return };
                let ty = known.widened(ty);
                if ty != Ty::None && !known.is_complete(ty) {
                    return;
                }
                let before = found[place].1;
                found[place].1 = Some(before.map_or(ty, |before| known.join(before, ty).unwrap_or(before)));
            }
            Expr::Binary(_, either, other) => {
                if ty != Ty::None {
                    let sure = known.sure(ty);
                    // An expression that can be `None` has no items of its own.
                    let value = value.filter(|_| sure == ty);
                    self.find_in(either, sure, value, found);
                    self.find_in(other, sure, value, found);
                }
            }
            Expr::Item { object, index } => {
                let Expr::Name(name) = tree[object] else { return };
                match name.concrete().unwrap_or(name) {
                    LIST | SET => {
                        if let Some(item) = known.item(ty).filter(|_| known.kind(ty).is_some()) {
                            self.find_in(index, item, None, found);
                        }
                    }
                    TUPLE => match (tree[index], known.parts(ty).map(<[Ty]>::to_vec)) {
                        (Expr::Spread(item), Some(parts)) => {
                            parts.into_iter().for_each(|part| self.find_in(item, part, None, found));
                        }
                        (Expr::Spread(item), None) => {
                            if let Some(ty) = known.item(ty) {
                                self.find_in(item, ty, None, found);
                            }
                        }
                        (Expr::Tuple(items), Some(parts)) => {
                            self.find_in_each(&tree.items[items.range()], &parts, found);
                        }
                        (_, Some(parts)) => {
                            parts.into_iter().take(1).for_each(|part| self.find_in(index, part, None, found));
                        }
                        _ => {}
                    },
                    DICT | Sym::MAPPING => {
                        let is_open = name == Sym::MAPPING || name == Sym::MUTABLE_MAPPING;
                        let entry = known.entry(ty).or_else(|| self.entry_by_keys(ty).filter(|_| is_open));
                        if let (Some((key, value)), Expr::Tuple(List { start, len: 2 })) = (entry, tree[index]) {
                            self.find_in(tree.items[start as usize], key, None, found);
                            self.find_in(tree.items[start as usize + 1], value, None, found);
                        }
                    }
                    Sym::ITERABLE | Sym::ITER | Sym::COLLECTION | Sym::SEQUENCE => {
                        let is_plain = known.kind(ty).is_some() || matches!(ty, Ty::Str | Ty::Each(_));
                        let item = match (known.same_parts(ty), value) {
                            (Some(part), _) => part,
                            // `()` leaves it to the other arguments.
                            _ if known.parts(ty).is_some_and(<[Ty]>::is_empty) => return,
                            // `("Ann", 3)` has items that are a `str` or an `int`.
                            _ if let Some(parts) = known.parts(ty).map(<[Ty]>::to_vec) => self.union_of(&parts),
                            (None, Some(value)) if is_plain || matches!(ty, Ty::Class(_)) => self.items(value),
                            _ if ty == Ty::Str => Ty::Str,
                            _ => known.item(ty).unwrap_or(Ty::Unknown),
                        };
                        self.find_in(index, item, None, found);
                    }
                    Sym::CALLABLE => self.find_in_function(index, ty, value, found),
                    Sym::TYPE => {
                        if let Ty::Type(class) | Ty::ClassOf(class) = ty {
                            self.find_in(index, Ty::Class(class), None, found);
                        }
                    }
                    name => {
                        if let Use::Class(class) = self.out.scope.get(name)
                            && let Some(generic) = tree.classes[class as usize].generic
                            && let Some(types) = match ty {
                                Ty::Class(own) => self.types_as(own, generic),
                                _ => None,
                            }
                            .or_else(|| self.types_by_methods(ty, class))
                        {
                            let types = self.types_side_by_side(&tree.generics[generic as usize].params, &types);
                            self.find_in_each(&tree.each_type(index), &types, found);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// The types of a class, or of the base of it that was made from this one.
    pub(crate) fn types_as(&self, class: u16, generic: u32) -> Option<Vec<Ty>> {
        let class =
            self.out.known.above(class).find(|&class| self.tree.classes[class as usize].generic == Some(generic))?;
        Some(self.lessons.instances.types(Item::Class(class.into()))?.to_vec())
    }

    /// The same for `Callable[[A, B], R]` with these types between the brackets. A `lambda`
    /// learns what it takes, and the next look knows what it returns.
    fn find_in_function(&mut self, index: ExprId, ty: Ty, value: Option<ExprId>, found: &mut Found) {
        let tree = self.tree;
        let Expr::Tuple(List { start, len: 2 }) = tree[index] else { return };
        let (params, returns) = (tree.items[start as usize], tree.items[start as usize + 1]);
        if let Expr::Name(name) = tree[params]
            && let Some((all, gives)) = self.all_params(ty)
        {
            if found.iter().any(|found| found.0 == name) {
                self.find_in(params, all, None, found);
            }
            return self.find_in(returns, gives, None, found);
        }
        if let Some((first, last)) = self.parts_before(params) {
            let first = first.to_vec();
            if let Some((types, rest, gives)) = self.params_after(ty, first.len()) {
                self.find_in_each(&first, &types, found);
                self.find_in(last, rest, None, found);
                self.find_in(returns, gives, None, found);
            }
            return;
        }
        let Expr::List(params) = tree[params] else { return };
        let params = tree.items[params.range()].to_vec();
        let ty = self.out.known.sure(ty);
        if let Ty::Lambda(class) = ty {
            let is_open = params.iter().any(|&param| self.mentions_open(param, found));
            let types = if is_open { None } else { Some(self.with_all(found, |this| this.types_in(&params, false))) };
            if let Some(types) = types.filter(|types| types.iter().all(|&ty| self.out.known.is_complete(ty))) {
                let returns = self.with_types(returns, found).filter(|&ty| ty != Ty::Unknown);
                let lesson: Lesson = self.lesson_with(class, types, returns);
                self.lessons.add(class, lesson);
            }
            return;
        }
        if let (Ty::Class(class), Some(value), true) = (ty, value, self.clues.is_some()) {
            let types: Vec<Option<Ty>> = params.iter().map(|&param| self.with_types(param, found)).collect();
            self.note_passed(class, value, &types);
        }
        let signed = match ty {
            Ty::Class(class) => self.out.known.callee(class).map(|callee| (callee.params(), callee.returns)),
            // A class makes its objects.
            Ty::Type(class) | Ty::ClassOf(class) if tree.classes[class as usize].generic.is_none() => {
                let init = self.out.known.classes[class as usize].init.map(|init| (init, 1));
                let made = if tree.classes[class as usize].members > 0 {
                    self.finder_of(class).map(|finder| (finder, 0))
                } else {
                    init
                };
                let taken = made.map(|(by, skip)| self.out.signatures[by as usize].params[skip..].to_vec());
                Some((taken.unwrap_or_default(), Ty::Class(class)))
            }
            _ => self.out.known.signed(ty).map(|signed| (signed.params.clone(), signed.returns)),
        };
        let Some((taken, gives)) = signed else { return };
        let taken: Vec<Ty> = self.taken_itself(ty, taken).into_iter().collect();
        self.find_in_each(&params, &taken, found);
        self.find_in(returns, gives, None, found);
    }

    /// What the arguments for a new object say about the type parameters of its class.
    fn types_of_object(&mut self, class: u16, args: &[Arg]) -> (Found, Doubts) {
        let tree = self.tree;
        let of = &tree.classes[class as usize];
        let mut found = match of.generic {
            Some(generic) => none_of(&tree.generics[generic as usize].params),
            None => return (vec![], Doubts::default()),
        };
        let init = (of.methods.0..of.methods.1).map(|method| &tree.functions[method as usize]);
        let init = init.filter(|code| code.class == Some(class.into())).find(|code| code.name.sym == Sym::DUNDER_INIT);
        let base = of.base.map(|name| self.out.scope.get(name.sym));
        let mut params: Vec<Param> = vec![];
        match (init, base) {
            (Some(init), _) => params.extend(tree.params(init).iter().skip(1)),
            (None, Some(Use::Class(base))) if of.data.is_none() => {
                let (types, mut doubts) = self.types_of_object(base, args);
                doubts.lambdas.clear();
                if let (Some(written), Some(generic)) = (of.base_types, tree.classes[base as usize].generic) {
                    self.find_through_base(generic, written, &types, &mut found);
                }
                return (found, doubts);
            }
            (None, _) => {
                if let Some(Use::Class(base)) = base {
                    let fields = &self.out.known.classes[base as usize].fields;
                    params.extend(fields.iter().map(|field| Param { ty: None, ..field.as_param() }));
                }
                params.extend(&tree.params[of.fields.range()]);
            }
        }
        let mut pairs = self.pairs_of(&params, args);
        // In `deque([])`, nothing is in there yet. The place of the object can say more.
        pairs.retain(|pair| !matches!(pair.found, Ty::Empty(_)) || !self.is_for_items(pair.wanted));
        let doubts = self.find_types(pairs, &mut found);
        (found, doubts)
    }

    /// Whether a type is an `Iterable[...]` or the like.
    fn is_for_items(&self, ty: ExprId) -> bool {
        let Expr::Item { object, .. } = self.tree[ty] else { return false };
        matches!(self.tree[object], Expr::Name(Sym::ITERABLE | Sym::ITER | Sym::COLLECTION | Sym::SEQUENCE))
    }

    /// `names: Stack[str] = Stack()`: the call alone doesn't say everything.
    pub(crate) fn close(&mut self, id: ExprId, whole: Ty) {
        let Some(place) = self.open.iter().position(|open| open.id == id) else { return };
        if self.out.known.sure(whole) == Ty::Unknown {
            let is_early = self.needs_another_look();
            if !is_early && self.clues.is_none() && self.problems.is_empty() {
                // `self.waiting = deque()`: nothing is wrong with the place, it just doesn't say more.
                return;
            }
            // What is wrong with the place says enough. If its type only isn't there yet, the
            // functions between the brackets have to wait for it too.
            let open = self.open.swap_remove(place);
            if is_early {
                open.doubts.lambdas.iter().for_each(|&(ty, _)| self.lessons.forget(ty));
            }
            return;
        }
        self.close_with(place, |checker, item, method, found| checker.find_from_place(item, method, whole, found));
    }

    /// What a function takes that this one returns.
    fn returned_takes(&self, function: u32) -> Option<List> {
        let tree = self.tree;
        let Expr::Item { object, index } = tree[tree.functions[function as usize].returns?] else { return None };
        match (tree[object], tree[index]) {
            (Expr::Name(Sym::CALLABLE), Expr::Tuple(List { start, len: 2 })) => {
                match tree[tree.items[start as usize]] {
                    Expr::List(params) => Some(params),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// `sorted(words, key=cmp_to_key(compare))`: the words say what `compare` takes.
    #[cold]
    fn teach_applied(&mut self, id: ExprId, args: &[Arg]) {
        let tree = self.tree;
        let Expr::Call { callee, args: given } = tree[id] else { return };
        let Use::Function(function) = self.out.scope.get(callee) else { return };
        let code = &tree.functions[function as usize];
        let (Some(generic), Some(params)) = (code.generic, self.returned_takes(function)) else { return };
        let mut found = none_of(&tree.generics[generic as usize].params);
        for (arg, &param) in args.iter().zip(&tree.items[params.range()]) {
            let ty = self.value(arg.value);
            self.find_in(param, ty, Some(arg.value), &mut found);
        }
        for pair in self.pairs_of(tree.params(code), &tree.args[given.range()]) {
            if let Ty::Class(_) = pair.found {
                self.find_in(pair.wanted, pair.found, pair.value, &mut found);
            }
        }
    }

    /// `retry(3)(function)`: what the first call gives takes the arguments of the second.
    pub(crate) fn close_applied(&mut self, id: ExprId, args: &[Arg]) {
        let tree = self.tree;
        if self.clues.is_some() {
            self.teach_applied(id, args);
        }
        let Some(place) = self.open.iter().position(|open| open.id == id) else { return };
        let Item::Function(function) = tree.generics[self.open[place].generic as usize].item else { return };
        let Some(params) = self.returned_takes(function) else { return };
        let types: Vec<Ty> = args.iter().map(|arg| self.value(arg.value)).collect();
        self.close_with(place, |checker, item, _, found| {
            checker.enter_generic(item, true);
            for ((arg, ty), &param) in args.iter().zip(types).zip(&tree.items[params.range()]) {
                checker.find_in(param, ty, Some(arg.value), found);
            }
        });
    }

    /// Finds the function or the class for an open call, after `find` has seen what is around it.
    fn close_with(&mut self, place: usize, find: impl FnOnce(&mut Self, Item, Option<(ExprId, u32)>, &mut Found)) {
        let tree = self.tree;
        let Open { id, generic, mut found, doubts, method } = self.open.swap_remove(place);
        let outside = std::mem::take(&mut self.given);
        find(self, tree.generics[generic as usize].item, method, &mut found);
        // `counts: defaultdict[str, list[str]] = defaultdict(list)`: now it is clear what `list`
        // returns.
        for &(ty, wanted) in &doubts.lambdas {
            self.find_in(wanted, ty, None, &mut found);
        }
        let result = self.finish_call(Open { id, generic, found, doubts, method });
        self.given = outside;
        let args = match tree[id] {
            Expr::Call { args, .. } | Expr::Method { args, .. } => &tree.args[args.range()],
            _ => return,
        };
        self.about = result.ok();
        self.out.types[id.index()] = match (result, tree[id]) {
            (Ok(Item::Class(class)), Expr::Method { name, .. }) => self.method_of_class(id, class as u16, name, args),
            (Ok(Item::Class(class)), _) => self.construct(id, class as u16, args),
            (Ok(Item::Function(function)), Expr::Call { .. }) => self.call_known(id, function, args),
            (Ok(Item::Function(function)), _) => {
                self.note_call(id, function);
                self.arguments(id, function, &args[1..], self.hidden_params(function));
                self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown)
            }
            (Err(ty), _) => ty,
        };
        self.about = None;
    }

    /// What the type that a place wants says about the type parameters of a call there.
    fn find_from_place(&mut self, item: Item, method: Option<(ExprId, u32)>, whole: Ty, found: &mut Found) {
        let (tree, wanted) = (self.tree, self.out.known.sure(whole));
        match (item, method) {
            (Item::Function(function), _) | (_, Some((_, function))) => {
                self.enter_generic(item, true);
                if let Some(returns) = tree.functions[function as usize].returns {
                    // A plain `T` can be `None` itself.
                    let is_plain = matches!(tree[returns], Expr::Name(sym) if found.iter().any(|found| found.0 == sym));
                    self.find_in(returns, if is_plain { whole } else { wanted }, None, found);
                }
            }
            (Item::Class(class), None) => {
                let all = self.out.known.alternatives(wanted);
                for &wanted in &all {
                    if let Ty::Class(wanted) = wanted {
                        self.find_from_base(class, wanted, found);
                    }
                }
                // `names: Set[str] = frozenset()`
                if let [(_, item @ None)] = &mut found[..] {
                    let mut items = all.iter().filter_map(|&ty| self.out.known.item(ty));
                    *item = items.next().filter(|&first| items.all(|other| other == first));
                }
            }
        }
    }

    /// The same for a call that an earlier look has learned about.
    fn find_in_place(&mut self, id: ExprId, item: Item, found: &mut Found) {
        let Some(&wanted) = self.lessons.instances.places.get(&id) else { return };
        let mut there: Found = found.iter().map(|found| (found.0, None)).collect();
        self.find_from_place(item, None, wanted, &mut there);
        for (found, there) in found.iter_mut().zip(there) {
            found.1 = there.1.or(found.1);
        }
    }

    /// `box: Box[int | str] = Box(1)`: the arguments alone say that it is a `Box[int]`. Returns
    /// whether the next look can do better.
    pub(crate) fn learn_for_call(&mut self, id: ExprId, wanted: Ty) -> bool {
        let instances = &self.lessons.instances;
        let Some(&item) = instances.meant.get(&id) else { return false };
        let is_known = instances.places.contains_key(&id) || self.tree.types_given(id).is_some();
        let (Some(types), Some(generic), false) = (instances.types(item), self.tree.generic(item), is_known) else {
            return false;
        };
        let types = types.to_vec();
        let mut found = none_of(&self.tree.generics[generic as usize].params);
        let outside = std::mem::take(&mut self.given);
        self.find_from_place(item, None, wanted, &mut found);
        self.given = outside;
        let is_wider = |(found, &ty): (&(Sym, Option<Ty>), &Ty)| {
            let is_default = self.out.known.is_any(ty);
            found.1.is_some_and(|found| found != ty && (is_default || self.out.known.fits(ty, found)))
        };
        if !found.iter().zip(&types).any(is_wider) {
            return false;
        }
        self.lessons.instances.places.insert(id, wanted);
        self.lessons.instances.has_new_place = true;
        true
    }

    /// What a class has to be so that its objects have this type.
    fn find_from_base(&mut self, class: u32, wanted: u16, found: &mut Found) {
        let tree = self.tree;
        let of = &tree.classes[class as usize];
        let Some(generic) = of.generic else { return };
        let written = of.copy_of.and_then(|of| tree.classes[of as usize].generic).unwrap_or(generic);
        if tree.classes[wanted as usize].generic == Some(written) {
            if let Some(types) = self.lessons.instances.types(Item::Class(wanted.into())) {
                found.iter_mut().zip(types).for_each(|(found, &ty)| found.1 = Some(ty));
            }
            return;
        }
        let more = tree.more_bases.iter().filter(|base| base.0 == class).map(|base| (base.1, base.2));
        for (name, types) in of.base.map(|name| (name, of.base_types)).into_iter().chain(more) {
            let Use::Class(base) = self.out.scope.get(name.sym) else { continue };
            let Some(generic) = tree.classes[base as usize].generic else { continue };
            let mut above = none_of(&tree.generics[generic as usize].params);
            self.find_from_base(base.into(), wanted, &mut above);
            if let Some(written) = types.filter(|_| above.iter().any(|found| found.1.is_some())) {
                return self.find_through_base(generic, written, &above, found);
            }
        }
    }

    /// What is known about the type parameters of a base says something about those of the class
    /// below it. `written` is what stands in the brackets after the base.
    pub(crate) fn find_through_base(&mut self, base: u32, written: ExprId, above: &Found, found: &mut Found) {
        let tree = self.tree;
        let types: Vec<Ty> = above.iter().map(|found| found.1.unwrap_or(Ty::Unknown)).collect();
        let types = self.types_side_by_side(&tree.generics[base as usize].params, &types);
        self.find_in_each(&tree.each_type(written), &types, found);
    }

    /// Calls that leave something open to the end.
    pub(crate) fn check_open(&mut self) {
        let tree = self.tree;
        let all = std::mem::take(&mut self.open);
        if self.clues.is_none() && (self.lessons.is_new || self.needs_another_look()) {
            // The next look can know more about the places of these.
            return;
        }
        for Open { id, generic, found, doubts, .. } in all {
            if doubts.is_vague {
                continue;
            }
            let of = &tree.generics[generic as usize];
            let name = tree.name(self.name_of_item(of.item));
            if let Some((value, wanted)) = doubts.odd {
                let declared = tree.span(wanted);
                let text = self.source.snippet(declared);
                // The library has private names for some types.
                let text = if self.source.is_built_in(declared) { text.trim_start_matches('_') } else { text };
                let title = format!("`{name}` takes `{text}` here");
                let label = format!("this is {}", self.a(self.out.types[value.index()]));
                let problem = Diagnostic::new("E0201", title, doubts.asked.unwrap_or(tree.span(value)), label);
                let problem = self.explain_argument(value, problem);
                self.report(problem.also(declared, "declared here"));
                continue;
            }
            let open: Vec<String> = of
                .params
                .iter()
                .zip(&found)
                .filter(|f| f.1.1.is_none())
                .map(|f| format!("`{}`", tree.name(f.0.name)))
                .collect();
            if let (Item::Function(function), Expr::Call { args, .. }) = (of.item, tree[id]) {
                // Maybe there aren't even the right arguments.
                let count = self.problems.len();
                let params = tree.params(&tree.functions[function as usize]);
                let types = vec![Ty::Unknown; params.len()];
                self.match_arguments(id, self.name_of_item(of.item), params, &types, &tree.args[args.range()]);
                if self.problems.len() > count {
                    continue;
                }
            }
            let is_kept = tree.stmts.iter().any(|stmt| stmt.kind.sets().is_some_and(|(_, value)| value == Some(id)));
            let is_taken = |param: &TypeParam| {
                let is_in = |given: &Param| given.ty.is_some_and(|ty| tree.mentions(ty, std::slice::from_ref(param)));
                matches!(of.item, Item::Function(f) if tree.params(&tree.functions[f as usize]).iter().any(is_in))
            };
            let unknown = of.params.iter().zip(&found).filter(|(_, found)| found.1.is_none());
            let has_none = |param: &TypeParam| doubts.inside.contains(&param.name.sym);
            // Not everything can be behind a weak reference.
            let is_weak = |param: &TypeParam| tree.name(param.name) == "Weak";
            if doubts.lambdas.is_empty()
                && (unknown.clone().all(|(param, _)| !is_kept && is_taken(param) || has_none(param))
                    || !unknown.clone().any(|(param, _)| is_weak(param)) && self.is_never_read(id))
                && self.lessons.instances.without.insert(id)
            {
                self.lessons.instances.has_new_place = true;
                continue;
            }
            let open: Vec<&str> = open.iter().map(String::as_str).collect();
            let are = if open.len() == 1 { "is" } else { "are" };
            let title = format!("nothing says what {} of `{name}` {are} here", typhon_base::listed(&open, "and"));
            let problem = Diagnostic::new("E0204", title, doubts.asked.unwrap_or(self.callee_span(id)), "");
            self.report(match of.item {
                Item::Class(_) => {
                    let types = |ty: Option<Ty>| ty.map_or("int".to_string(), |ty| self.out.known.name(ty));
                    let types: Vec<String> = found.iter().map(|found| types(found.1)).collect();
                    problem.help(format!("for example, `{name}[{}](...)`", types.join(", ")))
                }
                Item::Function(_) => problem.help("give the variable for its result a type"),
            });
        }
    }

    /// Whether the result of a call is only in attributes that nobody ever reads. Then nobody can
    /// put anything into it, and every type does the same.
    fn is_never_read(&self, id: ExprId) -> bool {
        let tree = self.tree;
        if self.clues.is_some() {
            // Something else that gets there can still say what it is.
            return false;
        }
        let puts = || {
            tree.stmts.iter().filter_map(|stmt| match stmt.kind {
                StmtKind::Put { place, value } | StmtKind::PutSame { place, value } => Some((place, value)),
                _ => None,
            })
        };
        let set: HashSet<ExprId> = puts().map(|put| put.0).collect();
        let mut own = puts().filter(|put| put.1 == id).map(|put| put.0).peekable();
        own.peek().is_some() && own.all(|place| !self.is_read(place, &set))
    }

    /// Whether anybody reads an attribute. `set` has the places where one only gets a value.
    fn is_read(&self, place: ExprId, set: &HashSet<ExprId>) -> bool {
        let tree = self.tree;
        let Expr::Attribute { object, name } = tree[place] else { return true };
        let class_of = |object: ExprId| match self.out.known.sure(self.out.types[object.index()]) {
            // One with type parameters has several classes for its objects.
            Ty::Class(class) => Some(class).filter(|&class| tree.classes[class as usize].generic.is_none()),
            _ => None,
        };
        let root = class_of(object).map(|class| self.out.known.root(class));
        (1..tree.exprs.len()).map(ExprId::new).any(|id| {
            let Expr::Attribute { object, name: other } = tree[id] else { return false };
            let is_apart =
                || root.zip(class_of(object)).is_some_and(|(root, class)| self.out.known.root(class) != root);
            other == name && !set.contains(&id) && !self.source.is_built_in(tree.span(id)) && !is_apart()
        })
    }

    /// `isinstance(value, Stack)` asks for the one that the value can be.
    pub(crate) fn class_for(&mut self, value: Ty, id: ExprId) {
        let tree = self.tree;
        if let Expr::Tuple(classes) = tree[id] {
            return tree.items[classes.range()].iter().for_each(|&class| self.class_for(value, class));
        }
        let Ty::Type(written) = self.out.types[id.index()] else { return };
        // An earlier look can have found several, and this one even more.
        let first = self.lessons.unions.first_of(written).unwrap_or(written);
        let Some(generic) = tree.classes[first as usize].generic else { return };
        let is_split = self.current.is_some_and(|at| tree.functions[at as usize].remarks.is_split);
        if is_split || self.is_past_hooks() || self.is_exact(id) {
            // Such a function names each copy itself.
            return;
        }
        let known = &self.out.known;
        let classes = known.alternatives(value).into_iter().filter_map(|ty| match ty {
            Ty::Class(class) => Some(class),
            _ => None,
        });
        let classes: Vec<u16> = classes.collect();
        if classes.is_empty() {
            return self.asked_for_one.push((id, value, written));
        }
        let is_it = |class: &u16| tree.classes[*class as usize].generic == Some(generic);
        let above = if let [own] = classes[..] { known.above(own).find(is_it) } else { None };
        let mut below: Vec<u16> = classes.iter().flat_map(|&own| self.of_generic(own, generic)).collect();
        below.sort_unstable();
        below.dedup();
        // A method that asks for its own class means the one with the same types, as long as the
        // others are never compared with it.
        let is_apart = !self.lessons.crossed.contains(&generic);
        let is_own = |item: &Item| is_apart && below.iter().any(|&class| *item == Item::Class(class.into()));
        let itself = self.current_item().filter(is_own);
        // A function of the library with the same type parameters means the one for its types.
        let types: Vec<Ty> = self.given.iter().map(|given| given.1).collect();
        let is_library = self.source.is_built_in(tree.span(id));
        let is_equality = self.current.is_some_and(|at| tree.functions[at as usize].name.sym == Sym::EQ);
        let means_own = is_library && !(is_equality && !is_apart);
        let is_same = |&&class: &&u16| self.types_given_to(class) == types && means_own;
        let class = match (above, itself) {
            (Some(class), _) => Some(class),
            _ if let Some(&same) = below.iter().find(is_same) => Some(same),
            (_, Some(Item::Class(class))) => Some(class as u16),
            _ if means_own && types.len() == tree.generics[generic as usize].params.len() => {
                // Nobody has made such an object yet.
                match self.instance(tree.span(id), generic, types) {
                    Some(Item::Class(class)) => Some(class as u16),
                    _ => below.first().copied(),
                }
            }
            _ => {
                let all: Vec<Ty> = below.iter().map(|&class| Ty::Class(class)).collect();
                match self.union_of(&all) {
                    Ty::Class(class) => Some(class),
                    _ => {
                        self.asked_for_one.push((id, value, written));
                        below.first().copied()
                    }
                }
            }
        };
        if let Some(class) = class {
            self.lessons.instances.meant.insert(id, Item::Class(class.into()));
            // What the test says about the value comes from the name, which only the next look has.
            self.lessons.is_new |= class != written;
            self.out.types[id.index()] = Ty::Type(class);
        }
    }

    /// The classes made from a generic one that an object of a class can be one of.
    fn of_generic(&self, class: u16, generic: u32) -> Vec<u16> {
        let known = &self.out.known;
        let is_it = |class: &u16| self.tree.classes[*class as usize].generic == Some(generic);
        let mut found: Vec<u16> = vec![];
        for one in known.family(class).filter_map(|class| known.above(class).find(is_it)) {
            if !found.contains(&one) {
                found.push(one);
            }
        }
        found
    }

    /// If nothing that a test could find ever gets there, something of the class does here. Then
    /// what depends on the test has a type too.
    pub(crate) fn try_tested(&mut self) {
        if self.lessons.is_new || self.clues.is_some() {
            return;
        }
        for (_, value, written) in self.asked_for_one.clone() {
            let Some(name) = self.out.known.anything(value) else { continue };
            let generic = self.tree.classes[written as usize].generic;
            let is_one = |class: u16| self.tree.classes[class as usize].generic == generic;
            let known = &self.out.known;
            let mut classes = known.alternatives(value).into_iter().filter_map(|ty| match ty {
                Ty::Class(class) => Some(class),
                _ => None,
            });
            if !classes.any(|class| known.family(class).any(|class| known.above(class).any(is_one))) {
                let all = (0..self.tree.classes.len() as u16).filter(|&class| is_one(class));
                let made = |&class: &u16| self.lessons.instances.types(Item::Class(class.into())).is_some();
                if let Some(class) = all.into_iter().find(made) {
                    self.learn_anything(name, Ty::Class(class));
                }
            }
        }
    }

    /// Reports those that turned out to ask for several classes.
    pub(crate) fn check_asked_for_one(&mut self) {
        let tree = self.tree;
        for (id, value, written) in std::mem::take(&mut self.asked_for_one) {
            let (known, generic) = (&self.out.known, tree.classes[written as usize].generic);
            let Some(generic) = generic else { continue };
            let all = known.alternatives(known.sure(value)).into_iter().filter_map(|ty| match ty {
                Ty::Class(class) => Some(self.of_generic(class, generic).len()),
                _ => None,
            });
            if all.sum::<usize>() > 1 {
                let (value, name) = (self.a(value), tree.name(tree.classes[written as usize].name));
                let what = format!("asking whether {value} is a `{name}`, which can be one of several types, is");
                self.report(Diagnostic::unsupported(&what, tree.span(id)));
            }
        }
    }

    /// What a call of something generic in an `__init__` gives, if an earlier look found out.
    /// The outer `None` means that it is nothing of that kind.
    pub(crate) fn guess_generic(&mut self, id: ExprId, callee: Sym) -> Option<Option<Ty>> {
        let tree = self.tree;
        let item = match self.out.scope.get(callee) {
            Use::Class(class) => Item::Class(class.into()),
            Use::Function(function) => Item::Function(function),
            _ => return None,
        };
        let generic = tree.generic(item)?;
        if let Some(types) = tree.types_given(id) {
            return Some(Some(self.class_with_types(tree.span(types), generic, &tree.each_type(types))));
        }
        Some(match self.lessons.instances.meant.get(&id) {
            Some(&Item::Class(class)) => Some(Ty::Class(class as u16)),
            Some(&Item::Function(function)) => self.out.signatures[function as usize].returns,
            None => {
                self.awaited.push(id);
                None
            }
        })
    }

    /// Whether this look found out about something that it would have needed before.
    pub(crate) fn needs_another_look(&self) -> bool {
        let instances = &self.lessons.instances;
        self.lessons.unions.is_new()
            || self.lessons.protocols.is_new
            || instances.is_new()
            || self.awaited.iter().any(|id| instances.meant.contains_key(id))
    }

    /// Where a name is written that stands for something with type parameters.
    pub(crate) fn needs_types(&mut self, what: &str, span: Span) -> Ty {
        self.report(Diagnostic::unsupported(&format!("{what} with type parameters as a value is"), span));
        Ty::Unknown
    }
}

pub(crate) fn none_of(params: &[TypeParam]) -> Found {
    params.iter().map(|param| (param.name.sym, None)).collect()
}

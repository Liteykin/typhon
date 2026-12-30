//! Parameters that take more than one kind of value: `Iterable[T]`, `Collection[T]`,
//! `Sequence[T]` and `Mapping[K, V]`.
//!
//! In the function, such a parameter is a list or a dictionary that can only be looked at. A
//! list is passed as it is, and for anything else the call makes a list with the same items.
//! Nothing that the function can do with it shows the difference. What would show it, such as
//! printing it, is an error with a way out. So is changing what the copy was made from while
//! somebody still goes over it, see `copies.rs`.

use crate::dynamic::Need;
use crate::generators::has_last;
use crate::walk::Checker;
use crate::{DictMethod, Kind, ListMethod, SetMethod, Ty, Use};
use typhon_base::{Diagnostic, Set};
use typhon_syntax::{
    Arg, BinaryOp, Builtin, CompareOp, Expr, ExprId, Function, Given, List, Name, Param, StmtId, StmtKind, Sym, UnaryOp,
};

/// What a function may expect of such a parameter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    /// One item after the other.
    Items,
    /// Items that have a place.
    Places,
    Entries,
    /// Items that a generator of the library goes over once, while a loop goes over its own.
    Once,
}

impl View {
    pub(crate) fn named(name: Sym) -> Option<View> {
        match name {
            Sym::ITERABLE | Sym::COLLECTION => Some(View::Items),
            Sym::SEQUENCE => Some(View::Places),
            Sym::MAPPING => Some(View::Entries),
            Sym::ITER => Some(View::Once),
            _ => None,
        }
    }
}

impl Checker<'_, '_> {
    /// The type of a parameter, where these types mean something.
    pub(crate) fn parameter_type(&mut self, id: ExprId, given: Given) -> Ty {
        if given == Given::Rest {
            if self.source.is_built_in(self.tree.span(id))
                && let Some((_, view)) = self.written_view(id)
            {
                self.views.insert(id, view);
            }
            let item = self.annotation(id, false);
            // That is where the caller finds what to make.
            self.out.types[id.index()] = self.out.known.row_of(item);
            return self.out.types[id.index()];
        }
        if given == Given::All {
            return self.annotation(id, false);
        }
        if given == Given::Parts {
            self.out.types[id.index()] = self.types_of_rest(id);
            return self.out.types[id.index()];
        }
        if given == Given::Others {
            let value = self.annotation(id, false);
            let map = self.out.known.dict_of(Ty::Str, value);
            self.out.types[id.index()] = map;
            return map;
        }
        if let Some((part, view)) = self.written_view(id) {
            self.views.insert(part, view);
            self.views.insert(id, view);
            self.has_own_views |= !self.source.is_built_in(self.tree.span(id));
        }
        self.annotation(id, false)
    }

    /// The view that an annotation names, even if everybody gives the function a list there.
    pub(crate) fn named_view(&self, id: ExprId) -> Option<View> {
        let Expr::Item { object, .. } = self.tree[self.tree.unless_none(id)] else { return None };
        if let Expr::Name(name) = self.tree[object] { View::named(name) } else { None }
    }

    /// `Sequence[int]` or `Sequence[int] | None`, and where the first of these is.
    pub(crate) fn written_view(&self, id: ExprId) -> Option<(ExprId, View)> {
        let part = self.tree.unless_none(id);
        let view = self.named_view(id).filter(|_| !self.lessons.forms.contains_key(&self.tree.span(part).lo))?;
        (view != View::Once || self.source.is_built_in(self.tree.span(id))).then_some((part, view))
    }

    /// `Sequence[int]`, `MutableMapping[str, int]` and the like.
    pub(crate) fn abstract_type(&mut self, id: ExprId, name: Sym, index: ExprId) -> Ty {
        let span = self.tree.span(id);
        let has_both = matches!(self.tree[index], Expr::Tuple(List { len: 2, .. }));
        if matches!(name, Sym::MAPPING | Sym::MUTABLE_MAPPING) && !has_both {
            let name = self.source.snippet(span).split('[').next().unwrap_or_default();
            let title = format!("`{name}` needs two types: one for its keys and one for its values");
            self.report(Diagnostic::new("E0204", title, span, "").help(format!("for example, `{name}[str, int]`")));
            return Ty::Unknown;
        }
        let usual = self.usual_type(name, index);
        if self.views.contains_key(&id) { usual } else { self.formed(id, index, usual) }
    }

    pub(crate) fn view_of(&self, param: &Param) -> Option<View> {
        match param.given {
            Given::Others | Given::Parts => None,
            // An attribute that a data class sets has one type.
            _ if self.tree.params.element_offset(param).is_none() => None,
            Given::Rest if !self.source.is_built_in(self.tree.span(param.ty?)) => None,
            // Nobody may have looked at the function yet, if it has type parameters.
            _ => self.written_view(param.ty?).map(|written| written.1),
        }
    }

    /// The parameter that gets an argument of a call to one of the program's own functions.
    pub(crate) fn parameter_for(&self, function: u32, skip: usize, args: &[Arg], value: ExprId) -> Option<&Param> {
        let params = self.tree.params(&self.tree.functions[function as usize]).get(skip..)?;
        let position = args.iter().position(|arg| arg.value == value)?;
        match args[position].name {
            None => {
                let rest = params.iter().position(|p| matches!(p.given, Given::Rest | Given::Parts));
                params
                    .get(rest.map_or(position, |rest| position.min(rest)))
                    .filter(|p| !matches!(p.given, Given::ByName | Given::Here))
            }
            Some(name) => params.iter().find(|p| self.tree.symbols.look_same(p.name.sym, name.sym)),
        }
    }

    /// What the function that a call reaches expects of an argument, if that is a parameter
    /// like this. The object of a method has to be known already.
    pub(crate) fn taken_as(&self, call: Expr, value: ExprId) -> Option<View> {
        self.taken_where(call, value).map(|(_, _, view)| view)
    }

    /// The same, together with the function and its parameter.
    pub(crate) fn taken_where(&self, call: Expr, value: ExprId) -> Option<(u32, Name, View)> {
        let of_class = |class: u16, name: Sym| self.out.known.classes[class as usize].method(name);
        let (function, skip, args) = match call {
            Expr::Call { callee, args } => {
                let args = &self.tree.args[args.range()];
                match self.locals.resolve(&self.out.scope, callee) {
                    Use::Function(function) => (function, 0, args),
                    Use::Class(class) => (self.out.known.classes[class as usize].init?, 1, args),
                    _ => return None,
                }
            }
            Expr::Method { name, args } => {
                let args = &self.tree.args[args.range()];
                let function = match self.out.types[args[0].value.index()] {
                    Ty::Class(class) | Ty::Type(class) => of_class(class, name)?,
                    Ty::Super(class) => {
                        let base = self.out.known.classes[class as usize].base?;
                        if name == Sym::DUNDER_INIT {
                            self.out.known.classes[base as usize].init?
                        } else {
                            of_class(base, name)?
                        }
                    }
                    _ => return None,
                };
                let has_object = self.tree.functions[function as usize].kind != typhon_syntax::MethodKind::Static;
                (function, has_object as usize, &args[1..])
            }
            _ => return None,
        };
        // Which version of a function it is depends on the arguments.
        [function].into_iter().chain(self.versions_after(function)).find_map(|function| {
            let param = self.parameter_for(function, skip, args, value)?;
            Some((function, param.name, self.view_of(param)?))
        })
    }

    /// Checks an argument for a parameter like this.
    pub(crate) fn view_argument(&mut self, call: ExprId, param: &Param, view: View, wanted: Ty, value: ExprId) {
        if view == View::Once {
            return self.source_argument(param, wanted, value);
        }
        let found = match self.out.types[value.index()] {
            each @ Ty::Each(_) => each,
            _ => match self.value(value) {
                ty if view == View::Entries && self.is_shown_as_dict(param, ty) => self.dict_or_like(value),
                ty => ty,
            },
        };
        let inner = self.out.known.sure(wanted);
        let found = self.any_items(value, found, wanted, view);
        let found = match (found, self.out.known.item(inner)) {
            (Ty::Empty(Kind::Tuple), Some(item)) if view != View::Entries => {
                self.out.types[value.index()] = self.out.known.row_of(item);
                self.out.types[value.index()]
            }
            _ => found,
        };
        self.note_given_form(param, value, wanted);
        let is_range = |ty: Ty| matches!(ty, Ty::Class(class) if self.out.known.range == Some(class));
        let is_object = matches!(self.out.known.sure(found), Ty::Class(_)) && !is_range(self.out.known.sure(found));
        if is_object && matches!(view, View::Places | View::Entries) && self.holds_object(param, wanted, found) {
            return;
        }
        // Its characters or its items, unless it is `None`.
        let sure = self.out.known.sure(found);
        let is_row = self.out.known.kind(sure) == Some(Kind::Tuple);
        if matches!((found, wanted), (Ty::Maybe(_), Ty::Maybe(_)))
            && (sure == Ty::Str || is_row)
            && self.out.known.item(inner) == if is_row { self.out.known.item(sure) } else { Some(Ty::Str) }
            && view != View::Entries
        {
            self.copy_argument(param, value, inner);
            return;
        }
        let is_plain =
            matches!(found, Ty::List(_) | Ty::Empty(Kind::List | Kind::Tuple) | Ty::Maybe(_) | Ty::None | Ty::Unknown);
        if is_plain || view == View::Entries {
            // A list of a class below is one of the class, as long as nobody adds to it. Others
            // that fit look different in memory.
            if let (Ty::List(_), Some(item)) = (found, self.out.known.item(found))
                && let Some(needed) = self.out.known.item(inner)
                && found != inner
                && self.mixes.is_empty()
                && self.out.known.is_complete(found)
                && self.out.known.fits(item, needed)
            {
                if !matches!(item, Ty::Class(_)) || matches!(needed, Ty::Maybe(_) | Ty::Union(_)) {
                    self.copy_argument(param, value, inner);
                }
                return;
            }
            return self.same(value, found, wanted, || (param.ty, "declared here"));
        }
        if view == View::Places && self.only_enum(found).is_some() {
            let title = "the members of an enum have no place";
            let problem = Diagnostic::new("E0201", title, self.tree.span(value), "a `Sequence` is needed here");
            let ways = "`list(...)` puts them in a row";
            return self.report(problem.also(self.tree.span(param.ty.expect("it is one")), "declared here").help(ways));
        }
        let is_single = self.gives_one_by_one(self.numbered(value));
        if view == View::Places
            && (matches!(found, Ty::Set(_) | Ty::Dict(_)) || is_single && matches!(found, Ty::Each(_)))
        {
            let what = if is_single { "a generator".to_string() } else { self.a(found) };
            let title = format!("the items of {what} have no place");
            let problem = Diagnostic::new("E0201", title, self.tree.span(value), "a `Sequence` is needed here");
            let ways = "`list(...)` or `sorted(...)` puts them in a row";
            return self.report(problem.also(self.tree.span(param.ty.expect("it is one")), "declared here").help(ways));
        }
        if let (Some(count), Some(needed)) = (self.out.known.parts(found).map(<[Ty]>::len), self.out.known.item(inner))
        {
            let parts = self.out.known.tuple_of(vec![needed; count]);
            if self.is_converted(param, found, parts)
                || self.fit(value, parts, param.ty.map(|ty| (self.tree.span(ty), "declared here")))
            {
                self.copy_argument(param, value, inner);
            }
            return;
        }
        // The library goes over all of an `Iterable` right away, so that it can be a list.
        let is_iterable = |ty: ExprId| matches!(self.written_view(ty), Some((part, _)) if self.is_iterable(part));
        let takes_all = self.source.is_built_in(self.tree.name_span(param.name)) && param.ty.is_some_and(is_iterable);
        // A list of the numbers of a range looks the same everywhere.
        let is_range = matches!(found, Ty::Class(class) if self.out.known.range == Some(class));
        let is_single = matches!(found, Ty::Class(_)) && !is_range || is_single;
        if is_single && !takes_all && param.given != Given::Rest {
            return self.single_argument(call, param, wanted, value);
        }
        if is_single || takes_all {
            self.gathered.push((value, !takes_all || self.is_in_library(param.name, "csv")));
        }
        let (item, needed) = (self.items(value), self.out.known.item(inner).unwrap_or(Ty::Unknown));
        if item == Ty::Unknown || needed == Ty::Unknown {
            return;
        }
        if !self.out.known.fits(item, needed) {
            let title = format!("this needs items of type `{}`", self.out.known.name(needed));
            let label = format!("these are {}", self.a(item));
            let problem = Diagnostic::new("E0201", title, self.tree.span(value), label);
            return self.report(problem.also(self.tree.span(param.ty.expect("it is one")), "declared here"));
        }
        self.copy_argument(param, value, inner);
    }

    /// An `Any` for something with items of any type can be all that a loop can go over.
    fn any_items(&mut self, value: ExprId, found: Ty, wanted: Ty, view: View) -> Ty {
        let item = self.out.known.item(wanted);
        if view == View::Entries || !item.is_some_and(|item| self.out.known.is_any(item)) || !self.has_any(value) {
            return found;
        }
        self.need(value, Need::Items);
        self.out.types[value.index()]
    }

    /// Whether a function that only looks at a mapping gets a dictionary instead of this object.
    fn is_shown_as_dict(&self, param: &Param, ty: Ty) -> bool {
        let is_environment = |ty: Ty| {
            let name = self.out.known.class_number(ty).map(|class| self.tree.classes[class as usize].name);
            name.is_some_and(|name| {
                self.tree.name(name) == "_Environ" && self.source.is_built_in(self.tree.name_span(name))
            })
        };
        // The functions of a program can take `os.environ` itself.
        self.is_frozen_dict(ty)
            || self.is_attributes(ty)
            || self.source.is_built_in(self.tree.name_span(param.name)) && is_environment(ty)
    }

    /// Whether this is a `frozendict`, or a `MappingProxyType`, which has the dictionary of
    /// somebody else. Others that hold a dictionary do something else for a key that isn't there,
    /// or can change while somebody looks at what is in them.
    pub(crate) fn is_frozen_dict(&self, ty: Ty) -> bool {
        let Some(class) = self.out.known.class_number(ty) else { return false };
        let name = self.tree.classes[class as usize].name;
        matches!(self.tree.name(name), "frozendict" | "mappingproxy")
            && self.source.is_built_in(self.tree.name_span(name))
    }

    fn is_iterable(&self, part: ExprId) -> bool {
        matches!(self.tree[part], Expr::Item { object, .. } if matches!(self.tree[object], Expr::Name(Sym::ITERABLE)))
    }

    /// The same for a generator that goes over its argument while a loop goes over it. The code
    /// of both becomes one loop, so it can be anything that a loop can go over.
    pub(crate) fn source_argument(&mut self, param: &Param, wanted: Ty, value: ExprId) {
        let found = match self.out.types[value.index()] {
            each @ Ty::Each(_) => each,
            _ => self.value(value),
        };
        let found = self.any_items(value, found, wanted, View::Once);
        if matches!(found, Ty::Maybe(_) | Ty::None) {
            return self.same(value, found, wanted, || (param.ty, "declared here"));
        }
        if let (Ty::Empty(Kind::Tuple), Some(item)) = (found, self.out.known.item(wanted)) {
            self.out.types[value.index()] = self.out.known.row_of(item);
        }
        let (item, needed) =
            (self.items(value), self.out.known.item(self.out.known.sure(wanted)).unwrap_or(Ty::Unknown));
        if item == Ty::Unknown || needed == Ty::Unknown {
            return;
        }
        let is_below = matches!((item, needed), (Ty::Class(_), Ty::Class(_))) && self.out.known.fits(item, needed);
        if item != needed && !is_below && self.out.known.fits(item, needed) {
            let what = format!(
                "passing on something that gives `{}` for `{}` is",
                self.out.known.name(item),
                self.out.known.name(needed)
            );
            let problem = Diagnostic::unsupported(&what, self.tree.span(value));
            return self.report(problem.help("a list of these is fine"));
        }
        if item != needed && !is_below {
            let title = format!("this needs items of type `{}`", self.out.known.name(needed));
            let label = format!("these are {}", self.a(item));
            return self.report(Diagnostic::new("E0201", title, self.tree.span(value), label));
        }
        let whole = self.tree.span(value);
        let holds = |(id, function): (ExprId, u32)| {
            let is_object = !matches!(self.out.types[id.index()], Ty::Each(_));
            !is_object && has_last(self.tree, &self.tree.functions[function as usize])
        };
        if self.generator_calls.within(self.tree.parts_of(value)).any(holds) {
            if let Some(kept) = self.kept_value(value, found) {
                // An object can stop inside of its `try`.
                self.out.types[value.index()] = kept;
                self.items(value);
                self.out.sources.insert(value);
                return;
            }
            self.keep_later(value);
            let problem = Diagnostic::unsupported("passing on a generator with a `finally` or a `with` is", whole);
            return self.report(problem.fix("with `list(...)` around it, it is a list", self.listed_items(value)));
        }
        let inside = self.tree.first_of(value)..value.index() + 1;
        if self.tree.has_named_in(self.tree.first_of(value), value.index())
            && self.tree.exprs[inside].iter().any(|expr| matches!(expr, Expr::Comprehension { .. }))
        {
            let problem = Diagnostic::unsupported("a `:=` in a generator that is passed on is", whole);
            return self.report(problem.help("with `[...]` instead, it is a list"));
        }
        self.out.sources.insert(value);
    }

    /// Looks for anything that such a parameter can't do.
    pub(crate) fn check_views(&mut self) {
        self.share_forms();
        if self.views.is_empty() {
            return;
        }
        for index in 0..self.tree.functions.len() as u32 {
            let function = &self.tree.functions[index as usize];
            if self.source.is_built_in(self.tree.name_span(function.name)) {
                continue;
            }
            // What nobody uses has no types to look at.
            let is_known = |p: &&Param| p.ty.is_some_and(|ty| self.views.contains_key(&ty));
            let views = |p: &Param| {
                Some(p)
                    .filter(is_known)
                    .filter(|p| p.given != Given::Rest && self.view_of(p) != Some(View::Once))
                    .and_then(|p| Some((p.name, self.view_of(p)?, self.until(function, p.name.sym))))
            };
            let views: Vec<_> = self.tree.params(function).iter().filter_map(views).collect();
            if !views.is_empty() {
                self.check_uses(index, function, &views);
            }
        }
    }

    /// The expression from which on the name certainly stands for something else.
    pub(crate) fn until(&self, function: &Function, name: Sym) -> u32 {
        let (mut at, end) = function.body;
        while at < end {
            if let StmtKind::Assign { target, value } = self.tree[at].kind
                && target.sym == name
            {
                return value.index() as u32 + 1;
            }
            at = self.tree[at].end;
        }
        u32::MAX
    }

    fn check_uses(&mut self, number: u32, function: &Function, views: &[(Name, View, u32)]) {
        let wrong = self.wrong_uses(function, views);
        for &(id, param, view, is_changed) in &wrong {
            let changes = wrong.iter().any(|other| other.1 == param && other.3);
            if changes || !self.decide_form(number, function, param) {
                self.wrong_use(id, param, view, is_changed);
            }
        }
        self.look_at_groups(number, function, views);
        self.check_places(function, views);
    }

    /// Whether a function only looks at the items of a parameter, for code without types.
    pub(crate) fn only_looks(&self, function: &Function, param: Name) -> bool {
        let view = (param, View::Places, self.until(function, param.sym));
        self.wrong_uses(function, &[view]).is_empty()
    }

    /// The uses that only a list allows, and whether each of them changes it.
    fn wrong_uses(&self, function: &Function, views: &[(Name, View, u32)]) -> Vec<(ExprId, Name, View, bool)> {
        let tree = self.tree;
        // Where an expression can stand that is any kind of sequence.
        let mut fine = Set::default();
        let mut changed = vec![];
        for at in function.body.0.0..function.body.1.0 {
            match tree[StmtId(at)].kind {
                StmtKind::If { test, .. } | StmtKind::While { test, .. } | StmtKind::Assert { test, .. } => {
                    fine.insert(test.index() as u32);
                }
                StmtKind::For { items, .. } => fine.insert(items.index() as u32),
                StmtKind::Update { op: BinaryOp::Add, value, .. }
                | StmtKind::Change { op: BinaryOp::Add, value, .. }
                    if matches!(self.out.types[value.index()], Ty::List(_)) =>
                {
                    fine.insert(value.index() as u32);
                }
                StmtKind::Put { place, .. }
                | StmtKind::PutSame { place, .. }
                | StmtKind::PutTyped { place, .. }
                | StmtKind::Delete(place)
                | StmtKind::Change { place, .. } => {
                    if let Expr::Item { object, .. } = tree[place] {
                        changed.push(object);
                    }
                }
                _ => {}
            }
        }
        let mut wrong = vec![];
        // Those around an expression come after it.
        for id in (function.exprs.0..function.exprs.1).rev().map(|id| ExprId::new(id as usize)) {
            let is_fine = fine.has(id.index() as u32);
            let mut allow = |id: ExprId| fine.insert(id.index() as u32);
            match tree[id] {
                Expr::Name(name) => {
                    let found = views.iter().find(|v| v.0.sym == name && (id.index() as u32) < v.2);
                    let Some(&(param, view, _)) = found else { continue };
                    if changed.contains(&id) || !is_fine && view != View::Entries {
                        wrong.push((id, param, view, changed.contains(&id)));
                    }
                }
                Expr::Unary(UnaryOp::Not, inner) => allow(inner),
                Expr::And(items) | Expr::Or(items) if is_fine => {
                    tree.items[items.range()].iter().for_each(|&item| allow(item));
                }
                Expr::IfElse { test, then, other } => {
                    allow(test);
                    if is_fine {
                        allow(then);
                        allow(other);
                    }
                }
                Expr::Compare(CompareOp::In | CompareOp::NotIn, _, items) => allow(items),
                Expr::Compare(CompareOp::Is | CompareOp::IsNot, left, right) => {
                    allow(left);
                    allow(right);
                }
                Expr::Chain(links) => tree.links[links.range()].iter().skip(1).for_each(|&(op, id)| {
                    if matches!(op, CompareOp::In | CompareOp::NotIn) {
                        allow(id);
                    }
                }),
                Expr::Item { object, index } if is_fine || !self.out.is_slice(tree, index) => allow(object),
                Expr::Part { of, .. } | Expr::PartOfMany { of, .. } | Expr::OtherParts { of, .. } => allow(of),
                Expr::Each { items, .. } | Expr::Spread(items) => allow(items),
                Expr::Comprehension { test: Some(test), .. } => allow(test),
                // The code of a generator expression goes on with it.
                Expr::Apply(args) => {
                    let args = &tree.args[args.range()];
                    let Expr::Closure { function: inner, .. } = tree[args[0].value] else { continue };
                    let inner = &tree.functions[inner as usize];
                    for (param, arg) in tree.params(inner).iter().skip(1).zip(&args[1..]).filter(|_| inner.yields) {
                        let Expr::Name(name) = tree[arg.value] else { continue };
                        let given = views.iter().find(|view| view.0.sym == name);
                        let until = self.until(inner, param.name.sym);
                        if given.is_some_and(|view| self.wrong_uses(inner, &[(param.name, view.1, until)]).is_empty()) {
                            allow(arg.value);
                        }
                    }
                }
                Expr::Call { callee, args } => {
                    let takes = matches!(self.locals.resolve(&self.out.scope, callee), Use::Builtin(b) if takes_any(b));
                    for arg in &tree.args[args.range()] {
                        if takes && arg.name.is_none() || self.taken_as(tree[id], arg.value).is_some() {
                            allow(arg.value);
                        }
                    }
                }
                Expr::Method { name, args } => {
                    let args = &tree.args[args.range()];
                    let (object, text) = (args[0].value, tree.symbols.name(name));
                    match self.out.types[object.index()] {
                        Ty::List(_) => match ListMethod::named(text) {
                            Some(ListMethod::Index | ListMethod::Count) => allow(object),
                            Some(ListMethod::Extend) => allow(args[1].value),
                            _ => {}
                        },
                        Ty::Set(_) if SetMethod::named(text).is_some_and(SetMethod::takes_items) => {
                            args[1..].iter().for_each(|arg| allow(arg.value));
                        }
                        Ty::Str if text == "join" => allow(args[1].value),
                        Ty::Class(_) | Ty::Type(_) | Ty::Super(_) => {
                            let views = args[1..].iter().filter(|arg| self.taken_as(tree[id], arg.value).is_some());
                            views.for_each(|arg| allow(arg.value));
                        }
                        _ => {}
                    }
                    let changes = match self.out.types[object.index()] {
                        Ty::List(_) => !matches!(
                            ListMethod::named(text),
                            Some(ListMethod::Index | ListMethod::Count | ListMethod::Copy) | None
                        ),
                        Ty::Dict(_) => DictMethod::named(text).is_some_and(DictMethod::changes),
                        _ => false,
                    };
                    if changes {
                        changed.push(object);
                    }
                }
                _ => {}
            }
        }
        wrong.reverse();
        wrong
    }

    /// The items of an `Iterable` have no place, even if there is a list this time.
    fn check_places(&mut self, function: &Function, views: &[(Name, View, u32)]) {
        let tree = self.tree;
        for id in (function.exprs.0..function.exprs.1).map(|id| ExprId::new(id as usize)) {
            let (object, what) = match tree[id] {
                Expr::Item { object, .. } => (object, "`[...]` needs"),
                Expr::Method { name, args } if matches!(tree.symbols.name(name), "index" | "count") => {
                    (tree.args[args.start as usize].value, "this needs")
                }
                Expr::Call { callee, args } if callee == Sym::of(Builtin::Reversed) && args.len > 0 => {
                    (tree.args[args.start as usize].value, "`reversed` needs")
                }
                _ => continue,
            };
            let Expr::Name(name) = tree[object] else { continue };
            let is_it = |v: &&(Name, View, u32)| v.0.sym == name && v.1 == View::Items && (object.index() as u32) < v.2;
            let Some(&(param, ..)) = views.iter().find(is_it) else { continue };
            let title = format!("{what} items that have a place, and `{}` can be a set", tree.name(param));
            let problem = Diagnostic::new("E0203", title, tree.span(object), "");
            self.report(self.declared(problem, param).help("a `Sequence[...]` always has them"));
        }
    }

    fn declared(&self, problem: Diagnostic, param: Name) -> Diagnostic {
        problem.also(self.tree.name_span(param), "declared here")
    }

    #[cold]
    fn wrong_use(&mut self, id: ExprId, param: Name, view: View, is_changed: bool) {
        let (text, span) = (self.tree.name(param), self.tree.span(id));
        if is_changed {
            let (kind, own) = match view {
                View::Entries => ("Mapping", "dict[...]"),
                View::Places => ("Sequence", "list[...]"),
                View::Items | View::Once => ("Iterable", "list[...]"),
            };
            let title = format!("`{text}` can only be read, because it is declared as a `{kind}`");
            let problem = Diagnostic::new("E0203", title, span, "");
            let ways = format!("declare it as a `{own}`, or change a copy of it");
            return self.report(self.declared(problem, param).help(ways));
        }
        let what = format!("this use of `{text}`, which can be a list, a tuple or something else, is");
        let problem = self.declared(Diagnostic::unsupported(&what, span), param);
        self.report(problem.fix("make a list of it", vec![(span, format!("list({text})"))]));
    }
}

/// The built-in functions that treat a list like a tuple with the same items.
fn takes_any(builtin: Builtin) -> bool {
    use Builtin::*;
    matches!(
        builtin,
        All | Any | Begin | Bool | Enumerate | Len | List | Max | Min | Reversed | Set | Sorted | Sum | Tuple | Zip
    )
}

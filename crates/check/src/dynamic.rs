//! What a program does with an `Any` before it finds out what that is.
//!
//! Python looks at the value then, and so does this: `a + b` becomes a call of a function in
//! `any.py`, which has the rules for all types. Everybody after the checker only sees that call.
//! Where only some types have what is asked for, such as a method or items to go over, the value
//! is taken for one of those, and everything else raises the exception that Python has for it.

use crate::by_name::is_special;
use crate::special::Place;
use crate::walk::Checker;
use crate::{DictMethod, Format, Kind, ListMethod, SetMethod, TextMethod, Ty, Types};
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{
    Arg, BinaryOp, Builtin, CompareOp, Detail, Expr, ExprId, Filler, Function, List, Side, StmtKind, Sym, Tree, UnaryOp,
};

/// A value that somebody takes for something else than its type says.
#[derive(Clone, Copy, Debug)]
pub struct Cast {
    /// The type that it has.
    pub found: Ty,
    /// The function that gets everything that doesn't fit, and raises an exception or returns
    /// something that does. Without one, the program stops.
    pub other: Option<(u32, About)>,
}

/// What an exception says about something that doesn't fit.
#[derive(Clone, Copy, Debug)]
pub enum About {
    Nothing,
    Name(Sym),
    Format(Format),
}

/// A function that stands for an operator that isn't an expression of its own, such as `+=`, and
/// the type that its result is taken for.
#[derive(Clone, Copy, Debug)]
pub struct Helper {
    pub function: u32,
    pub wanted: Ty,
}

/// An expression that becomes a call of a function of the library.
pub(crate) struct Rewrite {
    id: ExprId,
    /// Nothing for something that isn't needed any more.
    callee: Option<Sym>,
    /// Its arguments, unless it is a call already and keeps those.
    args: Option<Vec<ExprId>>,
    /// Whether it is a method of the first one.
    is_method: bool,
}

/// `pow(a, b)` becomes `a ** b`, and `divmod(a, b)` an operator too.
pub(crate) struct Operator(ExprId, BinaryOp);

impl Operator {
    pub fn apply(self, tree: &mut Tree) {
        if let Expr::Call { args, .. } = tree[self.0]
            && let [left, right] = tree.args[args.range()]
        {
            tree.exprs[self.0.index()] = Expr::Binary(self.1, left.value, right.value);
        }
    }
}

impl Rewrite {
    pub fn apply(self, tree: &mut Tree) {
        let Some(callee) = self.callee else {
            tree.exprs[self.id.index()] = Expr::NoneValue;
            return;
        };
        let kept = match tree[self.id] {
            Expr::Call { args, .. } | Expr::Method { args, .. } => args,
            _ => List::default(),
        };
        let args = self.args.map_or(kept, |args| {
            let start = tree.args.len() as u32;
            tree.args.extend(args.into_iter().map(|value| Arg { name: None, value }));
            List { start, len: tree.args.len() as u32 - start }
        });
        tree.exprs[self.id.index()] = match self.is_method {
            true => Expr::Method { name: callee, args },
            false => Expr::Call { callee, args },
        };
    }
}

/// What a value is needed for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Need {
    Items,
    /// Items that `reversed` can go over.
    Back,
    Parts,
    Length,
    /// An attribute with this name, and whether it is called.
    Member(Sym, bool),
    Format(Format),
    /// Something that can be a key, or an element of a set.
    Key,
    Element,
    /// A whole number, or nothing.
    Bound,
    /// An exception.
    Raised,
    /// The exception after `raise ... from`.
    Cause,
}

/// The methods that only look at a dictionary.
const VIEWS: [&str; 3] = ["items", "keys", "values"];

impl Types {
    /// Whether this is an `Any`.
    #[inline]
    pub fn is_any(&self, ty: Ty) -> bool {
        self.anything(ty) == Some(Sym::ANY)
    }

    /// The type of an `Any`, if there is one.
    pub fn any(&self) -> Option<Ty> {
        self.recursive.iter().find(|known| known.sym == Sym::ANY).map(|known| known.ty)
    }
}

impl Checker<'_, '_> {
    #[inline]
    pub(crate) fn has_any(&self, id: ExprId) -> bool {
        let ty = self.out.types[id.index()];
        matches!(ty, Ty::Maybe(_) | Ty::Union(_)) && (self.out.known.is_any(ty) || self.was_any(id, ty))
    }

    /// Whether the library has to do something with this. It never asks itself: as long as every
    /// `Any` is a dictionary, one that was tested for that is still an `Any`.
    #[inline]
    pub(crate) fn asks_library(&self, id: ExprId) -> bool {
        self.has_any(id) && !self.is_inside(id)
    }

    /// Whether this is what a test left of an `Any`, and still can be so much that only the
    /// library knows what to do with it.
    #[cold]
    fn was_any(&self, id: ExprId, ty: Ty) -> bool {
        let known = &self.out.known;
        let is_library = || self.source.is_built_in(self.tree.span(id));
        !known.recursive.is_empty()
            && self.expected(id).is_some_and(|declared| known.is_any(declared))
            && !known.choices(known.sure(ty)).iter().all(|ty| ty.is_number())
            && known.is_union(known.sure(ty))
            && !is_library()
    }

    /// Whether this is a value of the library's functions for an `Any`, which have to know
    /// about each type by themselves.
    pub(crate) fn is_inside(&self, id: ExprId) -> bool {
        self.source.file_of(self.tree.span(id).lo) == Source::ANY
    }

    /// `whole[key] = value`, or `del whole[key]`, for all lists or all dictionaries that an
    /// `Any` can be.
    pub(crate) fn any_change_inside(&mut self, whole: ExprId, key: ExprId, value: Option<ExprId>) -> bool {
        let Ty::Union(_) = self.out.types[whole.index()] else { return false };
        if !self.is_inside(whole) {
            return false;
        }
        let any = self.whatever(Sym::ANY);
        value.inspect(|&value| _ = self.fit(value, any, None));
        let known = &self.out.known;
        if known.choices(self.out.types[whole.index()]).iter().any(|&ty| known.entry(ty).is_some()) {
            self.need(key, Need::Key);
        }
        true
    }

    /// Whether this is a function for an `Any` that nobody has asked for.
    pub(crate) fn is_waiting(&self, function: u32) -> bool {
        function < self.tree.prelude.functions && !self.lessons.helpers.contains(&function) && self.is_helper(function)
    }

    /// Notes that something uses a function of the library, which nobody looked at so far.
    pub(crate) fn need_helper(&mut self, function: u32) {
        if self.is_waiting(function) {
            self.lessons.is_new |= self.lessons.helpers.insert(function);
        }
    }

    /// The methods of the classes there are always needed.
    fn is_helper(&self, function: u32) -> bool {
        let code = &self.tree.functions[function as usize];
        code.class.is_none() && code.inner.is_none() && self.source.file_of(code.name.at) == Source::ANY
    }

    pub(crate) fn find_helper(&self, name: &str) -> Option<u32> {
        let tree = self.tree;
        let is_it =
            |&function: &u32| self.is_helper(function) && tree.name(tree.functions[function as usize].name) == name;
        (0..tree.prelude.functions).find(is_it)
    }

    /// Makes a call of a function of the library out of an expression, for the next look.
    pub(crate) fn becomes_call(&mut self, id: ExprId, name: &str, args: Option<&[ExprId]>) -> Ty {
        let function = self.find_helper(name).expect("the library has all of them");
        self.becomes_call_of(id, function, args)
    }

    /// A call of a built-in function that a hidden one of the library does, such as `sum` with
    /// a start that is an object.
    pub(crate) fn becomes_library_call(&mut self, id: ExprId, name: &str, file: usize) -> Option<Ty> {
        let function = self.library_function(name, file)?;
        Some(self.becomes_call_of(id, function, None))
    }

    /// The same for something that isn't a call.
    pub(crate) fn becomes_library_call_with(
        &mut self,
        id: ExprId,
        name: &str,
        file: usize,
        args: &[ExprId],
    ) -> Option<Ty> {
        let function = self.library_function(name, file)?;
        Some(self.becomes_call_of(id, function, Some(args)))
    }

    /// The same, but only once everything else is known.
    pub(crate) fn becomes_library_call_at_last(
        &mut self,
        id: ExprId,
        name: &str,
        file: usize,
        args: &[ExprId],
    ) -> Option<()> {
        let function = self.library_function(name, file)?;
        self.becomes_call_at_last(id, function, args);
        Some(())
    }

    /// The same for a function that was made of a generic one for the types that this call has.
    pub(crate) fn becomes_exact_call(&mut self, id: ExprId, function: u32, args: &[ExprId]) {
        self.lessons.instances.exact.insert(id);
        self.becomes_call_at_last(id, function, args);
    }

    fn becomes_call_at_last(&mut self, id: ExprId, function: u32, args: &[ExprId]) {
        let callee = Some(self.tree.functions[function as usize].name.sym);
        self.lessons.last_rewrites.push(Rewrite { id, callee, args: Some(args.to_vec()), is_method: false });
    }

    /// The same call of something with another name, once everything else is known.
    pub(crate) fn becomes_at_last(&mut self, id: ExprId, callee: Sym, is_method: bool) {
        self.lessons.last_rewrites.push(Rewrite { id, callee: Some(callee), args: None, is_method });
    }

    pub(crate) fn library_function(&self, name: &str, file: usize) -> Option<u32> {
        let is_it = |function: &Function| {
            self.tree.name(function.name) == name && self.source.file_of(function.name.at) == file
        };
        let functions = &self.tree.functions[..self.tree.prelude.functions as usize];
        functions.iter().position(is_it).map(|function| function as u32)
    }

    /// The function that a program gets under a name of its own if it calls `install` of `gettext`.
    pub(crate) fn installed(&self, name: Sym) -> Option<u32> {
        let is_it = |function: &Function| self.tree.name(function.name) == "_installed_text";
        let functions = &self.tree.functions[..self.tree.prelude.functions as usize];
        (self.tree.symbols.name(name) == "_").then(|| functions.iter().position(is_it)).flatten().map(|it| it as u32)
    }

    pub(crate) fn becomes_call_of(&mut self, id: ExprId, function: u32, args: Option<&[ExprId]>) -> Ty {
        self.lessons.is_new = true;
        if self.lessons.is_early {
            return Ty::Unknown;
        }
        let callee = self.tree.functions[function as usize].name.sym;
        self.becomes_call_to(id, callee, args);
        Ty::Unknown
    }

    /// Whether this is `pow(a, b)` for two numbers or objects, which is `a ** b`. So a power below
    /// zero gives a float there too. `divmod(a, b)` is an operator for objects that have it.
    pub(crate) fn is_operator(&mut self, id: ExprId, function: u32, args: &[Arg]) -> bool {
        let name = self.tree.functions[function as usize].name;
        let &[Arg { name: None, value: left }, Arg { name: None, value: right }] = args else { return false };
        let known = &self.out.known;
        let has = |id: ExprId, side: Side| {
            known.special(self.out.types[id.index()], Sym::binary(BinaryOp::DivMod, side)).is_some()
        };
        let op = match self.tree.name(name) {
            "pow" => BinaryOp::Pow,
            "divmod" if has(left, Side::Left) || has(right, Side::Right) => BinaryOp::DivMod,
            _ => return false,
        };
        let is_it = self.source.file_of(name.at) == Source::FUNCTIONS
            && ![left, right].iter().any(|&value| matches!(self.tree[value], Expr::Spread(_)));
        if is_it {
            self.lessons.made_operators.push(Operator(id, op));
            self.lessons.is_new = true;
        }
        is_it
    }

    /// The same call of something with another name, or with other arguments, too.
    pub(crate) fn becomes_call_to(&mut self, id: ExprId, callee: Sym, args: Option<&[ExprId]>) {
        let args = args.map(<[_]>::to_vec);
        self.lessons.rewrites.push(Rewrite { id, callee: Some(callee), args, is_method: false });
        self.lessons.is_new = true;
    }

    /// The same for something that isn't a call.
    pub(crate) fn becomes_call_with(&mut self, id: ExprId, callee: Sym, args: &[ExprId]) {
        self.lessons.rewrites.push(Rewrite { id, callee: Some(callee), args: Some(args.to_vec()), is_method: false });
        self.lessons.is_new = true;
    }

    /// `round(object)`, `math.floor(object)` and the like: the class of the object says what that
    /// is, if it has the method.
    pub(crate) fn becomes_own_method(&mut self, id: ExprId, name: Sym, object: Ty) -> Option<Ty> {
        self.out.known.special(object, name)?;
        self.lessons.rewrites.push(Rewrite { id, callee: Some(name), args: None, is_method: true });
        self.lessons.is_new = true;
        Some(Ty::Unknown)
    }

    /// The same for functions of the library.
    pub(crate) fn asks_object(&mut self, id: ExprId, function: u32, args: &[Arg]) -> Option<Ty> {
        const ALL: [(&str, Sym); 5] = [
            ("floor", Sym::FLOOR),
            ("ceil", Sym::CEIL),
            ("trunc", Sym::TRUNC),
            ("aiter", Sym::ASYNC_ITER),
            ("anext", Sym::ASYNC_NEXT),
        ];
        let name = self.tree.functions[function as usize].name;
        let text = self.tree.name(name);
        if text == "_length_hint" && self.source.file_of(name.at) == Source::FUNCTIONS {
            return self.length_hint(id, args);
        }
        let method = ALL.iter().find(|known| known.0 == text)?.1;
        if method == Sym::ASYNC_NEXT && args.len() > 1 {
            return None;
        }
        let object = self.value(args.first()?.value);
        Source::is_library(self.source.file_of(name.at)).then(|| self.becomes_own_method(id, method, object))?
    }

    /// `length_hint(obj, default)` is the length of something that has one. An object can guess.
    fn length_hint(&mut self, id: ExprId, args: &[Arg]) -> Option<Ty> {
        let object = args[0].value;
        self.value(object);
        let ty = self.settle(object);
        let known = &self.out.known;
        if ty == Ty::Str || known.is_container(ty) || known.special(ty, Sym::LEN).is_some() {
            self.becomes_call_with(id, Sym::of(Builtin::Len), &[object]);
            return Some(Ty::Unknown);
        }
        if known.special(ty, Sym::LENGTH_HINT).is_some() {
            self.lessons.rewrites.push(Rewrite {
                id,
                callee: Some(Sym::LENGTH_HINT),
                args: Some(vec![object]),
                is_method: true,
            });
            self.lessons.is_new = true;
            return Some(Ty::Unknown);
        }
        if known.special(ty, Sym::NEXT).is_some() || matches!(ty, Ty::Each(_) | Ty::Union(_) | Ty::Maybe(_)) {
            let what = format!("`length_hint` for {} is", self.a(ty));
            self.report(Diagnostic::unsupported(&what, self.tree.span(object)));
            return Some(Ty::Unknown);
        }
        None
    }

    /// Something that a function of the library does instead of the operator itself.
    fn helped(&mut self, place: Place, method: Sym, at: ExprId, operands: &[ExprId]) -> Ty {
        self.only_plain(at, method);
        let name = format!("_any{}", self.tree.symbols.name(method));
        self.helped_by(place, &name, at, operands)
    }

    /// The dictionary that `**x` stands for.
    pub(crate) fn any_mapping(&mut self, spread: ExprId, x: ExprId) -> Ty {
        self.helped_by(Place::Whole(spread), "_any_mapping", x, &[x])
    }

    fn helped_by(&mut self, place: Place, name: &str, at: ExprId, operands: &[ExprId]) -> Ty {
        let whole = self.whatever(Sym::ANY);
        for &operand in operands {
            self.fit(operand, whole, None);
        }
        let function = self.find_helper(name).expect("the library has all of them");
        self.note_call(at, function);
        let wanted = self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown);
        self.out.helpers.insert(place, Helper { function, wanted });
        wanted
    }

    /// The library asks the classes that have methods for an operator, unless Python has more to
    /// say about how to do that.
    pub(crate) fn only_plain(&mut self, at: ExprId, method: Sym) {
        let whole = self.whatever(Sym::ANY);
        let names = [Side::Left, Side::Right, Side::Both].into_iter();
        let same = |op: &&BinaryOp| names.clone().any(|side| Sym::binary(**op, side) == method);
        let (names, second) = match BinaryOp::ALL.iter().find(same) {
            Some(&op) => (names.map(|side| Sym::binary(op, side)).collect(), Some(Sym::binary(op, Side::Right))),
            None if method.is_comparison() => (vec![Sym::LT, Sym::LE, Sym::GT, Sym::GE], None),
            None => (vec![method], None),
        };
        let count = match method {
            Sym::NEG | Sym::POS | Sym::INVERT | Sym::ABS | Sym::INT | Sym::FLOAT | Sym::LEN => 0,
            Sym::SET_ITEM => 2,
            _ => 1,
        };
        let goes_over = [Sym::CONTAINS, Sym::binary(BinaryOp::Add, Side::Both)].contains(&method);
        let known = &self.out.known;
        let all = known.alternatives(whole);
        let goes_first = |class: u16| {
            // It is asked first if the other one has a class above it.
            let mut others = all.iter().filter_map(|ty| if let Ty::Class(other) = *ty { Some(other) } else { None });
            others.any(|other| match second {
                Some(name) => known.goes_first(class, other, name),
                None => method.is_comparison() && class != other && known.is_below(class, other),
            })
        };
        let is_odd = |&ty: &Ty| {
            let Ty::Class(class) = ty else { return false };
            let data = &known.classes[class as usize];
            let mut own = names.iter().filter_map(|&name| data.method(name)).peekable();
            let has_one = own.peek().is_some();
            own.any(|function| !self.can_ask(function, count))
                || has_one && goes_first(class)
                || goes_over && !has_one && data.method(Sym::ITER).is_some()
        };
        if let Some(odd) = all.iter().copied().find(is_odd) {
            let what = format!("this with an `Any` that can also be {} is", self.a(odd));
            let problem = Diagnostic::unsupported(&what, self.tree.span(at));
            self.report(problem.help("find out what it is first, for example with `isinstance`"));
        }
    }

    /// The function for an operator, by the name of its method.
    fn becomes_operator(&mut self, id: ExprId, method: Sym, args: Option<&[ExprId]>) -> Ty {
        self.lessons.operators.insert(id, method);
        self.becomes_call(id, &format!("_any{}", self.tree.symbols.name(method)), args)
    }

    /// `left op right`, if one of them is an `Any`.
    pub(crate) fn any_operation(&mut self, id: ExprId, op: BinaryOp, left: ExprId, right: ExprId) -> Option<Ty> {
        (self.asks_library(left) || self.asks_library(right))
            .then(|| self.becomes_operator(id, Sym::binary(op, Side::Left), Some(&[left, right])))
    }

    /// `left op= right` for an `Any` on one side. `None` if there is none. What comes out is taken
    /// for what its place is `declared` to have.
    pub(crate) fn any_change(&mut self, op: BinaryOp, (left, declared): (Ty, Ty), right: ExprId) -> Option<Ty> {
        let known = &self.out.known;
        // A list, or anything else that changes itself, only wants to know what is added.
        let changes_itself = known.kind(left).is_some();
        if self.is_inside(right)
            || !known.is_any(left) && (!self.has_any(right) || changes_itself || left == Ty::Unknown)
        {
            return None;
        }
        for ty in [left, declared].into_iter().flat_map(|ty| self.out.known.alternatives(ty)).collect::<Vec<_>>() {
            self.learn_anything(Sym::ANY, ty);
        }
        self.helped(Place::Changed(right), Sym::binary(op, Side::Both), right, &[right]);
        self.out.helpers.get_mut(&Place::Changed(right)).expect("it was just added").wanted = declared;
        Some(declared)
    }

    /// `format % values`, if only a running program knows what it needs and gets.
    pub(crate) fn any_format(&mut self, id: ExprId, given: &[ExprId], by: Filler) -> Ty {
        self.becomes_call(id, if by == Filler::Parts { "_any_format_all" } else { "_any_format" }, Some(given))
    }

    pub(crate) fn any_unary(&mut self, id: ExprId, op: UnaryOp, inner: ExprId) -> Ty {
        let method = match op {
            UnaryOp::Neg => Sym::NEG,
            UnaryOp::Pos => Sym::POS,
            _ => Sym::INVERT,
        };
        self.becomes_operator(id, method, Some(&[inner]))
    }

    /// `left op right` for an order or `in`, if an `Any` decides what that means.
    pub(crate) fn any_comparison(&mut self, op: CompareOp, left: ExprId, right: ExprId) -> bool {
        let is_text = self.out.types[right.index()] == Ty::Str;
        let method = match op {
            CompareOp::Is | CompareOp::IsNot | CompareOp::Eq | CompareOp::Ne => return false,
            CompareOp::In | CompareOp::NotIn if self.asks_library(right) || is_text && self.asks_library(left) => {
                Sym::CONTAINS
            }
            CompareOp::In | CompareOp::NotIn => return false,
            _ if self.asks_library(left) || self.asks_library(right) => Sym::comparison(op),
            _ => return false,
        };
        self.helped(Place::Compared(right), method, right, &[left, right]);
        true
    }

    /// `object[index]`
    pub(crate) fn any_item(&mut self, id: ExprId, object: ExprId, index: ExprId) -> Ty {
        let Expr::Slice(bounds) = self.tree[index] else {
            return self.becomes_operator(id, Sym::GET_ITEM, Some(&[object, index]));
        };
        if self.lessons.is_early {
            self.lessons.is_new = true;
            return Ty::Unknown;
        }
        let mut args = vec![object];
        args.extend(&self.tree.items[bounds.range()]);
        self.lessons.rewrites.push(Rewrite { id: index, callee: None, args: None, is_method: false });
        self.becomes_call(id, "_any_slice", Some(&args))
    }

    /// The first half of `object[index] op= value`, which reads what is there.
    pub(crate) fn any_place(&mut self, place: ExprId, object: ExprId, index: ExprId) -> Ty {
        self.next = place.index() + 1;
        let ty = self.helped(Place::Whole(place), Sym::GET_ITEM, place, &[object, index]);
        self.out.types[place.index()] = ty;
        ty
    }

    /// `object[index] = value`, `object[index] op= value` and `del object[index]`. `at` is the
    /// last expression of the statement.
    pub(crate) fn any_store(&mut self, place: ExprId, value: Option<ExprId>, at: ExprId) -> bool {
        let Expr::Item { object, index } = self.tree[place] else { return false };
        if !self.asks_library(object) {
            return self.split_store(place, value, at);
        }
        if let Expr::Slice(_) = self.tree[index] {
            let problem = Diagnostic::unsupported("changing a slice of an `Any` is", self.tree.span(place));
            self.report(problem.help("find out what it is first, for example with `isinstance`"));
            return true;
        }
        let is_delete = matches!(self.tree[self.at].kind, StmtKind::Delete(_));
        let method = if is_delete { Sym::DELETE_ITEM } else { Sym::SET_ITEM };
        let operands: Vec<ExprId> = [object, index].into_iter().chain(value).collect();
        self.helped(Place::Stored(place), method, at, &operands);
        true
    }

    /// `int(value)`, `sorted(values)` and the like, if the library has them for an `Any`.
    pub(crate) fn any_call(&mut self, id: ExprId, builtin: Builtin, args: &[(ExprId, Ty)]) -> Option<Ty> {
        if self.out.known.recursive.is_empty() || self.is_inside(id) {
            return None;
        }
        let has_any = |checker: &Self| args.iter().any(|&(_, ty)| checker.out.known.is_any(ty));
        let method = match (builtin, args) {
            (Builtin::Int, [_]) if has_any(self) => Sym::INT,
            (Builtin::Float, [_]) if has_any(self) => Sym::FLOAT,
            (Builtin::Abs, [_]) if has_any(self) => Sym::ABS,
            (Builtin::Round, [_] | [_, _]) if has_any(self) => {
                return Some(self.becomes_call(id, "_any__round__", None));
            }
            (Builtin::Min, [_, _, ..]) if has_any(self) => return Some(self.becomes_call(id, "_any_least", None)),
            (Builtin::Max, [_, _, ..]) if has_any(self) => return Some(self.becomes_call(id, "_any_most", None)),
            (Builtin::Dict, [_]) if has_any(self) => return Some(self.becomes_call(id, "_any_dict", None)),
            (Builtin::Sum, &[(items, _), ..]) => {
                let item = self.items(items);
                if !self.out.known.is_any(item) && !args.get(1).is_some_and(|start| self.out.known.is_any(start.1)) {
                    return None;
                }
                return Some(self.becomes_call(id, "_any_sum", None));
            }
            _ => return None,
        };
        Some(self.becomes_operator(id, method, None))
    }

    /// By what something is put in order that gives such values: a `key`, or a call without one.
    /// For an `Any`, the library makes something with an order of it.
    pub(crate) fn in_order(&mut self, id: ExprId, by: Ty) -> Ty {
        if !self.out.known.reaches_any(by, &[Sym::ANY]) || self.is_inside(id) || self.have_order(by, by) {
            return by;
        }
        let whole = self.whatever(Sym::ANY);
        if !self.out.known.fits(by, whole) {
            self.learn_anything(Sym::ANY, by);
        }
        let function = self.find_helper("_ordered").expect("the library has all of them");
        self.note_call(id, function);
        let wanted = self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown);
        self.out.helpers.insert(Place::Whole(id), Helper { function, wanted });
        wanted
    }

    /// `between.join(texts)`, if nobody knows yet that these are texts.
    pub(crate) fn any_join(&mut self, id: ExprId, texts: ExprId) -> Option<Ty> {
        if self.out.known.recursive.is_empty() || self.is_inside(id) {
            return None;
        }
        if self.has_any(texts) {
            return Some(self.becomes_call(id, "_any_joined", None));
        }
        let item = self.items(texts);
        self.out.known.is_any(item).then(|| self.becomes_call(id, "_any_method_join", None))
    }

    /// Takes an `Any` for one of the types that have what is needed.
    pub(crate) fn need(&mut self, id: ExprId, need: Need) {
        if !self.has_any(id) {
            return;
        }
        if self.out.casts.contains_key(&id) {
            // Somebody took it for something else already.
            return;
        }
        let whole = self.whatever(Sym::ANY);
        let found = self.out.types[id.index()];
        let list = self.out.known.list_of(whole);
        let (own, name) = match need {
            Need::Items => (Some(list), "_no_items"),
            Need::Back => (Some(list), "_no_way_back"),
            Need::Parts => (Some(list), "_no_parts"),
            Need::Length => (Some(list), "_no_length"),
            Need::Key => (Some(Ty::Str), "_not_a_key"),
            Need::Element => (Some(Ty::Str), "_not_an_element"),
            Need::Bound => (Some(Ty::Int), "_no_bound"),
            Need::Raised => (None, "_no_exception"),
            Need::Cause => (None, "_no_cause"),
            Need::Format(_) => {
                ([Ty::Str, Ty::Int, Ty::Float].into_iter().find(|&ty| self.gives(ty, need)), "_no_format")
            }
            Need::Member(member, _) => {
                let own = [list, self.out.known.dict_of(Ty::Str, whole), Ty::Str];
                let is_view = VIEWS.contains(&self.tree.symbols.name(member));
                let name = if is_view { "_as_dict" } else { "_no_attribute" };
                (own.into_iter().find(|&ty| self.gives(ty, need)), name)
            }
        };
        let mut fitting = self.out.known.alternatives(whole);
        for ty in fitting.clone() {
            // A member of an enum can also do what its number or text can, and a named tuple what
            // a tuple can.
            let plain = self.plain_type(ty);
            if plain != ty && !self.gives(ty, need) && self.gives(plain, need) {
                self.learn_anything(Sym::ANY, plain);
                fitting.extend(Some(plain).filter(|plain| !fitting.contains(plain)));
            }
        }
        let hooked: Vec<Ty> = fitting.iter().copied().filter(|&ty| self.may_give(ty, need)).collect();
        fitting.retain(|&ty| self.gives(ty, need));
        let mut name = name;
        match need {
            // What such an object has is only called if nothing else can be meant.
            Need::Member(_, true) if !fitting.is_empty() && !hooked.is_empty() => name = "_unsure_attribute",
            _ => fitting.extend(hooked),
        }
        if let Need::Member(member, _) = need
            && name == "_no_attribute"
            && self.tree.symbols.name(member) == "__wrapped__"
            && self.tree.functions.iter().any(|code| code.remarks.renamed[Detail::Name as usize].is_some())
        {
            name = "_unsure_wrapped";
        }
        if matches!(need, Need::Items | Need::Back) && self.is_inside(id) {
            // `only_plain` says no to these where the program asks for it.
            fitting.retain(|ty| !matches!(ty, Ty::Class(_)));
        }
        if let Need::Member(..) = need {
            // No method is called on text or on bytes, whatever comes.
            let known = &self.out.known;
            let has = |kind: Kind| fitting.iter().any(|&ty| known.kind(ty) == Some(kind));
            let (has_text, has_bytes) = (fitting.contains(&Ty::Str), has(Kind::Bytes));
            fitting.retain(|&ty| match known.kind(ty) {
                Some(Kind::Bytes) => !has_text,
                Some(Kind::ByteArray) => !has_text && !has_bytes,
                _ => true,
            });
        }
        if let (Need::Member(..), Some(own)) = (need, own)
            && fitting.contains(&own)
        {
            // Others can have a list or a dictionary that knows more about its items.
            let known = &self.out.known;
            fitting.retain(|&ty| ty == own || known.kind(ty) != known.kind(own));
        }
        if let Need::Member(name, true) = need
            && fitting.is_empty()
            && let Some(held) = self.out.known.held.filter(|_| self.is_in_held(name, false))
        {
            if !self.lessons.only_held.contains(&id) {
                self.lessons.last_held.push(id);
                self.out.types[id.index()] = Ty::Unknown;
                return;
            }
            fitting.push(Ty::Class(held.class));
        }
        self.out.types[id.index()] = Ty::Unknown;
        match own {
            // The next look may already know something that fits.
            Some(_) if fitting.is_empty() && self.lessons.is_new => return,
            Some(own) if fitting.is_empty() || own == list && !fitting.contains(&own) => {
                return self.learn_anything(Sym::ANY, own);
            }
            None if fitting.is_empty() && matches!(need, Need::Raised | Need::Cause) => {
                return self.not_raised(id, found);
            }
            None if fitting.is_empty() => {
                let Need::Member(name, _) = need else { return };
                if let Some(problem) = self.is_of_held(id, name) {
                    return self.report(problem);
                }
                let title = format!("nothing here is an `Any` with an attribute `{}`", self.tree.symbols.name(name));
                return self.report(Diagnostic::new("E0303", title, self.tree.span(id), ""));
            }
            _ => {}
        }
        let function = self.find_helper(name).expect("the library has all of them");
        let about = match need {
            Need::Member(name, _) => About::Name(name),
            Need::Format(format) => About::Format(format),
            _ => About::Nothing,
        };
        self.note_use(id, function);
        self.out.casts.insert(id, Cast { found, other: Some((function, about)) });
        if matches!(need, Need::Key | Need::Element | Need::Bound) {
            fitting.push(Ty::None);
        }
        let wanted = self.union_of(&fitting);
        self.out.types[id.index()] = wanted;
        if matches!(need, Need::Key | Need::Element) {
            self.sought.push((id, wanted));
        }
        for class in self.out.stand_ins(found, wanted) {
            self.note_use(id, self.out.known.plain_method(class));
        }
    }

    /// Whether `__getattr__` or the like of a class can give what the class itself doesn't have.
    fn may_give(&self, ty: Ty, need: Need) -> bool {
        let has = |class: u16, hook| self.out.known.classes[class as usize].method(hook).is_some();
        matches!((ty, need), (Ty::Class(class), Need::Member(..))
            if !self.gives(ty, need) && (has(class, Sym::GET_ATTR) || has(class, Sym::GET_ATTRIBUTE)))
    }

    /// Whether values of a type have what is needed.
    fn gives(&self, ty: Ty, need: Need) -> bool {
        let known = &self.out.known;
        let has = |name: Sym| known.special(ty, name).is_some();
        match need {
            Need::Items | Need::Parts => ty == Ty::Str || known.kind(ty).is_some() || has(Sym::ITER),
            Need::Back => self.can_go_back(ty),
            Need::Length => ty == Ty::Str || known.is_container(ty) || has(Sym::LEN),
            Need::Bound => matches!(ty, Ty::Int | Ty::Bool),
            Need::Raised | Need::Cause => matches!(ty, Ty::Class(class) if known.is_exception(class)),
            Need::Key | Need::Element => known.kind(ty).is_none_or(Kind::is_fixed),
            Need::Format(format) => (ty.is_number() || ty == Ty::Str) && format.of(ty).is_ok(),
            Need::Member(name, is_called) => {
                let text = self.tree.symbols.name(name);
                match ty {
                    _ if known.is_held(ty) && !is_special(text) => {
                        !self.is_past_hooks() && self.is_in_held(name, is_called)
                    }
                    Ty::Class(class) => known.classes[class as usize].member(name).is_some(),
                    Ty::Str => TextMethod::named(text).is_some() || self.has_method_outside(Builtin::Str, text),
                    Ty::Int | Ty::Bool => self.has_method_outside(Builtin::Int, text),
                    _ => match known.kind(ty) {
                        Some(Kind::List) => ListMethod::named(text).is_some(),
                        Some(Kind::Tuple) => ListMethod::of_tuples(text).is_some(),
                        Some(Kind::Dict) => DictMethod::named(text).is_some(),
                        Some(Kind::Set) => SetMethod::named(text).is_some(),
                        Some(kind @ (Kind::Bytes | Kind::ByteArray)) => self.has_bytes_method(kind, text),
                        None => false,
                    },
                }
            }
        }
    }

    /// `object.name(...)` for an `Any`. The library has the methods that several types have.
    pub(crate) fn any_method(&mut self, id: ExprId, name: Sym, args: &[Arg]) -> Option<Ty> {
        let object = args[0].value;
        if self.tree.symbols.name(name) == "sort"
            && let Some(cast) = self.out.casts.remove(&object)
        {
            // Its `key` went over the items already.
            self.out.types[object.index()] = cast.found;
        }
        if let Ty::Union(_) = self.out.types[object.index()]
            && let [_, item] = args
            && self.tree.symbols.name(name) == "append"
            && self.is_inside(object)
        {
            // All of them are lists, and each of them looks whether it can have that.
            let any = self.whatever(Sym::ANY);
            self.fit(item.value, any, None);
            return Some(Ty::None);
        }
        if !self.asks_library(object) {
            return None;
        }
        let whole = self.whatever(Sym::ANY);
        // Their names have a beginning of their own, as `sum` or `format` can also be a method.
        let helper = format!("_any_method_{}", self.tree.symbols.name(name));
        let is_one = args.iter().all(|arg| arg.name.is_none()) && self.find_helper(&helper).is_some();
        let has_own = |ty: &Ty| matches!(ty, Ty::Class(_) | Ty::Set(_)) && self.gives(*ty, Need::Member(name, true));
        if is_one && !self.out.known.alternatives(whole).iter().any(has_own) {
            let first = self.tree.prelude.classes as usize;
            if !self.out.known.classes[first..].iter().any(|class| class.member(name).is_some()) {
                return Some(self.becomes_call(id, &helper, None));
            }
            // An object of such a class can still turn out to get there.
            let function = self.find_helper(&helper).expect("it was just found");
            let args: Vec<ExprId> = args.iter().map(|arg| arg.value).collect();
            self.becomes_call_at_last(id, function, &args);
            return Some(Ty::Unknown);
        }
        self.need(object, Need::Member(name, true));
        self.out.known.is_held(self.out.types[object.index()]).then(|| self.call_by_hook(id, name, args))?
    }
}

//! The type of one expression, given the types of its parts.

use crate::by_name::{How, What};
use crate::dynamic::Need;
use crate::walk::Checker;
use crate::{Kind, Plain, Ty, Types, Use};
use typhon_base::{Diagnostic, Span};
use typhon_syntax::{
    Act, BinaryOp, Builtin, ClassKind, CompareOp, Expr, ExprId, Fit, Gives, LATER, Left, Like, List, Name, Param, Side,
    Sym, UnaryOp, Way,
};

/// Two values, and the type of each.
type Pair = ((ExprId, Ty), (ExprId, Ty));

impl Checker<'_, '_> {
    #[inline]
    pub(crate) fn infer(&mut self, index: usize) -> Ty {
        let id = ExprId::new(index);
        match self.tree.exprs[index] {
            Expr::Int(_) | Expr::HugeInt(_) => Ty::Int,
            Expr::Float(_) => Ty::Float,
            Expr::Bool(_) | Expr::IsMain => Ty::Bool,
            Expr::Str(_) | Expr::Join(_) | Expr::Place => Ty::Str,
            Expr::Bytes(_) => self.out.known.bytes(),
            Expr::Fill { items, values, by } => self.filled(id, items, values, by),
            Expr::Operand { of, index, count } => self.operand(of, index, count),
            Expr::Show { value, how, format } => self.show(id, value, how, format),
            Expr::NoneValue => Ty::None,
            Expr::SetName { target, value } => self.set_name(target, value),
            Expr::Take { target, value } => {
                self.set_name(target, value);
                Ty::Bool
            }
            Expr::Fits { value, how, parts } => {
                self.fits(id, value, how, parts);
                Ty::Bool
            }
            Expr::Name(sym)
                if self.is_only_asked(id)
                    && let Some(ty) = self.asked_function(id, Name { sym, at: self.tree.expr_spans[index].lo }) =>
            {
                ty
            }
            // Its place says which types it is for.
            Expr::Name(sym) if self.is_generic_function(sym) => self.callable(id, Left::Nothing),
            Expr::Name(sym) => match self.read(Name { sym, at: self.tree.expr_spans[index].lo }) {
                ty @ (Ty::Class(_) | Ty::Maybe(_) | Ty::Union(_)) => {
                    let ty = self.object(id, ty);
                    self.plain_inside(id, ty)
                }
                ty => ty,
            },
            Expr::Unary(UnaryOp::Not, inner) => {
                self.test(inner);
                Ty::Bool
            }
            Expr::Unary(op, inner) if self.asks_library(inner) => self.any_unary(id, op, inner),
            Expr::Unary(op, inner) if let Some(ty) = self.split_number(id, Act::Unary(op), inner) => ty,
            Expr::Unary(op, inner)
                if self.is_named_tuple(self.out.types[inner.index()])
                    || matches!(self.plain_for(inner, &[Sym::unary(op)]), Ty::Class(_)) =>
            {
                let name = Sym::unary(op);
                self.special_call(id, self.out.types[inner.index()], name, &[]).unwrap_or_else(|| self.number(inner))
            }
            Expr::Unary(op, inner) if let ty @ Ty::Union(_) = self.value(inner) => {
                let Some(numbers) = self.out.known.numbers_in(ty) else { return self.not_a_number(inner, ty) };
                if op == UnaryOp::Invert {
                    return self.invert(id, inner);
                }
                let all: Vec<Ty> = numbers.iter().map(|&ty| if ty == Ty::Bool { Ty::Int } else { ty }).collect();
                self.union_of(&all)
            }
            Expr::Unary(op, inner) => match self.number(inner) {
                Ty::Bool if op != UnaryOp::Invert => Ty::Int,
                Ty::Bool | Ty::Float if op == UnaryOp::Invert => self.invert(id, inner),
                ty => ty,
            },
            Expr::Binary(op, left, right) => {
                let (l, r) = (self.value(left), self.value(right));
                if op == BinaryOp::Mod && self.out.known.has_bytes(l) {
                    return self.bytes_format(id, left, right);
                }
                if let Some(ty) = self.any_operation(id, op, left, right) {
                    return ty;
                }
                if let Some(ty) = self.flag_operation(id, op, (l, right, r)) {
                    return ty;
                }
                let names = [Side::Left, Side::Right].map(|side| Sym::binary(op, side));
                let (l, r) = self.plain_unions([left, right], names).unwrap_or((l, r));
                if let Some(ty) = self.split_operation(id, op, left, right) {
                    return ty;
                }
                let (l, r) = match self.stands_or_acts(l) || self.stands_or_acts(r) {
                    true => {
                        let sides = self.plain_sides([left, right], names);
                        // Only what became plain is what the class doesn't do itself.
                        for (before, after) in [(l, sides.0), (r, sides.1)] {
                            let name = Sym::binary(op, Side::Left);
                            if before != after && self.makes_own(before, name, op.symbol(), self.tree.span(id)) {
                                return Ty::Unknown;
                            }
                        }
                        sides
                    }
                    false => {
                        for (side, ty) in [(Side::Left, l), (Side::Right, r)] {
                            if self.makes_own(ty, Sym::binary(op, side), op.symbol(), self.tree.span(id)) {
                                return Ty::Unknown;
                            }
                        }
                        (l, r)
                    }
                };
                // Its own methods come before those of a tuple.
                let has_plain = |ty: Ty| self.is_named_tuple(ty) || self.stands_or_acts(ty);
                let is_own = has_plain(l) || has_plain(r);
                if is_own && let Some(ty) = self.special_operation(id, op, l, r) {
                    return ty;
                }
                let has_own = |ty: Ty| self.out.known.special(ty, Sym::binary(op, Side::Left)).is_some();
                let (l, r) = match (l, r) {
                    _ if is_own && has_own(l) => (l, r),
                    // A complex number takes any number on its other side.
                    _ if self.out.known.is_complex(r) && self.out.known.is_union(l) => (l, r),
                    _ if self.stands_or_acts(l) || self.stands_or_acts(r) => {
                        let sides = [(left, l), (right, r)];
                        let [l, r] = sides.map(|(id, ty)| if self.is_named_tuple(ty) { self.plain(id) } else { ty });
                        (l, r)
                    }
                    (Ty::Class(_), _) | (_, Ty::Class(_)) => {
                        let sides = (self.plain(left), self.plain(right));
                        let is_repeated = |ty: Ty| {
                            ty == Ty::Str
                                || self.out.known.is_tuple(ty)
                                || self.out.known.kind(ty).is_some_and(Kind::is_sequence)
                        };
                        match (op, is_repeated(sides.0), is_repeated(sides.1)) {
                            (BinaryOp::Mul, true, false) => (sides.0, self.whole(right)),
                            (BinaryOp::Mul, false, true) => (self.whole(left), sides.1),
                            _ => sides,
                        }
                    }
                    types => types,
                };
                if self.clues.is_some() {
                    self.hint_both(left, right, Some(op));
                }
                if l.is_number() && r.is_number() {
                    return self.arithmetic(op, (l, self.tree.span(left)), (r, self.tree.span(right)), right);
                }
                if let Some(ty) = self.special_operation(id, op, l, r) {
                    return ty;
                }
                let (l, r) = (self.presumed(left, l), self.presumed(right, r));
                if l == Ty::Str || r == Ty::Str {
                    return self.text_operation(id, op, (l, left), (r, right));
                }
                self.operation(self.tree.expr_spans[index], op, (l, left), (r, right), right)
            }
            Expr::And(items) => self.logic(id, items, false),
            Expr::Or(items) => self.logic(id, items, true),
            Expr::Compare(op, left, right) if self.compares_classes(op, left, right) => Ty::Bool,
            Expr::Compare(op, left, right) => {
                self.value(left);
                if let Some(owner) = self.owner_of(right) {
                    return self.by_name(id, What::Has, How::Own, &[owner, left]).unwrap_or(Ty::Unknown);
                }
                if self.finds_other_in(id, op, left, right) {
                    return Ty::Unknown;
                }
                let found = match op {
                    CompareOp::In | CompareOp::NotIn => {
                        let can = |checker: &Self, ty: Ty| checker.can_look_into(ty);
                        self.split(id, Act::Compare(op, true), right, &[left, right], can)
                    }
                    CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge => {
                        self.value(right);
                        self.plain_unions([left, right], [Sym::comparison(op), Sym::comparison(op.turned())]);
                        self.split_order(id, op, left, right)
                    }
                    _ => None,
                };
                if let Some(ty) = found {
                    return ty;
                }
                if matches!(op, CompareOp::In | CompareOp::NotIn) && self.look_through(id, op, left, right) {
                    return Ty::Bool;
                }
                if self.is_in_flag(id, op, left, right) {
                    return Ty::Bool;
                }
                self.compare(op, left, right);
                Ty::Bool
            }
            Expr::Chain(links) => {
                let links = &self.tree.links[links.range()];
                self.value(links[0].1);
                // A value in the middle is compared twice, so it can't be both.
                if links[1..].iter().any(|link| link.0 != CompareOp::Is && link.0 != CompareOp::IsNot) {
                    links.iter().for_each(|link| _ = self.plain(link.1));
                }
                for pair in links.windows(2) {
                    self.compare(pair[1].0, pair[0].1, pair[1].1);
                }
                Ty::Bool
            }
            Expr::IfElse { test, then, other } => {
                self.test(test);
                if let Some(only) = self.only_side(id) {
                    return self.value(only);
                }
                let types = [self.value(then), self.value(other)];
                self.or_nothing(then, types[1]);
                self.or_nothing(other, types[0]);
                let items = [then, other].map(|side| (side, self.out.types[side.index()]));
                self.gather(&items, "both results must have the same type")
            }
            Expr::Call { callee, args } => {
                if callee.builtin().is_none() && self.has_fleeting && self.member(id).is_none() {
                    self.forget_fleeting();
                }
                self.call(id, callee, args)
            }
            Expr::Apply(args) => {
                self.forget_fleeting();
                let args = &self.tree.args[args.range()];
                let callee = args[0].value;
                self.value(callee);
                self.close_applied(callee, &args[1..]);
                let ty = self.settle(callee);
                self.call_value(id, ty, &args[1..], self.tree.span(callee))
            }
            Expr::Closure { function, defaults } => self.closure(id, function, defaults),
            Expr::Skip(_) => unreachable!("the walk goes past it"),
            Expr::Method { name, args } => {
                self.forget_fleeting();
                self.method(id, name, args)
            }
            Expr::Attribute { object, name } => self.attribute(id, object, name),
            Expr::Item { object, .. } if self.is_match(object) => {
                self.lessons.groups.push(id);
                self.lessons.is_new = true;
                Ty::Unknown
            }
            Expr::Item { object, index } if self.asks_library(object) => self.any_item(id, object, index),
            Expr::Item { object, index } if let Some(owner) = self.owner_of(object) => {
                self.by_name(id, What::Get, How::Own, &[owner, index]).unwrap_or(Ty::Unknown)
            }
            Expr::Item { object, .. }
                if let Some(ty) = self.finds_member(id, Some(object), self.out.types[object.index()]) =>
            {
                ty
            }
            Expr::Item { object, index } => {
                if let Some(ty) = self.split(id, Act::Item, object, &[object, index], Checker::can_give_items) {
                    return ty;
                }
                let declared = self.item(object, index);
                let now = self.narrowed(id, declared);
                // What one of several tuples has at a place has a type that only exists here.
                if now != declared && matches!(self.out.known.sure(self.out.types[object.index()]), Ty::Union(_)) {
                    self.out.of_a_kind.insert(id, declared);
                }
                now
            }
            Expr::List(items) => self.list(items),
            Expr::Dict(items) => self.dict(items),
            Expr::Set(items) => self.set_display(items),
            Expr::Tuple(List { len: 0, .. }) => Ty::Empty(Kind::Tuple),
            Expr::Tuple(items) => self.tuple(items),
            Expr::Pause { how, value } => self.pause(id, how, value),
            // What takes it looks at what is inside.
            Expr::Spread(items) => {
                self.plain_tuple(items);
                Ty::Mixed
            }
            Expr::Part { of, index, count } => self.part(id, of, index, count),
            Expr::PartOfMany { of, index, least } => match self.parts_of(of, least) {
                Ok(parts) if index < 0 => parts[(parts.len() as i16 + index) as usize],
                Ok(parts) => parts[index as usize],
                Err(item) => item,
            },
            Expr::OtherParts { of, before, after } => match self.parts_of(of, before + after) {
                Ok(parts) => {
                    let mine = &parts[before as usize..parts.len() - after as usize];
                    match mine {
                        [] => Ty::Empty(Kind::List),
                        [first, others @ ..] if others.iter().all(|ty| ty == first) => self.out.known.list_of(*first),
                        _ => {
                            let title = "the parts in a list must have the same type";
                            let kinds: Vec<String> = mine.iter().map(|&ty| self.out.known.name(ty)).collect();
                            let label = format!("these would be {}", kinds.join(", "));
                            self.report(Diagnostic::new("E0201", title, self.tree.span(id), label));
                            Ty::Unknown
                        }
                    }
                }
                Err(item) => self.out.known.list_of(item),
            },
            Expr::Each { target, items } => self.each(id, target, items),
            Expr::Bind { target, value } => self.bind(id, target, value),
            Expr::Comprehension { gives, test, item, .. } => self.comprehension(id, gives, test, item),
            Expr::Slice(bounds) => {
                for bound in &self.tree.items[bounds.range()] {
                    if self.has_any(*bound) {
                        self.need(*bound, Need::Bound);
                    }
                    self.value(*bound);
                    let ty = self.whole(*bound);
                    let known = &self.out.known;
                    let is_whole = known
                        .choices(known.sure(ty))
                        .iter()
                        .all(|ty| matches!(ty, Ty::None | Ty::Int | Ty::Bool | Ty::Unknown));
                    if !is_whole {
                        let title =
                            format!("a slice needs whole numbers, not {}", self.a(self.out.types[bound.index()]));
                        self.report(Diagnostic::new("E0203", title, self.tree.span(*bound), ""));
                    }
                }
                Ty::Slice
            }
        }
    }

    /// The type of an expression that must be something that a variable can hold.
    #[inline]
    pub(crate) fn value(&mut self, id: ExprId) -> Ty {
        match self.out.types[id.index()] {
            // This is news for the parameter or the function that it goes to.
            each @ Ty::Each(_) if self.clues.is_some() => {
                let range = self.out.known.range.filter(|_| self.is_range(id));
                self.out.types[id.index()] = range.map_or(each, Ty::Class);
                self.out.types[id.index()]
            }
            // For `isinstance`, all classes of `(Dog, Cat)` are looked at in one go.
            Ty::Type(_) | Ty::BuiltIn(_) | Ty::Mixed if let Expr::Tuple(classes) = self.tree[id] => {
                let parts = self.tree.items[classes.range()].iter().map(|&class| self.value(class)).collect();
                self.out.types[id.index()] = self.out.known.tuple_of(parts);
                self.out.types[id.index()]
            }
            Ty::Type(class) if self.can_be_picked(class) || self.is_past_hooks() => {
                self.out.types[id.index()] = Ty::ClassOf(class);
                Ty::ClassOf(class)
            }
            Ty::Super(class) if self.lessons.plain_supers.contains(&id) => self.stands_as_base(id, class),
            ty @ (Ty::Mixed | Ty::Each(_) | Ty::Type(_) | Ty::BuiltIn(_) | Ty::Super(_)) => self.not_a_value(id, ty),
            ty => ty,
        }
    }

    /// The number or the text that a member of an `IntEnum` or a `StrEnum` is, or the tuple that a
    /// `NamedTuple` is, which is what operators and the like use. Everything else stays what it is.
    pub(crate) fn plain(&mut self, id: ExprId) -> Ty {
        self.plain_for(id, &[])
    }

    /// The same for something that Python asks a method with one of these names for. A class with a
    /// built-in type as its base can have its own.
    pub(crate) fn plain_for(&mut self, id: ExprId, names: &[Sym]) -> Ty {
        let ty = self.out.types[id.index()];
        if self.has_own(ty, names) {
            return ty;
        }
        if self.is_attributes(ty) {
            return self.dict_or_like(id);
        }
        let plain = self.plain_type(ty);
        if let Ty::Union(_) = ty {
            let plain = if plain == ty { self.plain_numbers(ty, names) } else { Some(plain) };
            return plain.map_or(ty, |plain| self.all_plain(id, ty, plain));
        }
        if let Ty::Class(class) = ty
            && plain != ty
        {
            // The type of a tuple isn't known yet if one of its parts has none.
            let has_plain = self.is_named_tuple(ty) || self.out.known.based(class).is_some();
            let method = if has_plain { Sym::AS_PLAIN } else { Sym::VALUE };
            self.plain_by(id, class, method, plain);
        }
        plain
    }

    /// The method that gives the number or the text that an object is.
    pub(crate) fn plain_method(&self, class: u16) -> Option<u32> {
        let is_member = self.tree.classes[class as usize].is_enum();
        let name = if is_member { Sym::VALUE } else { Sym::AS_PLAIN };
        self.out.known.classes[class as usize].method(name)
    }

    /// What a function of the library gets for a member if it wants a number or a text.
    pub(crate) fn plain_argument(&mut self, param: &Param, value: ExprId, wanted: Ty) -> Ty {
        let found = self.out.types[value.index()];
        if self.becomes_plain(param, found, wanted) { self.plain_or_none(value) } else { found }
    }

    pub(crate) fn becomes_plain(&self, param: &Param, found: Ty, wanted: Ty) -> bool {
        let known = &self.out.known;
        let Ty::Class(_) = known.sure(found) else { return false };
        let plain = self.plain_type(known.sure(found));
        matches!(plain, Ty::Int | Ty::Str)
            && !known.fits(found, wanted)
            && known.fits(plain, wanted)
            && self.is_kept_plain(param)
    }

    /// The same for a member that can also be `None`, which stays `None`.
    pub(crate) fn plain_or_none(&mut self, id: ExprId) -> Ty {
        let ty = self.out.types[id.index()];
        let sure = self.out.known.sure(ty);
        let plain = self.plain_type(sure);
        if let Ty::Union(_) = sure {
            return if ty == sure { self.plain(id) } else { ty };
        }
        let Ty::Class(class) = sure else { return ty };
        if ty == sure || plain == sure && !self.is_attributes(sure) {
            return self.plain(id);
        }
        let plain = self.out.known.maybe(plain);
        let has_plain = self.is_named_tuple(sure) || self.is_based(sure);
        let method = if has_plain { Sym::AS_PLAIN } else { Sym::VALUE };
        self.plain_by(id, class, method, plain);
        plain
    }

    /// Notes that a member stands for what this method of its class returns.
    pub(crate) fn plain_by(&mut self, id: ExprId, class: u16, method: Sym, ty: Ty) {
        let method = self.out.known.classes[class as usize].method(method);
        let method = method.expect("the parser adds it to those");
        self.note_call(id, method);
        self.out.plain.insert(id, (Plain::By(method), self.out.types[id.index()]));
        self.out.types[id.index()] = ty;
    }

    /// The same in the library's functions for an `Any`, once a test said which built-in types it
    /// can have. So they don't have to think of enums. Without a test, it can still be `None`.
    fn plain_inside(&mut self, id: ExprId, ty: Ty) -> Ty {
        if !self.is_inside(id) || matches!(ty, Ty::Maybe(_)) || self.out.known.is_any(ty) {
            return ty;
        }
        let all = self.out.known.alternatives(ty);
        let plain: Vec<Ty> = all.iter().map(|&ty| self.plain_type(ty)).collect();
        if all == plain || plain.iter().any(|ty| matches!(ty, Ty::Class(_))) {
            return ty;
        }
        let plain = self.union_of(&plain);
        self.all_plain(id, ty, plain)
    }

    pub(crate) fn plain_type(&self, ty: Ty) -> Ty {
        if let Ty::Union(_) = ty {
            return self.common_base(ty).unwrap_or(ty);
        }
        let Ty::Class(class) = ty else { return ty };
        match self.tree.classes[class as usize].like {
            Like::Int { .. } => Ty::Int,
            Like::Text { .. } => Ty::Str,
            Like::Float => Ty::Float,
            Like::Nothing => self
                .out
                .known
                .based(class)
                .map_or(ty, |method| self.out.signatures[method as usize].returns.unwrap_or(ty)),
            Like::Dict => ty,
            Like::Tuple => {
                let method = self.out.known.classes[class as usize].method(Sym::AS_PLAIN);
                method.and_then(|method| self.out.signatures[method as usize].returns).unwrap_or(ty)
            }
        }
    }

    /// The same for what only takes a tuple apart, or goes over what an object stands for.
    pub(crate) fn plain_tuple(&mut self, id: ExprId) {
        let ty = self.out.types[id.index()];
        if self.is_based(ty) || matches!(self.plain_type(ty), Ty::Tuple(_)) {
            self.plain_for(id, &[Sym::ITER]);
        }
    }

    pub(crate) fn is_named_tuple(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Class(class) if self.tree.classes[class as usize].like == Like::Tuple)
    }

    /// The type of an expression that must be a number or a bool.
    #[inline]
    pub(crate) fn number(&mut self, id: ExprId) -> Ty {
        match self.value(id) {
            ty @ (Ty::Int | Ty::Float | Ty::Bool | Ty::Unknown) => ty,
            Ty::Class(_) if let ty @ (Ty::Int | Ty::Float) = self.plain(id) => ty,
            ty => self.not_a_number(id, ty),
        }
    }

    /// An expression that only needs to be true or false.
    #[inline]
    pub(crate) fn test(&mut self, id: ExprId) -> Ty {
        match self.out.types[id.index()] {
            Ty::Mixed => Ty::Mixed,
            Ty::Int | Ty::Float | Ty::Bool => self.out.types[id.index()],
            _ => {
                self.plain_for(id, &[Sym::BOOL, Sym::LEN]);
                let ty = self.value(id);
                self.note_truth(id, ty);
                self.settle(id)
            }
        }
    }

    #[cold]
    fn not_a_number(&mut self, id: ExprId, ty: Ty) -> Ty {
        if matches!(ty, Ty::Maybe(_)) {
            self.might_be_none(id);
            let sure = self.out.known.sure(ty);
            if self.clues.is_some() && sure.is_number() {
                return sure;
            }
        } else if !self.might_be_other(id, ty, |_, ty| ty.is_number()) {
            let title = format!("this needs a number, not {}", self.a(ty));
            let problem = Diagnostic::new("E0203", title, self.tree.span(id), "");
            self.report(match self.conversion_of_bytes(id, ty, Ty::Str) {
                Some(edits) => problem.fix("read it as text", edits),
                None => problem,
            });
        }
        self.out.types[id.index()] = Ty::Unknown;
        Ty::Unknown
    }

    #[cold]
    pub(crate) fn not_a_value(&mut self, id: ExprId, ty: Ty) -> Ty {
        if let Ty::Each(_) = ty
            && let Some(kept) = self.kept_value(id, ty)
        {
            self.out.types[id.index()] = kept;
            return kept;
        }
        if let Ty::Each(_) = ty {
            self.keep_later(id);
        }
        // Whatever is wrong is reported once.
        self.out.types[id.index()] = Ty::Unknown;
        if let (Ty::Each(_), true) = (ty, self.clues.is_some()) {
            // The way out is a list, so that is what everything after it gets.
            self.out.types[id.index()] = self.as_list(ty);
            return self.out.types[id.index()];
        }
        let what = match (ty, self.tree[id]) {
            (Ty::Mixed, Expr::And(items) | Expr::Or(items)) => {
                let items = &self.tree.items[items.range()];
                let items: Vec<_> = items.iter().map(|&i| (i, self.value(i))).collect();
                let ty = self.gather(&items, "both sides must have the same type");
                self.out.types[id.index()] = ty;
                return ty;
            }
            (Ty::Each(_), Expr::Call { callee: name, .. } | Expr::Method { name, .. }) => {
                let is_manager = |function: u32| self.tree.functions[function as usize].remarks.is_manager;
                if self.generator_calls.within(id.index()..id.index() + 1).any(|call| is_manager(call.1)) {
                    // All of these are reported at the end.
                    return Ty::Unknown;
                }
                let name = self.tree.symbols.name(name);
                let problem = Diagnostic::unsupported(&format!("keeping what `{name}` returns is"), self.tree.span(id));
                let help = format!("go over it in a loop, or make a list of it: `list({name}(...))`");
                self.report(problem.fix(help, self.listed_items(id)));
                return Ty::Unknown;
            }
            (Ty::Each(_), Expr::Comprehension { gives: Gives::Each(Way::Calls | Way::Lambda), .. }) => {
                let text = self.source.snippet(self.tree.span(id)).split('(').next().unwrap_or_default();
                let problem = Diagnostic::unsupported(&format!("keeping what `{text}` returns is"), self.tree.span(id));
                let help = format!("go over it in a loop, or make a list of it: `list({text}(...))`");
                self.report(problem.fix(help, self.listed_items(id)));
                return Ty::Unknown;
            }
            (Ty::Each(_), _) => {
                let problem = Diagnostic::unsupported("keeping a generator is", self.tree.span(id));
                self.report(problem.fix("with `[...]` instead, it is a list", self.listed_items(id)));
                return Ty::Unknown;
            }
            (Ty::BuiltIn(_) | Ty::Mixed, _) if self.typed_value(id).is_some() => {
                self.out.types[id.index()] = ty;
                self.hold(id);
                return self.out.types[id.index()];
            }
            (Ty::BuiltIn(_) | Ty::Type(_), _) => return self.callable(id, Left::Nothing),
            (Ty::Super(_), _) => "using `super()` as a value is",
            (_, Expr::Spread(_)) => "unpacking here is",
            _ => "using a module as a value is",
        };
        self.report(Diagnostic::unsupported(what, self.tree.span(id)));
        Ty::Unknown
    }

    fn logic(&mut self, id: ExprId, items: List, is_or: bool) -> Ty {
        let items = &self.tree.items[self.needed_parts(id, items, is_or).range()];
        if let [only] = *items {
            let is_mixed = self.out.types[only.index()] == Ty::Mixed;
            return if is_mixed { Ty::Mixed } else { self.value(only) };
        }
        let mut all = self.test(items[0]);
        for (index, &item) in items.iter().enumerate().skip(1) {
            // `a or b` only gives `a` if that is true, and then it isn't `None`.
            let before = if is_or && index > 0 { self.out.known.sure(all) } else { all };
            // The `[]` in `items or []` is a list of the same items.
            let found = self.out.types[item.index()];
            let is_open =
                (self.is_display(item) || matches!(found, Ty::Lambda(_))) && !self.out.known.is_complete(found);
            if is_open && (self.out.known.kind(before).is_some() || self.out.known.is_function(before)) {
                self.or_nothing(item, before);
                _ = self.adopt(item, before);
            }
            let ty = self.test(item);
            all = match (before, ty) {
                // `None or []` is what a default of `None` is good for.
                (Ty::None, ty) if is_or => ty,
                (Ty::Unknown, ty) | (ty, Ty::Unknown) if self.clues.is_some() => ty,
                (Ty::Unknown, _) | (_, Ty::Unknown) => return Ty::Unknown,
                (Ty::Mixed, _) | (_, Ty::Mixed) => Ty::Mixed,
                _ if before == ty => ty,
                _ => self.out.known.join(before, ty).unwrap_or(Ty::Mixed),
            };
        }
        all
    }

    /// To go over nothing, as in `for x in items or ()`, a list is as good as a tuple.
    fn or_nothing(&mut self, id: ExprId, other: Ty) {
        if let Expr::Tuple(List { len: 0, .. }) = self.tree[id]
            && self.out.known.kind(self.out.known.sure(other)) == Some(Kind::List)
            && (self.is_source(self.whole_choice(id)) || self.clues.is_some())
        {
            self.out.types[id.index()] = self.out.known.sure(other);
        }
    }

    /// The type for all of several values, which is a union if they have nothing in common.
    pub(crate) fn gather(&mut self, items: &[(ExprId, Ty)], title: &str) -> Ty {
        if self.clues.is_some() {
            return self.agree(items, title);
        }
        let (first, odd) = match self.shared_type_of(items) {
            Ok(ty) => return ty,
            Err(pair) => pair,
        };
        let known = &self.out.known;
        let mut types: Vec<Ty> = items.iter().map(|item| item.1).collect();
        let is_called = |&&ty: &&Ty| match ty {
            Ty::Class(class) => known.callee(class).is_some(),
            _ => matches!(ty, Ty::BuiltIn(_)) || known.is_function(ty),
        };
        if types.iter().filter(is_called).count() == types.len() {
            // Their place can say what all of them take.
            let is_open = |ty: &&Ty| matches!(ty, Ty::Lambda(_));
            let ty = types.iter().find(is_open).copied().unwrap_or(first.1);
            let problem = self.disagreement(first, odd, title);
            self.mixes.push((items[0].0, problem));
            return ty;
        }
        let mut is_open = false;
        for (ty, item) in types.iter_mut().zip(items).filter(|(ty, _)| **ty != Ty::None) {
            if !self.can_be_one_of_several(*ty) {
                (*ty, is_open) = (self.out.known.settled(*ty), true);
            }
            // What a `lambda` takes is up to its place too.
            let is_up_to_place = |ty: Ty| self.out.known.has_lambda(ty) || self.has_class_in(item.0);
            if !self.can_be_one_of_several(*ty) && !is_up_to_place(*ty) {
                return self.disagree(first, odd, title);
            }
        }
        if is_open {
            // Its place can still say what is in `[]`.
            let problem = self.disagreement(first, odd, title);
            for (item, &ty) in items.iter().zip(&types) {
                _ = self.adopt(item.0, ty);
            }
            self.mixes.push((items[0].0, problem));
        }
        // Somebody who wants an `int | float` says so. Everybody else wants a `float`.
        let known = &self.out.known;
        let both = |ty: &Ty| [Ty::Int, Ty::Float].iter().all(|number| known.choices(known.sure(*ty)).contains(number));
        if types.iter().any(both) {
            return self.union_of(&types);
        }
        let numbers: Vec<_> = items.iter().filter(|item| item.1.is_number()).collect();
        let mixed = numbers.iter().find(|item| item.1 != numbers[0].1).map(|&&item| (*numbers[0], item));
        let is_close = |one: (ExprId, Ty), other: (ExprId, Ty)| self.conversion(one.0, one.1, other.1).is_some();
        let mixed = mixed.or((is_close(first, odd) || is_close(odd, first)).then_some((first, odd)));
        if let Some((first, odd)) = mixed {
            let problem = self.disagreement(first, odd, title);
            self.mixes.push((items[0].0, problem));
        }
        self.union_of(&types)
    }

    pub(crate) fn can_be_one_of_several(&self, ty: Ty) -> bool {
        self.out.known.is_complete(ty)
    }

    /// Reports values of different types that no place asked for. Returns the type to go on with.
    pub(crate) fn unmix(&mut self, ty: Ty) -> Ty {
        if self.mixes.is_empty() {
            return ty;
        }
        let mixes = std::mem::take(&mut self.mixes);
        if self.source.example_at(mixes[0].1.main.span.lo).is_some() {
            // Nobody writes types into the examples of a docstring, so there they can be anything.
            return ty;
        }
        mixes.into_iter().for_each(|(_, problem)| self.report(problem));
        Ty::Unknown
    }

    /// Values of different types are fine next to another value that has a type for all of them.
    fn settle_mixes(&mut self, items: &[(ExprId, Ty)], ty: Ty) {
        if !self.mixes.is_empty() && !items.iter().all(|item| self.is_display(item.0)) {
            items.iter().for_each(|item| _ = self.adopt(item.0, ty));
        }
    }

    /// Requires several values to share one type.
    pub(crate) fn agree(&mut self, items: &[(ExprId, Ty)], title: &str) -> Ty {
        if self.clues.is_some() {
            return self.agree_untyped(items);
        }
        self.shared_type_of(items).unwrap_or_else(|(first, odd)| self.disagree(first, odd, title))
    }

    /// The one type that several values have, or two of them that have nothing in common.
    fn shared_type_of(&mut self, items: &[(ExprId, Ty)]) -> Result<Ty, Pair> {
        let (first, wanted) = items[0];
        if items.iter().any(|i| i.1 == Ty::Unknown) {
            // What is wrong is reported already, and that is also why a `lambda` has no type.
            for (id, _) in items.iter().filter(|item| matches!(item.1, Ty::Lambda(_))) {
                self.out.types[id.index()] = Ty::Unknown;
            }
            return Ok(Ty::Unknown);
        }
        if items.iter().all(|i| i.1 == wanted) {
            self.settle_mixes(items, wanted);
            return Ok(wanted);
        }
        let mut all = wanted;
        for &(odd, found) in &items[1..] {
            all = match self.out.known.join(all, found) {
                Some(both) => both,
                // `{Dog()}` can be a `set[Animal]` as long as nobody else has it.
                None if self.adopt(odd, all).is_none() => all,
                None if items.len() == 2 && self.adopt(first, found).is_none() => found,
                None => return Err(((first, all), (odd, found))),
            };
        }
        if let Ty::Lambda(_) = all {
            // Their place says what they are.
            return Ok(all);
        }
        for &(item, _) in items {
            if let Some((odd, wanted)) = self.adopt(item, all) {
                return Err(((first, wanted), (odd, self.out.types[odd.index()])));
            }
        }
        Ok(all)
    }

    #[cold]
    fn disagree(&mut self, first: (ExprId, Ty), odd: (ExprId, Ty), title: &str) -> Ty {
        let problem = self.disagreement(first, odd, title);
        self.report(problem);
        Ty::Unknown
    }

    fn disagreement(&self, (first, wanted): (ExprId, Ty), (odd, found): (ExprId, Ty), title: &str) -> Diagnostic {
        let problem = Diagnostic::new("E0201", title, self.tree.span(odd), format!("this is {}", self.a(found)))
            .also(self.tree.span(first), format!("this is {}", self.a(wanted)));
        // Turning an `int` into a `float`, or a `bool` into an `int`, loses nothing.
        let (at, from, to) = match (wanted, found) {
            (Ty::Int, Ty::Float) | (Ty::Bool, Ty::Int | Ty::Float) => (first, wanted, found),
            _ => (odd, found, wanted),
        };
        match self.conversion(at, from, to).or_else(|| self.conversion_of_bytes(at, from, to)) {
            Some(edits) => problem.fix(format!("make both {}", self.a(to)), edits),
            None => {
                let (from, to) = if let Ty::Dict(_) = from { (to, from) } else { (from, to) };
                self.way_out(problem, from, to)
            }
        }
    }

    pub(crate) fn is_display(&self, id: ExprId) -> bool {
        matches!(
            self.tree[id],
            Expr::List(_) | Expr::Set(_) | Expr::Tuple(_) | Expr::Dict(_) | Expr::Comprehension { .. }
        )
    }

    /// The place of a value says what is still open in it: `deque()`, or `[deque(), deque()]`.
    /// Returns the part that doesn't fit, and the type that it should have.
    pub(crate) fn fill_open(&mut self, id: ExprId, wanted: Ty) -> Option<(ExprId, Ty)> {
        self.close(id, wanted);
        let mut odd = None;
        for (part, ty) in self.open_parts(id, wanted)? {
            let other = self.adopt(part, ty);
            odd = odd.or(other);
        }
        if odd.is_none() {
            self.out.types[id.index()] = self.out.known.sure(wanted);
        }
        odd
    }

    /// `queues: list[deque[str]] = [deque() for _ in range(3)]`: what is in a list whose type is
    /// only open because of a call in it, with the types that its place wants.
    fn open_parts(&mut self, id: ExprId, wanted: Ty) -> Option<Vec<(ExprId, Ty)>> {
        let tree = self.tree;
        let is_inside = |call: ExprId| (tree.first_of(id)..id.index()).contains(&call.index());
        if self.out.types[id.index()] != Ty::Unknown || !self.open.iter().any(|open| is_inside(open.id)) {
            return None;
        }
        let known = &self.out.known;
        let sure = known.sure(wanted);
        let of_kind = |kind| known.item(sure).filter(|_| known.kind(sure) == Some(kind));
        let all = |items: List, ty: Ty| tree.items[items.range()].iter().map(|&item| (item, ty)).collect();
        Some(match tree[id] {
            Expr::List(items) => all(items, of_kind(Kind::List)?),
            Expr::Set(items) => all(items, of_kind(Kind::Set)?),
            Expr::Comprehension { gives: Gives::List, item, .. } => vec![(item, of_kind(Kind::List)?)],
            Expr::Comprehension { gives: Gives::Set, item, .. } => vec![(item, of_kind(Kind::Set)?)],
            Expr::Comprehension { gives: Gives::Dict, item, .. } => {
                let (key, value) = known.entry(sure)?;
                vec![(item, self.out.known.tuple_of(vec![key, value]))]
            }
            Expr::Comprehension { gives: Gives::Inner, item, .. } => vec![(item, wanted)],
            Expr::Dict(items) => {
                let (key, value) = known.entry(sure)?;
                let entry = |entry: &[ExprId]| match tree[entry[0]] {
                    Expr::Spread(inner) => vec![(inner, sure)],
                    _ => vec![(entry[0], key), (entry[1], value)],
                };
                tree.items[items.range()].chunks(2).flat_map(entry).collect()
            }
            Expr::Tuple(items) => {
                let parts = known.parts(sure).filter(|parts| parts.len() == items.len as usize)?;
                tree.items[items.range()].iter().copied().zip(parts.iter().copied()).collect()
            }
            _ => return None,
        })
    }

    /// Gives an expression the type that its place has, where that only decides what was
    /// open: `[]` can become a list of anything, and `None` fits wherever it is allowed.
    /// Returns the part that doesn't fit, and the type that it should have.
    pub(crate) fn adopt(&mut self, id: ExprId, wanted: Ty) -> Option<(ExprId, Ty)> {
        if let Some(name) = self.out.known.anything(wanted) {
            let odd = if self.open.is_empty() { None } else { self.fill_open(id, wanted) };
            return odd.or_else(|| self.adopt_as_anything(id, wanted, name));
        }
        if self.adopt_held(id, wanted) {
            return None;
        }
        if self.out.known.anything(self.out.types[id.index()]) == Some(Sym::ANY) {
            // `xs: list[int] = json.loads(text)` can read a list of numbers right away.
            let is_call = matches!(self.tree[id], Expr::Call { .. } | Expr::Method { .. });
            if self.lessons.instances.early.contains(&id) {
                return None;
            }
            if !is_call || !self.learn_for_call(id, wanted) {
                self.adopt_any(id, wanted);
            }
            return None;
        }
        if let Expr::Dict(items) = self.tree[id]
            && let Some(record) = self.record_for(items, wanted)
        {
            return self.adopt_record(id, items, record);
        }
        if !self.open.is_empty()
            && let Some(odd) = self.fill_open(id, wanted)
        {
            return Some(odd);
        }
        let found = self.out.types[id.index()];
        if let Ty::Lambda(_) = found {
            let fits = self.adopt_lambda(id, wanted) || wanted == Ty::Unknown;
            let found = self.out.types[id.index()];
            let is_open = matches!(found, Ty::Lambda(_));
            return (!fits || !is_open && !self.out.known.fits(found, wanted)).then_some((id, wanted));
        }
        if self.clues.is_some() {
            self.note_wanted(id, wanted);
        } else if self.opens_function(found, wanted) {
            return None;
        }
        if let (Ty::ClassOf(class), Expr::Name(_)) = (found, self.tree[id])
            && self.out.known.is_function(self.out.known.sure(wanted))
        {
            // Where a function goes, a class is the function that makes its objects.
            self.out.types[id.index()] = Ty::Type(class);
            if self.callable(id, Left::Nothing) == Ty::Unknown {
                self.out.types[id.index()] = Ty::Unknown;
                return None;
            }
            return self.adopt(id, wanted);
        }
        let sure = self.out.known.sure(wanted);
        let mut has_mixes = false;
        if !self.mixes.is_empty() {
            // Its place says what is wanted.
            let (tree, whole) = (self.tree, self.tree.span(id));
            let is_all = found == wanted || found == sure;
            let is_inside = |mix: ExprId| whole.lo <= tree.span(mix).lo && tree.span(mix).hi <= whole.hi;
            let count = self.mixes.len();
            self.mixes.retain(|mix| mix.0 != id && !(is_all && is_inside(mix.0)));
            // The type of some different functions is the one of the first.
            has_mixes = is_all && self.mixes.len() < count && self.is_display(id);
        }
        if has_mixes {
            // Every item has to fit by itself.
        } else if found == wanted || found == sure || found == Ty::Unknown || wanted == Ty::Unknown {
            return None;
        }
        if (found == Ty::None || matches!(self.tree[id], Expr::NoneValue)) && sure != wanted {
            self.out.types[id.index()] = wanted;
            return None;
        }
        if self.stands_for(id, wanted) || self.stands_in(id, wanted) {
            return None;
        }
        let tree = self.tree;
        if let Expr::Call { callee, .. } = tree[id]
            && let Some(Builtin::List | Builtin::Set | Builtin::Tuple) = callee.builtin()
            && self.out.known.kind(found).is_some()
            && self.out.known.kind(found) == self.out.known.kind(sure)
            && self.out.known.item(found) == Some(Ty::None)
            && let Some(Ty::Maybe(_)) = self.out.known.item(sure)
        {
            // A new list of what is always `None` can hold other things too.
            self.out.types[id.index()] = sure;
            return None;
        }
        if let Expr::Call { .. } | Expr::Method { .. } = tree[id]
            && !self.out.known.fits(found, wanted)
            && self.learn_for_call(id, sure)
        {
            return None;
        }
        if let (Expr::IfElse { then: one, other, .. }, _) = (tree[id], sure) {
            let odd = self.adopt(one, wanted).or_else(|| self.adopt(other, wanted));
            if odd.is_none() {
                self.out.types[id.index()] = wanted;
            }
            return odd;
        }
        if let Ty::Union(_) = sure {
            if self.out.known.fits(found, wanted) && !self.is_display(id) {
                return None;
            }
            let found = match (self.tree[id], self.out.known.kind(found)) {
                (Expr::List(List { len: 0, .. }) | Expr::Dict(List { len: 0, .. }), Some(kind)) => Ty::Empty(kind),
                _ => found,
            };
            let Some(choice) = self.out.known.choice(sure, found) else { return Some((id, wanted)) };
            if choice == found {
                return None;
            }
            // The one that it has to be says which part of it is wrong.
            let known = &self.out.known;
            let is_same = |&&ty: &&Ty| known.kind(ty).is_some() && known.kind(ty) == known.kind(found);
            let is_only = known.choices(sure).iter().filter(is_same).count() == 1;
            return self.adopt(id, choice).map(|odd| if is_only { odd } else { (id, wanted) });
        }
        if let (Expr::Spread(items), Some(Kind::Dict)) = (tree[id], self.out.known.kind(sure)) {
            return self.adopt(items, sure);
        }
        // A list can't become a set, even if both are empty.
        let kind = if self.out.known.is_tuple(found) { Some(Kind::Tuple) } else { self.out.known.kind(found) };
        let is_same = kind == self.out.known.kind(sure);
        let item = self.out.known.item(sure).filter(|_| is_same);
        let odd = match (tree[id], item) {
            (Expr::Tuple(List { len: 0, .. }), Some(_)) => None,
            (Expr::Tuple(items), Some(item)) => tree.items[items.range()].iter().find_map(|&i| self.adopt(i, item)),
            (Expr::List(items), Some(item)) => tree.items[items.range()].iter().find_map(|&i| self.adopt(i, item)),
            (Expr::Set(items), Some(item)) => tree.items[items.range()].iter().find_map(|&i| self.adopt(i, item)),
            (Expr::Dict(items), Some(_)) if let Some((key, value)) = self.out.known.entry(sure) => {
                let items = &tree.items[items.range()];
                items.chunks(2).find_map(|e| match tree[e[0]] {
                    Expr::Spread(inner) => self.adopt(inner, sure),
                    _ => self.adopt(e[0], key).or_else(|| self.adopt(e[1], value)),
                })
            }
            (Expr::Comprehension { gives: Gives::Dict, item: pair, .. }, Some(_))
                if let Some((key, value)) = self.out.known.entry(sure) =>
            {
                let pair_type = self.out.known.tuple_of(vec![key, value]);
                self.adopt(pair, pair_type)
            }
            (Expr::Tuple(_) | Expr::Binary(BinaryOp::Add, ..), _) if let Some(shares) = self.shares(id, sure) => {
                shares.into_iter().find_map(|(part, ty)| self.adopt(part, ty))
            }
            (
                Expr::Comprehension { gives: Gives::List | Gives::Parts(..) | Gives::Set, item: value, .. },
                Some(item),
            ) => self.adopt(value, item),
            (Expr::Comprehension { gives: Gives::Inner, item: value, .. }, _) => self.adopt(value, wanted),
            // `list(...)` of it decides what its items are.
            (Expr::Comprehension { gives: Gives::Each(_), item: value, .. }, _)
                if !self.out.known.is_complete(found)
                    && let Some(item) = self.out.known.item(sure) =>
            {
                let odd = self.adopt(value, item);
                if odd.is_none() {
                    self.out.types[id.index()] = self.out.known.each_of(item);
                }
                return odd;
            }
            (Expr::Binary(BinaryOp::Mul, left, right), Some(_)) => {
                let list = if self.out.types[left.index()].is_number() { right } else { left };
                self.adopt(list, sure)
            }
            (Expr::Binary(op, left, right), Some(_)) if op == BinaryOp::Add || !kind.is_some_and(Kind::is_sequence) => {
                // What a new list is made of can be narrower.
                let is_read = |found: Ty| op == BinaryOp::Add && self.can_be_part(found, sure);
                let sides = [left, right].map(|side| (side, is_read(self.out.types[side.index()])));
                sides.into_iter().find_map(|(side, is_read)| if is_read { None } else { self.adopt(side, sure) })
            }
            (Expr::Item { index, .. }, Some(_)) if self.out.is_slice(tree, index) && self.can_be_part(found, sure) => {
                None
            }
            (Expr::Call { callee, .. }, Some(_)) if self.makes_copy(callee) && self.can_be_part(found, sure) => None,
            (Expr::Call { args, .. }, Some(_)) if matches!(found, Ty::Empty(_)) && args.len == 0 => {
                if self.out.known.kind(sure) != self.out.known.kind(found) {
                    return Some((id, wanted));
                }
                None
            }
            // `dict([])` and the like take what they are made of, which is new here too.
            (Expr::Call { callee, args }, Some(_))
                if args.len == 1
                    && matches!(
                        callee.builtin(),
                        Some(Builtin::List | Builtin::Set | Builtin::Dict | Builtin::Tuple)
                    )
                    && (!self.out.known.is_complete(found) || self.is_display(tree.args[args.range()][0].value)) =>
            {
                let item = self.out.known.item_to_make(sure);
                let list = self.out.known.list_of(item);
                self.adopt(tree.args[args.range()][0].value, list).map(|_| (id, wanted))
            }
            // A value that is there already keeps its type, and is converted later.
            _ if self.out.known.fits(found, wanted) => return None,
            (Expr::Name(name), _) if self.can_be_converted(name, found, sure) => {
                self.callable(id, Left::Nothing);
                return self.adopt(id, wanted);
            }
            _ if self.out.known.has_lambda(found) || self.out.known.has_lambda(wanted) => {
                return (!self.learn_from_place(found, wanted)).then_some((id, wanted));
            }
            _ => return Some((id, wanted)),
        };
        if odd.is_none() {
            self.out.types[id.index()] = sure;
        }
        odd
    }

    /// What `(a, *more)` and `one + other` are made of, each with its share of the tuple that the
    /// whole should be.
    fn shares(&mut self, id: ExprId, wanted: Ty) -> Option<Vec<(ExprId, Ty)>> {
        let tree = self.tree;
        let all: Vec<(ExprId, bool)> = match tree[id] {
            Expr::Tuple(items) => {
                let of_item =
                    |&item: &ExprId| if let Expr::Spread(more) = tree[item] { (more, true) } else { (item, false) };
                tree.items[items.range()].iter().map(of_item).collect()
            }
            Expr::Binary(_, left, right) => vec![(left, true), (right, true)],
            _ => return None,
        };
        let known = &mut self.out.known;
        let mut parts = known.parts(wanted)?.to_vec();
        let mut shares = vec![];
        for (part, is_several) in all {
            let count = match self.out.types[part.index()] {
                Ty::Empty(Kind::Tuple) if is_several => continue,
                ty if is_several => known.parts(ty)?.len(),
                _ => 1,
            };
            if count > parts.len() {
                return None;
            }
            let share: Vec<Ty> = parts.drain(..count).collect();
            shares.push((part, if is_several { known.tuple_of(share) } else { share[0] }));
        }
        parts.is_empty().then_some(shares)
    }

    /// Whether a call makes a new list or set of what it gets.
    fn makes_copy(&self, callee: Sym) -> bool {
        let is_own = matches!(self.locals.resolve(&self.out.scope, callee), Use::Builtin(_));
        is_own && matches!(callee.builtin(), Some(Builtin::List | Builtin::Set | Builtin::Sorted))
    }

    /// Whether something new of the type `whole` can have all that is in one of the type `part`.
    /// A `list[Dog]` that others have can't be a `list[Animal]`, but its items can go into one.
    pub(crate) fn can_be_part(&self, part: Ty, whole: Ty) -> bool {
        let known = &self.out.known;
        let (Some(item), Some(wanted)) = (known.item(part), known.item(whole)) else { return false };
        self.clues.is_none()
            && part != whole
            && matches!(known.kind(part), Some(Kind::List | Kind::Set))
            && known.kind(part) == known.kind(whole)
            // These look the same in memory.
            && matches!((item, wanted), (Ty::Class(_), Ty::Class(_)))
            && !known.is_function(item)
            && known.fits(item, wanted)
    }

    /// Checks that a value fits its place, and explains it if it doesn't.
    pub(crate) fn fit(&mut self, id: ExprId, wanted: Ty, because: Option<(Span, &str)>) -> bool {
        let Some((odd, part)) = self.adopt(id, wanted) else { return true };
        if odd == id && self.is_meant_for(id, wanted) {
            return true;
        }
        let wanted = part;
        self.mismatch(odd, self.out.types[odd.index()], wanted, because);
        false
    }

    /// `graph = {"a": 1}` could also be a `dict[str, int | float]`. If nobody said what it is, the
    /// first place that wants something else decides, and the next look knows.
    fn is_meant_for(&mut self, id: ExprId, wanted: Ty) -> bool {
        let Expr::Name(sym) = self.tree[id] else { return false };
        let number = match self.locals.resolve(&self.out.scope, sym) {
            Use::Local(number) => number,
            Use::Global(number) if self.current.is_none() => number,
            _ => return false,
        };
        let variable = &self.variables[number as usize];
        let value = variable.value.filter(|&value| !variable.declared && self.is_display(value));
        let (Some(value), None) = (value, &self.clues) else { return false };
        let place = (self.current, sym);
        if self.lessons.either.contains_key(&place) || self.adopt(value, wanted).is_some() {
            return false;
        }
        self.lessons.either.insert(place, wanted);
        self.lessons.is_new = true;
        true
    }

    /// Whether this is the `self` of `Base.__init__(self)`, which only fills it in.
    fn is_for_base(&self, id: ExprId) -> bool {
        let before = id.index().checked_sub(1).map(|index| self.tree.exprs[index]);
        let (Some(Expr::Name(name)), Some(building), Some(current)) = (before, &self.building, self.current) else {
            return false;
        };
        let Use::Class(base) = self.out.scope.get(name) else { return false };
        let end = self.tree.functions[current as usize].exprs.1 as usize;
        let is_init = |expr: &Expr| match *expr {
            Expr::Method { name: Sym::DUNDER_INIT, args } => {
                self.tree.args[args.range()].get(1).is_some_and(|arg| arg.value == id)
            }
            _ => false,
        };
        self.base_named(building.class as u16, base).is_some() && self.tree.exprs[id.index()..end].iter().any(is_init)
    }

    /// The method of its class that an `__init__` calls on `self`. What that does with the
    /// attributes is known.
    fn called_on(&self, id: ExprId) -> Option<Sym> {
        let class = &self.out.known.classes[self.building.as_ref()?.class];
        let end = self.tree.functions[self.current? as usize].exprs.1 as usize;
        self.tree.exprs[id.index()..end].iter().find_map(|expr| match *expr {
            Expr::Method { name, args } if self.tree.args[args.start as usize].value == id => {
                matches!(class.member(name), Some(crate::Member::Method(_))).then_some(name)
            }
            _ => None,
        })
    }

    /// A name that stands for an object, or for `None`.
    fn object(&mut self, id: ExprId, ty: Ty) -> Ty {
        if self.building.is_some()
            && matches!(self.tree[id], Expr::Name(sym) if self.locals.get(sym) == Some(0))
            && !matches!(self.tree.exprs.get(id.index() + 1), Some(&Expr::Attribute { object, .. }) if object == id)
            && !self.is_for_base(id)
            && self.called_on(id).is_none()
        {
            self.let_out(self.tree.span(id));
        }
        if self.clues.is_some() {
            self.note_other(id);
        }
        self.narrowed(id, ty)
    }

    /// Reads a name as a value.
    #[inline]
    pub(crate) fn read(&mut self, name: Name) -> Ty {
        let (number, of_module) = match self.locals.resolve(&self.out.scope, name.sym) {
            Use::Local(number) => (number, false),
            Use::Global(number) => (number, self.current.is_some()),
            Use::Builtin(builtin) => return self.out.known.built_in(builtin),
            Use::Function(function) if self.tree.functions[function as usize].generic.is_some() => {
                return self.needs_types("a function", self.tree.name_span(name));
            }
            Use::Function(function) => return self.function_as_value(name, function),
            Use::Class(class) => {
                let variable = self.out.known.classes[class as usize].variable;
                if !self.exists(variable) {
                    let title = format!("`{}` is used before it is defined", self.tree.name(name));
                    self.report(Diagnostic::new("E0303", title, self.tree.name_span(name), ""));
                }
                return Ty::Type(class);
            }
            Use::Nothing if let Some(class) = self.class_given(name.sym) => return class,
            Use::Nothing => {
                self.undefined(name);
                return Ty::Unknown;
            }
        };
        let is_set = of_module || self.flow.has(number);
        let variable = if of_module {
            self.note_read(number);
            &mut self.out.module[number as usize]
        } else {
            &mut self.variables[number as usize]
        };
        let is_set = is_set && !variable.is_deleted;
        variable.shared |= of_module;
        let first = variable.first;
        let Some(ty) = variable.ty else {
            // Nothing earlier in the file sets it, so it can't be set yet.
            if !std::mem::replace(&mut variable.reported, true) {
                let title = format!("`{}` is used before it is set", self.tree.name(name));
                let first = self.tree.name_span(Name { at: first, ..name });
                let problem = Diagnostic::new("E0301", title, self.tree.name_span(name), "");
                let problem = problem.also(first, "it is only set here");
                self.report(match of_module {
                    true => problem.help(format!("set `{}` before this function is made", self.tree.name(name))),
                    false => self.set_outside(name, problem),
                });
            }
            return Ty::Unknown;
        };
        if !is_set {
            // Python only fails if it isn't there when this line runs, so compiled code looks.
            variable.loose = Some(Ty::Unknown);
            self.out.unset.insert(name.at, (name, first));
            variable.cell.inspect(|&cell| self.out.late.insert(cell));
        }
        ty
    }

    /// Notes that the current function needs a variable of the module.
    pub(crate) fn note_read(&mut self, number: u32) {
        let seen = &mut self.seen_reads[number as usize];
        let function = self.current.map_or(0, |f| f + 1);
        if std::mem::replace(seen, function) != function {
            self.out.reads.call(number);
        }
    }

    #[cold]
    pub(crate) fn undefined(&mut self, name: Name) {
        if self.clues.is_some() {
            return;
        }
        let (text, span) = (self.tree.name(name), self.tree.name_span(name));
        if matches!(text, "exit" | "quit" | "sys.exit") {
            let problem = Diagnostic::unsupported(&format!("`{text}` inside of an expression is"), span);
            return self.report(problem.help("call it in a line of its own"));
        }
        const PARTLY: [&str; 8] = ["eval", "exec", "compile", "globals", "locals", "vars", "dir", "breakpoint"];
        if LATER.contains(&text) || PARTLY.contains(&text) {
            let problem = Diagnostic::unsupported(&format!("`{text}` is"), span);
            let help = match text {
                "getattr" | "hasattr" | "setattr" | "delattr" | "vars" | "dir" | "locals" | "breakpoint" => {
                    "it only works in a call"
                }
                "globals" => "a name that is written there works: `globals()[\"name\"]`",
                "eval" | "exec" | "compile" | "__import__" => {
                    "all code is compiled before the program starts, so it has to be written in the program"
                }
                "issubclass" => "it only works in a call with two classes",
                _ => return self.report(problem),
            };
            return self.report(problem.help(help));
        }
        let mut params = self.tree.generics.iter().flat_map(|generic| &generic.params).chain(&self.tree.type_vars);
        if params.any(|param| self.tree.name(param.name) == text) {
            let title = format!("`{text}` doesn't stand for a type here");
            let help = "it only does in a function or a class that has it as a type parameter";
            return self.report(Diagnostic::new("E0303", title, span, "").help(help));
        }
        if self.tree.only_there.contains(&name.sym) {
            return self.report(Diagnostic::unsupported(&format!("`{text}` at this place is"), span));
        }
        if self.caught.iter().any(|sym| self.tree.symbols.name(Sym(sym)) == text) {
            let title = format!("`{text}` only exists inside of its `except`");
            let problem = Diagnostic::new("E0303", title, span, "Python forgets it at the end of that block");
            return self.report(problem.help("keep what you need in another variable"));
        }
        if self.source.timed_file() == Some(self.source.file_of(span.lo)) {
            let problem = Diagnostic::new("E0303", format!("`{text}` isn't defined in this text"), span, "");
            let help = "it only sees what its setup sets or imports, such as `from __main__ import f`, and with \
                        `globals=globals()` also what this file has outside of its functions";
            return self.report(problem.help(help));
        }
        if let Some(whole) = self.behind_class(text, span) {
            let problem = Diagnostic::new("E0303", format!("`{text}` isn't defined"), span, "it belongs to a class");
            return self.report(problem.fix("only the lines right in the class see it like this", vec![(span, whole)]));
        }
        let is_shared = |sym: Sym| self.tree.shared.iter().any(|s| s.target.sym == sym);
        let variables = self.variables.iter().chain(&self.out.module).map(|v| v.sym).filter(|&v| !is_shared(v));
        let functions = self.tree.functions.iter().filter(|f| f.class.is_none()).map(|f| f.name.sym);
        let is_nested = |c: &typhon_syntax::Class| self.tree.nested.iter().any(|nested| nested.class.sym == c.name.sym);
        let written = self.tree.classes.iter().filter(|c| c.kind == ClassKind::Written && !is_nested(c));
        let classes = written.map(|c| c.name.sym);
        let known = variables.chain(functions).chain(classes).map(|s| self.tree.symbols.name(s));
        let known = known.chain(Builtin::ALL.iter().map(|b| b.name()));
        let problem = Diagnostic::new("E0303", format!("`{text}` isn't defined"), span, "");
        let problem = match self.closest(text, known) {
            Some(near) => problem.fix(format!("did you mean `{near}`?"), vec![(span, near.to_string())]),
            None => problem,
        };
        self.report(problem);
    }

    /// What leads to something in a class from here, if that is what a name without the class means.
    fn behind_class(&self, text: &str, at: Span) -> Option<String> {
        let tree = self.tree;
        let is_it = |name: Sym| tree.symbols.name(name) == text;
        let mut around = std::iter::successors(self.current, |&f| tree.functions[f as usize].inner?.outer);
        let own = around.find_map(|f| tree.functions[f as usize].class).map(|class| &tree.classes[class as usize]);
        let mut nested = tree.nested.iter().filter(|nested| is_it(nested.name));
        let in_own = nested.clone().find(|nested| own.is_some_and(|own| own.name.sym == nested.around));
        let only = nested.next().filter(|first| nested.next().is_none() && first.end <= at.lo);
        if let Some(nested) = in_own.or(only) {
            return Some(tree.name_of_class(nested.class).into_owned());
        }
        let class = own?;
        let has_it =
            tree.shared[class.shared.range()].iter().any(|shared| !shared.is_default && is_it(shared.name.sym));
        has_it.then(|| format!("{}.{text}", tree.name_of_class(class.name)))
    }

    #[cold]
    fn invert(&mut self, id: ExprId, inner: ExprId) -> Ty {
        let span = self.tree.span(id);
        let is_union = matches!(self.out.types[inner.index()], Ty::Union(_));
        self.report(if is_union {
            Diagnostic::new("E0203", "`~` only works on an `int`", span, "this can be something else")
        } else if self.out.types[inner.index()] == Ty::Bool {
            let sign = Span::new(span.lo, span.lo + 1);
            Diagnostic::new("E0203", "`~` doesn't flip a `bool`", span, "this gives -1 or -2, both true")
                .fix("use `not`", vec![(sign, "not ".into())])
        } else {
            Diagnostic::new("E0203", "`~` only works on whole numbers", span, "this is a `float`")
        });
        Ty::Unknown
    }

    #[cold]
    pub(crate) fn bits_of_float(&mut self, op: BinaryOp, left: (Ty, Span), right: (Ty, Span)) {
        let title = format!("`{}` only works on whole numbers", op.symbol());
        let (main, other) = if left.0 == Ty::Float { (left, right) } else { (right, left) };
        let problem = Diagnostic::new("E0203", title, main.1, "this is a `float`");
        self.report(if other.0 == Ty::Float {
            problem.also(other.1, "and so is this")
        } else {
            problem.also(other.1, format!("this is {}", self.a(other.0)))
        });
    }

    /// What `a op b` gives, if one of them might not be a number.
    pub(crate) fn operation(
        &mut self,
        span: Span,
        op: BinaryOp,
        (l, left): (Ty, ExprId),
        (r, right): (Ty, ExprId),
        power: ExprId,
    ) -> Ty {
        let (l, r) = (self.presumed(left, l), self.presumed(right, r));
        match (l, r) {
            (Ty::Unknown, _) | (_, Ty::Unknown) => return Ty::Unknown,
            (list @ (Ty::List(_) | Ty::Empty(Kind::List | Kind::Tuple)), Ty::Int | Ty::Bool)
            | (Ty::Int | Ty::Bool, list @ (Ty::List(_) | Ty::Empty(Kind::List | Kind::Tuple)))
                if op == BinaryOp::Mul =>
            {
                return list;
            }
            // `(0,) * 8`: the result can have any length.
            (Ty::Tuple(_), Ty::Int | Ty::Bool) | (Ty::Int | Ty::Bool, Ty::Tuple(_)) if op == BinaryOp::Mul => {
                let (tuple, ty) = if let Ty::Tuple(_) = l { (left, l) } else { (right, r) };
                return self.as_row(tuple, ty, "repeating a tuple whose parts have different types is");
            }
            // A few keys are enough to change some of a `TypedDict`.
            _ if op == BinaryOp::Or
                && self.out.known.record(l).is_some()
                && matches!(self.tree[right], Expr::Dict(_)) =>
            {
                self.fit_part(right, l);
                return l;
            }
            _ if op == BinaryOp::Or
                && self.out.known.record(r).is_some()
                && matches!(self.tree[left], Expr::Dict(_)) =>
            {
                self.fit_part(left, r);
                return r;
            }
            _ if matches!(self.out.known.kind(l), Some(Kind::Dict | Kind::Set))
                && self.out.known.kind(l) == self.out.known.kind(r)
                && (op == BinaryOp::Or || self.out.known.kind(l) == Some(Kind::Set) && op.is_of_sets()) =>
            {
                for (part, whole) in [(l, r), (r, l)] {
                    if self.can_be_part(part, whole) {
                        return if matches!(op, BinaryOp::Sub | BinaryOp::And) { l } else { whole };
                    }
                }
                return self.agree(&[(left, l), (right, r)], "both sides must have the same type");
            }
            // The left side decides what it becomes.
            _ if op == BinaryOp::Add && self.are_bytes(l, r) => return l,
            _ if op == BinaryOp::Add
                && self.out.known.kind(l) == self.out.known.kind(r)
                && self.out.known.kind(l).is_some_and(Kind::is_sequence) =>
            {
                for (part, whole) in [(l, r), (r, l)] {
                    if self.can_be_part(part, whole) {
                        return whole;
                    }
                }
                let title = "both sides need items of the same type";
                return self.agree(&[(left, l), (right, r)], title);
            }
            // One of them has any length, so what they give together does too.
            (Ty::Tuple(_), row) | (row, Ty::Tuple(_))
                if op == BinaryOp::Add && self.out.known.kind(row) == Some(Kind::Tuple) =>
            {
                let (tuple, tuple_type) = if row == l { (right, r) } else { (left, l) };
                if let Ty::Empty(_) = row {
                    return tuple_type;
                }
                self.fit(tuple, row, None);
                return row;
            }
            (Ty::Tuple(_), Ty::Tuple(_)) if op == BinaryOp::Add => {
                let known = &self.out.known;
                let both = known.parts(l).into_iter().chain(known.parts(r)).flatten().copied().collect();
                return self.out.known.tuple_of(both);
            }
            (Ty::Maybe(_), _) => self.might_be_none(left),
            (_, Ty::Maybe(_)) => self.might_be_none(right),
            _ if l.is_number() && r.is_number() => {
                return self.arithmetic(op, (l, self.tree.span(left)), (r, self.tree.span(right)), power);
            }
            _ => {
                let sides = ((l, self.tree.span(left)), (r, self.tree.span(right)));
                if !matches!(op, BinaryOp::MatMul | BinaryOp::DivMod)
                    && let Some(ty) = self.mixed_arithmetic(op, sides.0, sides.1, power)
                {
                    return ty;
                }
                if self.wrong_side(op, (l, left), (r, right)) {
                    return Ty::Unknown;
                }
                let title = format!("`{}` doesn't work on {} and {}", op.symbol(), self.a(l), self.a(r));
                self.report(Diagnostic::new("E0203", title, span, ""));
            }
        }
        Ty::Unknown
    }

    /// The type of a tuple of any length with what the parts of this one have in common.
    pub(crate) fn row_of(&mut self, tuple: Ty) -> Option<Ty> {
        let (&first, others) = self.out.known.parts(tuple)?.split_first()?;
        let others = others.to_vec();
        let item = others.into_iter().try_fold(first, |all, part| self.out.known.join(all, part))?;
        Some(self.out.known.sequence_of(item, Kind::Tuple))
    }

    /// Turns a tuple with a type for each part into one of any length. `what` says what isn't
    /// supported if that is impossible.
    pub(crate) fn as_row(&mut self, tuple: ExprId, ty: Ty, what: &str) -> Ty {
        match self.row_of(ty) {
            Some(row) => {
                self.fit(tuple, row, None);
                row
            }
            None => {
                self.report(Diagnostic::unsupported(what, self.tree.span(tuple)));
                Ty::Unknown
            }
        }
    }

    /// Reports a side of an operator that only works with some of its types.
    #[cold]
    pub(crate) fn wrong_side(&mut self, op: BinaryOp, (l, left): (Ty, ExprId), (r, right): (Ty, ExprId)) -> bool {
        let works = |known: &Types, ty: Ty, other: Ty| match ty {
            _ if other.is_number() || known.numbers_in(other).is_some() => ty.is_number(),
            Ty::Int => op == BinaryOp::Mul,
            _ => ty == other || known.kind(ty).is_some() && known.kind(ty) == known.kind(other),
        };
        self.might_be_other(left, l, |known, ty| works(known, ty, r))
            || self.might_be_other(right, r, |known, ty| works(known, ty, l))
    }

    #[inline]
    fn compare(&mut self, op: CompareOp, left: ExprId, right: ExprId) {
        let is_loop = matches!(self.out.types[right.index()], Ty::Each(_))
            && matches!(op, CompareOp::In | CompareOp::NotIn)
            && !self.is_view_of_object(right);
        let (l, r) =
            (self.out.types[left.index()], if is_loop { self.out.types[right.index()] } else { self.value(right) });
        let (l, r) = match op {
            CompareOp::In | CompareOp::NotIn if self.out.known.held.is_some() => self.holds_items(left, right),
            _ => (l, r),
        };
        if l.is_number() && r.is_number() && op as u8 <= CompareOp::Ge as u8 || self.any_comparison(op, left, right) {
            return;
        }
        if self.clues.is_some() {
            self.hint_compared(op, left, right);
        }
        let is_order = matches!(op, CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge);
        let is_equality = matches!(op, CompareOp::Eq | CompareOp::Ne);
        let (l, r) = match self.out.known.sure(l) == self.out.known.sure(r) || [l, r].contains(&Ty::None) {
            _ if is_order && (self.stands_or_acts(l) || self.stands_or_acts(r)) => {
                self.plain_sides([left, right], [Sym::comparison(op), Sym::comparison(op.turned())])
            }
            _ if is_order => (self.plain(left), self.plain(right)),
            _ if is_equality && [l, r].iter().any(|&ty| self.stands_or_acts(self.out.known.sure(ty))) => {
                self.plain_sides([left, right], [Sym::comparison(op); 2])
            }
            _ if is_equality && self.is_attributes(l) => (self.plain(left), self.plain_or_none(right)),
            false if is_equality => (self.plain_or_none(left), self.plain_or_none(right)),
            _ => (l, r),
        };
        let (l, r) = self.settle_sides([(left, l), (right, r)], &Sym::comparison_methods(op));
        self.compare_objects(op, (left, l), (right, r));
    }

    fn compare_objects(&mut self, op: CompareOp, (left, l): (ExprId, Ty), (right, r): (ExprId, Ty)) {
        if l == Ty::Unknown || r == Ty::Unknown || self.special_comparison(op, l, (right, r)) {
            return;
        }
        let is_equality = matches!(op, CompareOp::Eq | CompareOp::Ne);
        let (l, r) = match is_equality && self.clues.is_none() && self.declines_equality(l, r) {
            true => (self.plain_or_none(left), self.plain_or_none(right)),
            false => (l, r),
        };
        if let CompareOp::Eq | CompareOp::Ne | CompareOp::In | CompareOp::NotIn = op {
            match is_equality {
                true => self.meet(l, r),
                false => self.meet_inside(l, r),
            }
            self.ask(right, l, Sym::EQ);
            self.ask(right, r, Sym::EQ);
        }
        // `xs < []`: what is written out right here can have the type of the other side.
        let has_order = matches!(op, CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge);
        let are_lists = [l, r].iter().all(|&ty| self.out.known.kind(ty).is_some_and(Kind::is_sequence));
        if has_order && are_lists && self.adopt(right, l).is_some() {
            _ = self.adopt(left, r);
        }
        let (l, r) = if are_lists { (self.out.types[left.index()], self.out.types[right.index()]) } else { (l, r) };
        let what = match op {
            CompareOp::Is | CompareOp::IsNot => return self.identity(op, (left, l), (right, r)),
            CompareOp::In | CompareOp::NotIn => {
                if !self.is_flag(self.out.types[right.index()]) {
                    self.members_instead(right);
                }
                let mut l = self.plain_in(left, right);
                let item = match self.plain_for(right, &[Sym::CONTAINS]) {
                    Ty::Str => Ty::Str,
                    // Nothing else says what could be there instead of the `None` in `x in (None, None)`.
                    open if !self.out.known.is_complete(open) && self.out.known.is_complete(l) => {
                        let other = self.out.known.sure(l);
                        if let Ty::Dict(_) | Ty::Set(_) = open {
                            self.need_key(left, other);
                        }
                        self.settle_next_to(right, other)
                    }
                    _ => self.settle(right),
                };
                if self.out.known.has_bytes(item) && self.is_based(l) {
                    l = self.plain(left);
                }
                let item = match item {
                    Ty::Unknown => return,
                    Ty::Maybe(_) => return self.might_be_none(right),
                    // `b"ab" in data`
                    data if self.are_bytes(data, l) => return,
                    data if l == Ty::Str && self.out.known.has_bytes(data) => {
                        let bytes = self.out.known.bytes();
                        self.fit(left, bytes, None);
                        return;
                    }
                    Ty::Dict(_) if self.has_any(left) => return self.need(left, Need::Key),
                    Ty::Set(_) if self.has_any(left) => return self.need(left, Need::Element),
                    list @ (Ty::List(_) | Ty::Dict(_) | Ty::Set(_) | Ty::Each(_)) => {
                        self.out.known.item(list).unwrap_or(Ty::Unknown)
                    }
                    tuple @ Ty::Tuple(_) => {
                        // Each of its parts is compared on its own.
                        let parts = self.out.known.parts(tuple).unwrap_or_default().to_vec();
                        if !parts.into_iter().any(|part| self.can_be_equal(l, part)) {
                            let title = format!("{} is never in {}", self.a(l), self.a(tuple));
                            self.report(Diagnostic::new("E0203", title, self.tree.span(left), ""));
                        }
                        return;
                    }
                    Ty::Str => {
                        self.plain(left);
                        self.fit(left, Ty::Str, None);
                        return;
                    }
                    ty if self.can_be_in_each(l, ty) => {
                        if self.out.known.choices(ty).iter().any(|&ty| self.out.known.entry(ty).is_some()) {
                            self.need(left, Need::Key);
                        }
                        return;
                    }
                    Ty::Class(class) if self.out.known.range == Some(class) => Ty::Int,
                    ty if self.goes_into_enum(self.tree.span(right), ty).is_some() => return,
                    ty => {
                        let method = self.out.known.special(ty, Sym::CONTAINS).map(|found| found.1 as usize);
                        let takes = method.and_then(|method| self.out.signatures[method].params.get(1).copied());
                        let title = match takes.filter(|&takes| takes != Ty::Unknown) {
                            Some(takes) => {
                                format!("{} only looks for {}, not for {}", self.a(ty), self.a(takes), self.a(l))
                            }
                            None => format!("`in` looks into a list, not into {}", self.a(ty)),
                        };
                        return self.report(Diagnostic::new("E0203", title, self.tree.span(right), ""));
                    }
                };
                let all = self.out.known.choices(self.out.known.sure(l));
                let is_loop = matches!(self.out.types[right.index()], Ty::Each(_));
                let is_open = all.len() > 1 || self.out.known.anything(l).is_some();
                let is_open = is_open && !self.out.known.fits(l, item) && !(is_loop && all.contains(&Ty::Float));
                if is_open && self.can_be_equal(l, item) {
                    self.sought.push((left, l));
                    return;
                }
                if let (Ty::ClassOf(_), Ty::ClassOf(_)) = (l, item) {
                    return;
                }
                return self.key(left, item);
            }
            CompareOp::Eq | CompareOp::Ne if l == Ty::None || r == Ty::None => {
                let span = self.operator_span(op, left, right);
                let word = if op == CompareOp::Eq { "is" } else { "is not" };
                let problem = Diagnostic::new("E0203", "`None` is compared with `is`", span, "");
                // Only an own `__eq__` could tell the difference.
                let (known, other) = (&self.out.known, if l == Ty::None { r } else { l });
                let has_own = |ty: &Ty| known.anything(*ty).is_some() || known.any_special(*ty, Sym::EQ);
                let (is_same, edits) = (!known.alternatives(other).iter().any(has_own), vec![(span, word.into())]);
                let help = format!("use `{word}`");
                return self.report(if is_same { problem.safe_fix(help, edits) } else { problem.fix(help, edits) });
            }
            CompareOp::Eq | CompareOp::Ne if self.can_be_equal(l, r) => {
                if l == r {
                    self.settle_mixes(&[(left, l), (right, r)], l);
                }
                self.settle(left);
                self.settle(right);
                return;
            }
            CompareOp::Eq | CompareOp::Ne => {
                if !l.is_number() && !r.is_number() {
                    // What is written out right here can have the type of the other side. An `Any`
                    // can't have the one of a value next to it.
                    let is_open = self.out.known.anything(r).is_some();
                    if !is_open && self.adopt(right, l).is_none() || self.adopt(left, r).is_none() {
                        self.settle(left);
                        self.settle(right);
                        return;
                    }
                    self.agree(&[(left, l), (right, r)], "only values of the same type can be equal");
                    self.settle(left);
                    self.settle(right);
                    return;
                }
                "is never equal to"
            }
            _ if matches!(l, Ty::Maybe(_)) => return self.might_be_none(left),
            _ if matches!(r, Ty::Maybe(_)) => return self.might_be_none(right),
            _ if [Sym::LT, Sym::GT].iter().all(|&name| self.out.known.special(l, name).is_none())
                && self.have_order(l, r) =>
            {
                return self.ask_order(right, l, Sym::comparison(op));
            }
            _ if [l, r].iter().all(|&ty| self.out.known.numbers_in(ty).is_some()) => return,
            _ if self
                .might_be_other(left, l, |known, ty| ty == r || ty.is_number() && known.numbers_in(r).is_some())
                || self.might_be_other(right, r, |known, ty| {
                    ty == l || ty.is_number() && known.numbers_in(l).is_some()
                }) =>
            {
                return;
            }
            // One of them is a part of the other one.
            _ if [l, r].iter().all(|&ty| self.out.known.kind(ty) == Some(Kind::Set)) => {
                self.agree(&[(left, l), (right, r)], "only sets of the same type can be compared");
                self.settle(left);
                self.settle(right);
                return;
            }
            _ if l == r && matches!(l, Ty::Class(_)) => return self.report(self.no_order(left, l, "")),
            _ => "can't be put in order with",
        };
        let title = format!("{} {what} {}", self.a(l), self.a(r));
        let span = self.operator_span(op, left, right);
        let problem = Diagnostic::new("E0203", title, span, "");
        let by_value = [(left, l, r), (right, r, l)].into_iter().find_map(|(id, from, to)| match from {
            Ty::Class(class) if self.tree.classes[class as usize].is_enum() => self.conversion(id, from, to),
            _ => None,
        });
        self.report(match by_value {
            Some(edits) => problem.fix("compare its value", edits),
            None => problem,
        });
    }

    /// If a value is looked for in what is written out right here, and not all of it is of the same
    /// type, the members of enums are compared by their values. Returns the type of the value.
    fn plain_in(&mut self, value: ExprId, items: ExprId) -> Ty {
        let ty = self.out.types[value.index()];
        let (Expr::Tuple(all) | Expr::List(all) | Expr::Set(all)) = self.tree[items] else { return ty };
        let all = &self.tree.items[all.range()];
        let types: Vec<Ty> = all.iter().map(|item| self.out.types[item.index()]).collect();
        let sure = |ty: Ty| self.out.known.sure(ty);
        let is_member = |&ty: &Ty| self.plain_type(sure(ty)) != sure(ty);
        let is_same = types.iter().all(|&other| sure(other) == sure(ty));
        let mut has_own = types.iter().chain([&ty]).map(|&ty| self.has_own(sure(ty), &[Sym::EQ]));
        if is_same || !types.iter().chain([&ty]).any(is_member) || has_own.any(|has_own| has_own) {
            return ty;
        }
        let parts: Vec<Ty> = all.iter().map(|&item| self.plain_or_none(item)).collect();
        self.out.types[items.index()] = match self.tree[items] {
            Expr::Tuple(_) => self.out.known.tuple_of(parts),
            Expr::List(_) => self.out.known.list_of(parts[0]),
            _ => self.out.known.set_of(parts[0]),
        };
        self.plain_or_none(value)
    }

    /// Whether values of two types can be equal, and compiled code knows how to find out.
    pub(crate) fn can_be_equal(&self, a: Ty, b: Ty) -> bool {
        self.can_be_equal_inside(a, b, &mut vec![])
    }

    /// `open` has the unions that this is about already. A type can have itself inside, but no value
    /// goes on forever, so there has to be another way for two of them to be equal.
    fn can_be_equal_inside(&self, a: Ty, b: Ty, open: &mut Vec<(Ty, Ty)>) -> bool {
        let known = &self.out.known;
        if (a == Ty::None || b == Ty::None) && a != b {
            return matches!((a, b), (Ty::Maybe(_), _) | (_, Ty::Maybe(_)));
        }
        let (a, b) = (known.sure(a), known.sure(b));
        if let (Ty::Union(_), _) | (_, Ty::Union(_)) = (a, b) {
            if open.contains(&(a, b)) {
                return false;
            }
            open.push((a, b));
            let (all, others) = (known.choices(a), known.choices(b));
            let found = all.iter().any(|&a| others.iter().any(|&b| self.can_be_equal_inside(a, b, open)));
            open.pop();
            return found;
        }
        match (known.parts(a), known.parts(b)) {
            (Some(x), Some(y)) => {
                x.len() == y.len() && x.iter().zip(y).all(|(&a, &b)| self.can_be_equal_inside(a, b, open))
            }
            _ => a == b && known.is_complete(a) || a.is_number() && b.is_number() || self.are_bytes(a, b),
        }
    }

    /// Whether a value can have the form that a pattern wants.
    fn fits(&mut self, id: ExprId, value: ExprId, how: Fit, parts: u16) {
        self.value(value);
        if self.has_own_pattern(id, value) {
            self.unfit = Some(self.tree.span(id));
            return;
        }
        self.plain_tuple(value);
        let ty = self.settle(value);
        if how == Fit::Mapping {
            self.find_stand_ins(ty, id);
            if self.out.asked_too.contains_key(&id) {
                return;
            }
        }
        let known = &self.out.known;
        let sure = known.sure(ty);
        let fitting = known.fitting(ty, how, parts);
        let other = Some(sure).filter(|&ty| known.is_view(ty)).or_else(|| self.other_sequence(ty));
        if let Some(other) = other.filter(|_| how != Fit::Mapping) {
            let what = format!("the pattern of a sequence for {} is", self.a(other));
            let problem = Diagnostic::unsupported(&what, self.tree.span(id));
            self.report(problem.help("`list(...)` makes a list of it, which can have this pattern"));
            self.unfit = Some(self.tree.span(id));
        } else if fitting.is_empty() && sure != Ty::Unknown {
            let what = match how {
                Fit::Mapping => "a `dict`".into(),
                _ if known.parts(sure).is_none() => "a sequence".into(),
                Fit::Exactly => format!("a sequence with {parts} parts"),
                Fit::AtLeast => format!("a sequence with {parts} or more parts"),
            };
            let title = format!("{} is never {what}", self.a(ty));
            self.report(Diagnostic::new("E0203", title, self.tree.span(id), ""));
            self.unfit = Some(self.tree.span(id));
        }
    }

    /// `is`, which asks if two objects are the same one.
    fn identity(&mut self, op: CompareOp, (left, l): (ExprId, Ty), (right, r): (ExprId, Ty)) {
        let is_none = matches!(self.tree[right], Expr::NoneValue);
        let l = if is_none { self.asked_again(left) } else { l };
        // There is only one `True`, so for a `bool` this is the same as `==`.
        let known = &self.out.known;
        let is_bool = matches!(self.tree[right], Expr::Bool(_)) && known.choices(known.sure(l)).contains(&Ty::Bool);
        // Code for several types can ask that, even if it makes no difference for this one.
        if is_none && (!l.is_number() || self.for_types) || is_bool {
            return;
        }
        let what = match (self.out.known.sure(l), self.out.known.sure(r)) {
            (Ty::Tuple(_), _) | (_, Ty::Tuple(_)) => Some("tuples"),
            (Ty::Str, _) | (_, Ty::Str) => Some("texts"),
            _ => None,
        };
        if let Some(what) = what {
            let span = self.operator_span(op, left, right);
            let title = format!("whether two {what} are the same object says nothing");
            return self.report(Diagnostic::new("E0203", title, span, "").help("compare them with `==`"));
        }
        if self.out.known.can_overlap(l, r) {
            self.settle(left);
            self.settle(right);
            return;
        }
        if !l.is_number() && !r.is_number() {
            _ = self.agree(&[(left, l), (right, r)], "only objects of the same type can be the same");
            self.settle(left);
            self.settle(right);
            return;
        }
        let span = self.operator_span(op, left, right);
        if is_none {
            let title = format!("{} is never `None`", self.a(l));
            return self.report(Diagnostic::new("E0203", title, self.tree.span(left).to(self.tree.span(right)), ""));
        }
        if let Expr::Bool(value) = self.tree[right] {
            let title = format!("{} is never the object `{}`", self.a(l), if value { "True" } else { "False" });
            return self.report(Diagnostic::new("E0203", title, span, ""));
        }
        let sign = if op == CompareOp::Is { "==" } else { "!=" };
        let title = "`is` asks if two objects are the same, not equal";
        let fix = vec![(span, sign.into())];
        self.report(Diagnostic::new("E0203", title, span, "").fix(format!("compare values with `{sign}`"), fix));
    }

    /// The tree doesn't keep the places of operators, because only messages need them.
    fn operator_span(&self, op: CompareOp, left: ExprId, right: ExprId) -> Span {
        let (lo, hi) = (self.tree.span(left).hi, self.tree.span(right).lo);
        if hi < lo {
            // A pattern has no operator.
            return self.tree.span(right);
        }
        if let Some(sign) = ["==", "!=", "<", "<=", ">", ">="].get(op as usize) {
            let at = self.source.snippet(Span::new(lo, hi)).find(sign).map_or(lo, |at| lo + at as u32);
            return Span::new(at, at + sign.len() as u32);
        }
        let mut words = vec![];
        let mut at = lo;
        for line in self.source.snippet(Span::new(lo, hi)).split_inclusive('\n') {
            let code = line.split('#').next().unwrap_or("");
            for word in code.split_inclusive(|c: char| !c.is_ascii_alphabetic()) {
                let letters = word.trim_end_matches(|c: char| !c.is_ascii_alphabetic());
                if !letters.is_empty() {
                    words.push(Span::new(at, at + letters.len() as u32));
                }
                at += word.len() as u32;
            }
            at += (line.len() - code.len()) as u32;
        }
        let count = if matches!(op, CompareOp::IsNot | CompareOp::NotIn) { 2 } else { 1 };
        match words.get(..count) {
            Some([first, .., last]) => first.to(*last),
            Some([only]) => *only,
            _ => Span::new(lo, hi),
        }
    }
}

//! What a program does with a value that can have one of several types, such as `settings[key]` for
//! a `dict[str, int] | Settings`. If all of them can do it, that becomes a call of a function with
//! one branch for each type, see `Tree::split`.

use crate::dynamic::Helper;
use crate::generators::{Iteration, Start};
use crate::special::Place;
use crate::walk::Checker;
use crate::{Kind, Ty};
use std::collections::HashMap;
use typhon_base::Span;
use typhon_syntax::{
    Arg, BinaryOp, Builtin, CompareOp, Expr, ExprId, Function, Item, Side, StmtKind, Sym, Tree, Written,
};

pub(crate) use typhon_syntax::Act;

/// The functions with one branch for each type.
#[derive(Default)]
pub(crate) struct Splits {
    made: HashMap<Act, u32>,
    /// What the next look needs.
    wanted: Vec<(Act, Span)>,
    /// What those for certain types return, by their names.
    returns: HashMap<Sym, Ty>,
}

/// The special method that something asks an object for.
fn method_for(act: &Act) -> Option<Sym> {
    Some(match *act {
        Act::Item => Sym::GET_ITEM,
        Act::Put => Sym::SET_ITEM,
        Act::Delete => Sym::DELETE_ITEM,
        Act::Loop => Sym::ITER,
        Act::Back => Sym::REVERSED,
        Act::Compare(CompareOp::In | CompareOp::NotIn, _) => Sym::CONTAINS,
        Act::Compare(op, is_on_right) => Sym::comparison(if is_on_right { op.turned() } else { op }),
        Act::Binary(op, is_on_right) => Sym::binary(op, if is_on_right { Side::Right } else { Side::Left }),
        Act::Unary(op) => Sym::unary(op),
        Act::Call(Builtin::Abs) => Sym::ABS,
        Act::Call(Builtin::Int) => Sym::INT,
        Act::Call(Builtin::Float) => Sym::FLOAT,
        Act::Call(_) | Act::Method(..) => return None,
    })
}

impl Splits {
    pub fn apply(&mut self, tree: &mut Tree) {
        for (act, span) in self.wanted.drain(..) {
            self.made.entry(act).or_insert_with_key(|act| tree.split(act, span));
        }
    }

    /// The type of what a function returns, as far as anybody knows.
    pub fn returned_by(&self, function: &Function) -> Ty {
        self.returns.get(&function.name.sym).copied().unwrap_or(Ty::Unknown)
    }
}

impl Checker<'_, '_> {
    /// The types that a value can have, if there are several and they can't do something in the
    /// same way.
    fn types_to_split(&self, ty: Ty, act: &Act) -> Option<Vec<Ty>> {
        let known = &self.out.known;
        let is_open = match ty {
            Ty::Union(_) => known.anything(ty).is_none(),
            Ty::Class(class) if known.is_union(ty) => match act {
                // What `items` and the like give depends on the class, also where all of them have it.
                Act::Method(name, _) => {
                    let has_twin = |&ty: &Ty| self.twin(ty, *name).is_some();
                    known.classes[class as usize].member(*name).is_none() || known.alternatives(ty).iter().any(has_twin)
                }
                Act::Call(Builtin::Dict) => self.entry_by_keys(ty).is_none(),
                Act::Call(Builtin::Begin) => true,
                _ => method_for(act).is_some_and(|name| known.special(ty, name).is_none()),
            },
            _ => false,
        };
        if !is_open {
            return None;
        }
        let mut all = known.alternatives(ty);
        // A test for a protocol takes others too, so that comes last.
        all.sort_by_key(|&ty| known.is_protocol(ty));
        // What a typed dictionary has depends on the key that is written there.
        if all.iter().any(|&ty| known.record(ty).is_some()) {
            return None;
        }
        (all.len() > 1 && all.iter().all(|&ty| self.class_tested(ty).is_some())).then_some(all)
    }

    /// The same for a method that the objects of some classes below have instead of what all others
    /// have. Those come first.
    fn classes_to_split(&mut self, object: ExprId, act: &Act) -> Option<Vec<Ty>> {
        let Act::Method(name, _) = *act else { return None };
        let mut all = self.replacing(object, name);
        let is_any = !all.is_empty();
        all.push(self.out.types[object.index()]);
        is_any.then_some(all)
    }

    /// The type that the first branch is for. A test for a built-in type also finds the objects of
    /// classes below it and the members of an `IntEnum`, so those come first.
    fn first_to_test(&self, all: &[Ty]) -> Ty {
        let known = &self.out.known;
        let is_below = |ty: &&Ty| match **ty {
            Ty::Class(class) => known.built_in_base(class).is_some() || known.classes[class as usize].is_value(),
            _ => false,
        };
        *all.iter().find(is_below).unwrap_or(&all[0])
    }

    /// Lets a function do something with a value and other `args`, in the order in which they are
    /// computed, if `can` says that each type of the value allows it. Returns the type of the
    /// result.
    pub(crate) fn split(
        &mut self,
        id: ExprId,
        act: Act,
        whole: ExprId,
        args: &[ExprId],
        can: impl Fn(&Self, Ty) -> bool,
    ) -> Option<Ty> {
        if self.clues.is_some() {
            return self.guess_split(&act, whole, args);
        }
        // Without any class, there is no need for a function to loop over it or to look into it.
        if !matches!(act, Act::Method(..)) && !self.has_object(self.out.types[whole.index()], &act) {
            return None;
        }
        let (function, returns) = self.function_to_split(id, act, whole, args, can)?;
        if let Some(function) = function.filter(|_| returns != Ty::Unknown) {
            self.becomes_exact_call(id, function, args);
        }
        Some(returns)
    }

    pub(crate) fn has_object(&self, ty: Ty, act: &Act) -> bool {
        let all = self.types_to_split(ty, act).unwrap_or_default();
        all.iter().any(|ty| matches!(ty, Ty::Class(_)))
    }

    /// The first half of `whole[index] op= value`, which reads what is there.
    pub(crate) fn split_place(&mut self, place: ExprId, whole: ExprId, index: ExprId) -> Option<Ty> {
        let args = [whole, index];
        let (function, ty) = self.function_to_split(place, Act::Item, whole, &args, Checker::can_give_items)?;
        self.next = place.index() + 1;
        self.helped_by_split(Place::Whole(place), place, function, ty);
        self.out.types[place.index()] = ty;
        Some(ty)
    }

    /// `whole[index] = value`, `whole[index] op= value` and `del whole[index]`. `at` is the last
    /// expression of the statement.
    pub(crate) fn split_store(&mut self, place: ExprId, value: Option<ExprId>, at: ExprId) -> bool {
        let Expr::Item { object, index } = self.tree[place] else { return false };
        let kind = self.tree[self.at].kind;
        let (act, method, value) = match kind {
            StmtKind::Delete(_) => (Act::Delete, Sym::DELETE_ITEM, None),
            _ => (Act::Put, Sym::SET_ITEM, value.or(Some(place))),
        };
        if !self.has_object(self.out.types[object.index()], &act) && !matches!(kind, StmtKind::Change { .. }) {
            return false;
        }
        if let Some(value) = value.filter(|&value| value != place) {
            // What they all want can say more about something like `[]`.
            let all = self.types_to_split(self.out.types[object.index()], &act).unwrap_or_default();
            let mut wanted = all.into_iter().map(|ty| match self.out.known.special(ty, method) {
                Some((_, function)) => self.out.signatures[function as usize].params.get(2).copied(),
                None => self.out.known.entry(ty).map(|entry| entry.1).or_else(|| self.out.known.item(ty)),
            });
            let first = wanted.next().flatten().filter(|&ty| ty != Ty::Unknown);
            if let Some(ty) = first.filter(|_| wanted.all(|other| other == first)) {
                self.fit(value, ty, None);
                self.out.types[value.index()] = ty;
            }
        }
        let args: Vec<ExprId> = [object, index].into_iter().chain(value).collect();
        let can = |checker: &Self, ty: Ty| {
            let known = &checker.out.known;
            matches!(ty, Ty::List(_) | Ty::Dict(_)) && !known.kind(ty).is_some_and(Kind::is_fixed)
                || known.special(ty, method).is_some()
        };
        let has_object = self.has_object(self.out.types[object.index()], &act);
        let Some((function, returns)) = self.function_to_split(at, act, object, &args, can) else {
            if has_object {
                self.no_items(object, self.out.types[object.index()], method);
            }
            return has_object;
        };
        self.helped_by_split(Place::Stored(place), at, function, returns);
        true
    }

    /// What something of the type `ty` wants for an argument after itself, if that has a certain
    /// type. The arguments that are just `None` don't count. `given` is what is there now.
    fn wanted_by(&self, act: &Act, ty: Ty, index: usize, given: Ty) -> Option<Ty> {
        let known = &self.out.known;
        let (name, place, keyword) = match act {
            Act::Method(name, written) => {
                let (place, written) = written.iter().enumerate().filter(|arg| !arg.1.is_none).nth(index)?;
                (*name, place, written.name)
            }
            Act::Item | Act::Put | Act::Delete => {
                if let Some((key, value)) = known.entry(ty) {
                    return Some(if index == 0 { key } else { value });
                }
                (method_for(act)?, index, None)
            }
            _ => return None,
        };
        let Ty::Class(class) = ty else { return None };
        let function = known.classes[class as usize].method(name)?;
        let params = self.tree.params(&self.tree.functions[function as usize]);
        let place = match keyword {
            Some(name) => params.iter().position(|param| param.name.sym == name)?,
            None => place + 1,
        };
        let wanted = |function: u32| self.out.signatures[function as usize].params.get(place).copied();
        let fits = |&wanted: &Ty| known.fits(given, wanted);
        let other = self.versions_after(function).filter_map(wanted).find(fits);
        let first = wanted(function);
        first.filter(|first| other.is_none() || fits(first)).or(other).filter(|&ty| known.is_complete(ty))
    }

    /// `object.name(...)`, with the object among the arguments.
    pub(crate) fn split_method(&mut self, id: ExprId, name: Sym, args: &[Arg]) -> Option<Ty> {
        let ty = self.out.types[args[0].value.index()];
        if !matches!(ty, Ty::Union(_)) && !self.out.known.is_union(ty) && !self.has_replaced(args[0].value, name) {
            return None;
        }
        let is_none = |arg: &Arg| matches!(self.tree[arg.value], Expr::NoneValue);
        let values: Vec<ExprId> = args.iter().filter(|arg| !is_none(arg)).map(|arg| arg.value).collect();
        let written = |arg: &Arg| Written { name: arg.name.map(|name| name.sym), is_none: is_none(arg) };
        let act = Act::Method(name, args[1..].iter().map(written).collect());
        let text = self.tree.symbols.name(name);
        let is_special = text.starts_with("__") && text.ends_with("__");
        self.split(id, act, args[0].value, &values, |checker, ty| {
            checker.has_member(ty, name)
                || is_special && checker.is_built_in(ty, text)
                || checker.is_based(ty) && checker.has_as_plain(ty, name)
        })
    }

    /// `iter(object)` and the like for an object whose class can have one below with its own method
    /// for that. Returns the type of what a value holds then.
    pub(crate) fn split_kept(&mut self, id: ExprId, object: ExprId, method: Sym) -> Option<Ty> {
        self.split(id, Act::Method(method, vec![]), object, &[object], |checker, ty| checker.has_member(ty, method))
    }

    fn helped_by_split(&mut self, place: Place, at: ExprId, function: Option<u32>, wanted: Ty) {
        if let Some(function) = function.filter(|_| wanted != Ty::Unknown) {
            self.note_call(at, function);
            self.out.helpers.insert(place, Helper { function, wanted });
        }
    }

    /// What that gives, as far as it helps to find out the types that a program doesn't have.
    fn guess_split(&mut self, act: &Act, whole: ExprId, args: &[ExprId]) -> Option<Ty> {
        let all = self.types_to_split(self.out.types[whole.index()], act)?;
        let types: Vec<Ty> = match act {
            Act::Compare(..) => vec![Ty::Bool],
            Act::Item => {
                let index = self.value(args[1]);
                let item = |&ty: &Ty| match self.out.known.entry(ty) {
                    Some((_, value)) => Some(value),
                    None => self.out.known.item(ty).or_else(|| self.item_at(ty, index)),
                };
                all.iter().map(item).collect::<Option<_>>()?
            }
            _ => return None,
        };
        Some(self.union_of(&types))
    }

    /// The same, but only finds the function and what it returns, as soon as that is known.
    pub(crate) fn function_to_split(
        &mut self,
        id: ExprId,
        act: Act,
        whole: ExprId,
        args: &[ExprId],
        can: impl Fn(&Self, Ty) -> bool,
    ) -> Option<(Option<u32>, Ty)> {
        if self.clues.is_some() {
            return None;
        }
        let all = self.types_to_split(self.out.types[whole.index()], &act);
        let all = all.or_else(|| self.classes_to_split(whole, &act))?;
        let good: Vec<Ty> = all.iter().copied().filter(|&ty| can(self, ty)).collect();
        if good.len() < all.len() {
            let ty = self.out.types[whole.index()];
            // What is based on a `str` can also be taken as one.
            let is_own = |ty: &Ty| matches!(ty, Ty::Class(class) if self.out.known.built_in_base(*class).is_none());
            let is_told = !matches!(act, Act::Method(..))
                && all.iter().any(is_own)
                && self.might_be_other(whole, ty, |_, ty| good.contains(&ty));
            return is_told.then_some((None, Ty::Unknown));
        }
        let mut types = vec![self.out.types[whole.index()]];
        for (index, &arg) in args.iter().filter(|&&arg| arg != whole).enumerate() {
            let found = self.value(arg);
            if found != Ty::None
                && !self.out.known.is_complete(found)
                && let Some(wanted) = all.iter().find_map(|&ty| self.wanted_by(&act, ty, index, found))
            {
                self.fit(arg, wanted, None);
                self.out.types[arg.index()] = wanted;
            }
            let ty = self.settle(arg);
            if ty == Ty::Unknown {
                return Some((None, ty));
            }
            if ty != Ty::None && !self.out.known.is_complete(ty) {
                return None;
            }
            let mut wanted = all.iter().filter_map(|&whole| self.wanted_by(&act, whole, index, ty));
            if let Some(wanted) = wanted.find(|&wanted| !self.out.known.fits(ty, wanted)) {
                self.mismatch(arg, ty, wanted, None);
                return Some((None, Ty::Unknown));
            }
            types.push(ty);
        }
        types.push(self.first_to_test(&all));
        Some(self.made_and_returned(id, act, types))
    }

    fn made_and_returned(&mut self, id: ExprId, act: Act, types: Vec<Ty>) -> (Option<u32>, Ty) {
        let Some(function) = self.made_for(id, act, types) else { return (None, Ty::Unknown) };
        (Some(function), self.lessons.splits.returned_by(&self.tree.functions[function as usize]))
    }

    /// `left op right`, if one of them can have several types and all of them can do that.
    pub(crate) fn split_operation(&mut self, id: ExprId, op: BinaryOp, left: ExprId, right: ExprId) -> Option<Ty> {
        let [l, r] = [left, right].map(|side| self.out.types[side.index()]);
        let is_on_right = self.side_with_objects(op, l, r)?;
        let (whole, other) = if is_on_right { (right, l) } else { (left, r) };
        let others = self.out.known.alternatives(other);
        self.split(id, Act::Binary(op, is_on_right), whole, &[left, right], |checker, ty| {
            others.iter().all(|&other| match is_on_right {
                true => checker.can_operate(op, other, ty),
                false => checker.can_operate(op, ty, other),
            })
        })
    }

    /// `left op= right`, unless something changes itself then.
    pub(crate) fn split_change(&mut self, op: BinaryOp, l: Ty, right: ExprId, r: Ty) -> Option<Ty> {
        let known = &self.out.known;
        let changes_itself = |ty: &Ty| {
            known.kind(*ty).is_some_and(|kind| !kind.is_fixed())
                || known.special(*ty, Sym::binary(op, Side::Both)).is_some()
        };
        if self.clues.is_some() || known.alternatives(l).iter().any(changes_itself) {
            return None;
        }
        let is_on_right = self.side_to_split(op, l, r)?;
        let act = Act::Binary(op, is_on_right);
        let (whole, other) = if is_on_right { (r, l) } else { (l, r) };
        let first = self.first_to_test(&self.types_to_split(whole, &act)?);
        let (function, ty) = self.made_and_returned(right, act, vec![whole, other, first]);
        self.helped_by_split(Place::Changed(right), right, function, ty);
        Some(ty)
    }

    /// Which side of an operator can have several types, some of them objects. `true` is the right
    /// one.
    fn side_with_objects(&self, op: BinaryOp, l: Ty, r: Ty) -> Option<bool> {
        [(false, l), (true, r)].into_iter().find(|&(side, ty)| self.has_object(ty, &Act::Binary(op, side))).map(|s| s.0)
    }

    /// The same, if all of them can do that.
    fn side_to_split(&self, op: BinaryOp, l: Ty, r: Ty) -> Option<bool> {
        let is_on_right = self.side_with_objects(op, l, r)?;
        let others = self.out.known.alternatives(r);
        let works = |l: Ty| others.iter().all(|&r| self.can_operate(op, l, r));
        self.out.known.alternatives(l).into_iter().all(works).then_some(is_on_right)
    }

    fn can_operate(&self, op: BinaryOp, l: Ty, r: Ty) -> bool {
        let known = &self.out.known;
        let plain = [(l, Side::Left), (r, Side::Right)].map(|(ty, side)| self.acts_as(ty, Sym::binary(op, side)));
        if plain != [l, r] && self.can_operate(op, plain[0], plain[1]) {
            return true;
        }
        let is_number = |ty: Ty| ty.is_number() && (ty != Ty::Float || !op.is_of_bits());
        let is_listed = |ty: Ty| ty == Ty::Str || known.is_tuple(ty) || known.kind(ty).is_some_and(Kind::is_sequence);
        let is_count = |ty: Ty| matches!(ty, Ty::Int | Ty::Bool);
        match op {
            _ if is_number(l) && is_number(r) => true,
            _ if self.has_for(l, Sym::binary(op, Side::Left), r) => true,
            _ if self.has_for(r, Sym::binary(op, Side::Right), l) => true,
            BinaryOp::Add => l == r && is_listed(l),
            BinaryOp::Mul => is_listed(l) && is_count(r) || is_count(l) && is_listed(r),
            BinaryOp::Mod => l == Ty::Str,
            BinaryOp::Or if let Ty::Dict(_) = l => l == r,
            _ => op.is_of_sets() && l == r && matches!(l, Ty::Set(_)),
        }
    }

    /// The number or the text that a member of an enum or an object below `int` and the like is for
    /// an operator, if its class has no method of its own for that.
    fn acts_as(&self, ty: Ty, name: Sym) -> Ty {
        let plain = self.plain_type(ty);
        let is_plain = plain.is_number() || plain == Ty::Str;
        if is_plain && !self.has_own(ty, &[name]) { plain } else { ty }
    }

    /// Whether an object has a method that takes such a value.
    fn has_for(&self, object: Ty, name: Sym, value: Ty) -> bool {
        let Some((_, first)) = self.out.known.special(object, name) else { return false };
        let (function, _) = self.version_for(first, name, value);
        let params = &self.out.signatures[function as usize].params;
        params.get(1).is_none_or(|&wanted| self.out.known.fits(value, wanted))
    }

    /// `left < right` and the like for such values.
    pub(crate) fn split_order(&mut self, id: ExprId, op: CompareOp, left: ExprId, right: ExprId) -> Option<Ty> {
        let [l, r] = [left, right].map(|side| self.out.types[side.index()]);
        let sides = [(false, l), (true, r)];
        let (is_on_right, _) = sides.into_iter().find(|&(side, ty)| self.has_object(ty, &Act::Compare(op, side)))?;
        let (whole, other) = if is_on_right { (right, l) } else { (left, r) };
        let others = self.out.known.alternatives(other);
        self.split(id, Act::Compare(op, is_on_right), whole, &[left, right], |checker, ty| {
            others.iter().all(|&other| match is_on_right {
                true => checker.can_compare(op, other, ty),
                false => checker.can_compare(op, ty, other),
            })
        })
    }

    fn can_compare(&self, op: CompareOp, l: Ty, r: Ty) -> bool {
        let plain = [self.acts_as(l, Sym::comparison(op)), self.acts_as(r, Sym::comparison(op.turned()))];
        plain != [l, r] && self.can_compare(op, plain[0], plain[1])
            || l.is_number() && r.is_number()
            || self.has_for(l, Sym::comparison(op), r)
            || self.has_for(r, Sym::comparison(op.turned()), l)
            || !matches!((l, r), (Ty::Class(_), _) | (_, Ty::Class(_))) && self.have_order(l, r)
    }

    /// `max(a, b)` for such values.
    pub(crate) fn best_of_types(&mut self, id: ExprId, builtin: Builtin, args: &[(ExprId, Ty)]) -> Option<Ty> {
        let (name, op) = match builtin {
            Builtin::Min => ("_smallest", CompareOp::Lt),
            _ => ("_largest", CompareOp::Gt),
        };
        let types: Vec<Ty> = args.iter().map(|arg| arg.1).collect();
        let whole = self.union_of(&types);
        let all = self.out.known.alternatives(whole);
        let is_ordered = all.iter().all(|&l| all.iter().all(|&r| self.can_compare(op, l, r)));
        if !is_ordered || !self.has_object(whole, &Act::Compare(op, false)) {
            return None;
        }
        if let Some(function) = self.library_for(id, name, vec![whole])? {
            let values: Vec<ExprId> = args.iter().map(|arg| arg.0).collect();
            self.becomes_exact_call(id, function, &values);
        }
        Some(whole)
    }

    /// `-value`, `abs(value)` and the like.
    pub(crate) fn split_number(&mut self, id: ExprId, act: Act, value: ExprId) -> Option<Ty> {
        let name = method_for(&act)?;
        if let Ty::Union(_) = self.out.types[value.index()] {
            self.plain_for(value, &[name]);
        }
        self.split(id, act, value, &[value], |checker, ty| match checker.acts_as(ty, name) {
            Ty::Str => matches!(name, Sym::INT | Sym::FLOAT),
            Ty::Float => name != Sym::INVERT,
            ty => ty.is_number() || checker.out.known.special(ty, name).is_some(),
        })
    }

    /// What a loop over such a value gives, if it can go over all of them.
    pub(crate) fn split_items(&mut self, id: ExprId, act: Act) -> Option<Ty> {
        let all = self.types_to_split(self.out.types[id.index()], &act)?;
        if act == Act::Back && !all.iter().all(|&ty| self.can_go_back(ty)) {
            return None;
        }
        let mut items = vec![];
        for &ty in &all {
            match self.out.known.parts(ty) {
                Some(parts) => items.extend(parts),
                None => items.push(self.item_by(ty, if act == Act::Back { Sym::REVERSED } else { Sym::ITER })?),
            }
        }
        if items.contains(&Ty::Unknown) {
            return Some(Ty::Unknown);
        }
        let item = self.union_of(&items);
        if self.clues.is_some() {
            return Some(item);
        }
        let types = vec![self.out.types[id.index()], self.first_to_test(&all), item];
        if let Some(function) = self.made_for(id, act, types) {
            self.note_call(id, function);
            self.out.iterators.insert(id, Iteration { start: Start::By(function), by: None });
        }
        Some(item)
    }

    /// The function for these types. If there is none yet, the next look has it.
    fn made_for(&mut self, id: ExprId, act: Act, types: Vec<Ty>) -> Option<u32> {
        let span = self.tree.span(id);
        let Some(&generic) = self.lessons.splits.made.get(&act) else {
            self.lessons.splits.wanted.push((act, span));
            self.lessons.is_new = true;
            return None;
        };
        match self.instance(span, generic, types)? {
            Item::Function(function) => Some(function),
            Item::Class(_) => unreachable!("it is made of a function"),
        }
    }

    /// What a loop over a value of a type gives.
    pub(crate) fn item_by_type(&self, ty: Ty) -> Option<Ty> {
        self.item_by(ty, Sym::ITER)
    }

    /// The same for a loop that starts with `__iter__` or `__reversed__`.
    fn item_by(&self, ty: Ty, start: Sym) -> Option<Ty> {
        let known = &self.out.known;
        let returned = |of: Ty, name: Sym| {
            let (_, function) = known.special(of, name)?;
            Some(self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown))
        };
        match ty {
            Ty::Str => Some(ty),
            Ty::Class(class) if known.range == Some(class) => Some(Ty::Int),
            Ty::Class(_) if known.special(ty, start).is_none() => self.item_by_place(ty),
            Ty::Class(_) => match returned(ty, start)? {
                each @ Ty::Each(_) => known.item(each),
                Ty::Unknown => Some(Ty::Unknown),
                by => returned(by, Sym::NEXT),
            },
            _ => known.item(ty),
        }
    }

    /// Whether `reversed` can go over all values of a type.
    pub(crate) fn can_go_back(&self, ty: Ty) -> bool {
        let known = &self.out.known;
        let has = |name: Sym| known.special(ty, name).is_some();
        match ty {
            Ty::Class(class) => known.range == Some(class) || has(Sym::REVERSED) || has(Sym::LEN) && has(Sym::GET_ITEM),
            _ => ty == Ty::Str || known.is_container(ty) && !matches!(ty, Ty::Set(_)),
        }
    }

    /// Whether all values of a type have items that `[...]` gets.
    pub(crate) fn can_give_items(&self, ty: Ty) -> bool {
        let known = &self.out.known;
        ty == Ty::Str || known.has_items(ty) || known.special(ty, Sym::GET_ITEM).is_some()
    }

    /// Whether `in` can look into all values of a type.
    pub(crate) fn can_look_into(&self, ty: Ty) -> bool {
        let has_items = matches!(ty, Ty::Tuple(_)) || self.item_by_type(ty).is_some();
        has_items || self.out.known.special(ty, Sym::CONTAINS).is_some()
    }

    /// What the second argument of `isinstance` is for a type.
    fn class_tested(&self, ty: Ty) -> Option<Ty> {
        use Builtin::*;
        if let Ty::Class(class) = ty {
            return Some(Ty::Type(class));
        }
        let all = [Bool, Int, Float, Str, List, Tuple, Dict, Set, Bytes, ByteArray];
        all.into_iter().find(|&builtin| self.out.known.is_built_in(ty, builtin)).map(Ty::BuiltIn)
    }

    /// What `isinstance` asks for in such a function, where the class is a type parameter. For a
    /// type of Python's own that is exactly this type, because `list[int] | list[str]` are two.
    pub(crate) fn class_given(&self, name: Sym) -> Option<Ty> {
        let is_split = |function: u32| self.tree.functions[function as usize].remarks.is_split;
        self.current.filter(|&function| is_split(function))?;
        let ty = self.type_given(name)?;
        self.class_tested(ty).map(|class| if let Ty::Type(_) = class { class } else { ty })
    }

    /// Whether `isinstance` asks for such a type here.
    pub(crate) fn is_exact(&self, classes: ExprId) -> bool {
        matches!(self.tree[classes], Expr::Name(name) if self.class_given(name).is_some())
    }

    /// Learns what a function returns whose code had a look now.
    pub(crate) fn end_split(&mut self, function: &Function) {
        let returned = std::mem::take(&mut self.split);
        if returned.iter().any(|&ty| ty != Ty::None && !self.out.known.is_complete(ty)) {
            return;
        }
        let returns = if returned.iter().all(|&ty| ty == Ty::None) { Ty::None } else { self.union_of(&returned) };
        if self.lessons.splits.returns.insert(function.name.sym, returns) != Some(returns) {
            self.lessons.is_new = true;
        }
    }

    /// The same for one of its branches.
    pub(crate) fn returns_from_split(&mut self, value: ExprId) {
        let found = match self.expr(value) {
            Ty::None => Ty::None,
            _ => {
                self.value(value);
                self.settle(value)
            }
        };
        self.split.push(found);
        let wanted = self.wanted();
        if wanted != Ty::Unknown && wanted != Ty::None {
            self.fit(value, wanted, None);
        }
    }
}

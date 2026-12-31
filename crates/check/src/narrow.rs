//! What isn't `None` at a point, or is of a class below the one that its type says.
//!
//! A path is a variable, or an attribute or an item of a path: `node`, `self.left`, `user["age"]`.
//! For a variable, a test is a proof, because nothing else can change it. An object can also be
//! changed by others, so for the rest it is a strong hint: the program is accepted, and compiled
//! code looks again.

use crate::scope::Use;
use crate::types::Member;
use crate::walk::Checker;
use crate::{DictMethod, Kind, ListMethod, SetMethod, Ty};
use std::collections::HashMap;
use typhon_base::QuickMap;
use typhon_syntax::{
    Arg, Builtin, CompareOp, Expr, ExprId, Fit, List, MethodKind, Name, Side, StmtId, StmtKind, Sym, UnaryOp,
};

/// Something that is known about a path.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Fact {
    pub path: u32,
    pub what: What,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum What {
    /// It isn't `None`.
    Something,
    /// It was equal to something that isn't `None`.
    Equal,
    /// It is `None`, because everything else was ruled out.
    Nothing,
    /// It has this type, or is `None` if nothing says that it isn't.
    Is(Ty),
    /// It is an `object` or an `Any`, but not of this class.
    IsNot(Ty),
    /// It is a `bool`, but not this one.
    NotBool(bool),
    /// It is a list, but doesn't have this many items.
    NotLength(u16),
    /// It is a member of an enum, but not the one with this number.
    NotMember(u16),
    /// It isn't the value that has this number in [`crate::literals::Literals`].
    NotLiteral(u16),
    /// It has to do with the pattern that has this number.
    Fits(u32),
}

impl What {
    /// A call that can change the value ends this.
    pub fn ends_with_calls(self) -> bool {
        matches!(self, What::Is(_) | What::Equal)
    }

    /// Only the next `elif` or `case` can use this, before anything has the chance to change the
    /// value.
    fn is_fleeting(self) -> bool {
        matches!(self, What::NotBool(_) | What::NotLength(_) | What::NotMember(_) | What::NotLiteral(_))
    }
}

/// The last part of a path.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Step {
    Variable(Sym),
    Attribute(Sym),
    /// The item that belongs to a text which is written out, by the number of that text.
    Key(u32),
    /// The item with a number that is written out.
    Place(i64),
}

impl Step {
    pub fn is_item(self) -> bool {
        matches!(self, Step::Key(_) | Step::Place(_))
    }
}

/// Every path that came up in a test or an assignment has a number.
#[derive(Default)]
pub(crate) struct Paths {
    numbers: QuickMap<(u32, Step), u32>,
    all: Vec<(u32, Step)>,
    keys: HashMap<String, u32>,
}

/// How the code in a loop goes on: what holds there each time.
#[derive(Default)]
struct Ends {
    reaches_end: bool,
    /// At a `continue`, which starts the next round.
    rounds: Vec<Vec<Fact>>,
    breaks: Vec<Vec<Fact>>,
}

/// How many loops inside of each other are followed that closely. Each one is looked at
/// several times.
const MOST_AHEAD: u32 = 3;

/// The path that a variable is a part of.
const NOTHING: u32 = u32::MAX;

impl Paths {
    fn number(&mut self, of: u32, step: Step) -> u32 {
        let next = self.all.len() as u32;
        let number = *self.numbers.entry((of, step)).or_insert(next);
        if number == next {
            self.all.push((of, step));
        }
        number
    }

    fn variable(&mut self, name: Sym) -> u32 {
        self.number(NOTHING, Step::Variable(name))
    }

    fn key(&mut self, text: &str) -> Step {
        let next = self.keys.len() as u32;
        Step::Key(self.keys.get(text).copied().unwrap_or_else(|| {
            self.keys.insert(text.to_string(), next);
            next
        }))
    }

    /// Whether a path is another one or goes on from there.
    fn is_in(&self, path: u32, other: u32) -> bool {
        let mut at = path;
        while at != other {
            let Some(&(of, _)) = self.all.get(at as usize) else { return false };
            at = of;
        }
        true
    }

    /// The steps of a path from its end to its start, which is the variable.
    pub fn steps(&self, path: u32) -> impl Iterator<Item = Step> {
        let mut at = path;
        std::iter::from_fn(move || {
            let &(of, step) = self.all.get(at as usize)?;
            at = of;
            Some(step)
        })
    }
}

/// Expressions around a point that may not run: where they end, and what was known and how much was
/// set before them.
pub(crate) type Guarded = (usize, Vec<Fact>, usize);

impl Checker<'_, '_> {
    pub(crate) fn path(&mut self, id: ExprId) -> Option<u32> {
        match self.tree[id] {
            Expr::Name(sym) | Expr::SetName { target: Name { sym, .. }, .. } => Some(self.paths.variable(sym)),
            Expr::Attribute { object, name } => {
                let object = self.path(object)?;
                Some(self.paths.number(object, Step::Attribute(name)))
            }
            Expr::Item { object, index } => {
                let step = self.step_to(index)?;
                let object = self.path(object)?;
                Some(self.paths.number(object, step))
            }
            _ => None,
        }
    }

    fn step_to(&mut self, index: ExprId) -> Option<Step> {
        match self.tree[index] {
            Expr::Str(text) => Some(self.paths.key(&self.tree.texts[text as usize])),
            _ => self.tree.literal_int(index).map(Step::Place),
        }
    }

    /// Whether a test has shown the class of a value.
    pub(crate) fn has_tested(&mut self, id: ExprId) -> bool {
        let path = self.path(id);
        self.flow.facts.iter().any(|fact| Some(fact.path) == path && matches!(fact.what, What::Is(_)))
    }

    /// The type of a path at this point, if `declared` is its type everywhere.
    #[inline]
    pub(crate) fn narrowed(&mut self, id: ExprId, declared: Ty) -> Ty {
        if !self.is_narrow(declared) {
            return declared;
        }
        match self.path(id) {
            Some(path) => {
                let ty = self.narrowed_path(path, declared);
                if ty == Ty::None {
                    self.out.nothings.insert(id);
                } else if ty != declared && self.flow.by_kind.contains(&path) {
                    self.out.of_a_kind.insert(id, declared);
                }
                ty
            }
            None => declared,
        }
    }

    /// The same for a variable.
    pub(crate) fn narrowed_name(&mut self, name: Sym, declared: Ty) -> Ty {
        if !self.is_narrow(declared) {
            return declared;
        }
        let path = self.paths.variable(name);
        self.narrowed_path(path, declared)
    }

    /// The same for `object.name`, where that is part of a call.
    pub(crate) fn narrowed_member(&mut self, object: ExprId, name: Sym, declared: Ty) -> Ty {
        if !self.is_narrow(declared) {
            return declared;
        }
        let Some(object) = self.path(object) else { return declared };
        let path = self.paths.number(object, Step::Attribute(name));
        self.narrowed_path(path, declared)
    }

    #[inline]
    fn is_narrow(&self, declared: Ty) -> bool {
        !self.flow.facts.is_empty() && self.can_be_narrow(declared)
    }

    /// While types are being found, `None` is what is known so far of something else.
    fn can_be_narrow(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Maybe(_) | Ty::Class(_) | Ty::Union(_)) || ty == Ty::None && self.clues.is_some()
    }

    pub(crate) fn narrowed_path(&mut self, path: u32, declared: Ty) -> Ty {
        let known = &mut self.out.known;
        self.flow.facts.iter().filter(|fact| fact.path == path).fold(declared, |ty, fact| {
            let sure = known.sure(ty);
            match fact.what {
                what if what.is_fleeting() => ty,
                What::Fits(_) | What::IsNot(_) => ty,
                What::Is(new) if known.is_narrower(new, sure) => {
                    if sure != ty {
                        known.maybe(new)
                    } else {
                        new
                    }
                }
                What::Nothing if self.is_overload => Ty::None,
                What::Is(_) | What::Nothing => ty,
                _ if ty == Ty::None => Ty::Unknown,
                _ => known.opened(sure),
            }
        })
    }

    /// What there is to know about a place that can hold `declared`, after it got a value of
    /// the type `found`.
    pub(crate) fn learned(&self, declared: Ty, found: Ty) -> Option<Option<Ty>> {
        let known = &self.out.known;
        match (known.sure(declared), found) {
            (Ty::Class(old), Ty::Class(new)) if old != new && known.is_below(new, old) => Some(Some(found)),
            (union @ Ty::Union(_), _)
                if found != union
                    && !matches!(found, Ty::Maybe(_) | Ty::None | Ty::Unknown)
                    && has_one_shape(&known.choices(found))
                    && let Some(found) = known.choice(union, found) =>
            {
                Some(Some(found))
            }
            // Whatever else is wrong with the value, it isn't `None`.
            _ => (matches!(declared, Ty::Maybe(_)) && !matches!(found, Ty::Maybe(_) | Ty::None | Ty::Unknown))
                .then_some(None),
        }
    }

    /// Notes what isn't `None` when `test` holds, or when it doesn't.
    pub(crate) fn assume(&mut self, test: ExprId, holds: bool) {
        if !self.tree.named.is_empty() {
            self.assume_sets(test, holds);
        }
        self.assume_facts(test, holds);
    }

    fn assume_facts(&mut self, test: ExprId, holds: bool) {
        let tree = self.tree;
        if test.index() < self.next && tree.has_literals {
            self.assume_literal(test, holds);
        }
        if tree.has_kinds {
            self.assume_kind(test, holds);
        }
        if let Expr::Compare(op, left, right) = tree[test]
            && matches!((op, holds), (CompareOp::Eq | CompareOp::In, true) | (CompareOp::Ne | CompareOp::NotIn, false))
        {
            self.assume_equal(left, right, matches!(op, CompareOp::In | CompareOp::NotIn));
        }
        match tree[test] {
            Expr::Unary(UnaryOp::Not, inner) => self.assume_facts(inner, !holds),
            Expr::And(items) if holds => tree.items[items.range()].iter().for_each(|&i| self.assume_next(i, true)),
            Expr::Or(items) if !holds => tree.items[items.range()].iter().for_each(|&i| self.assume_next(i, false)),
            Expr::Compare(op @ (CompareOp::Is | CompareOp::IsNot), path, none)
                if matches!(tree[none], Expr::NoneValue) && holds == (op == CompareOp::IsNot) =>
            {
                self.know(path, None);
            }
            Expr::Compare(CompareOp::Is | CompareOp::IsNot, path, none) if matches!(tree[none], Expr::NoneValue) => {
                if let Expr::Attribute { .. } | Expr::Item { .. } = tree[path]
                    && let Some(path) = self.path(path)
                {
                    self.flow.facts.retain(|fact| fact.path != path);
                }
            }
            Expr::Name(_) | Expr::Attribute { .. } | Expr::Item { .. } if holds => self.know(test, None),
            Expr::SetName { target, value } => {
                self.know_set(target, value);
                if holds {
                    self.know(test, None);
                }
            }
            Expr::Take { target, value } => self.know_set(target, value),
            Expr::Fits { value, .. } if self.out.asked_too.contains_key(&test) => self.assume_class(value, test, holds),
            Expr::Fits { value, how, parts } if holds => {
                let now = self.type_now(value).filter(|&ty| matches!(self.out.known.sure(ty), Ty::Union(_)));
                let fitting = now.map_or(vec![], |ty| self.out.known.fitting(ty, how, parts));
                let ty = (!fitting.is_empty()).then(|| self.union_of(&fitting));
                self.know(value, ty);
            }
            Expr::Fits { value, how, parts } => {
                self.rule_out_fitting(value, how, parts);
                if how == Fit::Exactly {
                    self.rule_out(value, What::NotLength(parts));
                }
            }
            Expr::Or(items) => self.assume_one(items),
            // If one part decides everything, that is what failed.
            Expr::And(items) if test.index() < self.next => {
                let mut open = tree.items[items.range()].iter().filter(|&&item| !self.is_certain(item, true));
                if let (Some(&only), None) = (open.next(), open.next()) {
                    self.assume_facts(only, false);
                }
            }
            Expr::Compare(CompareOp::Is | CompareOp::Eq, value, constant)
                if let Expr::Bool(constant) = tree[constant] =>
            {
                self.rule_out(value, What::NotBool(constant != holds));
            }
            Expr::Compare(op, left, right) if self.typed_value(left).is_some() || self.typed_value(right).is_some() => {
                for (side, class) in [(left, right), (right, left)] {
                    if holds == matches!(op, CompareOp::Is | CompareOp::Eq)
                        && let Some(value) = self.typed_value(side)
                    {
                        self.assume_class(value, class, true);
                        self.assume_no_bool(value, class);
                    }
                }
            }
            Expr::Compare(op, value, constant) if test.index() < self.next => {
                if let Some((members, is_in)) = self.members_in(op, constant)
                    && let Ty::Class(class) = self.out.types[value.index()]
                {
                    let all = 0..tree.classes[class as usize].members as u16;
                    let others = all.filter(|number| members.contains(number) == (holds != is_in));
                    others.for_each(|number| self.rule_out(value, What::NotMember(number)));
                }
            }
            Expr::Call { callee, args } if callee == Sym::of(if holds { Builtin::Any } else { Builtin::All }) => {
                if let [Arg { value, .. }] = tree.args[args.range()] {
                    self.assume_round(value, holds);
                }
            }
            Expr::Call { callee, args } if callee == Sym::of(Builtin::IsInstance) => {
                if let [value, classes] = tree.args[args.range()] {
                    self.assume_class(value.value, classes.value, holds);
                }
            }
            Expr::Call { .. } | Expr::Method { .. } if tree.has_guards => self.assume_guard(test, holds),
            _ => {}
        }
    }

    /// Notes what a variable is that a test set.
    fn know_set(&mut self, target: Name, value: ExprId) {
        if value.index() < self.next
            && let Some(declared) = self.type_of_name(target.sym)
            && let Some(class) = self.learned(declared, self.out.types[value.index()])
        {
            self.know_variable(target.sym, class);
        }
    }

    /// The same for one of several tests. It can call something that changes what those before it
    /// were about, or set it.
    fn assume_next(&mut self, test: ExprId, holds: bool) {
        if !self.flow.facts.is_empty() {
            let (tree, exprs) = (self.tree, self.tree.first_of(test)..test.index() + 1);
            for set in tree.named_in(exprs.start, exprs.end) {
                let name = tree.named_by(set).0.sym;
                let paths = &self.paths;
                self.flow.facts.retain(|fact| !paths.steps(fact.path).any(|of| of == Step::Variable(name)));
            }
            self.forget_called_in(exprs);
        }
        self.assume_facts(test, holds);
    }

    /// What is equal to a text or a number isn't `None`. An `__eq__` of the program could say something else.
    fn assume_equal(&mut self, left: ExprId, right: ExprId, is_in: bool) {
        let (Some(one), Some(other)) = (self.compared_type(left), self.compared_type(right)) else { return };
        let known = &self.out.known;
        let is_other = |&ty: &Ty| match ty {
            Ty::Int | Ty::Float | Ty::Bool | Ty::Str => true,
            Ty::List(_) | Ty::Tuple(_) | Ty::Dict(_) | Ty::Set(_) => true,
            Ty::Class(_) => !known.any_special(ty, Sym::EQ),
            _ => false,
        };
        let [is_left, is_right] = match is_in {
            true => {
                let mut items = known.parts(other).unwrap_or_default().to_vec();
                items.extend(known.item(other));
                [!items.is_empty() && items.iter().all(is_other), false]
            }
            false => [is_other(&other), is_other(&one)],
        };
        for (value, ty, holds) in [(left, one, is_left), (right, other, is_right)] {
            if holds
                && matches!(ty, Ty::Maybe(_))
                && let Some(path) = self.path(value)
            {
                let is_shared = self.paths.steps(path).any(|step| self.is_shared(step));
                self.flow.ended.retain(|ended| ended.0 != path);
                self.flow.facts.push(Fact { path, what: if is_shared { What::Equal } else { What::Something } });
            }
        }
    }

    /// The type of one side of a test. In `x + 1 if x == 3 else 0`, the test comes after what depends on it.
    fn compared_type(&mut self, value: ExprId) -> Option<Ty> {
        match self.tree[value] {
            Expr::Int(_) => Some(Ty::Int),
            Expr::Float(_) => Some(Ty::Float),
            Expr::Str(_) => Some(Ty::Str),
            _ => match self.member(value) {
                Some((class, _)) => Some(Ty::Class(class)),
                None => self.type_now(value),
            },
        }
    }

    /// A `bool` is an `int` for `isinstance`, but not after `type(value) is int`.
    fn assume_no_bool(&mut self, value: ExprId, class: ExprId) {
        let Some(path) = self.path(value).filter(|_| self.tested_classes(class) == [Ty::BuiltIn(Builtin::Int)]) else {
            return;
        };
        let is_it = |fact: &&mut Fact| fact.path == path;
        if let Some(Fact { what: What::Is(ty), .. }) = self.flow.facts.iter_mut().rev().find(is_it)
            && matches!(self.out.known.choices(*ty)[..], [Ty::Bool, Ty::Int] | [Ty::Int, Ty::Bool])
        {
            *ty = Ty::Int;
        }
    }

    /// The class that the library asks for if it means all that are below `dict` in Python, and no
    /// value of this type is of one of those.
    pub(crate) fn lacks_dictionaries(&self, ty: Option<Ty>, classes: ExprId) -> Option<u16> {
        let known = &self.out.known;
        let Ty::Type(class) = *self.named_classes(classes).first()? else { return None };
        let all = known.with_built_in(Ty::Type(class));
        let is_it = known.is_for_dictionaries(Ty::Type(class)) && known.split(ty?, &all, true).is_empty();
        is_it.then_some(class)
    }

    /// Notes what a value is after `isinstance`, or what it can't be if that said no.
    fn assume_class(&mut self, value: ExprId, classes: ExprId, holds: bool) {
        // In `len(x) if isinstance(x, dict) else 0`, the test comes after what depends on it.
        if classes.index() >= self.next
            && let Some(now) = self.type_now(value)
        {
            self.find_stand_ins(now, classes);
        }
        let wanted = self.tested_classes(classes);
        if !holds && matches!(self.out.types[classes.index()], Ty::ClassOf(_)) {
            // It can still be one of the class that this one is based on.
            return;
        }
        let now = self.type_now(value);
        let path = self.path(value);
        if !holds && let Some(now) = now {
            let is_anything = self.out.known.anything(now).is_some();
            if let Some(path) = path
                && (is_anything || matches!(self.out.known.sure(now), Ty::Class(_)))
            {
                // It can still be anything else, or have another class below its own.
                self.flow.facts.extend(wanted.iter().map(|&ty| Fact { path, what: What::IsNot(ty) }));
            }
            if is_anything {
                return;
            }
        }
        if holds && let Some(class) = self.lacks_dictionaries(now, classes) {
            return self.know(value, Some(Ty::Class(class)));
        }
        let ty = match (now, &wanted[..]) {
            (Some(now), _) if now != Ty::Unknown && !wanted.is_empty() => {
                let before = self.out.known.alternatives(now);
                let mut left = self.out.known.split(now, &wanted, holds);
                if left.is_empty() && (holds || !matches!(now, Ty::Maybe(_))) {
                    // This never runs, but it was written for something. What is known is wrong there.
                    let declared = self.expected(value).unwrap_or(now);
                    left = self.out.known.split(declared, &wanted, holds);
                    self.flow.facts.retain(|fact| Some(fact.path) != path || !matches!(fact.what, What::Is(_)));
                }
                if left.is_empty() && matches!(now, Ty::Maybe(_)) {
                    self.flow.facts.extend(path.map(|path| Fact { path, what: What::Nothing }));
                }
                if holds && let Some(path) = path {
                    left = self.without_excluded(path, left);
                }
                // An `object` can be all of them, but it has none of their attributes.
                let is_news = left != before || self.out.known.anything(now).is_some();
                Some(left).filter(|left| !left.is_empty() && is_news).map(|left| self.union_of(&left))
            }
            // It is in code that nobody checked yet.
            (_, &[Ty::Type(class)]) if holds && self.counted_as(class).is_none() => Some(Ty::Class(class)),
            _ => None,
        };
        let ty = ty.filter(|&ty| ty != Ty::Unknown);
        if holds {
            return self.know(value, ty);
        }
        if let (Some(ty), Some(path)) = (ty, path) {
            self.flow.facts.push(Fact { path, what: What::Is(ty) });
        }
    }

    /// Leaves out what earlier tests have excluded: after one for `bool`, an `int` is no `bool`.
    fn without_excluded(&mut self, path: u32, types: Vec<Ty>) -> Vec<Ty> {
        let facts = self.flow.facts.iter().filter(|fact| fact.path == path);
        let excluded: Vec<Ty> =
            facts.filter_map(|fact| if let What::IsNot(ty) = fact.what { Some(ty) } else { None }).collect();
        if excluded.is_empty() || types.is_empty() {
            return types;
        }
        let all = self.union_of(&types);
        let left = self.out.known.split(all, &excluded, false);
        if left.is_empty() { types } else { left }
    }

    /// Notes what a value of a union can't be after a pattern for several parts didn't fit.
    fn rule_out_fitting(&mut self, value: ExprId, how: Fit, parts: u16) {
        let Some(now) = self.type_now(value) else { return };
        if !matches!(self.out.known.sure(now), Ty::Union(_)) {
            return;
        }
        let before = self.out.known.alternatives(now);
        let mut fitting = self.out.known.fitting(now, how, parts);
        fitting.retain(|&ty| self.always_fits(value, ty, how, parts));
        let left: Vec<Ty> = before.iter().copied().filter(|ty| !fitting.contains(ty)).collect();
        if left.is_empty() && matches!(now, Ty::Maybe(_)) {
            let path = self.path(value);
            self.flow.facts.extend(path.map(|path| Fact { path, what: What::Nothing }));
        } else if !left.is_empty() && left != before {
            let (ty, path) = (self.union_of(&left), self.path(value));
            self.flow.facts.extend(path.map(|path| Fact { path, what: What::Is(ty) }));
        }
    }

    /// Whether every value of one of the [`Types::fitting`] types does fit.
    fn always_fits(&mut self, value: ExprId, ty: Ty, how: Fit, parts: u16) -> bool {
        match ty {
            Ty::Tuple(_) => true,
            ty if self.out.known.kind(ty) == Some(Kind::Dict) => how == Fit::Mapping,
            ty if self.out.known.kind(ty).is_some_and(Kind::is_sequence) && how == Fit::AtLeast => {
                (0..parts).all(|length| self.is_known(value, What::NotLength(length)))
            }
            _ => false,
        }
    }

    /// What holds if at least one of several tests does.
    fn assume_one(&mut self, items: List) {
        let start = self.flow.facts.clone();
        let mut all: Option<Vec<Fact>> = None;
        for &item in &self.tree.items[items.range()] {
            // Those before it failed.
            let before = self.flow.facts.clone();
            self.assume_next(item, true);
            let mut here = std::mem::replace(&mut self.flow.facts, before);
            if let Expr::Compare(CompareOp::Is, value, none) = self.tree[item]
                && matches!(self.tree[none], Expr::NoneValue)
                && let Some(path) = self.path(value)
            {
                // Whatever else was known is about a value that isn't `None`.
                here.retain(|fact| fact.path != path);
                here.push(Fact { path, what: What::Nothing });
            }
            all = Some(match all {
                Some(all) => self.common_facts(&all, &here),
                None => here,
            });
            self.assume_next(item, false);
        }
        self.flow.facts = all.unwrap_or(start);
    }

    /// What holds on both of two ways to a point.
    pub(crate) fn common_facts(&mut self, one: &[Fact], other: &[Fact]) -> Vec<Fact> {
        let mut both: Vec<Fact> = one.iter().copied().filter(|fact| other.contains(fact)).collect();
        let last = |facts: &[Fact], path: u32| {
            let types = facts.iter().rev().filter(|fact| fact.path == path);
            types.filter_map(|fact| if let What::Is(ty) = fact.what { Some(ty) } else { None }).next()
        };
        for fact in one {
            let What::Is(ty) = fact.what else { continue };
            if both.contains(fact) || last(one, fact.path) != Some(ty) {
                continue;
            }
            // Each of them can be a part of the same union.
            if let Some(found) = last(other, fact.path)
                && let joined = self.union_of(&[ty, found])
                && joined != Ty::Unknown
            {
                both.push(Fact { path: fact.path, what: What::Is(joined) });
            }
        }
        // If it is `None` on one way, the other one says what else it can be.
        for (one, other) in [(one, other), (other, one)] {
            for nothing in one.iter().filter(|fact| fact.what == What::Nothing && !other.contains(fact)) {
                let types = last(other, nothing.path).filter(|_| last(one, nothing.path).is_none());
                both.extend(types.map(|ty| Fact { path: nothing.path, what: What::Is(ty) }));
            }
        }
        both
    }

    /// The type of a value at this point, even if it comes later in the code.
    pub(crate) fn type_now(&mut self, value: ExprId) -> Option<Ty> {
        if value.index() < self.next {
            return Some(self.out.types[value.index()]);
        }
        let declared = self.expected(value)?;
        Some(self.path(value).map_or(declared, |path| self.narrowed_path(path, declared)))
    }

    /// The enum and the number of a member that is written as `Color.RED`.
    pub(crate) fn member(&self, id: ExprId) -> Option<(u16, u16)> {
        let tree = self.tree;
        let Expr::Call { callee, args } = tree[id] else { return None };
        let Use::Class(class) = self.out.scope.get(callee) else { return None };
        let [Arg { value, .. }] = tree.args[args.range()] else { return None };
        let of = &tree.classes[class as usize];
        // A flag can have other values than those of its members.
        let number = tree.literal_int(value).filter(|_| of.members > 0 && !of.is_flag)?;
        Some((class, number as u16))
    }

    /// The members of an enum that a test compares with, and whether it asks if the value is one of
    /// them, or if it isn't.
    fn members_in(&self, op: CompareOp, with: ExprId) -> Option<(Vec<u16>, bool)> {
        let tree = self.tree;
        let member = |id| {
            let (class, number) = self.member(id)?;
            let is_plain = self.out.known.classes[class as usize].method(Sym::EQ).is_none();
            is_plain.then_some(number)
        };
        Some(match (op, tree[with]) {
            (CompareOp::Is | CompareOp::Eq, _) => (vec![member(with)?], true),
            (CompareOp::IsNot | CompareOp::Ne, _) => (vec![member(with)?], false),
            (CompareOp::In | CompareOp::NotIn, Expr::Tuple(all) | Expr::List(all) | Expr::Set(all)) => {
                let all = tree.items[all.range()].iter().map(|&item| member(item)).collect::<Option<_>>()?;
                (all, op == CompareOp::In)
            }
            _ => return None,
        })
    }

    /// The value of `(target := value)`.
    pub(crate) fn set_name(&mut self, target: Name, value: ExprId) -> Ty {
        self.assign(target, value);
        let paths = std::mem::take(&mut self.paths);
        let is_about = |fact: &Fact| paths.steps(fact.path).any(|step| step == Step::Variable(target.sym));
        self.facts_around().for_each(|facts| facts.retain(|fact| !is_about(fact)));
        self.paths = paths;
        self.out.types[value.index()]
    }

    /// `any(... for ...)` only holds after a round where the item does, and that was the last one.
    /// What a `:=` set there is still the same. The variables of the comprehension are gone.
    fn assume_round(&mut self, id: ExprId, holds: bool) {
        let mut at = id;
        while let Expr::Comprehension { test, item, .. } = self.tree[at] {
            if let Some(test) = test {
                self.assume_sets(test, true);
            }
            at = item;
        }
        if at == id || at.index() >= self.next {
            return;
        }
        self.assume_sets(at, holds);
        match self.tree[at] {
            Expr::SetName { .. } if holds => self.know(at, None),
            Expr::Compare(CompareOp::IsNot, set, none)
                if matches!((self.tree[set], self.tree[none]), (Expr::SetName { .. }, Expr::NoneValue)) && holds =>
            {
                self.know(set, None);
            }
            _ => {}
        }
    }

    /// Notes which variables are certainly set after a test with this answer.
    #[cold]
    fn assume_sets(&mut self, test: ExprId, holds: bool) {
        if test.index() < self.next {
            for name in self.sure_sets(test, holds) {
                if !self.outer.contains(&name.sym) {
                    let number = self.slot(name);
                    self.flow.set(number, self.at);
                }
            }
        }
    }

    fn sure_sets(&self, test: ExprId, holds: bool) -> Vec<Name> {
        let tree = self.tree;
        let from = tree.first_of(test);
        if !tree.has_named_in(from, test.index() + 1) {
            return vec![];
        }
        match tree[test] {
            Expr::Unary(UnaryOp::Not, inner) => self.sure_sets(inner, !holds),
            Expr::And(items) | Expr::Or(items) => {
                let items = &tree.items[items.range()];
                if holds == matches!(tree[test], Expr::And(_)) {
                    // All of them ran, and gave the same answer.
                    return items.iter().flat_map(|&item| self.sure_sets(item, holds)).collect();
                }
                // One of them decided. Those before it had the other answer.
                let (mut before, mut sure): (Vec<Name>, Option<Vec<Name>>) = (vec![], None);
                for &item in items {
                    let mut here = before.clone();
                    here.extend(self.sure_sets(item, holds));
                    match &mut sure {
                        Some(sure) => sure.retain(|name| here.iter().any(|other| other.sym == name.sym)),
                        None => sure = Some(here),
                    }
                    before.extend(self.sure_sets(item, !holds));
                }
                sure.unwrap_or_default()
            }
            _ => {
                // Not if it is in a part of a part that may not run.
                let is_apart = |set: ExprId| {
                    tree.guards.iter().any(|g| (g.from..=g.to).contains(&set) && g.from.index() >= from && g.to < test)
                };
                let sets = tree.named_in(from, test.index() + 1);
                sets.filter(|&set| !is_apart(set)).map(|set| tree.named_by(set).0).collect()
            }
        }
    }

    /// The type of a value that is compared with `None`. What an earlier test said about an
    /// attribute may not hold any more, and this asks again.
    pub(crate) fn asked_again(&mut self, id: ExprId) -> Ty {
        let now = self.out.types[id.index()];
        if let Expr::Attribute { .. } | Expr::Item { .. } = self.tree[id]
            && let Some(declared @ Ty::Maybe(_)) = self.expected(id)
        {
            self.out.types[id.index()] = declared;
            return declared;
        }
        now
    }

    /// Notes that a path isn't `None`, and maybe which class it has.
    pub(crate) fn know(&mut self, id: ExprId, class: Option<Ty>) {
        // What comes later in the code has no type yet.
        let is_open = class.is_some() || id.index() >= self.next || self.can_be_narrow(self.out.types[id.index()]);
        if is_open && let Some(path) = self.path(id) {
            self.add_fact(path, class);
        }
    }

    pub(crate) fn know_variable(&mut self, name: Sym, class: Option<Ty>) {
        let path = self.paths.variable(name);
        self.add_fact(path, class);
    }

    /// The variable is `None`, whatever its type says.
    pub(crate) fn know_nothing(&mut self, name: Sym) {
        let path = self.paths.variable(name);
        self.flow.facts.push(Fact { path, what: What::Nothing });
    }

    pub(crate) fn know_pattern(&mut self, name: Sym, what: What) {
        let path = self.paths.variable(name);
        self.flow.facts.push(Fact { path, what });
    }

    pub(crate) fn pattern_at(&self, path: u32) -> Option<u32> {
        self.flow.facts.iter().rev().find_map(|fact| match fact.what {
            What::Fits(number) if fact.path == path => Some(number),
            _ => None,
        })
    }

    pub(crate) fn add_fact(&mut self, path: u32, class: Option<Ty>) {
        self.flow.facts.push(Fact { path, what: What::Something });
        if let Some(class) = class {
            self.flow.ended.retain(|ended| ended.0 != path);
            self.flow.facts.push(Fact { path, what: What::Is(class) });
        }
    }

    pub(crate) fn is_known(&mut self, id: ExprId, what: What) -> bool {
        self.path(id).is_some_and(|path| self.flow.facts.contains(&Fact { path, what }))
    }

    /// Notes what a value isn't, because a test for it failed.
    pub(crate) fn rule_out(&mut self, id: ExprId, what: What) {
        if id.index() < self.next
            && let Some(path) = self.path(id)
        {
            self.flow.facts.push(Fact { path, what });
            self.has_fleeting |= what.is_fleeting();
        }
    }

    /// Whether this is a variable that only this function sets, or the code of the module.
    pub(crate) fn is_own_variable(&self, id: ExprId) -> bool {
        let Expr::Name(name) = self.tree[id] else { return false };
        let is_own = self.own_number(name).is_some_and(|own| !self.variables[own as usize].outer);
        is_own && (self.current.is_some() || !self.is_global_somewhere(name))
    }

    /// Forgets what only holds until something runs that could change it.
    #[inline]
    pub(crate) fn forget_fleeting(&mut self) {
        if self.has_fleeting {
            self.has_fleeting = false;
            let around = self.guards.iter_mut().map(|around| &mut around.1);
            for facts in around.chain([&mut self.flow.facts]) {
                // Nothing else can change a variable that only this function has.
                let is_own = |name| self.locals.get(name).is_some_and(|own| !self.variables[own as usize].outer);
                facts.retain(|fact| {
                    let step = self.paths.all[fact.path as usize].1;
                    !fact.what.is_fleeting()
                        || self.current.is_some() && matches!(step, Step::Variable(name) if is_own(name))
                });
            }
        }
    }

    /// Whether a test can only have this answer, because of the types and the tests before it.
    /// It must be the one that was just checked.
    pub(crate) fn is_certain(&mut self, test: ExprId, holds: bool) -> bool {
        let tree = self.tree;
        let known = &self.out.known;
        match tree[test] {
            Expr::Take { .. } => holds,
            Expr::Bool(value) => value == holds,
            Expr::Unary(UnaryOp::Not, inner) => self.is_certain(inner, !holds),
            Expr::And(items) if holds => tree.items[items.range()].iter().all(|&item| self.is_certain(item, true)),
            Expr::Or(items) if holds => self.is_one_certain(items, true),
            Expr::Or(items) => tree.items[items.range()].iter().all(|&item| self.is_certain(item, false)),
            Expr::And(items) => self.is_one_certain(items, false),
            Expr::Fits { value, .. } if self.out.asked_too.contains_key(&test) => {
                let ty = self.out.types[value.index()];
                let is_open = matches!(ty, Ty::Maybe(_)) || known.anything(ty).is_some();
                holds && !is_open && known.split(ty, &self.tested_classes(test), false).is_empty()
            }
            Expr::Fits { value, how, parts } if holds => {
                self.always_fits(value, self.out.types[value.index()], how, parts)
            }
            Expr::Call { callee, args } if holds && callee == Sym::of(Builtin::IsInstance) => {
                let [value, classes] = tree.args[args.range()] else { return false };
                let ty = self.out.types[value.value.index()];
                let is_open = matches!(ty, Ty::Maybe(_) | Ty::Unknown | Ty::None);
                !is_open && known.split(ty, &self.tested_classes(classes.value), false).is_empty()
            }
            Expr::Call { callee, args } if callee == Sym::of(Builtin::IsInstance) => {
                let [value, classes] = tree.args[args.range()] else { return false };
                self.is_never_one_of(self.out.types[value.value.index()], classes.value)
            }
            Expr::Compare(op @ (CompareOp::Is | CompareOp::IsNot), value, none)
                if matches!(tree[none], Expr::NoneValue) =>
            {
                let can_be = matches!(self.out.types[value.index()], Ty::Maybe(_) | Ty::None | Ty::Unknown);
                if holds == (op == CompareOp::Is) { self.is_known(value, What::Nothing) } else { !can_be }
            }
            Expr::Compare(CompareOp::Is | CompareOp::Eq, value, constant) if holds => match tree[constant] {
                Expr::Bool(wanted) => {
                    self.out.types[value.index()] == Ty::Bool && self.is_known(value, What::NotBool(!wanted))
                        || self.is_last_literal(test, holds)
                }
                _ => self.is_last_member(test, holds) || self.is_last_literal(test, holds),
            },
            Expr::Compare(..) => self.is_last_member(test, holds) || self.is_last_literal(test, holds),
            Expr::Name(_) if tree.has_literals => self.is_literal_truth(test, holds),
            _ => false,
        }
    }

    /// Whether one of several tests has this answer for certain, once those before it have the other.
    fn is_one_certain(&mut self, items: List, holds: bool) -> bool {
        let known = self.flow.facts.len();
        let is_certain = self.tree.items[items.range()].iter().any(|&item| {
            let is_certain = self.is_certain(item, holds);
            if !self.tree.has_named_in(self.tree.first_of(item), item.index() + 1) {
                self.assume(item, !holds);
            }
            is_certain
        });
        self.flow.facts.truncate(known);
        is_certain
    }

    /// The members of an enum that no test of this statement asks for, if that is what it is about.
    pub(crate) fn missing_members(&mut self, stmt: StmtId) -> Option<String> {
        let tree = self.tree;
        let StmtKind::If { test, .. } = tree[stmt].kind else { return None };
        if let Expr::Call { callee, args } = tree[test]
            && callee == Sym::of(Builtin::IsInstance)
            && let [value, classes] = tree.args[args.range()]
            && self.out.known.is_union(self.out.types[value.value.index()])
        {
            let known = &self.out.known;
            let left = known.split(self.out.types[value.value.index()], &self.tested_classes(classes.value), false);
            let names: Vec<String> = left.iter().map(|&ty| format!("`{}`", known.name(ty))).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            return (!names.is_empty()).then(|| typhon_base::listed(&names, "or"));
        }
        if let Some(missing) = self.missing_literals(test) {
            return Some(missing);
        }
        let Expr::Compare(op, value, with) = tree[test] else { return None };
        self.members_in(op, with)?;
        let Ty::Class(class) = self.out.types[value.index()] else { return None };
        let mut missing = self.members_left(value);
        const MOST: usize = 3;
        if missing.is_empty() || missing.len() == tree.classes[class as usize].members as usize {
            return None;
        }
        if missing.len() > MOST {
            let others = missing.split_off(MOST - 1).len();
            missing.push(format!("{others} other members"));
        }
        let missing: Vec<&str> = missing.iter().map(String::as_str).collect();
        Some(typhon_base::listed(&missing, "or"))
    }

    /// The members of an enum that no test has ruled out for a value.
    pub(crate) fn members_left(&mut self, value: ExprId) -> Vec<String> {
        let Ty::Class(class) = self.out.known.sure(self.out.types[value.index()]) else { return vec![] };
        let all = 0..self.tree.classes[class as usize].members;
        let left: Vec<u32> = all.filter(|&n| !self.is_known(value, What::NotMember(n as u16))).collect();
        left.into_iter().map(|number| format!("`{}`", self.member_text(class, number))).collect()
    }

    /// `Color.RED`
    pub(crate) fn member_text(&self, class: u16, number: u32) -> String {
        let (tree, class) = (self.tree, &self.tree.classes[class as usize]);
        let mut names = tree.members[class.names.range()].iter();
        let name = names.find(|name| name.1 == number).expect("every member has a name").0;
        format!("{}.{}", tree.name(class.name), tree.name(name))
    }

    /// Whether a test asks for all members of an enum that a value can still be.
    fn is_last_member(&mut self, test: ExprId, holds: bool) -> bool {
        let Expr::Compare(op, value, with) = self.tree[test] else { return false };
        let Ty::Class(class) = self.out.types[value.index()] else { return false };
        let count = self.tree.classes[class as usize].members as u16;
        let Some((members, is_in)) = self.members_in(op, with).filter(|_| count > 0) else { return false };
        let known = (0..count).filter(|number| !self.is_known(value, What::NotMember(*number)));
        let open: Vec<u16> = known.collect();
        match holds == is_in {
            true => open.iter().all(|number| members.contains(number)),
            false => !open.iter().any(|number| members.contains(number)),
        }
    }

    /// Forgets what is known about a variable, or about every attribute with this name.
    pub(crate) fn forget(&mut self, changed: Step) {
        self.forget_all(|step| step == changed);
    }

    fn forget_all(&mut self, is_changed: impl Fn(Step) -> bool) {
        let paths = &self.paths;
        if !self.flow.facts.is_empty() {
            self.flow.facts.retain(|fact| !paths.steps(fact.path).any(&is_changed));
        }
    }

    pub(crate) fn forget_variable(&mut self, name: Sym) {
        self.forget(Step::Variable(name));
    }

    /// Forgets what else could be known about an attribute or an item that gets a new value.
    ///
    /// Another path can lead to the same place, and then something that was there may be `None`
    /// now. That is as rare as a call that does this, so compiled code looks again for both.
    pub(crate) fn forget_place(&mut self, place: ExprId) {
        if self.flow.facts.is_empty() {
            return;
        }
        let own = self.path(place);
        let changed = match self.tree[place] {
            Expr::Attribute { name, .. } => Some(Step::Attribute(name)),
            Expr::Item { index, .. } => self.step_to(index).filter(|step| matches!(step, Step::Key(_))),
            _ => return,
        };
        if let Expr::Attribute { object, name } = self.tree[place]
            && self.is_class_itself(object)
        {
            // Its subclasses and objects show the same value.
            return self.forget(Step::Attribute(name));
        }
        let is_changed = |step: Step| changed.map_or(step.is_item(), |changed| step == changed);
        let paths = &self.paths;
        self.flow.facts.retain(|fact| match fact.what {
            What::Something => own.is_none_or(|own| !paths.is_in(fact.path, own)),
            _ => !paths.steps(fact.path).any(is_changed),
        });
    }

    /// Whether something is a class and not an object. Code ahead has no types yet.
    fn is_class_itself(&self, id: ExprId) -> bool {
        matches!(self.out.types[id.index()], Ty::Type(_) | Ty::ClassOf(_))
            || matches!(self.tree[id], Expr::Name(sym)
                if matches!(self.locals.resolve(&self.out.scope, sym), Use::Class(_)))
    }

    /// The same for all items of everything.
    pub(crate) fn forget_items(&mut self) {
        self.forget_all(Step::is_item);
    }

    /// Forgets what holds before a loop, but may not when it comes back to its start.
    pub(crate) fn enter_rounds(&mut self, target: Option<Name>, test: Option<ExprId>, (body, other): (StmtId, StmtId)) {
        self.forget_called_until(other);
        if self.ahead >= MOST_AHEAD {
            self.forget_changes(body, other);
            return target.map_or((), |target| self.forget_variable(target.sym));
        }
        self.ahead += 1;
        while !self.flow.facts.is_empty() {
            let before = self.flow.facts.clone();
            test.inspect(|&test| self.assume(test, true));
            target.inspect(|target| self.forget_variable(target.sym));
            let mut ends = Ends::default();
            self.look_ahead(body, other, &mut ends);
            let mut after = before.clone();
            for facts in ends.rounds.iter().chain(ends.reaches_end.then_some(&self.flow.facts)) {
                after.retain(|fact| facts.contains(fact));
            }
            let is_same = after == before;
            self.flow.facts = after;
            if is_same {
                break;
            }
        }
        self.ahead -= 1;
    }

    /// Follows the facts through code that nobody checked yet, so there are no types.
    fn look_ahead(&mut self, first: StmtId, end: StmtId, ends: &mut Ends) {
        ends.reaches_end = true;
        let mut at = first;
        while at < end && ends.reaches_end {
            self.look_at(at, ends);
            at = self.tree[at].end;
        }
    }

    fn look_at(&mut self, id: StmtId, ends: &mut Ends) {
        let (body, end) = (StmtId(id.0 + 1), self.tree[id].end);
        match self.tree[id].kind {
            StmtKind::Assign { target, value }
            | StmtKind::AssignSame { target, value }
            | StmtKind::Declare { target, value: Some(value), .. } => {
                let is_there = self.is_there(value);
                self.forget_variable(target.sym);
                if is_there {
                    self.know_variable(target.sym, None);
                }
            }
            StmtKind::Named { target, .. } => self.forget_variable(target.sym),
            StmtKind::Put { place, value } | StmtKind::PutSame { place, value } => {
                let is_there = self.is_there(value);
                self.forget_place(place);
                if is_there {
                    self.know(place, None);
                }
            }
            StmtKind::Together { .. } => {
                // All values are there before the first target gets one.
                let parts = (body.0..end.0).map(|part| self.tree[StmtId(part)].kind).collect::<Vec<_>>();
                let is_there = |checker: &mut Self, part: &StmtKind| match *part {
                    StmtKind::Assign { value, .. } | StmtKind::Put { value, .. } => checker.is_there(value),
                    _ => false,
                };
                let there: Vec<bool> = parts.iter().map(|part| is_there(self, part)).collect();
                self.forget_changes(body, end);
                for (part, _) in parts.iter().zip(there).filter(|part| part.1) {
                    match *part {
                        StmtKind::Assign { target, .. } => self.know_variable(target.sym, None),
                        StmtKind::Put { place, .. } => self.know(place, None),
                        _ => {}
                    }
                }
            }
            StmtKind::If { test, other } => {
                // Its test can set something.
                self.tree.stmts[body.0 as usize..].iter().map_while(|stmt| stmt.kind.named()).for_each(|name| {
                    self.forget_variable(name.sym);
                });
                let before = self.flow.facts.clone();
                self.assume(test, true);
                self.look_ahead(body, other, ends);
                let then = std::mem::replace(&mut self.flow.facts, before);
                let then_ends = ends.reaches_end;
                self.assume(test, false);
                self.look_ahead(other, end, ends);
                match (then_ends, ends.reaches_end) {
                    (true, true) => self.flow.facts.retain(|fact| then.contains(fact)),
                    (true, false) => self.flow.facts = then,
                    _ => {}
                }
                ends.reaches_end |= then_ends;
            }
            StmtKind::While { .. } | StmtKind::For { .. } => self.look_at_loop(id, ends),
            StmtKind::Assert { test, .. } => self.assume(test, true),
            StmtKind::Return(_) | StmtKind::Raise { .. } => ends.reaches_end = false,
            StmtKind::Break => {
                ends.breaks.push(self.flow.facts.clone());
                ends.reaches_end = false;
            }
            StmtKind::Continue => {
                ends.rounds.push(self.flow.facts.clone());
                ends.reaches_end = false;
            }
            // What stays true no matter what happens inside is good enough for the others.
            _ => {
                self.forget_changes(id, end);
                let inside = &self.tree.stmts[id.0 as usize..end.0 as usize];
                if inside.iter().any(|stmt| matches!(stmt.kind, StmtKind::Continue)) {
                    ends.rounds.push(self.flow.facts.clone());
                }
                if inside.iter().any(|stmt| matches!(stmt.kind, StmtKind::Break)) {
                    ends.breaks.push(self.flow.facts.clone());
                }
            }
        }
    }

    fn look_at_loop(&mut self, id: StmtId, ends: &mut Ends) {
        let (body, end) = (StmtId(id.0 + 1), self.tree[id].end);
        let (target, test, other) = match self.tree[id].kind {
            StmtKind::While { test, other, .. } => (None, Some(test), other),
            StmtKind::For { target, other, .. } => (Some(target), None, other),
            _ => unreachable!("only called for loops"),
        };
        let around = self.rounds.len();
        if let StmtKind::For { target, items, .. } = self.tree[id].kind {
            let item = self.expected_item(items);
            self.note_round(target, item, (body, other));
        }
        self.enter_rounds(target, test, (body, other));
        let start = self.flow.facts.clone();
        // The rounds are known now. This one is for the `break`.
        test.inspect(|&test| self.assume(test, true));
        target.inspect(|target| self.forget_variable(target.sym));
        let mut inner = Ends::default();
        self.look_ahead(body, other, &mut inner);
        self.rounds.truncate(around);
        self.flow.facts = start;
        test.inspect(|&test| self.assume(test, false));
        self.look_ahead(other, end, ends);
        if test.is_some_and(|test| self.tree.literal_truth(test) == Some(true)) {
            ends.reaches_end = false;
        }
        for facts in inner.breaks {
            if ends.reaches_end {
                self.flow.facts.retain(|fact| facts.contains(fact));
            } else {
                self.flow.facts = facts;
            }
            ends.reaches_end = true;
        }
    }

    /// Notes what the variables of a loop are in code ahead, unless something else sets them too.
    pub(crate) fn note_round(&mut self, target: Name, item: Option<Ty>, (body, other): (StmtId, StmtId)) {
        let tree = self.tree;
        let times_set = |name: Name| {
            let inside = tree.stmts[body.0 as usize..other.0 as usize].iter();
            inside.filter(|stmt| stmt.kind.sets().is_some_and(|(set, _)| set.sym == name.sym)).count()
        };
        let Some(item) = item.filter(|_| times_set(target) == 0) else { return };
        self.rounds.push((target.sym, item));
        // `for a, b in items` takes each item apart first.
        if let StmtKind::Together { .. } = tree[body].kind {
            for part in &tree.stmts[body.0 as usize + 1..tree[body].end.0 as usize] {
                if let StmtKind::Assign { target, value } = part.kind
                    && times_set(target) == 1
                    && let Some(ty) = self.expected(value)
                {
                    self.rounds.push((target.sym, ty));
                }
            }
        }
    }

    /// What a loop in code ahead will go over.
    fn expected_item(&mut self, items: ExprId) -> Option<Ty> {
        let tree = self.tree;
        match tree[items] {
            Expr::Call { callee, args } if let Some(builtin) = self.built_in(callee) => {
                let given: Vec<ExprId> = tree.args[args.range()].iter().map(|arg| arg.value).collect();
                match (builtin, &given[..]) {
                    (Builtin::Range, _) => Some(Ty::Int),
                    (Builtin::Reversed | Builtin::Sorted | Builtin::Set | Builtin::List, &[items, ..]) => {
                        self.expected_item(items)
                    }
                    (Builtin::Enumerate, &[items, ..]) => {
                        let item = self.expected_item(items)?;
                        Some(self.out.known.tuple_of(vec![Ty::Int, item]))
                    }
                    (Builtin::Zip, given) => {
                        let parts = given.iter().map(|&items| self.expected_item(items)).collect::<Option<Vec<_>>>()?;
                        Some(self.out.known.tuple_of(parts))
                    }
                    _ => None,
                }
            }
            Expr::Method { name, args } => {
                let dict = self.expected(tree.args[args.start as usize].value)?;
                let (key, value) = self.out.known.entry(self.out.known.sure(dict))?;
                match self.tree.symbols.name(name) {
                    "keys" => Some(key),
                    "values" => Some(value),
                    "items" => Some(self.out.known.tuple_of(vec![key, value])),
                    _ => None,
                }
            }
            _ => self.item_by_type(self.expected(items)?),
        }
    }

    /// Whether a value certainly isn't `None` at this point of [`Checker::look_ahead`].
    fn is_there(&mut self, value: ExprId) -> bool {
        if let Some(values) = self.one_of(value) {
            return values.into_iter().all(|value| self.is_there(value));
        }
        if let Some((items, default)) = self.item_of(value) {
            let is_item = self.expected_item(items).is_some_and(is_always_there);
            return is_item && default.is_none_or(|default| self.is_there(default));
        }
        if self.is_something(value) {
            return true;
        }
        if let Some(path) = self.path(value)
            && self.flow.facts.iter().any(|fact| fact.path == path)
        {
            return true;
        }
        self.expected(value).is_some_and(is_always_there)
    }

    fn built_in(&self, callee: Sym) -> Option<Builtin> {
        let builtin = callee.builtin()?;
        matches!(self.locals.resolve(&self.out.scope, callee), Use::Builtin(_)).then_some(builtin)
    }

    /// The values that something is one of, whichever that turns out to be.
    fn one_of(&self, value: ExprId) -> Option<Vec<ExprId>> {
        let tree = self.tree;
        match tree[value] {
            Expr::IfElse { then, other, .. } => Some(vec![then, other]),
            Expr::And(items) => Some(tree.items[items.range()].to_vec()),
            Expr::Or(items) => tree.items[items.range()].last().map(|&last| vec![last]),
            Expr::Call { callee, args } if let Some(Builtin::Max | Builtin::Min) = self.built_in(callee) => {
                let values = tree.args[args.range()].iter().filter(|arg| arg.name.is_none()).map(|arg| arg.value);
                Some(values.collect()).filter(|values: &Vec<_>| values.len() > 1)
            }
            _ => None,
        }
    }

    /// What something takes an item of, and what it is if there is none: `next(items, None)`.
    fn item_of(&self, value: ExprId) -> Option<(ExprId, Option<ExprId>)> {
        let Expr::Call { callee, args } = self.tree[value] else { return None };
        let args = &self.tree.args[args.range()];
        let default = match self.built_in(callee)? {
            Builtin::Next => args.get(1),
            Builtin::Max | Builtin::Min => {
                args.iter().find(|arg| arg.name.is_some_and(|name| self.tree.name(name) == "default"))
            }
            _ => return None,
        };
        Some((args.first()?.value, default.map(|arg| arg.value)))
    }

    /// The type that a variable has by now.
    pub(crate) fn type_of_name(&self, sym: Sym) -> Option<Ty> {
        match self.locals.resolve(&self.out.scope, sym) {
            Use::Global(number) if self.current.is_some() => self.out.module[number as usize].ty,
            Use::Local(number) | Use::Global(number) => self.variables[number as usize].ty,
            _ => None,
        }
    }

    /// The type that a value will have, as far as its variables have one already.
    pub(crate) fn expected(&self, value: ExprId) -> Option<Ty> {
        let known = &self.out.known;
        match self.tree[value] {
            Expr::Name(sym) => {
                let round = self.rounds.iter().rev().find(|round| round.0 == sym);
                round.map(|round| round.1).or_else(|| self.type_of_name(sym))
            }
            Expr::Part { of, index, .. } => known.parts(known.sure(self.expected(of)?))?.get(index as usize).copied(),
            Expr::Attribute { object, name } => {
                let class = known.class(known.sure(self.expected(object)?))?;
                match class.member(name)? {
                    Member::Field(index) => class.fields[index as usize].ty,
                    Member::Method(function) if self.tree.functions[function as usize].kind == MethodKind::Property => {
                        self.out.signatures[function as usize].returns
                    }
                    _ => None,
                }
            }
            Expr::Item { object, index } if !self.out.is_slice(self.tree, index) => {
                match known.sure(self.expected(object)?) {
                    Ty::Str => Some(Ty::Str),
                    list @ Ty::List(_) => known.item(list),
                    dict @ Ty::Dict(_) => known.item_with(dict, self.key_text(index)),
                    tuple @ Ty::Tuple(_) => {
                        let (parts, at) = (known.parts(tuple)?, self.tree.literal_int(index)?);
                        parts.get(if at < 0 { at + parts.len() as i64 } else { at } as usize).copied()
                    }
                    _ => None,
                }
            }
            Expr::Method { name, args } if self.tree.symbols.name(name) == "pop" => {
                match known.sure(self.expected(self.tree.args[args.start as usize].value)?) {
                    whole @ (Ty::List(_) | Ty::Set(_)) => known.item(whole),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Forgets everything that code may change, wherever one leaves it.
    pub(crate) fn forget_changes(&mut self, first: StmtId, end: StmtId) {
        for index in first.0..end.0 {
            if self.flow.facts.is_empty() {
                return;
            }
            match self.tree[StmtId(index)].kind {
                StmtKind::Assign { target, value }
                | StmtKind::AssignSame { target, value }
                | StmtKind::Declare { target, value: Some(value), .. }
                    if self.is_something(value) =>
                {
                    // It stays something, but maybe of another class.
                    let (paths, name) = (&self.paths, Step::Variable(target.sym));
                    self.flow.facts.retain(|f| f.what == What::Something || !paths.steps(f.path).any(|s| s == name));
                }
                StmtKind::Update { target, op, .. }
                    if self.gives_something(&Side::ALL.map(|side| Sym::binary(op, side))) =>
                {
                    let (paths, name) = (&self.paths, Step::Variable(target.sym));
                    self.flow.facts.retain(|f| f.what == What::Something || !paths.steps(f.path).any(|s| s == name));
                }
                StmtKind::Assign { target, .. }
                | StmtKind::AssignSame { target, .. }
                | StmtKind::Declare { target, .. }
                | StmtKind::Update { target, .. }
                | StmtKind::Named { target, .. }
                | StmtKind::For { target, .. }
                | StmtKind::Forget(target) => self.forget_variable(target.sym),
                StmtKind::Except { name: Some(name), .. } => self.forget_variable(name.sym),
                StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } => self.forget_place(place),
                StmtKind::PutTyped { place, .. } | StmtKind::Delete(place) => self.forget_place(place),
                _ => {}
            }
        }
    }

    /// The type that a value will have in the loop that is about to start.
    fn expected_in_loop(&self, value: ExprId) -> Option<Ty> {
        match (self.tree[value], self.tree[self.at].kind) {
            (Expr::Name(name), StmtKind::For { target, items, .. }) if target.sym == name => {
                self.out.known.item(self.expected(items)?)
            }
            _ => self.expected(value),
        }
    }

    /// Whether every method with one of these names returns something else than `None`.
    fn gives_something(&self, names: &[Sym]) -> bool {
        let methods = self.out.known.classes.iter().flat_map(|class| &class.methods);
        methods
            .filter(|(name, _)| names.contains(name))
            .all(|&(_, function)| self.out.signatures[function as usize].returns.is_some_and(is_always_there))
    }

    /// Whether a value can't be `None`, as far as one can tell before it has a type.
    fn is_something(&self, value: ExprId) -> bool {
        let (value, part) = match self.tree[value] {
            Expr::Part { of, index, .. } => (of, Some(index as usize)),
            _ => (value, None),
        };
        let is_sure = |function: u32| {
            let returns = self.out.signatures[function as usize].returns;
            let returns = match part {
                Some(part) => returns.and_then(|whole| self.out.known.parts(whole)?.get(part).copied()),
                None => returns,
            };
            !matches!(returns, None | Some(Ty::None | Ty::Maybe(_)))
        };
        match self.tree[value] {
            // Anything can be in a part of these.
            _ if part.is_some() && !matches!(self.tree[value], Expr::Call { .. } | Expr::Method { .. }) => false,
            Expr::Dict(_) | Expr::Set(_) => true,
            Expr::List(_) | Expr::Tuple(_) | Expr::Comprehension { .. } => true,
            Expr::Int(_) | Expr::HugeInt(_) | Expr::Float(_) | Expr::Bool(_) => true,
            Expr::Str(_) | Expr::Bytes(_) | Expr::Join(_) | Expr::Fill { .. } | Expr::OtherParts { .. } => true,
            Expr::Compare(CompareOp::In | CompareOp::NotIn | CompareOp::Is | CompareOp::IsNot, ..) => true,
            Expr::Unary(UnaryOp::Not, _) => true,
            // An object can answer with anything.
            Expr::Binary(op, ..) => self.gives_something(&Side::ALL.map(|side| Sym::binary(op, side))),
            Expr::Unary(op, _) => self.gives_something(&[Sym::unary(op)]),
            Expr::Compare(op, ..) => self.gives_something(&[Sym::comparison(op)]),
            Expr::IfElse { .. } | Expr::And(_) | Expr::Or(_) => {
                self.one_of(value).is_some_and(|values| values.into_iter().all(|value| self.is_something(value)))
            }
            Expr::Call { callee, .. } => match self.locals.resolve(&self.out.scope, callee) {
                Use::Class(_) => part.is_none(),
                Use::Builtin(_) => {
                    part.is_none()
                        && match callee.builtin() {
                            Some(Builtin::Max | Builtin::Min) => self
                                .one_of(value)
                                .is_some_and(|values| values.into_iter().all(|value| self.is_something(value))),
                            Some(Builtin::Abs) => self.gives_something(&[Sym::ABS]),
                            Some(Builtin::Round) => self.gives_something(&[Sym::ROUND]),
                            Some(Builtin::Sum) => self.gives_something(&[Sym::ADD, Sym::RIGHT_ADD]),
                            Some(Builtin::Next | Builtin::Print | Builtin::Cast | Builtin::AssertType) | None => false,
                            _ => true,
                        }
                }
                Use::Function(function) => is_sure(function),
                _ => false,
            },
            Expr::Method { args, .. }
                if let Some(object) = self.expected_in_loop(self.tree.args[args.start as usize].value)
                    && self.out.known.sure(object) == Ty::Str =>
            {
                true
            }
            // The items of a list can be `None`, so this must not be `pop`.
            Expr::Method { name, args } if !is_of_container(self.tree.symbols.name(name)) => {
                let object = self.expected_in_loop(self.tree.args[args.start as usize].value);
                if let Some(class) = object.and_then(|ty| self.out.known.class(self.out.known.sure(ty))) {
                    return class.method(name).is_some_and(is_sure);
                }
                // Which class it is becomes clear later, so all with such a method have to agree.
                let methods = self.out.known.classes.iter().flat_map(|class| &class.methods);
                let mut same = methods.filter(|(method, _)| *method == name).peekable();
                let is_method = |function: u32| self.tree.functions[function as usize].kind != MethodKind::Property;
                same.peek().is_some() && same.all(|&(_, function)| is_method(function) && is_sure(function))
            }
            _ => false,
        }
    }
}

/// Whether one type can stand for all of these. Classes have a base for that, but after
/// `isinstance(value, list)`, a `list[int]` is no `list[str]`.
fn has_one_shape(choices: &[Ty]) -> bool {
    choices.len() == 1 || choices.iter().all(|ty| matches!(ty, Ty::Class(_)))
}

fn is_always_there(ty: Ty) -> bool {
    !matches!(ty, Ty::Maybe(_) | Ty::None | Ty::Unknown)
}

fn is_of_container(method: &str) -> bool {
    ListMethod::named(method).is_some() || DictMethod::named(method).is_some() || SetMethod::named(method).is_some()
}

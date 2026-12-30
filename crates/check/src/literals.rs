//! `Literal["r", "w"]`: a type that says which values something can have.
//!
//! For everything else, that is the type of those values: here a `str`. What the type says on
//! top of that is only looked at where a value goes to such a place, and where tests ask for
//! one value after the other. A value that nobody can say more about than its type is fine, as
//! in Python. So once tests have asked for each of the values, there is a stop for others.

use crate::flow::Exit;
use crate::narrow::{Fact, What};
use crate::types::Member;
use crate::walk::Checker;
use crate::{Ty, Use};
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{BinaryOp, Builtin, CompareOp, Expr, ExprId, List, StmtId, Sym, Tree};

/// One of the values.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Literal<'t> {
    Text(&'t str),
    Bytes(&'t str),
    Int(i64),
    Bool(bool),
    /// The class of an enum, and the number of its member.
    Member(u16, u16),
}

#[derive(Default)]
pub(crate) struct Literals<'t> {
    /// Each one that a test ruled out somewhere, by its number.
    all: Vec<Literal<'t>>,
    /// Whether a type is enough to say that something can't be another value.
    is_trusting: bool,
}

impl<'t> Checker<'t, '_> {
    /// The type of the values in `Literal[...]`.
    pub(crate) fn type_of_literals(&mut self, index: ExprId) -> Ty {
        let mut types = vec![];
        for &value in parts(self.tree, &index) {
            types.push(match self.literal(value) {
                Some(Literal::Text(_)) => Ty::Str,
                Some(Literal::Bytes(_)) => self.out.known.bytes(),
                Some(Literal::Int(_)) => Ty::Int,
                Some(Literal::Bool(_)) => Ty::Bool,
                Some(Literal::Member(class, _)) => Ty::Class(class),
                None => {
                    let title = "`Literal` only takes values that are written out";
                    let problem = Diagnostic::new("E0204", title, self.tree.span(value), "");
                    self.report(problem.help("a text, a whole number, `True`, `False`, or a member of an enum"));
                    return Ty::Unknown;
                }
            });
        }
        self.union_of(&types)
    }

    fn literal(&self, id: ExprId) -> Option<Literal<'t>> {
        let tree = self.tree;
        Some(match tree[id] {
            Expr::Str(text) => Literal::Text(&tree.texts[text as usize]),
            Expr::Bytes(text) => Literal::Bytes(&tree.texts[text as usize]),
            Expr::Bool(value) => Literal::Bool(value),
            Expr::Call { .. } => {
                let (class, number) = self.member(id)?;
                Literal::Member(class, number)
            }
            _ => Literal::Int(tree.literal_int(id)?),
        })
    }

    /// The values that a type names, apart from `None`.
    fn literals_in(&self, ty: ExprId) -> Option<Vec<Literal<'t>>> {
        let tree = self.tree;
        match tree[ty] {
            Expr::Item { object, index }
                if matches!(tree[object], Expr::Name(Sym::LITERAL)) && !tree.is_nothing(index) =>
            {
                parts(tree, &index).iter().map(|&value| self.literal(value)).collect()
            }
            Expr::Binary(BinaryOp::Or, some, other) if matches!(tree[other], Expr::NoneValue) => self.literals_in(some),
            Expr::Binary(BinaryOp::Or, some, other) => {
                let mut all = self.literals_in(some)?;
                all.extend(self.literals_in(other)?);
                Some(all)
            }
            _ => None,
        }
    }

    /// The type that is written down for a variable.
    pub(crate) fn written_for(&self, name: Sym) -> Option<ExprId> {
        match self.locals.resolve(&self.out.scope, name) {
            Use::Global(number) if self.current.is_some() => self.out.module[number as usize].written,
            Use::Local(number) | Use::Global(number) => self.variables[number as usize].written,
            _ => None,
        }
    }

    /// The same for a part of an object or of a `TypedDict` that has this type.
    pub(crate) fn written_part(&self, of: Ty, part: ExprId) -> Option<ExprId> {
        match self.tree[part] {
            Expr::Attribute { name, .. } => {
                let Ty::Class(class) = of else { return None };
                let class = &self.out.known.classes[class as usize];
                match class.member(name)? {
                    Member::Field(index) => class.fields[index as usize].declared,
                    Member::Shared(variable) => self.out.module[variable as usize].written,
                    Member::Method(_) => None,
                }
            }
            Expr::Item { index, .. } => self.out.known.key(of, self.key_text(index)?)?.written,
            _ => None,
        }
    }

    /// The same for anything that has a name. Each type that an object can have may say something
    /// else about it.
    fn written_types(&self, id: ExprId) -> Option<Vec<ExprId>> {
        let one = match self.tree[id] {
            Expr::Name(name) if let Some(&value) = self.subjects.get(&name) => return self.written_types(value),
            Expr::Name(name) => self.written_for(name),
            Expr::Attribute { object, .. } | Expr::Item { object, .. } => {
                let all = self.out.known.alternatives(self.out.types[object.index()]);
                return all.into_iter().map(|ty| self.written_part(ty, id)).collect();
            }
            Expr::Call { callee, args } => match self.out.scope.get(callee) {
                Use::Function(function) => self.tree.functions[function as usize].returns,
                Use::Builtin(Builtin::Cast) => Some(self.tree.args[args.start as usize].value),
                _ => None,
            },
            _ => None,
        };
        one.map(|ty| vec![ty])
    }

    /// The values that these types name.
    fn literals_for(&self, id: ExprId) -> Option<Vec<Literal<'t>>> {
        let all: Option<Vec<_>> = self.written_types(id)?.into_iter().map(|ty| self.literals_in(ty)).collect();
        Some(all?.concat())
    }

    /// All that a value can be apart from `None`, if its type or the value itself says so.
    pub(crate) fn possible(&mut self, id: ExprId) -> Option<Vec<Literal<'t>>> {
        if let Some(only) = self.literal(id) {
            return Some(vec![only]);
        }
        if let Expr::IfElse { then, other, .. } = self.tree[id] {
            let mut all = self.possible(then)?;
            all.extend(self.possible(other)?);
            return Some(all);
        }
        let mut all = vec![];
        for value in self.literals_for(id)? {
            if !all.contains(&value) {
                all.push(value);
            }
        }
        if let Some(path) = self.path(id) {
            let ruled_out = |value: &Literal<'t>| {
                let number = self.literals.all.iter().position(|known| known == value);
                number.is_some_and(|number| {
                    self.flow.facts.contains(&Fact { path, what: What::NotLiteral(number as u16) })
                })
            };
            all.retain(|value| !ruled_out(value));
        }
        Some(all)
    }

    /// Finds values that a place with this type can't have.
    #[cold]
    pub(crate) fn check_literals(&mut self, id: ExprId, ty: ExprId, because: &str) {
        let tree = self.tree;
        if let Some(wanted) = self.literals_in(ty) {
            if let Expr::IfElse { then, other, .. } = tree[id] {
                return [then, other].into_iter().for_each(|side| self.check_literals(side, ty, because));
            }
            let Some(found) = self.possible(id) else { return self.need_literal(id, ty, &wanted) };
            if let Some(&odd) = found.iter().find(|value| !wanted.contains(value)) {
                self.wrong_literal(id, ty, &wanted, odd, because);
            }
            return;
        }
        match (tree[ty], tree[id]) {
            (Expr::Binary(BinaryOp::Or, some, none), _) if matches!(tree[none], Expr::NoneValue) => {
                self.check_literals(id, some, because);
            }
            // `list[Literal["r", "w"]]`
            (Expr::Item { object, index }, _) if let Expr::Name(kind) = tree[object] => {
                let each = |all: List| tree.items[all.range()].iter().copied();
                match (kind.builtin(), tree[index], tree[id]) {
                    (Some(Builtin::Dict), Expr::Tuple(both), Expr::Dict(entries)) => {
                        for (place, item) in each(entries).enumerate() {
                            let ty = tree.items[both.start as usize + place % 2];
                            self.check_literals(item, ty, because);
                        }
                    }
                    (Some(Builtin::Tuple), Expr::Spread(_), Expr::Tuple(items))
                    | (Some(Builtin::List), _, Expr::List(items))
                    | (Some(Builtin::Set), _, Expr::Set(items)) => {
                        let ty = if let Expr::Spread(item) = tree[index] { item } else { index };
                        each(items).for_each(|item| self.check_literals(item, ty, because));
                    }
                    (Some(Builtin::Tuple), Expr::Tuple(types), Expr::Tuple(items)) if types.len == items.len => {
                        each(items).zip(each(types)).for_each(|(item, ty)| self.check_literals(item, ty, because));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Whether a value can go to a place that its type describes like this, as far as they say so.
    pub(crate) fn can_be_literal(&self, id: ExprId, ty: ExprId) -> bool {
        let found = self.literal(id);
        self.literals_in(ty).is_none_or(|wanted| found.is_none_or(|found| wanted.contains(&found)))
    }

    /// A call of a function with `@overload` has to say which one it is about.
    fn need_literal(&mut self, id: ExprId, ty: ExprId, wanted: &[Literal<'t>]) {
        let (span, found) = (self.tree.span(id), self.out.types[id.index()]);
        if found == Ty::None || self.no_version.is_none_or(|(call, _)| span.lo < call.lo || call.hi < span.hi) {
            return;
        }
        let title = format!("expected {}, found {}", self.listed_literals(wanted, "or"), self.a(found));
        let problem = Diagnostic::new("E0201", title, span, "this can be something else");
        self.report(problem.also(self.tree.span(ty), "declared here"));
    }

    fn wrong_literal(&mut self, id: ExprId, ty: ExprId, wanted: &[Literal<'t>], odd: Literal<'t>, because: &str) {
        let (span, all) = (self.tree.span(id), self.listed_literals(wanted, "or"));
        let text = self.literal_text(odd);
        let title = format!("expected {all}, found {text}");
        let is_itself = self.literal(id).is_some();
        let label = if is_itself { String::new() } else { format!("this can be {text}") };
        let mut problem = Diagnostic::new("E0201", title, span, label);
        if !self.source.is_built_in(self.tree.span(ty)) {
            problem = problem.also(self.tree.span(ty), because);
        }
        let texts = wanted.iter().filter_map(|value| if let Literal::Text(text) = value { Some(*text) } else { None });
        if let (Literal::Text(text), true) = (odd, is_itself)
            && let Some(near) = self.closest(text, texts)
        {
            let quote = self.source.snippet(span).chars().next().filter(|&quote| quote == '\'').unwrap_or('"');
            problem = problem.fix(format!("did you mean `{near}`?"), vec![(span, format!("{quote}{near}{quote}"))]);
        }
        self.report(problem);
    }

    /// How the code would write it.
    pub(crate) fn literal_text(&self, value: Literal<'t>) -> String {
        match value {
            Literal::Text(text) => format!("`\"{}\"`", text.escape_debug()),
            Literal::Bytes(text) => format!("`b\"{}\"`", text.escape_default()),
            Literal::Int(value) => format!("`{value}`"),
            Literal::Bool(true) => "`True`".into(),
            Literal::Bool(false) => "`False`".into(),
            Literal::Member(class, number) => format!("`{}`", self.member_text(class, number as u32)),
        }
    }

    fn listed_literals(&self, all: &[Literal<'t>], word: &str) -> String {
        const MOST: usize = 5;
        let mut texts: Vec<String> = all.iter().map(|&value| self.literal_text(value)).collect();
        if texts.len() > MOST {
            let others = texts.split_off(MOST - 1).len();
            texts.push(format!("{others} other values"));
        }
        typhon_base::listed(&texts.iter().map(String::as_str).collect::<Vec<_>>(), word)
    }

    /// The value that a test is about, those that it asks for, and whether it asks if the value
    /// is one of them, or if it isn't.
    fn asks_for(&self, test: ExprId) -> Option<(ExprId, Vec<Literal<'t>>, bool)> {
        let tree = self.tree;
        let Expr::Compare(op, value, with) = tree[test] else { return None };
        Some(match (op, tree[with]) {
            (CompareOp::Is | CompareOp::Eq, _) => (value, vec![self.literal(with)?], true),
            (CompareOp::IsNot | CompareOp::Ne, _) => (value, vec![self.literal(with)?], false),
            (CompareOp::In | CompareOp::NotIn, Expr::Tuple(all) | Expr::List(all) | Expr::Set(all)) => {
                let all = tree.items[all.range()].iter().map(|&item| self.literal(item)).collect::<Option<_>>()?;
                (value, all, op == CompareOp::In)
            }
            _ => return None,
        })
    }

    /// Notes which values are left when `test` holds, or when it doesn't.
    #[cold]
    pub(crate) fn assume_literal(&mut self, test: ExprId, holds: bool) {
        let Some((value, asked, is_in)) = self.asks_for(test) else { return };
        let Some(open) = self.possible(value) else { return };
        for literal in open.into_iter().filter(|literal| asked.contains(literal) != (holds == is_in)) {
            let number = self.literals.all.iter().position(|&known| known == literal).unwrap_or_else(|| {
                self.literals.all.push(literal);
                self.literals.all.len() - 1
            });
            self.rule_out(value, What::NotLiteral(number as u16));
        }
    }

    /// Notes which types an object can still have, if a part of it says that: after
    /// `shape["kind"] == "circle"`, it is one that has this kind. The same goes for a key that only
    /// some of them have. Nothing makes sure of that, so compiled code looks at the type again.
    pub(crate) fn assume_kind(&mut self, test: ExprId, holds: bool) {
        let tree = self.tree;
        let (object, left): (ExprId, Vec<Ty>) = match tree[test] {
            Expr::Compare(op @ (CompareOp::In | CompareOp::NotIn), key, object)
                if let Some(text) = self.key_text(key)
                    && !self.out.known.records.is_empty() =>
            {
                let is_in = holds == (op == CompareOp::In);
                let Some(now) = self.kinds_of(object) else { return };
                let can_be = |ty: &Ty| match (self.out.known.record(*ty), self.out.known.key(*ty, text)) {
                    (Some(_), Some(key)) => is_in || !key.is_required,
                    (Some(_), None) => !is_in,
                    _ => true,
                };
                (object, now.into_iter().filter(can_be).collect())
            }
            Expr::Compare(..) if tree.has_literals => {
                let Some((value, asked, is_in)) = self.asks_for(test) else { return };
                let value = match tree[value] {
                    Expr::Name(name) => self.subjects.get(&name).copied().unwrap_or(value),
                    _ => value,
                };
                let (Expr::Attribute { object, .. } | Expr::Item { object, .. }) = tree[value] else { return };
                let Some(now) = self.kinds_of(object) else { return };
                let can_be = |ty: &Ty| {
                    let written = self.written_part(*ty, value).and_then(|ty| self.literals_in(ty));
                    written.is_none_or(|all| all.iter().any(|one| asked.contains(one) == (holds == is_in)))
                };
                (object, now.into_iter().filter(can_be).collect())
            }
            _ => return,
        };
        let is_all = self.kinds_of(object).is_none_or(|all| all.len() == left.len());
        if let (false, false, Some(path)) = (left.is_empty(), is_all, self.path(object)) {
            let ty = self.union_of(&left);
            self.know(object, Some(ty));
            self.flow.by_kind.push(path);
        }
    }

    /// The types that an object can have at this point, if there are several.
    fn kinds_of(&mut self, object: ExprId) -> Option<Vec<Ty>> {
        // In `a if test else b`, the test comes after the first value.
        let is_seen = object.index() < self.next;
        let ty = if is_seen { self.out.types[object.index()] } else { self.expected(object)? };
        if !self.out.known.is_union(self.out.known.sure(ty)) {
            return None;
        }
        let path = self.path(object)?;
        let now = self.narrowed_path(path, ty);
        Some(self.out.known.alternatives(now)).filter(|all| all.len() > 1)
    }

    /// Whether a test can only have this answer, if a value is one of those that its type names.
    pub(crate) fn is_last_literal(&mut self, test: ExprId, holds: bool) -> bool {
        if !self.tree.has_literals {
            return false;
        }
        let Some((value, asked, is_in)) = self.asks_for(test) else { return false };
        if !self.literals.is_trusting && !self.is_given_literal(value)
            || matches!(self.out.types[value.index()], Ty::Maybe(_) | Ty::None | Ty::Unknown)
        {
            return false;
        }
        let Some(open) = self.possible(value) else { return false };
        // `1 == True`, and the like
        let is_like = |a: &Literal<'t>, b: &Literal<'t>| std::mem::discriminant(a) == std::mem::discriminant(b);
        open.iter().all(|literal| {
            asked.contains(literal) == (holds == is_in) && asked.iter().all(|other| is_like(literal, other))
        })
    }

    /// Whether all that a value can be counts as true, or as false: `raw: Literal[True]`.
    pub(crate) fn is_literal_truth(&mut self, value: ExprId, holds: bool) -> bool {
        let is_true = |literal: &Literal<'t>| match *literal {
            Literal::Text(text) | Literal::Bytes(text) => !text.is_empty(),
            Literal::Int(value) => value != 0,
            Literal::Bool(value) => value,
            Literal::Member(..) => false,
        };
        self.is_given_literal(value)
            && !matches!(self.out.types[value.index()], Ty::Maybe(_) | Ty::None | Ty::Unknown | Ty::Class(_))
            && self.possible(value).is_some_and(|all| all.iter().all(|literal| is_true(literal) == holds))
    }

    /// Whether a value certainly is one that its type names: a parameter of a function with
    /// `@overload` that nothing sets. A call only gets there with the right one.
    fn is_given_literal(&mut self, value: ExprId) -> bool {
        let (Expr::Name(name), Some(function), true) = (self.tree[value], self.current, self.is_overload) else {
            return false;
        };
        let code = &self.tree.functions[function as usize];
        let param = self.tree.params(code).iter().find(|param| param.name.sym == name);
        param.is_some_and(|param| !self.is_set_again(param.name))
    }

    /// Whether an `if` without an `else` asks for all that is left, going by the types.
    pub(crate) fn asks_for_rest(&mut self, test: ExprId) -> bool {
        let tree = self.tree;
        if !tree.has_literals || tree.has_named_in(tree.first_of(test), test.index() + 1) {
            return false;
        }
        self.literals.is_trusting = true;
        let is_certain = self.is_certain(test, true);
        self.literals.is_trusting = false;
        is_certain
    }

    /// Whether it matters that such an `if` had another value: if a function would end without
    /// returning what it promises, or a variable wouldn't be set.
    pub(crate) fn needs_rest(&mut self, then: &Exit, end: StmtId) -> bool {
        let tree = self.tree;
        let last = match self.current {
            Some(function) => tree.functions[function as usize].body.1,
            None => StmtId(tree.stmts.len() as u32),
        };
        match then {
            Some((sets, _)) => {
                let is_read = |name: Sym| {
                    tree.expressions(tree.first_expression(end), end, last)
                        .any(|at| matches!(tree.exprs[at], Expr::Name(other) if other == name))
                };
                sets.iter().map(|&number| &self.variables[number as usize]).any(|v| v.hidden || is_read(v.sym))
            }
            None => {
                end == last
                    && !self.flow.in_loop()
                    && self.current.is_some_and(|function| !tree.functions[function as usize].yields)
                    && !matches!(self.wanted(), Ty::None | Ty::Unknown | Ty::Maybe(_))
            }
        }
    }

    /// The values that no test of this statement asks for, if that is what it is about.
    pub(crate) fn missing_literals(&mut self, test: ExprId) -> Option<String> {
        let test = match self.tree[test] {
            Expr::Or(items) => self.tree.items[items.start as usize],
            _ => test,
        };
        let (value, ..) = self.asks_for(test).filter(|_| self.tree.has_literals)?;
        let open = self.possible(value)?;
        (!open.is_empty()).then(|| self.listed_literals(&open, "or"))
    }

    /// What the items of an `Iterable[Literal[...]]` can be.
    pub(crate) fn literal_items(&self, ty: ExprId) -> Option<ExprId> {
        let Expr::Item { object, index } = self.tree[ty] else { return None };
        let is_it = matches!(self.tree[object], Expr::Name(Sym::ITERABLE)) && self.literals_in(index).is_some();
        is_it.then_some(index)
    }

    /// Whether every value that an argument can have is one that the parameter names. Nothing if
    /// it doesn't name any.
    pub(crate) fn is_literal_for(&self, ty: ExprId, value: ExprId) -> Option<bool> {
        if let Some(of) = self.literal_items(ty) {
            return match self.tree[value] {
                Expr::List(items) | Expr::Tuple(items) => {
                    let mut items = self.tree.items[items.range()].iter();
                    Some(items.len() > 0 && items.all(|&item| self.is_literal_for(of, item) == Some(true)))
                }
                _ => Source::is_library(self.source.file_of(self.tree.span(ty).lo)).then_some(false),
            };
        }
        let wanted = self.literals_in(ty)?;
        let fits = |id: ExprId| match self.literal(id) {
            Some(value) => wanted.contains(&value),
            None => {
                let found = self.literals_for(id);
                found.is_some_and(|found| found.iter().all(|value| wanted.contains(value)))
            }
        };
        Some(match self.tree[value] {
            Expr::IfElse { then, other, .. } => fits(then) && fits(other),
            _ => fits(value),
        })
    }
}

/// What stands in the brackets.
fn parts<'i>(tree: &'i Tree<'_>, index: &'i ExprId) -> &'i [ExprId] {
    match tree[*index] {
        Expr::Tuple(all) => &tree.items[all.range()],
        _ => std::slice::from_ref(index),
    }
}

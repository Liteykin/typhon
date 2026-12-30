//! Changes that a copy would hide.
//!
//! Where a parameter takes any `Iterable[T]`, the call makes a list of what is in a set or a
//! dictionary. If something changes the set while somebody goes over that list, Python would
//! notice and the list wouldn't. So this looks for code that could do that, and refuses it.
//!
//! The same goes for a text that somebody searches: `"bc" in text` finds a part of it, but no
//! character of a list is `"bc"`.

use crate::changes::Changes;
use crate::walk::Checker;
use crate::{Kind, Ty, Use};
use std::ops::Range;
use typhon_base::{Diagnostic, Span};
use typhon_syntax::{BinaryOp, Builtin, CompareOp, Expr, ExprId, Function, Param, StmtId, StmtKind, Sym};

/// A copy that the call of a function makes, before anybody knows all types.
pub struct Copied {
    value: ExprId,
    function: u32,
    param: Sym,
    /// Whether it is only read later: by the loop around the call, or by the object that it makes.
    is_later: bool,
}

/// A kind of object, and its type if that is known.
type Which = (Kind, Option<Ty>);

/// The methods that change a list, a set or a dictionary.
const CHANGES: [&str; 16] = [
    "add",
    "append",
    "clear",
    "difference_update",
    "discard",
    "extend",
    "insert",
    "intersection_update",
    "pop",
    "popitem",
    "remove",
    "reverse",
    "setdefault",
    "sort",
    "symmetric_difference_update",
    "update",
];

/// Something that changes a list, a set or a dictionary.
struct Change {
    of: Which,
    span: Span,
    /// The function it is in, unless nobody else can have what it changes.
    function: Option<u32>,
}

impl Checker<'_, '_> {
    /// Passes a list with the same items for a parameter.
    pub(crate) fn copy_argument(&mut self, param: &Param, value: ExprId, list: Ty) {
        self.out.as_lists.insert(value, list);
        let tree = self.tree;
        if self.source.is_built_in(tree.span(value)) {
            return;
        }
        let place = tree.params.element_offset(param).expect("it is one of them");
        let function = tree.functions.iter().position(|f| f.params.range().contains(&place));
        let function = function.expect("somebody has this parameter");
        // The library takes an `Iterable` where it goes over all of it right away.
        let is_collection = |ty: ExprId| match tree[ty] {
            Expr::Item { object, .. } => matches!(tree[object], Expr::Name(Sym::COLLECTION)),
            _ => false,
        };
        let is_kept = self.source.is_built_in(tree.name_span(param.name)) && param.ty.is_some_and(is_collection);
        let is_later = tree.functions[function].yields || is_kept;
        self.copied.push(Copied { value, function: function as u32, param: param.name.sym, is_later });
    }

    pub(crate) fn check_hidden_changes(&mut self) {
        let mut copied = std::mem::take(&mut self.copied);
        copied.sort_by_key(|copy| copy.value.index());
        copied.dedup_by_key(|copy| copy.value.index());
        for copy in &copied {
            if self.out.known.sure(self.out.types[copy.value.index()]) == Ty::Str
                && let Some(search) = self.search_in(copy.function, copy.param, &mut vec![])
            {
                let (span, place) = (self.tree.span(copy.value), self.tree.span(search));
                let problem = Diagnostic::unsupported("searching a text as a collection of characters is", span)
                    .also(place, "in a text, this finds any part of it, and not only a character");
                let ends = [(Span::new(span.lo, span.lo), "list(".into()), (Span::new(span.hi, span.hi), ")".into())];
                self.report(problem.fix("to look for characters, pass a list of them", ends.to_vec()));
            }
        }
        let mut from = vec![];
        copied.retain(|copy| {
            let mut types = vec![];
            self.goes_over(copy.value, &mut types);
            let is_any = !types.is_empty();
            from.extend(is_any.then_some(types));
            is_any
        });
        if copied.is_empty() {
            return;
        }
        let (changes, calls) = (self.all_changes(), Changes::new(self, self.who_calls()));
        for (copy, types) in copied.iter().zip(&from) {
            let is_same = |of: Which| {
                types.iter().any(|&ty| self.out.known.kind(ty) == Some(of.0) && of.1.is_none_or(|of| of == ty))
            };
            let meanwhile = self.meanwhile(copy);
            let runs = |change: &&Change| {
                let is_here = meanwhile.is_some_and(|all| all.lo <= change.span.lo && change.span.hi <= all.hi);
                is_here
                    || change.function.is_some_and(|function| {
                        let reached = calls.who_reaches(function);
                        let mut callees = vec![];
                        let mut calls_it = |id: ExprId| {
                            callees.clear();
                            calls.calls.callees(self, id, &mut callees);
                            callees.iter().any(|&to| reached[to as usize])
                        };
                        let is_in = |all: Span, id| all.lo <= self.tree.span(id).lo && self.tree.span(id).hi <= all.hi;
                        reached[copy.function as usize]
                            || meanwhile.is_some_and(|all| {
                                (1..self.tree.exprs.len()).map(ExprId::new).any(|id| is_in(all, id) && calls_it(id))
                            })
                    })
            };
            let Some(change) = changes.iter().filter(|change| is_same(change.of)).find(runs) else { continue };
            let span = self.tree.span(copy.value);
            let what = match change.of.0 {
                Kind::Dict => "a dictionary",
                Kind::Set => "a set",
                _ => "a list",
            };
            let problem = Diagnostic::unsupported(&format!("going over {what} that could change meanwhile is"), span);
            let ends = [(Span::new(span.lo, span.lo), "list(".into()), (Span::new(span.hi, span.hi), ")".into())];
            self.report(problem.also(change.span, "this could change it").fix("go over a copy", ends.to_vec()));
        }
    }

    /// Where a function looks for something in what it gets for a parameter, itself or in a
    /// function that it calls, unless that is clearly a single character.
    fn search_in(&self, function: u32, param: Sym, seen: &mut Vec<(u32, Sym)>) -> Option<ExprId> {
        if seen.contains(&(function, param)) {
            return None;
        }
        seen.push((function, param));
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let until = self.until(code, param);
        let is_it = |id: ExprId| matches!(tree[id], Expr::Name(name) if name == param) && (id.index() as u32) < until;
        let is_letter =
            |id: ExprId| matches!(tree[id], Expr::Str(text) if tree.texts[text as usize].chars().count() == 1);
        (code.exprs.0..code.exprs.1).map(|id| ExprId::new(id as usize)).find_map(|id| {
            let args = match tree[id] {
                Expr::Compare(CompareOp::In | CompareOp::NotIn, what, items) => {
                    return (is_it(items) && !is_letter(what)).then_some(id);
                }
                Expr::Chain(links) => {
                    let is_in = |link: &(CompareOp, ExprId)| matches!(link.0, CompareOp::In | CompareOp::NotIn);
                    return tree.links[links.range()].iter().any(|link| is_in(link) && is_it(link.1)).then_some(id);
                }
                Expr::Method { name, args } if matches!(tree.symbols.name(name), "index" | "count") => {
                    let args = &tree.args[args.range()];
                    if is_it(args[0].value) {
                        return args[1..].iter().any(|arg| !is_letter(arg.value)).then_some(id);
                    }
                    args
                }
                Expr::Method { args, .. } | Expr::Call { args, .. } => &tree.args[args.range()],
                _ => return None,
            };
            args.iter().filter(|arg| is_it(arg.value)).find_map(|arg| {
                let (function, param, _) = self.taken_where(tree[id], arg.value)?;
                self.search_in(function, param.sym, seen)
            })
        })
    }

    /// The types of all lists, sets and dictionaries that somebody goes over with this value.
    fn goes_over(&self, id: ExprId, types: &mut Vec<Ty>) {
        let tree = self.tree;
        let ty = self.out.types[id.index()];
        let all = |args: typhon_syntax::List| tree.args[args.range()].iter().map(|arg| arg.value);
        match tree[id] {
            _ if self.is_new_object(id) => {}
            Expr::Call { callee, args } if matches!(self.out.scope.get(callee), Use::Builtin(_)) => {
                all(args).for_each(|arg| self.goes_over(arg, types));
            }
            Expr::Method { args, .. } if matches!(ty, Ty::Each(_)) => {
                all(args).take(1).for_each(|object| self.goes_over(object, types));
            }
            Expr::IfElse { then, other, .. } => [then, other].iter().for_each(|&side| self.goes_over(side, types)),
            _ => types.extend(self.out.known.kind(ty).filter(|kind| !kind.is_fixed()).map(|_| ty)),
        }
    }

    /// Whether an expression makes a list, a set or a dictionary that nobody else has.
    fn is_new_object(&self, id: ExprId) -> bool {
        match self.tree[id] {
            Expr::List(_) | Expr::Set(_) | Expr::Dict(_) | Expr::Fill { .. } | Expr::Comprehension { .. } => true,
            Expr::Call { callee, .. } => matches!(
                self.out.scope.get(callee),
                Use::Builtin(Builtin::List | Builtin::Set | Builtin::Dict | Builtin::Sorted | Builtin::Range)
            ),
            _ => false,
        }
    }

    /// The code that runs while a loop or an object still goes over a copy.
    fn meanwhile(&self, copy: &Copied) -> Option<Span> {
        if !copy.is_later {
            return None;
        }
        let (tree, value) = (self.tree, self.tree.span(copy.value));
        let is_around = |id: ExprId| tree.span(id).lo <= value.lo && value.hi <= tree.span(id).hi;
        let loops = (0..tree.stmts.len()).rev().find_map(|at| match tree.stmts[at].kind {
            StmtKind::For { items, .. } if is_around(items) => {
                Some(Span::new(value.hi, tree.stmt_span(StmtId(tree.stmts[at].end.0 - 1)).hi))
            }
            _ => None,
        });
        let inside = |id: &ExprId| matches!(tree[*id], Expr::Comprehension { .. }) && is_around(*id);
        let whole = || (copy.value.index()..tree.exprs.len()).map(ExprId::new).find(inside).map(|id| tree.span(id));
        if loops.is_some() {
            return loops;
        }
        // A generator is part of the loop that goes over it. An object can be anywhere.
        let is_object = !tree.functions[copy.function as usize].yields;
        whole().or_else(|| is_object.then(|| Span::new(0, u32::MAX)))
    }

    /// Every change, first those of each function and then all of them again. The code of the
    /// module belongs to no function, and only matters where it runs meanwhile.
    fn all_changes(&self) -> Vec<Change> {
        let tree = self.tree;
        let mut all = vec![];
        for (number, function) in tree.functions.iter().enumerate() {
            let exprs = function.exprs.0 as usize..function.exprs.1 as usize;
            let stmts = function.body.0.0 as usize..function.body.1.0 as usize;
            let changes = self.changes_in(exprs, stmts.clone());
            let others = changes.into_iter().filter(|change| !self.is_own(function, &stmts, change.1));
            all.extend(others.map(|(of, _, span)| Change { of, span, function: Some(number as u32) }));
        }
        let changes = self.changes_in(1..tree.exprs.len(), 0..tree.stmts.len());
        all.extend(changes.into_iter().map(|(of, _, span)| Change { of, span, function: None }));
        all
    }

    /// What some code changes: the kind, with the type if that is known, and the object.
    fn changes_in(&self, exprs: Range<usize>, stmts: Range<usize>) -> Vec<(Which, Option<ExprId>, Span)> {
        let tree = self.tree;
        let type_of = |id: ExprId| self.out.known.sure(self.out.types[id.index()]);
        let which = |object: ExprId| {
            let ty = type_of(object);
            let kind = self.out.known.kind(ty).filter(|kind| !kind.is_fixed())?;
            Some((kind, Some(ty)))
        };
        let is_plain = |ty: Ty| ty == Ty::Str || ty.is_number() || self.out.known.numbers_in(ty).is_some();
        let mut all = vec![];
        for id in exprs.map(ExprId::new) {
            if let Expr::Method { name, args } = tree[id]
                && CHANGES.contains(&tree.symbols.name(name))
            {
                let object = tree.args[args.range()][0].value;
                all.extend(which(object).map(|of| (of, Some(object), tree.span(id))));
            }
        }
        for at in stmts {
            let span = tree.stmt_spans[at];
            let (place, update) = match tree.stmts[at].kind {
                StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } => (Some(place), None),
                StmtKind::PutTyped { place, .. } | StmtKind::Delete(place) => (Some(place), None),
                StmtKind::Change { place, op, value } => (Some(place), Some((op, value))),
                StmtKind::Update { op, value, .. } => (None, Some((op, value))),
                _ => continue,
            };
            if let Some(Expr::Item { object, .. }) = place.map(|place| tree[place]) {
                all.extend(which(object).map(|of| (of, Some(object), span)));
            }
            // `xs += more` changes the list itself. With numbers, it only makes a new one.
            let Some((op, value)) = update else { continue };
            if let Some(place) = place {
                all.extend(which(place).map(|of| (of, None, span)));
            } else if op == BinaryOp::Mul || !is_plain(type_of(value)) {
                let kinds: &[Kind] = match op {
                    BinaryOp::Add | BinaryOp::Mul => &[Kind::List, Kind::ByteArray],
                    _ => &[Kind::Set, Kind::Dict],
                };
                all.extend(kinds.iter().map(|&kind| ((kind, None), None, span)));
            }
        }
        all
    }

    /// Whether only this function can have what it changes: it made that itself, or it is a part
    /// of an object of the library, which never keeps what somebody passed.
    fn is_own(&self, function: &Function, stmts: &Range<usize>, object: Option<ExprId>) -> bool {
        let tree = self.tree;
        let is_param = |name: Sym| tree.params(function).iter().any(|param| param.name.sym == name);
        let name = object.and_then(|object| if let Expr::Name(name) = tree[object] { Some(name) } else { None });
        if self.source.is_built_in(tree.name_span(function.name)) {
            return !name.is_some_and(is_param);
        }
        let Some(name) = name.filter(|&name| !is_param(name)) else { return false };
        let is_new = |value: Option<ExprId>| value.is_none_or(|value| self.is_new_object(value));
        let mut values = tree.stmts[stmts.clone()].iter().filter_map(|stmt| match stmt.kind {
            StmtKind::Assign { target, value } => Some((target, is_new(Some(value)))),
            StmtKind::Declare { target, value, .. } => Some((target, is_new(value))),
            StmtKind::AssignSame { target, .. } | StmtKind::Named { target, .. } => Some((target, false)),
            StmtKind::For { target, .. } | StmtKind::Global(target) | StmtKind::Nonlocal(target) => {
                Some((target, false))
            }
            _ => None,
        });
        let mut values = values.by_ref().filter(|(target, _)| target.sym == name);
        values.next().is_some_and(|(_, first)| first && values.all(|(_, is_new)| is_new))
    }
}

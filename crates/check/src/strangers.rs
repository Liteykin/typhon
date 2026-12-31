//! What an `__eq__` makes of a stranger, which is something that isn't an object, such as a number
//! or a text, and that it has no test for.

use crate::Ty;
use crate::walk::Checker;
use std::ops::Range;
use typhon_syntax::{Builtin, CompareOp, Expr, ExprId, StmtId, StmtKind, Sym, UnaryOp};

/// What is certain about an `__eq__` that gets a stranger.
#[derive(Clone, Copy)]
pub(crate) struct Stranger {
    /// It says `False` or `NotImplemented`, and nobody can notice that it was asked.
    pub is_refused: bool,
    /// It does the same with `None`.
    pub is_like_none: bool,
}

/// Follows the code of an `__eq__` on the way that a stranger takes.
struct Reader<'c, 't, 's> {
    checker: &'c Checker<'t, 's>,
    method: u32,
    itself: Sym,
    other: Sym,
    found: Stranger,
}

/// Whether the instances of a class get a version of each `__eq__` that tests for it.
fn has_version(class: Ty) -> bool {
    use Builtin::{Bool, ByteArray, Bytes, Float, Int, Str};
    matches!(class, Ty::BuiltIn(Int | Float | Bool | Str | Bytes | ByteArray))
}

impl Checker<'_, '_> {
    /// What the code of an `__eq__` does with a stranger.
    pub(crate) fn meets_stranger(&self, method: u32) -> Stranger {
        let code = &self.tree.functions[method as usize];
        let found = Stranger { is_refused: true, is_like_none: true };
        let [itself, other, ..] = self.tree.params(code) else { return found };
        let mut reader = Reader { checker: self, method, itself: itself.name.sym, other: other.name.sym, found };
        // Python takes the `None` at the end of a function for an answer of its own.
        reader.found.is_refused &= !reader.block(code.body.0, code.body.1);
        reader.found
    }
}

impl Reader<'_, '_, '_> {
    /// Follows some statements, and returns whether what comes after them can be reached.
    fn block(&mut self, first: StmtId, end: StmtId) -> bool {
        let tree = self.checker.tree;
        tree.block(first, end).all(|at| {
            let (inside, end) = (StmtId(at.0 + 1), tree[at].end);
            match tree[at].kind {
                StmtKind::If { test, other } => match self.test(test) {
                    Some(true) => self.block(inside, other),
                    Some(false) => self.block(other, end),
                    None => {
                        let goes_on = self.block(inside, other);
                        self.block(other, end) || goes_on
                    }
                },
                StmtKind::Return(Some(value)) => {
                    let answer = self.test(value);
                    self.found.is_refused &= answer == Some(false);
                    false
                }
                StmtKind::Assert { test, message } => {
                    let holds = self.test(test);
                    if holds != Some(true) {
                        self.found.is_refused = false;
                        message.map(|message| self.test(message));
                    }
                    holds != Some(false)
                }
                StmtKind::Pass => true,
                // `match` has the value that it looks at as a statement.
                StmtKind::Expr(value) if matches!(tree[value], Expr::Str(_) | Expr::Name(_)) => true,
                kind => {
                    self.found.is_refused = false;
                    let is_set = |at: u32| tree[StmtId(at)].kind.sets().is_some_and(|(name, _)| name.sym == self.other);
                    self.found.is_like_none &= !(at.0..end.0).any(is_set);
                    self.parts(tree.expressions(tree.first_expression(at), at, end));
                    !matches!(kind, StmtKind::Raise { .. } | StmtKind::Return(_))
                }
            }
        })
    }

    /// Looks at everything in some expressions.
    fn parts(&mut self, all: Range<usize>) {
        let mut at = all.end;
        while at > all.start {
            let last = ExprId::new(at - 1);
            self.test(last);
            at = self.checker.tree.first_of(last);
        }
    }

    /// What an expression says about a stranger, if that is certain and nothing else happens.
    fn test(&mut self, id: ExprId) -> Option<bool> {
        let tree = self.checker.tree;
        match tree[id] {
            Expr::Bool(value) => return Some(value),
            Expr::Name(Sym::NOT_IMPLEMENTED) => return Some(false),
            Expr::Unary(UnaryOp::Not, value) => return self.test(value).map(|holds| !holds),
            Expr::And(all) | Expr::Or(all) => {
                let last = matches!(tree[id], Expr::Or(_));
                let mut is_certain = true;
                for &item in &tree.items[all.range()] {
                    match self.test(item) {
                        // It doesn't matter what those before it say.
                        Some(holds) if holds == last => return Some(last),
                        Some(_) => {}
                        None => is_certain = false,
                    }
                }
                return is_certain.then_some(!last);
            }
            Expr::IfElse { test, then, other } => match self.test(test) {
                Some(holds) => return self.test(if holds { then } else { other }),
                None => {
                    self.test(then);
                    self.test(other);
                    return None;
                }
            },
            Expr::Call { callee, args } if callee == Sym::of(Builtin::IsInstance) => {
                let args = &tree.args[args.range()];
                if self.is(args[0].value, self.other) && self.are_known(args[1].value) {
                    // There is a version of the method for these, but the runtime can't ask that.
                    let types = self.checker.tested_classes(args[1].value);
                    self.found.is_like_none &= !types.into_iter().any(has_version);
                    return Some(false);
                }
            }
            Expr::Method { name: Sym::EQ, args } => {
                let args = &tree.args[args.range()];
                if self.is(args[1].value, self.other)
                    && let Some(base) = self.method_of_base(args[0].value)
                {
                    let found = self.checker.meets_stranger(base);
                    self.found.is_like_none &= found.is_like_none;
                    if found.is_refused {
                        return Some(false);
                    }
                    self.found.is_refused = false;
                    return None;
                }
            }
            Expr::Compare(op, left, right) => {
                let is_not = match op {
                    CompareOp::Is | CompareOp::Eq => false,
                    CompareOp::IsNot | CompareOp::Ne => true,
                    _ => return self.something_else(id),
                };
                let is_identity = matches!(op, CompareOp::Is | CompareOp::IsNot);
                for (one, value) in [(left, right), (right, left)] {
                    let is_other = self.is(one, self.other);
                    let is_none = is_other && matches!(tree[value], Expr::NoneValue);
                    self.found.is_like_none &= !is_none;
                    let is_itself = is_other && is_identity && self.is(value, self.itself);
                    if is_none || is_itself || self.is_type_of(one, self.other) && self.is_own_type(value) {
                        return Some(is_not);
                    }
                }
            }
            _ => {}
        }
        self.something_else(id)
    }

    fn something_else(&mut self, id: ExprId) -> Option<bool> {
        let tree = self.checker.tree;
        self.found.is_refused &= matches!(tree[id], Expr::Name(_));
        // Nobody looks at what a function inside of this one does with it.
        self.found.is_like_none &=
            !(self.is(id, self.other) || matches!(tree[id], Expr::Closure { .. } | Expr::Skip(_)));
        self.parts(tree.first_of(id)..id.index());
        None
    }

    fn is(&self, id: ExprId, name: Sym) -> bool {
        matches!(self.checker.tree[id], Expr::Name(found) if found == name)
    }

    /// `type(name)`
    fn is_type_of(&self, id: ExprId, name: Sym) -> bool {
        let tree = self.checker.tree;
        let Expr::Call { callee, args } = tree[id] else { return false };
        callee == Sym::of(Builtin::Type) && matches!(tree.args[args.range()], [arg] if self.is(arg.value, name))
    }

    /// `type(self)`, or the name of a class of the program.
    fn is_own_type(&self, id: ExprId) -> bool {
        self.is_type_of(id, self.itself) || matches!(self.checker.tested_classes(id)[..], [ty] if self.is_class(ty))
    }

    /// Whether these classes are all known, and nothing else is an instance of them.
    fn are_known(&self, classes: ExprId) -> bool {
        let all = self.checker.tested_classes(classes);
        let is_known = |&ty: &Ty| has_version(ty) || self.is_class(ty);
        self.is_type_of(classes, self.itself) || !all.is_empty() && all.iter().all(is_known)
    }

    /// The `__eq__` that `super()` has.
    fn method_of_base(&self, object: ExprId) -> Option<u32> {
        let (tree, known) = (self.checker.tree, &self.checker.out.known);
        let Expr::Call { callee, .. } = tree[object] else { return None };
        let class = tree.functions[self.method as usize].class.filter(|_| callee == Sym::of(Builtin::Super))?;
        known.above(class as u16).skip(1).find_map(|class| {
            let (from, to) = tree.classes[class as usize].methods;
            (from..to).find(|&method| tree.functions[method as usize].name.sym == Sym::EQ)
        })
    }

    /// Whether only objects of a class can be of this type.
    fn is_class(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Type(class) if !self.checker.out.known.is_protocol(Ty::Class(class)))
    }
}

//! What an `__eq__` makes of a stranger, which is something that isn't an object, such as a number
//! or a text, and that it has no test for.

use crate::walk::Checker;
use crate::{Ty, Use};
use std::ops::Range;
use typhon_abi::kind;
use typhon_base::Source;
use typhon_syntax::{Arg, Builtin, CompareOp, Expr, ExprId, StmtId, StmtKind, Sym, UnaryOp};

/// What is certain about an `__eq__` that gets a stranger.
#[derive(Clone, Copy, Debug)]
pub struct Stranger {
    /// It says `False` or `NotImplemented`, and nobody can notice that it was asked.
    pub is_refused: bool,
    /// It does the same with `None`.
    pub is_like_none: bool,
    /// The [kinds](kind) for which none of this is certain, because it has a test that can hold for
    /// them. There can be a version of the method for these, but the runtime can't ask that.
    pub open: u8,
    /// Whether `type(other)` tells an object that stands for a number or a text from that.
    pub is_exact: bool,
}

impl Stranger {
    const REFUSED: Stranger = Stranger { is_refused: true, is_like_none: true, open: 0, is_exact: false };
}

/// Follows the code of an `__eq__` on the way that a stranger takes.
struct Reader<'c, 't, 's> {
    checker: &'c Checker<'t, 's>,
    method: u32,
    itself: Sym,
    other: Sym,
    found: Stranger,
    /// Whether an `assert` has failed in the `try` around this place, if there is one.
    fails: Option<bool>,
    /// Whether there is a test for a class.
    has_test: bool,
}

impl Checker<'_, '_> {
    /// What the code of an `__eq__` does with a stranger.
    pub(crate) fn meets_stranger(&self, method: u32) -> Stranger {
        let code = &self.tree.functions[method as usize];
        let found = Stranger::REFUSED;
        let [itself, other, ..] = self.tree.params(code) else { return found };
        let takes_any = other.ty.is_none_or(|ty| matches!(self.tree[ty], Expr::Name(Sym::OBJECT | Sym::ANY)));
        let (itself, other) = (itself.name.sym, other.name.sym);
        let mut reader = Reader { checker: self, method, itself, other, found, fails: None, has_test: false };
        // Python takes the `None` at the end of a function for an answer of its own.
        reader.found.is_refused &= !reader.block(code.body.0, code.body.1);
        // The methods of the library say no to everything that they have no test for. A type that isn't
        // `object` is one.
        let has_test = reader.has_test || !takes_any;
        reader.found.is_refused |= has_test && Source::is_library(self.source.file_of(code.name.at));
        reader.found
    }

    /// The classes that an expression tests a parameter for: `isinstance(other, classes)` or
    /// `type(other) is classes`. Also whether it holds for all the others.
    pub(crate) fn classes_tested(&self, id: ExprId, other: Sym) -> Option<(ExprId, bool)> {
        let tree = self.tree;
        let is_other = |id: ExprId| matches!(tree[id], Expr::Name(name) if name == other);
        match tree[id] {
            Expr::Call { callee, args } if callee == Sym::of(Builtin::IsInstance) => {
                let args = &tree.args[args.range()];
                is_other(args[0].value).then_some((args[1].value, false))
            }
            Expr::Compare(op, left, right) => {
                use CompareOp::{Eq, In, Is, IsNot, Ne, NotIn};
                let is_type = |id: ExprId| {
                    let Expr::Call { callee, args } = tree[id] else { return false };
                    let args = &tree.args[args.range()];
                    callee == Sym::of(Builtin::Type) && matches!(args, [arg] if is_other(arg.value))
                };
                match op {
                    In | NotIn => is_type(left).then_some((right, op == NotIn)),
                    Is | Eq | IsNot | Ne if is_type(left) => Some((right, matches!(op, IsNot | Ne))),
                    Is | Eq | IsNot | Ne => is_type(right).then_some((left, matches!(op, IsNot | Ne))),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The `__eq__` of a class above that of a method, if this is `super().__eq__(other)` or
    /// `Base.__eq__(self, other)` in there. It is `None` if nobody wrote one.
    pub(crate) fn base_asked(&self, method: u32, args: &[Arg]) -> Option<Option<u32>> {
        let (tree, known) = (self.tree, &self.out.known);
        let code = &tree.functions[method as usize];
        let is_param = |arg: &Arg, index: usize| {
            let param = tree.params(code).get(index);
            matches!(tree[arg.value], Expr::Name(name) if param.is_some_and(|param| param.name.sym == name))
        };
        let mut above = known.above(code.class? as u16).skip(1);
        let base = match (tree[args[0].value], &args[1..]) {
            (Expr::Call { callee, .. }, [other]) if callee == Sym::of(Builtin::Super) && is_param(other, 1) => {
                above.next()?
            }
            (Expr::Name(_), [itself, other]) if is_param(itself, 0) && is_param(other, 1) => {
                let [Ty::Type(class)] = self.named_classes(args[0].value)[..] else { return None };
                above.find(|&base| base == class)?
            }
            _ => return None,
        };
        let written = known.above(base).find_map(|class| {
            let (from, to) = tree.classes[class as usize].methods;
            (from..to).find(|&method| tree.functions[method as usize].name.sym == Sym::EQ)
        });
        // What stands for a number, a text or a tuple is equal to that.
        (written.is_some() || known.classes[base as usize].plain().is_none()).then_some(written)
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
                        message.map(|message| self.test(message));
                        self.fail();
                    }
                    holds != Some(false)
                }
                StmtKind::Try { handlers, other, last } => {
                    let outside = self.fails.replace(false);
                    let goes_on = self.block(inside, handlers) && self.block(other, last);
                    let has_failed = std::mem::replace(&mut self.fails, outside) == Some(true);
                    let handler = tree.block(handlers, other).find(|&at| self.takes_assertions(at));
                    let goes_on = match handler.filter(|_| has_failed) {
                        Some(at) => self.block(StmtId(at.0 + 1), tree[at].end) || goes_on,
                        None => {
                            has_failed.then(|| self.fail());
                            goes_on
                        }
                    };
                    self.block(last, end) && goes_on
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
            Expr::Method { name: Sym::EQ, args } => {
                if let Some(base) = self.checker.base_asked(self.method, &tree.args[args.range()]) {
                    // Python's own one only knows its own class.
                    let found = base.map_or(Stranger::REFUSED, |base| self.checker.meets_stranger(base));
                    self.found.is_like_none &= found.is_like_none;
                    self.found.is_refused &= found.is_refused;
                    self.found.open |= found.open;
                    self.found.is_exact |= found.is_exact;
                    return found.is_refused.then_some(false);
                }
            }
            _ if let Some((classes, is_not)) = self.checker.classes_tested(id, self.other)
                && let Some(open) = self.kinds_of(classes) =>
            {
                self.found.open |= open;
                self.found.is_exact |= open != 0 && matches!(tree[id], Expr::Compare(..));
                self.has_test = true;
                return Some(is_not);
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
                    if is_none || is_itself {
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

    /// An `assert` doesn't hold.
    fn fail(&mut self) {
        match &mut self.fails {
            Some(fails) => *fails = true,
            None => self.found.is_refused = false,
        }
    }

    /// Whether an `except` catches what a failed `assert` raises.
    fn takes_assertions(&self, handler: StmtId) -> bool {
        let checker = self.checker;
        let StmtKind::Except { classes, .. } = checker.tree[handler].kind else { return false };
        let Some(classes) = classes else { return true };
        let Use::Class(raised) = checker.out.scope.get(Sym::ASSERTION_ERROR) else { return false };
        let is_above = |ty: &Ty| matches!(ty, Ty::Type(class) if checker.out.known.is_below(raised, *class));
        checker.tested_classes(classes).iter().any(is_above)
    }

    /// The kinds of strangers that can be an instance of some classes, if those are all known.
    /// Another class of the program is none, because it isn't a stranger then.
    fn kinds_of(&self, classes: ExprId) -> Option<u8> {
        use Builtin::{Bool, Callable, Float, Int, Str};
        let tree = self.checker.tree;
        let kind_of = |ty: Ty| match ty {
            Ty::BuiltIn(Int) => Some(kind::INT | kind::BOOL),
            Ty::BuiltIn(Bool) => Some(kind::BOOL),
            Ty::BuiltIn(Float) => Some(kind::FLOAT),
            Ty::BuiltIn(Str) => Some(kind::TEXT),
            Ty::BuiltIn(Callable) => Some(kind::OBJECT),
            Ty::BuiltIn(_) => Some(kind::GROUP),
            Ty::Type(_) => Some(0),
            _ => None,
        };
        let kinds_in = |&class: &ExprId| {
            if let Expr::Call { callee, args } = tree[class] {
                let args = &tree.args[args.range()];
                let is_own =
                    callee == Sym::of(Builtin::Type) && matches!(args, [arg] if self.is(arg.value, self.itself));
                return is_own.then_some(0);
            }
            let all = self.checker.tested_classes(class);
            all.iter().try_fold(0, |kinds, &ty| Some(kinds | kind_of(ty)?)).filter(|_| !all.is_empty())
        };
        let all = match &tree[classes] {
            Expr::Tuple(items) => &tree.items[items.range()],
            _ => &[classes],
        };
        all.iter().try_fold(0, |kinds, class| Some(kinds | kinds_in(class)?))
    }
}

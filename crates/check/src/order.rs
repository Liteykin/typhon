//! Generators whose items the library computes too early.
//!
//! `reduce` and the like get a list of everything that a generator gives. Python computes one item,
//! calls the function, and only then computes the next one. If both print, fail or change
//! something, that is another order, so this refuses it.

use crate::changes::Calls;
use crate::walk::Checker;
use crate::{Ty, Use};
use std::ops::Range;
use typhon_base::{Diagnostic, Span};
use typhon_syntax::{BinaryOp, Builtin, Expr, ExprId, MethodKind, StmtKind, Sym};

/// Methods of built-in types that neither fail nor change anything.
const QUIET: [&str; 20] = [
    "copy",
    "count",
    "endswith",
    "find",
    "get",
    "isalpha",
    "isdigit",
    "items",
    "join",
    "keys",
    "lower",
    "lstrip",
    "replace",
    "rstrip",
    "split",
    "startswith",
    "strip",
    "title",
    "upper",
    "values",
];

impl Checker<'_, '_> {
    pub(crate) fn check_order(&mut self) {
        let gathered = std::mem::take(&mut self.gathered);
        if gathered.is_empty() {
            return;
        }
        let (tree, calls) = (self.tree, self.who_calls());
        for (value, is_one_by_one) in gathered {
            if is_one_by_one
                && matches!(self.out.types[value.index()], Ty::Each(_) | Ty::Class(_))
                && (self.is_noticed(&calls, value) || self.has_no_end(&calls, value))
            {
                let span = tree.span(value);
                let ends = [(span.before(), "list(".into()), (span.after(), ")".into())];
                let problem =
                    Diagnostic::unsupported("taking turns between this generator and what uses its items is", span);
                self.report(problem.fix("compute all items first", ends.to_vec()));
                continue;
            }
            let args = (value.index()..tree.exprs.len()).find_map(|id| match tree.exprs[id] {
                Expr::Call { args, .. } | Expr::Method { args, .. } => {
                    Some(&tree.args[args.range()]).filter(|args| args.iter().any(|arg| arg.value == value))
                }
                _ => None,
            });
            let Some(args) = args else { continue };
            if !self.is_noticed(&calls, value) {
                continue;
            }
            let functions = args.iter().filter(|arg| self.out.known.is_function(self.out.types[arg.value.index()]));
            let function = functions.map(|arg| arg.value).find(|&id| self.is_noticed(&calls, id));
            // Python doesn't even start with the generator if nobody wants any items.
            let count = args[0].value;
            let is_count = self.out.known.sure(self.out.types[count.index()]) == Ty::Int && count != value;
            let is_maybe_none = is_count && !matches!(tree[count], Expr::Int(1..));
            let (what, other, label) = match function {
                Some(function) => {
                    ("taking turns between this generator and a function", function, "this runs after each")
                }
                None if is_maybe_none => {
                    ("a generator for a number of items that could be 0", count, "this could be 0")
                }
                None => continue,
            };
            let span = tree.span(value);
            let ends = [(Span::new(span.lo, span.lo), "list(".into()), (Span::new(span.hi, span.hi), ")".into())];
            let problem = Diagnostic::unsupported(&format!("{what} is"), span).also(tree.span(other), label);
            self.report(problem.fix("compute all items first", ends.to_vec()));
        }
    }

    /// Whether an expression calls a generator that nobody knows the end of.
    fn has_no_end(&self, calls: &Calls, id: ExprId) -> bool {
        let tree = self.tree;
        let mut open: Vec<u32> = vec![];
        let look = |exprs: Range<usize>, open: &mut Vec<u32>| {
            exprs.for_each(|id| calls.callees(self, ExprId::new(id), open));
        };
        look(tree.first_of(id)..id.index() + 1, &mut open);
        let mut seen = vec![false; tree.functions.len()];
        while let Some(function) = open.pop() {
            let Some(false) = seen.get_mut(function as usize).map(|is_known| std::mem::replace(is_known, true)) else {
                continue;
            };
            let code = &tree.functions[function as usize];
            if !code.yields {
                continue;
            }
            let mut stmts = code.body.0.0 as usize..code.body.1.0 as usize;
            if stmts.any(|at| matches!(tree.stmts[at].kind, StmtKind::While { .. })) {
                return true;
            }
            look(code.exprs.0 as usize..code.exprs.1 as usize, &mut open);
        }
        false
    }

    /// Whether somebody could notice when an expression is computed, or when what it gives is called.
    fn is_noticed(&self, calls: &Calls, id: ExprId) -> bool {
        // A variable can be any function.
        if let Expr::Name(name) = self.tree[id]
            && let Use::Local(_) | Use::Global(_) = self.out.scope.get(name)
            && self.out.known.is_function(self.out.types[id.index()])
        {
            return true;
        }
        let mut seen = vec![false; self.tree.functions.len()];
        if self.is_noticed_in(calls, self.tree.first_of(id)..id.index() + 1, 0..0, false, &mut seen) {
            return true;
        }
        // An object computes its items in a method. Somebody else can take some of an iterator's.
        let Ty::Class(class) = self.out.types[id.index()] else { return false };
        let is_iterator = self.out.known.special(Ty::Class(class), Sym::NEXT).is_some();
        // Those of the library, such as a `range`, just give what they have.
        let is_library = u32::from(class) < self.tree.prelude.classes;
        is_iterator
            || !is_library
                && self.out.known.implementations(self.tree, class, Sym::ITER).into_iter().any(|function| {
                    let code = &self.tree.functions[function as usize];
                    let (exprs, body) = (code.exprs, code.body);
                    let stmts = body.0.0 as usize..body.1.0 as usize;
                    self.is_noticed_in(calls, exprs.0 as usize..exprs.1 as usize, stmts, false, &mut seen)
                })
    }

    fn is_noticed_in(
        &self,
        calls: &Calls,
        exprs: Range<usize>,
        mut stmts: Range<usize>,
        is_init: bool,
        seen: &mut [bool],
    ) -> bool {
        let tree = self.tree;
        // A new object belongs to nobody else yet.
        let is_own = |place: ExprId| is_init && matches!(tree[place], Expr::Attribute { .. });
        let is_loud = |at: usize| match tree.stmts[at].kind {
            StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } | StmtKind::PutTyped { place, .. } => {
                !is_own(place)
            }
            StmtKind::Update { op, value, .. } => self.can_fail(op, value),
            StmtKind::Change { .. } | StmtKind::Delete(_) | StmtKind::Global(_) | StmtKind::Nonlocal(_) => true,
            StmtKind::Raise { .. } | StmtKind::Assert { .. } | StmtKind::Leave { .. } => true,
            _ => false,
        };
        let callees = |id: ExprId| {
            let mut all = vec![];
            calls.callees(self, id, &mut all);
            all
        };
        stmts.any(is_loud)
            || exprs.map(ExprId::new).any(|id| {
                self.is_loud(id)
                    || !self.is_of_built_in(id)
                        && callees(id).into_iter().any(|function| {
                            let Some(is_known) = seen.get_mut(function as usize) else { return true };
                            if std::mem::replace(is_known, true) {
                                return false;
                            }
                            let code = &tree.functions[function as usize];
                            let exprs = code.exprs.0 as usize..code.exprs.1 as usize;
                            let stmts = code.body.0.0 as usize..code.body.1.0 as usize;
                            let is_init = code.kind != MethodKind::Static && tree.name(code.name) == "__init__";
                            self.is_noticed_in(calls, exprs, stmts, is_init, seen)
                        })
            })
    }

    /// Whether this calls a method of a built-in type, and not one of a class with the same name.
    fn is_of_built_in(&self, id: ExprId) -> bool {
        let Expr::Method { args, .. } = self.tree[id] else { return false };
        let object = self.tree.args[args.range()][0].value;
        matches!(self.out.known.sure(self.out.types[object.index()]), Ty::Str | Ty::List(_) | Ty::Dict(_) | Ty::Set(_))
    }

    /// Whether an operation prints, fails or changes something itself.
    fn is_loud(&self, id: ExprId) -> bool {
        let tree = self.tree;
        let type_of = |id: ExprId| self.out.known.sure(self.out.types[id.index()]);
        let is_object = |id: ExprId| matches!(type_of(id), Ty::Class(_));
        match tree[id] {
            Expr::Call { callee, args } if let Use::Builtin(builtin) = self.out.scope.get(callee) => {
                use Builtin::*;
                let args = &tree.args[args.range()];
                match builtin {
                    Int | Float | Round => !args.iter().all(|arg| type_of(arg.value).is_number()),
                    Max | Min => args.len() < 2 || args.iter().any(|arg| is_object(arg.value)),
                    Chr | Format | Hash | Input | Iter | Next | Ord | Print | Super => true,
                    _ => args.iter().any(|arg| is_object(arg.value)),
                }
            }
            Expr::SetName { .. } | Expr::Take { .. } => true,
            Expr::Binary(op, left, right) => is_object(left) || is_object(right) || self.can_fail(op, right),
            Expr::Compare(_, left, right) => is_object(left) || is_object(right),
            Expr::Unary(_, inner) => is_object(inner),
            Expr::Item { object, .. } => !matches!(type_of(object), Ty::Tuple(_)),
            Expr::Part { of, .. } | Expr::PartOfMany { of, .. } | Expr::OtherParts { of, .. } => {
                !matches!(type_of(of), Ty::Tuple(_))
            }
            Expr::Method { name, args } => {
                let args = &tree.args[args.range()];
                // Looking for an object can call its `__eq__` or `__hash__`.
                let is_quiet = QUIET.contains(&tree.symbols.name(name)) && !args.iter().any(|arg| is_object(arg.value));
                !is_object(args[0].value) && !is_quiet
            }
            _ => false,
        }
    }

    fn can_fail(&self, op: BinaryOp, right: ExprId) -> bool {
        use BinaryOp::*;
        let is_safe = match self.tree[right] {
            Expr::Int(n) => n > 0,
            Expr::Float(n) => n > 0.0,
            _ => false,
        };
        matches!(op, Div | FloorDiv | Mod | Pow | Shl | Shr) && !is_safe
    }
}

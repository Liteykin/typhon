//! Functions with one branch for each type that a value can have.
//!
//! In `settings[key]`, `settings` can be a dictionary or an object with a `__getitem__`. Then this
//! becomes a call of
//!
//! ```python
//! def split(x: X, key: K):
//!     if isinstance(x, C):
//!         return x[key]
//!     return x[key]
//! ```
//!
//! The checker makes it for the types at each place, like any function with type parameters. In
//! each of the branches it knows what `x` is.

use crate::parser::NO_FUNCTION;
use crate::*;
use typhon_base::Span;

/// What such a function does with its value.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Act {
    /// `x[key]`
    Item,
    /// `x[key] = value`
    Put,
    /// `del x[key]`
    Delete,
    /// `x op other`, or `other op x`
    Compare(CompareOp, bool),
    Binary(BinaryOp, bool),
    Unary(UnaryOp),
    /// `x.name(...)`, with what is written for each of the arguments.
    Method(Sym, Vec<Written>),
    /// `abs(x)` and the like
    Call(Builtin),
    /// `for item in x: yield item`
    Loop,
    /// The same for `reversed(x)`.
    Back,
}

/// How a call gives one of its arguments.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Written {
    pub name: Option<Sym>,
    /// `None` needs no parameter, because it is the same in all branches.
    pub is_none: bool,
}

impl Act {
    /// How many arguments there are next to the value.
    fn count(&self) -> usize {
        match self {
            Act::Item | Act::Delete | Act::Compare(..) | Act::Binary(..) => 1,
            Act::Put => 2,
            Act::Method(_, args) => args.iter().filter(|arg| !arg.is_none).count(),
            Act::Unary(_) | Act::Call(_) | Act::Loop | Act::Back => 0,
        }
    }

    /// Whether the value is the second one.
    fn is_on_right(&self) -> bool {
        matches!(self, Act::Compare(_, true) | Act::Binary(_, true))
    }
}

impl Tree<'_> {
    /// Adds such a function. Its type parameters are the types of its parameters, what the first
    /// branch is for, and for a loop what that gives. Returns its place in [`Tree::generics`].
    pub fn split(&mut self, act: &Act, span: Span) -> u32 {
        let (number, first) = (self.functions.len() as u32, self.stmts.len() as u32);
        let start = self.exprs.len() as u32;
        let mut names = vec![];
        let mut fresh = |tree: &mut Self, text: &'static str, is_type: bool| {
            let name = Name { sym: tree.symbols.fresh(text), at: span.lo };
            if is_type {
                names.push(name);
            }
            name
        };
        let mut params = vec![];
        for index in 0..=act.count() {
            let (name, ty) = (fresh(self, "x", false), fresh(self, "X", true));
            let ty = Some(self.add_made(Expr::Name(ty.sym), span));
            params.push(Param { name, ty, default: None, given: Given::ByPlace });
            if index == 1 && act.is_on_right() {
                params.swap(0, 1);
            }
        }
        let class = fresh(self, "C", true);
        let returns = matches!(act, Act::Loop | Act::Back).then(|| {
            let item = fresh(self, "R", true);
            let object = self.add_made(Expr::Name(Sym::ITER), span);
            let index = self.add_made(Expr::Name(item.sym), span);
            self.add_made(Expr::Item { object, index }, span)
        });
        let whole = act.is_on_right() as usize;
        let body = self.exprs.len() as u32;
        let x = self.add_made(Expr::Name(params[whole].name.sym), span);
        let class = self.add_made(Expr::Name(class.sym), span);
        let test = self.call_of(Builtin::IsInstance, &[x, class], span);
        let at = |offset: u32| StmtId(first + offset);
        let mut stmts = vec![];
        let end = match act {
            Act::Loop | Act::Back => {
                stmts.push(Stmt { kind: StmtKind::If { test, other: at(4) }, end: at(6) });
                for from in [2, 4] {
                    let target = fresh(self, "item", false);
                    let mut items = self.add_made(Expr::Name(params[0].name.sym), span);
                    if let Act::Back = act {
                        items = self.call_of(Builtin::Reversed, &[items], span);
                    }
                    let item = self.add_made(Expr::Name(target.sym), span);
                    let end = at(from + 2);
                    stmts.push(Stmt { kind: StmtKind::For { target, items, other: end }, end });
                    stmts.push(Stmt { kind: StmtKind::Yield(item), end });
                }
                at(6)
            }
            Act::Put | Act::Delete => {
                stmts.push(Stmt { kind: StmtKind::If { test, other: at(3) }, end: at(4) });
                for from in [2, 3] {
                    let [object, index] = [0, 1].map(|at| self.add_made(Expr::Name(params[at].name.sym), span));
                    let place = self.add_made(Expr::Item { object, index }, span);
                    let kind = match params.get(2) {
                        Some(value) => StmtKind::Put { place, value: self.add_made(Expr::Name(value.name.sym), span) },
                        None => StmtKind::Delete(place),
                    };
                    stmts.push(Stmt { kind, end: at(from + 1) });
                }
                at(4)
            }
            _ => {
                stmts.push(Stmt { kind: StmtKind::If { test, other: at(3) }, end: at(3) });
                for from in [2, 3] {
                    let value = self.act(act, &params, span);
                    stmts.push(Stmt { kind: StmtKind::Return(Some(value)), end: at(from + 1) });
                }
                at(4)
            }
        };
        self.stmts.push(Stmt { kind: StmtKind::Def(number), end });
        self.stmts.extend(stmts);
        self.stmt_spans.resize(self.stmts.len(), span);
        let list = List { start: self.params.len() as u32, len: params.len() as u32 };
        self.params.extend(params);
        let exprs = (start, self.exprs.len() as u32);
        self.functions.push(Function {
            name: Name { sym: self.symbols.fresh("split"), at: span.lo },
            params: list,
            returns,
            header: span,
            body: (at(1), end),
            exprs: (body, exprs.1),
            yields: returns.is_some(),
            remarks: Remarks { is_hidden: true, is_split: true, ..Remarks::default() },
            generic: Some(self.generics.len() as u32),
            ..NO_FUNCTION
        });
        let param =
            |name: Name| TypeParam { name, bound: None, choices: vec![], default: None, stands_for: StandsFor::Type };
        self.generics.push(Generic {
            params: names.into_iter().map(param).collect(),
            item: Item::Function(number),
            stmts: (first, end.0),
            exprs,
            functions: (number, number + 1),
            written: self.exprs[exprs.0 as usize..exprs.1 as usize].to_vec(),
            code: vec![],
        });
        self.generics.len() as u32 - 1
    }

    fn call_of(&mut self, builtin: Builtin, args: &[ExprId], span: Span) -> ExprId {
        let args = self.keep_args(args);
        self.add_made(Expr::Call { callee: Sym::of(builtin), args }, span)
    }

    /// What a branch does.
    fn act(&mut self, act: &Act, params: &[Param], span: Span) -> ExprId {
        let mut values = vec![];
        for param in params {
            let value = self.add_made(Expr::Name(param.name.sym), span);
            if matches!(act, Act::Method(..)) && values.is_empty() {
                // The checker can need a place after the object, as for the calls of the program.
                self.add_made(Expr::Skip(ExprId::new(value.index() + 2)), span);
            }
            values.push(value);
        }
        let expr = match act {
            Act::Item => Expr::Item { object: values[0], index: values[1] },
            Act::Compare(op, _) => Expr::Compare(*op, values[0], values[1]),
            Act::Binary(op, _) => Expr::Binary(*op, values[0], values[1]),
            Act::Unary(op) => Expr::Unary(*op, values[0]),
            Act::Method(name, written) => {
                let mut given = values[1..].iter();
                let mut args = vec![Arg { name: None, value: values[0] }];
                for arg in written {
                    let value = match arg.is_none {
                        true => self.add_made(Expr::NoneValue, span),
                        false => *given.next().expect("each of the others has a parameter"),
                    };
                    args.push(Arg { name: arg.name.map(|sym| Name { sym, at: span.lo }), value });
                }
                let start = self.args.len() as u32;
                self.args.extend(args);
                Expr::Method { name: *name, args: List { start, len: self.args.len() as u32 - start } }
            }
            Act::Call(builtin) => return self.call_of(*builtin, &values, span),
            Act::Put | Act::Delete | Act::Loop | Act::Back => unreachable!("these are no expressions"),
        };
        self.add_made(expr, span)
    }
}

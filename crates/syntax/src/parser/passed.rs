//! `def wrapper(*args: P.args, **kwargs: P.kwargs) -> R`: a function that takes what another
//! one takes, and passes it on with `f(*args, **kwargs)`.
//!
//! `args` stands for all of it, in the order of the parameters, whether the call names them or
//! not. So `**kwargs` never has anything left, and nothing is made while the program runs. Only
//! who looks at `args` could tell that a call was written in another way.
//!
//! `Callable[..., R]` with `*args: Any, **kwargs: Any` is the same without a name for `P`.

use super::*;
use crate::StandsFor;

/// The names of such a pair of parameters.
pub(super) struct Passed {
    args: Sym,
    others: Sym,
    /// The types of an empty dictionary.
    types: ExprId,
    /// How often something passes both on.
    count: usize,
}

/// The name of the parameters behind `Callable[..., R]`.
const ANY: &str = "...";

impl Parser<'_> {
    /// The `...` of `Callable[..., R]`, which stands for whatever the function takes.
    pub(super) fn any_params(&mut self) -> Result<ExprId> {
        let span = self.span();
        if !self.in_header || !matches!(self.tree.exprs.last(), Some(Expr::Name(Sym::CALLABLE))) {
            self.advance();
            return self.ellipsis(span.lo);
        }
        let name = match self.known_any() {
            Some(name) => name,
            None => {
                let name = Name { sym: self.tree.symbols.fresh(ANY), at: span.lo };
                self.type_params.push(TypeParam {
                    name,
                    bound: None,
                    choices: vec![],
                    default: None,
                    stands_for: StandsFor::Params,
                });
                name.sym
            }
        };
        if self.takes_any.as_mut().is_some_and(|takes| std::mem::replace(takes, true)) {
            return unsupported("a second function with `...` for its parameters is", span);
        }
        self.advance();
        Ok(self.add(Expr::Name(name), span.lo))
    }

    fn known_any(&self) -> Option<Sym> {
        let is_any = |sym: &Sym| self.tree.symbols.name(*sym) == ANY;
        self.type_params.iter().map(|param| param.name.sym).find(is_any)
    }

    /// Whether this is the type `P.args`, or `P.kwargs`.
    fn is_part_of_params(&self, ty: ExprId, part: &str) -> bool {
        let Expr::Attribute { object, name } = self.tree[ty] else { return false };
        let is_params = |sym: Sym| {
            self.type_params.iter().any(|param| param.name.sym == sym && param.stands_for == StandsFor::Params)
        };
        matches!(self.tree[object], Expr::Name(sym) if is_params(sym)) && self.tree.symbols.name(name) == part
    }

    /// `**kwargs: P.kwargs` after the parameter `*args: P.args`, which becomes one for both.
    pub(super) fn passed_params(&mut self, params: &mut [Param]) -> Result<()> {
        let Some(args) = params.last_mut().filter(|param| param.given == Given::Rest) else { return Ok(()) };
        let Some(ty) = args.ty else { return Ok(()) };
        let span = self.tree.span(ty);
        let is_any = |ty: ExprId| matches!(self.tree[ty], Expr::Name(Sym::ANY | Sym::OBJECT));
        if let Some(any) = self.known_any().filter(|_| is_any(ty)) {
            return self.passed_any(args, any);
        }
        if !self.is_part_of_params(ty, "args") {
            return Ok(());
        }
        let is_pair = self.eat(Kind::Comma) && self.eat(Kind::StarStar);
        let written = if is_pair && self.is(Kind::Name) { Some(self.name("a parameter name")?) } else { None };
        let is_pair = written.is_some() && self.eat(Kind::Colon) && {
            let other = self.annotation()?;
            self.is_part_of_params(other, "kwargs")
        };
        let Some(written) = written.filter(|_| is_pair) else {
            let name = self.source.snippet(span).trim_end_matches(".args");
            let problem = Diagnostic::new("E0204", format!("`{name}.args` needs `{name}.kwargs` next to it"), span, "");
            return Err(Box::new(problem.help(format!("for example, `*args: {name}.args, **kwargs: {name}.kwargs`"))));
        };
        self.pass(args, written);
        Ok(())
    }

    /// The same for `*args: Any, **kwargs: Any` inside a function that has a `Callable[..., R]`.
    fn passed_any(&mut self, args: &mut Param, any: Sym) -> Result<()> {
        if !(self.is(Kind::Comma) && self.ahead.kind == Kind::StarStar) {
            return Ok(());
        }
        self.advance();
        self.advance();
        let written = self.name("a parameter name")?;
        if self.eat(Kind::Colon) {
            self.annotation()?;
        }
        let object = self.add(Expr::Name(any), written.at);
        let name = self.tree.symbols.fresh("args");
        args.ty = Some(self.add(Expr::Attribute { object, name }, written.at));
        self.pass(args, written);
        Ok(())
    }

    /// Makes one parameter for both.
    fn pass(&mut self, args: &mut Param, written: Name) {
        // In an imported file, the parameter has another name by now than the one in the text.
        let args_there = self.tree.symbols.known(self.source.snippet(self.tree.name_span(args.name)));
        let [own, others] =
            [args_there, written.sym].map(|sym| (sym, self.tree.symbols.fresh(self.tree.symbols.name(sym))));
        self.renamed.extend([own, others]);
        self.here().hidden.push(written.sym);
        (args.name.sym, args.given) = (own.1, Given::All);
        let lo = written.at;
        let types = [Builtin::Str, Builtin::Int].map(|builtin| self.add(Expr::Name(Sym::of(builtin)), lo));
        let start = self.tree.items.len() as u32;
        self.tree.items.extend(types);
        let types = self.add(Expr::Tuple(List { start, len: 2 }), lo);
        self.passed.push(Passed { args: own.1, others: others.1, types, count: 0 });
    }

    /// Whether `**value` after the argument `before` passes on what `*before` leaves.
    pub(super) fn passes_on(&mut self, before: Option<ExprId>, value: ExprId) -> bool {
        let Some(Expr::Spread(items)) = before.map(|before| self.tree[before]) else { return false };
        let (Expr::Name(args), Expr::Name(others)) = (self.tree[items], self.tree[value]) else { return false };
        let Some(passed) = self.passed.iter_mut().find(|p| p.args == args && p.others == others) else { return false };
        passed.count += 1;
        self.tree.exprs[value.index()] = Expr::NoneValue;
        true
    }

    /// Looks at what else the body of such a function does with the two. Returns whether it can
    /// see how it was called.
    pub(super) fn end_passed(&mut self, stmts: StmtId, exprs: u32) -> Result<bool> {
        let Some(Passed { args, others, types, count }) = self.passed.pop() else { return Ok(false) };
        let all = || (exprs as usize..self.tree.exprs.len()).map(ExprId::new);
        let mut sees_call = all().filter(|&id| matches!(self.tree[id], Expr::Name(sym) if sym == args)).count() > count;
        for id in all().filter(|&id| matches!(self.tree[id], Expr::Name(sym) if sym == others)).collect::<Vec<_>>() {
            if !self.only_reads(id) {
                return unsupported("doing this with `**kwargs` is", self.tree.span(id));
            }
            sees_call = true;
            self.tree.exprs[id.index()] = Expr::Call { callee: Sym::of(Builtin::Dict), args: List::default() };
            self.tree.given_types.push((id, types));
        }
        let changed = self.tree.stmts[stmts.0 as usize..].iter().filter_map(|stmt| stmt.kind.sets()).map(|set| set.0);
        if let Some(name) = changed.into_iter().find(|name| name.sym == others) {
            return unsupported("changing `**kwargs` is", self.tree.name_span(name));
        }
        Ok(sees_call)
    }

    /// Whether what is around a dictionary only looks at it.
    fn only_reads(&self, id: ExprId) -> bool {
        let tree = &self.tree;
        let is_test = |stmt: &Stmt| match stmt.kind {
            StmtKind::If { test, .. } | StmtKind::While { test, .. } | StmtKind::Assert { test, .. } => test == id,
            StmtKind::For { items, .. } => items == id,
            _ => false,
        };
        let is_reader = |callee: Sym| {
            use Builtin::*;
            matches!(callee.builtin(), Some(Print | Str | Repr | Len | Bool | Sorted | List | Tuple | Dict | Set))
        };
        tree.stmts.iter().any(is_test)
            || (id.index() + 1..tree.exprs.len()).any(|other| match tree.exprs[other] {
                Expr::Show { value, .. } => value == id,
                Expr::Tuple(items) | Expr::And(items) | Expr::Or(items) => tree.items[items.range()].contains(&id),
                Expr::Unary(UnaryOp::Not, value) => value == id,
                Expr::Compare(CompareOp::In | CompareOp::NotIn, _, value) => value == id,
                Expr::Each { items, .. } => items == id,
                Expr::Call { callee, args } => {
                    is_reader(callee) && tree.args[args.range()].iter().any(|arg| arg.value == id)
                }
                Expr::Method { name, args } => {
                    let reads = matches!(tree.symbols.name(name), "items" | "keys" | "values" | "get" | "copy");
                    reads && tree.args[args.start as usize].value == id
                }
                _ => false,
            })
    }
}

//! Functions and classes with type parameters. For each set of types there is one of its own, so
//! `first(names)` is as fast as a function that somebody wrote for strings. The first set gets
//! what is written, and every other one a copy of it at the end of the tree. So everything after
//! the checker only knows functions and classes without type parameters.

use crate::*;
use std::collections::HashMap;
use typhon_base::Span;

/// `T`, `T: Shape` or `T: (int, str)`
#[derive(Clone, Debug)]
pub struct TypeParam {
    pub name: Name,
    pub bound: Option<ExprId>,
    /// If there are any, it is one of these.
    pub choices: Vec<ExprId>,
    pub default: Option<ExprId>,
    pub stands_for: StandsFor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StandsFor {
    /// `T`
    Type,
    /// `*Ts`: any number of types. What is known about them is a tuple of these types.
    Types,
    /// `**P`: all parameters of a function.
    Params,
}

/// What has type parameters, by its number.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Item {
    Function(u32),
    Class(u32),
}

/// A function or a class with type parameters, and where everything of it is in the tree.
#[derive(Clone, Debug)]
pub struct Generic {
    pub params: Vec<TypeParam>,
    pub item: Item,
    pub(crate) stmts: (u32, u32),
    pub(crate) exprs: (u32, u32),
    pub(crate) functions: (u32, u32),
    /// Its expressions, before the checker changes any of them.
    pub(crate) written: Vec<Expr>,
    /// Its statements, if the checker has left out some of them.
    pub(crate) code: Vec<Stmt>,
}

/// Where the parts of a copy are.
struct Moves {
    exprs: (u32, u32),
    /// How far each kind of thing moves.
    expr: u32,
    stmt: u32,
    function: u32,
    classes: HashMap<u32, u32>,
    names: Vec<(Sym, Sym)>,
}

impl Moves {
    fn expr(&self, id: ExprId) -> ExprId {
        let is_part = (self.exprs.0..self.exprs.1).contains(&(id.index() as u32));
        if is_part { ExprId::new(id.index() + self.expr as usize) } else { id }
    }

    fn stmt(&self, id: StmtId) -> StmtId {
        StmtId(id.0 + self.stmt)
    }

    fn name(&self, sym: Sym) -> Sym {
        self.names.iter().find(|name| name.0 == sym).map_or(sym, |name| name.1)
    }
}

/// Adds a part of a list to its end, with every entry changed.
fn again<T: Copy>(all: &mut Vec<T>, list: List, change: impl Fn(T) -> T) -> List {
    let start = all.len() as u32;
    for index in list.range() {
        all.push(change(all[index]));
    }
    List { start, len: list.len }
}

impl Tree<'_> {
    /// Makes a call of `Stack` with types for it out of the one of `Stack[int]`.
    pub(crate) fn call_with_types(&mut self, id: ExprId) {
        let Expr::Apply(List { start, len }) = self[id] else { return };
        let callee = self.args[start as usize].value;
        let Expr::Item { object, index: types } = self[callee] else { return };
        let Expr::Name(name) = self[object] else { return };
        self.exprs[id.index()] = Expr::Call { callee: name, args: List { start: start + 1, len: len - 1 } };
        // Nobody computes a type.
        self.exprs[object.index()] = Expr::Skip(callee);
        self.exprs[callee.index()] = Expr::NoneValue;
        for guard in self.guards.iter_mut().filter(|guard| guard.from == object) {
            guard.from = callee;
        }
        self.given_types.push((id, types));
    }

    /// The generic function or class that this one belongs to, if any.
    pub fn generic(&self, item: Item) -> Option<u32> {
        match item {
            Item::Function(number) => self.functions[number as usize].generic,
            Item::Class(number) => self.classes[number as usize].generic,
        }
    }

    /// Whether a function only is a pattern for others, one for each set of types.
    pub fn is_pattern(&self, function: u32) -> bool {
        self.generics.iter().any(|generic| (generic.functions.0..generic.functions.1).contains(&function))
    }

    /// Where a generic function or class is in the text, from its name to the end of its last value.
    pub fn span_of(&self, generic: &Generic) -> Span {
        let name = match generic.item {
            Item::Function(number) => self.functions[number as usize].name,
            Item::Class(number) => self.classes[number as usize].name,
        };
        let spans = &self.expr_spans[generic.exprs.0 as usize..generic.exprs.1 as usize];
        Span::new(name.at, spans.iter().map(|span| span.hi).max().unwrap_or(name.at))
    }

    /// The class with a default that this function makes for each object.
    pub fn maker_of(&self, function: u32) -> Option<u32> {
        let code = &self.functions[function as usize];
        let is_maker = code.class.is_none() && code.inner.is_none() && self.name(code.name) == "<lambda>";
        let has_it =
            |class: &Class| class.kind == ClassKind::Written && (class.methods.0..class.methods.1).contains(&function);
        if is_maker { self.classes.iter().position(has_it).map(|class| class as u32) } else { None }
    }

    /// The types between the brackets of `Stack[int]()`.
    pub fn types_given(&self, call: ExprId) -> Option<ExprId> {
        let place = self.given_types.binary_search_by_key(&call, |given| given.0).ok()?;
        Some(self.given_types[place].1)
    }

    /// The single types in the brackets after a name.
    pub fn each_type(&self, index: ExprId) -> Vec<ExprId> {
        if let Expr::Tuple(items) = self[index] { self.items[items.range()].to_vec() } else { vec![index] }
    }

    /// Whether a type has one of these names in it.
    pub fn mentions(&self, ty: ExprId, params: &[TypeParam]) -> bool {
        let is_param = |expr: &Expr| matches!(expr, Expr::Name(sym) if params.iter().any(|p| p.name.sym == *sym));
        self.exprs[self.first_of(ty)..=ty.index()].iter().any(is_param)
    }

    pub(crate) fn mentions_name(&self, ty: ExprId, name: Sym) -> bool {
        self.exprs[self.first_of(ty)..=ty.index()].iter().any(|expr| matches!(expr, Expr::Name(sym) if *sym == name))
    }

    /// Something that all of a generic function or class have in common, with a type that isn't
    /// the same for all of them.
    pub fn shared_by_all(&self, generic: u32) -> Option<&Shared> {
        let generic = &self.generics[generic as usize];
        let list = match generic.item {
            Item::Function(number) => self.functions[number as usize].defaults,
            Item::Class(number) => self.classes[number as usize].shared,
        };
        self.shared[list.range()].iter().find(|s| s.ty.is_some_and(|ty| self.mentions(ty, &generic.params)))
    }

    /// Adds another one of a generic function or class.
    pub fn copy(&mut self, generic: u32) -> Item {
        self.copy_of(self.generics[generic as usize].clone())
    }

    /// Adds a class like another one, which has the same type parameters and some `more`. Returns
    /// its number.
    pub(crate) fn copy_whole(&mut self, class: u32, more: Vec<TypeParam>) -> u32 {
        let of = self.classes[class as usize];
        let item = Item::Class(class);
        let whole = match of.generic {
            Some(generic) => self.generics[generic as usize].clone(),
            None => {
                let is_it = |stmt: &Stmt| matches!(stmt.kind, StmtKind::Class(number) if number == class);
                let first = self.stmts.iter().position(is_it).expect("it is written somewhere") as u32;
                Generic {
                    params: vec![],
                    item,
                    stmts: (first, self.stmts[first as usize].end.0),
                    exprs: (of.start, of.end),
                    functions: of.methods,
                    written: self.exprs[of.start as usize..of.end as usize].to_vec(),
                    code: vec![],
                }
            }
        };
        let place = |from: (u32, u32), now: usize| (now as u32, now as u32 + from.1 - from.0);
        let (stmts, exprs) = (place(whole.stmts, self.stmts.len()), place(whole.exprs, self.exprs.len()));
        let functions = place(whole.functions, self.functions.len());
        let Item::Class(own) = self.copy_of(whole.clone()) else { unreachable!("it is a class") };
        if of.generic.is_some() || !more.is_empty() {
            let to = |id: ExprId| ExprId::new(id.index() + (exprs.0 - whole.exprs.0) as usize);
            let params = whole.params.iter().map(|param| TypeParam {
                bound: param.bound.map(to),
                choices: param.choices.iter().copied().map(to).collect(),
                default: param.default.map(to),
                ..param.clone()
            });
            let params = params.chain(more).collect();
            let written = self.exprs[exprs.0 as usize..exprs.1 as usize].to_vec();
            self.classes[own as usize].generic = Some(self.generics.len() as u32);
            self.generics.push(Generic {
                params,
                item: Item::Class(own),
                stmts,
                exprs,
                functions,
                written,
                code: vec![],
            });
        }
        own
    }

    fn copy_of(&mut self, generic: Generic) -> Item {
        let Generic { item, stmts, exprs, functions, written, code, .. } = generic;
        let mut moves = Moves {
            exprs,
            expr: self.exprs.len() as u32 - exprs.0,
            stmt: self.stmts.len() as u32 - stmts.0,
            function: self.functions.len() as u32 - functions.0,
            classes: HashMap::new(),
            names: vec![],
        };
        // The functions that nobody can mention are known by the name alone.
        for function in functions.0..functions.1 {
            let code = self.functions[function as usize];
            if code.class.is_none() && Item::Function(function) != item {
                let text = self.name(code.name);
                moves.names.push((code.name.sym, self.symbols.fresh(text)));
            }
        }
        let shared = match item {
            Item::Function(number) => self.functions[number as usize].defaults,
            Item::Class(number) => self.classes[number as usize].shared,
        };
        if let Item::Class(number) = item {
            moves.classes.insert(number, self.classes.len() as u32);
            self.copy_class(number, &moves);
        }
        let mut hidden: Vec<u32> = vec![];
        for code in &self.functions[functions.0 as usize..functions.1 as usize] {
            hidden.extend(self.taken[code.cells.range()].iter().filter_map(|taken| taken.cell));
            hidden.extend(code.object);
        }
        for class in hidden {
            moves.classes.insert(class, self.classes.len() as u32);
            self.copy_class(class, &moves);
        }
        for expr in written {
            let expr = self.copied(expr, &moves);
            self.exprs.push(expr);
        }
        self.expr_spans.extend_from_within(exprs.0 as usize..exprs.1 as usize);
        for index in stmts.0..stmts.1 {
            let now = self.stmts[index as usize];
            let Stmt { kind, end } = code.get((index - stmts.0) as usize).copied().unwrap_or(now);
            let is_shared = |target: Name| self.shared[shared.range()].iter().any(|s| s.target.sym == target.sym);
            let kind = match kind {
                // All of them have the same one.
                StmtKind::Assign { target, .. } | StmtKind::Declare { target, .. } if is_shared(target) => {
                    StmtKind::Pass
                }
                StmtKind::Def(function) => StmtKind::Def(function + moves.function),
                StmtKind::Class(class) => StmtKind::Class(moves.classes[&class]),
                kind => kind.moved(|id| moves.expr(id), |id| moves.stmt(id)),
            };
            self.stmts.push(Stmt { kind, end: moves.stmt(end) });
        }
        self.stmt_spans.extend_from_within(stmts.0 as usize..stmts.1 as usize);
        for function in functions.0..functions.1 {
            self.copy_function(function, &moves, Item::Function(function) == item);
        }
        let place = |at: u32| self.guards.partition_point(|guard| guard.from.index() < at as usize);
        for index in place(exprs.0)..place(exprs.1) {
            let Guard { from, to, test, holds } = self.guards[index];
            let [from, to, test] = [from, to, test].map(|id| moves.expr(id));
            self.guards.push(Guard { from, to, test, holds });
        }
        let place = |at: u32| self.named.partition_point(|id| id.index() < at as usize);
        for index in place(exprs.0)..place(exprs.1) {
            self.named.push(moves.expr(self.named[index]));
        }
        let place = |at: u32| self.given_types.partition_point(|given| given.0.index() < at as usize);
        for index in place(exprs.0)..place(exprs.1) {
            let (call, types) = self.given_types[index];
            self.given_types.push((moves.expr(call), moves.expr(types)));
        }
        let is_in = |id: &&ExprId| (exprs.0..exprs.1).contains(&(id.index() as u32));
        let own: Vec<ExprId> = self.own_attributes.iter().filter(is_in).map(|&id| moves.expr(id)).collect();
        self.own_attributes.extend(own);
        match item {
            Item::Function(number) => Item::Function(number + moves.function),
            Item::Class(number) => Item::Class(moves.classes[&number]),
        }
    }

    fn copied(&mut self, expr: Expr, moves: &Moves) -> Expr {
        let to = |id| moves.expr(id);
        let arg = |arg: Arg| Arg { value: to(arg.value), ..arg };
        let items = &mut self.items;
        match expr {
            Expr::Join(list) => Expr::Join(again(items, list, to)),
            Expr::Fill { items: list, values, by } => Expr::Fill { items: again(items, list, to), values, by },
            Expr::And(list) => Expr::And(again(items, list, to)),
            Expr::Or(list) => Expr::Or(again(items, list, to)),
            Expr::List(list) => Expr::List(again(items, list, to)),
            Expr::Dict(list) => Expr::Dict(again(items, list, to)),
            Expr::Set(list) => Expr::Set(again(items, list, to)),
            Expr::Tuple(list) => Expr::Tuple(again(items, list, to)),
            Expr::Slice(list) => Expr::Slice(again(items, list, to)),
            Expr::Chain(list) => Expr::Chain(again(&mut self.links, list, |link| (link.0, to(link.1)))),
            Expr::Call { callee, args } => {
                Expr::Call { callee: moves.name(callee), args: again(&mut self.args, args, arg) }
            }
            Expr::Method { name, args } => Expr::Method { name, args: again(&mut self.args, args, arg) },
            Expr::Apply(args) => Expr::Apply(again(&mut self.args, args, arg)),
            Expr::Closure { function, defaults } => {
                Expr::Closure { function: function + moves.function, defaults: again(items, defaults, to) }
            }
            Expr::Name(sym) => Expr::Name(moves.name(sym)),
            expr => expr.moved(to),
        }
    }

    fn copy_params(&mut self, params: List, moves: &Moves) -> List {
        let to = |id| moves.expr(id);
        again(&mut self.params, params, |p| Param { ty: p.ty.map(to), default: p.default.map(to), ..p })
    }

    fn copy_function(&mut self, function: u32, moves: &Moves, is_whole: bool) {
        let mut code = self.functions[function as usize];
        code.params = self.copy_params(code.params, moves);
        code.returns = code.returns.map(|id| moves.expr(id));
        code.body = (moves.stmt(code.body.0), moves.stmt(code.body.1));
        code.exprs = (code.exprs.0 + moves.expr, code.exprs.1 + moves.expr);
        code.class = code.class.map(|class| moves.classes.get(&class).copied().unwrap_or(class));
        code.object = code.object.map(|class| moves.classes[&class]);
        let is_method = |of: u32| self.functions[of as usize].class.is_some();
        code.remarks.forwards = code.remarks.forwards.map(|of| if is_method(of) { of + moves.function } else { of });
        code.defaults = List::default();
        let cell = |t: Taken| Taken { cell: t.cell.map(|class| moves.classes[&class]), ..t };
        code.cells = again(&mut self.taken, code.cells, cell);
        if let Some(inner) = &mut code.inner {
            inner.outer = inner.outer.map(|outer| outer + moves.function);
            inner.taken = again(&mut self.taken, inner.taken, cell);
        }
        if is_whole {
            code.name.sym = self.symbols.fresh(self.symbols.name(code.name.sym));
        } else {
            code.name.sym = moves.name(code.name.sym);
            if let Some(generic) = code.generic {
                // A method with type parameters of its own.
                let mut own = self.generics[generic as usize].clone();
                own.item = Item::Function(function + moves.function);
                own.stmts = (own.stmts.0 + moves.stmt, own.stmts.1 + moves.stmt);
                own.exprs = (own.exprs.0 + moves.expr, own.exprs.1 + moves.expr);
                own.functions = (own.functions.0 + moves.function, own.functions.1 + moves.function);
                own.written = self.exprs[own.exprs.0 as usize..own.exprs.1 as usize].to_vec();
                own.code.clear();
                code.generic = Some(self.generics.len() as u32);
                self.generics.push(own);
            }
        }
        self.functions.push(code);
    }

    fn copy_class(&mut self, number: u32, moves: &Moves) {
        let mut class = self.classes[number as usize];
        class.name.sym = self.symbols.fresh(self.symbols.name(class.name.sym));
        class.base_types = class.base_types.map(|id| moves.expr(id));
        class.fields = self.copy_params(class.fields, moves);
        class.methods = (class.methods.0 + moves.function, class.methods.1 + moves.function);
        (class.start, class.end) = (class.start + moves.expr, class.end + moves.expr);
        let start = self.shared.len() as u32;
        for index in class.shared.range() {
            if !self.shared[index].is_default {
                self.shared.push(self.shared[index]);
            }
        }
        class.shared = List { start, len: self.shared.len() as u32 - start };
        let own = self.classes.len() as u32;
        let more = self.more_bases.iter().filter(|base| base.0 == number);
        let more: Vec<_> = more.map(|base| (own, base.1, base.2.map(|id| moves.expr(id)))).collect();
        self.more_bases.extend(more);
        let same = self.same_methods.iter().filter(|same| same.0 == number);
        let same: Vec<_> = same.map(|same| (own, same.1, same.2)).collect();
        self.same_methods.extend(same);
        self.classes.push(class);
    }
}

impl StmtKind {
    /// The same statement, if everything in it has moved.
    pub(crate) fn moved(self, expr: impl Fn(ExprId) -> ExprId, stmt: impl Fn(StmtId) -> StmtId) -> StmtKind {
        use StmtKind::*;
        match self {
            Assign { target, value } => Assign { target, value: expr(value) },
            AssignSame { target, value } => AssignSame { target, value: expr(value) },
            Declare { target, ty, value } => Declare { target, ty: expr(ty), value: value.map(expr) },
            Update { target, op, value } => Update { target, op, value: expr(value) },
            Put { place, value } => Put { place: expr(place), value: expr(value) },
            PutSame { place, value } => PutSame { place: expr(place), value: expr(value) },
            Together { value } => Together { value: value.map(expr) },
            Named { target, value } => Named { target, value: expr(value) },
            PutTyped { place, ty, value } => PutTyped { place: expr(place), ty: expr(ty), value: value.map(expr) },
            Change { place, op, value } => Change { place: expr(place), op, value: expr(value) },
            Delete(place) => Delete(expr(place)),
            If { test, other } => If { test: expr(test), other: stmt(other) },
            While { from, test, other } => {
                let from = expr(ExprId::new(from as usize)).index() as u32;
                While { from, test: expr(test), other: stmt(other) }
            }
            For { target, items, other } => For { target, items: expr(items), other: stmt(other) },
            Try { handlers, other, last } => Try { handlers: stmt(handlers), other: stmt(other), last: stmt(last) },
            Except { classes, name } => Except { classes: classes.map(expr), name },
            Leave { error, left, raised } => Leave { error, left: expr(left), raised: expr(raised) },
            Raise { value, cause } => Raise { value: value.map(&expr), cause: cause.map(&expr) },
            Return(value) => Return(value.map(expr)),
            Yield(value) => Yield(expr(value)),
            Assert { test, message } => Assert { test: expr(test), message: message.map(expr) },
            Expr(value) => Expr(expr(value)),
            Global(_) | Nonlocal(_) | Forget(_) | Def(_) | Class(_) | Break | Continue | Pass => self,
        }
    }
}

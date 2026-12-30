//! Methods that give back their own object, or a new one of the same class. For an object of a
//! class below, that is one of that class, which only `Self` says.

use super::*;
use typhon_syntax::{ClassKind, List, Protocol, StmtId};

/// How many variables can come from each other.
const DEEPEST: usize = 8;

/// Which of the two an expression has to be.
#[derive(Clone, Copy, PartialEq)]
enum Of {
    Object,
    Class,
}

struct Finder<'c, 't, 's> {
    checker: &'c Checker<'t, 's>,
    /// The methods that can still be ones.
    own: HashSet<u32>,
}

/// The statements of a function, without those of others inside of it.
pub(super) fn statements(tree: &Tree, function: &Function) -> impl Iterator<Item = StmtKind> {
    let (mut at, end) = function.body;
    std::iter::from_fn(move || {
        let kind = (at < end).then(|| tree[at].kind)?;
        at = if let StmtKind::Def(_) | StmtKind::Class(_) = kind { tree[at].end } else { StmtId(at.0 + 1) };
        Some(kind)
    })
}

impl Checker<'_, '_> {
    /// Whether the result of a method without a type for it should be `Self`.
    pub(crate) fn gives_own(&mut self, function: u32) -> bool {
        let Some(clues) = &self.clues else { return false };
        if clues.own.is_none() {
            let own = self.methods_with_own();
            self.clues.as_mut().expect("it is there").own = Some(own);
        }
        self.clues.as_ref().and_then(|clues| clues.own.as_ref()).is_some_and(|own| own.contains(&function))
    }

    pub(super) fn methods_with_own(&self) -> HashSet<u32> {
        let (tree, known) = (self.tree, &self.out.known);
        if tree.classes.iter().any(|class| tree.name(class.name) == "Self") {
            return HashSet::default();
        }
        let all = tree.functions.iter().enumerate().skip(tree.prelude.functions as usize);
        let is_method = |function: &Function| {
            let class = function.class.and_then(|class| known.classes.get(class as usize));
            class.is_some_and(|class| class.kind == ClassKind::Written)
                && matches!(function.kind, MethodKind::Object | MethodKind::Class | MethodKind::Property)
                && function.inner.is_none()
                && !function.yields
                && !tree.name(function.name).starts_with("__init")
        };
        let own = all.filter(|(_, function)| is_method(function)).map(|(number, _)| number as u32).collect();
        let mut finder = Finder { checker: self, own };
        loop {
            let odd: Vec<u32> = finder.own.iter().copied().filter(|&function| !finder.is_own(function)).collect();
            if odd.is_empty() {
                break;
            }
            odd.iter().for_each(|function| _ = finder.own.remove(function));
        }
        // Without a class below, the name of the class says the same.
        let own = &finder.own;
        let has_below = |function: u32| {
            let class = tree.functions[function as usize].class.expect("it is a method");
            known.family(class as u16).nth(1).is_some()
        };
        let is_needed = |&function: &u32| {
            let mut above = std::iter::successors(finder.replaced(function), |&above| finder.replaced(above));
            tree.functions[function as usize].returns.is_none()
                && (has_below(function) || above.any(|above| own.contains(&above)))
        };
        own.iter().copied().filter(is_needed).collect()
    }
}

impl Finder<'_, '_, '_> {
    /// The method of a class above that this one replaces.
    fn replaced(&self, function: u32) -> Option<u32> {
        let code = &self.checker.tree.functions[function as usize];
        let known = &self.checker.out.known;
        known.classes[known.classes[code.class? as usize].base? as usize].method(code.name.sym)
    }

    fn is_own(&self, function: u32) -> bool {
        let (tree, known) = (self.checker.tree, &self.checker.out.known);
        let code = &tree.functions[function as usize];
        if let Some(returns) = code.returns {
            return tree.is_own(returns);
        }
        let class = code.class.expect("it is a method") as u16;
        let below = known.family(class).skip(1);
        let others: Vec<u32> = below
            .filter_map(|below| known.classes[below as usize].method(code.name.sym))
            .filter(|&other| other != function)
            .collect();
        if others.iter().any(|other| !self.own.contains(other)) {
            return false;
        }
        let mut returned = self.returned(function);
        if returned.is_empty() {
            // The classes below say what it does. Any other class can be like a protocol.
            let is_plain = tree.classes[class as usize].protocol == Protocol::No;
            return is_plain && !others.is_empty() && (code.remarks.is_abstract || self.only_raises(code));
        }
        // `return self if self.name == name else None`
        let mut next = 0;
        while let Some(&value) = returned.get(next) {
            match tree[value] {
                Expr::IfElse { then, other, .. } => {
                    returned[next] = then;
                    returned.push(other);
                }
                _ => next += 1,
            }
        }
        let is_none = |value: &ExprId| matches!(tree[*value], Expr::NoneValue);
        returned.iter().any(|value| !is_none(value))
            && returned.iter().all(|value| is_none(value) || self.is_it(function, *value, Of::Object, 0))
    }

    fn statements(&self, function: u32) -> impl Iterator<Item = StmtKind> {
        statements(self.checker.tree, &self.checker.tree.functions[function as usize])
    }

    fn returned(&self, function: u32) -> Vec<ExprId> {
        let value = |kind| if let StmtKind::Return(value) = kind { value } else { None };
        self.statements(function).filter_map(value).collect()
    }

    fn only_raises(&self, code: &Function) -> bool {
        let is_raise = |kind| matches!(kind, StmtKind::Raise { .. });
        code.body.0 < code.body.1 && is_raise(self.checker.tree[StmtId(code.body.1.0 - 1)].kind)
    }

    /// Whether an expression in a method is always its own object or one of the same class, or
    /// that class itself.
    fn is_it(&self, function: u32, value: ExprId, of: Of, depth: usize) -> bool {
        let tree = self.checker.tree;
        let code = &tree.functions[function as usize];
        let deeper = |value: ExprId, of: Of| self.is_it(function, value, of, depth + 1);
        let first = |args: List| tree.args[args.range()].first().map(|arg| arg.value);
        if depth == DEEPEST {
            return false;
        }
        match tree[value] {
            Expr::Name(name) => {
                let is_first = tree.params(code).first().is_some_and(|param| param.name.sym == name);
                let own = if code.kind == MethodKind::Class { Of::Class } else { Of::Object };
                let mut sets = self.statements(function).filter_map(StmtKind::sets).filter(|set| set.0.sym == name);
                let mut others = sets.by_ref().peekable();
                (is_first && own == of || !is_first && others.peek().is_some())
                    && others.all(|(_, value)| value.is_some_and(|value| deeper(value, of)))
            }
            // `type(self)`
            Expr::Call { callee: Sym::TYPE, args } if of == Of::Class && args.len == 1 => {
                first(args).is_some_and(|value| deeper(value, Of::Object))
            }
            Expr::Attribute { object, name: Sym::DUNDER_CLASS } if of == Of::Class => deeper(object, Of::Object),
            // `cls(...)`
            Expr::Call { callee, .. } if of == Of::Object && code.kind == MethodKind::Class => {
                tree.params(code).first().is_some_and(|param| param.name.sym == callee)
            }
            // `type(self)(...)`
            Expr::Apply(args) if of == Of::Object => first(args).is_some_and(|class| deeper(class, Of::Class)),
            Expr::Method { name, args } if of == Of::Object => {
                let Some(object) = first(args) else { return false };
                let known = &self.checker.out.known;
                let class = &known.classes[code.class.expect("it is a method") as usize];
                let is_super = matches!(tree[object], Expr::Call { callee, .. } if callee == Sym::of(Builtin::Super));
                let called = match is_super {
                    true => class.base.and_then(|base| known.classes[base as usize].method(name)),
                    false => class.method(name),
                };
                let is_right = |called: u32| match tree.functions[called as usize].kind {
                    MethodKind::Class => deeper(object, Of::Class) || deeper(object, Of::Object),
                    _ => deeper(object, Of::Object),
                };
                let is_own = |&called: &u32| {
                    self.own.contains(&called)
                        || tree.functions[called as usize].returns.is_some_and(|returns| tree.is_own(returns))
                };
                called.filter(is_own).is_some_and(|called| is_super || is_right(called))
            }
            Expr::IfElse { then, other, .. } => deeper(then, of) && deeper(other, of),
            Expr::Or(items) => tree.items[items.range()].iter().all(|&item| deeper(item, of)),
            _ => false,
        }
    }
}

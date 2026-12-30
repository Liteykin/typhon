//! Coroutines that only the `await` around their call can go on with. That place knows whose code
//! it is, so it needs no search, and a task never gets one of them.

use crate::build::Builder;
use crate::{Program, Set};
use typhon_check::{Ty, Use};
use typhon_syntax::{Expr, ExprId, Pause, Sym};

impl Program<'_, '_> {
    /// The functions that an expression can call, or none if that isn't certain. `meaning` says what
    /// a name stands for.
    pub(crate) fn called_by(&self, id: ExprId, meaning: impl Fn(Sym) -> Use) -> Vec<u32> {
        let (tree, known) = (self.tree, &self.checked.known);
        let method = |class: u16, name| known.classes[class as usize].method(name).into_iter().collect();
        match tree[id] {
            Expr::Call { callee, .. } => match meaning(callee) {
                Use::Function(function) => vec![function],
                _ => vec![],
            },
            Expr::Method { name, args } => match self.checked.ty(tree.args[args.start as usize].value) {
                Ty::Class(class) => known.implementations(tree, class, name),
                Ty::Type(class) => method(class, name),
                Ty::Super(class) => known.classes[class as usize].base.map_or(vec![], |base| method(base, name)),
                _ => vec![],
            },
            _ => vec![],
        }
    }

    /// The same if all of them make a coroutine.
    fn coroutines_of(&self, id: ExprId, meaning: impl Fn(Sym) -> Use) -> Vec<u32> {
        let found = self.called_by(id, meaning);
        let is_coroutine = |&function: &u32| {
            let code = &self.tree.functions[function as usize];
            code.remarks.is_async && !code.yields && self.makes_object(function)
        };
        if found.iter().all(is_coroutine) { found } else { vec![] }
    }

    /// The functions whose coroutines are all awaited right where they are made.
    pub(crate) fn find_awaited(&self) -> Set {
        let tree = self.tree;
        let meaning = |name| self.checked.scope.get(name);
        let (mut awaited, mut found) = (vec![false; tree.exprs.len()], Set::default());
        for expr in &tree.exprs {
            if let Expr::Pause { how: Pause::Await, value, .. } = *expr {
                let functions = self.coroutines_of(value, meaning);
                awaited[value.index()] = !functions.is_empty();
                functions.into_iter().for_each(|function| found.insert(function));
            }
        }
        // Whatever else is done with a function or a method of that name can keep its coroutine.
        let (mut functions, mut methods) = (Set::default(), Set::default());
        for (expr, _) in tree.exprs.iter().zip(awaited).filter(|(_, is_awaited)| !is_awaited) {
            match *expr {
                Expr::Call { callee: name, .. } | Expr::Name(name) => {
                    if let Use::Function(function) = meaning(name) {
                        functions.insert(function);
                    }
                }
                Expr::Method { name, .. } | Expr::Attribute { name, .. } => methods.insert(name.0),
                _ => {}
            }
        }
        let mut all = Set::default();
        for (number, code) in tree.functions.iter().enumerate() {
            let name = tree.symbols.name(code.name.sym);
            let is_kept = functions.has(number as u32)
                || code.class.is_some() && (methods.has(code.name.sym.0) || name.starts_with("__"));
            if found.has(number as u32) && !is_kept {
                all.insert(number as u32);
            }
        }
        all
    }
}

impl Builder<'_, '_, '_> {
    /// The functions whose code goes on in this `await`, or none if it could be any.
    pub(crate) fn awaited_by(&self, value: ExprId) -> Vec<u32> {
        self.program.coroutines_of(value, |name| self.locals.resolve(&self.program.checked.scope, name))
    }
}

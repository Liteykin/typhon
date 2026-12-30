//! `MISSING = sentinel("MISSING")`: an object that is its own type, as in `int | MISSING`.
//!
//! It gets a class that nothing else has. So `x is MISSING` asks for that class, and tells the
//! parts of a union apart like any other `isinstance`.

use super::closures::NO_CLASS;
use super::*;

impl Parser<'_> {
    /// Gives the value of `name = sentinel(...)` a class of its own.
    pub(super) fn note_sentinel(&mut self, name: Sym, value: ExprId) {
        let Expr::Call { callee, args } = self.tree[value] else { return };
        let is_alone = self.depth == 0 && !self.in_loop && self.is_outside();
        if !is_alone || !self.is_library_class(callee, "sentinel") {
            return;
        }
        let lo = self.tree.span(value).lo;
        let class = Name { sym: self.tree.symbols.fresh("sentinel"), at: lo };
        let functions = self.tree.functions.len() as u32;
        self.tree.classes.push(Class {
            name: class,
            file: self.file as u32,
            base: Some(Name { sym: callee, at: lo }),
            shared: List { start: self.tree.shared.len() as u32, len: 0 },
            is_final: true,
            methods: (functions, functions),
            end: self.tree.exprs.len() as u32,
            ..NO_CLASS
        });
        self.tree.exprs[value.index()] = Expr::Call { callee: class.sym, args };
        self.tree.sentinels.push((name, class.sym));
    }

    /// The class of a sentinel with this name. Nothing changes for any other name.
    pub(super) fn sentinel_type(&self, name: Sym) -> Sym {
        self.tree.sentinels.iter().find(|known| known.0 == name).map_or(name, |known| known.1)
    }

    /// `x is MISSING` and `x is not MISSING`, for something on the left side that has a name.
    pub(super) fn is_sentinel(&mut self, op: CompareOp, value: ExprId, with: ExprId, lo: u32) -> Option<ExprId> {
        let Expr::Name(name) = self.tree[with] else { return None };
        let class = self.sentinel_type(name);
        if class == name || !matches!(op, CompareOp::Is | CompareOp::IsNot) {
            return None;
        }
        self.tree.exprs[with.index()] = Expr::Name(class);
        let test = self.call_with(Sym::of(Builtin::IsInstance), &[value, with], lo);
        Some(if op == CompareOp::Is { test } else { self.add(Expr::Unary(UnaryOp::Not, test), lo) })
    }

    /// Whether a name is that of a class that is there without an import.
    pub(super) fn is_library_class(&self, name: Sym, text: &str) -> bool {
        let is_own = |class: Name| class.sym == name && self.source.file_of(class.at) != Source::FUNCTIONS;
        self.tree.symbols.name(name) == text && !self.tree.classes.iter().any(|class| is_own(class.name))
    }
}

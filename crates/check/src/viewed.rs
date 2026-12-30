//! What a `memoryview` wants from everything around it.
//!
//! A `bytearray` can't change its size while there is a view of it. Python gives a view back at the
//! end of its function, and here that happens earlier. So a view counts until the program releases
//! it. Only one that nobody keeps is gone right after its use, here as there.

use crate::walk::Checker;
use crate::{Ty, Use};
use std::collections::{HashMap, HashSet};
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, Builtin, Expr, ExprId, StmtKind, Sym};

/// How a program treats its views.
pub struct Viewed {
    /// The function to call once the size of a `bytearray` could be another one.
    pub resized: u32,
    /// The method that says that a view is gone.
    pub let_go: u32,
    /// The views that are only made for what happens next.
    pub fleeting: HashSet<ExprId>,
    /// The method that says that a function is done with a view.
    pub passed: u32,
    /// The calls that get a view which nobody else has, for each of those.
    pub calls: HashMap<ExprId, ExprId>,
}

/// The functions that are done with a view when they return.
const USES: [Builtin; 9] = [
    Builtin::Len,
    Builtin::List,
    Builtin::Tuple,
    Builtin::Sum,
    Builtin::Min,
    Builtin::Max,
    Builtin::Sorted,
    Builtin::Bytes,
    Builtin::ByteArray,
];

impl Checker<'_, '_> {
    /// `bytes(view)` and `bytearray(view)`
    pub(crate) fn bytes_of_view(&mut self, id: ExprId, builtin: Builtin) {
        if self.clues.is_some() {
            return;
        }
        let name = if builtin == Builtin::Bytes { "_bytes_of" } else { "_bytearray_of" };
        self.becomes_library_call(id, name, Source::VALUES);
    }

    /// Reports a view where Python takes the bytes in it, and not its numbers.
    pub(crate) fn wants_bytes_of_view(&mut self, id: ExprId) {
        if self.clues.is_none() && self.out.known.is_view(self.out.types[id.index()]) {
            let span = self.tree.span(id);
            let problem = Diagnostic::unsupported("a `memoryview` as the bytes for this is", span);
            let edits = vec![(span.before(), "bytes(".into()), (span.after(), ")".into())];
            self.report(problem.fix("make some of it", edits));
        }
    }

    /// Finds the views that nobody keeps.
    pub(crate) fn find_viewed(&mut self) {
        let Some(class) = self.out.known.view else { return };
        let tree = self.tree;
        let name = |function: &u32| tree.name(tree.functions[*function as usize].name);
        let (from, to) = tree.classes[class as usize].methods;
        // Some of these names end with a space, so that no program can write them.
        let method = |wanted: &str| (from..to).find(|method| name(method).trim_end() == wanted);
        let resized = self.library_function("_resized", Source::VALUES);
        let parts = (method("_give_back"), method("_passed"), resized);
        let (Some(let_go), Some(passed), Some(resized)) = parts else { unreachable!("the library has them") };
        let mut fleeting = HashSet::default();
        for expr in &tree.exprs {
            let (view, others) = match *expr {
                Expr::Method { args, .. } => {
                    let args = &tree.args[args.range()];
                    (args[0].value, args[1..].iter().map(|arg| arg.value).collect())
                }
                Expr::Item { object, index } => (object, vec![index]),
                Expr::Attribute { object, .. } => (object, vec![]),
                Expr::Compare(_, left, right) if self.is_new_view(left) => (left, vec![right]),
                Expr::Compare(_, left, right) => (right, vec![left]),
                Expr::Call { callee, args } if self.only_uses(callee) => match tree.args[args.range()] {
                    [Arg { value, .. }] => (value, vec![]),
                    _ => continue,
                },
                _ => continue,
            };
            if self.is_new_view(view) && others.iter().all(|&other| self.is_harmless(other)) {
                fleeting.insert(view);
            }
        }
        for stmt in &tree.stmts {
            // A part of one view that becomes a part of another one.
            if let StmtKind::Put { place, value } = stmt.kind
                && let Expr::Item { object, index } = tree[place]
                && self.out.known.is_view(self.out.types[object.index()])
                && self.is_new_view(value)
                && [object, index].iter().all(|&other| self.is_harmless(other))
            {
                fleeting.insert(value);
            }
            // The view is still there while the other side is computed.
            if let StmtKind::Change { place, value, .. } = stmt.kind
                && let Expr::Item { object, .. } = tree[place]
                && !self.is_harmless(value)
            {
                fleeting.remove(&object);
            }
        }
        let mut calls = HashMap::new();
        for (index, expr) in tree.exprs.iter().enumerate() {
            // What a function returns could be the view itself.
            let returns = self.out.types[index];
            let is_plain = matches!(returns, Ty::None | Ty::Str) || returns.is_number();
            if let Expr::Call { callee, args } = *expr
                && let Use::Function(function) = self.out.scope.get(callee)
                && is_plain
                && !self.catches(function)
            {
                let views = tree.args[args.range()].iter().map(|arg| arg.value);
                calls.extend(views.filter(|&view| self.is_new_view(view)).map(|view| (view, ExprId::new(index))));
            }
        }
        if let Some((_, &call)) = calls.iter().next() {
            self.note_call(call, passed);
        }
        // Nobody calls this method for them until they are lowered.
        if let Some(&view) = fleeting.iter().next() {
            self.note_call(view, let_go);
        }
        self.out.viewed = Some(Viewed { resized, let_go, fleeting, passed, calls });
    }

    /// Whether a function handles exceptions. In Python, one that somebody keeps has the variables
    /// of the function with it, and so the views in them.
    fn catches(&self, function: u32) -> bool {
        let (from, to) = self.tree.functions[function as usize].body;
        let body = &self.tree.stmts[from.0 as usize..to.0 as usize];
        body.iter().any(|stmt| matches!(stmt.kind, StmtKind::Except { .. }))
    }

    fn only_uses(&self, callee: Sym) -> bool {
        USES.iter().any(|&builtin| Sym::of(builtin) == callee)
            || ["_bytes_of", "_bytearray_of"].contains(&self.tree.symbols.name(callee))
    }

    /// Whether an expression makes a view that nobody else has.
    fn is_new_view(&self, id: ExprId) -> bool {
        let is_view = |id: ExprId| self.out.known.is_view(self.out.types[id.index()]);
        is_view(id)
            && match self.tree[id] {
                Expr::Call { callee, .. } => self.tree.symbols.name(callee) == "memoryview",
                Expr::Item { object, .. } => is_view(object),
                Expr::Method { name, args } => {
                    let object = self.tree.args[args.range()][0].value;
                    match self.tree.symbols.name(name) {
                        "cast" | "toreadonly" => is_view(object),
                        "getbuffer" => self.is_object_of_library(self.out.types[object.index()]),
                        _ => false,
                    }
                }
                _ => false,
            }
    }

    /// Whether this is an object of a class of the library, such as a `BytesIO`.
    fn is_object_of_library(&self, ty: Ty) -> bool {
        let Ty::Class(class) = ty else { return false };
        Source::is_library(self.source.file_of(self.out.known.classes[class as usize].name.at))
    }

    /// Whether nothing can happen to a `bytearray` while this is computed.
    fn is_harmless(&self, id: ExprId) -> bool {
        let is_number = |id: ExprId| self.out.types[id.index()].is_number();
        match self.tree[id] {
            Expr::Int(_) | Expr::Bool(_) | Expr::NoneValue | Expr::Str(_) | Expr::Bytes(_) | Expr::Name(_) => true,
            Expr::Unary(_, inner) => is_number(inner) && self.is_harmless(inner),
            Expr::Binary(_, left, right) => [left, right].iter().all(|&side| is_number(side) && self.is_harmless(side)),
            // This is what `1:3` becomes for the method of a class.
            Expr::Call { callee, args } if self.tree.symbols.name(callee) == "slice" => {
                self.tree.args[args.range()].iter().all(|arg| self.is_harmless(arg.value))
            }
            Expr::Slice(bounds) => self.tree.items[bounds.range()].iter().all(|&bound| self.is_harmless(bound)),
            _ => self.is_new_view(id),
        }
    }
}

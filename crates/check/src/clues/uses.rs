//! What a function does with its parameters, which says how much it has to expect of them.

use super::*;
use typhon_syntax::{CompareOp, Protocol, UnaryOp};

/// The uses of a parameter that a function only looks at.
#[derive(Clone, Copy)]
pub(super) struct Uses {
    /// The least that is enough for all of them.
    pub view: View,
    /// Whether each item has a meaning of its own, as in `x, y = point`.
    pub takes_apart: bool,
}

impl Checker<'_, '_> {
    /// Notes what `other` is used for in `__eq__(self, other)`.
    pub(crate) fn note_other(&mut self, id: ExprId) {
        let Some(function) = self.current.map(|function| &self.tree.functions[function as usize]) else { return };
        let is_other = matches!(function.name.sym, Sym::EQ | Sym::NE)
            && matches!((self.tree[id], self.tree.params(function)), (Expr::Name(name), [_, other]) if name == other.name.sym);
        if is_other && !self.has_tested(id) {
            self.clues.as_mut().expect("only called with clues").untested.insert(id);
        }
    }

    /// Notes what all functions do with their parameters, after a round.
    pub(crate) fn note_uses(&mut self) {
        self.note_protocols();
        self.note_opens();
        self.note_loops();
        let Some(mut clues) = self.clues.take() else { return };
        for function in &self.tree.functions[self.tree.prelude.functions as usize..] {
            let skip = (function.class.is_some() && function.kind != MethodKind::Static) as usize;
            for param in self.tree.params(function).iter().skip(skip).filter(|param| param.ty.is_none()) {
                let slot = slot_for(self.source, self.tree, param.name);
                let known = clues.known(slot).map(|ty| self.out.known.sure(ty));
                match known {
                    Some(Ty::Each(_) | Ty::Tuple(_)) if self.only_looks(function, param.name) => {
                        clues.uses.extend(self.uses(function, param.name).map(|uses| (slot, uses)));
                    }
                    _ => _ = clues.uses.remove(&slot),
                }
                if matches!(function.name.sym, Sym::EQ | Sym::NE) && known.is_some() {
                    match self.takes_objects(function, &clues.untested) {
                        true => clues.objects.insert(slot),
                        false => clues.objects.remove(&slot),
                    };
                }
            }
        }
        self.clues = Some(clues);
    }

    /// Notes what the objects of all classes give in a loop, and which functions only need that.
    fn note_loops(&mut self) {
        let classes = 0..self.out.known.classes.len() as u16;
        let items = classes.filter_map(|class| Some((class, self.in_loop(class, Sym::ITER)?)));
        self.out.known.in_loops = items.collect();
        if self.out.known.in_loops.is_empty() {
            return;
        }
        let Some(mut clues) = self.clues.take() else { return };
        for function in &self.tree.functions[self.tree.prelude.functions as usize..] {
            for param in self.tree.params(function).iter().filter(|param| param.ty.is_none()) {
                let slot = slot_for(self.source, self.tree, param.name);
                let gives = |ty| matches!(self.out.known.sure(ty), Ty::Class(class) if self.out.known.in_loops.contains_key(&class));
                let is_object = clues.facts.get(&slot).is_some_and(|facts| facts.seen.iter().any(|&(ty, _)| gives(ty)));
                if is_object && self.only_looks(function, param.name) {
                    clues.loops.insert(slot);
                }
            }
        }
        self.clues = Some(clues);
    }

    /// What `__iter__` gives, or the `__next__` of what that returns.
    fn in_loop(&self, class: u16, method: Sym) -> Option<Ty> {
        let number = self.out.known.classes[class as usize].method(method)?;
        let function = &self.tree.functions[number as usize];
        let written = function.returns.and(self.out.signatures[number as usize].returns);
        match written.or_else(|| self.known_here(self.slot_named(function.name)))? {
            ty if method == Sym::NEXT => Some(ty),
            Ty::Class(class) if method == Sym::ITER => self.in_loop(class, Sym::NEXT),
            ty @ Ty::Each(_) => self.out.known.item(ty),
            _ => None,
        }
    }

    /// The classes that have all that a protocol asks for say what its methods take and return.
    fn note_protocols(&mut self) {
        let tree = self.tree;
        if self.clues.is_none() || tree.classes.iter().all(|class| class.protocol == Protocol::No) {
            return;
        }
        for protocol in 0..tree.classes.len() {
            let (from, to) = tree.classes[protocol].methods;
            if tree.classes[protocol].protocol == Protocol::No || from == to {
                continue;
            }
            let fits = |&class: &usize| {
                tree.classes[class].protocol == Protocol::No && self.lacks_name(class as u16, protocol as u16).is_none()
            };
            let classes: Vec<usize> = (0..tree.classes.len()).filter(fits).collect();
            for (asked, class) in (from..to).flat_map(|asked| classes.iter().map(move |&class| (asked, class))) {
                if let Some(own) = self.out.known.classes[class].method(tree.functions[asked as usize].name.sym) {
                    self.note_asked_method(asked, own);
                }
            }
        }
    }

    fn note_asked_method(&mut self, asked: u32, own: u32) {
        let [(asked, wants), (own, gives)] = [asked, own].map(|number| {
            let function = &self.tree.functions[number as usize];
            (function, self.types_noted(function, number))
        });
        let takes_many = |function| self.tree.params(function).iter().any(|param| param.takes_many());
        let is_same = asked.kind == own.kind && wants.len() == gives.len() && ![asked, own].into_iter().any(takes_many);
        if !is_same || !asked.remarks.is_abstract {
            return;
        }
        let skip = (asked.kind != MethodKind::Static) as usize;
        for ((wanted, known, _), (name, found, is_result)) in wants.into_iter().zip(gives).skip(skip) {
            match (known, found) {
                (Err(_), Ok(ty) | Err(Some(ty))) => self.note(self.slot_named(wanted), ty, self.tree.name_span(name)),
                (Ok(ty) | Err(Some(ty)), Err(None)) if !is_result => {
                    self.note(self.slot_named(name), ty, self.tree.name_span(wanted));
                }
                _ => {}
            }
        }
    }

    /// The types of all parameters and of the result: `Ok` for those that somebody wrote down.
    fn types_noted(&self, function: &Function, number: u32) -> Vec<(Name, Result<Ty, Option<Ty>>, bool)> {
        let signature = &self.out.signatures[number as usize];
        let params = self.tree.params(function).iter().zip(&signature.params);
        let params = params.map(|(param, &ty)| (param.name, param.ty.map(|_| ty), false));
        let result = (function.name, function.returns.and(signature.returns), true);
        let known = |name: Name| self.known_here(self.slot_named(name)).filter(|&ty| ty != Ty::Unknown);
        params.chain([result]).map(|(name, ty, is_result)| (name, ty.ok_or_else(|| known(name)), is_result)).collect()
    }

    /// Whether every use of `other` is a test, or comes after one.
    fn takes_objects(&self, function: &Function, untested: &HashSet<ExprId>) -> bool {
        let mut tests = HashSet::default();
        for id in (function.exprs.0..function.exprs.1).map(|id| ExprId::new(id as usize)) {
            match self.tree[id] {
                Expr::Call { callee, args } if callee == Sym::of(Builtin::IsInstance) && args.len > 0 => {
                    tests.insert(self.tree.args[args.start as usize].value);
                }
                Expr::Compare(CompareOp::Is | CompareOp::IsNot, left, right) => tests.extend([left, right]),
                _ => {}
            }
        }
        let is_here = |id: &&ExprId| (function.exprs.0..function.exprs.1).contains(&(id.index() as u32));
        untested.iter().filter(is_here).all(|id| tests.contains(id))
    }

    /// The least that the uses of a parameter need. Nothing if there is no use.
    fn uses(&self, function: &Function, param: Name) -> Option<Uses> {
        let tree = self.tree;
        let is_it = |id: ExprId| matches!(tree[id], Expr::Name(name) if name == param.sym);
        let mut uses = Uses { view: View::Iterable, takes_apart: false };
        let mut is_used = false;
        let mut needs = |id: ExprId, view: View| {
            if is_it(id) {
                uses.view = uses.view.min(view);
            }
        };
        for at in function.body.0.0..function.body.1.0 {
            if let StmtKind::If { test, .. } | StmtKind::While { test, .. } | StmtKind::Assert { test, .. } =
                tree[typhon_syntax::StmtId(at)].kind
            {
                needs(test, View::Collection);
            }
        }
        for id in (function.exprs.0..function.exprs.1).map(|id| ExprId::new(id as usize)) {
            is_used |= is_it(id);
            match tree[id] {
                Expr::Unary(UnaryOp::Not, inner) => needs(inner, View::Collection),
                Expr::And(items) | Expr::Or(items) => {
                    tree.items[items.range()].iter().for_each(|&item| needs(item, View::Collection));
                }
                Expr::IfElse { test, .. } => needs(test, View::Collection),
                Expr::Compare(CompareOp::In | CompareOp::NotIn, _, whole) => needs(whole, View::Collection),
                Expr::Item { object, index } => {
                    needs(object, View::Sequence);
                    uses.takes_apart |= is_it(object) && tree.literal_int(index).is_some();
                }
                Expr::Part { of, .. } | Expr::PartOfMany { of, .. } | Expr::OtherParts { of, .. } => {
                    needs(of, View::Sequence);
                    uses.takes_apart |= is_it(of);
                }
                Expr::Call { callee, args } if args.len > 0 => {
                    let first = tree.args[args.start as usize].value;
                    if callee == Sym::of(Builtin::Reversed) {
                        needs(first, View::Sequence);
                    } else if callee == Sym::of(Builtin::Len) || callee == Sym::of(Builtin::Bool) {
                        needs(first, View::Collection);
                    }
                }
                Expr::Method { name, args } if matches!(tree.symbols.name(name), "index" | "count") => {
                    needs(tree.args[args.start as usize].value, View::Sequence);
                }
                _ => {}
            }
        }
        is_used.then_some(uses)
    }
}

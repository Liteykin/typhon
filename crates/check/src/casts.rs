//! `cast` and `assert_never`: what a program says about a value, and Python believes.
//!
//! Python does nothing for a `cast`, whatever is in it. Here it has to be true. What the checker
//! already knows costs nothing, what it can't know is tested while the program runs, and what is
//! impossible is a problem right away. `assert_never(value)` stands where nothing gets to, as
//! long as every value has been dealt with before.

use crate::Ty;
use crate::walk::Checker;
use typhon_base::{Diagnostic, listed};
use typhon_syntax::{Arg, ExprId, Sym};

impl Checker<'_, '_> {
    /// `cast(int, value)`
    pub(crate) fn cast(&mut self, args: &[Arg]) -> Ty {
        let (ty, value) = (args[0].value, args[1].value);
        let wanted = self.annotation(ty, false);
        let found = self.value(value);
        if found == Ty::Unknown || wanted == Ty::Unknown {
            return wanted;
        }
        if !self.can_turn_out(found, wanted) {
            let because = Some((self.tree.span(ty), "the `cast` says so"));
            if self.fit(value, wanted, because) && self.tree.has_literals {
                self.check_literals(value, ty, "the `cast` says so");
            }
        }
        wanted
    }

    /// `assert_type(value, int)`
    pub(crate) fn assert_type(&mut self, args: &[Arg]) -> Ty {
        let (value, ty) = (args[0].value, args[1].value);
        self.value(value);
        let found = self.settle(value);
        let wanted = self.annotation(ty, false);
        if found != wanted && ![found, wanted].contains(&Ty::Unknown) {
            let title = format!("this is {}, and not {}", self.a(found), self.a(wanted));
            let problem = Diagnostic::new("E0201", title, self.tree.span(value), "");
            self.report(problem.also(self.tree.span(ty), "the `assert_type` says so"));
        }
        found
    }

    /// Whether a value of one type can have another one that says more.
    fn can_turn_out(&self, found: Ty, wanted: Ty) -> bool {
        let known = &self.out.known;
        let (all, sure) = (known.sure(found), known.sure(wanted));
        let is_sure = matches!(found, Ty::Maybe(_)) && !matches!(wanted, Ty::Maybe(_));
        let is_part = match (all, sure) {
            (Ty::Class(base), Ty::Class(class)) => known.is_below(class, base),
            (Ty::Union(_), _) => known.choices(sure).iter().all(|ty| known.choices(all).contains(ty)),
            _ => false,
        };
        found != wanted && (is_part || is_sure && all == sure)
    }

    /// Whether a call is `assert_never(value)`, and the code of that doesn't matter: because
    /// nothing gets to it, or because something is left and that is a problem.
    pub(crate) fn is_never(&mut self, callee: Sym, args: &[Arg]) -> bool {
        let [Arg { value, .. }] = *args else { return false };
        if self.tree.symbols.name(callee) != "_assert_never" {
            return false;
        }
        self.value(value);
        if !self.flow.reachable || self.out.types[value.index()] == Ty::Unknown {
            return true;
        }
        let left = self.still_possible(value);
        if left.is_empty() {
            return false;
        }
        let names: Vec<&str> = left.iter().map(String::as_str).collect();
        let span = self.tree.span(value);
        let title = format!("`{}` can still be {} here", self.source.snippet(span), listed(&names, "or"));
        let problem = Diagnostic::new("E0201", title, span, "nothing should be left of it");
        self.report(problem.help("deal with it before this"));
        true
    }

    /// What a value can be after all tests up to here, as somebody would write it.
    fn still_possible(&mut self, value: ExprId) -> Vec<String> {
        const MOST: usize = 4;
        let ty = self.out.types[value.index()];
        let sure = self.out.known.sure(ty);
        let is_enum = matches!(sure, Ty::Class(class) if self.tree.classes[class as usize].members > 0
            && !self.tree.classes[class as usize].is_flag);
        let mut left: Vec<String> = match self.possible(value) {
            Some(literals) => literals.into_iter().map(|literal| self.literal_text(literal)).collect(),
            None if is_enum => self.members_left(value),
            None => {
                let known = &self.out.known;
                known.choices(sure).iter().map(|&ty| format!("`{}`", known.name(ty))).collect()
            }
        };
        if left.len() > MOST {
            let others = left.split_off(MOST - 1).len();
            left.push(format!("{others} others"));
        }
        if matches!(ty, Ty::Maybe(_)) {
            left.push("`None`".into());
        }
        left
    }
}

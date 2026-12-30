//! `*Ts`: a type parameter that stands for any number of types, as in
//! `def later[*Ts](do: Callable[[*Ts], None], *args: *Ts)`.
//!
//! What it stands for is the type of a tuple with all of them. So `*args` is an ordinary tuple of
//! which every part has a type of its own, and `do(*args)` knows them all.

use crate::generics::Found;
use crate::walk::Checker;
use crate::{Kind, Ty};
use typhon_base::Diagnostic;
use typhon_syntax::{Expr, ExprId, Param, StandsFor, TypeParam};

impl Checker<'_, '_> {
    /// The types in a list like the one in `tuple[int, *Ts]`.
    pub(crate) fn types_in(&mut self, written: &[ExprId], can_be_nothing: bool) -> Vec<Ty> {
        let mut types = vec![];
        for &id in written {
            let several = match self.tree[id] {
                Expr::Spread(several) => several,
                Expr::NoneValue if can_be_nothing => {
                    types.push(Ty::None);
                    continue;
                }
                _ => {
                    types.push(self.annotation(id, false));
                    continue;
                }
            };
            match self.annotation(several, false) {
                Ty::Tuple(tuple) => types.extend_from_slice(&self.out.known.tuples[tuple as usize]),
                Ty::Unknown => types.push(Ty::Unknown),
                ty => {
                    let span = self.tree.span(several);
                    let problem = match self.out.known.kind(ty) {
                        Some(Kind::Tuple) => Diagnostic::unsupported("any number of types between others is", span),
                        _ => {
                            let title = format!("`*` needs several types, not {}", self.a(ty));
                            Diagnostic::new("E0204", title, span, "")
                        }
                    };
                    self.report(problem);
                    types.push(Ty::Unknown);
                }
            }
        }
        types
    }

    /// The type of `args` in `*args: *Ts`.
    pub(crate) fn types_of_rest(&mut self, written: ExprId) -> Ty {
        let types = self.types_in(&[written], false);
        self.out.known.tuple_of(types)
    }

    /// Finds type parameters in such a list if it stands for these types.
    pub(crate) fn find_in_each(&mut self, written: &[ExprId], types: &[Ty], found: &mut Found) {
        let several = written.iter().position(|&id| matches!(self.tree[id], Expr::Spread(_)));
        let Some(first) = several else {
            return written.iter().zip(types).for_each(|(&id, &ty)| self.find_in(id, ty, None, found));
        };
        let after = written.len() - first - 1;
        let Some(end) = types.len().checked_sub(after).filter(|&end| end >= first) else { return };
        self.find_in_each(&written[..first], &types[..first], found);
        self.find_in_each(&written[first + 1..], &types[end..], found);
        self.find_several(written[first], &types[first..end], found);
    }

    /// The same for what is behind a single `*Ts`.
    pub(crate) fn find_several(&mut self, written: ExprId, types: &[Ty], found: &mut Found) {
        let Expr::Spread(several) = self.tree[written] else { return };
        let Expr::Name(name) = self.tree[several] else { return };
        let Some(place) = found.iter().position(|found| found.0 == name) else { return };
        let known = &mut self.out.known;
        let mut types: Vec<Ty> = types.iter().map(|&ty| known.widened(ty)).collect();
        if types.iter().any(|&ty| ty != Ty::None && !known.is_complete(ty)) {
            return;
        }
        let before = found[place].1.and_then(|before| Some(known.parts(before)?.to_vec()));
        if let Some(before) = before {
            if before.len() != types.len() {
                return;
            }
            for (ty, before) in types.iter_mut().zip(before) {
                *ty = match (before, *ty) {
                    (Ty::None, other) | (other, Ty::None) if other != Ty::None => known.maybe(other),
                    (before, ty) => known.join(before, ty).unwrap_or(before),
                };
            }
        }
        found[place].1 = Some(known.tuple_of(types));
    }

    /// Several types with a `None` for which nothing says what else it could be.
    pub(crate) fn settle_several(&mut self, ty: Ty) -> Ty {
        let Some(parts) = self.out.known.parts(ty).map(<[Ty]>::to_vec) else { return ty };
        let settled = |&part: &Ty| if part == Ty::None { self.out.known.settled(part) } else { part };
        let parts = parts.iter().map(settled).collect();
        self.out.known.tuple_of(parts)
    }

    /// What type parameters stand for, the way it is written between brackets.
    pub(crate) fn types_side_by_side(&self, params: &[TypeParam], given: &[Ty]) -> Vec<Ty> {
        let mut types = vec![];
        for (param, &ty) in params.iter().zip(given) {
            match (param.stands_for, self.out.known.parts(ty)) {
                (StandsFor::Types, Some(parts)) => types.extend_from_slice(parts),
                // Nobody knows how many there are.
                (StandsFor::Types, None) => break,
                _ => types.push(ty),
            }
        }
        types
    }

    /// The other way round: what each type parameter stands for if these types are written
    /// between the brackets. Without enough of them, there is nothing for the last ones.
    pub(crate) fn types_for(
        &mut self,
        params: &[TypeParam],
        written: &[ExprId],
        can_be_nothing: bool,
    ) -> Option<Vec<Ty>> {
        let Some(first) = params.iter().position(|param| param.stands_for == StandsFor::Types) else {
            return (written.len() <= params.len()).then(|| self.types_in(written, can_be_nothing));
        };
        if written.is_empty() && params[first].default.is_some() {
            return Some(vec![]);
        }
        let after = params.len() - first - 1;
        let end = written.len().checked_sub(after).filter(|&end| end >= first)?;
        let mut types = self.types_in(&written[..first], can_be_nothing);
        let middle = self.types_in(&written[first..end], can_be_nothing);
        types.push(self.out.known.tuple_of(middle));
        types.extend(self.types_in(&written[end..], can_be_nothing));
        Some(types)
    }

    /// Gives an argument to `*args: *Ts`, or all parts of `*items`. Returns how many that are.
    pub(crate) fn give_part(
        &mut self,
        call: ExprId,
        (param, whole): (&Param, Ty),
        first: usize,
        value: ExprId,
    ) -> usize {
        let wanted = self.out.known.parts(whole).unwrap_or_default().to_vec();
        let Expr::Spread(items) = self.tree[value] else {
            match wanted.get(first) {
                Some(&wanted) => self.argument(call, param, wanted, value),
                None => _ = self.value(value),
            }
            return 1;
        };
        let Some(parts) = self.spread_parts(value, items) else {
            // That was reported, so nothing is missing.
            return wanted.len().saturating_sub(first);
        };
        for (&part, &wanted) in parts.iter().zip(wanted.get(first..).unwrap_or_default()) {
            if part != wanted && !self.out.known.fits(part, wanted) {
                self.wrong_part(param, wanted, part, value);
            }
        }
        parts.len()
    }
}

//! Unions for what no single type fits: a list with circles and squares is a
//! `list[Circle | Square]`. That is only tried once nothing simpler worked, because it asks more
//! of everybody who uses such a value.

use super::Clues;
use crate::unions::Unions;
use crate::{Kind, Ty, Types};
use typhon_syntax::Tree;

/// What can become a union.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Mixing {
    Nothing,
    /// Objects, which mostly can do something that all of them can do.
    Classes,
    Everything,
    /// Also `int | float` and `int | bool`. Mostly a `float` is better, because whoever gives an
    /// `int` can turn it into one. But Python prints 1 and 1.0 differently.
    Numbers,
}

/// The unions that can be made in this round.
pub(crate) struct Mixes {
    what: Mixing,
    /// The least of the others after it that could have made a union where this one doesn't. The
    /// answers for all before that are the same.
    pub other: Mixing,
    unions: Unions,
    /// The members of an enum are no objects.
    enums: Vec<u16>,
}

impl Types {
    /// The union of two types, if there can be one. It is unknown until the round after that
    /// has a class for it.
    pub(super) fn mix(&mut self, a: Ty, b: Ty) -> Option<Ty> {
        // It is away while the types inside are looked at, which have to go together as they are.
        let mut mixes = self.mixes.take()?;
        let both = match mixes.what {
            Mixing::Nothing => {
                self.note_missed(&mut mixes, a, b);
                None
            }
            _ => self.mix_with(&mut mixes, a, b),
        };
        self.mixes = Some(mixes);
        both
    }

    /// Notes what could make a union of two types if that was asked for.
    fn note_missed(&self, mixes: &mut Mixes, a: Ty, b: Ty) {
        if mixes.other == Mixing::Classes {
            return;
        }
        let all: Vec<Ty> = [a, b].into_iter().flat_map(|ty| self.alternatives(ty)).collect();
        let has_function = all.iter().any(|&ty| self.is_function(ty));
        if has_function && all.len() == 2 {
            return;
        }
        let is_object = |ty: &Ty| matches!(ty, Ty::Class(class) if !mixes.enums.contains(class));
        let least = if !has_function && all.iter().all(is_object) { Mixing::Classes } else { Mixing::Everything };
        mixes.other = mixes.other.min(least);
    }

    fn mix_with(&mut self, mixes: &mut Mixes, a: Ty, b: Ty) -> Option<Ty> {
        let (mut classes, mut others, mut place) = (vec![], vec![], None);
        for ty in [a, b].into_iter().flat_map(|ty| self.alternatives(ty)).collect::<Vec<_>>() {
            match ty {
                Ty::Class(_) if self.is_function(ty) => return None,
                Ty::Class(class) if !mixes.enums.contains(&class) => {
                    place = place.or(Some(others.len()));
                    classes.push(class);
                }
                _ if mixes.what == Mixing::Classes => {
                    mixes.other = Mixing::Everything;
                    return None;
                }
                _ if ty.is_number() => match others.iter().position(|other: &Ty| other.is_number()) {
                    Some(at) if mixes.what < Mixing::Numbers => others[at] = self.blend(others[at], ty)?.0,
                    _ => others.extend((!others.contains(&ty)).then_some(ty)),
                },
                Ty::Class(_) | Ty::Str => others.extend((!others.contains(&ty)).then_some(ty)),
                _ if self.is_tuple(ty) => {
                    // Two of different sizes have nothing in common.
                    let both = others.iter().enumerate().filter(|other| self.is_tuple(*other.1));
                    let both: Vec<(usize, Ty)> = both.map(|(at, &other)| (at, other)).collect();
                    match both.into_iter().find_map(|(at, other)| Some((at, self.blend(other, ty)?.0))) {
                        Some((at, both)) => others[at] = both,
                        None => others.push(ty),
                    }
                }
                _ if self.kind(ty).is_some() => match others.iter().position(|&other| self.are_alike(other, ty)) {
                    Some(at) => others[at] = self.blend(others[at], ty)?.0,
                    None => others.push(ty),
                },
                _ => return None,
            }
        }
        classes.sort_unstable();
        classes.dedup();
        let is_part = |&class: &u16| classes.iter().any(|&other| other != class && self.is_below(class, other));
        let classes: Vec<u16> = classes.iter().copied().filter(|class| !is_part(class)).collect();
        if let Some(place) = place {
            let class = match classes[..] {
                [class] => Some(class),
                _ => mixes.unions.find(&classes),
            };
            let Some(class) = class else { return Some(Ty::Unknown) };
            others.insert(place, Ty::Class(class));
        }
        Some(if let [ty] = others[..] { ty } else { self.union(others) })
    }

    /// The type for two different types of numbers.
    pub(super) fn both_numbers(&mut self, a: Ty, b: Ty) -> Ty {
        self.has_met_numbers |= a != b;
        if self.mixes_numbers() && a != b {
            // The order that people write them in.
            self.union([Ty::Int, Ty::Float, Ty::Bool].into_iter().filter(|&ty| ty == a || ty == b).collect())
        } else if [a, b].contains(&Ty::Float) {
            Ty::Float
        } else {
            Ty::Int
        }
    }

    pub(super) fn mixes_numbers(&self) -> bool {
        self.mixes.as_ref().is_some_and(|mixes| mixes.what == Mixing::Numbers)
    }

    /// Whether a value of a type can have or be numbers of different types.
    pub(crate) fn has_mixed_numbers(&self, ty: Ty) -> bool {
        let (mut open, mut unions) = (vec![ty], vec![]);
        while let Some(ty) = open.pop() {
            let ty = self.sure(ty);
            match ty {
                Ty::Union(_) if self.choices(ty).iter().filter(|ty| ty.is_number()).count() > 1 => return true,
                Ty::Union(_) => self.open_union(ty, &mut unions, &mut open),
                _ if self.kind(ty).is_none() => {}
                Ty::Dict(_) => open.extend(self.entry(ty).into_iter().flat_map(<[Ty; 2]>::from)),
                _ => open.extend(self.item(ty)),
            }
        }
        false
    }

    /// Does something without making unions.
    pub(super) fn unmixed<T>(&mut self, does: impl FnOnce(&mut Types) -> T) -> T {
        let mixes = self.mixes.take();
        let result = does(self);
        self.mixes = mixes;
        result
    }

    /// Whether two types are the same kind of thing with items.
    pub(super) fn are_alike(&self, a: Ty, b: Ty) -> bool {
        let kind = |ty| self.kind(self.sure(ty)).filter(|&kind| kind != Kind::Tuple);
        kind(a).is_some() && kind(a) == kind(b)
    }
}

impl Clues {
    /// Gets ready for a round that makes these unions.
    pub(super) fn start_mixing(&mut self, tree: &Tree, what: Mixing) {
        let is_enum = |class: &u16| tree.classes[*class as usize].members > 0;
        let enums = (0..tree.classes.len() as u16).filter(is_enum).collect();
        let other = self.types.mixes.take().map_or(Mixing::Numbers, |mixes| mixes.other);
        self.types.mixes = Some(Mixes { what, other, unions: self.lessons.unions.clone(), enums });
    }

    /// Orders the classes that new unions need. Returns whether there are any.
    pub(super) fn order_unions(&mut self) -> bool {
        let Some(mixes) = &mut self.types.mixes else { return false };
        self.lessons.unions.order(&mut mixes.unions)
    }
}

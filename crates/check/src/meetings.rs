//! What each `__eq__` gets while the program compares values. A method that can tell a stranger from
//! others gets it as what it is, so its `object` has to have the types of all that it meets.

use crate::walk::Checker;
use crate::{Kind, Ty};
use std::collections::HashSet;
use std::mem::take;
use typhon_abi::kind;
use typhon_base::{Source, Span};
use typhon_syntax::{ExprId, Function, Sym};

/// Two types whose values are compared, and whether only the runtime does that.
type Pair = (Ty, Ty, bool);

impl Checker<'_, '_> {
    /// Notes that the program compares values of two types.
    pub(crate) fn meet(&mut self, a: Ty, b: Ty) {
        if self.clues.is_none() && ![a, b].contains(&Ty::Unknown) {
            self.meetings.push((a, b));
        }
    }

    /// The same for something that is looked for in a value.
    pub(crate) fn meet_inside(&mut self, wanted: Ty, whole: Ty) {
        let known = &self.out.known;
        let whole = known.sure(whole);
        let items = known.parts(whole).map_or_else(|| Vec::from_iter(known.item(whole)), <[Ty]>::to_vec);
        items.into_iter().for_each(|item| self.meet(wanted, item));
    }

    /// Lets the next look at the program give each `__eq__` what it meets.
    pub(crate) fn learn_meetings(&mut self) {
        let mut open: Vec<Pair> = take(&mut self.meetings).into_iter().map(|(a, b)| (a, b, false)).collect();
        let mut seen = HashSet::new();
        while let Some(pair) = open.pop() {
            if seen.insert(pair) {
                self.follow_pair(pair, &mut open);
            }
        }
    }

    fn follow_pair(&mut self, (a, b, is_inside): Pair, open: &mut Vec<Pair>) {
        let known = &self.out.known;
        let (all, others) = (known.alternatives(a), known.alternatives(b));
        if all.len() != 1 || others.len() != 1 {
            open.extend(all.iter().flat_map(|&a| others.iter().map(move |&b| (a, b, is_inside))));
            return;
        }
        let (a, b) = (all[0], others[0]);
        let row = |ty: Ty| known.item(ty).filter(|_| known.kind(ty) == Some(Kind::Tuple));
        match (known.parts(a), known.parts(b)) {
            (Some(x), Some(y)) if x.len() == y.len() => {
                open.extend(x.iter().zip(y).map(|(&a, &b)| (a, b, is_inside)));
            }
            (Some(parts), None) if let Some(item) = row(b) => open.extend(parts.iter().map(|&part| (part, item, true))),
            (None, Some(parts)) if let Some(item) = row(a) => open.extend(parts.iter().map(|&part| (item, part, true))),
            _ => {}
        }
        if let (Some(x), Some(y)) = (known.entry(a), known.entry(b)) {
            open.extend([(x.0, y.0, true), (x.1, y.1, true)]);
        } else if known.kind(a) == known.kind(b)
            && let (Some(x), Some(y)) = (known.item(a), known.item(b))
        {
            open.push((x, y, true));
        }
        // An `__eq__` gets an object as what it is, but what is inside of two can meet.
        let plain = [a, b].map(|ty| self.plain_type(ty));
        if plain != [a, b] && !plain.iter().any(|ty| matches!(ty, Ty::Class(_))) {
            open.push((plain[0], plain[1], is_inside));
        }
        if let (Ty::Class(x), Ty::Class(y)) = (a, b)
            && known.root(x) == known.root(y)
        {
            let compares = |&class: &u16| {
                let class = &known.classes[class as usize];
                class.has_equality() && class.method(Sym::EQ).is_none()
            };
            for class in known.family(known.root(x)).filter(compares) {
                let class = &known.classes[class as usize];
                let shown = class.fields.iter().take(class.shown.unwrap_or(0) as usize);
                open.extend(shown.filter_map(|field| field.ty).map(|ty| (ty, ty, true)));
            }
            return;
        }
        for (own, other) in [(a, b), (b, a)] {
            if let Ty::Class(own) = own
                && (!is_inside || matches!(other, Ty::Class(_)))
            {
                self.learn_met(own, other);
            }
        }
    }

    /// Whether an `__eq__` of a class, or of one below it, gets something that no version of it takes.
    fn learn_met(&mut self, class: u16, other: Ty) {
        let known = &self.out.known;
        let notices = |method: u32| {
            let takes = self.out.signatures[method as usize].params.get(1).copied().unwrap_or(Ty::Unknown);
            let code = &self.tree.functions[method as usize];
            let is_open = !Source::is_library(code.file as usize) && self.takes_strangers(code, takes);
            let stranger = self.out.strangers.get(&method);
            let kinds = stranger.map_or(0, |stranger| stranger.kinds_refused(known.fits(Ty::None, takes)));
            is_open && !known.fits(other, takes) && kinds & kind::ALL & self.kinds_of_type(other) != 0
        };
        let mut methods = known.family(class).filter(|&class| known.classes[class as usize].plain().is_none());
        if methods.any(|class| known.classes[class as usize].method(Sym::EQ).is_some_and(notices)) {
            let place = self.place_of_family(class);
            if !self.lessons.unmet.contains(&place) {
                self.lessons.met.entry(place).or_default().push(other);
                self.lessons.is_new = true;
            }
        }
    }

    /// The type of the other object of an `__eq__`, with all that it meets.
    pub(crate) fn with_met(&mut self, code: &Function, class: u16, takes: Ty) -> Ty {
        match self.lessons.met.get(&self.place_of_family(class)).filter(|_| self.takes_strangers(code, takes)) {
            Some(met) => self.union_of(&[&[takes], &met[..]].concat()),
            None => takes,
        }
    }

    /// Whether the other object can be something else than an object of the classes that its type names.
    fn takes_strangers(&self, code: &Function, takes: Ty) -> bool {
        let is_other = |ty: &Ty| !matches!(ty, Ty::Class(_));
        self.compares_objects(code) || self.out.known.alternatives(takes).iter().any(is_other)
    }

    /// Where the first base of a class is written, which stands for all classes below it.
    pub(crate) fn place_of_family(&self, class: u16) -> u32 {
        self.tree.classes[self.out.known.root(class) as usize].name.at
    }

    /// What something of a type is for an `__eq__` that has no version for it.
    fn kinds_of_type(&self, ty: Ty) -> u8 {
        let of_class = |class: u16| match self.plain_type(Ty::Class(class)) {
            Ty::Class(_) => kind::OBJECT,
            plain => kind::OBJECT | self.kinds_of_type(plain),
        };
        match ty {
            Ty::Bool => kind::BOOL,
            Ty::Int => kind::INT,
            Ty::Float => kind::FLOAT,
            Ty::Str => kind::TEXT,
            Ty::Class(class) => self.out.known.family(class).fold(0, |kinds, class| kinds | of_class(class)),
            _ => kind::GROUP,
        }
    }

    /// If the code of a method can't work with what it meets, it goes on without that.
    pub(crate) fn forget_meetings(&mut self) {
        if self.lessons.is_new || self.problems.is_empty() || self.lessons.met.is_empty() {
            return;
        }
        let tree = self.tree;
        let has_problem = |class: usize| {
            let (from, to) = tree.classes[class].methods;
            let has_problem = |span: Span| {
                self.problems.iter().any(|problem| span.lo <= problem.main.span.lo && problem.main.span.hi <= span.hi)
            };
            tree.functions[from as usize..to as usize].iter().any(|code| {
                let mut all = (code.exprs.0..code.exprs.1).map(|id| tree.span(ExprId::new(id as usize)));
                has_problem(code.header) || all.any(has_problem)
            })
        };
        let places = (0..tree.classes.len()).filter(|&class| has_problem(class));
        let places: HashSet<u32> = places.map(|class| self.place_of_family(class as u16)).collect();
        let (mut gone, kept): (Vec<_>, Vec<_>) = self.lessons.met.drain().partition(|met| places.contains(&met.0));
        match gone.is_empty() {
            true => gone = kept,
            false => self.lessons.met.extend(kept),
        }
        self.lessons.unmet.extend(gone.into_iter().map(|met| met.0));
        self.lessons.is_new = true;
    }
}

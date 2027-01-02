//! What the runtime has to ask objects that are somewhere inside of a list or another
//! value: how to show them, whether they are equal, their hash, and which comes first.

use crate::walk::Checker;
use crate::{Special, Ty, Types};
use std::collections::{HashMap, HashSet};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{Expr, ExprId, Like, MethodKind, StmtId, StmtKind, Sym};

/// A question that objects answer with a method of their own.
#[derive(Clone, Copy, Debug)]
pub struct Asked {
    /// The first base of their class.
    pub class: u16,
    /// `__repr__`, `__eq__`, `__hash__`, `__lt__`, or `__gt__`, which only `max` asks for.
    pub name: Sym,
    /// How to compare two of them.
    pub special: Option<Special>,
}

/// Methods that only look at a list, a dictionary or a set.
const ONLY_LOOK: [&str; 14] = [
    "index",
    "count",
    "copy",
    "get",
    "keys",
    "values",
    "items",
    "union",
    "intersection",
    "difference",
    "symmetric_difference",
    "issubset",
    "issuperset",
    "isdisjoint",
];

impl Types {
    /// Calls `each` with the classes of all objects in a value that Python would ask, and
    /// with whether they have a method for that. An object without one that only compares or
    /// shows its attributes passes the question on to those.
    pub fn each_asked(&self, ty: Ty, name: Sym, each: impl FnMut(u16, bool)) {
        self.each_shown(ty, name, each, |_| {});
    }

    /// The same, with every type of functions on the way.
    pub(crate) fn each_shown(&self, ty: Ty, name: Sym, mut each: impl FnMut(u16, bool), mut function: impl FnMut(Ty)) {
        let (mut open, mut seen, mut unions) = (vec![ty], vec![], vec![]);
        while let Some(ty) = open.pop() {
            match ty {
                Ty::Class(number) if !seen.contains(&number) => {
                    seen.push(number);
                    let class = &self.classes[number as usize];
                    let is_own = class.method(name).is_some();
                    each(number, is_own);
                    let passes_on = match name {
                        Sym::REPR => class.shown.is_some(),
                        Sym::LT | Sym::GT => class.data.is_some_and(|data| data.order),
                        _ => class.has_equality(),
                    };
                    if passes_on && !is_own {
                        let shown = class.shown.unwrap_or(0) as usize;
                        open.extend(class.fields.iter().take(shown).filter_map(|f| f.ty));
                    }
                    open.extend(class.below.iter().map(|&c| Ty::Class(c)));
                }
                Ty::Maybe(_) => open.extend(Some(self.sure(ty)).filter(|&ty| !self.is_function(ty))),
                Ty::Dict(number) => open.extend(<[Ty; 2]>::from(self.entry(Ty::Dict(number)).expect("it is one"))),
                Ty::Tuple(_) => open.extend(self.parts(ty).unwrap_or_default()),
                Ty::Union(_) => {
                    let first = open.len();
                    self.open_union(ty, &mut unions, &mut open);
                    // Most of the time, it is one of the others.
                    let mut at = 0..;
                    open.retain(|&ty| at.next() < Some(first) || !self.is_function(ty));
                }
                Ty::List(_) | Ty::Set(_) => open.extend(self.item(ty)),
                Ty::Function(_) | Ty::Lambda(_) => function(ty),
                _ => {}
            }
        }
    }

    /// The methods that the runtime can call while it works with a value.
    fn methods_inside(&self, ty: Ty) -> Vec<u32> {
        let mut found = vec![];
        for name in [Sym::REPR, Sym::EQ, Sym::HASH, Sym::LT, Sym::GT] {
            let mut add = |ty: Ty| {
                self.each_asked(ty, name, |class, _| found.extend(self.classes[class as usize].method(name)));
            };
            match self.sure(ty) {
                // Compiled code calls its own methods itself.
                Ty::Class(number) => {
                    let class = &self.classes[number as usize];
                    let shown = class.shown.unwrap_or(0) as usize;
                    class.fields.iter().take(shown).filter_map(|f| f.ty).for_each(&mut add);
                }
                ty => add(ty),
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }

    /// Whether objects of a class can be found by what they are equal to: an `__eq__` needs
    /// a `__hash__` that goes along with it. Nothing speaks against one of the `outer` classes yet.
    pub(crate) fn has_hash(&self, number: u16, of: &dyn Fn(u32) -> Option<u32>, outer: &mut Vec<u16>) -> bool {
        let class = &self.classes[number as usize];
        if !class.of.is_empty() {
            return class.of.iter().all(|&class| self.has_hash(class, of, outer));
        }
        if class.method(Sym::HASH).is_some_and(|hash| self.unhashed.has(hash)) {
            return false;
        }
        match (class.method(Sym::EQ), class.method(Sym::HASH)) {
            (Some(equal), Some(hash)) => match (of(equal), of(hash)) {
                (Some(equal), Some(hash)) => self.is_below(hash as u16, equal as u16),
                _ => false,
            },
            (None, Some(_)) => true,
            (Some(_), None) => false,
            (None, None) if class.has_equality() => {
                let shown = class.shown.unwrap_or(0) as usize;
                let is_frozen = class.data.is_some_and(|data| data.frozen);
                if !is_frozen || outer.contains(&number) {
                    return is_frozen;
                }
                outer.push(number);
                let mut shown = class.fields.iter().take(shown);
                let is_fine = shown.all(|f| f.ty.is_none_or(|ty| self.can_be_key_in(ty, of, outer)));
                outer.pop();
                is_fine
            }
            (None, None) => true,
        }
    }
}

/// A function of the runtime that only works for some types.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Native {
    Copy,
    DeepCopy,
    WriteJson,
    WaitForJson,
    ReadJson,
    WritePickle,
    ReadPickle,
    Pretty,
}

impl Native {
    pub(crate) fn named(name: &str) -> Option<Native> {
        Some(match name {
            "ObjectCopy" => Native::Copy,
            "ObjectDeepCopy" => Native::DeepCopy,
            "JsonWrite" => Native::WriteJson,
            "JsonGoesOn" => Native::WaitForJson,
            "JsonRead" => Native::ReadJson,
            "PickleWrite" => Native::WritePickle,
            "PickleRead" => Native::ReadPickle,
            "PrettyWrite" | "ShortWrite" => Native::Pretty,
            _ => return None,
        })
    }
}

impl Checker<'_, '_> {
    /// Notes that the runtime asks this of all objects in a value.
    pub(crate) fn ask(&mut self, id: ExprId, ty: Ty, name: Sym) {
        let is_any = self.shows_anything(id, ty);
        self.ask_part(id, ty, name, is_any);
    }

    /// The same for a part of a value, which can be anything if the whole value can.
    pub(crate) fn ask_part(&mut self, id: ExprId, ty: Ty, name: Sym, is_any: bool) {
        let (mut found, mut functions) = (vec![], vec![]);
        let known = &self.out.known;
        known.each_shown(ty, name, |class, is_own| found.push((class, is_own)), |ty| functions.push(ty));
        if let Some(&function) = functions.first().filter(|_| name == Sym::REPR && !is_any) {
            self.report(self.not_printable(id, function));
        }
        for &(class, is_own) in &found {
            if name != Sym::REPR {
                self.note_plain(id, class);
            }
            let root = match name {
                Sym::LT | Sym::GT => self.out.known.root_of_order(class),
                _ => self.out.known.root(class),
            };
            if is_own {
                self.asked(id, root, class, name);
                continue;
            }
            let class_data = &self.out.known.classes[class as usize];
            let problem = match name {
                Sym::REPR if class_data.shown.is_none() && is_any => {
                    self.out.addresses.insert(class);
                    continue;
                }
                Sym::REPR if class_data.shown.is_none() => self.not_printable(id, Ty::Class(class)),
                _ => continue,
            };
            self.report_if_made(class, problem);
        }
    }

    /// Notes what says what an object is for others. What is inside of it can have more to say.
    pub(crate) fn note_plain(&mut self, id: ExprId, class: u16) {
        let known = &self.out.known;
        let Some(plain) = known.classes[class as usize].plain() else { return };
        let inside = match self.out.signatures[plain as usize].returns {
            Some(Ty::Class(inside)) if self.is_from_library(inside) => Some(inside),
            _ => None,
        };
        let equal = inside.and_then(|inside| known.classes[inside as usize].method(Sym::EQ));
        self.note_use(id, plain);
        equal.into_iter().for_each(|equal| self.note_use(id, equal));
        inside.into_iter().for_each(|inside| self.note_plain(id, inside));
    }

    fn asked(&mut self, id: ExprId, root: u16, class: u16, name: Sym) {
        if !self.flow.facts.is_empty() {
            let known = &self.out.known;
            let methods = known.family(class).filter_map(|class| known.classes[class as usize].method(name));
            self.flow.hidden.extend(methods.map(|method| (id, Some(method))));
        }
        if self.current.is_none() {
            let method = self.out.known.classes[class as usize].method(name).expect("it has one");
            self.note_call(id, method);
        }
        if self.out.asked.iter().any(|asked| asked.class == root && asked.name == name) {
            return;
        }
        let object = Ty::Class(root);
        if let (Sym::LT | Sym::GT, Some(own)) = (name, self.takes_other(root, name)) {
            let what =
                format!("putting {} in order, while `{}` has its own way", self.a(object), self.out.known.name(own));
            let problem = Diagnostic::unsupported(&format!("{what} for that, is"), self.tree.span(id));
            return self.report(problem);
        }
        let special = match name {
            Sym::REPR | Sym::HASH => None,
            _ => {
                let other = match name {
                    Sym::LT => Sym::GT,
                    Sym::GT => Sym::LT,
                    name => name,
                };
                let known = &self.out.known;
                let is_partial =
                    name == Sym::EQ && known.family(root).any(|c| known.classes[c as usize].method(name).is_none());
                let each = |checker: &Self| checker.partial_equality(object, object, false);
                let partial = is_partial.then(|| each(self)).flatten();
                let found = partial.or_else(|| Some(self.either(id, (object, object), (name, other))?.0));
                // Classes that have nothing else in common can each take something else there.
                let found = found.or_else(|| (name == Sym::EQ).then(|| each(self)).flatten());
                let Some(special) = found else {
                    let what = format!("`{}` that only some objects have is", self.tree.symbols.name(name));
                    return self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
                };
                Some(special)
            }
        };
        self.out.asked.push(Asked { class: root, name, special });
    }

    /// Whether one of two values comes before the other.
    pub(crate) fn have_order(&self, a: Ty, b: Ty) -> bool {
        self.have_order_in(a, b, &mut vec![])
    }

    /// The same inside of objects. Those of a class in `seen` have an order if everything else has one.
    fn have_order_in(&self, a: Ty, b: Ty, seen: &mut Vec<u16>) -> bool {
        let known = &self.out.known;
        match (known.parts(a), known.parts(b)) {
            (Some(x), Some(y)) => {
                // If one of them has more parts, only parts of the same length can be in there.
                let is_even = |(&a, &b): (&Ty, &Ty)| {
                    x.len() == y.len() || known.parts(a).map(<[_]>::len) == known.parts(b).map(<[_]>::len)
                };
                x.iter().zip(y).all(|(a, b)| is_even((a, b)) && self.have_order_in(*a, *b, seen))
            }
            (Some(parts), None) | (None, Some(parts)) => {
                let row = if let Ty::Tuple(_) = a { b } else { a };
                let is_like_it = |item| parts.iter().all(|&part| part == item) && self.have_order_in(item, item, seen);
                known.is_tuple(row) && known.item(row).is_some_and(is_like_it)
            }
            _ => match (a, b) {
                _ if self.are_bytes(a, b) => true,
                (Ty::List(_), Ty::List(_)) if a == b => {
                    known.item(a).is_some_and(|item| self.have_order_in(item, item, seen))
                }
                (Ty::Class(x), Ty::Class(y)) if x == y && seen.contains(&x) => true,
                (Ty::Class(x), Ty::Class(y)) if x == y => {
                    seen.push(x);
                    let class = &known.classes[x as usize];
                    // What a class below a named tuple adds has no part in it.
                    let count = class.shown.map_or(usize::MAX, |shown| shown as usize);
                    let count = if class.like == Like::Tuple { count } else { usize::MAX };
                    let mut fields = class.fields.iter().take(count).filter_map(|f| f.ty);
                    known.special(a, Sym::LT).is_some()
                        || known.special(a, Sym::GT).is_some()
                        || class.data.is_some_and(|data| data.order)
                            && (class.like == Like::Tuple || known.family(x).count() == 1)
                            && fields.all(|ty| self.have_order_in(ty, ty, seen))
                }
                _ => [a, b].iter().all(|&ty| known.numbers_in(ty).is_some()) || (a, b) == (Ty::Str, Ty::Str),
            },
        }
    }

    /// Explains why values can't be put in order. `what` is for those that Python has an order
    /// for, but we don't yet.
    #[cold]
    pub(crate) fn no_order(&self, id: ExprId, ty: Ty, what: &str) -> Diagnostic {
        let known = &self.out.known;
        let span = self.tree.span(id);
        let inside = known.parts(ty).unwrap_or_default().iter().copied();
        let class = inside.chain([ty]).find(|&ty| matches!(ty, Ty::Class(_)) && !self.have_order(ty, ty));
        let Some(class) = class.and_then(|ty| known.class_number(ty)) else {
            return Diagnostic::unsupported(&format!("{what} {} is", self.a(ty)), span);
        };
        let title = format!("{} doesn't come before or after another one", self.a(Ty::Class(class)));
        let help = match known.classes[class as usize].is_data() {
            _ if self.tree.classes[class as usize].is_flag => "an `IntFlag` has the order of its values",
            _ if self.tree.classes[class as usize].is_enum() => "an `IntEnum` has the order of its values",
            true if known.classes[class as usize].like == Like::Tuple => "all of its parts need an order for that",
            true => "`@dataclass(order=True)` puts them in order by their attributes",
            _ if Source::is_library(self.source.file_of(self.tree.classes[class as usize].name.at)) => "",
            false => "give the class a `__lt__`",
        };
        let problem = Diagnostic::new("E0203", title, span, "");
        if help.is_empty() { problem } else { problem.help(help) }
    }

    /// Notes which methods decide the order of two values. `name` is what Python asks for.
    pub(crate) fn ask_order(&mut self, id: ExprId, ty: Ty, name: Sym) {
        let mut inside = vec![];
        self.out.known.each_asked(ty, name, |class, _| inside.push(class));
        let known = &self.out.known;
        let has = |&class: &u16, name: Sym| known.classes[class as usize].method(name).is_some();
        let decides = |class: &u16| has(class, Sym::LT) || has(class, Sym::GT);
        if !inside.iter().any(decides) {
            return;
        }
        if known.special(ty, name).is_some() || matches!(ty, Ty::Class(class) if decides(&class)) {
            let Ty::Class(class) = ty else { unreachable!("only classes have methods") };
            return self.asked_or_turned(id, class, name);
        }
        // Up to the first parts that aren't equal, those decide.
        let is_turned = name == Sym::GT && !inside.iter().any(|class| has(class, Sym::GT));
        if name != Sym::LT && !is_turned {
            let what = "this order of values with objects inside that have their own is";
            return self.report(Diagnostic::unsupported(what, self.tree.span(id)));
        }
        for class in inside.into_iter().filter(decides).collect::<Vec<_>>() {
            self.asked_or_turned(id, class, Sym::LT);
        }
        self.meet(ty, ty);
        self.ask(id, ty, Sym::EQ);
    }

    /// `a < b` also works if only `b` has a method: `b > a`.
    fn asked_or_turned(&mut self, id: ExprId, class: u16, name: Sym) {
        let turned = if name == Sym::LT { Sym::GT } else { Sym::LT };
        let is_own = self.out.known.classes[class as usize].method(name).is_some();
        let root = self.out.known.root_of_order(class);
        if is_own {
            return self.asked(id, root, class, name);
        }
        if self.out.asked.iter().any(|asked| asked.class == root && asked.name == name) {
            return;
        }
        let object = Ty::Class(root);
        if let Some((special, _)) = self.either(id, (object, object), (name, turned)) {
            self.out.asked.push(Asked { class: root, name, special: Some(special) });
        }
    }

    /// Checks every type of a key, now that all methods are known.
    pub(crate) fn check_keys(&mut self) {
        let mut seen = vec![];
        for (id, ty, hash) in std::mem::take(&mut self.keys) {
            if hash.is_none() && seen.contains(&ty) {
                continue;
            }
            seen.push(ty);
            let of = |function: u32| self.tree.functions[function as usize].class;
            if !self.out.known.can_be_key(ty, &of) {
                self.report_no_key(id, ty, hash);
                continue;
            }
            self.meet(ty, ty);
            self.ask(id, ty, Sym::HASH);
            self.ask(id, ty, Sym::EQ);
        }
        for (id, ty) in std::mem::take(&mut self.sought) {
            self.ask(id, ty, Sym::HASH);
            self.ask(id, ty, Sym::EQ);
        }
    }

    /// Looks at what goes into some functions of the library, now that all attributes are known.
    pub(crate) fn check_natives(&mut self) {
        for (span, ty, native, function) in std::mem::take(&mut self.natives) {
            match native {
                Native::Copy | Native::DeepCopy => self.check_copied(ty, native == Native::DeepCopy, span),
                Native::WriteJson => self.check_written(ty, span),
                Native::ReadJson => self.check_read(ty, span),
                Native::WritePickle => self.check_pickled(ty, span),
                Native::ReadPickle => {
                    self.learn_from_pickle(ty, function);
                    self.check_pickled(ty, span);
                }
                Native::Pretty | Native::WaitForJson => {}
            }
        }
    }

    /// `copy.copy(value)` and `copy.deepcopy(value)`
    fn check_copied(&mut self, ty: Ty, is_deep: bool, span: Span) {
        if !is_deep && self.copies_itself(ty, span) {
            return;
        }
        if !self.source.is_built_in(span) {
            let mut classes = vec![];
            self.out.known.each_class(ty, |class| classes.push(class));
            classes.into_iter().for_each(|class| self.check_new_space(class, "copying", span));
        }
        let (known, mut has_file, mut has_view) = (&self.out.known, false, false);
        let itself = known.choices(known.sure(ty));
        let is_itself = |class: u16| itself.contains(&Ty::Class(class));
        let is_file = |class: u16| self.tree.classes[class as usize].file as usize == Source::IO;
        known.each_class(ty, |class| {
            if is_deep || is_itself(class) {
                has_file |= is_file(class);
                has_view |= known.view == Some(class);
            }
        });
        let has_extras = |class: u16| known.extras(class).is_some() && self.tree.copy_method(class.into()).is_none();
        if !is_deep && self.classes_by_name(ty).into_iter().any(has_extras) {
            let what = format!("a copy of {}, whose objects can get attributes with any name, is", self.a(ty));
            return self.report(Diagnostic::unsupported(&what, span).help("`copy.deepcopy` works"));
        }
        if has_file || has_view {
            let problem = Diagnostic::new("E0201", format!("{} can't be copied", self.a(ty)), span, "");
            self.report(problem.help(match has_file {
                true => "Python can't copy files, or what has one in it",
                false => "Python can't copy a `memoryview`, or what has one in it",
            }));
        }
    }

    /// Whether something that `copy.copy` gets has its own way to do that, which nobody finds there.
    fn copies_itself(&mut self, ty: Ty, span: Span) -> bool {
        let known = &self.out.known;
        let all: Vec<Ty> = known.alternatives(ty);
        let classes = all.iter().filter_map(|&ty| known.class_number(ty)).flat_map(|class| known.family(class));
        let classes: Vec<u16> = classes.filter(|&class| !self.tree.is_only_base(class.into())).collect();
        for class in classes {
            let of = Ty::Class(class);
            let plain = if self.is_based(of) { self.plain_type(of) } else { of };
            let copy_method = |class: u16| self.tree.copy_method(class.into()).is_some();
            if known.above(class).any(copy_method) && !copy_method(class) {
                self.report(Diagnostic::unsupported(&format!("copying {} is", self.a(of)), span));
                return true;
            }
            let has_method = |ty: Ty| matches!(ty, Ty::Class(class) if copy_method(class));
            if has_method(plain) && (plain != of || all.len() > 1) {
                let what = match plain == of {
                    true => format!("copying {} where there can be something else is", self.a(of)),
                    false => format!("copying {} is", self.a(of)),
                };
                self.report(Diagnostic::unsupported(&what, span));
                return true;
            }
        }
        false
    }

    /// `hash(value)`
    pub(crate) fn hash(&mut self, id: ExprId, ty: Ty) {
        if let Ty::Class(class) = self.out.known.sure(ty) {
            let known = &self.out.known;
            let methods: Vec<u32> =
                known.family(class).filter_map(|c| known.classes[c as usize].method(Sym::HASH)).collect();
            methods.into_iter().for_each(|method| self.note_call(id, method));
        }
        self.need_key(id, ty);
    }

    /// The module can call whatever is asked anywhere.
    pub(crate) fn call_asked(&mut self) {
        let known = &self.out.known;
        for asked in &self.out.asked {
            for class in known.family(asked.class) {
                let class = &known.classes[class as usize];
                class.method(asked.name).inspect(|&method| self.out.calls.call(method));
                // One that others ask can stand for something that is no object, and what is equal to
                // a named tuple is so because of the tuple.
                let is_partial = asked.special.is_some_and(|special| special.is_partial);
                let has_plain = |_: &u32| is_partial || asked.name != Sym::REPR;
                class.plain().filter(has_plain).inspect(|&method| self.out.calls.call(method));
            }
        }
        for method in self.out.known.run_at_ends() {
            self.out.calls.call(method);
        }
    }

    /// Notes for each function which methods the runtime can call while it runs.
    pub(crate) fn link_asked(&mut self) {
        let checked = std::mem::take(&mut self.checked);
        self.link_equalities();
        let known = &self.out.known;
        let is_asked = |m: &(Sym, u32)| matches!(m.0, Sym::REPR | Sym::EQ | Sym::HASH | Sym::LT | Sym::GT);
        if !known.classes.iter().any(|class| class.methods.iter().any(is_asked)) {
            return;
        }
        // Many functions have the same types, and many expressions too.
        let mut inside: HashMap<Ty, Vec<u32>> = HashMap::new();
        let mut asked: Vec<Vec<u32>> = vec![vec![]; self.tree.functions.len()];
        for function in checked {
            let range = self.tree.functions[function as usize].exprs;
            let mut last = Ty::Unknown;
            let all = &mut asked[function as usize];
            for &ty in &self.out.types[range.0 as usize..range.1 as usize] {
                if !ty.is_number() && std::mem::replace(&mut last, ty) != ty {
                    all.extend(&*inside.entry(ty).or_insert_with(|| known.methods_inside(ty)));
                }
            }
            all.sort_unstable();
            all.dedup();
            let calls = self.out.calls.calls(function);
            all.retain(|callee| !calls.contains(callee));
        }
        self.out.calls.extend(&asked);
    }

    /// Whoever asks the first version of an `__eq__` about anything can get to the others too.
    fn link_equalities(&mut self) {
        let partial = self.out.specials.values().filter(|special| special.is_partial);
        let partial = partial.flat_map(|special| [Some(special.class), special.other.map(|other| other.0)]).flatten();
        let asked = self.out.asked.iter().filter(|asked| asked.name == Sym::EQ).map(|asked| asked.class);
        let known = &self.out.known;
        let mut first: Vec<u32> =
            partial.chain(asked).flat_map(|c| known.implementations(self.tree, c, Sym::EQ)).collect();
        first.sort_unstable();
        first.dedup();
        let mut links: Vec<Vec<u32>> = vec![vec![]; self.tree.functions.len()];
        for function in first {
            let others: Vec<u32> = self.versions_after(function).collect();
            if !others.is_empty() {
                links[function as usize].clone_from(&others);
                self.out.equalities.insert(function, others);
            }
        }
        if !self.out.equalities.is_empty() {
            self.out.calls.extend(&links);
        }
    }

    /// While the runtime goes over a list and asks what is in there, nobody may change the
    /// list, or let go of an object that it just looks at.
    pub(crate) fn check_asked(&mut self) {
        let mut problems: Vec<Diagnostic> = vec![];
        for &Asked { class, name, .. } in &self.out.asked {
            let known = &self.out.known;
            let holds = |ty: Ty| {
                let mut found = false;
                known.each_class(ty, |c| found |= known.root(c) == class);
                found
            };
            let methods = known.family(class).filter_map(|c| known.classes[c as usize].method(name));
            // Each function with the method that is asked, and the one that runs at the end of an object.
            let mut open: Vec<(u32, u32, Option<u32>)> = methods.map(|method| (method, method, None)).collect();
            let mut seen = vec![];
            while let Some((function, asked, end)) = open.pop() {
                if seen.contains(&(function, false)) || seen.contains(&(function, end.is_some())) {
                    continue;
                }
                seen.push((function, end.is_some()));
                // What the library changes at the end of an object are lists that only it knows.
                let is_private = end.is_some() && self.is_library_code(function);
                let changed = if is_private { vec![] } else { self.changed_by(function, end.is_some()) };
                open.extend(self.out.calls.calls(function).iter().map(|&callee| (callee, asked, end)));
                let ended = self.ended_by(function, &changed);
                open.extend(ended.into_iter().map(|method| (method, asked, end.or(Some(method)))));
                for (span, ty) in changed {
                    if holds(ty) && !problems.iter().any(|problem| problem.main.span == span) {
                        problems.push(self.change_while_asked(span, ty, name, end.map(|end| (asked, end))));
                    }
                }
            }
        }
        for problem in problems {
            self.report(problem);
        }
    }

    /// What is wrong if a list changes while a method is asked. It can change at the end of an object:
    /// then the method that lets go of it is given, and the one that runs because of that.
    fn change_while_asked(&self, span: Span, ty: Ty, name: Sym, end: Option<(u32, u32)>) -> Diagnostic {
        let (list, name) = (self.a(ty), self.tree.symbols.name(name));
        let Some((asked, end)) = end else {
            return Diagnostic::unsupported(&format!("changing {list} while `{name}` can run is"), span);
        };
        let name_of = |function: u32| self.tree.functions[function as usize].name;
        let place = if name_of(end).sym == Sym::DEL { "in `__del__`" } else { "at the end of an object" };
        Diagnostic::unsupported(&format!("changing {list} {place} while `{name}` can run is"), span)
            .also(self.tree.name_span(name_of(asked)), "an object can end in here")
            .help("change it before the object ends, in a method such as `close`")
    }

    fn is_library_code(&self, function: u32) -> bool {
        self.source.is_built_in(self.tree.name_span(self.tree.functions[function as usize].name))
    }

    /// Whether an expression can give an object that nobody else has. What a method gives was made in
    /// there, or it was taken out of something that the method changes.
    fn can_be_last(&self, id: ExprId) -> bool {
        match self.tree[id] {
            Expr::Name(_) | Expr::Attribute { .. } | Expr::Item { .. } => false,
            Expr::IfElse { .. } | Expr::And(_) | Expr::Or(_) => false,
            Expr::Method { name, args } => {
                let object = self.out.types[self.tree.args[args.range()][0].value.index()];
                let class = self.out.known.class_number(object);
                let all = class.map(|class| self.out.known.implementations(self.tree, class, name));
                all.is_none_or(|all| all.is_empty() || all.into_iter().any(|method| self.is_library_code(method)))
            }
            _ => true,
        }
    }

    /// The methods that can run because a function lets go of an object. It got that from a call, or it
    /// took it out of one of the places that it changes.
    fn ended_by(&self, function: u32, changed: &[(Span, Ty)]) -> Vec<u32> {
        let known = &self.out.known;
        let code = &self.tree.functions[function as usize];
        // What a weak reference finds has an owner somewhere else.
        let is_weak = code.class.is_some_and(|class| self.is_reference(&self.tree.classes[class as usize]));
        let all = (code.exprs.0..code.exprs.1).map(|id| ExprId::new(id as usize));
        let new = all.filter(|&id| !is_weak && self.can_be_last(id));
        let types = new.map(|id| self.out.types[id.index()]).filter(|ty| !ty.is_number());
        let types: HashSet<Ty> = types.chain(changed.iter().map(|&(_, ty)| ty)).collect();
        let mut found = vec![];
        for ty in types {
            known.each_class(ty, |class| found.extend(known.run_at_end_of(class)));
        }
        found
    }

    /// The lists and attributes that a function changes, by their types. Not those that only
    /// this function knows, and neither the attributes of an object that begins or ends here.
    fn changed_by(&self, function: u32, at_end: bool) -> Vec<(Span, Ty)> {
        let (tree, types) = (self.tree, &self.out.types);
        let code = &tree.functions[function as usize];
        let class = code.class.filter(|_| code.kind == MethodKind::Object);
        let is_alone = class
            .map(|class| &self.out.known.classes[class as usize])
            .is_some_and(|class| class.init == Some(function) || at_end && class.method(Sym::DEL) == Some(function));
        let itself = tree.params(code).first().map(|p| p.name.sym);
        let is_local = |id: ExprId| matches!(tree[id], Expr::Name(name) if self.is_fresh(function, name));
        let mut found = vec![];
        let mut place = |id: ExprId| match tree[id] {
            Expr::Attribute { object, name } => {
                let is_own = is_alone && matches!(tree[object], Expr::Name(name) if Some(name) == itself);
                let class = self.out.known.class(types[object.index()]);
                let field = class.and_then(|class| class.fields.iter().find(|f| f.name.sym == name)?.ty);
                found.extend(field.filter(|_| !is_own).map(|ty| (tree.span(id), ty)));
            }
            Expr::Item { object, .. } if !is_local(object) => found.push((tree.span(id), types[object.index()])),
            _ => {}
        };
        let mut globals = vec![];
        for at in code.body.0.0..code.body.1.0 {
            match tree[StmtId(at)].kind {
                StmtKind::Put { place: id, .. }
                | StmtKind::PutSame { place: id, .. }
                | StmtKind::PutTyped { place: id, .. }
                | StmtKind::Change { place: id, .. }
                | StmtKind::Delete(id) => place(id),
                StmtKind::Global(name) => globals.push(name.sym),
                _ => {}
            }
        }
        for at in code.body.0.0..code.body.1.0 {
            let target = match tree[StmtId(at)].kind {
                StmtKind::Assign { target, .. } | StmtKind::AssignSame { target, .. } => Some(target),
                StmtKind::For { target, .. } | StmtKind::Named { target, .. } => Some(target),
                StmtKind::Update { target, .. } => {
                    let number = self.out.functions[function as usize].iter().find(|v| v.sym == target.sym);
                    let ty = number.and_then(|v| v.ty).filter(|_| !self.is_fresh(function, target.sym));
                    found.extend(ty.map(|ty| (tree.name_span(target), ty)));
                    Some(target)
                }
                _ => None,
            };
            if let Some(target) = target.filter(|t| globals.contains(&t.sym)) {
                let variable = self.out.module.iter().find(|v| v.sym == target.sym);
                found.extend(variable.and_then(|v| v.ty).map(|ty| (tree.name_span(target), ty)));
            }
        }
        for id in (code.exprs.0..code.exprs.1).map(|id| ExprId::new(id as usize)) {
            if let Expr::Method { name, args } = tree[id] {
                let object = tree.args[args.range()][0].value;
                let ty = types[object.index()];
                let is_list = matches!(ty, Ty::List(_) | Ty::Dict(_) | Ty::Set(_));
                if is_list && !ONLY_LOOK.contains(&tree.symbols.name(name)) && !is_local(object) {
                    found.push((tree.span(id), ty));
                }
            }
        }
        found
    }

    /// Whether a variable of a function only ever has lists that it has just made.
    fn is_fresh(&self, function: u32, name: Sym) -> bool {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        if tree.params(code).iter().any(|p| p.name.sym == name) {
            // These fill a dictionary that `vars` has just made.
            return self.source.is_built_in(tree.name_span(code.name))
                && ["Attributes", "_attributes_of", "_with_extras", "DataFields", "_data_in"]
                    .contains(&tree.name(code.name))
                && tree.symbols.name(name) == "found";
        }
        let makes = |id: ExprId| match tree[id] {
            Expr::List(_) | Expr::Dict(_) | Expr::Set(_) => true,
            Expr::Call { callee, .. } => {
                callee.builtin().is_some_and(|b| matches!(b.name(), "list" | "dict" | "set" | "sorted"))
            }
            _ => false,
        };
        let (mut is_set, mut is_fresh) = (false, true);
        for at in code.body.0.0..code.body.1.0 {
            match tree[StmtId(at)].kind {
                StmtKind::Assign { target, value }
                | StmtKind::AssignSame { target, value }
                | StmtKind::Named { target, value }
                    if target.sym == name =>
                {
                    (is_set, is_fresh) = (true, is_fresh && makes(value));
                }
                StmtKind::Declare { target, value: Some(value), .. } if target.sym == name => {
                    (is_set, is_fresh) = (true, is_fresh && makes(value));
                }
                StmtKind::For { target, .. } if target.sym == name => is_fresh = false,
                StmtKind::Global(target) if target.sym == name => is_fresh = false,
                _ => {}
            }
        }
        is_set && is_fresh
    }
}

//! Classes with several bases. Python looks for a method in one class after the other, in an order
//! that it finds out once for each class, and `super()` goes on from there. For
//! `class C(A, B)`, that is `C`, `A`, `B`. So `C` gets a copy of `A` as its only base, and the base
//! of that copy is `B`. Everything else then only knows classes with one base: in the methods of a
//! copy, each attribute has its place, and `super()` is always the same class. The copy is below
//! the `A` that is written, so its objects can be wherever one of those is wanted.

use crate::*;
use std::cell::RefCell;
use std::collections::HashMap;
use typhon_base::{Diagnostic, Source, Span};

/// Something that can be above a class.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Above {
    Class(u32),
    Abc,
    Generic,
    Protocol,
    Object,
}

/// A class in a line that is being made.
struct Link {
    class: u32,
    /// The type parameters of the class at the start of the line that this one needs to know, and
    /// what it calls them. They come after its own.
    open: Vec<(Sym, Sym)>,
}

#[derive(Default)]
pub(crate) struct Bases {
    /// In which order Python asks a class and all above it, if that is known.
    orders: HashMap<u32, Option<Vec<Above>>>,
    /// The copies, by the class that is written and the base that it has there.
    copies: HashMap<(u32, Option<u32>), u32>,
    problems: Vec<Diagnostic>,
    /// Set by `line`, which may inspect a class before it is added to `tree.classes` and ignores
    /// diagnostics (`settle` reports them once every class is in place).
    silent: bool,
}

impl Bases {
    /// Gives a single base to every class that has several.
    pub fn settle(&mut self, tree: &mut Tree) {
        // In `class D(ABC, A)`, only one adds something, but not every order is possible.
        let several = tree.bases.windows(2).filter(|bases| bases[0].0 == bases[1].0).map(|bases| bases[0].0);
        let mut several: Vec<u32> = several.collect();
        several.dedup();
        for class in several {
            if tree.more_bases.iter().all(|base| base.0 != class) || tree.classes[class as usize].like == Like::Dict {
                _ = self.order(tree, class);
                continue;
            }
            match self.order(tree, class) {
                Some(order) => self.chain(tree, class, &order),
                None => tree.more_bases.retain(|base| base.0 != class),
            }
        }
        tree.wrong_bases.append(&mut self.problems);
    }

    /// The classes in which Python looks for something of a class: itself, and all above it.
    pub fn line(tree: &Tree, class: u32) -> Vec<u32> {
        let mut bases = Bases { silent: true, ..Bases::default() };
        match bases.order(tree, class) {
            Some(order) => {
                order.iter().filter_map(|one| if let Above::Class(one) = one { Some(*one) } else { None }).collect()
            }
            None => tree.line(class),
        }
    }

    fn order(&mut self, tree: &Tree, class: u32) -> Option<Vec<Above>> {
        if let Some(known) = self.orders.get(&class) {
            return known.clone();
        }
        // This one says that nobody knows, if the class turns out to be above itself.
        self.orders.insert(class, None);
        let found = self.find_order(tree, class);
        self.orders.insert(class, found.clone());
        found
    }

    /// Each class comes before its bases, and those keep the order in which they are written.
    fn find_order(&mut self, tree: &Tree, class: u32) -> Option<Vec<Above>> {
        let bases: Vec<Above> = tree.written_bases(class).map(|base| tree.above(class, base)).collect::<Option<_>>()?;
        let mut left = vec![];
        for &base in &bases {
            left.push(match base {
                Above::Class(base) => self.order(tree, base)?,
                Above::Protocol => vec![base, Above::Generic, Above::Object],
                Above::Object => vec![base],
                Above::Abc | Above::Generic => vec![base, Above::Object],
            });
        }
        if let Some(twice) = (1..bases.len()).find(|&at| bases[..at].contains(&bases[at])) {
            if !self.silent {
                let title = format!("duplicate base class {}", tree.name_above(bases[twice]));
                self.problems.push(Diagnostic::new("E0304", title, tree.span_of_base(class, twice), ""));
            }
            return None;
        }
        left.push(bases);
        let mut order = vec![Above::Class(class)];
        while left.iter().any(|line| !line.is_empty()) {
            left.retain(|line| !line.is_empty());
            let is_free = |next: &Above| left.iter().all(|line| !line[1..].contains(next));
            let Some(next) = left.iter().map(|line| line[0]).find(is_free) else {
                if !self.silent {
                    let is_base = |above: Above, class: Above| match (above, class) {
                        (Above::Class(above), Above::Class(class)) => self.is_above(above, class),
                        (above, _) => !matches!(above, Above::Class(_)),
                    };
                    self.problems.push(tree.no_order(class, left, is_base));
                }
                return None;
            };
            left.iter_mut().filter(|line| line[0] == next).for_each(|line| _ = line.remove(0));
            order.push(next);
        }
        if order.last() != Some(&Above::Object) {
            order.push(Above::Object);
        }
        if let Some((first, second, at)) = self.two_kinds(tree, class, &order) {
            if !self.silent {
                let names =
                    [first, second].map(|one| tree.name(tree.classes[one as usize].name).trim_start_matches('_'));
                let title = format!("`{}` and `{}` can't be the base of one class", names[0], names[1]);
                self.problems.push(Diagnostic::new("E0304", title, tree.span_of_base(class, at), ""));
            }
            return None;
        }
        Some(order)
    }

    /// An object can only be of one built-in type, or an exception.
    fn two_kinds(&self, tree: &Tree, class: u32, order: &[Above]) -> Option<(u32, u32, usize)> {
        // The class that comes next isn't among them yet.
        let of_library = |one: u32| (one as usize) < tree.classes.len() && tree.is_only_base(one);
        let is_kind = |one: u32| one == 0 || of_library(one);
        let kinds = order.iter().filter_map(|&above| match above {
            Above::Class(one) if is_kind(one) => Some(one),
            _ => None,
        });
        let [first, second, ..] = kinds.collect::<Vec<_>>()[..] else { return None };
        let has = |one: u32, base: Option<Above>| match base {
            Some(Above::Class(base)) => base == one || self.is_above(one, base),
            _ => false,
        };
        let at = tree.written_bases(class).position(|base| has(second, tree.above(class, base)))?;
        Some((first, second, at))
    }

    fn is_above(&self, above: u32, class: u32) -> bool {
        let order = self.orders.get(&class).and_then(Option::as_ref);
        order.is_some_and(|order| order[1..].contains(&Above::Class(above)))
    }

    /// Makes one line out of all that is above a class.
    fn chain(&mut self, tree: &mut Tree, class: u32, order: &[Above]) {
        let above = order[1..].iter().filter_map(|above| if let Above::Class(one) = above { Some(*one) } else { None });
        let mut above: Vec<u32> = above.collect();
        if tree.classes[class as usize].protocol == Protocol::No && !above.iter().all(|&one| tree.only_asks(one)) {
            above.retain(|&one| !tree.only_asks(one));
        }
        let error = above.iter().position(|&one| one == 0 && tree.prelude.has_exceptions);
        if error.is_some_and(|at| above[at + 1..].iter().any(|&one| !tree.adds_nothing(one))) {
            // The attributes of an exception have fixed places, before all others. So the line starts
            // with `BaseException` too, and the copy of it comes where Python asks it.
            above.push(0);
        }
        // The last class with something in it, and the one that stands for it and what adds nothing.
        let (mut last, mut top): (Option<u32>, Option<Link>) = (None, None);
        for &one in above.iter().rev() {
            let is_empty = tree.adds_nothing(one);
            let fits = tree.next_with_code(one) == last;
            if is_empty && !fits {
                continue;
            }
            top = Some(match fits {
                true => Link { class: one, open: vec![] },
                false => self.copy(tree, class, &above, one, top),
            });
            last = if is_empty { last } else { top.as_ref().map(|top| top.class) };
        }
        let Some(top) = top else { return };
        let own = tree.classes[class as usize];
        let at = own.base.map_or(own.name.at, |base| base.at);
        let types = self.types_seen(tree, class, &above, top.class);
        let mut types = types.map_or(vec![], |types| tree.each_type(types));
        let open = top.open.iter().map(|open| tree.add_made(Expr::Name(open.0), tree.span_of_base(class, 0)));
        types.extend(open.collect::<Vec<_>>());
        let types = tree.types_together(&types);
        let base = Name { sym: tree.classes[top.class as usize].name.sym, at };
        let of = &mut tree.classes[class as usize];
        (of.base, of.base_types) = (Some(base), types);
        tree.more_bases.retain(|base| base.0 != class);
        // The rest adds nothing, but the objects are some of it too.
        let mut covered = tree.line(top.class);
        for one in above.iter().copied() {
            if covered.iter().any(|&other| other == one || self.is_above(one, other)) {
                continue;
            }
            covered.push(one);
            let place = tree.written_bases(class).position(|base| tree.above(class, base) == Some(Above::Class(one)));
            let at = place.map_or(at, |place| tree.span_of_base(class, place).lo);
            let types = self.types_seen(tree, class, &above, one);
            tree.more_bases.push((class, Name { sym: tree.classes[one as usize].name.sym, at }, types));
        }
    }

    /// A class like `one`, with another base. If the types of that depend on those of `class`, the
    /// copy gets type parameters for them.
    fn copy(&mut self, tree: &mut Tree, class: u32, above: &[u32], one: u32, base: Option<Link>) -> Link {
        let number = base.as_ref().map(|base| base.class);
        let mut open = base.as_ref().map_or(vec![], |base| base.open.iter().map(|open| open.0).collect());
        let is_own = number.is_some_and(|base| tree.names_types(one, tree.written(base)).is_some());
        let types = number.filter(|_| !is_own).and_then(|base| self.types_seen(tree, class, above, base));
        if let (Some(types), Some(generic)) = (types, tree.classes[class as usize].generic) {
            let params = tree.generics[generic as usize].params.iter().map(|param| param.name.sym);
            for param in params.collect::<Vec<_>>() {
                if tree.mentions_name(types, param) && !open.contains(&param) {
                    open.push(param);
                }
            }
        }
        if let Some(&known) = self.copies.get(&(one, number)).filter(|_| open.is_empty()) {
            return Link { class: known, open: vec![] };
        }
        let more: Vec<TypeParam> = open.iter().map(|&param| tree.param_like(class, param)).collect();
        let open: Vec<(Sym, Sym)> = open.iter().zip(&more).map(|(&param, own)| (param, own.name.sym)).collect();
        let copy = tree.copy_whole(one, more);
        if open.is_empty() {
            self.copies.insert((one, number), copy);
        }
        let types = match (number, is_own) {
            (Some(base), true) => {
                let moved = tree.classes[copy as usize].start as usize - tree.classes[one as usize].start as usize;
                let types = tree.names_types(one, tree.written(base)).expect("it was there");
                Some(ExprId::new(types.index() + moved))
            }
            _ => types,
        };
        let types = if open.is_empty() {
            types
        } else {
            // What `class` calls `T` has a name of its own in the copy.
            let span = tree.name_span(tree.classes[one as usize].name);
            let mut given = vec![];
            for &(param, own) in open.iter().filter(|_| !is_own) {
                given.push((param, tree.add_made(Expr::Name(own), span)));
            }
            let mut types = types.map_or(vec![], |types| tree.each_type(types));
            types.iter_mut().for_each(|ty| *ty = tree.type_with(*ty, &given));
            for (param, _) in base.as_ref().map_or(&[][..], |base| &base.open) {
                let own = open.iter().find(|open| open.0 == *param).expect("it was added").1;
                types.push(tree.add_made(Expr::Name(own), span));
            }
            tree.types_together(&types)
        };
        let at = tree.classes[one as usize].name.at;
        let base_name = number.map(|base| Name { sym: tree.classes[base as usize].name.sym, at });
        let new = &mut tree.classes[copy as usize];
        (new.base, new.base_types, new.copy_of) = (base_name, types, Some(one));
        tree.more_bases.retain(|base| base.0 != copy);
        tree.has_copies = true;
        Link { class: copy, open }
    }

    /// The types in the brackets after the name of a base, as `class` would write them. `above` is
    /// everything above that.
    fn types_seen(&mut self, tree: &mut Tree, class: u32, above: &[u32], base: u32) -> Option<ExprId> {
        let base = tree.written(base);
        tree.classes[base as usize].generic?;
        let mut line = [class].into_iter().chain(above.iter().copied());
        let by = line.find(|&by| tree.names_types(by, base).is_some())?;
        let types = tree.names_types(by, base).expect("it was found there");
        let Some(generic) = tree.classes[by as usize].generic.filter(|_| by != class) else { return Some(types) };
        let params = tree.generics[generic as usize].params.clone();
        let own = self.types_seen(tree, class, above, by).map_or(vec![], |own| tree.each_type(own));
        let is_plain = params.iter().all(|param| param.stands_for == StandsFor::Type);
        if own.len() != params.len() || !is_plain {
            let name = tree.name(tree.classes[by as usize].name);
            let what = format!("a class with several bases, of which `{name}` has open types, is");
            let span = tree.name_span(tree.classes[class as usize].name);
            self.problems.push(Diagnostic::unsupported(&what, span));
            return None;
        }
        let given: Vec<(Sym, ExprId)> = params.iter().map(|param| param.name.sym).zip(own).collect();
        Some(tree.type_with(types, &given))
    }
}

impl Tree<'_> {
    /// What stands in the parentheses after the name of a class.
    pub fn written_bases(&self, class: u32) -> impl Iterator<Item = Base> {
        let first = self.bases.partition_point(|base| base.0 < class);
        self.bases[first..].iter().take_while(move |base| base.0 == class).map(|base| base.1)
    }

    fn above(&self, class: u32, base: Base) -> Option<Above> {
        Some(match base {
            Base::Class(name, _) => Above::Class(self.class_named(class, name.sym).filter(|&base| base != class)?),
            Base::Abc => Above::Abc,
            Base::Generic => Above::Generic,
            Base::Protocol => Above::Protocol,
            Base::Object => Above::Object,
        })
    }

    /// The class that a name means in the header of another one.
    fn class_named(&self, by: u32, name: Sym) -> Option<u32> {
        let own = self.prelude.classes as usize;
        let find = |classes: &[Class]| classes.iter().position(|class| class.name.sym == name);
        if by < self.prelude.classes {
            return find(&self.classes[..by as usize]).map(|class| class as u32);
        }
        let known = find(&self.classes[own..]).map(|class| own + class).or_else(|| find(&self.classes[..own]));
        let is_everywhere = |class: &Class| {
            matches!(class.file as usize, Source::FUNCTIONS | Source::VALUES)
                && self.symbols.look_same(class.name.sym, name)
        };
        known.or_else(|| self.classes[..own].iter().position(is_everywhere)).map(|class| class as u32)
    }

    fn name_above(&self, above: Above) -> &str {
        match above {
            Above::Class(class) => self.name(self.classes[class as usize].name),
            Above::Abc => "ABC",
            Above::Generic => "Generic",
            Above::Protocol => "Protocol",
            Above::Object => "object",
        }
    }

    /// The name of the class of a class, or nothing if only the library knows it.
    pub fn name_of_kind(&self, class: u32) -> Option<&'static str> {
        let class = self.written(class);
        let code = &self.classes[class as usize];
        if class < self.prelude.classes {
            let is_root = |&above: &u32| self.name(self.classes[above as usize].name) == "BaseException";
            return self.line(class).iter().any(is_root).then_some("type");
        }
        if code.is_enum() {
            return Some("EnumType");
        }
        let mut kind = if self.abstract_classes.contains(&class) { "ABCMeta" } else { "type" };
        if code.protocol != Protocol::No {
            kind = "_ProtocolMeta";
        }
        for base in self.written_bases(class) {
            let above = match self.above(class, base) {
                Some(Above::Class(above)) => self.name_of_kind(above)?,
                Some(Above::Abc) => "ABCMeta",
                _ => continue,
            };
            // The class of a protocol is below that of an abstract class.
            if kind == "type" || above == "_ProtocolMeta" {
                kind = above;
            }
        }
        Some(kind)
    }

    /// The classes that are written of a class and all in the line above it.
    fn line(&self, class: u32) -> Vec<u32> {
        let above = |&at: &u32| self.class_named(at, self.classes.get(at as usize)?.base?.sym);
        std::iter::successors(Some(class), above).map(|one| self.written(one)).collect()
    }

    /// The types that a class has written after the name of one of its bases.
    fn names_types(&self, class: u32, base: u32) -> Option<ExprId> {
        self.written_bases(class).find_map(|written| match written {
            Base::Class(_, types) if self.above(class, written) == Some(Above::Class(base)) => types,
            _ => None,
        })
    }

    /// A type parameter that means the same as one of a class.
    fn param_like(&mut self, class: u32, param: Sym) -> TypeParam {
        let generic = self.classes[class as usize].generic.expect("it has this one");
        let params = &self.generics[generic as usize].params;
        let known = params.iter().find(|known| known.name.sym == param).expect("it has this one").clone();
        let sym = self.symbols.fresh(self.symbols.name(param));
        TypeParam { name: Name { sym, ..known.name }, bound: None, choices: vec![], default: None, ..known }
    }

    /// A new type like another one, with other types in the place of some names.
    fn type_with(&mut self, ty: ExprId, given: &[(Sym, ExprId)]) -> ExprId {
        let (expr, span) = (self[ty], self.span(ty));
        if let Expr::Name(sym) = expr
            && let Some(other) = given.iter().find(|given| given.0 == sym)
        {
            return self.type_with(other.1, &[]);
        }
        if let Expr::Tuple(items) | Expr::List(items) = expr {
            let items: Vec<ExprId> = self.items[items.range()].to_vec();
            let items: Vec<ExprId> = items.into_iter().map(|item| self.type_with(item, given)).collect();
            let list = List { start: self.items.len() as u32, len: items.len() as u32 };
            self.items.extend(items);
            let new = if let Expr::List(_) = expr { Expr::List(list) } else { Expr::Tuple(list) };
            return self.add_made(new, span);
        }
        let parts = RefCell::new(vec![]);
        _ = expr.moved(|part| {
            parts.borrow_mut().push(part);
            part
        });
        let parts: Vec<_> = parts.into_inner().into_iter().map(|part| (part, self.type_with(part, given))).collect();
        let new = expr.moved(|part| parts.iter().find(|known| known.0 == part).expect("it was just seen").1);
        self.add_made(new, span)
    }

    /// Several types as they stand in the brackets after a name.
    fn types_together(&mut self, types: &[ExprId]) -> Option<ExprId> {
        if let [one] = types {
            return Some(*one);
        }
        let first = *types.first()?;
        // Everything that belongs to an expression comes right before it.
        let types: Vec<ExprId> = types.iter().map(|&ty| self.type_with(ty, &[])).collect();
        let list = List { start: self.items.len() as u32, len: types.len() as u32 };
        self.items.extend(types);
        Some(self.add_made(Expr::Tuple(list), self.span(first)))
    }

    fn written(&self, class: u32) -> u32 {
        self.classes.get(class as usize).and_then(|of| of.copy_of).unwrap_or(class)
    }

    fn span_of_base(&self, class: u32, place: usize) -> Span {
        match self.written_bases(class).nth(place) {
            Some(Base::Class(name, _)) => self.name_span(name),
            _ => self.name_span(self.classes[class as usize].name),
        }
    }

    /// Python's own words for bases that each want to come before another one.
    fn no_order(&self, class: u32, left: Vec<Vec<Above>>, is_base: impl Fn(Above, Above) -> bool) -> Diagnostic {
        let mut names: Vec<&str> = vec![];
        for name in left.iter().map(|line| self.name_above(line[0])) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let what = "Cannot create a consistent method resolution order (MRO) for bases";
        let title = format!("{what} {}", names.join(", "));
        let problem = Diagnostic::new("E0304", title, self.name_span(self.classes[class as usize].name), "");
        // The bases themselves are the last line. One of them is above another one after it.
        let bases = left.last().map_or(&[][..], |bases| bases);
        let below = |first: &Above| left.iter().find(|line| line[1..].contains(first) && line[0] != *first);
        match bases.first().and_then(|first| Some((first, below(first)?[0]))) {
            Some((&first, other)) if bases[1..].contains(&other) && is_base(first, other) => {
                let (first, other) = (self.name_above(first), self.name_above(other));
                problem.help(format!("`{other}` has to come before `{first}`, which is its own base"))
            }
            _ => problem.help("two of these ask for the same classes in another order"),
        }
    }

    /// Whether all methods of a protocol are only there to be defined by others.
    pub fn only_asks(&self, class: u32) -> bool {
        let class = &self.classes[class as usize];
        let methods = &self.functions[class.methods.0 as usize..class.methods.1 as usize];
        class.protocol != Protocol::No && methods.iter().all(|method| method.remarks.is_abstract)
    }

    /// Whether objects of a class only have what its base gives them.
    pub fn adds_nothing(&self, class: u32) -> bool {
        let class = &self.classes[class as usize];
        let is_empty = class.methods.0 == class.methods.1 && class.fields.len == 0 && class.shared.len == 0;
        is_empty && class.data.is_none() && class.like == Like::Nothing && class.protocol == Protocol::No
    }

    /// The next class above one that adds something.
    fn next_with_code(&self, class: u32) -> Option<u32> {
        let mut at = class;
        loop {
            at = self.class_named(at, self.classes[at as usize].base?.sym)?;
            if !self.adds_nothing(at) && !self.only_asks(at) {
                return Some(at);
            }
        }
    }
}

//! Dictionaries and sets: their methods, and what can be in them.

use crate::dynamic::Need;
use crate::walk::Checker;
use crate::{Kind, Ty};
use typhon_base::Diagnostic;
use typhon_syntax::{Arg, Expr, ExprId, List, StmtKind, Sym};

/// What a dictionary can do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DictMethod {
    Clear,
    Copy,
    Get,
    Items,
    Keys,
    Pop,
    PopItem,
    SetDefault,
    Update,
    Values,
}

impl DictMethod {
    pub const ALL: [(&str, DictMethod); 10] = [
        ("clear", DictMethod::Clear),
        ("copy", DictMethod::Copy),
        ("get", DictMethod::Get),
        ("items", DictMethod::Items),
        ("keys", DictMethod::Keys),
        ("pop", DictMethod::Pop),
        ("popitem", DictMethod::PopItem),
        ("setdefault", DictMethod::SetDefault),
        ("update", DictMethod::Update),
        ("values", DictMethod::Values),
    ];

    pub fn named(name: &str) -> Option<DictMethod> {
        DictMethod::ALL.iter().find(|m| m.0 == name).map(|m| m.1)
    }

    /// Whether the dictionary can be another one after it.
    pub fn changes(self) -> bool {
        use DictMethod::*;
        !matches!(self, Copy | Get | Items | Keys | Values)
    }

    /// Whether a key can lose its place. One that is equal to a new key stays.
    pub fn removes_keys(self) -> bool {
        use DictMethod::*;
        matches!(self, Clear | Pop | PopItem)
    }

    /// Whether a value can lose its place.
    pub fn removes_values(self) -> bool {
        self.removes_keys() || self == DictMethod::Update
    }

    /// The least and the most arguments that it takes.
    fn takes(self) -> (usize, usize) {
        use DictMethod::*;
        match self {
            Get | Pop | SetDefault => (1, 2),
            Update => (1, 1),
            _ => (0, 0),
        }
    }
}

/// What a set can do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SetMethod {
    Add,
    Clear,
    Copy,
    Difference,
    DifferenceUpdate,
    Discard,
    Intersection,
    IntersectionUpdate,
    IsDisjoint,
    IsSubset,
    IsSuperset,
    Pop,
    Remove,
    SymmetricDifference,
    SymmetricDifferenceUpdate,
    Union,
    Update,
}

impl SetMethod {
    pub const ALL: [(&str, SetMethod); 17] = [
        ("add", SetMethod::Add),
        ("clear", SetMethod::Clear),
        ("copy", SetMethod::Copy),
        ("difference", SetMethod::Difference),
        ("difference_update", SetMethod::DifferenceUpdate),
        ("discard", SetMethod::Discard),
        ("intersection", SetMethod::Intersection),
        ("intersection_update", SetMethod::IntersectionUpdate),
        ("isdisjoint", SetMethod::IsDisjoint),
        ("issubset", SetMethod::IsSubset),
        ("issuperset", SetMethod::IsSuperset),
        ("pop", SetMethod::Pop),
        ("remove", SetMethod::Remove),
        ("symmetric_difference", SetMethod::SymmetricDifference),
        ("symmetric_difference_update", SetMethod::SymmetricDifferenceUpdate),
        ("union", SetMethod::Union),
        ("update", SetMethod::Update),
    ];

    pub fn named(name: &str) -> Option<SetMethod> {
        SetMethod::ALL.iter().find(|m| m.0 == name).map(|m| m.1)
    }

    /// Whether the set can be another one after it.
    pub fn changes(self) -> bool {
        use SetMethod::*;
        self.is_update() || matches!(self, Add | Clear | Discard | Pop | Remove)
    }

    /// Whether something can lose its place in the set. What is equal to something new stays.
    pub fn removes(self) -> bool {
        self.changes() && !matches!(self, SetMethod::Add | SetMethod::Update)
    }

    /// Whether it does to the set itself what an operator does to two.
    pub fn is_update(self) -> bool {
        use SetMethod::*;
        matches!(self, DifferenceUpdate | IntersectionUpdate | SymmetricDifferenceUpdate | Update)
    }

    /// Whether its arguments can be anything that a loop can go over.
    pub fn takes_items(self) -> bool {
        use SetMethod::*;
        !matches!(self, Add | Clear | Copy | Discard | Pop | Remove)
    }

    /// The least and the most arguments that it takes.
    fn takes(self) -> (usize, usize) {
        use SetMethod::*;
        match self {
            Clear | Copy | Pop => (0, 0),
            Difference | DifferenceUpdate | Intersection | IntersectionUpdate | Union | Update => (0, usize::MAX),
            _ => (1, 1),
        }
    }
}

impl Checker<'_, '_> {
    /// `{a: b, c: d}`
    pub(crate) fn dict(&mut self, items: List) -> Ty {
        let tree = self.tree;
        let (mut keys, mut values) = (vec![], vec![]);
        let mut open = vec![];
        for entry in tree.items[items.range()].chunks(2) {
            let (key, value) = match tree[entry[0]] {
                Expr::Spread(more) => match self.dict_or_like(more) {
                    Ty::Dict(_) => {
                        let ty = self.out.types[more.index()];
                        self.out.types[entry[0].index()] = ty;
                        self.out.known.entry(ty).expect("it is a dictionary")
                    }
                    Ty::Empty(Kind::Dict) => {
                        open.push(more);
                        continue;
                    }
                    ty if self.out.known.is_any(ty) && self.asks_library(more) => {
                        let ty = self.any_mapping(entry[0], more);
                        self.out.types[entry[0].index()] = ty;
                        self.out.known.entry(ty).unwrap_or((Ty::Unknown, Ty::Unknown))
                    }
                    Ty::Unknown => (Ty::Unknown, Ty::Unknown),
                    // `dict(more, a=1)` has no `**`.
                    _ if tree.span(entry[0]).lo == tree.span(more).lo => {
                        let what = "`dict` with names and anything but a dictionary is";
                        self.report(Diagnostic::unsupported(what, tree.span(more)));
                        (Ty::Unknown, Ty::Unknown)
                    }
                    ty => {
                        let title = format!("`**` needs a dictionary, not {}", self.a(ty));
                        self.report(Diagnostic::new("E0201", title, tree.span(more), ""));
                        (Ty::Unknown, Ty::Unknown)
                    }
                },
                _ => {
                    self.value(entry[0]);
                    (self.as_key(entry[0]), self.value(entry[1]))
                }
            };
            keys.push((entry[0], key));
            values.push((entry[1], value));
        }
        if keys.is_empty() {
            return Ty::Empty(Kind::Dict);
        }
        let key = self.gather(&keys, "the keys of a dictionary must have the same type");
        let value = self.gather(&values, "the values of a dictionary must have the same type");
        let value = self.out.known.widened(value);
        self.need_key(keys[0].0, key);
        let all = self.out.known.dict_of(key, value);
        open.into_iter().for_each(|empty| _ = self.adopt(empty, all));
        all
    }

    /// The type of a value, which is a dictionary for the classes of the library that hold one.
    pub(crate) fn dict_or_like(&mut self, id: ExprId) -> Ty {
        self.plain_dict(id);
        let ty = self.value(id);
        if let Some(dict) = self.as_dict(id) {
            return dict;
        }
        let Ty::Class(class) = ty else { return ty };
        let method = self.out.known.classes[class as usize].method(Sym::AS_PLAIN);
        match method.and_then(|method| self.out.signatures[method as usize].returns) {
            Some(dict @ Ty::Dict(_)) => {
                self.plain_by(id, class, Sym::AS_PLAIN, dict);
                dict
            }
            _ => ty,
        }
    }

    /// What `dict(...)` gets.
    pub(crate) fn dict_given(&mut self, id: ExprId) -> Ty {
        self.plain_dict(id);
        self.out.types[id.index()]
    }

    /// `{a, b, c}`
    pub(crate) fn set_display(&mut self, items: List) -> Ty {
        let items = self.tree.items[items.range()].iter().map(|&i| {
            self.value_or_items(i);
            (i, self.as_key(i))
        });
        let items: Vec<_> = items.collect();
        let item = self.gather(&items, "the items of a set must have the same type");
        self.need_key(items[0].0, item);
        self.out.known.set_of(item)
    }

    /// Reports a type that can't be a key, because its values could change.
    pub(crate) fn need_key(&mut self, id: ExprId, ty: Ty) {
        // Of `None` alone nobody knows yet what else it could be.
        let is_open = matches!(ty, Ty::Maybe(_)) && !self.out.known.is_complete(ty);
        if ty == Ty::Unknown || is_open {
            return;
        }
        let mut has_objects = false;
        self.out.known.each_class(ty, |_| has_objects = true);
        if has_objects {
            // Their methods aren't known yet.
            return self.keys.push((id, ty, self.hash_around(id)));
        }
        if !self.out.known.can_be_key(ty, &|_| None) {
            self.report_no_key(id, ty, self.hash_around(id));
        }
    }

    /// The part of a value that keeps it from being a key.
    fn not_a_key(&self, ty: Ty) -> Ty {
        let known = &self.out.known;
        let of = |function: u32| self.tree.functions[function as usize].class;
        let is_wrong = |ty: &Ty| !known.can_be_key(*ty, &of);
        let inside = match known.sure(ty) {
            Ty::Class(class) if known.is_union(ty) => {
                known.classes[class as usize].of.iter().map(|&class| Ty::Class(class)).find(is_wrong)
            }
            Ty::Union(_) => known.choices(known.sure(ty)).into_iter().find(is_wrong),
            Ty::Class(class) => {
                let class = &known.classes[class as usize];
                let is_frozen = class.method(Sym::EQ).is_none() && class.data.is_some_and(|data| data.frozen);
                class.fields.iter().filter(|_| is_frozen).filter_map(|f| f.ty).find(is_wrong)
            }
            sure => known.parts(sure).unwrap_or_default().iter().copied().find(is_wrong),
        };
        inside.map_or(known.sure(ty), |inside| self.not_a_key(inside))
    }

    /// Reports that this can't be a key, or that an object of the library around it can't be one.
    pub(crate) fn report_no_key(&mut self, id: ExprId, ty: Ty, hash: Option<u32>) {
        match hash {
            Some(hash) => self.lessons.is_new |= self.lessons.missing.insert(hash),
            None => self.report(self.no_key(id, ty)),
        }
    }

    #[cold]
    fn no_key(&self, id: ExprId, ty: Ty) -> Diagnostic {
        let known = &self.out.known;
        let wrong = self.not_a_key(ty);
        if known.is_function(wrong) {
            let problem = Diagnostic::unsupported("a function as a key is", self.tree.span(id));
            return problem.help("its name can be the key: `function.__name__`");
        }
        let what = if wrong == known.sure(ty) { "it".into() } else { format!("the `{}` in it", known.name(wrong)) };
        let title = format!("{} can't be a key", self.a(ty));
        let problem = |label: &str| Diagnostic::new("E0203", title, self.tree.span(id), format!("{what} {label}"));
        let class = known.class_number(wrong).map(|class| &known.classes[class as usize]);
        match known.kind(wrong) {
            _ if class.is_some_and(|class| class.method(Sym::EQ).is_some()) => {
                problem("has `__eq__`, but no `__hash__`")
            }
            _ if class.is_some_and(|class| class.method(Sym::HASH).is_some_and(|hash| known.unhashed.has(hash))) => {
                let is_made = class.is_some_and(|class| class.data.is_some_and(|data| data.frozen));
                problem(if is_made { "has an attribute that could change later" } else { "says `__hash__ = None`" })
            }
            _ if class.is_some_and(|class| class.is_data()) => {
                problem("could change later").help("`@dataclass(frozen=True)` makes sure that it doesn't")
            }
            Some(Kind::List) => problem("could change later").help("a tuple can be a key: `tuple[...]`"),
            _ => problem("could change later"),
        }
    }

    /// `dict[key]`
    pub(crate) fn item_of_dict(&mut self, dict: Ty, key: ExprId) -> Ty {
        let Some((wanted, value)) = self.out.known.entry(dict) else { return Ty::Unknown };
        self.key_of_map(key, wanted);
        let is_set = matches!(self.tree[self.at].kind,
            StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } | StmtKind::PutTyped { place, .. }
                if matches!(self.tree[place], Expr::Item { index, .. } if index == key));
        if !is_set {
            self.can_lack_key(key, wanted);
        }
        // Whoever looks for one that isn't written out can get any of the values.
        let is_written = self.out.known.record(dict).is_some() && self.key_text(key).is_some();
        if is_written { self.item_of_record(dict, key) } else { value }
    }

    /// Checks a value that is looked for among keys or items. `None` can be looked for anywhere.
    pub(crate) fn key(&mut self, key: ExprId, wanted: Ty) {
        let mut found = self.value(key);
        let is_known = !self.has_own(self.out.known.sure(found), &[Sym::EQ, Sym::HASH]);
        if is_known && self.plain_type(found) == self.out.known.sure(wanted) {
            found = self.plain(key);
        }
        let known = &self.out.known;
        let sure = known.sure(found);
        // An `Animal` can be one of the dogs.
        let is_family = match (sure, known.sure(wanted)) {
            (Ty::Class(a), Ty::Class(b)) => known.root(a) == known.root(b),
            _ => false,
        };
        if !(matches!(found, Ty::Maybe(_)) && sure == wanted || is_family) {
            self.fit(key, wanted, None);
        }
        self.meet(found, wanted);
        self.sought.push((key, found));
    }

    /// The same among the keys of a dictionary or the items of a set. For an `Any`, one of
    /// another type isn't there.
    pub(crate) fn key_of_map(&mut self, key: ExprId, wanted: Ty) {
        if self.has_any(key) { self.need(key, Need::Key) } else { self.key(key, wanted) }
    }

    /// The type of a dictionary with such pairs.
    pub(crate) fn entries(&mut self, pairs: ExprId) -> Ty {
        let found = self.out.types[pairs.index()];
        // What is open can still be decided by where the dictionary goes.
        let pair = match self.out.known.is_complete(found) {
            false if self.out.known.kind(found).is_some() => self.out.known.item(found).unwrap_or(Ty::Unknown),
            _ => self.items(pairs),
        };
        let mut pair = pair;
        if let Ty::Class(class) = pair
            && let Ty::Tuple(_) = self.plain_type(pair)
            && !self.has_own(pair, &[Sym::ITER, Sym::LEN])
            && let Some(method) = self.plain_method(class)
        {
            self.note_call(pairs, method);
            self.out.plain_items.insert(pairs, method);
            pair = self.plain_type(pair);
        }
        match self.out.known.parts(pair) {
            Some(&[key, value]) => {
                self.need_key(pairs, key);
                self.out.known.dict_of(key, value)
            }
            _ if pair == Ty::Unknown => Ty::Unknown,
            _ => {
                let title =
                    format!("a dictionary is made of pairs, and these are of type `{}`", self.out.known.name(pair));
                self.report(Diagnostic::new("E0201", title, self.tree.span(pairs), ""));
                Ty::Unknown
            }
        }
    }

    /// The arguments of a method, if there are as many as it takes.
    fn all_arguments(
        &mut self,
        id: ExprId,
        name: &str,
        args: &[Arg],
        (least, most): (usize, usize),
    ) -> Option<Vec<ExprId>> {
        self.no_named(name, args);
        let args: Vec<_> = args.iter().filter(|a| a.name.is_none()).map(|a| a.value).collect();
        if (least..=most).contains(&args.len()) {
            return Some(args);
        }
        let wants = match (least, most) {
            (_, 0) => "no arguments",
            (1, 1) => "1 argument",
            _ => "1 or 2 arguments",
        };
        let title = format!("`{name}` takes {wants}, not {}", args.len());
        self.report(Diagnostic::new("E0205", title, self.tree.span(id), ""));
        None
    }

    pub(crate) fn dict_method(&mut self, id: ExprId, method: DictMethod, dict: Ty, args: &[Arg]) -> Ty {
        let name = DictMethod::ALL[method as usize].0;
        let Some((key, value)) = self.out.known.entry(dict) else { return Ty::Unknown };
        if self.out.known.record(dict).is_some()
            && let Some(ty) = self.record_method(id, method, dict, args)
        {
            return ty;
        }
        let (args, names) = match method {
            DictMethod::Update => args.split_at(args.iter().take_while(|arg| arg.name.is_none()).count()),
            _ => (args, &[][..]),
        };
        if !names.is_empty() {
            self.named_entries(names, dict, (key, value));
            let Some(whole) = args.first() else { return Ty::None };
            self.adopt(whole.value, dict);
            if ![Ty::Unknown, dict].contains(&self.out.types[whole.value.index()]) {
                let what = "`update` with names and anything but a dictionary of the same type is";
                self.report(Diagnostic::unsupported(what, self.tree.span(whole.value)));
                return Ty::None;
            }
        }
        let Some(args) = self.all_arguments(id, name, args, method.takes()) else { return Ty::Unknown };
        match (method, &args[..]) {
            (DictMethod::Get | DictMethod::Pop | DictMethod::SetDefault, &[at, ref default @ ..]) => {
                if method == DictMethod::SetDefault {
                    self.fit(at, key, None);
                } else {
                    self.key_of_map(at, key);
                }
                if method == DictMethod::Pop && default.is_empty() {
                    self.can_lack_key(at, key);
                }
                let Some(&default) = default.first() else {
                    return match method {
                        DictMethod::Pop => value,
                        DictMethod::Get => self.out.known.maybe(value),
                        _ => {
                            self.fit_default(id, value);
                            value
                        }
                    };
                };
                let found = self.value(default);
                if method == DictMethod::SetDefault || found != Ty::None && !matches!(found, Ty::Maybe(_)) {
                    self.fit(default, value, None);
                    return value;
                }
                let wanted = self.out.known.maybe(value);
                self.fit(default, wanted, None);
                wanted
            }
            (DictMethod::Update, &[more]) => {
                if let Ty::Union(_) = self.out.types[more.index()] {
                    self.as_dict(more);
                }
                if self.out.known.kind(self.out.types[more.index()]) == Some(Kind::Dict) {
                    self.fit(more, dict, None);
                    return Ty::None;
                }
                if let Expr::Method { args, .. } = self.tree[id]
                    && self.update_by_keys(id, self.tree.args[args.start as usize].value, more).is_some()
                {
                    return Ty::None;
                }
                let found = self.entries(more);
                if found != Ty::Unknown && !self.fits_entry(found, (key, value)) {
                    let title = format!("this gives {}, and the dictionary is {}", self.a(found), self.a(dict));
                    self.report(Diagnostic::new("E0201", title, self.tree.span(more), ""));
                }
                Ty::None
            }
            (DictMethod::Keys, _) => self.source(id, key),
            (DictMethod::Values, _) => self.source(id, value),
            (DictMethod::Items, _) => {
                let pair = self.out.known.tuple_of(vec![key, value]);
                self.source(id, pair)
            }
            (DictMethod::PopItem, _) => self.out.known.tuple_of(vec![key, value]),
            (DictMethod::Copy, _) => dict,
            _ => Ty::None,
        }
    }

    /// `d.update(a=1)`
    fn named_entries(&mut self, names: &[Arg], dict: Ty, (key, value): (Ty, Ty)) {
        for (index, arg) in names.iter().enumerate() {
            let name = arg.name.expect("the others come first");
            let span = self.tree.name_span(name);
            if name.sym == Sym::OTHERS {
                self.report(Diagnostic::unsupported("`**` for `update` is", self.tree.span(arg.value)));
                continue;
            } else if names[..index].iter().any(|other| other.name.is_some_and(|other| other.sym == name.sym)) {
                let title = format!("`{}` is given twice", self.tree.name(name));
                self.report(Diagnostic::new("E0205", title, span, ""));
            } else if !self.out.known.fits(Ty::Str, key) {
                let title = format!("a name is a text, and this is {}", self.a(dict));
                self.report(Diagnostic::new("E0201", title, span, ""));
            }
            self.value(arg.value);
            self.fit(arg.value, value, None);
        }
    }

    fn fits_entry(&self, found: Ty, (key, value): (Ty, Ty)) -> bool {
        let known = &self.out.known;
        known.entry(found).is_some_and(|(k, v)| known.fits(k, key) && known.fits(v, value))
    }

    /// `setdefault(key)` without a value puts `None` there.
    pub(crate) fn fit_default(&mut self, id: ExprId, value: Ty) {
        if !matches!(value, Ty::Maybe(_)) {
            let title = format!("`setdefault` needs a second argument, because the values are {}", self.a(value));
            self.report(Diagnostic::new("E0205", title, self.tree.span(id), "").help("without one, it is `None`"));
        }
    }

    pub(crate) fn set_method(&mut self, id: ExprId, method: SetMethod, set: Ty, args: &[Arg]) -> Ty {
        let name = SetMethod::ALL[method as usize].0;
        let Some(item) = self.out.known.item(set) else { return Ty::Unknown };
        let Some(args) = self.all_arguments(id, name, args, method.takes()) else { return Ty::Unknown };
        for &arg in &args {
            if !method.takes_items() {
                match method {
                    SetMethod::Add => _ = self.fit(arg, item, None),
                    _ if self.has_any(arg) => self.need(arg, Need::Element),
                    _ => self.key(arg, item),
                }
                if method == SetMethod::Remove {
                    self.can_lack_key(arg, item);
                }
                continue;
            }
            if !self.out.known.is_complete(self.out.types[arg.index()]) {
                let kind = self.out.known.kind(self.out.types[arg.index()]);
                let wanted = if kind == Some(Kind::Set) { set } else { self.out.known.list_of(item) };
                self.adopt(arg, wanted);
            }
            let found = self.items(arg);
            if !self.out.known.fits(found, item) {
                let known = &self.out.known;
                let title =
                    format!("these are of type `{}`, and the set has `{}`", known.name(found), known.name(item));
                self.report(Diagnostic::new("E0201", title, self.tree.span(arg), ""));
            }
        }
        match method {
            SetMethod::Pop => item,
            SetMethod::IsDisjoint | SetMethod::IsSubset | SetMethod::IsSuperset => Ty::Bool,
            SetMethod::Add | SetMethod::Clear | SetMethod::Discard | SetMethod::Remove => Ty::None,
            _ if method.is_update() => Ty::None,
            _ => set,
        }
    }
}

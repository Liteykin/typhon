//! `TypedDict`: dictionaries whose type knows what belongs to each key.
//!
//! They are ordinary dictionaries while the program runs, so everything that a dictionary can
//! do works for them too. The checker makes sure that the keys that have to be there are, and
//! that each has a value of its own type. So whoever reads one gets exactly that.

use crate::types::{Key, Record, Recursive};
use crate::walk::Checker;
use crate::{DictMethod, Ty, Types, Use};
use typhon_base::{Diagnostic, Span, listed};
use typhon_syntax::{Arg, Expr, ExprId, Given, Like, List, Name, Sym};

impl Types {
    pub(crate) fn key(&self, dict: Ty, text: &str) -> Option<&Key> {
        self.record(dict)?.keys.iter().find(|key| key.text == text)
    }

    /// Whether a dictionary has itself inside, without a union on the way that says so.
    fn goes_on_forever(&self, dict: Ty) -> bool {
        let (mut open, mut seen) = (vec![dict], vec![]);
        while let Some(ty) = open.pop() {
            match self.sure(ty) {
                ty if seen.contains(&ty) => {
                    if ty == dict {
                        return true;
                    }
                    continue;
                }
                ty @ Ty::Union(_) if !self.is_recursive(ty) => open.extend(self.choices(ty)),
                ty @ Ty::Dict(_) => open.extend(self.entry(ty).into_iter().flat_map(<[Ty; 2]>::from)),
                ty @ (Ty::List(_) | Ty::Set(_)) => open.extend(self.item(ty)),
                ty @ Ty::Tuple(_) => open.extend(self.parts(ty).unwrap_or_default()),
                _ => continue,
            }
            seen.push(self.sure(ty));
        }
        false
    }

    /// Whether one has everything that another one has, in the same types. Python takes it there.
    pub(crate) fn has_all_of(&self, found: Ty, wanted: Ty) -> bool {
        self.record(found).zip(self.record(wanted)).is_some_and(|(_, wanted)| {
            let is_same = |key: &Key| {
                self.key(found, &key.text)
                    .is_some_and(|other| (other.ty, other.is_required) == (key.ty, key.is_required))
            };
            wanted.keys.iter().all(is_same)
        })
    }
}

impl<'t> Checker<'t, '_> {
    /// `**rest` in a pattern for a `TypedDict`, where what is left would have a type that nobody
    /// wrote, or for dictionaries of several types.
    pub(crate) fn is_rest_of_others(&mut self, callee: Sym, args: &[Arg]) -> bool {
        if self.tree.symbols.name(callee) != "_without" {
            return false;
        }
        let known = &self.out.known;
        let choices = known.choices(self.out.types[args[0].value.index()]);
        let what = match choices.iter().filter(|&&ty| matches!(ty, Ty::Dict(_))).count() {
            _ if choices.iter().any(|&ty| known.is_record(ty)) => "`**` in a pattern for a `TypedDict` is",
            0 | 1 => return false,
            _ => "`**` in a pattern for dictionaries of several types is",
        };
        self.report(Diagnostic::unsupported(what, self.tree.span(args[0].value)));
        true
    }

    /// The type of the dictionaries that such a class describes. It is there before the types
    /// of its keys are, because these can need it.
    pub(crate) fn record(&mut self, class: u16) -> Ty {
        let tree = self.tree;
        let of = &tree.classes[class as usize];
        let known = &mut self.out.known;
        let place = known.records.iter().position(|record| record.name.sym == of.name.sym);
        if let Some(place) = place.filter(|&place| known.records[place].is_read) {
            let ty = known.records[place].ty;
            if let Some(first) = self.reading.iter().position(|&open| open == ty) {
                // Each of those since then leads back to itself.
                self.inside_itself.extend(&self.reading[first..]);
            }
            return ty;
        }
        let place = place.unwrap_or_else(|| {
            known.dicts.push((Ty::Str, Ty::Unknown));
            let ty = Ty::Dict(known.dicts.len() as u16 - 1);
            let text = tree.name(of.name).to_string();
            known.records.push(Record { name: of.name, text, ty, keys: vec![], is_read: true });
            known.records.len() - 1
        });
        known.records[place].is_read = true;
        let ty = known.records[place].ty;
        self.reading.push(ty);
        let outside = self.any_object.take();
        let mut keys: Vec<Key> = vec![];
        let also = tree.more_bases.iter().filter(|base| base.0 == u32::from(class)).map(|base| base.1);
        for base in of.base.into_iter().chain(also) {
            let above = match self.out.scope.get(base.sym) {
                Use::Class(above) if tree.classes[above as usize].like == Like::Dict => self.record(above),
                _ => {
                    let what = "a `TypedDict` with another kind of base is";
                    self.report(Diagnostic::unsupported(what, tree.name_span(base)));
                    continue;
                }
            };
            let above = self.out.known.record(above).map_or(vec![], |above| above.keys.clone());
            above.into_iter().for_each(|key| self.add_key(&mut keys, key));
        }
        for param in &tree.params[of.fields.range()] {
            let ty = param.ty.map_or(Ty::Unknown, |ty| self.annotation(ty, false));
            let (text, is_required) = (tree.name(param.name).to_string(), param.given != Given::Never);
            self.add_key(&mut keys, Key { name: param.name, text, ty, written: param.ty, is_required });
        }
        self.any_object = outside;
        let types: Vec<Ty> = keys.iter().map(|key| key.ty).collect();
        let mut value = if types.is_empty() { Ty::Str } else { self.union_of(&types) };
        self.reading.pop();
        let known = &mut self.out.known;
        let Ty::Dict(number) = ty else { unreachable!("it was made as one") };
        known.dicts[number as usize] = (Ty::Str, value);
        if self.inside_itself.contains(&ty) {
            // Whoever goes through all types stops at a union that is known to contain itself.
            let union = known.sure(value);
            if matches!(union, Ty::Union(_)) && !known.is_recursive(union) {
                let text = known.name(union);
                known.recursive.push(Recursive { sym: of.name.sym, ty: union, text, is_read: true });
            } else if known.goes_on_forever(ty) {
                value = Ty::Unknown;
                known.dicts[number as usize] = (Ty::Str, value);
                let what =
                    format!("a `TypedDict` that has nothing but itself inside, like `{}`, is", tree.name(of.name));
                self.report(Diagnostic::unsupported(&what, tree.name_span(of.name)));
            }
        }
        let known = &mut self.out.known;
        known.tuple_of(vec![Ty::Str, value]);
        known.records[place].keys = keys;
        ty
    }

    /// A key that a base has too keeps its place.
    fn add_key(&mut self, keys: &mut Vec<Key>, key: Key) {
        let Some(before) = keys.iter_mut().find(|before| before.name.sym == key.name.sym) else {
            return keys.push(key);
        };
        if before.ty != key.ty {
            let (one, other) = (self.a(before.ty), self.a(key.ty));
            let title = format!("`{}` is {one} in one class, and {other} in another", key.text);
            let problem = Diagnostic::new("E0304", title, self.tree.name_span(key.name), "");
            let there = self.tree.name_span(before.name);
            return self.report(problem.also(there, "the other one"));
        }
        *before = key;
    }

    /// Which `TypedDict` something written like `{"name": "Ada"}` is, if its place wants one.
    pub(crate) fn record_for(&self, items: List, wanted: Ty) -> Option<Ty> {
        let known = &self.out.known;
        if known.records.is_empty() {
            return None;
        }
        let sure = known.sure(wanted);
        if known.record(sure).is_some() {
            return Some(sure);
        }
        let all: Vec<Ty> = known.choices(sure).into_iter().filter(|&ty| known.record(ty).is_some()).collect();
        let entries = self.tree.items[items.range()].chunks(2);
        let given: Option<Vec<(&str, ExprId)>> =
            entries.map(|entry| Some((self.key_text(entry[0])?, entry[1]))).collect();
        let fits = |ty: &&Ty| {
            let keys = &known.record(**ty).expect("only those are left").keys;
            let can_be = |&(text, value): &(&str, ExprId)| {
                keys.iter().any(|key| key.text == text && key.written.is_none_or(|ty| self.can_be_literal(value, ty)))
            };
            given.as_ref().is_some_and(|given| {
                given.iter().all(can_be)
                    && keys.iter().all(|key| !key.is_required || given.iter().any(|one| one.0 == key.text))
            })
        };
        let is_only =
            all.len() == 1 && !known.choices(sure).iter().any(|&ty| ty != all[0] && matches!(ty, Ty::Dict(_)));
        all.iter().find(fits).or(all.first().filter(|_| is_only)).copied()
    }

    pub(crate) fn key_text(&self, id: ExprId) -> Option<&'t str> {
        let tree = self.tree;
        if let Expr::Str(text) = tree[id] { Some(&tree.texts[text as usize]) } else { None }
    }

    /// Gives a dictionary that is written out the type that its place wants. Returns the part
    /// that doesn't fit, and the type that it should have.
    pub(crate) fn adopt_record(&mut self, id: ExprId, items: List, wanted: Ty) -> Option<(ExprId, Ty)> {
        let tree = self.tree;
        // Its place says what is wanted.
        self.mixes.retain(|mix| mix.0 != id);
        let (mut given, mut has_all) = (vec![], self.is_part == Some(id));
        for entry in tree.items[items.range()].chunks(2) {
            if let Expr::Spread(inner) = tree[entry[0]] {
                if let Some(odd) = self.adopt(inner, wanted) {
                    return Some(odd);
                }
                has_all = true;
                continue;
            }
            let ty = self.item_of_record(wanted, entry[0]);
            // One mistake is enough: a key with a typo is also missing.
            has_all |= ty == Ty::Unknown;
            given.extend(self.key_text(entry[0]));
            self.check_part(wanted, entry[0], entry[1]);
            let key = self.key_text(entry[0]).and_then(|text| self.out.known.key(wanted, text));
            let because = key.map(|key| (tree.name_span(key.name), "declared here"));
            self.fit(entry[1], ty, because);
        }
        if !has_all {
            self.has_all_keys(id, wanted, &given);
        }
        self.out.types[id.index()] = wanted;
        None
    }

    /// The same for one that only has some of the keys, because it goes into another one.
    pub(crate) fn fit_part(&mut self, id: ExprId, record: Ty) {
        let outside = self.is_part.replace(id);
        self.fit(id, record, None);
        self.is_part = outside;
    }

    /// Looks for values that the type of a key rules out: `Literal["circle"]`.
    pub(crate) fn check_part(&mut self, record: Ty, key: ExprId, value: ExprId) {
        if self.tree.has_literals
            && let Some(text) = self.key_text(key)
            && let Some(written) = self.out.known.key(record, text).and_then(|key| key.written)
        {
            self.check_literals(value, written, "declared here");
        }
    }

    fn has_all_keys(&mut self, id: ExprId, record: Ty, given: &[&str]) {
        let of = self.out.known.record(record).expect("the caller asked");
        let missing: Vec<&Key> =
            of.keys.iter().filter(|key| key.is_required && !given.contains(&&key.text[..])).collect();
        let Some(first) = missing.first() else { return };
        let title = format!("a `{}` needs {}", of.text, all_names(&missing));
        let there = self.tree.name_span(first.name);
        let problem = Diagnostic::new("E0205", title, self.tree.span(id), "").also(there, "declared here");
        self.report(problem.help("`NotRequired[...]` is for keys that can be missing"));
    }

    /// The type of what belongs to a key that is written out.
    pub(crate) fn item_of_record(&mut self, record: Ty, key: ExprId) -> Ty {
        let Some((ty, is_required)) = self.written_key(record, key) else { return Ty::Unknown };
        if is_required {
            self.out.sure_keys.insert(key);
        }
        ty
    }

    /// The same without a promise that it is there, or a report.
    fn written_key(&mut self, record: Ty, key: ExprId) -> Option<(Ty, bool)> {
        let Some(text) = self.key_text(key) else {
            self.needs_text(record, key);
            return None;
        };
        let Some(found) = self.out.known.key(record, text) else {
            self.unknown_key(record, text, self.tree.span(key));
            return None;
        };
        Some((found.ty, found.is_required))
    }

    /// Whether a key can't be asked for, because only some of the types that a value can have know
    /// it.
    pub(crate) fn only_some_have(&mut self, object: ExprId, index: ExprId) -> bool {
        let ty = self.out.types[object.index()];
        let Some(text) = self.key_text(index) else { return false };
        let known = &self.out.known;
        let lacks = |ty: Ty| known.record(ty).is_some() && known.key(ty, text).is_none();
        let (without, with): (Vec<Ty>, Vec<Ty>) = known.choices(known.sure(ty)).into_iter().partition(|&ty| lacks(ty));
        let Some(&first) = without.first() else { return false };
        if with.is_empty() {
            self.unknown_key(first, text, self.tree.span(index));
            return true;
        }
        let names: Vec<String> = without.iter().map(|&ty| known.a(ty)).collect();
        let names = listed(&names.iter().map(String::as_str).collect::<Vec<_>>(), "or");
        let (value, key) = (self.source.snippet(self.tree.span(object)), self.source.snippet(self.tree.span(index)));
        let title = format!("`{value}` might be {names} here, without a key `{text}`");
        let problem = Diagnostic::new("E0206", title, self.tree.span(index), "");
        self.report(problem.help(format!("test it first, for example with `if {key} in {value}:`")));
        true
    }

    /// Whether all types that a value can have are a `TypedDict` that needs this key.
    pub(crate) fn all_have(&self, ty: Ty, index: ExprId) -> bool {
        let known = &self.out.known;
        let has = |ty: Ty| self.key_text(index).and_then(|text| known.key(ty, text)).is_some_and(|key| key.is_required);
        known.choices(ty).into_iter().all(has)
    }

    /// Makes sure that `whole[index] = value` works for each type that `whole` can have.
    pub(crate) fn fits_each(&mut self, whole: ExprId, index: ExprId, value: ExprId) {
        let [ty, found] = [whole, value].map(|id| self.out.types[id.index()]);
        for ty in self.out.known.choices(ty) {
            let item = match self.out.known.record(ty) {
                Some(_) => self.written_key(ty, index).map(|key| key.0),
                None => self.out.known.entry(ty).map(|entry| entry.1).or_else(|| self.out.known.item(ty)),
            };
            let Some(item) = item else { return };
            self.check_part(ty, index, value);
            if found != Ty::Unknown && !self.out.known.fits(found, item) {
                let title = format!("expected {}, found {}", self.a(item), self.a(found));
                let problem =
                    Diagnostic::new("E0201", title, self.tree.span(value), format!("this is {}", self.a(found)));
                let text = self.source.snippet(self.tree.span(whole));
                let why = format!("`{text}` can be {}", self.a(ty));
                return self.report(problem.also(self.tree.span(whole), why));
            }
        }
    }

    #[cold]
    fn needs_text(&mut self, record: Ty, key: ExprId) {
        let of = self.out.known.record(record).expect("the caller asked");
        let title = format!("only a key that is written out says what a `{}` has there", of.text);
        let problem = Diagnostic::new("E0205", title, self.tree.span(key), "");
        let problem = match &of.keys.iter().collect::<Vec<_>>()[..] {
            [] => problem,
            keys => problem.help(format!("it has {}", all_names(keys))),
        };
        self.report(problem);
    }

    /// Makes sure that `value["key"] = ...` says which key gets something.
    pub(crate) fn sets_known_key(&mut self, object: ExprId, index: ExprId) {
        let known = &self.out.known;
        let all = known.choices(self.out.types[object.index()]);
        if let Some(ty) = all.into_iter().find(|&ty| known.record(ty).is_some())
            && self.key_text(index).is_none()
            && !self.is_inside(object)
        {
            self.needs_text(ty, index);
        }
    }

    #[cold]
    fn unknown_key(&mut self, record: Ty, text: &str, span: Span) {
        let of = self.out.known.record(record).expect("the caller asked");
        let title = format!("a `{}` has no key `{text}`", of.text);
        let there = self.tree.name_span(of.name);
        let near = self.closest(text, of.keys.iter().map(|key| &key.text[..]));
        let written = self.source.snippet(span);
        let problem = Diagnostic::new("E0204", title, span, "").also(there, "defined here");
        self.report(match near {
            Some(near) => {
                let quote = if written.starts_with('\'') { "'" } else { "\"" };
                let quote = if written.starts_with(['\'', '"']) { quote } else { "" };
                problem.fix(format!("did you mean `{near}`?"), vec![(span, format!("{quote}{near}{quote}"))])
            }
            None => problem,
        });
    }

    /// `Movie(name="Alien", year=1979)`
    pub(crate) fn new_record(&mut self, id: ExprId, class: u16, args: &[Arg]) -> Ty {
        let (tree, ty) = (self.tree, self.record(class));
        let mut given: Vec<&str> = vec![];
        for arg in args {
            self.value(arg.value);
            let Some(name) = arg.name.filter(|name| name.sym != Sym::OTHERS) else {
                let what = "making a `TypedDict` from anything but names is";
                self.report(Diagnostic::unsupported(what, tree.span(arg.value)));
                return ty;
            };
            self.named_part(ty, name, arg.value, &mut given);
        }
        if given.iter().all(|text| self.out.known.key(ty, text).is_some()) {
            self.has_all_keys(id, ty, &given);
        }
        ty
    }

    /// `name=value` for something that has such a key.
    fn named_part<'n>(&mut self, record: Ty, name: Name, value: ExprId, given: &mut Vec<&'n str>)
    where
        't: 'n,
    {
        let tree: &'t typhon_syntax::Tree = self.tree;
        let (text, span) = (tree.name(name), tree.name_span(name));
        if given.contains(&text) {
            self.report(Diagnostic::new("E0205", format!("`{text}` is given twice"), span, ""));
        } else if let Some(key) = self.out.known.key(record, text) {
            let (ty, there, written) = (key.ty, tree.name_span(key.name), key.written);
            if let Some(written) = written.filter(|_| tree.has_literals) {
                self.check_literals(value, written, "declared here");
            }
            self.fit(value, ty, Some((there, "declared here")));
        } else {
            self.unknown_key(record, text, span);
        }
        given.push(text);
    }

    /// What a method gives that takes a key, or changes several of them. The others do the same
    /// for every dictionary.
    pub(crate) fn record_method(&mut self, id: ExprId, method: DictMethod, record: Ty, args: &[Arg]) -> Option<Ty> {
        match (method, args) {
            (DictMethod::Get, [key, ..]) if self.key_text(key.value).is_none() => None,
            (DictMethod::Get | DictMethod::Pop | DictMethod::SetDefault, [key, default @ ..])
                if default.len() < 2 && args.iter().all(|arg| arg.name.is_none()) =>
            {
                self.value(key.value);
                let ty = self.item_of_record(record, key.value);
                let is_required = self.out.sure_keys.contains(&key.value);
                if method == DictMethod::Pop && is_required {
                    self.stays(record, key.value);
                }
                let Some(default) = default.first().map(|arg| arg.value) else {
                    return Some(match method {
                        DictMethod::Get if !is_required && ty != Ty::Unknown => self.out.known.maybe(ty),
                        DictMethod::SetDefault => {
                            self.fit_default(id, ty);
                            ty
                        }
                        _ => ty,
                    });
                };
                let found = self.value(default);
                if ty == Ty::Unknown {
                    return Some(ty);
                }
                if method == DictMethod::SetDefault {
                    self.check_part(record, key.value, default);
                    self.fit(default, ty, None);
                    return Some(ty);
                }
                if self.is_display(default) || self.out.known.fits(found, ty) || found == Ty::Unknown {
                    self.fit(default, ty, None);
                    return Some(ty);
                }
                let either = self.union_of(&[ty, found]);
                self.fit(default, either, None);
                Some(either)
            }
            (DictMethod::Update, _) => {
                let mut given = vec![];
                for (place, arg) in args.iter().enumerate() {
                    let Some(name) = arg.name else {
                        let found = self.value(arg.value);
                        if place > 0 {
                            return None;
                        }
                        if matches!(self.tree[arg.value], Expr::Dict(_)) || found == record {
                            self.fit_part(arg.value, record);
                        } else if found != Ty::Unknown {
                            let what = format!("`update` of a `TypedDict` with {} is", self.a(found));
                            self.report(Diagnostic::unsupported(&what, self.tree.span(arg.value)));
                        }
                        continue;
                    };
                    if name.sym == Sym::OTHERS {
                        self.report(Diagnostic::unsupported("`**` for `update` is", self.tree.span(arg.value)));
                        continue;
                    }
                    self.value(arg.value);
                    self.named_part(record, name, arg.value, &mut given);
                }
                Some(Ty::None)
            }
            (DictMethod::Clear | DictMethod::PopItem, _) => {
                let of = self.out.known.record(record).expect("the caller asked");
                let needed: Vec<&Key> = of.keys.iter().filter(|key| key.is_required).collect();
                if !needed.is_empty() {
                    let name = DictMethod::ALL[method as usize].0;
                    let title = format!("`{name}` takes away {}, which every `{}` needs", all_names(&needed), of.text);
                    self.report(Diagnostic::new("E0203", title, self.tree.span(id), ""));
                }
                None
            }
            _ => None,
        }
    }

    /// Reports taking away a key that has to be there.
    #[cold]
    fn stays(&mut self, record: Ty, key: ExprId) {
        let of = self.out.known.record(record).expect("the caller asked");
        let found = self.key_text(key).and_then(|text| self.out.known.key(record, text)).expect("it is known");
        let title = format!("every `{}` has `{}`, so it can't be taken away", of.text, found.text);
        let there = self.tree.name_span(found.name);
        let problem = Diagnostic::new("E0203", title, self.tree.span(key), "").also(there, "declared here");
        self.report(problem.help("`NotRequired[...]` is for keys that can be missing"));
    }

    /// `del value["key"]` only works for those that can be missing.
    pub(crate) fn is_never_missing(&mut self, place: ExprId) {
        let Expr::Item { object, index } = self.tree[place] else { return };
        let Some(text) = self.key_text(index) else { return };
        let known = &self.out.known;
        let needs = |ty: &Ty| known.key(*ty, text).is_some_and(|key| key.is_required);
        if let Some(ty) = known.choices(self.out.types[object.index()]).into_iter().find(needs) {
            self.stays(ty, index);
        }
    }

    /// `isinstance(value, Movie)` is a `TypeError`.
    pub(crate) fn asks_for_record(&mut self, id: ExprId) {
        let tree = self.tree;
        if let Expr::Tuple(classes) = tree[id] {
            return tree.items[classes.range()].iter().for_each(|&class| self.asks_for_record(class));
        }
        if let Ty::Type(class) = self.out.types[id.index()]
            && tree.classes[class as usize].like == Like::Dict
        {
            let title = "`isinstance` can't ask for a `TypedDict`, which is only a dictionary";
            self.report(Diagnostic::new("E0205", title, tree.span(id), "").help("ask for `dict`"));
        }
    }
}

/// `name`, `year` and `rating`
fn all_names(keys: &[&Key]) -> String {
    let names: Vec<String> = keys.iter().map(|key| format!("`{}`", key.text)).collect();
    listed(&names.iter().map(String::as_str).collect::<Vec<_>>(), "and")
}

//! What `Sequence[int]` and the like are, where that is only one kind of value.
//!
//! A parameter with such a type takes several kinds, as long as its function only looks at what
//! is inside, see `views.rs`. Everywhere else, Python would tell a list from a tuple: that goes
//! for the type of an attribute or of a result, and for a parameter that somebody keeps, returns
//! or prints. So this looks at what the program gives to each of these places. That is a list if
//! nothing else comes up, and a union of all of them if several do.

use crate::views::View;
use crate::walk::Checker;
use crate::{Kind, Ty};
use typhon_base::Span;
use typhon_syntax::{BinaryOp, Expr, ExprId, Function, List, Name, Param, Sym};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Form {
    List,
    /// A tuple of any length.
    Row,
    Set,
    Dict,
    Text,
}

/// All that one of these places can hold.
#[derive(Clone, PartialEq, Eq, Default)]
pub(crate) struct Forms {
    /// These exist for items of any type.
    plain: Vec<Form>,
    /// Everything else, such as the objects of a class with `Sequence[int]` as its base, and what
    /// a loop over them gives, if that is known.
    others: Vec<(Ty, Option<Ty>)>,
}

impl Forms {
    pub(crate) fn has(&self, form: Form) -> bool {
        self.plain.contains(&form)
    }

    /// Returns whether that changed something.
    fn add(&mut self, more: &Forms) -> bool {
        let before = (self.plain.len(), self.others.len());
        let mut knows_more = false;
        for &form in &more.plain {
            if !self.plain.contains(&form) {
                self.plain.push(form);
            }
        }
        for &(ty, item) in &more.others {
            match self.others.iter_mut().find(|other| other.0 == ty) {
                Some((_, known)) if known.is_none() && item.is_some() => (*known, knows_more) = (item, true),
                Some(_) => {}
                None => self.others.push((ty, item)),
            }
        }
        knows_more || before != (self.plain.len(), self.others.len())
    }
}

impl From<Form> for Forms {
    fn from(form: Form) -> Forms {
        Forms { plain: vec![form], others: vec![] }
    }
}

/// What the calls in the program give to a parameter.
#[derive(Default)]
pub(crate) struct Taken {
    forms: Forms,
    /// What has to become a list on the way.
    others: Vec<Option<Form>>,
    /// Those of them that could be objects that give their items one by one.
    generators: Vec<ExprId>,
    /// The parameters that are passed on, by where their types are.
    from: Vec<u32>,
    /// Whether one of these is only one of several values that it can be.
    is_mixed: bool,
}

/// The same for all calls that can reach a parameter, also through others.
struct Given {
    /// Where its type is, and those of the same parameter in the methods that go with it.
    places: Vec<u32>,
    forms: Forms,
    others: Vec<Option<Form>>,
    generators: Vec<ExprId>,
    is_mixed: bool,
}

impl Checker<'_, '_> {
    pub(crate) fn form_of(&self, ty: Ty) -> Option<Form> {
        let ty = self.out.known.sure(ty);
        match (ty, self.out.known.kind(ty)) {
            (Ty::Tuple(_), _) | (_, Some(Kind::Tuple)) => Some(Form::Row),
            (_, Some(Kind::List)) => Some(Form::List),
            (_, Some(Kind::Set)) => Some(Form::Set),
            _ => None,
        }
    }

    /// The same for the default of a parameter, which is a variable next to its function.
    fn form_of_default(&self, value: ExprId) -> Option<Form> {
        let tree = self.tree;
        let shared = match tree[value] {
            Expr::Name(name) => tree.shared.iter().find(|shared| shared.target.sym == name),
            _ => None,
        };
        match shared {
            _ if matches!(tree[value], Expr::NoneValue) => None,
            Some(shared) if shared.is_tuple => Some(Form::Row),
            Some(shared) => self.form_of(self.out.types[shared.value.index()]),
            None => self.form_of(self.out.types[value.index()]),
        }
    }

    /// The name of the type if it is written there, and takes both of these in Python.
    #[cold]
    pub(crate) fn two_forms(&self, declared: Span, found: Ty, wanted: Ty) -> Option<&'static str> {
        let (found, wanted) = (self.form_of(found)?, self.form_of(wanted)?);
        let text = self.source.snippet(declared);
        let is_written = |name: &&str| text.contains(&format!("{name}["));
        let has_set = found == Form::Set || wanted == Form::Set;
        let names: &[&str] =
            if has_set { &["Iterable", "Collection"] } else { &["Sequence", "Iterable", "Collection"] };
        let is_own = !self.source.is_built_in(declared);
        names.iter().copied().find(is_written).filter(|_| is_own && found != wanted)
    }

    /// What a place with this type has to be able to hold for a value to fit, if Python takes it.
    /// `usual` is what the place is if nothing else gets there. Unless `is_known`, that only says
    /// which kind of container it is.
    fn forms_for(&self, name: Sym, usual: Ty, is_known: bool, found: Ty) -> Option<Forms> {
        let known = &self.out.known;
        let is_any = matches!(name, Sym::ITERABLE | Sym::COLLECTION);
        let is_view = is_any || name == Sym::SEQUENCE;
        let mut all = Forms::default();
        for ty in known.alternatives(known.sure(found)) {
            let form = match (ty, known.kind(ty)) {
                (Ty::Str, _) => (is_view && (!is_known || known.item(usual) == Some(ty))).then_some(Form::Text)?,
                (Ty::Tuple(_), _) | (_, Some(Kind::Tuple)) => is_view.then_some(Form::Row)?,
                (_, Some(Kind::List)) => (is_view || name == Sym::MUTABLE_SEQUENCE).then_some(Form::List)?,
                (_, Some(Kind::Set)) => {
                    let is_set = matches!(name, Sym::MUTABLE_SET | Sym::ABSTRACT_SET);
                    (is_any || is_set).then_some(Form::Set)?
                }
                (_, Some(Kind::Dict)) if matches!(name, Sym::MAPPING | Sym::MUTABLE_MAPPING) => Form::Dict,
                _ => {
                    let object = self.object_for_place(name, usual, is_known, ty)?;
                    all.others.push((object, self.item_by_type(object).filter(|&item| item != Ty::Unknown)));
                    continue;
                }
            };
            all.add(&form.into());
        }
        Some(all)
    }

    /// The same for something that isn't one of the usual containers.
    fn object_for_place(&self, name: Sym, usual: Ty, is_known: bool, ty: Ty) -> Option<Ty> {
        let known = &self.out.known;
        let tree = self.tree;
        let is_item = |item: Option<Ty>| !is_known || item.is_some() && item == known.item(usual);
        let is_any = matches!(name, Sym::ITERABLE | Sym::COLLECTION);
        let Ty::Class(class) = ty else {
            let is_right = match known.kind(ty)? {
                Kind::Bytes => is_any || name == Sym::SEQUENCE,
                Kind::ByteArray => is_any || matches!(name, Sym::SEQUENCE | Sym::MUTABLE_SEQUENCE),
                Kind::Dict => is_any,
                _ => false,
            };
            return (is_right && is_item(known.item(ty))).then_some(ty);
        };
        // A class with `Sequence[int]` as its base, or something that is one too.
        let text = tree.symbols.name(name).trim_start_matches("typing.").trim_start_matches("Abstract");
        let is_base = |&above: &u16| {
            let name = tree.classes[above as usize].name;
            tree.name(name) == text && self.source.module("builtins.abstract") == Some(self.source.file_of(name.at))
        };
        if let Some(above) = known.above(class).find(is_base) {
            let types = self.types_given_to(above);
            let is_same = match known.entry(usual) {
                Some((key, value)) => !is_known || types == [key, value],
                None => is_item(types.first().copied()),
            };
            return is_same.then_some(Ty::Class(above));
        }
        let has = |name: Sym| known.special(ty, name).is_some();
        let is_library = self.source.is_built_in(tree.name_span(tree.classes[class as usize].name));
        let is_mapping = self.entry_by_keys(ty).is_some();
        let is_like = match name {
            Sym::ITERABLE => has(Sym::ITER),
            Sym::COLLECTION => has(Sym::ITER) && has(Sym::LEN) && has(Sym::CONTAINS),
            Sym::SEQUENCE | Sym::MUTABLE_SEQUENCE => {
                let can_change = name == Sym::SEQUENCE || has(Sym::DELETE_ITEM);
                is_library && has(Sym::GET_ITEM) && has(Sym::LEN) && !is_mapping && can_change
            }
            Sym::MAPPING | Sym::MUTABLE_MAPPING => {
                let can_change = name == Sym::MAPPING || has(Sym::DELETE_ITEM);
                let is_same = !is_known || self.entry_by_keys(ty) == known.entry(usual);
                return (is_library && is_mapping && can_change && is_same).then_some(ty);
            }
            Sym::ABSTRACT_SET | Sym::MUTABLE_SET => {
                let can_change = name == Sym::ABSTRACT_SET || has(Sym::CHANGE_AND);
                is_library && has(Sym::ITER) && has(Sym::AND) && can_change
            }
            _ => false,
        };
        (is_like && is_item(self.item_by_type(ty))).then_some(ty)
    }

    /// Notes what a call gives to a parameter that takes several kinds of values.
    pub(crate) fn note_given_form(&mut self, param: &Param, value: ExprId, wanted: Ty) {
        let tree = self.tree;
        let Some(ty) = param.ty.filter(|&ty| self.clues.is_none() && !self.source.is_built_in(tree.span(ty))) else {
            return;
        };
        let Some((part, _)) = self.written_view(ty) else { return };
        let found = self.out.types[value.index()];
        let mut from = vec![];
        self.passed_on(value, &mut from);
        let form = self.form_of(found);
        let kept = self.object_if_kept(value, found);
        let forms = match tree[part] {
            Expr::Item { object, .. } if let Expr::Name(name) = tree[object] => {
                kept.and_then(|kept| self.forms_for(name, self.out.known.sure(wanted), true, kept))
            }
            _ => None,
        };
        // A list with items of a class below only is like the one that is wanted.
        let item = |ty: Ty| self.out.known.item(self.out.known.sure(ty));
        let is_like = item(found) == item(wanted)
            || !matches!(form, Some(Form::List | Form::Set))
            || !self.out.known.is_complete(found);
        let taken = self.taken.entry(tree.span(part).lo).or_default();
        match form {
            _ if !from.is_empty() => {
                taken.is_mixed |= !matches!(tree[value], Expr::Name(_));
                taken.from.extend(from);
            }
            _ if matches!(found, Ty::None | Ty::Unknown) => {}
            _ if let Some(forms) = forms.filter(|_| is_like) => _ = taken.forms.add(&forms),
            _ => {
                taken.others.push(form);
                taken.generators.extend(matches!(found, Ty::Each(_)).then_some(value));
            }
        }
        // What is inside of it has one type.
        if found != wanted {
            self.learn_form(ty, found);
        }
    }

    /// An object that can't become a list or a dictionary on its way goes to a parameter that its
    /// function only looks at. Returns whether the parameter can hold it from the next look on.
    pub(crate) fn holds_object(&mut self, param: &Param, wanted: Ty, found: Ty) -> bool {
        let Some((part, _)) = param.ty.and_then(|ty| self.written_view(ty)) else { return false };
        let Expr::Item { object, .. } = self.tree[part] else { return false };
        let (Expr::Name(name), None) = (self.tree[object], &self.clues) else { return false };
        let is_open = !self.source.is_built_in(self.tree.span(part));
        let forms = self.forms_for(name, self.out.known.sure(wanted), true, found).filter(|_| is_open);
        forms.inspect(|forms| self.add_forms(self.tree.span(part).lo, forms)).is_some()
    }

    /// A call can mean any of the methods that replace each other, so they take the same.
    pub(crate) fn share_forms(&mut self) {
        if self.lessons.forms.is_empty() || self.clues.is_some() {
            return;
        }
        let tree = self.tree;
        // The type of a parameter, or of the result after all of them.
        let place = |function: &Function, index: usize| {
            let params = tree.params(function);
            let ty = if index == params.len() { function.returns } else { params.get(index)?.ty };
            ty.map(|ty| tree.span(tree.unless_none(ty)).lo)
        };
        for (number, function) in tree.functions.iter().enumerate().filter(|(_, function)| function.class.is_some()) {
            for index in 0..=tree.params(function).len() {
                let forms = place(function, index).and_then(|place| self.lessons.forms.get(&place));
                let Some(forms) = forms.cloned() else { continue };
                for other in self.all_like(number as u32, function) {
                    if let Some(place) = place(self.code_of(other), index) {
                        self.add_forms(place, &forms);
                    }
                }
            }
        }
    }

    /// The parameters like this that a value can be.
    fn passed_on(&self, value: ExprId, from: &mut Vec<u32>) {
        match self.tree[value] {
            Expr::Name(name) => {
                let ty = self.written_for(name).filter(|ty| self.views.contains_key(ty));
                from.extend(ty.and_then(|ty| self.written_view(ty)).map(|(part, _)| self.tree.span(part).lo));
            }
            Expr::IfElse { then, other, .. } => [then, other].iter().for_each(|&side| self.passed_on(side, from)),
            Expr::And(items) | Expr::Or(items) => {
                self.tree.items[items.range()].iter().for_each(|&item| self.passed_on(item, from));
            }
            _ => {}
        }
    }

    /// Whether nobody has decided yet what the parameter is that a value can be.
    pub(crate) fn is_open_view(&self, value: ExprId) -> bool {
        let mut from = vec![];
        self.passed_on(value, &mut from);
        !from.is_empty()
    }

    /// Decides what a parameter is that its function doesn't only look at. Returns whether that
    /// worked, and then there is another look at everything. All methods that a call can mean get
    /// the same.
    pub(crate) fn decide_form(&mut self, number: u32, function: &Function, param: Name) -> bool {
        let Some(given) = self.forms_given(number, function, param) else { return false };
        if !given.others.is_empty() {
            given.generators.into_iter().for_each(|value| self.keep_later(value));
            return false;
        }
        for place in given.places {
            self.add_forms(place, &given.forms);
        }
        true
    }

    /// Notes what such a place has to hold. The next look knows that.
    fn add_forms(&mut self, place: u32, forms: &Forms) {
        let is_first = !self.lessons.forms.contains_key(&place);
        self.lessons.is_new |= self.lessons.forms.entry(place).or_default().add(forms) || is_first;
    }

    /// Whether everything that a parameter gets is a list, or a tuple, if only its look matters.
    pub(crate) fn form_given(&self, number: u32, function: &Function, param: Name) -> Option<Form> {
        let given = self.forms_given(number, function, param).filter(|given| !given.is_mixed)?;
        let others = given.forms.others.iter().map(|_| None);
        let mut all = given.forms.plain.into_iter().map(Some).chain(others).chain(given.others);
        let form = all.next().unwrap_or(Some(Form::List));
        form.filter(|_| all.all(|other| other == form))
    }

    fn forms_given(&self, number: u32, function: &Function, param: Name) -> Option<Given> {
        let tree = self.tree;
        if self.clues.is_some() {
            return None;
        }
        let index = tree.params(function).iter().position(|other| other.name == param).expect("it is one of them");
        let (mut forms, mut places) = (Forms::default(), vec![]);
        for other in self.all_like(number, function) {
            let param = tree.params(self.code_of(other)).get(index)?;
            match param.ty.and_then(|ty| self.written_view(ty)) {
                Some((part, _)) if !self.source.is_built_in(tree.span(part)) => {
                    if let Some(form) = param.default.and_then(|value| self.form_of_default(value)) {
                        forms.add(&form.into());
                    }
                    places.push(tree.span(part).lo);
                }
                None if let Some(form) = self.form_of(self.out.signatures[other as usize].params[index]) => {
                    forms.add(&form.into());
                }
                _ => return None,
            }
        }
        let (mut others, mut generators, mut is_mixed) = (vec![], vec![], false);
        let (mut all, mut next) = (places.clone(), 0);
        while let Some(taken) = all.get(next).map(|place| self.taken.get(place)) {
            next += 1;
            let Some(taken) = taken else { continue };
            forms.add(&taken.forms);
            others.extend(&taken.others);
            generators.extend(&taken.generators);
            is_mixed |= taken.is_mixed;
            for &from in &taken.from {
                if !all.contains(&from) {
                    all.push(from);
                }
            }
        }
        Some(Given { places, forms, others, generators, is_mixed })
    }

    /// A function, together with the methods that replace it or that it replaces.
    fn all_like(&self, number: u32, function: &Function) -> Vec<u32> {
        let name = function.name.sym;
        let Some(class) = function.class.filter(|_| name != Sym::DUNDER_INIT) else { return vec![number] };
        let known = &self.out.known;
        let method = |class: u16| known.classes[class as usize].method(name);
        let first = known.above(class as u16).filter(|&above| method(above).is_some()).last();
        let mut all = vec![number];
        for function in known.family(first.unwrap_or(class as u16)).filter_map(method) {
            if !all.contains(&function) {
                all.push(function);
            }
        }
        all
    }

    /// What such a place is if nobody gives it anything else.
    pub(crate) fn usual_type(&mut self, name: Sym, index: ExprId) -> Ty {
        match (name, self.tree[index]) {
            (Sym::MAPPING | Sym::MUTABLE_MAPPING, Expr::Tuple(List { start, len: 2 })) => {
                let (key, value) = (self.tree.items[start as usize], self.tree.items[start as usize + 1]);
                let key_type = self.annotation(key, false);
                self.need_key(key, key_type);
                let value = self.annotation(value, false);
                self.out.known.dict_of(key_type, value)
            }
            (Sym::MUTABLE_SET | Sym::ABSTRACT_SET, _) => {
                let item = self.annotation(index, false);
                self.need_key(index, item);
                self.out.known.set_of(item)
            }
            _ => {
                let item = self.annotation(index, false);
                self.out.known.list_of(item)
            }
        }
    }

    /// The type of such a place, if it is known what gets there. `usual` is what it is otherwise.
    pub(crate) fn formed(&mut self, id: ExprId, index: ExprId, usual: Ty) -> Ty {
        let (Some(forms), Some(item)) = (self.lessons.forms.get(&self.tree.span(id).lo), self.out.known.item(usual))
        else {
            return usual;
        };
        let forms = forms.clone();
        let mut all = vec![];
        for form in forms.plain {
            all.push(match form {
                Form::List => self.out.known.list_of(item),
                Form::Row => self.out.known.row_of(item),
                Form::Set => {
                    self.need_key(index, item);
                    self.out.known.set_of(item)
                }
                Form::Dict => usual,
                Form::Text if item != Ty::Str => continue,
                Form::Text => Ty::Str,
            });
        }
        let known = &self.out.known;
        // There is one such place for every type that a type parameter stands for.
        let is_for_item = |&(ty, noted): &(Ty, Option<Ty>)| match ty {
            _ if self.given.is_empty() => true,
            Ty::Class(class) => match (self.types_given_to(class), known.entry(usual), noted) {
                (&[key, value], Some(entry), _) => (key, value) == entry,
                (_, None, Some(noted)) => noted == item,
                (&[of], ..) => of == item,
                (types, ..) => types.is_empty(),
            },
            _ => known.item(ty) == Some(item),
        };
        all.extend(forms.others.iter().filter(|other| is_for_item(other)).map(|other| other.0));
        if all.is_empty() { usual } else { self.union_of(&all) }
    }

    /// Something that isn't a list goes to a place whose type is written like this. So that is
    /// what the place is for, unless something else said so already.
    #[cold]
    pub(crate) fn learn_form(&mut self, ty: ExprId, found: Ty) {
        let (tree, found) = (self.tree, self.out.known.sure(found));
        let (object, index) = match tree[ty] {
            Expr::Binary(BinaryOp::Or, left, right) => {
                // Those that don't take it have nothing to learn.
                self.learn_form(left, found);
                return self.learn_form(right, found);
            }
            Expr::Item { object, index } => (object, index),
            _ => return,
        };
        let Expr::Name(name) = tree[object] else { return };
        let place = tree.span(ty).lo;
        if (name.concrete().is_some() || View::named(name).is_some_and(|view| view != View::Once))
            && !self.views.contains_key(&ty)
            // Nobody has looked at the function itself yet, if it has type parameters.
            && (!self.taken.contains_key(&place) || self.lessons.forms.contains_key(&place))
            && self.clues.is_none()
            && !self.source.is_built_in(tree.span(ty))
        {
            let before = self.problems.len();
            let usual = self.usual_type(name, index);
            // Outside of a function, nobody knows its type parameters.
            let is_known = self.problems.len() == before;
            self.problems.truncate(before);
            let forms = self.forms_for(name, usual, is_known, found);
            let usual = match self.out.known.kind(usual) {
                Some(Kind::Set) => Form::Set,
                Some(Kind::Dict) => Form::Dict,
                _ => Form::List,
            };
            // Nothing has to be said about a place that only holds what it usually does.
            let is_usual = |forms: &Forms| *forms == Forms::from(usual);
            let has_some = self.lessons.forms.contains_key(&place);
            if let Some(forms) = forms.filter(|forms| has_some || !is_usual(forms)) {
                self.add_forms(place, &forms);
            }
        }
        let known = &self.out.known;
        match (known.parts(found).map(<[Ty]>::to_vec), known.entry(found), tree[index]) {
            // `tuple[int, str]`, and `Sequence[int]` for something written out
            (Some(parts), _, Expr::Tuple(List { start, len })) if parts.len() == len as usize => {
                let types = start as usize..(start + len) as usize;
                parts.iter().zip(types).for_each(|(&part, at)| self.learn_form(tree.items[at], part));
            }
            (Some(parts), _, _) => parts.iter().for_each(|&part| self.learn_form(index, part)),
            (_, Some((key, value)), Expr::Tuple(List { start, len: 2 })) => {
                self.learn_form(tree.items[start as usize], key);
                self.learn_form(tree.items[start as usize + 1], value);
            }
            _ => {
                let index = if let Expr::Spread(item) = tree[index] { item } else { index };
                if let Some(item) = known.item(found) {
                    self.learn_form(index, item);
                }
            }
        }
    }
}

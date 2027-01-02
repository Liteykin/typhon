//! Methods with special names, which operators and built-in functions stand for.

use crate::walk::Checker;
use crate::{Checked, Kind, Plain, Ty, Types};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{
    Act, Arg, BinaryOp, Builtin, CompareOp, Expr, ExprId, Function, Given, Item, MethodKind, Name, Param, Side, Sym,
};

/// An operator that calls a method of a class.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Special {
    /// The class of the object, as far as the checker knows it, and the name of the method.
    pub class: u16,
    pub name: Sym,
    /// Whether the object is on the right side.
    pub is_swapped: bool,
    /// Whether the answer is turned around, such as for `not in`.
    pub is_not: bool,
    /// What the method of the other side is, if the first one returns `NotImplemented`.
    pub other: Option<(u16, Sym)>,
    /// Whether only some of the objects on both sides have this method. The others are equal if
    /// Python's own way to compare them says so.
    pub is_partial: bool,
    /// Whether the classes of both objects decide which side is asked first.
    pub can_turn: bool,
}

impl Special {
    pub fn new(class: u16, name: Sym) -> Special {
        Special { class, name, is_swapped: false, is_not: false, other: None, is_partial: false, can_turn: false }
    }
}

/// What a special method belongs to, because an expression can be part of several things.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Place {
    /// The expression itself is the operation.
    Whole(ExprId),
    /// A comparison, by its right side.
    Compared(ExprId),
    /// `place op= value`, by the value.
    Changed(ExprId),
    /// The place of `object[index] = value` or `del object[index]`.
    Stored(ExprId),
}

impl Types {
    /// The method behind a special name, for a class and what is below it.
    pub fn special(&self, ty: Ty, name: Sym) -> Option<(u16, u32)> {
        let Ty::Class(class) = self.sure(ty) else { return None };
        self.classes[class as usize].method(name).map(|function| (class, function))
    }

    /// Whether a class or one below it has a method.
    pub fn any_special(&self, ty: Ty, name: Sym) -> bool {
        let Ty::Class(class) = self.sure(ty) else { return false };
        self.family(class).any(|c| self.classes[c as usize].method(name).is_some())
    }

    /// Whether the class on the right side of an operator is asked before the one on the left.
    pub fn goes_first(&self, right: u16, left: u16, name: Sym) -> bool {
        let method = |class: u16| self.classes[class as usize].method(name);
        right != left && method(right).is_some() && method(right) != method(left) && self.is_below(right, left)
    }

    /// The method that makes text of an object, if its class has one.
    pub fn text_method(&self, class: u16, is_repr: bool) -> Option<u32> {
        let class = &self.classes[class as usize];
        class.method(Sym::STR).filter(|_| !is_repr).or_else(|| class.method(Sym::REPR))
    }

    /// The method that says whether an object counts as true.
    pub fn truth_method(&self, class: u16) -> Option<Sym> {
        [Sym::BOOL, Sym::LEN].into_iter().find(|&name| self.classes[class as usize].method(name).is_some())
    }
}

impl Checked {
    /// The method behind `object[index]`, which an `@overload` can choose.
    pub fn get_item(&self, index: ExprId) -> Sym {
        self.item_method(index, Sym::GET_ITEM)
    }

    /// The same for `__setitem__` and `__delitem__` too.
    pub fn item_method(&self, index: ExprId, name: Sym) -> Sym {
        self.item_versions.get(&(index, name)).copied().unwrap_or(name)
    }

    /// The method behind an operator, if it stands for one.
    pub fn special(&self, place: Place) -> Option<Special> {
        if self.specials.is_empty() { None } else { self.specials.get(&place).copied() }
    }
}

impl Checker<'_, '_> {
    /// Checks how a method with a special name is defined.
    pub(crate) fn special_method(&mut self, name: Name, function: u32) {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let (text, span) = (tree.name(name), tree.name_span(name));
        let name = match code.generic.map(|generic| tree.generics[generic as usize].item) {
            _ if code.remarks.is_version => self.name_of_first(function),
            // One for other types than the first has a name of its own.
            Some(Item::Function(first)) if first != function => tree.functions[first as usize].name.sym,
            _ => name.sym,
        };
        let params = &tree.params(code)[(code.kind != MethodKind::Static) as usize..];
        if name == Sym::DUNDER_INIT {
            return;
        }
        if matches!(name, Sym::INIT_SUBCLASS | Sym::CLASS_GETITEM) {
            return self.class_special(name, &tree.params(code)[1..], (text, span));
        }
        if name == Sym::NEW {
            return self.new_method(function);
        }
        if name == Sym::REPLACED {
            return;
        }
        let Some((count, returns)) = shape_of(name) else {
            // The library has the attributes of exceptions as properties.
            if self.source.is_built_in(span) {
                return;
            }
            return self.report(Diagnostic::unsupported(&format!("defining `{text}` is"), span));
        };
        if code.kind != MethodKind::Object {
            let title = format!("`{text}` has to be a method of the object");
            return self.report(Diagnostic::new("E0304", title, span, ""));
        }
        let least = params.iter().filter(|p| p.default.is_none()).count();
        if count.is_some_and(|count| least > count || params.len() < count) {
            let title = format!(
                "`{text}` takes {} besides `self`",
                match count {
                    Some(0) => "nothing",
                    Some(1) => "one value",
                    _ => "two values",
                }
            );
            return self.report(Diagnostic::new("E0205", title, span, ""));
        }
        if matches!(name, Sym::EXIT | Sym::ASYNC_EXIT) {
            return self.exit_method(function);
        }
        if crate::hooks::takes_name(name) {
            self.takes_a_name(function);
        }
        let found = self.out.signatures[function as usize].returns;
        let returns = match name {
            Sym::BYTES => Some(self.out.known.bytes()),
            Sym::BUFFER => self.out.known.view.map(Ty::Class),
            _ => returns,
        };
        if let (Some(wanted), Some(found)) = (returns, found.filter(|&ty| ty != Ty::Unknown))
            && wanted != found
        {
            let title = format!("`{text}` has to return {}", self.a(wanted));
            let at = code.returns.map_or(span, |ty| tree.span(ty));
            self.report(Diagnostic::new("E0201", title, at, format!("this is {}", self.a(found))));
        }
    }

    /// `__getattr__` and its like get the name of an attribute.
    fn takes_a_name(&mut self, function: u32) {
        let ty = self.out.signatures[function as usize].params[1];
        let code = &self.tree.functions[function as usize];
        let (param, known) = (&self.tree.params(code)[1], &self.out.known);
        if ty == Ty::Unknown || param.takes_many() || known.anything(ty).is_some() || known.fits(Ty::Str, ty) {
            return;
        }
        let title = format!("`{}` gets the name of an attribute, a `str`", self.tree.name(code.name));
        let at = param.ty.map_or(self.tree.name_span(param.name), |ty| self.tree.span(ty));
        self.report(Diagnostic::new("E0201", title, at, format!("this is {}", self.a(ty))));
        self.out.signatures[function as usize].params[1] = Ty::Str;
    }

    /// Python gives `__init_subclass__` only named options, and `__class_getitem__` one value.
    fn class_special(&mut self, name: Sym, params: &[Param], (text, span): (&str, Span)) {
        let is_open = |param: &&Param| param.default.is_none() && !matches!(param.given, Given::Rest | Given::Others);
        let is_right = match name {
            Sym::CLASS_GETITEM => params.iter().filter(is_open).count() == 1,
            _ => !params.iter().any(|param| is_open(&param) && param.given == Given::ByPlace),
        };
        if !is_right {
            let what = if name == Sym::CLASS_GETITEM { "one value" } else { "only named options" };
            self.report(Diagnostic::new("E0205", format!("`{text}` takes {what} besides `cls`"), span, ""));
        }
    }

    /// `__exit__` has to take every exception, and only says whether it dealt with one.
    fn exit_method(&mut self, function: u32) {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let signature = &self.out.signatures[function as usize];
        let (error, returns) = (signature.params[1], signature.returns);
        let returns = returns.map(|ty| self.awaited_result(ty).unwrap_or(ty));
        let any = self.out.known.maybe(Ty::Class(Types::EXCEPTION));
        if error != any && error != Ty::Unknown {
            let param = &tree.params(code)[1];
            let title = format!("`{}` gets every exception, and `None` if there isn't one", tree.name(code.name));
            let at = param.ty.map_or(tree.name_span(param.name), |ty| tree.span(ty));
            let problem = Diagnostic::new("E0201", title, at, format!("this is {}", self.a(error)));
            self.report(problem.safe_fix("take all of them", vec![(at, "BaseException | None".into())]));
        }
        let maybe = self.out.known.maybe(Ty::Bool);
        if let Some(found) = returns.filter(|&ty| ![Ty::None, Ty::Bool, Ty::Unknown, maybe].contains(&ty)) {
            let title = format!("`{}` has to return a bool or nothing", tree.name(code.name));
            let at = code.returns.map_or(tree.name_span(code.name), |ty| tree.span(ty));
            let problem = Diagnostic::new("E0201", title, at, format!("this is {}", self.a(found)));
            self.report(problem.help("`True` says that an exception is dealt with"));
        }
    }

    /// The type of `other: object` in a comparison: whatever has the same base, `None`, or what
    /// any of these comparisons has a test for.
    pub(crate) fn meaning_of_object(&mut self, function: &Function) -> Option<Ty> {
        let class = function.class? as u16;
        let root = self.out.known.root(class);
        let (from, to) = self.tree.classes[class as usize].methods;
        if !matches!(function.name.sym, Sym::EQ | Sym::NE) {
            // One with another name takes whatever there is.
            let is_same = |same: &(u32, Name, Sym)| {
                same.0 == u32::from(class) && same.1.sym == Sym::EQ && same.2 == function.name.sym
            };
            if self.tree.same_methods.iter().any(is_same) {
                let mut methods = from..to;
                let method = methods.find(|&method| self.tree.functions[method as usize].name.sym == function.name.sym);
                method.map(|method| self.tested_in_equality(method, root));
            }
            return None;
        }
        let mut all = vec![self.out.known.maybe(Ty::Class(root))];
        for class in self.out.known.family(root).collect::<Vec<_>>() {
            let (from, to) = self.tree.classes[class as usize].methods;
            for method in from..to {
                if matches!(self.tree.functions[method as usize].name.sym, Sym::EQ | Sym::NE) {
                    all.extend(self.tested_in_equality(method, root));
                }
            }
        }
        Some(self.union_of(&all))
    }

    /// Whether no object of a class can be compared with those below `root` yet. The same generic
    /// class with other types isn't foreign.
    fn is_foreign(&self, class: u16, root: u16) -> bool {
        let known = &self.out.known;
        let generic = |class: u16| self.tree.classes[class as usize].generic;
        let is_same = |own: u16| generic(own).is_some() && generic(own) == generic(class);
        known.root(class) != root && !known.family(root).any(is_same)
    }

    /// What was made of the same generic class, if the program compares such objects.
    fn all_crossed(&self, class: u16) -> Vec<Ty> {
        let generic = self.tree.classes[class as usize].generic;
        let Some(generic) = generic.filter(|generic| self.lessons.crossed.contains(generic)) else { return vec![] };
        let classes = self.tree.classes.iter().enumerate();
        classes.filter(|(_, other)| other.generic == Some(generic)).map(|(class, _)| Ty::Class(class as u16)).collect()
    }

    /// Notes if objects of a generic class are compared with others that it has other types for.
    pub(crate) fn note_crossed(&mut self, classes: &[u16]) {
        for (index, &class) in classes.iter().enumerate() {
            let generic = |class: u16| self.tree.classes[class as usize].generic;
            let is_other = |&other: &u16| other != class && generic(other) == generic(class);
            if let Some(generic) = generic(class).filter(|_| classes[index..].iter().any(is_other)) {
                self.lessons.is_new |= self.lessons.crossed.insert(generic);
            }
        }
    }

    /// The same for all places where the program can't tell which objects there are.
    pub(crate) fn find_crossed(&mut self) {
        if self.tree.generics.is_empty() {
            return;
        }
        let equal = self.out.specials.values().filter(|special| special.is_partial && special.name == Sym::EQ);
        let equal = equal.flat_map(|special| [Some(special.class), special.other.map(|other| other.0)]).flatten();
        let asked = self.out.asked.iter().filter(|asked| asked.name == Sym::EQ).map(|asked| asked.class);
        for class in equal.chain(asked).collect::<Vec<_>>() {
            let functions = self.out.known.implementations(self.tree, class, Sym::EQ);
            let owner = |function: &u32| self.tree.functions[*function as usize].class.map(|class| class as u16);
            let owners: Vec<u16> = functions.iter().filter_map(owner).collect();
            self.note_crossed(&owners);
        }
    }

    /// The types for which an `__eq__` has a test, apart from its own classes. Notes those that
    /// have to be asked about anything else too, and those that want something that this version
    /// can't give them.
    fn tested_in_equality(&mut self, method: u32, root: u16) -> Vec<Ty> {
        let tree = self.tree;
        let code = &tree.functions[method as usize];
        let Some(other) = tree.params(code).get(1).map(|param| param.name.sym) else { return vec![] };
        let stranger = self.meets_stranger(method);
        let (mut found, mut is_open) = (vec![], false);
        for id in (code.exprs.0..code.exprs.1).map(|id| ExprId::new(id as usize)) {
            if let Expr::Method { name: Sym::EQ, args } = tree[id]
                && let Some(Some(base)) = self.base_asked(method, &tree.args[args.range()])
            {
                found.extend(self.tested_in_equality(base, root));
                // It has a test for something that gets no version.
                is_open |= self.out.unsure.contains(&base) && self.out.strangers[&base].is_refused;
            }
            if let Some((classes, _)) = self.classes_tested(id, other) {
                for class in self.tested_classes(classes) {
                    match class {
                        Ty::BuiltIn(Builtin::Int) => found.extend([Ty::Int, Ty::Bool]),
                        Ty::BuiltIn(Builtin::Float) => found.push(Ty::Float),
                        Ty::BuiltIn(Builtin::Bool) => found.push(Ty::Bool),
                        Ty::BuiltIn(Builtin::Str) => found.push(Ty::Str),
                        Ty::BuiltIn(Builtin::Bytes) => found.push(self.out.known.bytes()),
                        Ty::BuiltIn(Builtin::ByteArray) => {
                            found.push(self.out.known.sequence_of(Ty::Int, Kind::ByteArray));
                        }
                        Ty::Type(class) if self.is_foreign(class, root) => found.push(Ty::Class(class)),
                        Ty::Type(class) => found.extend(self.all_crossed(class)),
                        _ => {
                            is_open = true;
                            break;
                        }
                    }
                }
            }
        }
        self.out.strangers.insert(method, stranger);
        if !stranger.is_refused || is_open {
            self.out.unsure.insert(method);
        }
        if self.is_open_to_all(method) {
            found.extend(self.lessons.compared.get(&code.name.at).into_iter().flatten());
        }
        found
    }

    /// Whether an `__eq__` can say something about anything, or has no test for a class at all. Those
    /// of the library only take what they are written for.
    fn is_open_to_all(&self, method: u32) -> bool {
        let has_no_test = self.out.strangers.get(&method).is_some_and(|stranger| !stranger.has_test);
        let is_library = Source::is_library(self.tree.functions[method as usize].file as usize);
        self.out.unsure.contains(&method) || has_no_test && !is_library
    }

    /// Whether an `__eq__` takes an `object` and leaves it to somebody else to test that. Then it
    /// can be asked about whatever there is.
    fn takes_any_other(&self, function: u32) -> bool {
        let code = &self.tree.functions[function as usize];
        self.clues.is_none() && self.is_open_to_all(function) && self.compares_objects(code)
    }

    /// Whether a comparison has an `object` for the other side.
    pub(crate) fn compares_objects(&self, code: &Function) -> bool {
        let ty = self.tree.params(code).get(1).and_then(|param| param.ty);
        ty.is_some_and(|ty| matches!(self.tree[ty], Expr::Name(Sym::OBJECT)))
    }

    fn learn_compared(&mut self, function: u32, ty: Ty) {
        let all = self.lessons.compared.entry(self.tree.functions[function as usize].name.at).or_default();
        if !all.contains(&ty) {
            all.push(ty);
        }
        self.lessons.is_new = true;
    }

    /// Whether the objects of a class can be equal to a value of a type that isn't theirs, because
    /// one of the two has an `__eq__` that takes the other.
    fn is_equal_to_others(&self, item: Ty, value: Ty) -> bool {
        if self.clues.is_none() && self.declines_equality(item, value) {
            return true;
        }
        let known = &self.out.known;
        let takes = |object: Ty, other: Ty| {
            let Some((_, function)) = known.special(object, Sym::EQ) else { return false };
            let wanted = self.out.signatures[function as usize].params.get(1);
            wanted.is_some_and(|&wanted| known.fits(other, wanted)) || self.takes_any_other(function)
        };
        let is_known = item != Ty::Unknown && value != Ty::Unknown && self.clues.is_none();
        is_known && !known.fits(value, item) && !known.fits(item, value) && (takes(item, value) || takes(value, item))
    }

    /// Looks for something in a list that isn't of the type of its items, but can be equal to one.
    pub(crate) fn finds_other(&mut self, id: ExprId, name: &str, item: Ty, value: Ty) -> bool {
        self.finds_nothing(id, item, value)
            || self.is_equal_to_others(item, value) && self.becomes_library_call(id, name, Source::FUNCTIONS).is_some()
    }

    /// Reports a value that is never equal to an item, because the `__eq__` of one of them only knows
    /// its own class. Without that, what the object stands for could be equal.
    fn finds_nothing(&mut self, id: ExprId, item: Ty, value: Ty) -> bool {
        let known = &self.out.known;
        let is_own = |ty: Ty| self.stands_or_acts(ty) && self.has_own(ty, &[Sym::EQ]);
        let is_plain = |ty: Ty| matches!(self.plain_type(ty), Ty::Int | Ty::Float | Ty::Bool | Ty::Str);
        if self.clues.is_some()
            || !(is_own(item) || is_own(value))
            || !is_plain(item)
            || !is_plain(value)
            || known.fits(value, item)
            || known.fits(item, value)
            || self.is_equal_to_others(item, value)
        {
            return false;
        }
        let title = format!("{} is never equal to {}", self.a(value), self.a(item));
        self.report(Diagnostic::new("E0203", title, self.tree.span(id), ""));
        true
    }

    /// The same for `value in items`.
    pub(crate) fn finds_other_in(&mut self, id: ExprId, op: CompareOp, value: ExprId, items: ExprId) -> bool {
        let name = match op {
            CompareOp::In => "_is_in",
            CompareOp::NotIn => "_is_not_in",
            _ => return false,
        };
        let ty = self.out.types[items.index()];
        let known = &self.out.known;
        let item = match known.parts(ty) {
            Some([first, others @ ..]) => others.iter().all(|part| part == first).then_some(*first),
            _ => known.item(ty).filter(|_| matches!(ty, Ty::List(_)) || known.is_tuple(ty)),
        };
        let value_type = self.out.types[value.index()];
        let Some(item) = item else { return false };
        self.finds_nothing(value, item, value_type)
            || self.is_equal_to_others(item, value_type)
                && self.becomes_library_call_with(id, name, Source::FUNCTIONS, &[value, items]).is_some()
    }

    /// Whether the method of a class takes a value. Notes the call if it does.
    fn accepts(&mut self, id: ExprId, object: Ty, name: Sym, value: Ty) -> Option<(u16, u32, Sym)> {
        let (class, first) = self.out.known.special(object, name)?;
        let (function, name) = self.version_for(first, name, value);
        let &wanted = self.out.signatures[function as usize].params.get(1)?;
        if self.clues.is_some() {
            let tree = self.tree;
            let param = &tree.params(&tree.functions[function as usize])[1];
            let before = self.enter_callee(function);
            self.note_part(param, value, id);
            self.leave_callee(before);
        }
        let is_converted = |checker: &Self| {
            let param = &checker.tree.params(&checker.tree.functions[function as usize])[1];
            checker.is_converted(param, value, wanted)
        };
        let is_known = value != Ty::Unknown && wanted != Ty::Unknown;
        if is_known && !self.out.known.fits(value, wanted) && !is_converted(self) {
            if self.takes_any_other(function) {
                self.learn_compared(function, value);
                return Some((class, function, name));
            }
            let is_equality = matches!(name, Sym::EQ | Sym::NE);
            if let (true, Some(own), Some(other)) =
                (is_equality, self.out.known.class_number(object), self.out.known.class_number(value))
            {
                self.note_crossed(&[own, other]);
            }
            let whole = self.out.known.anything(wanted).filter(|_| !is_equality)?;
            self.out.known.alternatives(value).into_iter().for_each(|ty| self.learn_anything(whole, ty));
        }
        if Types::is_each(self.out.signatures[function as usize].returns) {
            let what = format!("a `{}` that gives one item after the other is", self.tree.symbols.name(name));
            let problem = Diagnostic::unsupported(&what, self.tree.span(id));
            self.report(problem.help("let it return a list, or call a method with another name"));
        }
        self.note_calls(id, class, name, function);
        Some((class, function, name))
    }

    /// Whether an object says itself what it looks like in a format, which is a text for it. Those
    /// of the library look like `str(value)` without one.
    pub(crate) fn own_format(&mut self, id: ExprId, value: ExprId, ty: Ty, format: Option<ExprId>) -> bool {
        let Some((class, _)) = self.out.known.special(ty, Sym::FORMAT) else { return false };
        if format.is_none() && Source::is_library(self.source.file_of(self.out.known.classes[class as usize].name.at)) {
            return false;
        }
        if let Ty::Maybe(_) = ty {
            self.might_be_none(value);
            return true;
        }
        let text = format.map_or(Ty::Str, |format| self.value(format));
        if let Some((class, _, name)) = self.accepts(id, ty, Sym::FORMAT, text) {
            let special = Special {
                class,
                name,
                is_swapped: false,
                is_not: false,
                is_partial: false,
                can_turn: false,
                other: None,
            };
            self.out.specials.insert(Place::Whole(id), special);
        }
        true
    }

    fn returns(&self, function: u32) -> Ty {
        self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown)
    }

    /// Whether Python asks the right side of an operator first, because its class is below the
    /// one of the left side and has a method of its own. `None` if only the objects can tell.
    fn right_is_first(&self, l: Ty, r: Ty, name: Sym) -> Option<bool> {
        let known = &self.out.known;
        let (Some(l), Some(r)) = (known.class_number(l), known.class_number(r)) else { return Some(false) };
        if name.is_comparison() || known.root(l) != known.root(r) {
            return Some(false);
        }
        let mut all = known.family(l).flat_map(|l| known.family(r).map(move |r| known.goes_first(r, l, name)));
        let first = all.next()?;
        all.all(|other| other == first).then_some(first)
    }

    /// Whether the body of a function mentions `NotImplemented`.
    fn can_decline_some(&self, function: u32) -> bool {
        let (from, to) = self.tree.functions[function as usize].exprs;
        self.tree.exprs[from as usize..to as usize].iter().any(|e| matches!(e, Expr::Name(Sym::NOT_IMPLEMENTED)))
    }

    /// Python asks a method without looking at types. One that isn't made for this value has to
    /// say so, or else nobody knows what comes out.
    fn asked_anyway(&mut self, id: ExprId, object: Ty, name: Sym, value: Ty) {
        let Some((_, function)) = self.out.known.special(object, name) else { return };
        if self.can_decline_some(function) {
            return;
        }
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let text = format!("`{}.{}`", self.out.known.name(self.out.known.sure(object)), tree.symbols.name(name));
        let title = format!("Python asks {text} first, which doesn't take {}", self.a(value));
        let mut problem = Diagnostic::new("E0201", title, tree.span(id), "");
        if let Some(ty) = tree.params(code).get(1).and_then(|param| param.ty) {
            problem = problem.also(tree.span(ty), "declared here");
        }
        self.report(problem.help(format!("let {text} return `NotImplemented` for everything that it isn't made for")));
    }

    /// The method that one side of an operator has, or else the one of the other side.
    pub(crate) fn either(&mut self, id: ExprId, (l, r): (Ty, Ty), names: (Sym, Sym)) -> Option<(Special, Ty)> {
        let left = self.accepts(id, l, names.0, r);
        let right = self.accepts(id, r, names.1, l);
        let order = self.right_is_first(l, r, names.1);
        let is_turned = order == Some(true);
        let (first, second) = if is_turned { (right, left) } else { (left, right) };
        if first.is_none() && second.is_some() {
            let (object, name, value) = if is_turned { (r, names.1, l) } else { (l, names.0, r) };
            self.asked_anyway(id, object, name, value);
        }
        let special = |checker: &mut Self, (class, function, name): (u16, u32, Sym), is_swapped, other| {
            let special = Special { is_swapped, other, can_turn: order.is_none(), ..Special::new(class, name) };
            (special, checker.result_of(function, class))
        };
        match (first, second) {
            (Some(first), second) => {
                // The other one only gets its turn if both give the same type.
                let same = second.filter(|&(_, f, _)| self.returns(f) == self.returns(first.1));
                if order.is_none() && same.is_none() {
                    let problem = Diagnostic::unsupported(
                        "an operator where only the objects know which side Python asks first is",
                        self.tree.span(id),
                    );
                    self.report(problem.help("let the methods of both sides return the same type"));
                }
                Some(special(self, first, is_turned, same.map(|(class, _, name)| (class, name))))
            }
            (None, Some(second)) => {
                // Two objects of one class only have the method for the left side. Complex numbers
                // add themselves in the other one.
                let known = &self.out.known;
                let is_same = !names.0.is_comparison()
                    && !known.is_complex(r)
                    && known.special(l, names.0).is_none()
                    && known
                        .class_number(l)
                        .zip(known.class_number(r))
                        .is_some_and(|(l, r)| known.family(l).any(|class| known.family(r).any(|other| class == other)));
                (!is_same).then(|| special(self, second, !is_turned, None))
            }
            (None, None) => None,
        }
    }

    /// If a method returns `NotImplemented`, what an object stands for can still be asked.
    fn note_built_in(&mut self, id: ExprId, special: Special, sides: [Ty; 2]) {
        let function = self.out.known.classes[special.class as usize].method(special.name);
        if !function.is_some_and(|function| self.can_decline_some(function)) {
            return;
        }
        for side in sides {
            let Some(class) = self.out.known.class_number(side) else { continue };
            let is_plain = matches!(self.plain_type(Ty::Class(class)), Ty::Int | Ty::Float | Ty::Str);
            let family: Vec<u16> = self.out.known.family(class).filter(|_| is_plain).collect();
            family.into_iter().for_each(|class| self.note_plain(id, class));
        }
    }

    /// Whether the `__eq__` of one side always returns `NotImplemented` for the type of the other
    /// one, so that the built-in type compares the two.
    pub(crate) fn declines_equality(&self, l: Ty, r: Ty) -> bool {
        let known = &self.out.known;
        let has_own = |ty: Ty| known.special(ty, Sym::EQ).filter(|own| !self.is_from_base(own.1));
        let ((Some((_, own)), None) | (None, Some((_, own)))) = (has_own(l), has_own(r)) else { return false };
        (self.stands_or_acts(l) || self.stands_or_acts(r))
            && !self.out.unsure.contains(&own)
            && self.can_decline_some(own)
    }

    /// The types of both sides of an operator. Where a method of one side takes an `object`, nothing
    /// stays open in the other one, such as the `None` in `(1, None)`, as for any other argument.
    pub(crate) fn settle_sides(&mut self, [(left, l), (right, r)]: [(ExprId, Ty); 2], names: &[Sym]) -> (Ty, Ty) {
        let l = if self.has_open_method(r, names) { self.settle_side(left, l) } else { l };
        let r = if self.has_open_method(l, names) { self.settle_side(right, r) } else { r };
        (l, r)
    }

    fn settle_side(&mut self, id: ExprId, ty: Ty) -> Ty {
        if ty == Ty::Unknown || self.out.known.is_complete(ty) { ty } else { self.settle(id) }
    }

    /// Whether one of these methods of a class takes an `object` or an `Any`.
    fn has_open_method(&self, ty: Ty, names: &[Sym]) -> bool {
        let Ty::Class(class) = self.out.known.sure(ty) else { return false };
        let (tree, known) = (self.tree, &self.out.known);
        let mut methods = known
            .family(class)
            .flat_map(|class| names.iter().filter_map(move |&name| known.classes[class as usize].method(name)));
        methods.any(|function| {
            let ty = tree.params(&tree.functions[function as usize]).get(1).and_then(|param| param.ty);
            ty.is_some_and(|ty| matches!(tree[ty], Expr::Name(Sym::OBJECT | Sym::ANY)))
        })
    }

    /// `left op right` for objects.
    pub(crate) fn special_operation(&mut self, id: ExprId, op: BinaryOp, l: Ty, r: Ty) -> Option<Ty> {
        if !matches!(l, Ty::Class(_)) && !matches!(r, Ty::Class(_)) {
            return None;
        }
        let names = (Sym::binary(op, Side::Left), Sym::binary(op, Side::Right));
        let (l, r) = match self.tree[id] {
            Expr::Binary(_, left, right) => self.settle_sides([(left, l), (right, r)], &[names.0, names.1]),
            _ => (l, r),
        };
        let (special, ty) = self.either(id, (l, r), names)?;
        self.note_built_in(id, special, [l, r]);
        self.out.specials.insert(Place::Whole(id), special);
        Some(ty)
    }

    /// `left op= right` for an object on the left side, or on the right one.
    pub(crate) fn special_change(&mut self, op: BinaryOp, l: Ty, right: ExprId, r: Ty) -> Option<Ty> {
        if let Some(ty) = self.split_change(op, l, right, r) {
            return Some(ty);
        }
        let name = Sym::binary(op, Side::Both);
        let mut r = self.operand_of_change(op, l, right, r);
        if self.has_open_method(l, &[name, Sym::binary(op, Side::Left)]) {
            r = self.settle_side(right, r);
        }
        let (special, ty) = match self.accepts(right, l, name, r) {
            Some((class, function, name)) => (Special::new(class, name), self.result_of(function, class)),
            None if matches!(l, Ty::Class(_)) || matches!(r, Ty::Class(_)) => {
                self.asked_anyway(right, l, name, r);
                self.either(right, (l, r), (Sym::binary(op, Side::Left), Sym::binary(op, Side::Right)))?
            }
            None => return None,
        };
        self.out.specials.insert(Place::Changed(right), special);
        Some(ty)
    }

    /// `left op right` for objects that say themselves how to compare them.
    pub(crate) fn special_comparison(&mut self, op: CompareOp, l: Ty, (right, r): (ExprId, Ty)) -> bool {
        let mut is_not = false;
        let found = match op {
            CompareOp::Is | CompareOp::IsNot => return false,
            CompareOp::In | CompareOp::NotIn => {
                let Ty::Class(_) = r else { return false };
                let Some((class, _, name)) = self.accepts(right, r, Sym::CONTAINS, l) else { return false };
                is_not = op == CompareOp::NotIn;
                Special { is_swapped: true, ..Special::new(class, name) }
            }
            CompareOp::Eq | CompareOp::Ne => {
                let known = &self.out.known;
                if l == Ty::None || r == Ty::None || ![l, r].iter().any(|&ty| known.any_special(ty, Sym::EQ)) {
                    return false;
                }
                let mut all = [l, r].into_iter().filter_map(|ty| known.class_number(ty));
                let has_it = |c: u16| known.classes[c as usize].method(Sym::EQ).is_some();
                let is_partial = all.any(|class| !known.family(class).all(has_it));
                // Only the running program knows what a union has, and compares that in its own way. An
                // object in there with a method of its own can be the first one to ask.
                let has = |ty: Ty, name| known.alternatives(ty).iter().any(|&ty| known.any_special(ty, name));
                let has_other_way = op == CompareOp::Ne && [l, r].iter().any(|&ty| has(ty, Sym::NE));
                let in_turn = |ty: Ty| is_partial || !has_other_way && has(ty, Sym::EQ);
                if [l, r].iter().any(|&ty| matches!(known.sure(ty), Ty::Union(_)) && in_turn(ty)) {
                    self.meet(l, r);
                    [l, r].into_iter().for_each(|ty| self.ask(right, ty, Sym::EQ));
                    for (own, other) in [(l, r), (r, l)] {
                        for part in self.out.known.alternatives(own) {
                            self.accepts(right, part, Sym::EQ, other);
                        }
                    }
                    return true;
                }
                if is_partial && let Some(special) = self.partial_equality(l, r, op == CompareOp::Ne) {
                    self.note_partial(right, special);
                    self.out.specials.insert(Place::Compared(right), special);
                    return true;
                }
                let known = &self.out.known;
                let own = known.special(l, Sym::NE).is_some() || known.special(r, Sym::NE).is_some();
                let name = if op == CompareOp::Ne && own { Sym::NE } else { Sym::EQ };
                is_not = op == CompareOp::Ne && !own;
                let Some((special, _)) = self.either(right, (l, r), (name, name)) else { return false };
                self.note_built_in(right, special, [l, r]);
                special
            }
            _ => {
                let names = (Sym::comparison(op), Sym::comparison(op.turned()));
                let Some((special, _)) = self.either(right, (l, r), names) else { return false };
                self.note_built_in(right, special, [l, r]);
                special
            }
        };
        self.out.specials.insert(Place::Compared(right), Special { is_not, ..found });
        true
    }

    /// How to compare objects of which only some have an `__eq__`: whoever has one is asked. For
    /// `!=`, a `__ne__` comes first.
    pub(crate) fn partial_equality(&self, l: Ty, r: Ty, is_not: bool) -> Option<Special> {
        let known = &self.out.known;
        let sides = [known.class_number(l)?, known.class_number(r)?];
        let has_own = |c: u16| known.classes[c as usize].method(Sym::NE).is_some();
        let has_other_way = is_not && sides.iter().any(|&class| known.family(class).any(has_own));
        let name = if has_other_way { Sym::NE } else { Sym::EQ };
        let special = Special::new(sides[0], name);
        Some(Special { is_partial: true, is_not: is_not && !has_other_way, other: Some((sides[1], name)), ..special })
    }

    /// Notes all methods that such a comparison can call.
    fn note_partial(&mut self, id: ExprId, special: Special) {
        let mut found = vec![];
        for class in [special.class].into_iter().chain(special.other.map(|other| other.0)) {
            let known = &self.out.known;
            found.extend(known.implementations(self.tree, class, Sym::EQ));
            found.extend(known.implementations(self.tree, class, special.name));
            let family: Vec<u16> = known.family(class).collect();
            family.into_iter().for_each(|class| self.note_plain(id, class));
        }
        found.sort_unstable();
        found.dedup();
        found.into_iter().for_each(|function| self.note_call(id, function));
    }

    /// `object[index]`, `del object[index]` and `len(object)`: a call with known arguments.
    pub(crate) fn special_call(&mut self, id: ExprId, object: Ty, name: Sym, args: &[ExprId]) -> Option<Ty> {
        let Ty::Class(_) = object else { return None };
        let (class, mut function) = self.out.known.special(object, name)?;
        args.iter().for_each(|&arg| self.slice_as_value(arg));
        let mut name = name;
        if let (Sym::GET_ITEM | Sym::SET_ITEM | Sym::DELETE_ITEM, [index, ..]) = (name, args) {
            let (found, first) = (self.value(*index), name);
            (function, name) = self.version_for(function, name, found);
            if name != first {
                self.out.item_versions.insert((*index, first), name);
            }
        }
        self.note_calls(id, class, name, function);
        self.needs_one_generator(id, class, name);
        for (position, &arg) in args.iter().enumerate() {
            let wanted = self.out.signatures[function as usize].params.get(position + 1).copied();
            let param = self.tree.params(&self.tree.functions[function as usize]).get(position + 1);
            if let Some(param) = param.filter(|param| param.ty.is_none() && self.clues.is_some()) {
                let before = self.enter_callee(function);
                self.note_argument(param, arg);
                self.leave_callee(before);
                continue;
            }
            let because = param.and_then(|p| p.ty).map(|ty| (self.tree.span(ty), "declared here"));
            self.value(arg);
            wanted.inspect(|&wanted| _ = self.fit(arg, wanted, because));
        }
        Some(self.returns(function))
    }

    /// Whether this is an object that stands for a number where Python needs one of these. Then the
    /// method that says which number it is gets called there.
    pub(crate) fn as_number(&mut self, id: ExprId, wanted: &[Ty]) -> bool {
        let wants = |number: Ty| wanted.iter().any(|&ty| ty == number || self.out.known.sure(ty) == number);
        let (whole, real) = ((Sym::INDEX, Ty::Int), (Sym::FLOAT, Ty::Float));
        match (wants(Ty::Int), wants(Ty::Float)) {
            (true, true) => self.as_number_by(id, &[whole, real]),
            (true, false) => self.as_number_by(id, &[whole]) || self.as_whole_by_type(id),
            (false, true) => self.as_number_by(id, &[real, whole]),
            (false, false) => false,
        }
    }

    /// The same with the first of these methods that its class has.
    pub(crate) fn as_number_by(&mut self, id: ExprId, methods: &[(Sym, Ty)]) -> bool {
        let ty = self.out.types[id.index()];
        let Ty::Class(class) = ty else { return false };
        for &(name, number) in methods {
            if let Some((_, function)) = self.out.known.special(ty, name) {
                self.note_calls(id, class, name, function);
                self.out.plain.insert(id, (Plain::Asked(name), ty));
                self.out.types[id.index()] = number;
                return true;
            }
        }
        false
    }

    /// The same for an `int` or an object of which only the type says how it becomes one.
    fn as_whole_by_type(&mut self, id: ExprId) -> bool {
        let ty = self.out.types[id.index()];
        let can = |checker: &Self, ty: Ty| {
            matches!(ty, Ty::Int | Ty::Bool) || checker.out.known.special(ty, Sym::INDEX).is_some()
        };
        let act = Act::Method(Sym::INDEX, vec![]);
        if self.clues.is_some() || !self.has_object(ty, &act) {
            return false;
        }
        let Some((function, returns)) = self.function_to_split(id, act, id, &[id], can) else { return false };
        if let Some(function) = function.filter(|_| returns != Ty::Unknown) {
            self.note_call(id, function);
            self.out.plain.insert(id, (Plain::By(function), ty));
        }
        self.out.types[id.index()] = Ty::Int;
        true
    }

    /// The type of an index and the like, for which an object can stand.
    pub(crate) fn whole(&mut self, id: ExprId) -> Ty {
        let ty = self.out.types[id.index()];
        if matches!(ty, Ty::Class(_)) && self.plain_type(ty).is_number() {
            self.plain_for(id, &[Sym::INDEX]);
        }
        self.as_number(id, &[Ty::Int]);
        self.out.types[id.index()]
    }

    /// Something that has to be a whole number.
    pub(crate) fn fit_whole(&mut self, id: ExprId) -> bool {
        self.whole(id);
        self.fit(id, Ty::Int, None)
    }

    /// The functions of the library take such an object wherever one of their versions takes a number.
    pub(crate) fn numbers_for(&mut self, function: u32, args: &[Arg], skip: usize) {
        self.members_for(function, args, skip);
        let mut objects = Vec::from_iter(args.iter().copied().enumerate());
        objects.retain(|(_, arg)| matches!(self.out.types[arg.value.index()], Ty::Class(_)));
        if objects.is_empty() || !Source::is_library(self.source.file_of(self.code_of(function).name.at)) {
            return;
        }
        let all: Vec<u32> = [function].into_iter().chain(self.versions_after(function)).collect();
        for (place, arg) in objects {
            let (found, mut wanted, mut fits) = (self.out.types[arg.value.index()], vec![], false);
            for &function in &all {
                let params = self.tree.params(self.code_of(function));
                let named = |name: Name| params.iter().position(|param| param.name.sym == name.sym);
                let Some(place) = arg.name.map_or(Some(place + skip), named) else { continue };
                let Some(&ty) = self.out.signatures[function as usize].params.get(place) else { continue };
                let takes_all = params[place].ty.is_some_and(|ty| self.is_type_param(ty));
                fits |= takes_all || ty != Ty::Unknown && self.out.known.fits(found, ty);
                wanted.push(ty);
            }
            if !fits {
                self.as_number(arg.value, &wanted);
            }
        }
    }

    /// Notes the methods that make text of a value.
    pub(crate) fn note_text(&mut self, id: ExprId, ty: Ty, is_repr: bool) {
        let Some(class) = self.out.known.class_number(ty) else { return };
        let known = &self.out.known;
        let mut found: Vec<u32> = known.family(class).filter_map(|c| known.text_method(c, is_repr)).collect();
        found.dedup();
        found.into_iter().for_each(|function| self.note_call(id, function));
    }

    /// Notes the methods that say whether a value counts as true.
    pub(crate) fn note_truth(&mut self, id: ExprId, ty: Ty) {
        let Some(class) = self.out.known.class_number(ty) else { return };
        let known = &self.out.known;
        let method = |c: u16| known.classes[c as usize].method(known.truth_method(c)?);
        let mut found: Vec<u32> = known.family(class).filter_map(method).collect();
        found.dedup();
        found.into_iter().for_each(|function| self.note_call(id, function));
    }

    /// `return NotImplemented` lets Python try the other side of an operator.
    pub(crate) fn declines(&mut self, value: ExprId) -> bool {
        let is_name = matches!(self.tree[value], Expr::Name(Sym::NOT_IMPLEMENTED));
        let Some(function) = self.current.filter(|_| is_name) else { return false };
        let code = &self.tree.functions[function as usize];
        self.skip_to(value.index() + 1);
        self.out.types[value.index()] = Ty::None;
        if code.class.is_none() || !Sym::is_operator(self.name_of_first(function)) {
            let title = "`NotImplemented` only means something in a method for an operator";
            let problem = Diagnostic::new("E0203", title, self.tree.span(value), "");
            self.report(problem.help("`raise NotImplementedError` is for what is missing"));
            return true;
        }
        let returns = self.returns(function);
        if matches!(returns, Ty::None | Ty::Maybe(_)) {
            let what = "`NotImplemented` from a method that can return `None` too is";
            self.report(Diagnostic::unsupported(what, self.tree.span(value)));
        }
        self.can_decline(function, returns);
        true
    }

    fn can_decline(&mut self, function: u32, returns: Ty) {
        let ty = self.out.known.maybe(returns);
        self.out.declines.insert(function, ty);
    }

    /// `return super().__eq__(other)` passes on what that returns, even `NotImplemented`.
    pub(crate) fn passes_on(&mut self, value: ExprId, found: Ty) {
        let Some(function) = self.current else { return };
        let is_operator = |name: Sym| name.is_operator();
        if let Expr::Method { name, .. } = self.tree[value]
            && is_operator(name)
            && is_operator(self.tree.functions[function as usize].name.sym)
            && found == self.returns(function)
            && !matches!(found, Ty::None | Ty::Maybe(_) | Ty::Unknown)
        {
            self.can_decline(function, found);
        }
    }
}

/// What a method with a special name always returns.
pub(crate) fn result_of(name: Sym) -> Option<Ty> {
    if name == Sym::DUNDER_INIT { Some(Ty::None) } else { shape_of(name)?.1 }
}

/// How many values a special method gets, and what it returns if that is fixed.
fn shape_of(name: Sym) -> Option<(Option<usize>, Option<Ty>)> {
    Some(match name {
        Sym::STR | Sym::REPR | Sym::FSPATH => (Some(0), Some(Ty::Str)),
        Sym::HASH | Sym::LEN | Sym::INT | Sym::INDEX | Sym::LENGTH_HINT => (Some(0), Some(Ty::Int)),
        Sym::BYTES | Sym::OWN_DIR => (Some(0), None),
        Sym::DEL => (Some(0), None),
        Sym::BOOL => (Some(0), Some(Ty::Bool)),
        Sym::FLOAT => (Some(0), Some(Ty::Float)),
        Sym::COMPLEX => (Some(0), None),
        Sym::NEG | Sym::POS | Sym::INVERT | Sym::ABS => (Some(0), None),
        Sym::FLOOR | Sym::CEIL | Sym::TRUNC => (Some(0), None),
        Sym::ROUND | Sym::DIVMOD => (None, None),
        Sym::CONTAINS => (Some(1), Some(Ty::Bool)),
        Sym::FORMAT => (Some(1), Some(Ty::Str)),
        Sym::GET_ITEM | Sym::MISSING_ITEM | Sym::BUFFER => (Some(1), None),
        Sym::DELETE_ITEM => (Some(1), Some(Ty::None)),
        Sym::SET_ITEM => (Some(2), Some(Ty::None)),
        Sym::GET_ATTR | Sym::GET_ATTRIBUTE => (Some(1), None),
        Sym::SET_ATTR => (Some(2), Some(Ty::None)),
        Sym::DELETE_ATTR => (Some(1), Some(Ty::None)),
        Sym::GET | Sym::SET | Sym::SET_NAME => (Some(2), None),
        Sym::DELETE => (Some(1), None),
        Sym::CALL => (None, None),
        Sym::ENTER | Sym::ITER | Sym::REVERSED | Sym::NEXT => (Some(0), None),
        Sym::AWAIT | Sym::ASYNC_ENTER | Sym::ASYNC_ITER | Sym::ASYNC_NEXT => (Some(0), None),
        Sym::EXIT | Sym::ASYNC_EXIT => (Some(1), None),
        _ if Sym::is_comparison(name) => (Some(1), Some(Ty::Bool)),
        _ if Sym::is_operator(name) => (Some(1), None),
        _ => return None,
    })
}

//! Classes with a built-in type as their base. The library has a class for each of these types,
//! whose only attribute is one of that type. It stands for the object wherever the class has
//! nothing of its own.

use crate::walk::Checker;
use crate::*;
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, Builtin, ClassKind, Expr, ExprId, Given, MethodKind, StmtKind, Sym};

impl Checker<'_, '_> {
    /// Whether the class of an object has a built-in type as its base. A value that is either such
    /// an object or one of that type counts too.
    pub(crate) fn is_based(&self, ty: Ty) -> bool {
        match ty {
            Ty::Class(class) => self.out.known.based(class).is_some(),
            Ty::Union(_) => self.common_base(ty).is_some(),
            _ => false,
        }
    }

    /// The type that all objects of a union stand for.
    pub(crate) fn common_base(&self, union: Ty) -> Option<Ty> {
        self.common_plain(union, |ty| self.is_based(ty))
    }

    /// The type whose method with this name all objects of a union have, if some of them are members
    /// of an enum. What they have by themselves, like their text, isn't part of that.
    pub(crate) fn common_value(&self, union: Ty, name: Sym) -> Option<Ty> {
        let known = &self.out.known;
        let is_free =
            |class: u16| known.family(class).all(|class| known.classes[class as usize].member(name).is_none());
        let is_member = |ty: Ty| matches!(ty, Ty::Class(class) if known.classes[class as usize].is_value());
        let plain = self.common_plain(union, |ty| is_member(ty) || self.is_based(ty))?;
        let all = known.choices(union);
        let is_usual = |ty: Ty| known.class_number(ty).is_none_or(is_free);
        (!self.tree.symbols.name(name).starts_with("__") && all.into_iter().all(is_usual)).then_some(plain)
    }

    fn common_plain(&self, union: Ty, is_one: impl Fn(Ty) -> bool) -> Option<Ty> {
        let all = match union {
            Ty::Class(class) if self.out.known.classes[class as usize].kind == ClassKind::Union => {
                self.out.known.alternatives(union)
            }
            _ => self.out.known.choices(union),
        };
        if self.out.known.is_any(union) || !all.iter().any(|&ty| matches!(ty, Ty::Class(_)) && is_one(ty)) {
            return None;
        }
        let mut plain = all.iter().map(|&ty| self.plain_type(ty));
        let first = plain.next()?;
        plain.all(|ty| ty == first).then_some(first)
    }

    /// What the values of a union stand for, if all of them are numbers or all are texts, and some
    /// are members of an enum. None of those may have its own method with one of these names, or any operator if there
    /// are no names.
    pub(crate) fn plain_numbers(&mut self, union: Ty, names: &[Sym]) -> Option<Ty> {
        let all = self.out.known.choices(union);
        let is_member = |ty: Ty| matches!(ty, Ty::Class(class) if self.tree.classes[class as usize].is_enum());
        let is_own = |ty: Ty| if names.is_empty() { self.stands_or_acts(ty) } else { self.has_own(ty, names) };
        if !all.iter().any(|&ty| is_member(ty)) || all.iter().any(|&ty| is_own(ty)) {
            return None;
        }
        let plain: Vec<Ty> = all.iter().map(|&ty| self.plain_type(ty)).collect();
        let is_text = plain.iter().all(|&ty| ty == Ty::Str);
        (is_text || plain.iter().all(|ty| ty.is_number())).then(|| self.union_of(&plain))
    }

    /// Both sides of an operator, if one of them is such a union, and Python asks no method of the
    /// program with one of these names.
    pub(crate) fn plain_unions(&mut self, sides: [ExprId; 2], names: [Sym; 2]) -> Option<(Ty, Ty)> {
        let types = sides.map(|side| self.out.types[side.index()]);
        if !types.iter().any(|&ty| matches!(ty, Ty::Union(_)) && !self.out.known.is_any(ty)) {
            return None;
        }
        let is_plain = |ty: Ty| ty.is_number() || ty == Ty::Str;
        let mut is_changed = false;
        for (ty, name) in types.into_iter().zip(names) {
            match ty {
                Ty::Class(_) if !is_plain(self.plain_type(ty)) || self.has_own(ty, &[name]) => return None,
                Ty::Union(_) if self.out.known.numbers_in(ty).is_none() => {
                    self.plain_numbers(ty, &[name])?;
                    is_changed = true;
                }
                Ty::Maybe(_) => return None,
                _ => {}
            }
        }
        is_changed.then(|| {
            let [left, right] = [0, 1].map(|side| self.plain_for(sides[side], &[names[side]]));
            (left, right)
        })
    }

    /// Lets each object that a value can be stand for what it is in Python too.
    pub(crate) fn all_plain(&mut self, id: ExprId, ty: Ty, plain: Ty) -> Ty {
        for ty in self.out.known.alternatives(ty) {
            if let Ty::Class(class) = ty
                && let Some(method) = self.out.known.method_for(class, plain)
            {
                self.note_use(id, method);
            }
        }
        self.out.plain.insert(id, (Plain::ByClass, ty));
        self.out.types[id.index()] = plain;
        plain
    }

    /// Whether an object of such a class can have a method of its own with one of these names.
    pub(crate) fn has_own(&self, ty: Ty, names: &[Sym]) -> bool {
        if let Ty::Union(_) = ty {
            return self.is_based(ty) && self.out.known.choices(ty).iter().any(|&ty| self.has_own(ty, names));
        }
        let Ty::Class(class) = ty else { return false };
        let is_flag = self.tree.classes[class as usize].is_flag;
        if is_flag || self.out.known.based(class).is_some() {
            return names.iter().any(|&name| self.any_own(ty, name));
        }
        self.tree.classes[class as usize].is_enum() && self.has_written(class, |name| names.contains(&name))
    }

    /// Whether the program has such a method for the members of an enum that are numbers or texts.
    fn has_written(&self, class: u16, is_it: impl Fn(Sym) -> bool) -> bool {
        let known = &self.out.known;
        let is_written = |method: u32| !self.tree.functions[method as usize].remarks.is_hidden;
        let mut family = known.family(class).filter(|_| known.classes[class as usize].is_value());
        family.any(|class| known.classes[class as usize].methods.iter().any(|&(name, m)| is_it(name) && is_written(m)))
    }

    /// Whether an object can have special methods of its own and is what a built-in type has too:
    /// one of a class below such a type, or a member of an enum with an operator.
    pub(crate) fn stands_or_acts(&self, ty: Ty) -> bool {
        let is_enum = |class: u16| self.tree.classes[class as usize].is_enum();
        let acts = |class: u16| is_enum(class) && self.has_written(class, Sym::is_operator);
        self.is_based(ty) || matches!(ty, Ty::Class(class) if acts(class))
    }

    /// The type of a value that goes where another type is wanted: that of what it stands for, if
    /// no class is wanted.
    pub(crate) fn plain_or_own(&self, id: ExprId, wanted: Ty) -> Ty {
        let ty = self.out.types[id.index()];
        let is_plain = self.is_based(ty) && !matches!(self.out.known.sure(wanted), Ty::Class(_));
        if is_plain { self.plain_type(ty) } else { ty }
    }

    /// Whether an `__init__` needs the list or the like that its object has, because it doesn't
    /// start by calling that of its base.
    fn needs_start(&self, class: u16, init: u32) -> bool {
        if self.is_from_base(init) {
            return false;
        }
        let tree = self.tree;
        let code = self.code_of(init);
        let Some(own) = tree.params(code).first().map(|param| param.name.sym) else { return true };
        let is_own = |id: ExprId| matches!(tree[id], Expr::Name(sym) if sym == own);
        let is_super =
            |id: ExprId| matches!(tree[id], Expr::Call { callee, .. } if callee.builtin() == Some(Builtin::Super));
        let mut at = code.body.0;
        let mut places = 0;
        while at < code.body.1 {
            match tree[at].kind {
                StmtKind::Expr(call)
                    if let Expr::Method { name: Sym::DUNDER_INIT, args } = tree[call]
                        && is_super(tree.args[args.start as usize].value) =>
                {
                    let before = (code.exprs.0 as usize..call.index()).filter(|&id| is_own(ExprId::new(id))).count();
                    let base = self.out.known.classes[class as usize].base;
                    let next = base.and_then(|base| Some((base, self.out.known.classes[base as usize].init?)));
                    return before != places || next.is_none_or(|(base, init)| self.needs_start(base, init));
                }
                StmtKind::Put { place, .. } | StmtKind::PutTyped { place, .. }
                    if let Expr::Attribute { object, name } = tree[place]
                        && is_own(object)
                        && self.out.known.classes[class as usize].method(name).is_none() =>
                {
                    places += 1;
                }
                StmtKind::Expr(_) | StmtKind::Assign { .. } | StmtKind::Declare { .. } => {}
                _ => return true,
            }
            at = tree[at].end;
        }
        true
    }

    /// Notes at the start of an `__init__` that its object already has what its class has as its
    /// base.
    pub(crate) fn has_start(&mut self, init: u32) {
        let Some(class) = self.code_of(init).class.map(|class| class as u16) else { return };
        if let Some(group) = self.group_above(class) {
            return self.base_is_set(self.tree.name_span(self.code_of(init).name), group);
        }
        if let Some(base) = self.out.known.built_in_base(class)
            && self.needs_start(class, init)
        {
            self.base_is_set(self.tree.name_span(self.code_of(init).name), base);
        }
    }

    /// Notes what gives a new object what its class has as its base, if its own `__init__` doesn't.
    pub(crate) fn start_of(&mut self, id: ExprId, class: u16, args: &[Arg]) {
        let Some(base) = self.out.known.built_in_base(class) else { return };
        let known = &self.out.known;
        let Some(init) = known.classes[class as usize].init else { return };
        if !self.needs_start(class, init) {
            return;
        }
        let first = known.classes[base as usize].init.expect("the library has one");
        let takes_value = self.out.known.is_fixed(class) && !args.is_empty();
        let mut start = first;
        if takes_value {
            let taken = self.out.signatures[init as usize].params.get(1).copied().unwrap_or(Ty::Unknown);
            start = self.version_for(first, Sym::DUNDER_INIT, taken).0;
            let wanted = self.out.signatures[start as usize].params[1];
            let is_one =
                args.len() == 1 && args[0].name.is_none() && !matches!(self.tree[args[0].value], Expr::Spread(_));
            let more = self.tree.params(self.code_of(start)).get(2);
            if let Some(more) = more.filter(|more| is_one && more.default.is_none()) {
                let name = self.tree.name(more.name);
                let title = format!("the type below {} also needs its `{name}`", self.a(Ty::Class(class)));
                let problem = Diagnostic::new("E0205", title, self.tree.span(id), "this always raises `TypeError`");
                return self.report(problem.help("the type below it gets the same arguments as `__init__`"));
            }
            if !is_one || taken != Ty::Unknown && taken != wanted {
                let what =
                    format!("{} that isn't made of a single `{}` is", self.a(Ty::Class(class)), known.name(wanted));
                let problem = Diagnostic::unsupported(&what, self.tree.span(id));
                return self.report(problem.help("the type below it gets the same arguments as `__init__`"));
            }
        }
        self.note_call(id, start);
        self.out.starts.insert((id, class), (start, takes_value));
    }

    /// Whether this is one of several forms of an `__init__` in the library.
    fn is_init_form(&self, function: u32) -> bool {
        self.name_of_first(function) == Sym::DUNDER_INIT
            && Source::is_library(self.source.file_of(self.tree.functions[function as usize].name.at))
            && self.has_versions(function)
    }

    /// The `__init__` that takes these arguments. That of a dictionary has several forms.
    pub(crate) fn init_for(&mut self, id: ExprId, class: u16, init: u32, args: &[Arg]) -> u32 {
        if !self.is_from_base(init) && !self.is_init_form(init) {
            return init;
        }
        let best = self.version(id, init, args);
        self.out.versions.remove(&id);
        if best != init {
            self.out.inits.insert((id, class), best);
            self.note_call(id, best);
        }
        let params = self.tree.params(self.code_of(best));
        if params.iter().any(|param| param.given == Given::Others)
            && let Ty::Dict(_) = self.plain_type(Ty::Class(class))
            && let Some((key, _)) = self.out.known.entry(self.plain_type(Ty::Class(class)))
            && !matches!(key, Ty::Str | Ty::Unknown)
        {
            let title =
                format!("the names of arguments are texts, and this has keys of type `{}`", self.out.known.name(key));
            self.report(Diagnostic::new("E0201", title, self.tree.span(id), ""));
        }
        best
    }

    /// Whether an item of this object is what `op=` changes here.
    pub(crate) fn is_changed_item(&self, object: ExprId) -> bool {
        let StmtKind::Change { place, .. } = self.tree[self.at].kind else { return false };
        matches!(self.tree[place], Expr::Item { object: of, .. } if of == object)
    }

    /// Both sides of an operator, where an object stands for what its class has as its base. The
    /// `names` are those of the methods that Python asks on the left and on the right side.
    pub(crate) fn plain_sides(&mut self, sides: [ExprId; 2], names: [Sym; 2]) -> (Ty, Ty) {
        let types = sides.map(|side| self.out.known.sure(self.out.types[side.index()]));
        let known = &self.out.known;
        // The one that Python asks, if its class has something else than the built-in type.
        let has_own = |side: usize| match self.stands_or_acts(types[side]) {
            true => self.has_own(types[side], &[names[side]]),
            false => known.special(types[side], names[side]).is_some(),
        };
        let is_same_base = self.plain_type(types[0]) == self.plain_type(types[1]);
        let is_below = match types {
            [Ty::Class(left), Ty::Class(right)] => left != right && known.is_below(right, left),
            _ => is_same_base && !matches!(types[0], Ty::Class(_)),
        };
        let asked = match [has_own(0), has_own(1)] {
            [_, true] if is_below => Some(1),
            [true, _] => Some(0),
            [false, true] if !is_same_base => Some(1),
            _ => None,
        };
        let takes = |side: usize, other: Ty| {
            let Some((_, first)) = known.special(types[side], names[side]) else { return false };
            let (function, _) = self.version_for(first, names[side], other);
            self.out.signatures[function as usize].params.get(1).is_some_and(|&ty| known.fits(other, ty))
        };
        let stays = [0, 1].map(|side| match asked {
            Some(asked) => side == asked || takes(asked, types[side]),
            None => false,
        });
        let [left, right] = [0, 1].map(|side| match stays[side] || !self.stands_or_acts(types[side]) {
            true => self.out.types[sides[side].index()],
            false => self.plain_or_none(sides[side]),
        });
        (left, right)
    }

    /// A class below this one that has its own order, but not for all objects that can be there.
    pub(crate) fn takes_other(&self, class: u16, name: Sym) -> Option<Ty> {
        let known = &self.out.known;
        known.built_in_base(class)?;
        let is_other = |&below: &u16| {
            let method = known.classes[below as usize].method(name).filter(|&method| !self.is_from_base(method));
            let takes = method.and_then(|method| self.out.signatures[method as usize].params.get(1));
            takes.is_some_and(|&takes| !known.fits(Ty::Class(class), takes))
        };
        known.family(class).find(is_other).map(Ty::Class)
    }

    /// Finds the classes that a value can have and that Python has below one of those that
    /// `isinstance` asks for, while their objects only have one of that inside. `dict` has some
    /// classes of the library below it too.
    pub(crate) fn find_stand_ins(&mut self, ty: Ty, classes: ExprId) {
        self.out.asked_too.remove(&classes);
        // The functions for an `Any` use the methods of what isn't a plain one, and one with a
        // branch for each type means exactly that type.
        let is_split = self.current.is_some_and(|function| self.code_of(function).remarks.is_split);
        if is_split || self.source.file_of(self.tree.span(classes).lo) == Source::ANY {
            return;
        }
        let wanted = self.tested_classes(classes);
        let is_pattern = matches!(self.tree[classes], Expr::Fits { .. });
        let known = &self.out.known;
        let generic = |class: u16| self.tree.classes[class as usize].generic;
        let is_one_of = |plain: u16, class: u16| {
            let is_same = |above: u16| above == class || generic(above).is_some() && generic(above) == generic(class);
            known.above(plain).any(is_same)
        };
        let is_it = |&below: &u16| {
            if self.tree.is_only_base(below.into()) {
                return false;
            }
            let plain = match known.based(below) {
                Some(_) => self.plain_type(Ty::Class(below)),
                None => Ty::Class(below),
            };
            let Ty::Class(plain) = plain else { return false };
            wanted.iter().any(|wanted| match *wanted {
                Ty::Type(class) => plain != below && is_one_of(plain, class),
                Ty::BuiltIn(Builtin::Dict) if is_pattern => known.above(plain).any(|above| self.is_mapping(above)),
                Ty::BuiltIn(Builtin::Dict) => known.classes[plain as usize].is_dictionary,
                _ => false,
            })
        };
        let all = known.alternatives(ty).into_iter().filter_map(|ty| known.class_number(ty));
        let mut found: Vec<u16> = all.flat_map(|above| known.family(above)).filter(is_it).collect();
        found.sort();
        found.dedup();
        if !found.is_empty() {
            self.out.asked_too.insert(classes, found.into_iter().map(Ty::Type).collect());
        }
    }

    /// Whether Python has a class below `dict` because of one of the library.
    pub(crate) fn is_below_dict(&self, class: u16) -> bool {
        let known = &self.out.known;
        let plain = known.class_number(self.plain_type(Ty::Class(class))).unwrap_or(class);
        [class, plain]
            .into_iter()
            .any(|class| known.above(class).any(|above| known.classes[above as usize].is_dictionary))
    }

    fn name_of_class(&self, class: u16) -> &str {
        self.tree.name(self.tree.classes[class as usize].name)
    }

    /// Whether a class of the library has the pattern `{key: value}` in Python.
    fn is_mapping(&self, class: u16) -> bool {
        self.own_dict(class).is_some() || self.is_from_library(class) && self.name_of_class(class) == "UserDict"
    }

    /// The class of an object that can be there and that has the pattern of a sequence in Python,
    /// while it isn't a list or a tuple here.
    pub(crate) fn other_sequence(&self, ty: Ty) -> Option<Ty> {
        const NAMES: [&str; 4] = ["deque", "UserList", "array", "memoryview"];
        let known = &self.out.known;
        let is_one = |above: u16| {
            known.range == Some(above) || self.is_from_library(above) && NAMES.contains(&self.name_of_class(above))
        };
        let has_it = |class: u16| {
            let plain = known.based(class).map(|_| self.plain_type(Ty::Class(class)));
            let kind = plain.and_then(|plain| known.kind(plain));
            if matches!(plain, Some(Ty::Tuple(_))) || matches!(kind, Some(Kind::List | Kind::Tuple)) {
                return true;
            }
            let above = plain.and_then(|plain| known.class_number(plain)).unwrap_or(class);
            known.above(above).any(is_one)
        };
        let all = known.alternatives(ty).into_iter().filter_map(|ty| known.class_number(ty));
        let mut all = all.flat_map(|class| known.family(class));
        all.find(|&class| !self.tree.is_only_base(class.into()) && has_it(class)).map(Ty::Class)
    }

    /// Lets an object below a class like a dictionary stand for one of that, for `dict(...)` and
    /// the like. Python asks it for its keys and then for each value.
    pub(crate) fn plain_dict(&mut self, id: ExprId) {
        let ty = self.out.types[id.index()];
        let (true, Ty::Class(_)) = (self.is_based(ty), self.plain_type(ty)) else { return };
        if let Ty::Class(_) = self.plain_for(id, &[Sym::ITER, Sym::GET_ITEM])
            && self.is_based(self.out.types[id.index()])
        {
            let what = format!("a dictionary of {}, which says itself what is in it, is", self.a(ty));
            let object = self.source.snippet(self.tree.span(id));
            let help = format!("`{{key: {object}[key] for key in {object}}}` makes one");
            self.report(Diagnostic::unsupported(&what, self.tree.span(id)).help(help));
            self.plain(id);
        }
    }

    /// Whether a method of the library is only there for `super()`, so that another one in its place
    /// doesn't have to work like it.
    pub(crate) fn is_only_for_super(&self, method: u32) -> bool {
        const ASKED: [Sym; 5] = [Sym::MISSING_ITEM, Sym::REPR, Sym::STR, Sym::HASH, Sym::EQ];
        self.is_from_base(method) && !ASKED.contains(&self.name_of_first(method)) || self.is_init_form(method)
    }

    /// `super().append(item)`, where the base only has the method from its built-in type.
    pub(crate) fn super_as_plain(&mut self, object: ExprId, class: u16, name: Sym, args: &[Arg]) -> bool {
        // `super().__lt__(other)`, where the other one is of the built-in type itself.
        let is_order = matches!(name, Sym::EQ | Sym::NE | Sym::LT | Sym::LE | Sym::GT | Sym::GE);
        let other = args.first().filter(|_| is_order).map(|other| self.value(other.value));
        let known = &self.out.known;
        let Some(base) = known.classes[class as usize].base else { return false };
        let is_object = self
            .current
            .is_some_and(|function| matches!(self.code_of(function).kind, MethodKind::Object | MethodKind::Property));
        if known.based(base).is_none() {
            return false;
        }
        let plain = self.plain_type(Ty::Class(base));
        let is_other = |other: Ty| match name {
            Sym::EQ | Sym::NE => other != Ty::Unknown && !known.fits(other, Ty::Class(base)),
            _ => other == plain,
        };
        let is_plain = other.is_some_and(is_other) && !matches!(plain, Ty::Class(_));
        let has_own = known.classes[base as usize].method(name).is_some_and(|own| !is_plain || !self.is_from_base(own));
        if has_own || !is_object || name == Sym::DUNDER_INIT || !self.plain_has(plain, name) {
            return false;
        }
        if let Some(other) = other
            && self.out.known.alternatives(other).iter().any(|&ty| self.is_based(ty))
        {
            // The operator would ask that object, and Python doesn't here.
            let what = format!("this method for {} is", self.a(other));
            let help = "find out first what it is, for example with `isinstance` and the name of the class";
            self.report(Diagnostic::unsupported(&what, self.tree.span(args[0].value)).help(help));
            self.out.types[object.index()] = Ty::Unknown;
            return true;
        }
        // The method can become an operator.
        self.lessons.plain_supers.insert(object);
        self.stands_as_base(object, class);
        true
    }

    /// Lets `super()` stand for what a class has as its base.
    pub(crate) fn stands_as_base(&mut self, object: ExprId, class: u16) -> Ty {
        let known = &self.out.known;
        let Some((base, method)) = known.classes[class as usize].base.and_then(|base| Some((base, known.based(base)?)))
        else {
            return Ty::Unknown;
        };
        let plain = self.plain_type(Ty::Class(base));
        self.note_call(object, method);
        self.out.plain.insert(object, (Plain::By(method), Ty::Class(base)));
        self.out.types[object.index()] = plain;
        plain
    }

    /// Whether what an object stands for has a method.
    fn plain_has(&self, plain: Ty, name: Sym) -> bool {
        match plain {
            Ty::Class(plain) => self.out.known.classes[plain as usize].method(name).is_some(),
            _ => self.is_built_in(plain, self.tree.symbols.name(name)),
        }
    }

    /// Whether an object has a method because its built-in type has it.
    pub(crate) fn has_as_plain(&self, ty: Ty, name: Sym) -> bool {
        let plain = self.plain_type(ty);
        let is_outside = |of: Builtin| self.has_method_outside(of, self.tree.symbols.name(name));
        self.plain_has(plain, name) || type_outside(plain).is_some_and(is_outside)
    }

    /// Whether a built-in type has a method that others have only from `object`, which comes after all
    /// other bases.
    pub(crate) fn has_before_object(&self, plain: Ty, name: Sym) -> bool {
        let is_bytes = matches!(self.out.known.kind(plain), Some(Kind::Bytes | Kind::ByteArray));
        match self.tree.symbols.name(name) {
            "__str__" => plain == Ty::Str || is_bytes,
            "__format__" => plain == Ty::Str || plain.is_number() || self.out.known.is_complex(plain),
            "__reversed__" => plain != Ty::Str && !is_bytes && !self.out.known.is_tuple(plain),
            _ => true,
        }
    }

    /// Whether the class of an object, or one below it, has its own method instead of one of its
    /// built-in type.
    pub(crate) fn has_other(&self, object: ExprId, name: Sym) -> bool {
        let ty = self.out.known.sure(self.out.types[object.index()]);
        self.is_based(ty) && self.any_own(ty, name)
    }

    /// Whether any object of a type can have its own method with this name.
    pub(crate) fn any_own(&self, ty: Ty, name: Sym) -> bool {
        self.first_own(ty, name).is_some()
    }

    /// The first class that has it, and the method.
    fn first_own(&self, ty: Ty, name: Sym) -> Option<(u16, u32)> {
        let known = &self.out.known;
        let own = |class: u16| {
            let method = known.classes[class as usize].method(name).filter(|&method| !self.is_from_base(method));
            method.map(|method| (class, method))
        };
        let classes = known.alternatives(ty).into_iter().filter_map(|ty| known.class_number(ty));
        classes.flat_map(|class| known.family(class)).find_map(own)
    }

    /// Says that only some objects of a type have their own method with this name, and that nothing
    /// can call the right one here.
    pub(crate) fn cant_ask_for_own(&mut self, object: ExprId, name: Sym, ty: Ty) {
        let what = format!("calling `{}` of {} that can have its own is", self.tree.symbols.name(name), self.a(ty));
        let mut problem = Diagnostic::unsupported(&what, self.member_span(object, name));
        if let Some((class, method)) = self.first_own(ty, name) {
            let class = self.out.known.name(Ty::Class(class));
            let place = self.tree.name_span(self.code_of(method).name);
            let help = format!("find out first whether it is one, with `isinstance` and `{class}`");
            problem = problem.also(place, format!("`{class}` has its own")).help(help);
        }
        self.report(problem);
    }

    /// The classes below that of an object which have their own method instead of the one that it has
    /// itself, or that its built-in type has. Tests can have said that it is none of them.
    pub(crate) fn replacing(&mut self, object: ExprId, name: Sym) -> Vec<Ty> {
        let Ty::Class(class) = self.out.types[object.index()] else { return vec![] };
        self.replacing_of(object, class, name)
    }

    /// The same for an object that stands for its built-in value already, and has this class.
    pub(crate) fn replacing_of(&mut self, object: ExprId, class: u16, name: Sym) -> Vec<Ty> {
        let known = &self.out.known;
        let own = |class: u16| known.classes[class as usize].method(name).filter(|&m| !self.is_from_base(m));
        // A union of some of them counts as a class too, but no object has it.
        let is_real = |&below: &u16| !known.is_union(Ty::Class(below));
        let others: Vec<u16> = known.family(class).filter(is_real).filter(|&below| own(below) != own(class)).collect();
        // Calling the method of one of them also finds those further below.
        let is_first = |&below: &u16| !known.above(below).skip(1).any(|above| others.contains(&above));
        let mut all: Vec<Ty> = others.iter().copied().filter(is_first).map(Ty::Class).collect();
        let is_split = self.current.is_some_and(|function| self.code_of(function).remarks.is_split);
        // Whatever runs in between can put another object into any other place.
        let is_own = self.is_own_variable(object);
        let mut is_out = |ty: &Ty| {
            is_own && matches!(*ty, Ty::Class(class) if self.is_known(object, narrow::What::IsNot(Ty::Type(class))))
        };
        if is_split {
            // Such a function asks for them one after the other.
            let last = all.iter().rposition(&mut is_out);
            all.drain(..last.map_or(0, |last| last + 1));
        } else {
            all.retain(|ty| !is_out(ty));
        }
        all
    }

    /// Whether a call of a method has to find out first which of these classes an object has.
    pub(crate) fn has_replaced(&mut self, object: ExprId, name: Sym) -> bool {
        let Ty::Class(class) = self.out.types[object.index()] else { return false };
        // Every other class has a place for the method, in which the one of the object is.
        self.is_based(Ty::Class(class))
            && self.out.known.classes[class as usize].member(name).is_none()
            && !self.replacing(object, name).is_empty()
    }

    /// Lets an object stand for what its class has as its base, where only that is wanted. Nothing
    /// there would call a method that the class has instead of one of the built-in type.
    pub(crate) fn stands_for(&mut self, id: ExprId, wanted: Ty) -> bool {
        let ty = self.out.types[id.index()];
        if self.out.known.is_any(self.out.known.sure(wanted)) {
            // It keeps what it gets.
            return false;
        }
        if self.out.known.is_union(ty)
            && let Some(plain) = self.common_base(ty)
            && self.out.known.fits(plain, wanted)
            && !self.out.known.fits(ty, wanted)
        {
            // One that already is what is wanted keeps all it has.
            let all = self.out.known.alternatives(ty).into_iter().filter(|&ty| self.is_based(ty));
            let classes: Vec<u16> = all.filter_map(|ty| self.out.known.class_number(ty)).collect();
            let is_free = classes.iter().all(|&class| self.own_instead(class).is_none());
            if is_free {
                // A comparison in the library only looks at them.
                let current = self.current.map(|function| self.code_of(function));
                let is_library = self.source.is_built_in(self.tree.span(id));
                if !is_library || current.is_none_or(|code| code.name.sym != Sym::EQ) {
                    self.handed.extend(classes);
                }
                self.all_plain(id, ty, plain);
            }
            return is_free;
        }
        let Ty::Class(class) = self.out.known.sure(ty) else { return false };
        let plain = self.plain_type(Ty::Class(class));
        if !self.is_based(Ty::Class(class))
            || !self.out.known.fits(plain, wanted)
            || self.out.known.fits(ty, wanted)
            || self.own_instead(class).is_some() && !self.is_viewed(id)
            || ty != Ty::Class(class) && !matches!(wanted, Ty::Maybe(_))
        {
            return false;
        }
        self.plain_or_none(id);
        self.handed.push(class);
        true
    }

    /// Whether this is the dictionary behind what `keys`, `values`, `items`, `iter` or `reversed`
    /// gives. Those go over what is in it, whatever other methods its class has.
    fn is_viewed(&self, id: ExprId) -> bool {
        const VIEWS: [&str; 10] = [
            "dict_keys",
            "dict_values",
            "dict_items",
            "iter",
            "reversed",
            "_iter_of",
            "_reversed_of",
            "_keys_of",
            "_values_of",
            "_items_of",
        ];
        let is_view = |callee: Sym| {
            let name = match self.out.scope.get(callee) {
                Use::Class(class) => self.tree.classes[class as usize].name,
                Use::Function(function) => self.tree.functions[function as usize].name,
                _ => return false,
            };
            VIEWS.contains(&self.tree.name(name)) && self.source.file_of(name.at) == Source::FUNCTIONS
        };
        self.tree.exprs.iter().any(|expr| match *expr {
            Expr::Call { callee, args } => {
                self.tree.args[args.range()].iter().any(|arg| arg.value == id) && is_view(callee)
            }
            _ => false,
        })
    }

    /// Says that a sequence with its own `__iter__` or the like has no pattern yet.
    pub(crate) fn has_own_pattern(&mut self, id: ExprId, value: ExprId) -> bool {
        let ty = self.out.known.sure(self.out.types[value.index()]);
        if !self.is_based(ty) || !self.has_own(ty, &[Sym::ITER, Sym::LEN, Sym::GET_ITEM]) {
            return false;
        }
        let what = format!("the pattern of a sequence for {}, which says itself what is in it, is", self.a(ty));
        self.report(Diagnostic::unsupported(&what, self.tree.span(id)).help("`list(...)` makes a list of it"));
        true
    }

    /// A method that a class or one below it has instead of one of the built-in type.
    pub(crate) fn own_instead(&self, class: u16) -> Option<(u16, u32)> {
        let known = &self.out.known;
        let plain = self.plain_type(Ty::Class(class));
        known.family(class).find_map(|class| {
            let is_own = |&(name, method): &(Sym, u32)| {
                let text = self.tree.symbols.name(name);
                let is_free = matches!(name, Sym::DUNDER_INIT | Sym::CALL | Sym::ENTER | Sym::EXIT | Sym::BASED);
                let is_special = text.starts_with("__") && text.ends_with("__") && !is_free;
                !self.is_from_base(method) && (is_special || self.plain_has(plain, name))
            };
            let method = known.classes[class as usize].methods.iter().find(|method| is_own(method))?;
            Some((class, method.1))
        })
    }

    /// Explains why an object can't stand for what its class has as its base.
    pub(crate) fn not_plain(&self, id: ExprId, wanted: Ty) -> Option<Diagnostic> {
        let ty = self.out.known.sure(self.out.types[id.index()]);
        let Ty::Class(class) = ty else { return None };
        if !self.is_based(ty) || !self.out.known.fits(self.plain_type(ty), wanted) {
            return None;
        }
        let (own, method) = self.own_instead(class)?;
        let name = self.tree.functions[method as usize].name;
        let what = format!("{} where {} is wanted is", self.a(ty), self.a(wanted));
        let label = format!("`{}` has its own", self.out.known.name(Ty::Class(own)));
        let problem = Diagnostic::unsupported(&what, self.tree.span(id)).also(self.tree.name_span(name), label);
        Some(problem.help(format!("take {} there, so that it calls this method", self.a(ty))))
    }

    /// Notes that something asks for the class of a value, or only whether it is `wanted`.
    pub(crate) fn asks_class(&mut self, id: ExprId, ty: Ty, wanted: Option<Ty>) {
        if self.clues.is_none() && !self.source.is_built_in(self.tree.span(id)) {
            self.class_asked.push((id, ty, wanted));
        }
    }

    /// An object that went where its base is wanted has lost its class there.
    pub(crate) fn check_handed(&mut self) {
        let mut handed = std::mem::take(&mut self.handed);
        handed.sort_unstable();
        handed.dedup();
        for (id, ty, wanted) in std::mem::take(&mut self.class_asked) {
            let known = &self.out.known;
            let can_be = |&&class: &&u16| {
                let plain = self.plain_type(Ty::Class(class));
                known.alternatives(ty).into_iter().any(|ty| ty == plain)
                    && wanted.is_none_or(|wanted| known.fits(Ty::Class(class), wanted))
            };
            let Some(&class) = handed.iter().find(can_be) else { continue };
            let asks_id = matches!(self.tree[id], Expr::Call { callee, .. } if callee == Sym::of(Builtin::Id));
            let asked = if asks_id { "the address" } else { "the class" };
            let what = format!("asking for {asked} of {} that can be {} is", self.a(ty), self.a(Ty::Class(class)));
            let help = format!("take `{}` where it is known to be one", known.name(Ty::Class(class)));
            self.report(Diagnostic::unsupported(&what, self.tree.span(id)).help(help));
        }
    }

    /// Whether a method is one that the library has for all classes with a built-in type as their
    /// base.
    pub(crate) fn is_from_base(&self, method: u32) -> bool {
        self.tree.functions[method as usize].class.is_some_and(|class| self.tree.is_only_base(class))
    }
}

/// The type whose methods the library has as functions, for a value that is no object.
pub(crate) fn type_outside(ty: Ty) -> Option<Builtin> {
    match ty {
        Ty::Str => Some(Builtin::Str),
        Ty::Int | Ty::Bool => Some(Builtin::Int),
        Ty::Float => Some(Builtin::Float),
        _ => None,
    }
}

impl Checked {
    /// Whether a class below `dict` says itself what its items are.
    pub fn has_own_items(&self, tree: &Tree, class: u16) -> bool {
        self.known.classes[class as usize].methods.iter().any(|method| tree.symbols.name(method.0) == "items")
    }
}

//! Classes that get to a place for `object` or `Any`: `x: Any = list`. There, a class is an object of
//! the library that knows its number and its names. There is one of them for each class.

use crate::by_name::{How, Known, Named, OBJECT, Parts, What, is_special};
use crate::unclear::{Supply, supplied};
use crate::walk::Checker;
use crate::written::Asked;
use crate::{Ty, Types, Use};
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, Builtin, ClassKind, Do, Expr, ExprId, Name, Param, Say, Sym, Tree, listed};

/// What the library has for that.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct HeldClass {
    /// The class of these objects.
    pub class: u16,
    /// `None`, or one of these objects.
    pub maybe: Ty,
    /// The function that finds or makes the one for a class.
    pub maker: u32,
    /// The function that knows the name of the class of a class.
    pub namer: u32,
    /// The function that knows the module of that class.
    pub finder: u32,
    /// The function that finds the class of a class.
    pub typer: u32,
}

impl Types {
    /// Whether a value certainly is such an object.
    pub fn is_held(&self, ty: Ty) -> bool {
        self.held.is_some_and(|held| ty == Ty::Class(held.class))
    }

    /// Whether a class of the library has a name that no program knows.
    pub fn is_hidden_class(&self, tree: &Tree, class: u16) -> bool {
        u32::from(class) < tree.prelude.classes && tree.name(tree.classes[class as usize].name).starts_with('_')
    }

    /// Whether a value can be such an object.
    fn can_be_held(&self, ty: Ty) -> bool {
        self.anything(ty).is_some() || self.alternatives(ty).into_iter().any(|ty| self.is_held(ty))
    }
}

impl Checker<'_, '_> {
    pub(crate) fn find_held(&mut self) -> Option<HeldClass> {
        let (tree, count) = (self.tree, self.tree.prelude.classes as usize);
        let is_it = |class: &typhon_syntax::Class| {
            tree.name(class.name) == "type" && self.source.file_of(class.name.at) == Source::VALUES
        };
        let class = tree.classes[..count].iter().position(is_it)? as u16;
        let maybe = self.out.known.maybe_object(class);
        let find = |name| self.library_function(name, Source::VALUES);
        Some(HeldClass {
            class,
            maybe,
            maker: find("_held_class")?,
            namer: find("_kind_of_held")?,
            finder: find("_module_of_held")?,
            typer: find("_type_of_held")?,
        })
    }

    /// The type of an expression that is a class, whatever it was taken for so far.
    fn class_in(&self, id: ExprId) -> Option<Ty> {
        match (self.out.types[id.index()], self.tree[id]) {
            // It can be taken for the function that makes its objects already.
            (ty, Expr::Name(name)) if matches!(ty, Ty::Lambda(_)) || self.out.known.is_function(ty) => {
                match self.locals.resolve(&self.out.scope, name) {
                    Use::Class(class) => Some(Ty::Type(class)),
                    Use::Builtin(builtin) if Types::is_type(builtin) => Some(Ty::BuiltIn(builtin)),
                    _ => None,
                }
            }
            (ty @ (Ty::Type(_) | Ty::BuiltIn(_) | Ty::ClassOf(_)), _) => Some(ty),
            (ty @ Ty::Maybe(_), _) if matches!(self.out.known.sure(ty), Ty::ClassOf(_)) => Some(ty),
            (Ty::Mixed, _) => self.typed_value(id).map(|_| Ty::Mixed),
            _ => None,
        }
    }

    /// Whether something that is written out has a class somewhere in it.
    pub(crate) fn has_class_in(&self, id: ExprId) -> bool {
        match self.tree[id] {
            Expr::Tuple(items) | Expr::List(items) | Expr::Set(items) | Expr::Dict(items) => {
                self.tree.items[items.range()].iter().any(|&item| self.has_class_in(item))
            }
            _ => self.class_in(id).is_some(),
        }
    }

    /// Puts the object for a class in its place, if this is a class.
    pub(crate) fn hold(&mut self, id: ExprId) {
        let Some(found) = self.class_in(id) else { return };
        self.lessons.hold_name(id);
        let Some(held) = self.out.known.held else { return self.lacks_held(id) };
        [held.maker, held.namer, held.finder, held.typer].into_iter().for_each(|function| self.note_use(id, function));
        self.note_held(id, found);
        self.out.held.insert(id, found);
        let object = Ty::Class(held.class);
        self.out.types[id.index()] = if let Ty::Maybe(_) = found { self.out.known.maybe(object) } else { object };
    }

    /// Asks for what the library has for that, which it has once the program is read again.
    pub(crate) fn lacks_held(&mut self, id: ExprId) {
        self.source.need_classes();
        self.report(Diagnostic::unsupported("a class in an `Any` is", self.tree.span(id)));
        self.out.types[id.index()] = Ty::Unknown;
    }

    /// The type of a key that is written out in a dictionary or a set. A class is never a function there.
    pub(crate) fn as_key(&mut self, id: ExprId) -> Ty {
        if matches!(self.tree[id], Expr::Name(_) | Expr::Call { .. }) {
            self.hold(id);
        }
        self.out.types[id.index()]
    }

    /// `left in right`, where one of them says that this is about classes. Returns the types of both.
    pub(crate) fn holds_items(&mut self, left: ExprId, right: ExprId) -> (Ty, Ty) {
        let known = &self.out.known;
        let [l, r] = [left, right].map(|side| self.out.types[side.index()]);
        if known.item(r).is_some_and(|item| known.can_be_held(item)) {
            self.hold(left);
        } else if known.can_be_held(l) {
            self.hold_all(right);
        }
        (self.out.types[left.index()], self.out.types[right.index()])
    }

    /// Puts such objects into something that is written out, if all of it is classes.
    fn hold_all(&mut self, id: ExprId) {
        let (Expr::Tuple(items) | Expr::List(items) | Expr::Set(items)) = self.tree[id] else { return };
        let items = &self.tree.items[items.range()];
        if items.is_empty() || !items.iter().all(|&item| self.class_in(item).is_some()) {
            return;
        }
        items.iter().for_each(|&item| self.hold(item));
        let parts: Vec<Ty> = items.iter().map(|item| self.out.types[item.index()]).collect();
        self.out.types[id.index()] = match self.tree[id] {
            Expr::Tuple(_) => self.out.known.tuple_of(parts),
            Expr::List(_) => self.out.known.list_of(parts[0]),
            _ => self.out.known.set_of(parts[0]),
        };
    }

    /// Puts a class in a place for a `type`, or such an object in a place for a class. Returns whether
    /// there is nothing left to do.
    pub(crate) fn adopt_held(&mut self, id: ExprId, wanted: Ty) -> bool {
        let known = &self.out.known;
        if known.any_class.is_none() && known.held.is_none() {
            return false;
        }
        let all = known.alternatives(wanted);
        let found = self.out.types[id.index()];
        let is_held = known.is_held(known.sure(found));
        let holds = all.iter().any(|&ty| known.is_held(ty));
        if all.len() > 1 && all.iter().any(|&ty| known.item(ty).is_some_and(|item| known.is_held(item))) {
            self.hold_all(id);
        }
        if holds {
            self.hold(id);
            return false;
        }
        let known = &self.out.known;
        if known.any_class.is_some_and(|class| all.contains(&Ty::ClassOf(class))) {
            let is_other = matches!(self.class_in(id), Some(Ty::BuiltIn(_) | Ty::Mixed));
            if is_other || is_held || known.is_any(found) {
                self.source.hold_types();
                self.lacks_held(id);
                return true;
            }
        }
        let is_cast = is_held && all.iter().any(|ty| matches!(ty, Ty::ClassOf(_)));
        if is_cast {
            self.adopt_any(id, wanted);
        }
        is_cast
    }

    /// `isinstance(value, kind)`, where the running program has to know what `kind` is.
    pub(crate) fn is_held_instance(&mut self, id: ExprId, value: ExprId, kind: ExprId) -> Option<Ty> {
        self.asks_held(id, &[value, kind], ["_is_instance", "_is_instance_of_any"], kind)
    }

    /// The same for `issubclass(one, kind)`.
    pub(crate) fn is_held_subclass(&mut self, id: ExprId, one: ExprId, kind: ExprId) -> Option<Ty> {
        let names = ["_is_subclass", "_is_subclass_of_any"];
        let found = self.asks_held(id, &[one, kind], names, one);
        found.or_else(|| self.asks_held(id, &[one, kind], names, kind))
    }

    /// Asks the first of these functions if a value is certainly the object for a class, and the
    /// second one if it is an `Any`.
    fn asks_held(&mut self, id: ExprId, args: &[ExprId], names: [&str; 2], held: ExprId) -> Option<Ty> {
        let ty = self.out.types[held.index()];
        // `isinstance` also takes a tuple, which can be there instead of a single class.
        let known = &self.out.known;
        let items = known.alternatives(ty).into_iter().filter_map(|ty| known.item(ty));
        let mut items = items.filter(|_| held == args[1]);
        let has_types = items.clone().any(|item| matches!(item, Ty::ClassOf(_)));
        let has_rows = has_types || items.any(|item| known.is_held(item));
        let is_any = has_rows || args.iter().any(|arg| self.out.known.is_any(self.out.types[arg.index()]));
        if self.out.known.is_any(ty) {
            self.source.need_classes();
        } else if has_types {
            self.source.hold_types();
        } else if has_rows {
            // The library looks into the tuple.
        } else if !self.out.known.can_be_held(ty) || self.out.known.anything(ty).is_some() {
            return None;
        }
        let name = names[is_any as usize];
        if has_types || self.library_function(name, Source::VALUES).is_none() {
            // The library has it once the program is read again.
            self.source.need_any();
            self.report(Diagnostic::unsupported("asking for one of several classes is", self.tree.span(id)));
            return Some(Ty::Bool);
        }
        self.becomes_library_call_with(id, name, Source::VALUES, args)?;
        Some(Ty::Bool)
    }

    /// The same for one side of a comparison, if the other one can be such an object.
    pub(crate) fn holds_compared(&mut self, side: ExprId, other: ExprId) -> bool {
        let can_be = |id: ExprId| self.out.known.can_be_held(self.out.types[id.index()]);
        // The class of a class is one that only its object knows.
        let is_kind = |id: ExprId| self.out.known.held.is_some() && self.typed_value(id).is_some_and(can_be);
        let is_compared = (can_be(other) || is_kind(side) || is_kind(other)) && self.class_in(side).is_some();
        if is_compared {
            self.hold(side);
        }
        is_compared
    }

    /// Remembers which classes there are objects for.
    fn note_held(&mut self, id: ExprId, found: Ty) {
        let of = self.typed_value(id).map(|value| self.out.types[value.index()]);
        for ty in self.out.known.alternatives(of.unwrap_or(found)) {
            let classes = match ty {
                Ty::Class(_) if of.is_none() || self.out.known.is_function(ty) || self.out.known.is_held(ty) => vec![],
                Ty::Class(class) | Ty::ClassOf(class) => {
                    let is_written = |&class: &u16| self.out.known.classes[class as usize].kind == ClassKind::Written;
                    self.out.known.family(class).filter(is_written).map(Ty::Type).collect()
                }
                Ty::Type(_) | Ty::BuiltIn(_) => vec![ty],
                _ => self.out.known.builtin_of(ty).map(Ty::BuiltIn).into_iter().collect(),
            };
            for class in classes {
                if !self.lessons.held.contains(&class) {
                    self.lessons.held.push(class);
                    self.lessons.is_new = true;
                }
            }
        }
    }

    /// Whether some class that there is an object for has this attribute. With `is_called`, it has to
    /// be one that can be called through the class.
    pub(crate) fn is_in_held(&self, name: Sym, is_called: bool) -> bool {
        let name = Named::Exactly(self.tree.symbols.name(name).into());
        let is_right = |known: &Known| !is_called || !self.is_plain_method(known);
        self.held_classes().any(|class| {
            self.known_names(class, &name).iter().any(is_right) || !self.members_by_name(class, &name).is_empty()
        })
    }

    /// The classes of the program and of the library that there are objects for.
    fn held_classes(&self) -> impl Iterator<Item = u16> {
        self.lessons.held.iter().filter_map(|ty| if let Ty::Type(class) = *ty { Some(class) } else { None })
    }

    /// Whether `object.name` is for the function above to find, because `object` can be such an object.
    pub(crate) fn reads_held(&self, object: Ty, name: Sym) -> bool {
        let can_be = |ty: Ty| self.out.known.alternatives(ty).into_iter().any(|ty| self.out.known.is_held(ty));
        !is_special(self.tree.symbols.name(name)) && can_be(object) && self.is_in_held(name, false)
    }

    /// Whether what is found in such an object can be a function.
    pub(crate) fn gives_method_of_held(&self, asked: &Asked) -> bool {
        self.held_classes().any(|class| self.known_names(class, &asked.name).iter().any(Known::is_method))
    }

    /// Asks one class after the other whether it is the one, and does what `parts` say with its
    /// attribute.
    pub(crate) fn code_for_held(&mut self, asked: &Asked, parts: &Parts) -> Vec<Do> {
        let mut body = vec![];
        for class in self.lessons.held.clone() {
            let (name, then) = match class {
                Ty::BuiltIn(builtin) => {
                    let names = listed::of_type(builtin.name()).unwrap_or_default();
                    let has_it = names.into_iter().any(|name| asked.name.can_be(name));
                    let what = format!("reading this attribute of `{}` as an `Any`", builtin.name());
                    (Sym::of(builtin), if has_it { vec![self.refuse_by_name(&what)] } else { vec![] })
                }
                Ty::Type(class) => {
                    let mut takes = asked.takes.clone();
                    takes[0] = Ty::Type(class);
                    let asked = Asked { takes, ..asked.clone() };
                    let mut found = vec![];
                    for known in self.names_for(asked.how, class, &asked.name) {
                        found.extend(self.code_by_name(parts, class, &known, &asked));
                    }
                    found.extend(self.code_for_member(parts, class, &asked.name));
                    (self.out.known.classes[class as usize].name.sym, found)
                }
                _ => unreachable!("only classes are among them"),
            };
            if !then.is_empty() {
                body.push(Do::If(OBJECT.is(Say::Name(name)), then));
            }
        }
        if asked.name.can_be_special() {
            body.extend(self.special_of_held(parts));
        }
        body.push(match parts.what {
            What::Has => Do::Return(Say::Bool(false)),
            What::GetOr => Do::Return(parts.last.clone()),
            _ => {
                let args = vec![OBJECT.attribute(Sym::DUNDER_NAME), parts.name.clone()];
                Do::Say(Say::Call(self.library_name("_missing_in_class"), args))
            }
        });
        body
    }

    /// What to say about a name that Python itself gives to all classes, if one of them can be here.
    pub(crate) fn is_of_held(&self, id: ExprId, name: Sym) -> Option<Diagnostic> {
        if let Some(whole) = self.held_classes().find_map(|class| self.nested_class(Ty::Class(class), name)) {
            let problem = Diagnostic::unsupported("a class of a class in an `Any` is", self.tree.span(id));
            return Some(problem.help(format!("`{whole}` is the same class")));
        }
        let name = self.tree.symbols.name(name);
        let is_known = name == "__doc__" || listed::TYPE.split(' ').any(|known| known == name);
        let is_one = is_known && !self.lessons.held.is_empty();
        let what = format!("`{name}` of a class in an `Any` is");
        let help = "`__name__`, `__qualname__` and `__module__` work";
        is_one.then(|| Diagnostic::unsupported(&what, self.tree.span(id)).help(help))
    }

    /// Reports an attribute that isn't read, if a class in an `Any` has it. Returns whether it did.
    pub(crate) fn changes_held(&mut self, object: ExprId, name: Sym, ty: Ty) -> bool {
        let can_be = self.out.known.is_any(ty) && !self.lessons.held.is_empty();
        let has_it = can_be || self.reads_held(ty, name);
        if has_it {
            let what = format!("changing `{}` of a class in an `Any` is", self.tree.symbols.name(name));
            self.report(Diagnostic::unsupported(&what, self.member_span(object, name)));
        }
        has_it
    }

    /// What happens with the names that Python gives to all classes.
    fn special_of_held(&self, parts: &Parts) -> Vec<Do> {
        let is_among =
            |names: String| Say::Call(self.library_name("_is_among"), vec![parts.name.clone(), Say::Text(names)]);
        let mut all = vec![];
        for name in [Sym::DUNDER_NAME, Sym::DUNDER_QUALNAME, Sym::DUNDER_MODULE] {
            let found = match parts.what {
                What::Has => Say::Bool(true),
                _ => OBJECT.attribute(name),
            };
            all.push(Do::If(parts.name.clone().equals(self.tree.symbols.name(name)), vec![Do::Return(found)]));
        }
        let then = match parts.what {
            What::Has => Do::Return(Say::Bool(true)),
            _ => self.refuse_by_name("finding what Python itself gives a class by its name"),
        };
        all.push(Do::If(is_among([listed::TYPE, listed::OBJECT].join(" ")), vec![then]));
        all
    }

    /// The type of `value(...)` for such an object.
    pub(crate) fn make_held(&mut self, id: ExprId, ty: Ty, args: &[Arg]) -> Ty {
        let names = args.iter().map(|arg| arg.name.map_or("", |name| self.tree.name(name)).to_string()).collect();
        let mut takes = vec![ty];
        for arg in args {
            let ty = self.out.known.widened(self.out.types[arg.value.index()]);
            takes.push(ty);
        }
        let asked = Asked { what: What::Make, how: How::Hooked, name: Named::Like(names), takes };
        let Some((function, returns)) = self.function_for(asked, self.tree.span(id)) else { return Ty::Unknown };
        self.note_use(id, function);
        self.out.makes.insert(id, function);
        returns
    }

    /// Asks one class after the other whether it is the one, and calls it.
    pub(crate) fn code_to_make(&mut self, asked: &Asked) -> Vec<Do> {
        let Named::Like(names) = &asked.name else { unreachable!("each argument can have a name") };
        let mut body = vec![];
        for class in self.lessons.held.clone() {
            let (name, call) = match class {
                Ty::BuiltIn(builtin) => (Sym::of(builtin), self.made_of_built_in(builtin, names, &asked.takes[1..])),
                Ty::Type(class) => {
                    let call = self.made_of_class(class, names, &asked.takes[1..]);
                    (self.out.known.classes[class as usize].name.sym, call)
                }
                _ => unreachable!("only classes are among them"),
            };
            if let Some(call) = call {
                body.push(Do::If(OBJECT.is(Say::Name(name)), vec![Do::Return(call)]));
            }
        }
        body.push(self.refuse_by_name("calling this class as an `Any`"));
        body
    }

    /// The call of a class with these arguments, if it can take them.
    fn made_of_class(&self, class: u16, names: &[String], types: &[Ty]) -> Option<Say> {
        let (tree, known) = (self.tree, &self.out.known);
        let code = &tree.classes[class as usize];
        let is_plain = code.generic.is_none() && self.can_be_picked(class) && known.missing(tree, class).is_none();
        if !is_plain || code.members > 0 && self.finder_of(class).is_none() {
            return None;
        }
        let name = known.classes[class as usize].name.sym;
        if self.unicode_base(class).is_some() || known.is_group(tree, class) {
            return None;
        }
        if known.takes_anything(class) {
            let is_open = types.len() < 2 || !known.is_os_error(tree, class);
            let is_by_place = names.iter().all(String::is_empty) && is_open;
            let args = types.iter().enumerate().map(|(at, &ty)| argument(at, ty)).collect();
            return is_by_place.then_some(Say::Call(name, args));
        }
        let (params, wanted) = self.taken_by_class(class)?;
        let args: Vec<Arg> = names.iter().map(|name| self.arg_named(&params, name)).collect::<Option<_>>()?;
        let mut given = vec![None; args.len()];
        for (supply, wanted) in supplied(&params, &args)?.into_iter().zip(wanted) {
            let places = match supply {
                Supply::Given(place) => vec![place],
                Supply::Rest(places) => places,
                Supply::Default | Supply::Others => vec![],
            };
            for place in places {
                given[place] = Some(self.argument_for(place, types[place], wanted)?);
            }
        }
        let named = |(say, arg): (Option<Say>, &Arg)| {
            let say = say.expect("each argument has a parameter");
            arg.name.map_or(say.clone(), |name| Say::Named(name.sym, Box::new(say)))
        };
        Some(Say::Call(name, given.into_iter().zip(&args).map(named).collect()))
    }

    /// The call of a class that is built in.
    fn made_of_built_in(&self, builtin: Builtin, names: &[String], types: &[Ty]) -> Option<Say> {
        let has_base = matches!((builtin, types), (Builtin::Int, [Ty::Str, Ty::Int]));
        let most = match builtin {
            Builtin::Bytes | Builtin::ByteArray => 0,
            _ if has_base && matches!(&*names[1], "" | "base") => 2,
            _ => 1,
        };
        if names.len() > most || names.first().is_some_and(|name| !name.is_empty()) {
            return None;
        }
        // The items of a set can't be `Any`.
        if builtin == Builtin::Set && types.iter().any(|&ty| !self.goes_into(builtin, ty)) {
            return None;
        }
        let args = types.iter().enumerate().map(|(at, &ty)| match self.goes_into(builtin, ty) || has_base {
            true => argument(at, ty),
            // This way it raises what Python raises, if it is wrong.
            false => Say::Call(self.library_name("_as_any"), vec![argument(at, ty)]),
        });
        Some(Say::Call(Sym::of(builtin), args.collect()))
    }

    /// Whether a built-in class certainly makes an object of a value of this type.
    fn goes_into(&self, builtin: Builtin, ty: Ty) -> bool {
        let known = &self.out.known;
        let is_key = |ty: Ty| ty.is_number() || ty == Ty::Str;
        let item = if ty == Ty::Str { Some(ty) } else { known.item(ty).filter(|_| known.sure(ty) == ty) };
        match builtin {
            Builtin::Bool | Builtin::Str => true,
            Builtin::Int | Builtin::Float => is_key(ty),
            Builtin::List | Builtin::Tuple => item.is_some(),
            Builtin::Set => item.is_some_and(is_key),
            Builtin::Dict => {
                let pair = item.and_then(|item| known.parts(item));
                matches!(ty, Ty::Dict(_)) || pair.is_some_and(|pair| pair.len() == 2 && is_key(pair[0]))
            }
            _ => false,
        }
    }

    /// An argument with the name that the parameter has in the class.
    fn arg_named(&self, params: &[Param], name: &str) -> Option<Arg> {
        let param = |name: &str| params.iter().find(|param| self.tree.name(param.name) == name);
        let name: Option<Name> = if name.is_empty() { None } else { Some(param(name)?.name) };
        Some(Arg { name, value: ExprId::PLACEHOLDER })
    }

    /// An argument for a parameter with a type, which it may turn out to have.
    fn argument_for(&self, place: usize, found: Ty, wanted: Ty) -> Option<Say> {
        let known = &self.out.known;
        match known.fits(found, wanted) {
            true => Some(argument(place, found)),
            false if known.can_overlap(found, wanted) => {
                Some(Say::Call(self.library_name("_as_any"), vec![argument(place, found)]))
            }
            false => None,
        }
    }

    /// What a class takes, with the types.
    fn taken_by_class(&self, class: u16) -> Option<(Vec<Param>, Vec<Ty>)> {
        let (tree, known) = (self.tree, &self.out.known.classes[class as usize]);
        let init = if tree.classes[class as usize].members > 0 { self.finder_of(class) } else { known.init };
        let Some(function) = init else {
            let fields = &known.fields[..known.taken.unwrap_or(0) as usize];
            let types = fields.iter().map(|field| field.ty).collect::<Option<_>>()?;
            return Some((fields.iter().map(|field| field.as_param()).collect(), types));
        };
        let skip = usize::from(tree.functions[function as usize].class.is_some());
        let params = tree.params(&tree.functions[function as usize])[skip..].to_vec();
        let types = self.out.signatures[function as usize].params[skip..]
            .iter()
            .zip(&params)
            .map(|(&ty, param)| if param.takes_many() { self.out.known.item(ty).unwrap_or(Ty::Unknown) } else { ty });
        let types = types.collect();
        Some((params, types))
    }
}

/// The parameter of the function that calls the class, for the argument at some place.
fn argument(place: usize, ty: Ty) -> Say {
    if ty == Ty::None { Say::None } else { Say::Param(place + 1) }
}

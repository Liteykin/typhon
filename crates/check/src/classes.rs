//! Classes: what each of them has, and what it takes over from its base.

use crate::types::{Class, Field, Member};
use crate::walk::Checker;
use crate::{Kind, Ty, Types, Use, Variable};
use std::collections::HashMap;
use typhon_base::{Diagnostic, Source, Span, listed};
use typhon_syntax::{
    Arg, Base, BinaryOp, Builtin, ClassKind, Expr, ExprId, Given, Guard, Item, Like, MethodKind, Name, Param, Protocol,
    Stmt, StmtId, StmtKind, Sym, UnaryOp,
};

/// The object that an `__init__` is filling in.
pub(crate) struct Building {
    pub class: usize,
    /// The variable that stands for its first attribute.
    pub first: u32,
    /// For each attribute, how often `__init__` sets it, and where.
    pub sets: Vec<(u32, Option<ExprId>)>,
}

struct Needed {
    name: Sym,
    place: ExprId,
    /// Whether every call gets there.
    is_sure: bool,
}

/// What a method does with an object that doesn't have all of its attributes yet.
#[derive(Default)]
struct OnNew {
    /// The attributes that it surely sets.
    sets: Vec<Sym>,
    /// The attributes that it needs before that, and where.
    needs: Vec<Needed>,
    /// Whether it does something for which all of them have to be there.
    needs_all: bool,
}

impl<'t> Checker<'t, '_> {
    /// Gives names to functions and classes. Each class also gets a variable, which says from
    /// where on it exists.
    pub(crate) fn name_definitions(&mut self) {
        let tree = self.tree;
        for (index, function) in tree.functions.iter().enumerate().filter(|(_, f)| f.class.is_none()) {
            self.define(function.name, Use::Function(index as u32));
        }
        self.name_built_in();
        self.out.known.prelude = tree.prelude.classes as u16;
        self.out.known.has_exceptions = tree.prelude.has_exceptions;
        for (index, class) in tree.classes.iter().enumerate() {
            let variable = match self.lessons.unions.first_of(index as u16) {
                // It is there as soon as what it stands for is.
                Some(first) => self.out.known.classes[first as usize].variable,
                None => self.hide(class.name),
            };
            self.out.known.add_class(class, &tree.name_of_class(class.name), variable);
            if class.kind == ClassKind::Union {
                self.out.scope.set(class.name.sym, Use::Class(index as u16));
            } else if index >= tree.prelude.classes as usize {
                self.define(class.name, Use::Class(index as u16));
            } else if self.out.scope.get(class.name.sym) == Use::Nothing {
                self.out.scope.set(class.name.sym, Use::Class(index as u16));
            }
        }
        self.name_instances();
        self.name_bases();
        self.name_unions();
        for shared in &tree.shared {
            self.variable(shared.target);
        }
    }

    /// Some of Python's own functions are in the library. In every file, a name that nothing
    /// else has means them.
    fn name_built_in(&mut self) {
        let tree = self.tree;
        let functions = tree.functions[..tree.prelude.functions as usize].iter().enumerate();
        let functions = functions.filter(|(_, f)| !f.remarks.is_version && f.class.is_none());
        let functions = functions.map(|(index, f)| (f.name, Use::Function(index as u32)));
        let classes = tree.classes[..tree.prelude.classes as usize].iter().enumerate();
        let classes = classes.map(|(index, class)| (class.name, Use::Class(index as u16)));
        let is_built_in = |name: Name| {
            let is_hidden = || self.source.snippet(tree.name_span(name)).starts_with('_');
            matches!(self.source.file_of(name.at), Source::FUNCTIONS | Source::VALUES) && !is_hidden()
        };
        let mut meanings: HashMap<&str, Use> = HashMap::new();
        for (name, meaning) in classes.chain(functions).filter(|(name, _)| is_built_in(*name)) {
            meanings.entry(tree.name(name)).or_insert(meaning);
        }
        for sym in (0..tree.symbols.len() as u32).map(Sym) {
            if self.out.scope.get(sym) == Use::Nothing
                && let Some(&meaning) = meanings.get(tree.symbols.name(sym))
            {
                self.out.scope.set(sym, meaning);
            }
        }
    }

    /// Adds a variable that no name refers to.
    pub(crate) fn hide(&mut self, name: Name) -> u32 {
        self.variables.push(Variable::hidden(name));
        self.variables.len() as u32 - 1
    }

    fn define(&mut self, name: Name, meaning: Use) {
        let tree = self.tree;
        let (text, span) = (tree.name(name), tree.name_span(name));
        let what = |meaning: Use| match meaning {
            Use::Function(_) => "a function",
            Use::Class(_) => "a class",
            _ => "a variable",
        };
        let first = match self.out.scope.get(name.sym) {
            // A module can have its own meaning for what is built in.
            Use::Function(first) if first < tree.prelude.functions => {
                return self.out.scope.set(name.sym, meaning);
            }
            Use::Class(first) if u32::from(first) < tree.prelude.classes => {
                return self.out.scope.set(name.sym, meaning);
            }
            Use::Function(first) => tree.functions[first as usize].name,
            Use::Class(first) => tree.classes[first as usize].name,
            Use::Global(variable) => self.variables[variable as usize].name(),
            _ => return self.out.scope.set(name.sym, meaning),
        };
        let (old, new) = (what(self.out.scope.get(name.sym)), what(meaning));
        let first = tree.name_span(first);
        self.report(if old == new {
            let title = format!("`{text}` is defined twice");
            Diagnostic::new("E0304", title, span, "defined again here").also(first, "first defined here")
        } else {
            let title = format!("`{text}` is both {new} and {old}");
            Diagnostic::new("E0304", title, span, format!("{new} here")).also(first, format!("{old} here"))
        });
    }

    fn name_bases(&mut self) {
        let tree = self.tree;
        tree.wrong_bases.iter().for_each(|problem| self.report(problem.clone()));
        for (index, class) in tree.classes.iter().enumerate() {
            if class.base.is_none() && class.copy_of.is_none() || !self.enter_types(Item::Class(index as u32)) {
                continue;
            }
            // With several bases, those that are written and those that count aren't the same.
            let written = tree.written_bases(self.written_number(index as u16)).filter_map(|base| match base {
                Base::Class(name, _) => Some(name),
                _ => None,
            });
            let written: Vec<Name> = written.collect();
            let is_chained = class.copy_of.is_some() || written.len() > 1;
            if class.copy_of.is_none() && is_chained {
                written.into_iter().for_each(|name| _ = self.base(index, name));
            }
            let of = class.copy_of.and_then(|of| self.written_like(index as u32, of));
            self.out.known.classes[index].copy_of = of;
            let more = tree.more_bases.iter().filter(|base| base.0 as usize == index);
            let first = class.base.map(|name| (name, class.base_types));
            let mut bases: Vec<u16> = vec![];
            for (name, types) in first.into_iter().chain(more.map(|&(_, name, types)| (name, types))) {
                let base = if is_chained { self.chained(index, name) } else { self.base(index, name) };
                let Some(mut base) = base else { continue };
                if types.is_some() || tree.classes[base as usize].generic.is_some() {
                    match self.class_in_type(tree.name_span(name), base, types) {
                        Ty::Class(class) => base = class,
                        _ => continue,
                    }
                }
                bases.push(base);
            }
            let known = &mut self.out.known;
            if class.base.is_some() && !bases.is_empty() {
                known.classes[index].base = Some(bases.remove(0));
            }
            of.inspect(|&of| known.copied.insert(of.into()));
            known.classes[index].also = of.into_iter().chain(bases).collect();
            known.note_below(index as u16);
        }
        // The base of a generic class can come later than the class itself.
        self.out.known.classes.iter_mut().for_each(|class| class.below.clear());
        (0..tree.classes.len() as u16).for_each(|class| self.out.known.note_below(class));
        if let Some(any) = self.out.known.any_class {
            // Python only knows the class that the others are copies of.
            let is_other = |&class: &u16| {
                class != any
                    && tree.classes[class as usize].kind != ClassKind::Union
                    && self.written_number(class) == class.into()
            };
            self.out.known.classes[any as usize].below = (0..tree.classes.len() as u16).filter(is_other).collect();
        }
        self.note_wider_results();
    }

    /// What a base is that the parser put there for several others.
    fn chained(&self, index: usize, name: Name) -> Option<u16> {
        let classes = &self.tree.classes[..index.min(self.tree.prelude.classes as usize)];
        match classes.iter().position(|class| class.name.sym == name.sym) {
            Some(base) => Some(base as u16),
            None => match self.out.scope.get(name.sym) {
                Use::Class(base) => Some(base),
                _ => None,
            },
        }
    }

    /// The class that a copy stands for, with the same types.
    fn written_like(&mut self, copy: u32, of: u32) -> Option<u16> {
        let Some(generic) = self.tree.classes[of as usize].generic else { return Some(of as u16) };
        // A copy can have more of them, for the classes above it.
        let count = self.tree.generics[generic as usize].params.len();
        let types = self.lessons.instances.types(Item::Class(copy))?[..count].to_vec();
        let span = self.tree.name_span(self.tree.classes[of as usize].name);
        match self.class_with(span, generic, types) {
            Ty::Class(class) => Some(class),
            _ => None,
        }
    }

    /// The class that a name in the parentheses after `class` stands for.
    fn base(&mut self, index: usize, name: Name) -> Option<u16> {
        let tree = self.tree;
        let is_base = |class: &typhon_syntax::Class| class.name.sym == name.sym;
        let first = tree.classes[..index].iter().position(is_base).filter(|_| index < tree.prelude.classes as usize);
        let meaning = first.map_or_else(|| self.out.scope.get(name.sym), |first| Use::Class(first as u16));
        let title = match meaning {
            Use::Class(base) if self.written_number(base) < self.written_number(index as u16) => {
                let of_base = &tree.classes[base as usize];
                let file = self.source.file_of(of_base.name.at);
                // It makes objects of itself, where Python makes some of the class below it.
                let makes_its_own = || {
                    !Source::is_library(self.source.file_of(name.at))
                        && self.source.is_later(file, &format!("{}.__init_subclass__", tree.name(of_base.name)))
                };
                if of_base.is_final && Source::is_library(file) || makes_its_own() {
                    let what = format!("a class based on `{}` is", tree.name(of_base.name));
                    self.report(Diagnostic::unsupported(&what, tree.name_span(name)));
                } else if of_base.is_final {
                    let why = if of_base.members > 0 { "has members" } else { "is final" };
                    let title = format!("`{}` {why}, so no class can have it as its base", tree.name(name));
                    let problem = Diagnostic::new("E0304", title, tree.name_span(name), "");
                    self.report(problem.also(tree.name_span(of_base.name), "defined here"));
                }
                return Some(base);
            }
            Use::Class(_) => format!("`{}` is used before it is defined", tree.name(name)),
            Use::Nothing => {
                self.undefined(name);
                return None;
            }
            Use::Builtin(
                Builtin::Int
                | Builtin::Float
                | Builtin::Str
                | Builtin::List
                | Builtin::Dict
                | Builtin::Set
                | Builtin::Tuple
                | Builtin::Bytes
                | Builtin::ByteArray,
            ) => {
                let what = format!("inheriting from `{}` is", tree.name(name));
                self.report(Diagnostic::unsupported(&what, tree.name_span(name)));
                return None;
            }
            Use::Builtin(Builtin::Bool | Builtin::Range) => {
                let title = format!("no class can have `{}` as its base", tree.name(name));
                self.report(Diagnostic::new("E0304", title, tree.name_span(name), ""));
                return None;
            }
            _ => format!("`{}` isn't a class", tree.name(name)),
        };
        self.report(Diagnostic::new("E0303", title, tree.name_span(name), ""));
        None
    }

    /// Finds the attributes and methods of every class. A base comes before the classes that
    /// are made from it.
    pub(crate) fn classes(&mut self) {
        let tree = self.tree;
        self.find_set_attributes();
        let mut order: Vec<usize> = (0..tree.classes.len()).collect();
        if !tree.generics.is_empty() || tree.has_copies {
            // Copies come last in the tree, but others can be made from them.
            order.sort_by_key(|&class| self.out.known.above(class as u16).count());
        }
        let mut copies: HashMap<u32, Vec<u32>> = HashMap::new();
        for (number, code) in tree.functions.iter().enumerate().filter(|(_, code)| code.generic.is_some()) {
            if let Some(class) = code.class {
                copies.entry(class).or_default().push(number as u32);
            }
        }
        order.into_iter().for_each(|index| self.class(index, copies.get(&(index as u32)).map_or(&[], |all| all)));
        if tree.has_copies {
            self.out.known.find_spread();
        }
        self.find_places();
        self.fill_unions();
    }

    /// The attributes and methods of one class. Some of its generic methods may have `copies`.
    fn class(&mut self, index: usize, copies: &[u32]) {
        let tree = self.tree;
        let class = &tree.classes[index];
        if class.kind != ClassKind::Written {
            return if class.kind != ClassKind::Union {
                self.hidden_class(index);
            };
        }
        if !self.enter_types(Item::Class(index as u32)) {
            return;
        }
        let base = self.out.known.classes[index].base;
        let mut inherited = base.map_or(0, |base| self.inherit(index, base));
        if let Some(of) = self.out.known.classes[index].copy_of {
            self.take_defaults(index, of);
        }
        if base.is_some_and(|base| self.out.known.classes[base as usize].protocol != Protocol::No) {
            // Nobody has set anything yet.
            inherited = 0;
        }
        if class.data.is_some() {
            // What Python makes for it only sets the fields. It doesn't call the base.
            inherited -= self.out.known.classes[index].beside as usize;
        }
        self.declared_fields(index);
        let known = &self.out.known.classes[index];
        // What follows isn't a field for Python, even if an object has its own value for it.
        let count = known.fields.len() as u16 - known.beside;
        let is_library = Source::is_library(self.source.file_of(class.name.at));
        for shared in tree.shared[class.shared.range()].iter().filter(|s| !s.is_default) {
            let known = &self.out.known.classes[index];
            let field = known.fields.iter().position(|f| f.name.sym == shared.name.sym);
            let is_open = shared.value == ExprId::PLACEHOLDER;
            // A class of the library gives those a type that programs are meant to set.
            let is_set = self.set_in_objects.contains(&(is_library, shared.name.sym))
                || shared.ty.is_some() && self.set_in_objects.contains(&(false, shared.name.sym));
            let is_replaced = (is_set || self.lessons.extras.replaced.contains(&(index, shared.name.sym)))
                && !self.is_descriptor(index, shared);
            if field.is_some() || !is_open && is_replaced {
                // An object can have its own value, so all of them get one.
                let found = self.constant(shared.value);
                let ty = match shared.ty {
                    Some(ty) => Some(self.annotation(ty, false)),
                    None => Some(found).filter(|&ty| self.out.known.is_complete(ty)),
                };
                if found == Ty::Unknown && !is_open && !self.is_descriptor(index, shared) {
                    let what = format!(
                        "a value for all objects in `{}`, where one can set its own, is",
                        tree.name(shared.name)
                    );
                    let problem = Diagnostic::unsupported(&what, tree.name_span(shared.name));
                    self.report(problem.help("set it in `__init__`, or use a number or a text here"));
                }
                let default = (!is_open).then_some(shared.value);
                self.add_field(index, Field { name: shared.name, ty, declared: shared.ty, default, lack: None });
            } else if let Use::Global(variable) = self.out.scope.get(shared.target.sym) {
                let sets = |stmt: &Stmt| match stmt.kind {
                    StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } => {
                        matches!(tree[place], Expr::Attribute { name, .. } if name == shared.name.sym)
                    }
                    _ => false,
                };
                if is_open && !tree.stmts.iter().any(sets) {
                    self.out.never_set.insert(variable);
                }
                self.class_mut(index).shared.insert(0, (shared.name.sym, variable));
            }
        }
        if class.data.is_some() {
            let known = self.class_mut(index);
            known.beside = known.fields.len() as u16 - count;
            (known.shown, known.taken, known.init) = (Some(count), Some(count), None);
        }
        self.own_methods(index, copies);
        self.fields_outside(index, copies);
        if class.protocol == Protocol::No {
            self.add_hidden(index);
            self.add_extras(index);
        }
        self.check_names(index);
        if let Some(function) = self.out.known.classes[index].method(Sym::CALL) {
            self.note_callee(index as u16, function);
        }
        let known = &self.out.known.classes[index];
        if class.protocol == Protocol::No
            && known.init.is_none_or(|init| tree.functions[init as usize].class != Some(index as u32))
        {
            let set = known.taken.map_or(0, |count| count as usize).max(inherited);
            let open = (set..).zip(&known.fields[set..]);
            let open = open.filter(|(_, f)| f.default.is_none() && !f.lack.is_some_and(|lack| lack.is_late));
            let open: Vec<(usize, Name)> = open.map(|(place, field)| (place, field.name)).collect();
            let (late, never): (Vec<_>, Vec<_>) = open.into_iter().partition(|of| self.is_set_somewhere(of.1.sym));
            late.into_iter().for_each(|(_, name)| self.set_late(index, name.sym));
            if let Some(&(place, name)) = never.first() {
                let known = &self.out.known.classes[index];
                let is_own = (class.fields.len as usize) > known.fields.len() - 1 - place;
                let of = if is_own { String::new() } else { format!(" in `{}`", tree.name(class.name)) };
                let title = format!("`{}` never gets a value{of}", tree.name(name));
                let is_replaced = class.data.is_some() && !is_own;
                self.never_set(
                    index,
                    set,
                    if is_replaced {
                        let problem = Diagnostic::new("E0301", title, tree.name_span(class.name), "");
                        let text = "`@dataclass` makes an `__init__` that only sets the fields of data classes";
                        let help = "write an `__init__` that calls the one of the base";
                        problem.also(tree.name_span(name), "only the base sets it").note(text).help(help)
                    } else {
                        let label = "this only declares its type";
                        let problem = Diagnostic::new("E0301", title, tree.name_span(name), label);
                        problem.help("set it in `__init__`, or write `@dataclass` above the class")
                    },
                );
            }
        }
    }

    /// Takes over what the base has. Returns how many attributes that are.
    fn inherit(&mut self, index: usize, base: u16) -> usize {
        let tree = self.tree;
        let (class, base) = (&tree.classes[index], &self.out.known.classes[base as usize]);
        let (mut fields, methods, shared) = (base.fields.clone(), base.methods.clone(), base.shared.clone());
        let (init, shown, taken) = (base.init, base.shown, base.taken);
        let (extras, open) = (base.extras, base.open.clone());
        let mut beside = if class.data.is_some() { self.beside_data(base) } else { base.beside };
        let name = class.base.expect("this one has a base");
        let problem = match (class.data, base.data) {
            (Some(own), Some(other)) if own.frozen != other.frozen => {
                let (own, other) = if own.frozen { ("frozen", "not") } else { ("not frozen", "frozen") };
                let title = format!("`{}` is {own}, but its base is {other}", tree.name_of_class(class.name));
                Some(Diagnostic::new("E0304", title, tree.name_span(name), ""))
            }
            // It takes over a comparison that only knows the attributes of the base.
            (Some(own), _) if !own.eq && base.is_compared_by_value() && base.method(Sym::EQ).is_none() => {
                let what = "`eq=False` below a data class that is compared by its values is";
                Some(Diagnostic::unsupported(what, tree.name_span(class.name)))
            }
            (Some(_), _) if beside > 0 && class.fields.len > 0 => {
                let other = fields.split_off(fields.len() - usize::from(beside))[0].name;
                let what = if self.source.is_built_in(tree.name_span(other)) {
                    format!("a new field of a data class below `{}` is", tree.name(name))
                } else {
                    format!("a new field below `{}`, whose objects set `{}`, is", tree.name(name), tree.name(other))
                };
                beside = 0;
                Some(Diagnostic::unsupported(&what, tree.name_span(name)))
            }
            _ => None,
        };
        let count = fields.len();
        let known = self.class_mut(index);
        (known.fields, known.methods, known.shared) = (fields, methods, shared);
        (known.init, known.shown, known.taken, known.beside) = (init, shown, taken, beside);
        (known.extras, known.open) = (extras, open);
        problem.into_iter().for_each(|problem| self.report(problem));
        count
    }

    /// How many attributes of a class aren't fields for a data class below it. They come last.
    fn beside_data(&self, class: &Class) -> u16 {
        let mut next = Some(class);
        while let Some(above) = next {
            if above.data.is_some() {
                return class.fields.len() as u16 - (above.fields.len() as u16 - above.beside);
            }
            next = above.base.map(|base| &self.out.known.classes[base as usize]);
        }
        class.fields.len() as u16
    }

    /// The attributes that are written in the body of a class.
    fn declared_fields(&mut self, index: usize) {
        let tree = self.tree;
        let class = &tree.classes[index];
        if class.like == Like::Dict {
            self.record(index as u16);
            return;
        }
        if class.like == Like::Tuple && class.base.is_some() {
            for param in &tree.params[class.fields.range()] {
                let title = format!("`{}` never gets a value", tree.name(param.name));
                let label = "this only declares its type";
                let problem = Diagnostic::new("E0301", title, tree.name_span(param.name), label);
                self.report(problem.help("a class that is based on a named tuple has the same parts"));
            }
            return;
        }
        if let Some(untyped) = tree.untyped.iter().find(|of| of.class == index as u32 && self.clues.is_none()) {
            let name = tree.name(class.name);
            let problem = Diagnostic::new("E0204", format!("the parts of `{name}` need types"), untyped.call, "");
            let first = tree.params[class.fields.range()].first().map_or("i", |param| tree.name(param.name));
            let way = format!("`typhon check --fix` turns this into `class {name}(NamedTuple):`, with a line");
            self.report(problem.help(format!("{way} such as `{first}: int` for each part")));
        }
        for param in &tree.params[class.fields.range()] {
            if self.belongs_to_class(index, param) {
                self.declare_for_classes(index, param);
                continue;
            }
            let ty = Some(self.parameter(param, true));
            // Named tuples can share it.
            if class.data.is_some() && class.like != Like::Tuple {
                self.check_default(param);
            }
            let (name, declared, default) = (param.name, param.ty, param.default);
            self.add_field(index, Field { name, ty, declared, default, lack: None });
        }
        let mut own = tree.functions[class.methods.0 as usize..class.methods.1 as usize].iter();
        let has_init = own.any(|f| f.class == Some(index as u32) && f.name.sym == Sym::DUNDER_INIT);
        if class.data.is_none() || has_init {
            return;
        }
        let mut optional: Option<Name> = None;
        for field in self.out.known.classes[index].fields.clone() {
            match (field.default, optional) {
                (Some(_), _) => optional = Some(field.name),
                (None, Some(before)) => {
                    let (name, before_name) = (tree.name(field.name), tree.name(before));
                    let title = format!("`{name}` needs a default, because `{before_name}` has one");
                    let problem = Diagnostic::new("E0205", title, tree.name_span(field.name), "");
                    self.report(problem.also(tree.name_span(before), "this one can be left out"));
                }
                _ => {}
            }
        }
    }

    /// Adds an attribute. If the base has it already, only its default can change.
    fn add_field(&mut self, index: usize, field: Field) {
        let tree = self.tree;
        let known = &mut self.out.known.classes[index].fields;
        let Some(same) = known.iter_mut().find(|f| f.name.sym == field.name.sym) else {
            return known.push(field);
        };
        let first = same.clone();
        same.default = field.default;
        same.ty = same.ty.or(field.ty);
        let is_same = |a: Ty, b: Ty| a == b || a == Ty::Unknown || b == Ty::Unknown;
        if let (Some(was), Some(now)) = (first.ty, field.ty)
            && !is_same(was, now)
            && !(field.declared.is_none() && self.out.known.fits(now, was))
        {
            let title = format!("`{}` already has a type", tree.name(field.name));
            let now = format!("{} here", self.a(now));
            let problem = Diagnostic::new("E0202", title, tree.name_span(field.name), now);
            self.report(problem.also(tree.name_span(first.name), format!("{} in the base", self.a(was))));
        }
    }

    /// Python refuses a default that every object of a data class would have in common.
    fn check_default(&mut self, param: &Param) {
        let tree = self.tree;
        let Some(Expr::Name(target)) = param.default.map(|id| tree[id]) else { return };
        let Some(shared) = tree.shared.iter().find(|s| s.target.sym == target && !s.is_tuple) else { return };
        let (span, text) = (tree.span(shared.value), tree.name(param.name));
        let (what, maker) = match tree[shared.value] {
            Expr::List(items) => ("list", (items.len == 0).then_some("list")),
            Expr::Dict(items) => ("dictionary", (items.len == 0).then_some("dict")),
            Expr::Set(_) => ("set", None),
            Expr::Call { callee, args } if callee == Sym::of(Builtin::Set) => ("set", (args.len == 0).then_some("set")),
            _ => return,
        };
        let title = format!("all objects would have the same {what} in `{text}`");
        let maker = maker.map_or_else(|| "lambda: ".to_string(), str::to_string);
        let around = match maker.ends_with(' ') {
            true => vec![(span.before(), format!("field(default_factory={maker}")), (span.after(), ")".to_string())],
            false => vec![(span, format!("field(default_factory={maker})"))],
        };
        let help = "make a new one for each object, with `field` from `dataclasses`";
        self.report(Diagnostic::new("E0304", title, span, "").fix(help, around));
    }

    fn own_methods(&mut self, index: usize, copies: &[u32]) {
        let tree = self.tree;
        // Everyone knows the methods of `BaseException`, so the copies of it have the same ones.
        let is_error = tree.prelude.has_exceptions && self.out.known.as_written(index as u16) == Types::EXCEPTION;
        let class = &tree.classes[if is_error { Types::EXCEPTION as usize } else { index }];
        if is_error && index != Types::EXCEPTION as usize {
            self.lessons.gone.extend(tree.classes[index].methods.0..tree.classes[index].methods.1);
        }
        let mut own: Vec<(Sym, u32)> = vec![];
        let copies = copies.iter().copied().filter(|&method| method >= class.methods.1);
        let methods = (class.methods.0..class.methods.1).chain(copies);
        // Without a class, it only makes a default, and functions inside of methods have one of
        // their own. The class is better off without some others.
        let is_missing = |method: &u32| self.lessons.missing.contains(method);
        let is_method = |code: &typhon_syntax::Function| code.class.is_some() && code.inner.is_none();
        let methods = methods.filter(|m| is_method(&tree.functions[*m as usize]) && !is_missing(m));
        let mut methods: Vec<(Name, u32)> =
            methods.map(|method| (tree.functions[method as usize].name, method)).collect();
        if class.file as usize != Source::MAIN && self.source.is_built_in(tree.name_span(class.name)) {
            // Nobody else can call it like that.
            let plain = methods.iter().find(|method| ["_plain", "_dict", "__based_on"].contains(&tree.name(method.0)));
            if let Some(&(name, method)) = plain {
                methods.push((Name { sym: Sym::AS_PLAIN, ..name }, method));
                if tree.name(name) == "__based_on" {
                    methods.push((Name { sym: Sym::BASED, ..name }, method));
                }
            }
        }
        for &(of, name, method) in &tree.same_methods {
            if class.methods == tree.classes[of as usize].methods {
                let same = methods.iter().find(|known| known.0.sym == method).map(|known| (name, known.1));
                methods.extend(same);
            }
        }
        let mut wrong = vec![];
        for (name, function) in methods {
            let code = &tree.functions[function as usize];
            let (text, span) = (tree.name(name), tree.name_span(name));
            let (named, name) = (name, name.sym);
            if let Some(&(_, first)) = own.iter().find(|m| m.0 == name) {
                let first = tree.name_span(tree.functions[first as usize].name);
                let title = format!("`{text}` is defined twice");
                let problem = Diagnostic::new("E0304", title, span, "defined again here");
                self.report(problem.also(first, "first defined here"));
                continue;
            }
            own.push((name, function));
            self.typed_by_init(function);
            if code.remarks.is_unhashed {
                self.out.known.unhashed.insert(function);
            }
            if name == Sym::DUNDER_INIT {
                let known = self.class_mut(index);
                (known.init, known.taken, known.open) = (Some(function), None, vec![]);
                // Then only `__init__` uses what is made for each object. What isn't a field has no
                // place there.
                let count = known.fields.len() - usize::from(known.beside);
                for (place, field) in known.fields.iter_mut().enumerate() {
                    let is_made = |id: ExprId| matches!(tree[id], Expr::Call { .. });
                    let is_field = code.remarks.is_hidden && place < count;
                    field.default = field.default.filter(|&id| !is_field && !is_made(id));
                }
                if !code.remarks.is_hidden {
                    self.fields_of_init(index, function);
                }
                let returns = self.out.signatures[function as usize].returns;
                if let (Some(ty), Some(found)) = (code.returns, returns)
                    && !matches!(found, Ty::None | Ty::Unknown)
                {
                    let label = format!("this is {}", self.a(found));
                    let problem = Diagnostic::new("E0201", "`__init__` has to return `None`", tree.span(ty), label);
                    self.report(
                        problem.safe_fix("it only sets up the object", vec![(tree.span(ty), "None".to_string())]),
                    );
                }
                continue;
            }
            if tree.setters.iter().any(|setter| setter.1 == name) {
                self.check_accessor(function, true);
            } else if tree.deleters.iter().any(|deleter| deleter.1 == name) {
                self.check_accessor(function, false);
            }
            if tree.classes[index].is_enum() && text == "_missing_" {
                self.check_missing(index, function);
            }
            let is_special = text.starts_with("__") && text.ends_with("__") && text.len() > 4;
            let known = &self.out.known.classes;
            let has_data = |class: u16| known[class as usize].data.is_some();
            let is_post = name == Sym::POST_INIT
                && (has_data(index as u16) || known[index].below.iter().any(|&below| has_data(below)));
            if is_special && !is_post {
                self.special_method(named, function);
            }
            match self.out.known.classes[index].method(name) {
                Some(old) if name != Sym::NEW && !self.check_override(old, function) => wrong.push(name),
                Some(_) => {}
                None if code.remarks.is_override => {
                    let title = format!("no base of `{}` has a method `{text}`", tree.name_of_class(class.name));
                    let problem = Diagnostic::new("E0304", title, span, "`@override` says that this replaces one");
                    let known = self.out.known.classes[index].methods.iter().map(|m| tree.symbols.name(m.0));
                    self.report(match self.closest(text, known) {
                        Some(near) => problem.fix(format!("did you mean `{near}`?"), vec![(span, near.to_string())]),
                        None => problem,
                    });
                }
                None => {}
            }
            let methods = &mut self.class_mut(index).methods;
            methods.retain(|m| m.0 != name);
            methods.insert(0, (name, function));
        }
        self.replace_versions(index, &own, &wrong);
        let setters = tree.setters.iter().map(|&setter| (setter, "set", "setter"));
        let deleters = tree.deleters.iter().map(|&deleter| (deleter, "delete", "deleter"));
        for ((property, setter), what, decorator) in setters.chain(deleters) {
            let has = |name: Sym| own.iter().find(|m| m.0 == name).map(|m| m.1);
            if let (Some(new), None, Some(old)) =
                (has(property), has(setter), self.out.known.classes[index].method(setter))
            {
                let text = tree.symbols.name(property);
                if tree.functions[old as usize].remarks.is_hidden && tree.kept.iter().any(|kept| kept.0 == property) {
                    let what = format!("something else in place of the `cached_property` `{text}` is");
                    let place = tree.name_span(tree.functions[new as usize].name);
                    let problem = Diagnostic::unsupported(&what, place);
                    self.report(problem.help("use `@cached_property` here, too"));
                    break;
                }
                let title = format!("nobody could {what} `{text}` here any more");
                let problem = Diagnostic::new("E0304", title, tree.name_span(tree.functions[new as usize].name), "");
                let problem =
                    problem.also(tree.name_span(tree.functions[old as usize].name), format!("this {what}s it"));
                self.report(problem.help(format!("a new property needs its own `@{text}.{decorator}` too")));
            }
        }
        if let Some(data) = class.data {
            // `@dataclass` makes these, unless the class has its own.
            let is_own = |name: Sym| class.is_enum() || own.iter().any(|m| m.0 == name);
            let methods = &mut self.class_mut(index).methods;
            methods.retain(|m| match m.0 {
                Sym::REPR => is_own(Sym::REPR),
                Sym::EQ | Sym::NE => !data.eq || is_own(m.0),
                _ => true,
            });
        }
    }

    /// A property for what the `__init__` of an enum sets has the type of that attribute.
    fn typed_by_init(&mut self, function: u32) {
        let Some(&(_, class, name)) = self.tree.set_by_init.iter().find(|set| set.0 == function) else { return };
        let ty =
            self.out.known.classes[class as usize].fields.iter().find(|field| field.name.sym == name).map(|f| f.ty);
        let ty = ty.flatten().unwrap_or(Ty::Unknown);
        let signature = &mut self.out.signatures[function as usize];
        match signature.params.get_mut(1) {
            Some(value) => (*value, signature.returns) = (ty, Some(Ty::None)),
            None => signature.returns = Some(ty),
        }
    }

    /// A method also replaces the versions of the base that have no counterpart here. Each
    /// `@overload` has a name of its own, which looks the same.
    fn replace_versions(&mut self, index: usize, own: &[(Sym, u32)], wrong: &[Sym]) {
        let tree = self.tree;
        for at in 0..self.out.known.classes[index].methods.len() {
            let (name, old) = self.out.known.classes[index].methods[at];
            let is_own = own.iter().any(|method| method.0 == name);
            if is_own || tree.apart.contains(&name) {
                continue;
            }
            let same = own.iter().filter(|method| tree.symbols.look_same(method.0, name));
            let same: Vec<u32> = same.map(|method| method.1).collect();
            let Some(&first) = same.first() else { continue };
            let fitting = same.into_iter().find(|&new| self.cant_replace(old, new).is_none());
            if fitting.is_none() && self.only_calls_itself(old) {
                continue;
            }
            let new = fitting.unwrap_or(first);
            self.class_mut(index).methods[at].1 = new;
            // Nobody calls the `__init__` of a class without knowing which one it is.
            let is_init = tree.symbols.look_same(name, Sym::DUNDER_INIT);
            if !is_init && !wrong.iter().any(|&wrong| tree.symbols.look_same(wrong, name)) {
                self.check_override(old, new);
            }
        }
    }

    /// Whether a version of a method does nothing but call the method of the object with other
    /// arguments. Then it also reaches the one that a class below has in its place.
    fn only_calls_itself(&self, version: u32) -> bool {
        let (tree, code) = (self.tree, self.code_of(version));
        let [Stmt { kind: StmtKind::Expr(value) | StmtKind::Return(Some(value)), .. }] =
            tree.stmts[code.body.0.0 as usize..code.body.1.0 as usize]
        else {
            return false;
        };
        let Expr::Method { name, args } = tree[value] else { return false };
        let own = tree.params(code).first().map(|param| param.name.sym);
        matches!(tree[tree.args[args.range()][0].value], Expr::Name(object) if Some(object) == own)
            && code.kind == MethodKind::Object
            && tree.symbols.look_same(name, code.name.sym)
    }

    /// A setter takes one value and has none itself. A deleter takes none.
    fn check_accessor(&mut self, function: u32, is_setter: bool) {
        let code = &self.tree.functions[function as usize];
        let returns = self.out.signatures[function as usize].returns;
        let by_place = |value: &Param| matches!(value.given, Given::ByPlace | Given::ByPlaceOrName);
        let is_right = match self.tree.params(code) {
            [_] => !is_setter,
            [_, value] => is_setter && by_place(value),
            _ => false,
        };
        let name = if is_setter { "setter" } else { "deleter" };
        if !is_right {
            let title =
                format!("a {name} takes the object and {}", if is_setter { "one value" } else { "nothing else" });
            self.report(Diagnostic::new("E0205", title, self.tree.name_span(code.name), ""));
        } else if !matches!(returns, None | Some(Ty::None | Ty::Unknown)) {
            let what = format!("a {name} that returns a value is");
            self.report(Diagnostic::unsupported(&what, self.tree.name_span(code.name)));
        }
    }

    /// What a setter or a method does with the attributes of an object that `__init__` still makes.
    fn on_new(&self, class: usize, function: u32, depth: u32) -> OnNew {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let mut found = OnNew::default();
        let Some(own) = tree.params(code).first().map(|p| p.name.sym).filter(|_| depth < 8) else {
            found.needs_all = true;
            return found;
        };
        // Each comes with the last expression before it happens.
        let (mut sets, mut places, mut others) = (vec![], vec![], vec![]);
        let mut next = code.body.0;
        // The expressions that every call computes.
        let (mut always, mut can_leave) = (vec![], false);
        let is_own = |id: ExprId| matches!(tree[id], Expr::Name(sym) if sym == own);
        let is_super = |id: ExprId| matches!(tree[id], Expr::Call { callee, .. } if callee == Sym::of(Builtin::Super));
        for at in (code.body.0.0..code.body.1.0).map(StmtId) {
            let is_sure = at == next;
            if is_sure {
                next = tree[at].end;
                let last = tree[at].kind.last_expression().filter(|_| !can_leave);
                always.extend(last.map(|last| tree.first_expression(at)..last + 1));
            }
            let (place, value) = match tree[at].kind {
                StmtKind::Return(_) => break,
                StmtKind::Raise { .. } => {
                    can_leave = true;
                    continue;
                }
                StmtKind::Put { place, value } | StmtKind::PutSame { place, value } => (place, value),
                StmtKind::PutTyped { place, value: Some(value), .. } => (place, value),
                StmtKind::Expr(call) => {
                    let Expr::Method { name, args } = tree[call] else { continue };
                    let object = tree.args[args.start as usize].value;
                    let is_method = |f: &u32| tree.functions[*f as usize].kind == MethodKind::Object;
                    let method = |class: usize| self.out.known.classes[class].method(name).filter(is_method);
                    let of_base = || self.out.known.classes[code.class? as usize].base;
                    let inner = if is_own(object) && method(class).is_some() {
                        self.on_new_by_any(class, name, depth + 1)
                    } else if is_super(object)
                        && let Some(function) = of_base().and_then(|base| method(base.into()))
                    {
                        self.on_new(class, function, depth + 1)
                    } else {
                        continue;
                    };
                    // The next one is where `self` would be used.
                    places.push(ExprId::new(object.index() + 1));
                    if is_sure {
                        sets.extend(inner.sets.iter().map(|&name| (name, call.index())));
                    }
                    others.push((call.index(), inner));
                    continue;
                }
                _ => continue,
            };
            let Expr::Attribute { object, name } = tree[place] else { continue };
            if !is_own(object) {
                continue;
            }
            places.push(place);
            let known = &self.out.known.classes[class];
            let setter = tree.setter(name).filter(|_| matches!(known.member(name), Some(Member::Method(_))));
            let names = match setter.filter(|&setter| known.method(setter).is_some()) {
                Some(setter) => {
                    let inner = self.on_new_by_any(class, setter, depth + 1);
                    let names = inner.sets.clone();
                    others.push((value.index(), inner));
                    names
                }
                None => vec![name],
            };
            if is_sure {
                sets.extend(names.into_iter().map(|name| (name, value.index())));
            }
        }
        let is_sure = |at: usize| {
            let is_guarded = |guard: &Guard| (guard.from.index()..=guard.to.index()).contains(&at);
            always.iter().any(|range| range.contains(&at)) && !tree.guards.iter().any(is_guarded)
        };
        let is_set = |name: Sym, at: usize| sets.iter().any(|set| set.0 == name && set.1 < at);
        let mut end = usize::MAX;
        for index in code.exprs.0 as usize..code.exprs.1 as usize {
            if !is_own(ExprId::new(index)) && !is_super(ExprId::new(index)) {
                continue;
            }
            let after = ExprId::new(index + 1);
            match tree.exprs.get(index + 1) {
                _ if places.contains(&after) => {}
                Some(&Expr::Attribute { object, name }) if object.index() == index && self.has_field(class, name) => {
                    if !is_set(name, index) {
                        found.needs.push(Needed { name, place: after, is_sure: is_sure(index) });
                    }
                }
                _ => {
                    end = index;
                    break;
                }
            }
        }
        for (at, inner) in others {
            if at >= end {
                break;
            }
            let needs = inner.needs.into_iter().filter(|need| !is_set(need.name, at));
            found.needs.extend(needs.map(|need| Needed { is_sure: need.is_sure && is_sure(at), ..need }));
            if inner.needs_all {
                end = at;
            }
        }
        found.needs_all = end < usize::MAX;
        found.sets = sets.into_iter().filter(|set| set.1 <= end).map(|set| set.0).collect();
        found
    }

    /// Notes which objects can end before their `__init__` is done. While there is a `__del__`, the
    /// variables of the module stay where the end of the program finds them.
    pub(crate) fn note_ends(&mut self) {
        let known = &self.out.known.classes;
        let made = (0..known.len()).filter(|&class| self.out.made.has(class as u32));
        let ends: Vec<(usize, u32)> = made.filter_map(|class| Some((class, known[class].method(Sym::DEL)?))).collect();
        if ends.is_empty() && self.out.known.weak == Default::default() {
            return;
        }
        for (class, function) in ends {
            let found = self.on_new(class, function, 0);
            if found.needs.is_empty() && !found.needs_all {
                self.out.ends_early.insert(class as u32);
            }
        }
        let is_named = |variable: &Variable| {
            let name = self.tree.symbols.name(variable.sym);
            !variable.hidden && variable.ty.is_some() && name.chars().all(|c| c == '_' || c.is_alphanumeric())
        };
        let shared: Vec<bool> = self.out.module.iter().map(is_named).collect();
        self.out.module.iter_mut().zip(shared).for_each(|(variable, shared)| variable.shared |= shared);
    }

    /// The same for any class that the object can have.
    fn on_new_by_any(&self, class: usize, name: Sym, depth: u32) -> OnNew {
        let functions = self.out.known.implementations(self.tree, class as u16, name);
        let all = functions.into_iter().map(|function| self.on_new(class, function, depth));
        let all = all.reduce(|mut all, found| {
            all.sets.retain(|name| found.sets.contains(name));
            all.needs.extend(found.needs);
            all.needs.iter_mut().for_each(|need| need.is_sure = false);
            all.needs_all |= found.needs_all;
            all
        });
        all.unwrap_or_default()
    }

    fn has_field(&self, class: usize, name: Sym) -> bool {
        matches!(self.out.known.classes[class].member(name), Some(Member::Field(_)))
    }

    /// `self.name = value` in an `__init__`, where that calls a setter, or `self.name()`.
    pub(crate) fn set_new(&mut self, span: Span, class: u16, name: Sym, what: &str) {
        if name == Sym::START_GROUP {
            // The library only sets its own attributes there.
            return;
        }
        let found = self.on_new_by_any(class.into(), name, 0);
        self.settle_new(span, found, what);
    }

    /// Notes what a call in an `__init__` does with the object.
    fn settle_new(&mut self, span: Span, found: OnNew, what: &str) {
        let after = self.after();
        let Some(building) = &mut self.building else { return };
        let fields = &self.out.known.classes[building.class].fields;
        let index_of = |name: Sym| fields.iter().position(|f| f.name.sym == name);
        let (mut problem, mut late) = (None, vec![]);
        let mut needs_all = found.needs_all;
        let (class, was_out) = (building.class as u16, self.lets_out || self.flow.in_loop());
        for Needed { name, place, is_sure } in found.needs {
            // Only a class below this one knows the others.
            let Some(index) = index_of(name) else {
                needs_all = true;
                continue;
            };
            let variable = building.first + index as u32;
            if !self.flow.has(variable) && (was_out || !is_sure || building.sets[index].0 > 0) {
                late.push(name);
            } else if !self.flow.has(variable) && problem.is_none() {
                let text = self.tree.symbols.name(name);
                let title = format!("`self.{text}` might not be set yet when this calls the {what}");
                let first = Diagnostic::new("E0301", title, span, "")
                    .also(self.tree.span(place), format!("the {what} reads it"));
                problem = Some(first.help(format!("give `self.{text}` a value before this point")));
                self.flow.set(variable, after);
            }
        }
        for index in found.sets.into_iter().filter_map(index_of) {
            building.sets[index].0 += 2;
            self.flow.set(building.first + index as u32, after);
        }
        problem.into_iter().for_each(|problem| self.report(problem));
        late.into_iter().for_each(|name| self.note_lack(class, name, true));
        if needs_all {
            self.let_out(span);
        }
    }

    /// A method that replaces another one has to work wherever that did. Returns whether it does.
    fn check_override(&mut self, old: u32, new: u32) -> bool {
        let tree = self.tree;
        self.overrides.insert(new);
        // Only an `Exception` is ever given to the parts of an `ExceptionGroup`.
        let is_group = [old, new].iter().all(|&f| tree.functions[f as usize].file as usize == Source::FUNCTIONS);
        if is_group || self.clues.is_none() && self.is_only_for_super(old) {
            return true;
        }
        let (before, after) = (&tree.functions[old as usize], &tree.functions[new as usize]);
        if self.clues.is_some() {
            self.link(before, after);
            return true;
        }
        self.learn_returned(old, new);
        let Some(problem) = self.cant_replace(old, new) else { return true };
        let others = tree.functions.iter().zip(0..).filter(|(code, _)| code.remarks.is_overload);
        let mut others = others.filter(|(code, _)| code.class == after.class && code.inner.is_none());
        let is_same = |code: &typhon_syntax::Function| tree.symbols.look_same(code.name.sym, after.name.sym);
        let takes = |other: u32| self.cant_replace(old, other).is_none();
        let problem = match others.find(|&(code, other)| is_same(code) && takes(other)) {
            Some((other, _)) if before.remarks.is_overload && after.remarks.is_overload => {
                let base = before.class.map_or("", |class| tree.name(tree.classes[class as usize].name));
                let text = tree.name(after.name);
                let title = format!("the `@overload`s of `{text}` have to be in the same order as in `{base}`");
                Diagnostic::new("E0304", title, tree.name_span(other.name), "")
                    .also(tree.name_span(before.name), "this is the one it replaces")
            }
            _ => problem,
        };
        self.report(problem);
        false
    }

    /// Why a method can't be called wherever another one is expected.
    pub(crate) fn cant_replace(&self, old: u32, new: u32) -> Option<Diagnostic> {
        let tree = self.tree;
        let (before, after) = (&tree.functions[old as usize], &tree.functions[new as usize]);
        let text = tree.name(after.name);
        let was = tree.name_span(before.name);
        if before.generic.is_some() || after.generic.is_some() {
            let what = format!("replacing `{text}`, which has type parameters, is");
            return Some(Diagnostic::unsupported(&what, tree.name_span(after.name)));
        }
        let base = before.class.map_or("", |class| tree.name(tree.classes[class as usize].name));
        let span = tree.name_span(after.name);
        if before.remarks.is_final && self.source.is_built_in(was) {
            let what = format!("replacing `{text}` of `{base}` is");
            return Some(Diagnostic::unsupported(&what, span));
        }
        if before.remarks.is_final {
            let title = format!("`{text}` is final in `{base}`, so no class below can replace it");
            return Some(Diagnostic::new("E0304", title, span, "").also(was, "defined there"));
        }
        if before.kind != after.kind {
            let title = format!("`{text}` is another kind of method in `{base}`");
            return Some(Diagnostic::new("E0304", title, span, "").also(was, "defined there"));
        }
        let skip = (after.kind != MethodKind::Static) as usize;
        let params = [old, new].map(|f| self.out.signatures[f as usize].params[skip..].to_vec());
        let written = [before, after].map(|f| &tree.params(f)[skip..]);
        let [old_place, new_place] = written.map(|params| params.iter().position(|param| param.given == Given::Here));
        if old_place != new_place && (old_place.is_some() || new_place.is_some_and(|at| at < written[0].len())) {
            let what = format!("replacing `{text}`, where only one of both warns about its caller, is");
            let problem = Diagnostic::unsupported(&what, span).also(was, format!("this is the one of `{base}`"));
            return Some(problem.help("without a `stacklevel`, a warning is about its own line"));
        }
        for (at, param) in written[1].iter().enumerate() {
            let problem = match params[0].get(at) {
                Some(_)
                    if written[0][at].given != param.given
                        // Whoever has to give it by place can do so if a name works too.
                        && (written[0][at].given, param.given) != (Given::ByPlace, Given::ByPlaceOrName) =>
                {
                    let title = format!("`{}` has to be given in the same way here", tree.name(param.name));
                    Diagnostic::new("E0304", title, tree.name_span(param.name), "")
                }
                Some(_) if self.view_of(param).is_none() && self.view_of(&written[0][at]).is_some() => {
                    let wanted = self.source.snippet(tree.span(written[0][at].ty.expect("it has one")));
                    let title = format!("`{}` has to accept any `{wanted}` here", tree.name(param.name));
                    Diagnostic::new("E0201", title, tree.name_span(param.name), "")
                }
                Some(&wanted) if !self.out.known.fits(wanted, params[1][at]) => {
                    let title = format!("`{}` has to accept {} here", tree.name(param.name), self.a(wanted));
                    let label = format!("this is {}", self.a(params[1][at]));
                    Diagnostic::new("E0201", title, tree.name_span(param.name), label)
                }
                None if param.default.is_none() && !param.takes_many() => {
                    let title = format!(
                        "`{}` needs a default, because `{base}.{text}` works without it",
                        tree.name(param.name)
                    );
                    Diagnostic::new("E0205", title, tree.name_span(param.name), "")
                }
                _ => continue,
            };
            return Some(problem.also(was, format!("this replaces the method of `{base}`")));
        }
        if written[1].len() < written[0].len() {
            let missing = tree.name(written[0][written[1].len()].name);
            let title = format!("`{text}` needs the parameter `{missing}` too");
            let problem = Diagnostic::new("E0205", title, span, "");
            return Some(problem.also(was, format!("this replaces the method of `{base}`")));
        }
        if before.remarks.never_ends && !after.remarks.never_ends {
            let title = format!("`{text}` has to say that it never returns: `-> NoReturn`");
            let problem = Diagnostic::new("E0201", title, after.returns.map_or(span, |ty| tree.span(ty)), "");
            return Some(problem.also(was, format!("this replaces the method of `{base}`")));
        }
        let returns = [old, new].map(|f| self.out.signatures[f as usize].returns);
        if let [Some(wanted), Some(found)] = returns
            && !self.out.known.fits(found, wanted)
            && !self.gives_the_same(found, wanted)
        {
            let title = format!("`{text}` has to return {}", self.a(wanted));
            let at = after.returns.map_or(span, |ty| tree.span(ty));
            let problem = Diagnostic::new("E0201", title, at, format!("this is {}", self.a(found)));
            return Some(problem.also(was, format!("this replaces the method of `{base}`")));
        }
        None
    }

    /// What `_missing_` finds for an unknown value has to be a member or nothing.
    fn check_missing(&mut self, class: usize, function: u32) {
        let (own, known) = (Ty::Class(class as u16), &self.out.known);
        let code = &self.tree.functions[function as usize];
        let Some(found) = self.out.signatures[function as usize].returns else { return };
        let is_member = |ty: &Ty| known.fits(*ty, own) || known.fits(own, *ty);
        let is_open = matches!(found, Ty::None | Ty::Unknown) || known.anything(found).is_some();
        if is_open || known.alternatives(known.sure(found)).iter().any(is_member) {
            return;
        }
        let title = format!("`_missing_` has to return {} or `None`", self.a(own));
        let at = code.returns.map_or(self.tree.name_span(code.name), |ty| self.tree.span(ty));
        self.report(Diagnostic::new("E0201", title, at, format!("this is {}", self.a(found))));
        self.out.signatures[function as usize].returns = Some(Ty::Unknown);
    }

    /// Nothing can be both an attribute and a method, and what is private to a class stays
    /// apart from what a class below calls the same.
    fn check_names(&mut self, index: usize) {
        let tree = self.tree;
        let known = &self.out.known.classes[index];
        let both = known.fields.iter().find_map(|f| Some((f.name, known.method(f.name.sym)?)));
        if let Some((field, method)) = both {
            let code = &tree.functions[method as usize];
            let method = tree.name_span(code.name);
            if code.kind == MethodKind::Property {
                let title = format!("nobody can set `{}`, because it is a property", tree.name(field));
                let problem = Diagnostic::new("E0304", title, tree.name_span(field), "");
                return self.report(problem.also(method, "defined here"));
            }
            let title = format!("`{}` is both an attribute and a method", tree.name(field));
            let problem = Diagnostic::new("E0304", title, tree.name_span(field), "an attribute here");
            return self.report(problem.also(method, "a method here"));
        }
        let Some(base) = known.base else { return };
        let base = &self.out.known.classes[base as usize];
        let class = &tree.classes[index];
        let is_private = |sym: Sym| tree.symbols.name(sym).starts_with("__") && !tree.symbols.name(sym).ends_with("__");
        let own = (class.methods.0..class.methods.1).map(|f| tree.functions[f as usize].name);
        let set =
            known.init.filter(|&f| tree.functions[f as usize].class == Some(index as u32)).into_iter().flat_map(|f| {
                let body = tree.functions[f as usize].body;
                (body.0.0..body.1.0).filter_map(|at| match tree[StmtId(at)].kind {
                    StmtKind::Put { place, .. } | StmtKind::PutTyped { place, .. } => match tree[place] {
                        Expr::Attribute { name, .. } => Some(Name { sym: name, at: tree.span(place).lo }),
                        _ => None,
                    },
                    _ => None,
                })
            });
        let is_property = |name: Sym| match base.member(name) {
            Some(Member::Method(function)) => tree.functions[function as usize].kind == MethodKind::Property,
            _ => false,
        };
        let shared = tree.shared[class.shared.range()].iter().filter(|shared| !shared.is_default);
        if let Some(name) = shared.map(|shared| shared.name).find(|name| is_property(name.sym)) {
            let what = format!("a value for all objects in place of the property `{}` is", tree.name(name));
            let problem = Diagnostic::unsupported(&what, tree.name_span(name));
            return self.report(problem.help("write a property here too"));
        }
        let twice = own.chain(set).find(|name| is_private(name.sym) && base.member(name.sym).is_some());
        if let Some(name) = twice {
            let what = format!("`{}` in a class and in its base, each with its own meaning, is", tree.name(name));
            self.report(Diagnostic::unsupported(&what, tree.name_span(name)));
        }
    }

    fn class_mut(&mut self, index: usize) -> &mut Class {
        &mut self.out.known.classes[index]
    }

    /// `self.name = value` in `__init__` creates an attribute.
    fn fields_of_init(&mut self, index: usize, init: u32) {
        let mut functions = vec![init];
        let mut next = 0;
        while let Some(&function) = functions.get(next) {
            self.fields_of(index, function, Ok(&mut functions));
            next += 1;
        }
    }

    /// The attributes that only other methods set, or other code if `__slots__` names them.
    fn fields_outside(&mut self, index: usize, copies: &[u32]) {
        self.note_kept(index);
        let names = self.names_outside(index);
        if names.is_empty() {
            return;
        }
        let methods = self.tree.classes[index].methods;
        for function in (methods.0..methods.1).chain(copies.iter().copied()) {
            if self.tree.functions[function as usize].class == Some(index as u32) {
                self.fields_of(index, function, Err(&names));
            }
        }
        names.into_iter().for_each(|name| self.add_slot(index, name));
    }

    /// The attributes that `__init__`, a setter or a method sets. Adds what is called for that to
    /// the functions, unless this is only about some names.
    fn fields_of(&mut self, index: usize, function: u32, mut about: Result<&mut Vec<u32>, &[Sym]>) {
        let tree = self.tree;
        let init = &tree.functions[function as usize];
        let Some(own) = tree.params(init).first().map(|p| p.name.sym) else { return };
        for at in init.body.0.0..init.body.1.0 {
            let (place, declared, value) = match tree[StmtId(at)].kind {
                StmtKind::Put { place, value } | StmtKind::PutSame { place, value } => (place, None, Some(value)),
                StmtKind::PutTyped { place, ty, .. } => (place, Some(ty), None),
                StmtKind::Expr(call) => {
                    if let Expr::Method { name, args } = tree[call]
                        && matches!(tree[tree.args[args.start as usize].value], Expr::Name(sym) if sym == own)
                        && let Ok(functions) = &mut about
                    {
                        let methods = tree.classes[index].methods;
                        let is_it = |&f: &u32| {
                            let code = &tree.functions[f as usize];
                            code.name.sym == name && code.kind == MethodKind::Object && !functions.contains(&f)
                        };
                        let called = (methods.0..methods.1).find(is_it);
                        functions.extend(called);
                    }
                    continue;
                }
                _ => continue,
            };
            let Expr::Attribute { object, name } = tree[place] else { continue };
            let is_new = init.name.sym == Sym::NEW;
            // The first parameter of a `__new__` is the class.
            let is_object = match matches!(tree[object], Expr::Name(sym) if sym == own) {
                true => !is_new,
                false => about.is_err() && (is_new || self.is_from_new(Some(function), object)),
            };
            if !is_object {
                continue;
            }
            if about.as_ref().is_err_and(|names| !names.contains(&name)) {
                continue;
            }
            if self.has_descriptor_above(index, name) {
                continue;
            }
            let is_item = tree.own_attributes.contains(&place);
            let is_same = |code: &typhon_syntax::Function| code.name.sym == name && code.class == Some(index as u32);
            if is_item && tree.functions.iter().any(is_same) {
                // What the class has under this name comes first, so the object needs another place.
                continue;
            }
            if let (Some(setter), Ok(functions)) = (tree.setter(name), &mut about) {
                // What the setter sets is there from the start too.
                let methods = tree.classes[index].methods;
                let is_setter = |&f: &u32| tree.functions[f as usize].name.sym == setter;
                if let Some(setter) = (methods.0..methods.1).find(is_setter) {
                    if !functions.contains(&setter) {
                        functions.push(setter);
                    }
                    continue;
                }
                if self.out.known.classes[index].method(setter).is_some() {
                    continue;
                }
            }
            let after = if is_item && !self.is_behind(name) { "\"]".len() } else { 0 };
            let at = tree.span(place).hi - (tree.symbols.name(name).len() + after) as u32;
            let ty = match (declared, value) {
                (Some(ty), _) => Some(self.annotation(ty, false)),
                (None, _) if self.clues.is_some() => {
                    let plain = value.and_then(|value| self.guess(value, function));
                    self.untyped_field(at, plain)
                }
                (None, Some(value)) => {
                    let ty = self.guess(value, function).filter(|&ty| self.out.known.is_complete(ty));
                    ty.or_else(|| self.lessons.fields.get(&(index, name)).copied())
                }
                _ => None,
            };
            let known = self.out.known.classes[index].fields.iter().find(|f| f.name.sym == name).cloned();
            match known {
                None => self.class_mut(index).fields.push(Field {
                    name: Name { sym: name, at },
                    ty,
                    declared,
                    default: None,
                    lack: None,
                }),
                Some(first) if declared.is_some() && first.declared.is_none() => {
                    // What is written counts, wherever that is.
                    let of = self.class_mut(index).fields.iter_mut().find(|f| f.name.sym == name);
                    of.into_iter().for_each(|field| (field.ty, field.declared) = (ty, declared));
                }
                Some(first) if declared.is_some() && first.ty != ty => {
                    let title = format!("`{}` already has a type", tree.symbols.name(name));
                    let problem = Diagnostic::new("E0202", title, tree.span(place), "declared again here");
                    self.report(problem.also(tree.name_span(first.name), "it is first set or declared here"));
                }
                _ => {}
            }
        }
    }

    /// The type of a value in `__init__`, as far as it can be seen without checking the code.
    fn guess(&mut self, id: ExprId, function: u32) -> Option<Ty> {
        let tree = self.tree;
        Some(match tree[id] {
            Expr::Int(_) | Expr::HugeInt(_) => Ty::Int,
            Expr::Float(_) => Ty::Float,
            Expr::Str(_) | Expr::Join(_) | Expr::Fill { .. } => Ty::Str,
            Expr::Bool(_) | Expr::Compare(..) | Expr::Chain(_) | Expr::Unary(UnaryOp::Not, _) => Ty::Bool,
            Expr::Name(sym) => {
                let params = tree.params(&tree.functions[function as usize]);
                let index = params.iter().position(|p| p.name.sym == sym)?;
                self.out.signatures[function as usize].params[index]
            }
            Expr::Unary(_, inner) => match self.guess(inner, function)? {
                Ty::Float => Ty::Float,
                Ty::Int | Ty::Bool => Ty::Int,
                _ => return None,
            },
            Expr::Binary(op, left, right) => match (self.guess(left, function)?, self.guess(right, function)?) {
                (Ty::Str, Ty::Str) if op == BinaryOp::Add => Ty::Str,
                (Ty::Str, Ty::Int) | (Ty::Int, Ty::Str) if op == BinaryOp::Mul => Ty::Str,
                (list @ Ty::List(_), Ty::Int) | (Ty::Int, list @ Ty::List(_)) if op == BinaryOp::Mul => list,
                (left, right) if left.is_number() && right.is_number() => match op {
                    BinaryOp::Div => Ty::Float,
                    _ if left == Ty::Float || right == Ty::Float => Ty::Float,
                    BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::FloorDiv | BinaryOp::Mod => Ty::Int,
                    _ => return None,
                },
                _ => return None,
            },
            Expr::Call { callee, .. } if let Some(ty) = self.guess_generic(id, callee) => ty?,
            Expr::Call { callee, args } => match self.out.scope.get(callee) {
                Use::Class(class) => Ty::Class(class),
                Use::Function(function) => self.guess_returned(function, &tree.args[args.range()])?,
                Use::Builtin(
                    Builtin::Len | Builtin::Int | Builtin::Round | Builtin::Ord | Builtin::Hash | Builtin::Id,
                ) => Ty::Int,
                Use::Builtin(
                    Builtin::Str
                    | Builtin::Repr
                    | Builtin::Ascii
                    | Builtin::Format
                    | Builtin::Chr
                    | Builtin::Hex
                    | Builtin::Oct
                    | Builtin::Bin
                    | Builtin::Input,
                ) => Ty::Str,
                Use::Builtin(Builtin::Float) => Ty::Float,
                Use::Builtin(Builtin::Bool) => Ty::Bool,
                Use::Builtin(builtin @ (Builtin::List | Builtin::Sorted | Builtin::Tuple)) => {
                    let items = self.guess(tree.args[args.range()].first()?.value, function)?;
                    let known = &mut self.out.known;
                    let item = known.item(items).or_else(|| known.same_parts(items))?;
                    known.sequence_of(item, if builtin == Builtin::Tuple { Kind::Tuple } else { Kind::List })
                }
                _ => return None,
            },
            Expr::List(items) => {
                let item = self.guess_all(tree.items[items.range()].iter(), function)?;
                self.out.known.list_of(item)
            }
            Expr::Set(items) => {
                let item = self.guess_all(tree.items[items.range()].iter(), function)?;
                self.out.known.set_of(item)
            }
            Expr::Dict(items) => {
                let items = &tree.items[items.range()];
                let key = self.guess_all(items.iter().step_by(2), function)?;
                let value = self.guess_all(items.iter().skip(1).step_by(2), function)?;
                self.out.known.dict_of(key, value)
            }
            Expr::Tuple(items) => {
                let items = &tree.items[items.range()];
                let types: Option<Vec<Ty>> = items.iter().map(|&item| self.guess(item, function)).collect();
                self.out.known.tuple_of(types?)
            }
            _ => return None,
        })
    }

    /// The type of several values, if it is the same.
    fn guess_all<'i>(&mut self, mut items: impl Iterator<Item = &'i ExprId>, function: u32) -> Option<Ty> {
        let first = self.guess(*items.next()?, function)?;
        items.all(|&item| self.guess(item, function) == Some(first)).then_some(first)
    }

    /// The attributes of `self` are variables of `__init__`, so that all of them certainly
    /// have a value at its end.
    pub(crate) fn start_init(&mut self, function: u32) {
        let class = self.tree.functions[function as usize].class.expect("`__init__` is a method") as usize;
        let first = self.variables.len() as u32;
        let known = &self.out.known.classes[class];
        self.lets_out = false;
        self.variables.extend(known.fields.iter().map(|f| Variable::hidden(f.name)));
        self.building = Some(Building { class, first, sets: vec![(0, None); known.fields.len()] });
    }

    /// Attributes with a default have a value from the start.
    pub(crate) fn set_defaults(&mut self, from: StmtId) {
        let Some(building) = &self.building else { return };
        let fields = &self.out.known.classes[building.class].fields;
        // Python fills in what all exceptions have before `__init__` runs.
        let known = &self.out.known;
        let filled = match known.classes[building.class].base {
            Some(base) if known.is_exception(base) => known.classes[Types::EXCEPTION as usize].fields.len(),
            _ => 0,
        };
        for (index, _) in fields.iter().enumerate().filter(|(i, f)| *i < filled || f.default.is_some()) {
            self.flow.set(building.first + index as u32, from);
        }
    }

    pub(crate) fn end_init(&mut self) {
        if let Some(building) = self.building.take() {
            // What an object can lack looks at what was there before.
            let fields = &self.out.known.classes[building.class].fields;
            let is_sure = |field: &Field| !field.lack.is_some_and(|lack| lack.is_late);
            let sets = building.sets.iter().zip(fields).filter(|(set, field)| set.0 == 1 && is_sure(field));
            self.out.first_sets.extend(sets.filter_map(|(set, _)| set.1));
            if self.lets_out {
                self.leaks.extend(self.current);
            }
        }
    }

    /// `super().__init__(...)` in an `__init__` sets all attributes of the base, apart from those
    /// that it leaves to others.
    pub(crate) fn base_is_set(&mut self, span: Span, base: u16) {
        let rest = self.left_to_others(base);
        let known = &self.out.known.classes[base as usize];
        let fields = known.fields.iter().enumerate();
        let set: Vec<usize> = fields.filter(|(_, f)| !rest.contains(&f.name.sym)).map(|(index, _)| index).collect();
        let init = known.init;
        let (after, in_loop) = (self.after(), self.flow.in_loop());
        let Some(building) = &mut self.building else { return };
        let is_first = !in_loop && set.iter().all(|&index| building.sets[index].0 == 0);
        set.iter().for_each(|&index| building.sets[index].0 += 1);
        let first = building.first;
        let leaks = |init: u32| self.leaks.contains(&init) || self.rest_of(init).is_some_and(|rest| rest.leaks);
        let leaks = init.is_some_and(leaks);
        if !is_first {
            // What the base sets may not be the first value any more.
            self.distrusted.extend(init);
        }
        set.iter().for_each(|&index| self.flow.set(first + index as u32, after));
        if leaks {
            self.lets_out = true;
            self.check_complete(span, "when the `__init__` of the base uses `self`");
        }
    }

    /// Forgets which places set an attribute first, if that depends on who calls them.
    pub(crate) fn drop_distrusted(&mut self) {
        while let Some(init) = self.distrusted.pop() {
            let body = self.tree.functions[init as usize].body;
            for at in body.0.0..body.1.0 {
                if let StmtKind::Put { place, .. }
                | StmtKind::PutSame { place, .. }
                | StmtKind::PutTyped { place, .. } = self.tree[StmtId(at)].kind
                {
                    self.out.first_sets.remove(&place);
                }
            }
            let class = self.tree.functions[init as usize].class.expect("`__init__` is a method") as usize;
            let base = self.out.known.classes[class].base;
            self.distrusted.extend(base.and_then(|base| self.out.known.classes[base as usize].init));
        }
    }

    /// Whether this is the object that the current `__init__` is filling in.
    pub(crate) fn is_new(&self, object: ExprId) -> bool {
        // `self` is the first parameter.
        self.building.is_some() && matches!(self.tree[object], Expr::Name(sym) if self.locals.get(sym) == Some(0))
    }

    /// Whoever gets `self` can see what an object doesn't have yet.
    pub(crate) fn let_out(&mut self, span: Span) {
        let is_group = |init: u32| {
            let class = self.code_of(init).class.expect("an `__init__` has one") as u16;
            self.out.known.makes_group(self.tree, class, init)
        };
        if self.building.is_some() && self.current.is_some_and(is_group) {
            // The library only asks a group for its class.
            return;
        }
        self.lets_out = true;
        self.check_complete(span, "when `self` is used here");
    }

    /// Before anyone else can see an object, all of its attributes need a value.
    pub(crate) fn check_complete(&mut self, span: Span, when: &str) {
        let Some((class, late, problem)) = self.not_complete(span, when) else { return };
        late.into_iter().for_each(|name| self.note_lack(class, name, true));
        problem.into_iter().for_each(|problem| self.report(problem));
    }

    /// The attributes of the object of an `__init__` that don't have a value yet, and need one.
    pub(crate) fn open_fields(&self) -> Vec<Name> {
        let Some(building) = &self.building else { return vec![] };
        let fields = &self.out.known.classes[building.class].fields;
        let is_open = |(index, field): &(usize, &Field)| {
            !self.flow.has(building.first + *index as u32) && !field.lack.is_some_and(|lack| lack.is_late)
        };
        fields.iter().enumerate().filter(is_open).map(|(_, f)| f.name).collect()
    }

    /// The class of that object, the attributes that others set later, and the problem with the rest.
    pub(crate) fn not_complete(&mut self, span: Span, when: &str) -> Option<(u16, Vec<Sym>, Option<Diagnostic>)> {
        let building = self.building.as_ref()?;
        let (class, first) = (building.class, building.first);
        let fields = &self.out.known.classes[class].fields;
        let is_shown = |name: Name| {
            let index = fields.iter().position(|field| field.name.sym == name.sym);
            index.is_some_and(|index| self.out.known.is_shown(class as u16, index as u32))
        };
        let (late, open): (Vec<Name>, Vec<Name>) =
            self.open_fields().into_iter().partition(|&name| self.is_set_somewhere(name.sym) && !is_shown(name));
        let (class, late) = (class as u16, late.into_iter().map(|name| name.sym).collect());
        let Some(&name) = open.first() else { return Some((class, late, None)) };
        let names: Vec<_> = open.iter().map(|&n| format!("`self.{}`", self.tree.name(n))).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let title = format!("{} might not be set {when}", listed(&names, "and"));
        let problem = Diagnostic::new("E0301", title, span, "");
        let problem = problem.also(self.tree.name_span(name), "this attribute");
        // Saying it once is enough.
        for index in 0..self.out.known.classes[usize::from(class)].fields.len() as u32 {
            self.flow.set(first + index, StmtId(0));
        }
        Some((class, late, Some(problem.help("every attribute needs a value on every path"))))
    }

    /// `Name(...)` creates an object.
    pub(crate) fn construct(&mut self, id: ExprId, class: u16, args: &[Arg]) -> Ty {
        if let Some(ty) = self.unicode_error(id, class).or_else(|| self.made_traceback(id, class)) {
            return ty;
        }
        let tree = self.tree;
        // The class is there then, but the arguments can still use what isn't.
        let is_picked = std::mem::take(&mut self.is_picked);
        let known = &self.out.known.classes[class as usize];
        let (variable, init, name) = (known.variable, known.init, known.name);
        let (post, new) = (known.method(Sym::POST_INIT), known.method(Sym::NEW));
        self.out.made.insert(class.into());
        if !is_picked && !self.exists(variable) {
            let text = tree.name(name);
            let title = format!("`{text}` is used before it is defined");
            let problem = Diagnostic::new("E0303", title, self.callee_span(id), "");
            self.report(problem.also(tree.name_span(name), "defined here"));
        } else if let Some(function) = init.or(post) {
            self.note_start(id, function, is_picked);
            self.numbers_for(function, args, 1);
        }
        if self.out.known.classes[class as usize].protocol != Protocol::No {
            let title = format!("`{}` is a protocol, so it has no objects of its own", tree.name(name));
            self.report(Diagnostic::new("E0205", title, self.callee_span(id), ""));
        } else if let Some(missing) = self.out.known.missing(tree, class) {
            let missing = tree.functions[missing as usize].name;
            let title = format!(
                "`{}` has no objects of its own, because `{}` is abstract",
                tree.name(name),
                tree.name(missing)
            );
            let problem = Diagnostic::new("E0205", title, self.callee_span(id), "");
            self.report(problem.also(tree.name_span(missing), "a class below has to define this"));
        }
        if let Some(new) = new {
            self.note_start(id, new, is_picked);
            return self.construct_by_new(id, class, new, args);
        }
        self.fill_new(id, class, args);
        Ty::Class(class)
    }

    /// Notes the call of what an object starts with.
    fn note_start(&mut self, id: ExprId, function: u32, is_picked: bool) {
        self.is_picked = is_picked;
        self.note_call(id, function);
        self.is_picked = false;
    }

    /// Checks what the `__init__` of a class, or the attributes of a data class, get.
    pub(crate) fn fill_new(&mut self, id: ExprId, class: u16, args: &[Arg]) {
        let tree = self.tree;
        let known = &self.out.known.classes[class as usize];
        let (init, taken, name) = (known.init, known.taken, known.name);
        match (init, taken) {
            _ if self.out.known.takes_anything(class) => self.exception_arguments(id, class, args),
            (Some(init), _) if self.out.known.is_group(tree, class) && !self.can_be_group(id, class, init, args) => {
                args.iter().for_each(|arg| _ = self.value(arg.value));
            }
            (Some(init), _) => {
                self.start_of(id, class, args);
                let init = self.init_for(id, class, init, args);
                self.arguments(id, init, args, 1);
                let code = &tree.functions[init as usize];
                if code.remarks.is_hidden {
                    self.note_makers(id, &tree.params(code)[1..], args);
                }
                let known = &self.out.known;
                if known.is_exception(class) && !known.is_group(tree, class) && !known.passes_text(tree, init) {
                    self.shown_arguments(args);
                    self.kept_arguments(class, args);
                    self.shown_later(id, class, args);
                }
            }
            (None, Some(count)) => {
                let fields = self.out.known.classes[class as usize].fields[..count as usize].to_vec();
                self.fill(id, name, &fields, args);
            }
            (None, None) => self.match_arguments(id, name, &[], &[], args),
        }
    }

    /// The attributes of a data class are the parameters that it takes.
    fn fill(&mut self, id: ExprId, name: Name, fields: &[Field], args: &[Arg]) {
        let params: Vec<Param> = fields.iter().map(Field::as_param).collect();
        let types: Vec<Ty> = fields.iter().map(|f| f.ty.unwrap_or(Ty::Unknown)).collect();
        self.match_arguments(id, name, &params, &types, args);
        self.note_makers(id, &params, args);
    }

    /// Notes the functions that make the values for the fields which nobody gave.
    fn note_makers(&mut self, id: ExprId, params: &[Param], args: &[Arg]) {
        for (position, param) in params.iter().enumerate() {
            let is_given = position < args.iter().filter(|a| a.name.is_none()).count()
                || args.iter().any(|a| a.name.is_some_and(|name| name.sym == param.name.sym));
            if let Some(default) = param.default.filter(|_| !is_given)
                && let Expr::Call { callee, .. } = self.tree[default]
                && let Use::Function(function) = self.out.scope.get(callee)
            {
                self.note_call(id, function);
            }
        }
    }

    /// Says that `replace` doesn't take this object.
    #[cold]
    pub(crate) fn wants_data(&mut self, object: ExprId, ty: Ty) {
        let title = format!("`replace` needs an object of a data class, not {}", self.a(ty));
        let problem = Diagnostic::new("E0203", title, self.tree.span(object), "");
        let has_own = matches!(ty, Ty::Class(class) if self.has_own_replace(class));
        self.report(if has_own { problem.help("`copy.replace` also takes this one") } else { problem });
    }

    /// Whether objects of a class can be replaced although it is no data class.
    pub(crate) fn has_own_replace(&self, class: u16) -> bool {
        let class = &self.out.known.classes[class as usize];
        class.like == Like::Tuple || class.method(Sym::REPLACED).is_some()
    }

    /// `replace(object, name=value)`: a new object, with everything else as it is in this one.
    pub(crate) fn replaced(&mut self, id: ExprId, class: u16, args: &[Arg]) -> Ty {
        let (tree, known) = (self.tree, &self.out.known.classes[class as usize]);
        let is_data = tree.classes[class as usize].data.is_some();
        let made = known.init.filter(|&init| is_data && tree.functions[init as usize].remarks.is_hidden);
        let count = known.taken.filter(|_| known.init.is_none() && is_data).or(made.map(|_| 0));
        let (name, post, object) = (known.name, known.method(Sym::POST_INIT), args[0].value);
        let Some(count) = count else {
            let title = format!("`{}` is no data class, so nothing in it can be replaced", self.tree.name(name));
            let problem = Diagnostic::new("E0203", title, self.tree.span(object), "");
            self.report(problem.also(self.tree.name_span(name), "defined here"));
            return Ty::Unknown;
        };
        let fields = &known.fields[..count as usize];
        let (mut params, types): (Vec<Param>, Vec<Ty>) = match made {
            Some(init) => {
                let types = self.out.signatures[init as usize].params.iter().skip(1);
                (tree.params(&tree.functions[init as usize])[1..].to_vec(), types.copied().collect())
            }
            None => fields.iter().map(|field| (field.as_param(), field.ty.unwrap_or(Ty::Unknown))).unzip(),
        };
        // What isn't given comes from the object, if that has it.
        for param in &mut params {
            param.given = Given::ByName;
            if known.fields.iter().any(|field| field.name.sym == param.name.sym) {
                param.default = Some(object);
            }
        }
        let is_tuple = self.out.known.classes[class as usize].like == Like::Tuple;
        if !is_tuple && self.out.known.family(class).nth(1).is_some() {
            let what = "`replace` for a class that others are based on is";
            self.report(Diagnostic::unsupported(what, self.tree.span(id)));
        }
        made.or(post).inspect(|&function| self.note_call(id, function));
        self.out.made.insert(class.into());
        self.match_arguments(id, name, &params, &types, &args[1..]);
        Ty::Class(class)
    }

    /// The methods that a call can end up in. Which one it is depends on the object.
    pub(crate) fn note_calls(&mut self, id: ExprId, class: u16, name: Sym, first: u32) {
        let mut all = self.out.known.implementations(self.tree, class, name);
        all.retain(|&function| function != first);
        if all.is_empty() {
            return self.note_call(id, first);
        }
        let never_ends = |&function: &u32| self.tree.functions[function as usize].remarks.never_ends;
        if never_ends(&first) && all.iter().all(never_ends) {
            self.out.endless.insert(id);
        }
        self.note_use(id, first);
        all.into_iter().for_each(|function| self.note_use(id, function));
    }

    /// `object.name(...)`, where the object is one of a class.
    pub(crate) fn own_method(&mut self, id: ExprId, class: u16, name: Sym, args: &[Arg]) -> Ty {
        let (tree, object) = (self.tree, args[0].value);
        let text = tree.symbols.name(name);
        let mut name = name;
        if let Some(Member::Method(first)) = self.out.known.classes[class as usize].member(name) {
            self.numbers_for(first, &args[1..], 1);
            name = tree.functions[self.version(id, first, &args[1..]) as usize].name.sym;
        }
        if name == Sym::NEXT {
            self.note_stop();
        }
        match self.out.known.classes[class as usize].member(name) {
            Some(Member::Method(function)) => {
                let kind = tree.functions[function as usize].kind;
                if kind == MethodKind::Property {
                    let returns = self.result_of(function, class);
                    let what = tree.span(object).to(self.member_span(object, name));
                    if self.out.known.can_be_called(returns) {
                        self.note_calls(id, class, name, function);
                        return self.call_value(id, returns, &args[1..], what);
                    }
                    let title = format!("`{text}` is a property, so it is read without parentheses");
                    self.report(Diagnostic::new("E0203", title, self.member_span(object, name), ""));
                    return Ty::Unknown;
                }
                let mut function = function;
                if tree.functions[function as usize].generic.is_some() {
                    match self.generic_function(id, function, &args[1..], (kind != MethodKind::Static) as usize) {
                        Ok(found) => function = found,
                        Err(ty) => return ty,
                    }
                    self.note_generic(id, class, function);
                } else {
                    self.note_calls(id, class, name, function);
                    let known = &self.out.known.classes[class as usize];
                    if known.kind == ClassKind::Union || known.protocol != Protocol::No {
                        let all = self.out.known.implementations(tree, class, name);
                        self.check_names_of_all(function, &all, &args[1..]);
                        self.note_methods(&all);
                    }
                }
                self.note_pattern_call(id, function);
                self.about = tree.functions[function as usize].generic.map(|_| Item::Function(function));
                self.arguments(id, function, &args[1..], (kind != MethodKind::Static) as usize);
                self.about = None;
                self.needs_one_generator(id, class, name);
                if kind == MethodKind::Object && self.is_new(object) {
                    self.set_new(self.tree.span(id), class, name, "method");
                }
                self.result_of(function, class)
            }
            Some(Member::Field(_)) => {
                let Some((class, index)) = self.field(object, name) else { return Ty::Unknown };
                let declared = self.out.known.classes[class].fields[index].ty.unwrap_or(Ty::Unknown);
                let ty = self.narrowed_member(object, name, declared);
                self.call_value(id, ty, &args[1..], tree.span(object).to(self.member_span(object, name)))
            }
            Some(Member::Shared(_)) => {
                let what = format!("calling the attribute `{text}` is");
                self.report(Diagnostic::unsupported(&what, self.member_span(object, name)));
                Ty::Unknown
            }
            None if name == Sym::DUNDER_INIT => {
                let what = "calling `__init__` directly is";
                self.report(Diagnostic::unsupported(what, self.member_span(object, name)));
                Ty::Unknown
            }
            None => {
                self.no_attribute(object, name, Ty::Class(class));
                args[1..].iter().for_each(|a| _ = self.value(a.value));
                Ty::Unknown
            }
        }
    }

    /// `Name.name(...)`, where `Name` is a class.
    pub(crate) fn method_of_class(&mut self, id: ExprId, class: u16, name: Sym, args: &[Arg]) -> Ty {
        let (tree, object) = (self.tree, args[0].value);
        if name == Sym::DUNDER_INIT
            && args.get(1).is_some_and(|a| self.is_new(a.value))
            && let Some(base) = self.building.as_ref().and_then(|b| self.base_named(b.class as u16, class))
        {
            self.out.types[object.index()] = Ty::Type(base);
            return self.init_of_base(id, Some(base), &args[2..]);
        }
        let mut class = class;
        if let Some(meant) = self.meant_by(class, name, args) {
            class = meant;
            self.out.types[object.index()] = Ty::Type(class);
        } else if tree.classes[class as usize].generic.is_some() {
            match self.class_of_method(id, class, name, args) {
                Ok(found) => class = found,
                Err(ty) => return ty,
            }
            self.out.types[object.index()] = Ty::Type(class);
        }
        self.runs_by_name(class);
        let method = self.out.known.classes[class as usize].method(name);
        let Some(function) = method.map(|first| self.version(id, first, &args[1..])) else {
            self.no_attribute(object, name, Ty::Type(class));
            args[1..].iter().for_each(|a| _ = self.value(a.value));
            return Ty::Unknown;
        };
        let variable = self.out.known.classes[class as usize].variable;
        _ = self.exists(variable);
        let mut function = function;
        if tree.functions[function as usize].generic.is_some() {
            let skip = usize::from(tree.functions[function as usize].kind == MethodKind::Class);
            match self.generic_function(id, function, &args[1..], skip) {
                Ok(found) => function = found,
                Err(ty) => return ty,
            }
        }
        self.note_call(id, function);
        let code = &tree.functions[function as usize];
        if code.remarks.is_abstract && !code.remarks.has_code || code.kind == MethodKind::Property {
            let what = format!("calling `{}` like this is", tree.symbols.name(name));
            self.report(Diagnostic::unsupported(&what, self.member_span(object, name)));
        }
        self.arguments(id, function, &args[1..], (code.kind == MethodKind::Class) as usize);
        if let Some(object) = args.get(1).filter(|_| code.kind == MethodKind::Object) {
            self.hint(object.value, Ty::Class(class));
        }
        self.result_of(function, class)
    }

    /// What a method gives back that is called on a class: with `Self`, that is one of this class.
    pub(crate) fn result_of(&mut self, function: u32, class: u16) -> Ty {
        let result = self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown);
        let code = &self.tree.functions[function as usize];
        let is_other = code.class != Some(class.into()) && code.returns.is_some_and(|ty| self.tree.is_own(ty));
        if !is_other && !(code.returns.is_none() && self.gives_own(function)) {
            return result;
        }
        match result {
            Ty::Class(_) => Ty::Class(class),
            Ty::Maybe(_) => self.out.known.maybe(Ty::Class(class)),
            ty => ty,
        }
    }

    /// `super()`
    pub(crate) fn super_of(&mut self, id: ExprId, args: &[Arg]) -> Ty {
        let current = self.current.map(|f| &self.tree.functions[f as usize]);
        if let Some(inner) = current.and_then(|f| f.inner)
            && args.is_empty()
        {
            self.super_in_inner(id, inner.outer);
            return Ty::Unknown;
        }
        match current.and_then(|f| Some((f.class?, f.kind))) {
            Some((class, MethodKind::Object | MethodKind::Property | MethodKind::Class))
                if args.is_empty() && (self.has_one_order(class as u16) || self.keeps_own_object()) =>
            {
                Ty::Super(class as u16)
            }
            _ if let Some(class) = self.named_super(args) => Ty::Super(class),
            found if found.is_some() || !args.is_empty() => {
                self.report(Diagnostic::unsupported("this kind of `super` is", self.tree.span(id)));
                Ty::Unknown
            }
            _ => {
                let title = "`super` only works in a method";
                self.report(Diagnostic::new("E0205", title, self.tree.span(id), ""));
                Ty::Unknown
            }
        }
    }

    /// Reports `super()` in a function inside of another one, which has no object of its own.
    fn super_in_inner(&mut self, id: ExprId, mut outer: Option<u32>) {
        let tree = self.tree;
        while let Some(inner) = outer.and_then(|outer| tree.functions[outer as usize].inner) {
            outer = inner.outer;
        }
        let method = outer.map(|outer| &tree.functions[outer as usize]);
        let class = method.and_then(|code| code.class).map(|class| tree.name(tree.classes[class as usize].name));
        let own = method.and_then(|code| tree.params(code).first()).map(|param| tree.name(param.name));
        let title = "`super` needs a class and an object in a function that isn't a method";
        let problem = Diagnostic::new("E0205", title, tree.span(id), "");
        self.report(match (class, own) {
            (Some(class), Some(own)) => problem.help(format!("write `super({class}, {own})`")),
            _ => problem,
        });
    }

    /// The class in `super(Class, object)`.
    fn named_super(&mut self, args: &[Arg]) -> Option<u16> {
        let [Arg { name: None, value: class }, Arg { name: None, value }] = *args else { return None };
        let (Ty::Type(class), object) = (self.out.types[class.index()], self.out.types[value.index()]) else {
            return None;
        };
        let (Ty::Class(own) | Ty::Type(own) | Ty::ClassOf(own)) = object else { return None };
        let is_sure = self.has_one_order(own) || self.is_own_object(value, own) && self.keeps_own_object();
        self.out.known.in_line(own, class).filter(|_| is_sure)
    }

    /// Whether the same class comes after this one in all objects. It doesn't if a class below has
    /// several bases.
    fn has_one_order(&self, class: u16) -> bool {
        !self.out.known.copied.has(class.into()) && self.out.known.classes[class as usize].copy_of.is_none()
    }

    /// Whether the first parameter of a method is always the object that it belongs to.
    fn keeps_own_object(&mut self) -> bool {
        let Some(function) = self.current else { return false };
        let own = self.tree.params(&self.tree.functions[function as usize]).first().map(|param| param.name);
        own.is_some_and(|own| !self.is_set_again(own))
    }

    /// Whether `super()` finds what a class has, rather than an object.
    fn is_super_of_class(&self, object: ExprId) -> bool {
        let Expr::Call { args, .. } = self.tree[object] else { return false };
        match self.tree.args[args.range()] {
            [_, Arg { value, .. }] => matches!(self.out.types[value.index()], Ty::Type(_) | Ty::ClassOf(_)),
            _ => self.current.is_some_and(|f| self.tree.functions[f as usize].kind == MethodKind::Class),
        }
    }

    /// `super().name(...)`
    pub(crate) fn method_of_base(&mut self, id: ExprId, class: u16, name: Sym, args: &[Arg]) -> Ty {
        let (tree, object) = (self.tree, args[0].value);
        let base = self.out.known.classes[class as usize].base;
        if name == Sym::DUNDER_INIT {
            return self.init_of_base(id, base, &args[1..]);
        }
        let found = base.and_then(|base| self.out.known.classes[base as usize].method(name));
        let Some(function) = found.map(|first| self.version(id, first, &args[1..])) else {
            let title = format!(
                "the base of `{}` has no method `{}`",
                self.out.known.name(Ty::Class(class)),
                tree.symbols.name(name)
            );
            self.report(Diagnostic::new("E0303", title, self.member_span(object, name), ""));
            args[1..].iter().for_each(|a| _ = self.value(a.value));
            return Ty::Unknown;
        };
        if self.is_super_of_class(object)
            && !matches!(tree.functions[function as usize].kind, MethodKind::Class | MethodKind::Static)
        {
            let what = format!("calling `{}` without an object is", tree.symbols.name(name));
            self.report(Diagnostic::unsupported(&what, self.member_span(object, name)));
        }
        self.note_call(id, function);
        let code = &tree.functions[function as usize];
        if code.remarks.is_abstract && !code.remarks.has_code {
            let title = format!("`{}` is abstract, so there is nothing to call", tree.name(code.name));
            let problem = Diagnostic::new("E0205", title, self.member_span(object, name), "");
            self.report(problem.also(tree.name_span(code.name), "defined here"));
        }
        self.arguments(id, function, &args[1..], (code.kind != MethodKind::Static) as usize);
        if let Some(building) = &self.building {
            match code.kind {
                MethodKind::Object => {
                    self.settle_new(self.tree.span(id), self.on_new(building.class, function, 0), "method");
                }
                _ => self.let_out(self.callee_span(id)),
            }
        }
        self.result_of(function, class)
    }

    /// `super().__init__(...)`
    fn init_of_base(&mut self, id: ExprId, base: Option<u16>, args: &[Arg]) -> Ty {
        if self.building.is_none() {
            let what = "calling `__init__` outside of another one is";
            self.report(Diagnostic::unsupported(what, self.callee_span(id)));
            return Ty::Unknown;
        }
        if base.is_some_and(|base| self.out.known.is_fixed(base)) {
            // Only making the object gives it a value.
            if let Some(arg) = args.first() {
                let title = "object.__init__() takes exactly one argument (the instance to initialize)";
                self.report(Diagnostic::new("E0202", title, self.tree.span(arg.value), ""));
            }
            return Ty::None;
        }
        let known = base.map(|base| &self.out.known.classes[base as usize]);
        if known.is_some_and(|known| known.init.is_none()) && base.is_some_and(|base| self.has_other_data(base)) {
            let what = "calling the `__init__` of a data class before another one is";
            self.report(Diagnostic::unsupported(what, self.callee_span(id)));
            return Ty::None;
        }
        match (known.and_then(|c| c.init), known.and_then(|c| c.taken)) {
            _ if base.is_some_and(|base| self.out.known.takes_anything(base)) => {
                self.exception_arguments(id, base.expect("just checked"), args);
                return Ty::None;
            }
            (Some(init), _) if self.only_sees_group(id, base, init) => {
                // This is the one of `BaseException`, which doesn't change the group.
                self.out.sees_group.insert(id.index() as u32);
                self.exception_arguments(id, base.expect("just checked"), args);
                return Ty::None;
            }
            (Some(init), _) => {
                let init = self.init_for(id, base.expect("it has an `__init__`"), init, args);
                self.note_call(id, init);
                self.arguments(id, init, args, 1);
            }
            (None, Some(count)) => {
                let known = known.expect("only a class takes attributes");
                let (name, fields) = (known.name, known.fields[..count as usize].to_vec());
                let post = known.method(Sym::POST_INIT);
                post.inspect(|&post| self.note_call(id, post));
                self.fill(id, name, &fields, args);
            }
            (None, None) => {
                let name = Name { sym: Sym::DUNDER_INIT, at: self.callee_span(id).lo };
                self.match_arguments(id, name, &[], &[], args);
            }
        }
        base.inspect(|&base| self.base_is_set(self.callee_span(id), base));
        Ty::None
    }

    /// `isinstance(value, Name)`, or with several classes in a tuple.
    pub(crate) fn is_instance(&mut self, id: ExprId, args: &[Arg]) -> Ty {
        const CALLABLE: Sym = Sym::of(Builtin::Callable);
        let &[Arg { value, .. }, Arg { value: classes, .. }] = args else {
            let title = "`isinstance` needs a value and a class";
            self.report(Diagnostic::new("E0205", title, self.tree.span(id), ""));
            return Ty::Bool;
        };
        self.value(value);
        let ty = self.settle(value);
        if self.out.types[classes.index()] == Ty::BuiltIn(Builtin::Type) {
            return self.asks_for_type(id, value, classes, ty);
        }
        if let Some(ty) = self.is_held_instance(id, value, classes) {
            return ty;
        }
        self.note_asked(value);
        self.out.asked_too.remove(&classes);
        self.learn_tested(ty, classes);
        if !self.tree.generics.is_empty() {
            self.class_for(ty, classes);
        }
        if self.tree.has_proxies {
            self.ask_proxy(ty, classes);
        }
        let written = self.tested_classes(classes);
        self.find_stand_ins(ty, classes);
        if let Ty::ClassOf(_) = self.out.types[classes.index()] {
            if let Ty::Union(_) = self.out.known.sure(ty) {
                let what = format!("testing {} for a class that is only known while running is", self.a(ty));
                self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
            }
            let is_generic = |class: &typhon_syntax::Class| class.generic.is_some();
            let written = &self.tree.classes[self.tree.prelude.classes as usize..];
            if self.out.types[classes.index()] == self.out.known.any_class.map_or(Ty::Unknown, Ty::ClassOf)
                && written.iter().any(is_generic)
            {
                let what = "`isinstance` with any class, where some classes have type parameters, is";
                self.report(Diagnostic::unsupported(what, self.tree.span(id)));
            }
        } else if !matches!(self.out.types[classes.index()], Ty::Type(_) | Ty::Unknown)
            && !matches!(self.out.types[classes.index()], Ty::BuiltIn(builtin) if Types::is_type(builtin))
            && !matches!(self.tree[classes], Expr::Name(CALLABLE))
            && !self.is_exact(classes)
        {
            let title = "the second argument of `isinstance` has to be a class";
            self.report(Diagnostic::new("E0205", title, self.tree.span(classes), ""));
        }
        for wanted in written {
            let Ty::Type(class) = wanted else { continue };
            if let Some(above) = self.may_generate(ty, class) {
                let (above, class) = (self.a(above), self.a(Ty::Class(class)));
                let what = format!("asking whether {above} is {class} is");
                let help = "it knows that if the function that makes it says `-> Generator[...]`";
                self.report(Diagnostic::unsupported(&what, self.tree.span(id)).help(help));
            } else if self.is_based(Ty::Class(class)) {
                self.asks_class(id, ty, Some(Ty::Class(class)));
            }
        }
        self.can_be_checked(ty, classes);
        self.asks_for_record(classes);
        Ty::Bool
    }
}

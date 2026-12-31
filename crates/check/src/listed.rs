//! `dir(x)`: the names that Python lists for an object or a class of the program.

use crate::by_name::OBJECT;
use crate::walk::Checker;
use crate::{Kind, Ty, Types};
use std::collections::BTreeSet;
use typhon_base::{Source, Span};
use typhon_syntax::{ClassKind, Do, Expr, Like, Protocol, Say, Sym, listed};

/// What every class has that is written in Python.
const WRITTEN: &str = "__firstlineno__ __module__ __static_attributes__";
const DATA: &str = "__annotate_func__ __annotations_cache__ __dataclass_fields__ __dataclass_params__ __match_args__ \
                    __replace__";
const GENERIC: &str = "__class_getitem__ __orig_bases__ __parameters__ __type_params__";
const ABSTRACT: &str = "__abstractmethods__ __slots__ _abc_impl";

/// What a failure of the system has.
const OF_SYSTEM: &str = if cfg!(windows) {
    "characters_written errno filename filename2 strerror winerror"
} else {
    "characters_written errno filename filename2 strerror"
};

/// The exceptions that have more than all others.
const ERRORS: [(&str, &str); 14] = [
    ("AttributeError", "name obj"),
    ("BaseExceptionGroup", "__class_getitem__ derive exceptions message split subgroup"),
    ("ExceptionGroup", "__module__ __weakref__"),
    ("ImportCycleError", "msg name name_from path"),
    ("ImportError", "msg name name_from path"),
    ("NameError", "name"),
    ("OSError", OF_SYSTEM),
    ("StopIteration", "value"),
    ("SyntaxError", "_metadata end_lineno end_offset filename lineno msg offset print_file_and_line text"),
    ("SystemExit", "code"),
    ("UnicodeDecodeError", "encoding end object reason start"),
    ("UnicodeEncodeError", "encoding end object reason start"),
    ("UnicodeError", ""),
    ("UnicodeTranslateError", "encoding end object reason start"),
];

pub(crate) type Listed = BTreeSet<String>;

impl Checker<'_, '_> {
    /// The names that `dir` lists for each class that a value can have.
    pub(crate) fn listed_names(&self, ty: Ty) -> Option<Vec<(Option<u16>, Listed)>> {
        let known = &self.out.known;
        let of_type = |name: &str| {
            let names = listed::of_type(name)?.into_iter().map(String::from).collect();
            Some(vec![(None, names)])
        };
        match ty {
            Ty::Int | Ty::Bool => return of_type("int"),
            Ty::Float => return of_type("float"),
            Ty::Str => return of_type("str"),
            Ty::Type(class) | Ty::ClassOf(class) => {
                let all = known.family(class).map(|class| Some((Some(class), self.names_of_class(class, false)?)));
                return all.collect();
            }
            _ => {}
        }
        match known.kind(ty) {
            Some(Kind::List) => return of_type("list"),
            Some(Kind::Dict) => return of_type("dict"),
            Some(Kind::Set) => return of_type("set"),
            Some(Kind::Tuple) => return of_type("tuple"),
            Some(Kind::Bytes) => return of_type("bytes"),
            Some(Kind::ByteArray) => return of_type("bytearray"),
            None if matches!(ty, Ty::Tuple(_)) => return of_type("tuple"),
            None => {}
        }
        if let Ty::Class(class) = ty
            && let Some(names) = self.names_of_python(class)
        {
            return Some(vec![(None, names.into_iter().map(String::from).collect())]);
        }
        let all = self.classes_of(ty)?.into_iter();
        all.map(|class| Some((Some(class), self.names_of_class(class, true)?))).collect()
    }

    /// What Python lists for a class that the library writes for one of its own types.
    pub(crate) fn names_of_python(&self, class: u16) -> Option<Vec<&'static str>> {
        let name = self.tree.classes[class as usize].name;
        if self.tree.sentinels.iter().any(|known| known.1 == name.sym) {
            return listed::of_type("sentinel");
        }
        let is_library = Source::is_library(self.source.file_of(name.at));
        is_library.then(|| listed::of_type(self.tree.name(name))).flatten()
    }

    /// Puts these names into a list.
    pub(crate) fn fill_names(&self, ty: Ty) -> Vec<Do> {
        let (mut body, found) = (vec![], Say::Param(1));
        for (class, names) in self.listed_names(ty).unwrap_or_default() {
            let names = names.into_iter().map(Say::Text).collect();
            let mut own = vec![Do::Say(found.clone().method("extend", vec![Say::List(names)]))];
            let is_object = !matches!(ty, Ty::Type(_) | Ty::ClassOf(_));
            for (hidden, name) in class.filter(|_| is_object).into_iter().flat_map(|class| self.hidden_names(class)) {
                let remove = Do::Say(found.clone().method("remove", vec![Say::Text(name)]));
                own.push(Do::If(OBJECT.attribute(hidden), vec![remove]));
            }
            if let Some(notes) = class.filter(|_| is_object).and_then(|class| self.notes_of(class)) {
                let add = Do::Say(found.clone().method("append", vec![Say::Text("__notes__".into())]));
                let has_none = Say::Same(Box::new(OBJECT.attribute(notes)), Box::new(Say::None));
                let sort = Do::Say(found.clone().method("sort", vec![]));
                own.push(Do::If(Say::Not(Box::new(has_none)), vec![add, sort]));
            }
            if let Some(extras) = class.filter(|_| is_object).and_then(|class| self.out.known.extras(class)) {
                let args = vec![found.clone(), OBJECT.attribute(extras)];
                own.push(Do::Say(Say::Call(self.library_name("_add_names"), args)));
            }
            if let Some(space) = class.and_then(|class| self.bases_of(class).find(|&class| self.is_namespace(class))) {
                let all = OBJECT.attribute(self.out.known.classes[space as usize].fields[0].name.sym);
                own.push(Do::Say(Say::Call(self.library_name("_add_names"), vec![found.clone(), all])));
            }
            own.push(Do::Return(found.clone()));
            match class {
                Some(class) => body.push(Do::If(self.test_for(ty, class), own)),
                None => body.extend(own),
            }
        }
        body.push(Do::Return(found));
        body
    }

    /// The attribute with the notes of an exception, if the program adds any. Python has it from the
    /// first one on.
    fn notes_of(&self, class: u16) -> Option<Sym> {
        let known = &self.out.known;
        let place = known.rare_field(self.tree, "_notes").filter(|_| known.is_exception(class))?;
        Some(known.classes[Types::EXCEPTION as usize].fields[place as usize].name.sym)
    }

    /// What says that an object lacks an attribute, with the name of that one. A `@cached_property`
    /// has a name in the class as well.
    fn hidden_names(&self, class: u16) -> Vec<(Sym, String)> {
        let known = &self.out.known.classes[class as usize];
        let name = |index: usize| self.tree.full_name(known.fields[index].name).into_owned();
        let own = (0..known.fields.len()).filter(|&index| !self.is_behind(known.fields[index].name.sym));
        own.filter_map(|index| Some((known.hidden(index)?, name(index)))).collect()
    }

    pub(crate) fn names_of_class(&self, class: u16, is_object: bool) -> Option<Listed> {
        let (tree, known) = (self.tree, &self.out.known);
        let mut all = Listed::new();
        let mut add = |names: &str| all.extend(names.split(' ').filter(|name| !name.is_empty()).map(String::from));
        add(listed::OBJECT);
        let mut has_dict = false;
        let is_written = |span: Span, name: &str| self.source.snippet(span) == name;
        // The compiler puts classes above others that stand for several of them. A protocol is above
        // every class that has all it asks for, whether that says so or not.
        let is_base = |class: u16, below: u16| {
            known.classes[class as usize].kind != ClassKind::Union
                && self.source.file_of(tree.classes[class as usize].name.at) != Source::PRELUDE
                && (known.classes[class as usize].protocol == Protocol::No
                    || tree.more_bases.iter().any(|base| base.0 == below.into()))
        };
        let mut at = Some(class);
        while let Some(number) = at {
            let (code, class) = (&tree.classes[number as usize], &known.classes[number as usize]);
            let own = tree.name(code.name);
            if self.is_namespace(number) {
                has_dict = true;
                add("__replace__");
                at = class.base;
                continue;
            }
            if Source::is_library(code.file as usize) {
                if !known.is_exception(number) {
                    return None;
                }
                add(listed::EXCEPTION);
                add(ERRORS.iter().find(|error| error.0 == own).map_or("", |error| error.1));
                at = class.base;
                continue;
            }
            if code.members > 0
                || code.like != Like::Nothing
                || code.kind != ClassKind::Written
                || class.also.iter().any(|&other| is_base(other, number))
            {
                return None;
            }
            add(WRITTEN);
            if self.is_abstract(number)? {
                add(ABSTRACT);
            }
            if code.generic.is_some() {
                add(GENERIC);
            }
            if code.data.is_some() {
                add(DATA);
            }
            let has_slots = self.has_slots(number);
            for function in &tree.functions[code.methods.0 as usize..code.methods.1 as usize] {
                let name = function.name;
                if function.class == Some(number.into()) && is_written(tree.name_span(name), tree.name(name)) {
                    add(&tree.full_name(name));
                }
            }
            let mut has_types = false;
            for shared in &tree.shared[code.shared.range()] {
                has_types |= shared.ty.is_some();
                if !shared.is_default && is_written(tree.name_span(shared.name), tree.name(shared.name)) {
                    add(&tree.full_name(shared.name));
                }
            }
            for field in &tree.params[code.fields.range()] {
                has_types = true;
                // What a function makes for each object isn't in the class.
                let is_there = field.default.is_some_and(|value| !matches!(tree[value], Expr::Call { .. }));
                if is_there || is_object || has_slots {
                    add(&tree.full_name(field.name));
                }
            }
            if has_types {
                add("__annotate_func__");
            }
            for nested in tree.nested.iter().filter(|nested| nested.around == code.name.sym) {
                add(tree.symbols.name(nested.name));
            }
            if has_slots {
                add("__slots__");
            }
            has_dict |= !has_slots;
            for field in class.fields.iter().filter(|_| is_object || has_slots) {
                if !Source::is_library(self.source.file_of(field.name.at)) {
                    add(&tree.full_name(field.name));
                }
            }
            at = class.base;
        }
        if has_dict {
            add("__dict__ __weakref__");
        }
        Some(all)
    }

    /// Whether a class has `ABC` as its base. Nothing if it is one of the others that leave
    /// something in the class.
    fn is_abstract(&self, class: u16) -> Option<bool> {
        let code = &self.tree.classes[class as usize];
        let header = self.source.text_after(self.tree.name_span(code.name).hi).trim_start();
        let base = code.base.map(|base| self.tree.name(base));
        let bases = match header.strip_prefix('[') {
            Some(rest) => rest.split_once(']').map_or("", |parts| parts.1),
            None => header,
        };
        let Some(bases) = bases.strip_prefix('(') else { return Some(false) };
        let first: &str = bases.split([')', ',', '[']).next().unwrap_or_default().trim();
        match first.rsplit('.').next().unwrap_or_default() {
            "" | "object" => Some(false),
            "ABC" => Some(true),
            name => (Some(name) == base).then_some(false),
        }
    }
}

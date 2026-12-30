//! Which types `json` can write and read.

use crate::walk::Checker;
use crate::{Kind, Ty, Types};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{Arg, ClassKind, ExprId, Like, Name, Sym};

/// What was written up to now, and where each type is that comes back.
struct Form<'s> {
    text: String,
    opened: Vec<(Ty, usize)>,
    shape_of: &'s dyn Fn(Ty) -> u16,
}

impl Types {
    /// A type in the few letters that the runtime reads: `i`, `f`, `b`, `s`, `n`, `[` before the
    /// type of the items, `{` before the one of the values, and several between parentheses. The
    /// brackets come with the number of their shape. A `TypedDict` is written as
    /// `<7,1Movie;name:srating?f>`: its shape, how many keys it needs, its name, and the type of each
    /// key. `@12;` stands for the type that starts at the letter with that number.
    pub fn json_form(&self, ty: Ty, shape_of: &dyn Fn(Ty) -> u16) -> String {
        let mut form = Form { text: String::new(), opened: vec![], shape_of };
        self.write_form(ty, &mut form);
        form.text
    }

    fn write_form(&self, ty: Ty, form: &mut Form) {
        let here = form.text.len();
        if let Some(known) = form.opened.iter().find(|known| known.0 == ty) {
            form.text += &format!("@{};", known.1);
            return;
        }
        match ty {
            Ty::Int => form.text.push('i'),
            Ty::Float => form.text.push('f'),
            Ty::Bool => form.text.push('b'),
            Ty::Str => form.text.push('s'),
            Ty::List(_) => {
                form.text += &format!("[{}", (form.shape_of)(ty));
                self.write_form(self.item(ty).unwrap_or(Ty::None), form);
            }
            Ty::Dict(_) if let Some(record) = self.record(ty) => {
                form.opened.push((ty, here));
                let needed = record.keys.iter().filter(|key| key.is_required).count();
                form.text += &format!("<{},{needed}{};", (form.shape_of)(ty), record.text);
                for key in &record.keys {
                    form.text += &key.text;
                    form.text.push(if key.is_required { ':' } else { '?' });
                    self.write_form(key.ty, form);
                }
                form.text.push('>');
            }
            Ty::Dict(_) => {
                form.text += &format!("{{{}", (form.shape_of)(ty));
                self.write_form(self.entry(ty).map_or(Ty::None, |entry| entry.1), form);
            }
            Ty::Maybe(_) | Ty::Union(_) => {
                if self.anything(ty).is_some() || self.is_recursive(self.sure(ty)) {
                    form.opened.push((ty, here));
                }
                form.text.push('(');
                if self.anything(ty).is_some() {
                    // JSON gives nothing else, whatever other places put into it.
                    let list = self.lists.iter().position(|&list| list == (ty, Kind::List));
                    let dict = self.dicts.iter().position(|&dict| dict == (Ty::Str, ty));
                    let nested = [list.map(|at| Ty::List(at as u16)), dict.map(|at| Ty::Dict(at as u16))];
                    let plain = [Ty::Int, Ty::Float, Ty::Bool, Ty::Str].into_iter();
                    plain.chain(nested.into_iter().flatten()).for_each(|ty| self.write_form(ty, form));
                } else {
                    self.choices(self.sure(ty)).into_iter().for_each(|ty| self.write_form(ty, form));
                }
                form.text += if matches!(ty, Ty::Maybe(_)) || self.anything(ty).is_some() { "n)" } else { ")" };
            }
            _ => form.text.push('n'),
        }
    }
}

impl Checker<'_, '_> {
    /// `json.dumps([])` and `json.dumps(None)` need no type for items that aren't there. The same
    /// goes for `pickle`.
    pub(crate) fn type_for_json(&mut self, function: u32, args: &[Arg]) -> Option<Ty> {
        let name = self.tree.functions[function as usize].name;
        let value = args.first().filter(|arg| arg.name.is_none())?.value;
        let is_library = ["json", "pickle"].iter().any(|module| self.is_in_library(name, module));
        if !matches!(self.tree.name(name), "dumps" | "dump") || !is_library {
            return None;
        }
        let ty = self.out.types[value.index()];
        Some(self.out.known.settled(ty)).filter(|&settled| settled != ty)
    }

    /// Whether something belongs to this module, and that is the one of the library.
    pub(crate) fn is_in_library(&self, name: Name, module: &str) -> bool {
        self.is_inside_library(name.at, module)
    }

    pub(crate) fn is_inside_library(&self, at: u32, module: &str) -> bool {
        let file = self.source.file_of(at);
        Source::is_library(file) && self.source.files()[file].module == module
    }

    /// Notes the members inside of a value that are written as the text or the number that they are.
    pub(crate) fn note_written(&mut self, id: ExprId, ty: Ty) {
        let mut found = vec![];
        self.out.known.each_class(ty, |class| found.push(class));
        found.retain(|&class| self.is_written_plain(class));
        for class in found {
            self.out.known.written.insert(class.into());
            self.note_plain(id, class);
        }
    }

    fn is_written_plain(&self, class: u16) -> bool {
        self.tree.classes[class as usize].is_enum() && self.out.known.classes[class as usize].is_value()
    }

    /// `json.dumps(value)`
    pub(crate) fn check_written(&mut self, ty: Ty, span: Span) {
        let (mut open, mut unions) = (vec![ty], vec![]);
        while let Some(ty) = open.pop() {
            let known = &self.out.known;
            match ty {
                Ty::Int
                | Ty::Float
                | Ty::Bool
                | Ty::Str
                | Ty::None
                | Ty::Unknown
                | Ty::Empty(Kind::List | Kind::Dict) => {}
                // The runtime looks at what is there.
                Ty::Maybe(_) | Ty::Union(_) if known.anything(ty).is_some() => {}
                Ty::List(_) if !known.has_bytes(ty) => open.extend(known.item(ty)),
                Ty::Tuple(_) => open.extend(known.parts(ty).into_iter().flatten()),
                Ty::Maybe(_) | Ty::Union(_) => known.open_union(known.sure(ty), &mut unions, &mut open),
                Ty::Dict(_) => {
                    let (key, value) = known.entry(ty).expect("it is a dictionary");
                    open.push(value);
                    let is_plain = |&ty: &Ty| {
                        let is_member = matches!(ty, Ty::Class(class) if self.is_written_plain(class));
                        let ty = if is_member || self.is_based(ty) { self.plain_type(ty) } else { ty };
                        ty.is_number() || matches!(ty, Ty::Str | Ty::None)
                    };
                    if !known.alternatives(key).iter().all(is_plain) {
                        let problem =
                            Diagnostic::new("E0201", format!("{} can't be written as JSON", self.a(ty)), span, "");
                        return self.report(problem.help("a key has to be a text, a number, a bool or `None`"));
                    }
                }
                Ty::Class(class) if known.classes[class as usize].kind == ClassKind::Union => {
                    open.extend(known.classes[class as usize].of.iter().map(|&class| Ty::Class(class)));
                }
                Ty::Class(class) if self.is_based(ty) => {
                    if self.out.has_own_items(self.tree, class) {
                        let what = format!("writing {} with its own `items` as JSON is", self.a(ty));
                        let problem = Diagnostic::unsupported(&what, span);
                        return self.report(problem.help("`dict(...)` makes a dictionary of it, which works"));
                    }
                    open.push(self.plain_type(ty));
                }
                Ty::Class(class) if self.own_dict(class).is_some() => {
                    let problem = Diagnostic::unsupported(&format!("writing {} as JSON is", self.a(ty)), span);
                    return self.report(problem.help("`dict(...)` makes a dictionary of it, which works"));
                }
                Ty::Class(class) if self.is_written_plain(class) => {}
                Ty::Class(class) if self.tree.classes[class as usize].like == Like::Tuple => {
                    open.extend(known.classes[class as usize].fields.iter().filter_map(|field| field.ty));
                }
                _ => {
                    let problem =
                        Diagnostic::new("E0201", format!("{} can't be written as JSON", self.a(ty)), span, "");
                    let help = match ty {
                        Ty::Set(_) => "`sorted(...)` makes a list of it",
                        Ty::List(_) => "`.hex()` or `.decode()` makes text of it",
                        Ty::Class(class) if self.tree.classes[class as usize].is_enum() => "its `value` works",
                        _ => "that works for dictionaries, lists, tuples, texts, numbers, bools and `None`",
                    };
                    return self.report(problem.help(help));
                }
            }
        }
    }

    /// The names of every `Any` and `object` that a type has inside.
    pub(crate) fn anything_inside(&self, ty: Ty) -> Vec<Sym> {
        let (mut open, mut unions, mut found) = (vec![ty], vec![], vec![]);
        let known = &self.out.known;
        while let Some(ty) = open.pop() {
            match (ty, known.anything(ty)) {
                (Ty::Maybe(_) | Ty::Union(_), Some(name)) => found.push(name),
                (Ty::Maybe(_) | Ty::Union(_), _) => known.open_union(known.sure(ty), &mut unions, &mut open),
                (Ty::List(_), _) => open.extend(known.item(ty)),
                (Ty::Tuple(_), _) => open.extend(known.parts(ty).into_iter().flatten().chain(known.item(ty).as_ref())),
                (Ty::Dict(_), _) => open.extend(known.entry(ty).map(|entry| entry.1)),
                _ => {}
            }
        }
        found
    }

    /// Notes what JSON can put into an `Any` or an `object` that a type has inside.
    pub(crate) fn learn_from_json(&mut self, ty: Ty) {
        for name in self.anything_inside(ty) {
            let whole = self.whatever(name);
            let known = &mut self.out.known;
            let nested = [known.list_of(whole), known.dict_of(Ty::Str, whole)];
            [Ty::Int, Ty::Float, Ty::Bool, Ty::Str].iter().chain(&nested).for_each(|&ty| self.learn_anything(name, ty));
        }
    }

    /// Whether `json.dumps(value)` can find something that only `JSONEncoder` replaces by what is
    /// written: a class of the library that is below `dict` in Python.
    pub(crate) fn needs_encoder(&self, function: u32, args: &[Arg]) -> bool {
        let name = self.tree.functions[function as usize].name;
        let is_it = matches!(self.tree.name(name), "dumps" | "dump") && self.is_in_library(name, "json");
        let Some(value) = args.first().filter(|_| is_it) else { return false };
        let known = &self.out.known;
        let (mut open, mut seen) = (vec![self.out.types[value.value.index()]], vec![]);
        while let Some(ty) = open.pop() {
            if seen.contains(&ty) {
                continue;
            }
            seen.push(ty);
            match ty {
                Ty::Class(class) if known.classes[class as usize].is_dictionary => return true,
                Ty::Class(class) if known.classes[class as usize].kind == ClassKind::Union => {
                    open.extend(known.classes[class as usize].of.iter().map(|&class| Ty::Class(class)));
                }
                Ty::Class(class) if self.tree.classes[class as usize].like == Like::Tuple => {
                    open.extend(known.classes[class as usize].fields.iter().filter_map(|field| field.ty));
                }
                Ty::Maybe(_) | Ty::Union(_) => open.extend(known.choices(known.sure(ty))),
                Ty::List(_) => open.extend(known.item(ty)),
                Ty::Tuple(_) => open.extend(known.parts(ty).into_iter().flatten().chain(known.item(ty).as_ref())),
                Ty::Dict(_) => open.extend(known.entry(ty).map(|entry| entry.1)),
                _ => {}
            }
        }
        false
    }

    /// Notes that everything without a form in JSON that an `Any` has inside gets into an `Any`
    /// itself, where the program says what stands for it.
    pub(crate) fn learn_without_json(&mut self, ty: Ty) {
        let known = &self.out.known;
        let (mut open, mut seen, mut unions, mut found) = (known.choices(known.sure(ty)), vec![], vec![], vec![]);
        while let Some(ty) = open.pop() {
            match ty {
                _ if known.anything(ty).is_some() || seen.contains(&ty) => continue,
                Ty::Maybe(_) | Ty::Union(_) => known.open_union(known.sure(ty), &mut unions, &mut open),
                Ty::List(_) if !known.has_bytes(ty) => open.extend(known.item(ty)),
                Ty::Tuple(_) if !known.has_bytes(ty) => {
                    open.extend(known.parts(ty).into_iter().flatten().chain(known.item(ty).as_ref()));
                }
                Ty::Dict(_) => open.extend(known.entry(ty).map(|entry| entry.1)),
                Ty::Class(_) if self.is_based(ty) => open.push(self.plain_type(ty)),
                Ty::Class(class) if self.tree.classes[class as usize].like == Like::Tuple => {
                    open.extend(known.classes[class as usize].fields.iter().filter_map(|field| field.ty));
                }
                Ty::Class(_) | Ty::Set(_) | Ty::List(_) | Ty::Tuple(_) => found.push(ty),
                _ => {}
            }
            seen.push(ty);
        }
        found.into_iter().for_each(|ty| self.learn_anything(Sym::ANY, ty));
    }

    /// `json.loads(text)`, for a place with this type.
    pub(crate) fn check_read(&mut self, ty: Ty, span: Span) {
        let (mut open, mut unions) = (vec![ty], vec![]);
        while let Some(ty) = open.pop() {
            let known = &self.out.known;
            let help = match ty {
                Ty::Int | Ty::Float | Ty::Bool | Ty::Str | Ty::None | Ty::Unknown => continue,
                Ty::Maybe(_) | Ty::Union(_) if known.anything(ty).is_some() => continue,
                Ty::List(_) if known.kind(ty) == Some(Kind::List) => {
                    open.extend(known.item(ty));
                    continue;
                }
                Ty::Dict(_) if let Some(record) = known.record(ty) => {
                    if !unions.contains(&ty) {
                        unions.push(ty);
                        open.extend(record.keys.iter().map(|key| key.ty));
                    }
                    continue;
                }
                Ty::Dict(_) => {
                    let (key, value) = known.entry(ty).expect("it is a dictionary");
                    open.push(value);
                    if key == Ty::Str {
                        continue;
                    }
                    "the keys are always texts: `dict[str, ...]`"
                }
                Ty::Maybe(_) | Ty::Union(_) => {
                    let all = known.choices(known.sure(ty));
                    let count = |kind: fn(&&Ty) -> bool| all.iter().filter(kind).count();
                    if count(|ty| matches!(ty, Ty::List(_))) < 2 && count(|ty| matches!(ty, Ty::Dict(_))) < 2 {
                        known.open_union(known.sure(ty), &mut unions, &mut open);
                        continue;
                    }
                    let what = format!("telling the types in `{}` apart in JSON is", known.name(ty));
                    return self.report(Diagnostic::unsupported(&what, span));
                }
                Ty::List(_) | Ty::Tuple(_) => "it has lists: `list[...]`",
                _ => "read a dictionary, and make the object from what is in it",
            };
            let problem = Diagnostic::new("E0201", format!("JSON never gives {}", self.a(ty)), span, "");
            return self.report(problem.help(help));
        }
    }
}

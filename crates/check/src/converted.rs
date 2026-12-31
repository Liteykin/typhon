//! `asdict` and `astuple` from `dataclasses`. Python looks at every value while the program runs.
//! Here, each type gets a function of its own, and this writes what is in it.

use crate::by_name::{How, Named, OBJECT, What};
use crate::walk::Checker;
use crate::written::Asked;
use crate::{Kind, Ty};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{
    Arg, Builtin, ClassKind, CompareOp, Do, Expr, ExprId, Guard, Item, Like, Name, Say, StmtKind, Sym, Tree,
};

/// What `Converted(value, ...)` stands for. The numbers are places in its arguments.
#[derive(Clone, Debug)]
pub(crate) enum Made {
    /// The value itself, because nobody can change it.
    Same,
    /// `function(value)`
    Call(usize),
    /// `{"name": function(value.name), ...}`
    Dict(Vec<Name>),
    /// `(function(value.name), ...)`
    Row(Vec<Name>),
    /// `(function(value[0]), ...)`, with so many parts
    Parts(usize),
    /// `None if value is None else function(value)`
    Maybe,
    /// `function(value) if isinstance(value, Name) else function(value)`
    Either(Sym),
}

/// What the library calls the functions for `vars` and `dir`.
const ATTRIBUTES: &str = "Attributes";
const NAMES: &str = "Names";
/// The same for what is a data class in an `Any`.
const DATA: &str = "DataFields";

const ITSELF: usize = 1;
const LIST: usize = 2;
const ROW: usize = 3;
const MAP: usize = 4;
const COPY: usize = 5;
const ANY: usize = 6;

/// Why a type has no counterpart.
enum Problem {
    ContainsItself(Ty),
    HasOthersBelow(u16),
    /// A class of the library or a `NamedTuple` with a data class in it.
    Inside(Ty),
    /// A dictionary with data classes as its keys.
    AsKey(Ty),
}

/// Whether each type needs a copy of this function, because what is in it gets replaced.
pub(crate) fn is_converted(tree: &Tree, item: Item) -> bool {
    let Item::Function(number) = item else { return false };
    let first = tree.functions[number as usize].body.0;
    let returned = if let StmtKind::Return(Some(value)) = tree[first].kind { tree[value] } else { return false };
    number < tree.prelude.functions
        && matches!(returned, Expr::Call { callee, .. } if ["Converted", ATTRIBUTES, NAMES, DATA].contains(&tree.symbols.name(callee)))
}

impl Made {
    /// Puts this into a function that returns `Converted(value, ...)`. The parts of an expression
    /// come before it, in the order in which they run.
    pub fn write(&self, tree: &mut Tree, function: u32) {
        let first = tree.functions[function as usize].body.0;
        let StmtKind::Return(Some(whole)) = tree[first].kind else { return };
        let Expr::Call { args, .. } = tree[whole] else { return };
        let args: Vec<Expr> = tree.args[args.range()].iter().map(|arg| tree[arg.value]).collect();
        tree.returns_instead(function, |tree| self.make(&mut Maker { span: tree.span(whole), tree, args }));
    }

    fn make(&self, new: &mut Maker) -> ExprId {
        let value = new.args[0];
        match self {
            Made::Same => new.add(value),
            &Made::Call(function) => new.call(function, |new| new.add(value)),
            Made::Dict(names) => {
                let mut all = vec![];
                for &name in names {
                    let text = new.tree.full_name(name).into_owned();
                    let text = new.tree.keep_text(text);
                    all.extend([new.add(Expr::Str(text)), new.part(name.sym)]);
                }
                let all = new.tree.keep_items(&all);
                new.add(Expr::Dict(all))
            }
            Made::Row(names) => {
                let all: Vec<ExprId> = names.iter().map(|name| new.part(name.sym)).collect();
                let all = new.tree.keep_items(&all);
                new.add(Expr::Tuple(all))
            }
            &Made::Parts(count) => {
                let part = |place: usize| {
                    new.call(ITSELF, |new| {
                        let [object, index] = [value, Expr::Int(place as u64)].map(|e| new.add(e));
                        new.add(Expr::Item { object, index })
                    })
                };
                let all: Vec<ExprId> = (0..count).map(part).collect();
                let all = new.tree.keep_items(&all);
                new.add(Expr::Tuple(all))
            }
            Made::Maybe => {
                let [object, none] = [value, Expr::NoneValue].map(|e| new.add(e));
                let test = new.add(Expr::Compare(CompareOp::Is, object, none));
                new.either(test, |new| new.add(Expr::NoneValue))
            }
            &Made::Either(class) => {
                let both = [value, Expr::Name(class)].map(|e| new.add(e));
                let args = new.tree.keep_args(&both);
                let test = new.add(Expr::Call { callee: Sym::of(Builtin::IsInstance), args });
                new.either(test, |new| new.call(ITSELF, |new| new.add(value)))
            }
        }
    }
}

struct Maker<'m, 't> {
    tree: &'m mut Tree<'t>,
    span: Span,
    /// Those of `Converted`: the value, and the functions.
    args: Vec<Expr>,
}

impl Maker<'_, '_> {
    fn add(&mut self, expr: Expr) -> ExprId {
        self.tree.add_made(expr, self.span)
    }

    fn call(&mut self, function: usize, value: impl FnOnce(&mut Self) -> ExprId) -> ExprId {
        let Expr::Name(callee) = self.args[function] else { unreachable!("the library gives functions") };
        let value = value(self);
        let args = self.tree.keep_args(&[value]);
        self.add(Expr::Call { callee, args })
    }

    /// `function(value.name)`
    fn part(&mut self, name: Sym) -> ExprId {
        self.call(ITSELF, |new| {
            let object = new.add(new.args[0]);
            new.add(Expr::Attribute { object, name })
        })
    }

    /// `then if test else function(value)`
    fn either(&mut self, test: ExprId, then: impl FnOnce(&mut Self) -> ExprId) -> ExprId {
        let value = self.args[0];
        let mut start = self.tree.exprs.len();
        let then = then(self);
        self.tree.guards.push(Guard { from: ExprId::new(start), to: then, test, holds: true });
        start = self.tree.exprs.len();
        let other = self.call(ITSELF, |new| new.add(value));
        self.tree.guards.push(Guard { from: ExprId::new(start), to: other, test, holds: false });
        self.add(Expr::IfElse { test, then, other })
    }
}

impl Checker<'_, '_> {
    /// The type of what these functions return, for one with this type.
    pub(crate) fn type_of_converted(&mut self, id: ExprId, function: u32, args: &[Arg], of: Option<Ty>) -> Option<Ty> {
        if !self.is_in_library(self.tree.functions[function as usize].name, "dataclasses") {
            return None;
        }
        let name = self.tree.name(self.tree.functions[function as usize].name);
        let span = self.tree.span(id);
        if self.source.is_built_in(span) {
            return self.converted(of?, name.contains("dict"), &mut vec![]).ok();
        }
        let value = args.first()?.value;
        let of = of.unwrap_or(self.out.types[value.index()]);
        match of {
            Ty::Unknown => return Some(of),
            Ty::Class(class) if self.fields_of_data(class).is_some() => {}
            Ty::Maybe(_) => {
                self.might_be_none(value);
                return Some(Ty::Unknown);
            }
            Ty::Union(_) if self.out.known.alternatives(of).iter().all(|&ty| self.is_data(ty)) => {}
            Ty::Class(class) if self.out.known.classes[class as usize].kind == ClassKind::Union => {}
            _ => {
                let what = if let Ty::Type(_) = of { "the class itself".into() } else { self.a(of) };
                let title = format!("`{name}` needs an object of a data class, not {what}");
                self.report(Diagnostic::new("E0203", title, self.tree.span(value), ""));
                return Some(Ty::Unknown);
            }
        }
        let problem = match self.converted(of, name == "asdict", &mut vec![]) {
            Ok(ty) => return Some(ty),
            Err(problem) => problem,
        };
        let name_of = |class: u16| self.tree.name(self.out.known.classes[class as usize].name);
        let is = |what: String| Diagnostic::unsupported(&format!("`{name}` for {what} is"), span);
        self.report(match problem {
            Problem::ContainsItself(ty) => {
                let mut problem = is(format!("`{}`, which contains itself,", self.out.known.name(ty)));
                problem.notes.push("the type of the result would have no end".into());
                problem.help("give the class a method that makes what you need of it, such as a text")
            }
            Problem::HasOthersBelow(class) => is(format!("`{}`, which other classes are based on,", name_of(class))),
            Problem::Inside(ty) => is(format!("a data class inside {}", self.a(ty))),
            Problem::AsKey(ty) if name == "astuple" => is(format!("the keys in {}", self.a(ty))),
            Problem::AsKey(ty) => {
                let title = format!("`asdict` can't make a dictionary of the keys in {}", self.a(ty));
                Diagnostic::new("E0201", title, span, "").help("a dictionary can't be a key")
            }
        });
        Some(Ty::Unknown)
    }

    /// `asdict(x)` and `astuple(x)` for an `Any`, whose fields are looked up while the program runs.
    pub(crate) fn convert_any(&mut self, id: ExprId, function: u32, args: &[Arg]) -> Option<Ty> {
        let name = self.tree.functions[function as usize].name;
        let [Arg { value, .. }] = args else { return None };
        if self.source.is_built_in(self.tree.span(id)) || !self.is_in_library(name, "dataclasses") {
            return None;
        }
        let call = match self.tree.name(name) {
            "asdict" => "_asdict_of_any",
            "astuple" => "_astuple_of_any",
            _ => return None,
        };
        let is_any = self.out.known.anything(self.out.types[value.index()]) == Some(Sym::ANY);
        is_any.then(|| self.becomes_library_call(id, call, self.source.file_of(name.at)))?
    }

    /// Puts the fields of an object into a dictionary, if it is of a data class.
    pub(crate) fn fill_fields(&self, ty: Ty) -> Vec<Do> {
        let mut body = vec![];
        for class in self.classes_by_name(ty) {
            let Some(fields) = self.fields_of_data(class) else { continue };
            let put = |(name, _): (Name, Ty)| {
                let text = Say::Text(self.tree.full_name(name).into_owned());
                Do::PutItem(Say::Param(1), text, OBJECT.attribute(name.sym))
            };
            let mut own: Vec<Do> = fields.into_iter().map(put).collect();
            own.push(Do::Return(Say::Bool(true)));
            body.push(Do::If(self.test_for(ty, class), own));
        }
        body.push(Do::Return(Say::Bool(false)));
        body
    }

    fn is_data(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Class(class) if self.fields_of_data(class).is_some())
    }

    /// The names and types of what `fields(...)` gives in Python. A class that is only based on
    /// a data class has the fields of that one.
    fn fields_of_data(&self, class: u16) -> Option<Vec<(Name, Ty)>> {
        let tree = &self.tree.classes[class as usize];
        if tree.is_enum() || tree.like == Like::Tuple {
            return None;
        }
        let mut at = class;
        while self.tree.classes[at as usize].data.is_none() {
            at = self.out.known.classes[at as usize].base?;
        }
        let known = &self.out.known.classes[at as usize];
        let all = known.fields.iter().take(known.shown.unwrap_or(0).into());
        let all = all.filter(|field| field.declared.is_some());
        Some(all.map(|field| (field.name, field.ty.unwrap_or(Ty::Unknown))).collect())
    }

    /// `open` are the classes around this type.
    fn converted(&mut self, ty: Ty, is_dict: bool, open: &mut Vec<u16>) -> Result<Ty, Problem> {
        Ok(match ty {
            // What is in there is only known while the program runs, and so is what it becomes.
            _ if self.out.known.anything(ty).is_some() => ty,
            Ty::Maybe(_) => {
                let ty = self.converted(self.out.known.sure(ty), is_dict, open)?;
                self.out.known.maybe(ty)
            }
            Ty::List(_) => {
                let (item, kind) = (self.out.known.item(ty), self.out.known.kind(ty));
                let item = self.converted(item.unwrap_or(Ty::Unknown), is_dict, open)?;
                self.out.known.sequence_of(item, kind.unwrap_or(Kind::List))
            }
            Ty::Tuple(_) => {
                let parts = self.out.known.parts(ty).unwrap_or_default().to_vec();
                let parts = parts.into_iter().map(|ty| self.converted(ty, is_dict, open));
                let parts = parts.collect::<Result<_, _>>()?;
                self.out.known.tuple_of(parts)
            }
            Ty::Dict(_) => {
                let (key, value) = self.out.known.entry(ty).unwrap_or((Ty::Unknown, Ty::Unknown));
                if self.has_data(key) {
                    return Err(Problem::AsKey(ty));
                }
                let value = self.converted(value, is_dict, open)?;
                self.out.known.dict_of(key, value)
            }
            Ty::Union(_) if !self.has_data(ty) => ty,
            Ty::Union(_) if self.out.known.is_recursive(ty) => return Err(Problem::ContainsItself(ty)),
            Ty::Union(_) => self.converted_union(ty, is_dict, open)?,
            Ty::Class(class) if self.out.known.classes[class as usize].kind == ClassKind::Union => {
                self.converted_union(ty, is_dict, open)?
            }
            Ty::Class(class) => {
                let Some(fields) = self.fields_of_data(class) else {
                    let code = &self.tree.classes[class as usize];
                    let is_plain = !Source::is_library(code.file as usize) && code.like != Like::Tuple;
                    return if is_plain || !self.has_data(ty) { Ok(ty) } else { Err(Problem::Inside(ty)) };
                };
                if open.contains(&class) {
                    return Err(Problem::ContainsItself(ty));
                }
                if self.out.known.family(class).nth(1).is_some() {
                    return Err(Problem::HasOthersBelow(class));
                }
                open.push(class);
                let types = fields.into_iter().map(|(_, ty)| self.converted(ty, is_dict, open));
                let types = types.collect::<Result<Vec<Ty>, _>>()?;
                open.pop();
                if !is_dict {
                    // Without any, a tuple of any length is one too.
                    let none = types.is_empty().then(|| self.out.known.row_of(Ty::Int));
                    return Ok(none.unwrap_or_else(|| self.out.known.tuple_of(types)));
                }
                let value = if types.is_empty() { Ty::Str } else { self.union_of(&types) };
                self.out.known.dict_of(Ty::Str, value)
            }
            _ => ty,
        })
    }

    fn converted_union(&mut self, ty: Ty, is_dict: bool, open: &mut Vec<u16>) -> Result<Ty, Problem> {
        let all = self.out.known.alternatives(ty).into_iter().map(|ty| self.converted(ty, is_dict, open));
        let all = all.collect::<Result<Vec<Ty>, _>>()?;
        Ok(self.union_of(&all))
    }

    /// Whether there is a data class somewhere in a value that Python would look at.
    fn has_data(&self, ty: Ty) -> bool {
        let mut has_data = false;
        self.out.known.each_class(ty, |class| has_data |= self.fields_of_data(class).is_some());
        has_data
    }

    /// Whether Python makes a new value piece by piece. Otherwise it is copied as a whole.
    fn is_taken_apart(&self, ty: Ty) -> bool {
        let known = &self.out.known;
        let is_fixed = |ty: Ty| matches!(ty, Ty::Int | Ty::Float | Ty::Bool | Ty::Str | Ty::None);
        match ty {
            Ty::Maybe(_) | Ty::Union(_) => known.alternatives(ty).into_iter().any(|ty| self.is_taken_apart(ty)),
            Ty::List(_) => known.item(ty).is_some_and(|ty| !is_fixed(ty)),
            Ty::Dict(_) => known.entry(ty).is_some_and(|entry| !is_fixed(entry.1)),
            Ty::Tuple(_) => known.parts(ty).unwrap_or_default().iter().any(|&ty| !is_fixed(ty)),
            Ty::Class(class) if known.classes[class as usize].kind == ClassKind::Union => {
                known.alternatives(ty).into_iter().any(|ty| self.is_taken_apart(ty))
            }
            _ => self.is_data(ty),
        }
    }

    /// `Converted(value, ...)`: leaves what it stands for to the next look.
    pub(crate) fn convert(&mut self, function: u32, args: &[Arg]) -> bool {
        let name = self.tree.functions[function as usize].name;
        let text = self.tree.name(name);
        if [ATTRIBUTES, NAMES, DATA].contains(&text) && self.source.is_built_in(self.tree.name_span(name)) {
            let ty = self.value(args[0].value);
            let takes = vec![ty, self.value(args[1].value)];
            let what = match text {
                NAMES => What::Names,
                DATA => What::Data,
                _ => What::Attributes,
            };
            if !takes.contains(&Ty::Unknown) {
                let function = self.current.expect("it is in a function");
                self.write_into(function, Asked { what, how: How::Hooked, name: Named::Exactly(String::new()), takes });
            }
            return true;
        }
        if !self.is_in_library(self.tree.functions[function as usize].name, "dataclasses")
            || self.tree.name(self.tree.functions[function as usize].name) != "Converted"
        {
            return false;
        }
        let ty = self.value(args[0].value);
        let is_dict =
            matches!(self.tree[args[ITSELF].value], Expr::Name(sym) if self.tree.symbols.name(sym) == "_asdict");
        let known = &self.out.known;
        let made = match ty {
            Ty::Unknown => return true,
            Ty::Int | Ty::Float | Ty::Bool | Ty::Str | Ty::None => Made::Same,
            _ if known.anything(ty).is_some() => Made::Call(ANY),
            _ if !self.is_taken_apart(ty) => Made::Call(COPY),
            Ty::Maybe(_) => Made::Maybe,
            Ty::List(_) => Made::Call(if known.is_row(ty) { ROW } else { LIST }),
            Ty::Dict(_) => Made::Call(MAP),
            Ty::Tuple(_) => Made::Parts(known.parts(ty).unwrap_or_default().len()),
            Ty::Class(class) if let Some(fields) = self.fields_of_data(class) => {
                let names = fields.into_iter().map(|field| field.0).collect();
                if is_dict { Made::Dict(names) } else { Made::Row(names) }
            }
            _ => {
                let all = known.alternatives(ty);
                let first = all.iter().copied().find(|&ty| self.is_taken_apart(ty)).unwrap_or(all[0]);
                Made::Either(match first {
                    Ty::Class(class) => known.classes[class as usize].name.sym,
                    Ty::Dict(_) => Sym::of(Builtin::Dict),
                    Ty::List(_) if !known.is_row(first) => Sym::of(Builtin::List),
                    _ => Sym::of(Builtin::Tuple),
                })
            }
        };
        self.lessons.converted.push((self.current.expect("it is in a function"), made));
        self.lessons.is_new = true;
        true
    }
}

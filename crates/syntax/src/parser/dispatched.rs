//! `@singledispatch` and `@singledispatchmethod`: a function with one version for each class of its
//! first argument. The function that everybody calls tests the classes, the lowest ones first. The
//! text says before where all `@name.register` are, so a call before the last of them is one of a
//! function that isn't defined yet.

use super::*;
use crate::texts::{Reader, closing, end_of_block, starts_statement};
use std::collections::HashMap;
use std::ops::Range;

/// A function whose versions come after it.
pub(super) struct Dispatched {
    file: usize,
    class: Option<u32>,
    name: Sym,
    /// Where each `@name.register` starts, and the name of the version if it can't keep its own.
    versions: Vec<(u32, Option<Sym>)>,
}

/// One of the classes that a version is for.
struct Case<'a> {
    /// `None` stands for the class of `None`.
    class: Option<&'a str>,
    span: Span,
    version: Sym,
    /// The classes below a built-in one. A version for that would take their objects for something
    /// else, so they have a version of their own, or the program stops.
    below: Vec<Sym>,
    stops: Vec<Sym>,
}

/// The names of the bases of each class in the program, and the file that has it.
type Above<'a> = HashMap<&'a str, (usize, Vec<&'a str>)>;

const PLAIN: [&str; 13] = [
    "int",
    "str",
    "float",
    "bool",
    "bytes",
    "bytearray",
    "complex",
    "list",
    "dict",
    "set",
    "frozenset",
    "tuple",
    "object",
];

impl<'a> Parser<'a> {
    /// Whether `name.register` can stand here for a version of such a function.
    pub(super) fn is_dispatched(&self, name: Sym) -> bool {
        self.dispatched.iter().any(|one| one.name == name && one.file == self.file && one.class == self.class)
    }

    /// Reads `name.register` or `name.register(int)`. Returns the name of the version below, if it
    /// can't keep its own.
    pub(super) fn version_here(&mut self, at: u32) -> Result<Option<Sym>> {
        let name = self.name("a decorator")?;
        let is_it = |one: &&Dispatched| one.name == name.sym && one.file == self.file && one.class == self.class;
        let of = self.dispatched.iter().rfind(is_it);
        let version = of.and_then(|of| of.versions.iter().find(|version| version.0 == at));
        let Some(&(_, version)) = version else {
            return unsupported("this decorator is", Span::new(at, self.ahead.hi));
        };
        while !matches!(self.tok.kind, Kind::Newline | Kind::End) {
            self.advance();
        }
        Ok(version)
    }

    /// Writes the function `name` that chooses one of the versions of the function with this number.
    pub(super) fn dispatch(&mut self, name: Name, number: u32) -> Result<()> {
        let code = self.tree.functions[number as usize];
        let (class, at) = (code.class, name.at);
        let span = self.tree.name_span(name);
        if code.generic.is_some() || code.yields || code.remarks.is_async || code.kind != MethodKind::Object {
            return unsupported("a function like this with versions for classes is", span);
        }
        let mut params = self.tree.params(&code).to_vec();
        let first = class.is_some() as usize;
        if !params.get(first).is_some_and(|param| matches!(param.given, Given::ByPlace | Given::ByPlaceOrName)) {
            return fail("this function needs an argument that decides about its version", span, "");
        }
        if params[first].ty.is_none() {
            let ty = Some(self.add(Expr::Name(Sym::OBJECT), at));
            self.tree.params[code.params.start as usize + first].ty = ty;
            params[first].ty = ty;
        }
        let mut versions = vec![];
        let cases = self.versions_after(name, class.is_some(), &mut versions)?;
        let made = self.start_made(name.sym, at);
        for param in &mut params {
            param.name.sym = self.tree.symbols.fresh(self.tree.name(param.name));
        }
        let returns = code.returns.map(|ty| self.type_again(ty));
        let placeholder = self.add(Expr::NoneValue, at);
        let exprs = self.tree.exprs.len() as u32;
        let object = params[first].name.sym;
        for case in cases {
            if !case.stops.is_empty() {
                let id = self.open();
                let test = self.is_one_of(object, &case.stops, at);
                let inner = self.open();
                let file = self.source.module("functools").expect("the library has it");
                let callee = self.of_library(file, "_no_version");
                let call = self.call_with(callee, &[], at);
                self.close(inner, StmtKind::Expr(call));
                self.close(id, StmtKind::If { test, other: self.next_stmt() });
            }
            let id = self.open();
            let given = self.add(Expr::Name(object), at);
            let test = match case.class {
                None => {
                    let none = self.add(Expr::NoneValue, at);
                    self.add(Expr::Compare(CompareOp::Is, given, none), at)
                }
                Some(_) => {
                    let after = (self.tok, self.ahead, self.last);
                    let place = self.lexer.enter(case.span.lo, case.span.hi);
                    self.refill();
                    let ty = self.unary()?;
                    self.lexer.leave(place);
                    (self.tok, self.ahead, self.last) = after;
                    let test = self.call_with(Sym::of(Builtin::IsInstance), &[given, ty], at);
                    match case.below.is_empty() {
                        true => test,
                        false => {
                            let is_below = self.is_one_of(object, &case.below, at);
                            let is_other = self.add(Expr::Unary(UnaryOp::Not, is_below), at);
                            self.guard((ExprId::new(test.index() + 1), is_other), test, true);
                            let both = self.tree.keep_items(&[test, is_other]);
                            self.add(Expr::And(both), at)
                        }
                    }
                }
            };
            self.return_version(case.version, &params, class.is_some(), at);
            self.close(id, StmtKind::If { test, other: self.next_stmt() });
        }
        self.return_version(code.name.sym, &params, class.is_some(), at);
        let made_number = made.number;
        self.end_made(made, &params, placeholder, exprs, class.map(|_| MethodKind::Object));
        let made = &mut self.tree.functions[made_number as usize];
        (made.returns, made.header) = (returns, code.header);
        self.dispatched.push(Dispatched { file: self.file, class, name: name.sym, versions });
        Ok(())
    }

    /// `isinstance(object, (int, str))`
    fn is_one_of(&mut self, object: Sym, classes: &[Sym], at: u32) -> ExprId {
        let object = self.add(Expr::Name(object), at);
        let classes: Vec<ExprId> = classes.iter().map(|&class| self.add(Expr::Name(class), at)).collect();
        let class = if let [class] = classes[..] { class } else { self.tuple_expr(&classes, at) };
        self.call_with(Sym::of(Builtin::IsInstance), &[object, class], at)
    }

    /// `return version(object, rest)`
    fn return_version(&mut self, version: Sym, params: &[Param], is_method: bool, at: u32) {
        let id = self.open();
        let mut args = vec![];
        for param in params {
            let mut value = self.add(Expr::Name(param.name.sym), at);
            if param.given == Given::Rest {
                value = self.add(Expr::Spread(value), at);
            }
            let name = match param.given {
                Given::ByName => Some(param.name),
                Given::Others => Some(Name { sym: Sym::OTHERS, at }),
                _ => None,
            };
            args.push(Arg { name, value });
        }
        let list = List { start: self.tree.args.len() as u32, len: args.len() as u32 };
        self.tree.args.extend(args);
        let value = match is_method {
            true => self.add(Expr::Method { name: version, args: list }, at),
            false => self.add(Expr::Call { callee: version, args: list }, at),
        };
        self.close(id, StmtKind::Return(Some(value)));
    }

    /// The classes that the versions are for, in the order of the tests.
    fn versions_after(
        &mut self,
        name: Name,
        is_method: bool,
        versions: &mut Vec<(u32, Option<Sym>)>,
    ) -> Result<Vec<Case<'a>>> {
        let (text, source) = (self.tree.symbols.name(name.sym), self.source);
        let Some(reader) = Reader::new(source, self.file) else {
            return unsupported("this decorator is", self.tree.name_span(name));
        };
        let words = &reader.words;
        let start = words.partition_point(|word| word.lo <= name.at);
        // The versions of a method are in the same class.
        let mut depth = 0;
        let leaves = |word: &Token| {
            depth += (word.kind == Kind::Indent) as i32 - (word.kind == Kind::Dedent) as i32;
            is_method && depth < 0
        };
        let end = words[start..].iter().position(leaves).map_or(words.len(), |end| start + end);
        let mut cases = vec![];
        for at in start..end {
            let is_part = reader.kind(at + 1) == Some(Kind::Dot)
                && reader.text(at) == text
                && !matches!(words[at - 1].kind, Kind::Dot | Kind::Def)
                && matches!(reader.text(at + 2), "register" | "dispatch" | "registry");
            if !is_part {
                continue;
            }
            let span = reader.span(&(at..at + 3));
            if reader.text(at + 2) != "register" || words[at - 1].kind != Kind::At {
                let what = format!("`{text}.{}` other than as a decorator is", reader.text(at + 2));
                return unsupported(&what, span);
            }
            let (version, is_own) = self.name_of_version_at(&reader, at + 3, text)?;
            versions.push((words[at - 1].lo, (!is_own).then_some(version)));
            let types = match reader.kind(at + 3) {
                Some(Kind::OpenParen) => at + 4..closing(words, at + 3),
                _ => match first_type(&reader, at + 3, is_method) {
                    Some(types) => types,
                    None => {
                        let title = "this version needs a type for its first argument";
                        return fail(title, span, "or write `.register(int)` for example");
                    }
                },
            };
            for class in one_by_one(words, types) {
                let said: String = class.clone().map(|word| reader.text(word)).collect();
                let is_none = said == "None" || said == "type(None)";
                let is_name = class.clone().all(|word| matches!(words[word].kind, Kind::Name | Kind::Dot));
                let span = reader.span(&class);
                if !is_none && !is_name {
                    return unsupported("a version for a type like this is", span);
                }
                let class = (!is_none).then(|| reader.text(class.end - 1));
                cases.push(Case { class, span, version, below: vec![], stops: vec![] });
            }
        }
        self.in_order(cases)
    }

    /// The name of the function below a decorator, and whether that is its own. `_` and names that come several times stand for
    /// the last one, and nobody else can call the others.
    fn name_of_version_at(&mut self, reader: &Reader<'a>, from: usize, of: &str) -> Result<(Sym, bool)> {
        let words = &reader.words;
        let is_def = |&at: &usize| words[at].kind == Kind::Def;
        let Some(name) = (from..words.len()).find(is_def).map(|def| def + 1) else {
            return fail("a function has to follow here", reader.span(&(from - 1..from)), "");
        };
        let text = reader.text(name);
        if text == of {
            let what = format!("a version that is named `{of}` too is");
            return unsupported(&what, reader.span(&(name..name + 1)));
        }
        let count = (1..words.len()).filter(|&at| is_def(&(at - 1)) && reader.text(at) == text).count();
        if text != "_" && count == 1 {
            let name = self.tree.symbols.known(text);
            return Ok((self.meaning(name), true));
        }
        let version = self.tree.symbols.fresh(text);
        self.tree.apart.push(version);
        Ok((version, false))
    }

    /// Sorts the classes so that each one comes before those above it. A class that comes later
    /// takes the place of the same one before.
    fn in_order(&mut self, cases: Vec<Case<'a>>) -> Result<Vec<Case<'a>>> {
        let mut above = Above::new();
        for file in (0..self.source.files().len()).filter(|&file| !Source::is_library(file)) {
            let Some(reader) = Reader::new(self.source, file) else { continue };
            let words = &reader.words;
            let is_class = |&at: &usize| words[at].kind == Kind::Class && starts_statement(words, at);
            for at in (0..words.len()).filter(is_class) {
                let mut bases = vec![];
                if reader.kind(at + 2) == Some(Kind::OpenParen) {
                    let last = |base: Range<usize>| base.take_while(|&at| words[at].kind != Kind::OpenBracket).last();
                    bases.extend(reader.arguments(at + 2).into_iter().filter_map(last).map(|at| reader.text(at)));
                }
                above.entry(reader.text(at + 1)).or_insert((file, vec![])).1.extend(bases);
            }
        }
        let mut sorted: Vec<Case> = vec![];
        for case in cases {
            if let Some(class) = case.class
                && !self.is_plain_class(class, &above)
            {
                return unsupported(&format!("a version for `{class}` is"), case.span);
            }
            sorted.retain(|other| other.class != case.class);
            let is_above = |other: &Case| match (case.class, other.class) {
                (Some(below), Some(class)) => self.all_above(below, &above).contains(&class),
                _ => false,
            };
            let place = sorted.iter().position(is_above).unwrap_or(sorted.len());
            sorted.insert(place, case);
        }
        // An object of several of them needs the order in which Python goes over its bases.
        for class in above.iter().filter(|class| class.1.1.len() > 1) {
            let all = self.all_above(class.0, &above);
            let mut own = sorted.iter().filter(|case| case.class.is_some_and(|class| all.contains(&class)));
            let Some(first) = own.next().and_then(|case| case.class) else { continue };
            let among = self.all_above(first, &above);
            if let Some(other) = own.find(|case| case.class.is_some_and(|class| !among.contains(&class))) {
                let what = format!("a version for one of several bases of `{}` is", class.0);
                return unsupported(&what, other.span);
            }
        }
        for at in 0..sorted.len() {
            let Some(built_in) = sorted[at].class.filter(|class| PLAIN[..PLAIN.len() - 1].contains(class)) else {
                continue;
            };
            let mut below: Vec<(&str, usize)> = above.iter().map(|class| (*class.0, class.1.0)).collect();
            below.retain(|class| self.all_above(class.0, &above).contains(&built_in));
            // Each look at the program has to give the same.
            below.sort_unstable();
            let mut names: Vec<(&str, Sym)> = vec![];
            for (class, file) in below {
                let name = self.tree.symbols.known(class);
                names.push((class, self.meaning_in(file, name)));
            }
            if built_in == "int" {
                names.push(("bool", Sym::of(Builtin::Bool)));
            }
            let is_free = |class: &str| !sorted.iter().any(|case| case.class == Some(class));
            let stops = names.iter().filter(|class| is_free(class.0)).map(|class| class.1).collect();
            (sorted[at].below, sorted[at].stops) = (names.iter().map(|class| class.1).collect(), stops);
        }
        Ok(sorted)
    }

    /// Whether objects have this class itself or one below it, and nothing else decides about it.
    fn is_plain_class(&self, class: &str, above: &Above) -> bool {
        let is_it = |other: &Class| self.tree.name(other.name) == class && other.protocol == Protocol::No;
        PLAIN.contains(&class) || above.contains_key(class) || self.tree.classes.iter().any(is_it)
    }

    /// The names of all classes above one, as far as anybody knows them.
    fn all_above<'n>(&'n self, class: &'n str, above: &Above<'n>) -> Vec<&'n str> {
        let (mut found, mut open) = (vec![], vec![class]);
        while let Some(class) = open.pop() {
            let direct: Vec<&str> = match class {
                "bool" | "IntEnum" | "IntFlag" => vec!["int"],
                "StrEnum" => vec!["str"],
                "NamedTuple" => vec!["tuple"],
                _ => match above.get(class) {
                    Some(bases) => bases.1.clone(),
                    None => {
                        let of = self.tree.classes.iter().find(|other| self.tree.name(other.name) == class);
                        of.and_then(|of| of.base).map(|base| self.tree.name(base)).into_iter().collect()
                    }
                },
            };
            for class in direct {
                if !found.contains(&class) {
                    found.push(class);
                    open.push(class);
                }
            }
        }
        found.push("object");
        found
    }
}

/// The type of the first parameter of the function below a decorator.
fn first_type(reader: &Reader, from: usize, is_method: bool) -> Option<Range<usize>> {
    let words = &reader.words;
    let def = (from..words.len()).find(|&at| matches!(words[at].kind, Kind::Def | Kind::Class))?;
    let params = reader.arguments(def + 2);
    let param = params.get(is_method as usize)?.clone();
    let colon = param.clone().find(|&at| words[at].kind == Kind::Colon)?;
    let end = param.clone().find(|&at| words[at].kind == Kind::Assign).unwrap_or(param.end);
    Some(colon + 1..end).filter(|ty| !ty.is_empty() && end_of_block(words, def) > end)
}

/// The parts of `int | float`.
fn one_by_one(words: &[Token], types: Range<usize>) -> Vec<Range<usize>> {
    let (mut all, mut start) = (vec![], types.start);
    for at in types.clone().chain([types.end]) {
        if at == types.end || words[at].kind == Kind::Bar {
            all.push(start..at);
            start = at + 1;
        }
    }
    all.retain(|part| !part.is_empty());
    all
}

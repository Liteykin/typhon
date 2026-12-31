//! `globals()`, `locals()` and `vars()`: the variables of the program by their names. The parser
//! writes what these dictionaries have, so nothing has to keep the names while the program runs.

use super::*;
use crate::listed;
use crate::texts::Reader;
use crate::variables::Owners;

impl<'a> Parser<'a> {
    /// `locals()`, and `vars()` without anything in it.
    pub(super) fn local_names(&mut self, callee: Token) -> Result<ExprId> {
        self.advance();
        self.expect(Kind::CloseParen)?;
        let whole = Span::new(callee.lo, self.last);
        let source = self.source;
        let Some(reader) = Reader::new(source, self.file) else { return self.unexpected("a value") };
        let owners = Owners::new(&reader);
        let at = reader.words.partition_point(|word| word.lo < callee.lo);
        let Some(function) = owners.function_at(at) else { return self.global_item(whole, "locals") };
        if let Some(name) = self.item_name()? {
            if !owners.variables(function).contains(&name) {
                let title = format!("the function has no variable `{name}`");
                return Err(Box::new(Diagnostic::new("E0303", title, whole, "Python looks for it here")));
            }
            let sym = self.tree.symbols.known(name);
            let sym = self.meaning(sym);
            return Ok(self.add(Expr::Name(sym), callee.lo));
        }
        let from = self.items.len();
        for name in names_at(&reader, &owners, at, whole, "locals()")? {
            self.tree.texts.push(name.into());
            let text = self.add(Expr::Str(self.tree.texts.len() as u32 - 1), callee.lo);
            let sym = self.tree.symbols.known(name);
            let sym = self.meaning(sym);
            let value = self.add(Expr::Name(sym), callee.lo);
            self.items.extend([text, value]);
        }
        let entries = finish(from, &mut self.items, &mut self.tree.items);
        let all = self.add(Expr::Dict(entries), callee.lo);
        self.library_file(Source::FUNCTIONS)?;
        let callee_of = self.of_library(Source::FUNCTIONS, "_locals");
        Ok(self.call_with(callee_of, &[all], callee.lo))
    }

    /// The function that puts an attribute into the `Namespace` of `argparse`, if this is one.
    pub(super) fn puts_arguments(&mut self, callee: Sym) -> Option<Sym> {
        if self.in_library || self.tree.symbols.name(callee) != "Namespace" {
            return None;
        }
        let file = self.source.module("argparse")?;
        (self.of_library(file, "Namespace") == callee).then(|| self.of_library(file, "_with"))
    }

    /// `make_option("-f")` and `Option("-f")` of `optparse` are the `add_option` of a parser that nobody
    /// uses, so one method knows all the kinds of options.
    pub(super) fn makes_option(&mut self, callee: Token) -> Result<Option<ExprId>> {
        if self.in_library || !matches!(self.tree.symbols.name(callee.sym), "make_option" | "Option") {
            return Ok(None);
        }
        let Some(file) = self.source.module("optparse") else { return Ok(None) };
        if !["make_option", "Option"].iter().any(|name| self.of_library(file, name) == callee.sym) {
            return Ok(None);
        }
        let alone = self.of_library(file, "_alone");
        let parser = self.call_with(alone, &[], callee.lo);
        let args = self.arguments(Some(parser), None)?;
        let name = self.tree.symbols.known("add_option");
        Ok(Some(self.add(Expr::Method { name, args }, callee.lo)))
    }

    /// `Namespace(a=1, b=2)` puts one value after the other into an empty one, because each of them
    /// has a type of its own.
    pub(super) fn filled_space(&mut self, callee: Token, put: Sym) -> Result<ExprId> {
        let args = self.arguments(None, None)?;
        let all = self.tree.args[args.range()].to_vec();
        let has_names = |arg: &Arg| arg.name.is_some() && !matches!(self.tree[arg.value], Expr::Spread(_));
        if !all.iter().all(has_names) {
            return Ok(self.add(Expr::Call { callee: callee.sym, args }, callee.lo));
        }
        let mut space = self.call_with(callee.sym, &[], callee.lo);
        for arg in all {
            let name = arg.name.expect("each has one");
            self.tree.texts.push(self.tree.name(name).into());
            let text = self.add(Expr::Str(self.tree.texts.len() as u32 - 1), name.at);
            space = self.call_with(put, &[space, text, arg.value], callee.lo);
        }
        Ok(space)
    }

    /// `vars(x)`
    pub(super) fn vars(&mut self, callee: Token) -> Result<ExprId> {
        let args = self.arguments(None, None)?;
        let &[Arg { value, name: None }] = &self.tree.args[args.range()] else {
            return fail("`vars` takes one object", Span::new(callee.lo, self.last), "");
        };
        self.attributes(value, callee.lo)
    }

    /// `dir()` and `dir(x)`
    pub(super) fn dir(&mut self, callee: Token) -> Result<ExprId> {
        if self.ahead.kind == Kind::CloseParen {
            return self.dir_here(callee);
        }
        let args = self.arguments(None, None)?;
        let &[Arg { value, name: None }] = &self.tree.args[args.range()] else {
            return fail("`dir` takes one object", Span::new(callee.lo, self.last), "");
        };
        let known = match self.tree[value] {
            Expr::Name(name) if name.is_shared() => listed::of_type(self.tree.symbols.name(name)),
            Expr::NoneValue => listed::of_type("NoneType"),
            _ => None,
        };
        if let Some(all) = known {
            return Ok(self.list_of_texts(all, callee.lo));
        }
        self.library_file(Source::VALUES)?;
        let callee_of = self.of_library(Source::VALUES, "_dir");
        let names = self.call_with(callee_of, &[value], callee.lo);
        // What a class says itself has any order.
        let says_so = |file| self.source.text_of(file).contains("def __dir__");
        let is_sorted = !(0..self.source.files().len()).any(says_so);
        Ok(if is_sorted { names } else { self.call_with(Sym::of(Builtin::Sorted), &[names], callee.lo) })
    }

    /// The names of the variables around this, sorted.
    fn dir_here(&mut self, callee: Token) -> Result<ExprId> {
        self.advance();
        self.expect(Kind::CloseParen)?;
        let whole = Span::new(callee.lo, self.last);
        let source = self.source;
        let Some(reader) = Reader::new(source, self.file) else { return self.unexpected("a value") };
        let owners = Owners::new(&reader);
        let at = reader.words.partition_point(|word| word.lo < callee.lo);
        if owners.function_at(at).is_none() {
            return unsupported("`dir()` outside of a function is", whole);
        }
        let mut names = names_at(&reader, &owners, at, whole, "dir()")?;
        names.sort_unstable();
        Ok(self.list_of_texts(names, callee.lo))
    }

    fn list_of_texts(&mut self, all: Vec<&'a str>, lo: u32) -> ExprId {
        let from = self.items.len();
        for text in all {
            self.tree.texts.push(text.into());
            let text = self.add(Expr::Str(self.tree.texts.len() as u32 - 1), lo);
            self.items.push(text);
        }
        let all = finish(from, &mut self.items, &mut self.tree.items);
        self.add(Expr::List(all), lo)
    }

    /// The dictionary with the attributes of an object, or what comes after that: `["name"]` is the
    /// attribute itself.
    pub(super) fn attributes(&mut self, object: ExprId, lo: u32) -> Result<ExprId> {
        if !self.has_spaces
            && let Some(name) = self.item_name()?
        {
            let name = self.tree.symbols.known(name);
            let id = self.add(Expr::Attribute { object, name }, lo);
            self.tree.own_attributes.insert(id);
            return Ok(id);
        }
        self.library_file(Source::VALUES)?;
        // What only uses some of them doesn't need all.
        const METHODS: [&str; 6] = ["get", "pop", "setdefault", "update", "clear", "popitem"];
        let rest = self.source.padded()[self.tok.lo as usize..].strip_prefix('.');
        let method = rest.map(|rest| rest.split(|part: char| !part.is_alphanumeric()).next().unwrap_or_default());
        let is_part = self.is(Kind::OpenBracket) || method.is_some_and(|method| METHODS.contains(&method));
        let callee = self.of_library(Source::VALUES, if is_part { "_own_dict" } else { "_vars" });
        Ok(self.call_with(callee, &[object], lo))
    }

    /// Whether this is the end of `name in x.__dict__`, which only asks for one attribute.
    pub(super) fn asks_for_own(&mut self, name: ExprId, all: ExprId) -> bool {
        let Expr::Call { callee, args } = self.tree[all] else { return false };
        let is_simple = matches!(self.tree[name], Expr::Name(_) | Expr::Str(_) | Expr::Attribute { .. });
        let is_all = self.tree.symbols.name(callee) == "_vars" && callee == self.of_library(Source::VALUES, "_vars");
        if self.in_library || !is_simple || !is_all {
            return false;
        }
        let callee = self.of_library(Source::VALUES, "_own_dict");
        self.tree.exprs[all.index()] = Expr::Call { callee, args };
        true
    }

    /// `globals()["name"]`
    pub(super) fn globals(&mut self, callee: Token) -> Result<ExprId> {
        self.advance();
        self.expect(Kind::CloseParen)?;
        self.global_item(Span::new(callee.lo, self.last), "globals")
    }

    /// The variable of the module that comes after the call of `globals`.
    fn global_item(&mut self, call: Span, what: &str) -> Result<ExprId> {
        let Some(name) = self.item_name()? else {
            if what == "globals" {
                // `timeit` can take it, and the checker says that nothing else can.
                return Ok(self.call_with(Sym::GLOBALS, &[], call.lo));
            }
            return unsupported("`locals()` outside of a function is", call);
        };
        if self.is_hidden_global(name, call.lo) {
            return unsupported("`globals()` for a name that the function also has is", call);
        }
        let sym = self.tree.symbols.known(name);
        let sym = self.meaning_in(self.file, sym);
        Ok(self.add(Expr::Name(sym), call.lo))
    }

    /// Whether a function around a place has a variable of its own with this name.
    fn is_hidden_global(&self, name: &str, at: u32) -> bool {
        let Some(reader) = Reader::new(self.source, self.file).filter(|_| self.in_function) else { return false };
        let owners = Owners::new(&reader);
        owners.has_own(reader.words.partition_point(|word| word.lo < at), name)
    }

    /// The name in `["name"]`, if that comes next.
    fn item_name(&mut self) -> Result<Option<&'a str>> {
        let is_over = self.source.padded()[self.ahead.hi as usize..].trim_start().starts_with(']');
        if !self.is(Kind::OpenBracket) || self.ahead.kind != Kind::Str || !is_over {
            return Ok(None);
        }
        self.advance();
        let name = self.advance();
        let name = self.lexer.text(name).trim_matches(['"', '\'']);
        self.expect(Kind::CloseBracket)?;
        Ok(Some(name))
    }

    /// In a function, `globals()["name"] = value` starts with `global name`.
    pub(super) fn sets_global(&mut self) -> Result<()> {
        let rest = &self.source.padded()[self.tok.hi as usize..];
        let name = rest.strip_prefix("()[").and_then(|rest| rest.split_once(']'));
        let Some((name, rest)) = name.filter(|_| self.in_function) else { return Ok(()) };
        let is_set = rest.trim_start().split_once('=').is_some_and(|(sign, rest)| {
            sign.len() < 4
                && !rest.starts_with('=')
                && !sign.contains(|sign: char| sign.is_alphanumeric() || "<>!.([".contains(sign))
        });
        let name = name.trim_matches(['"', '\'']);
        if is_set && !self.is_hidden_global(name, self.tok.lo) {
            let id = self.open();
            let sym = self.tree.symbols.known(name);
            let sym = self.meaning_in(self.file, sym);
            self.close(id, StmtKind::Global(Name { sym, at: self.tok.lo }));
        }
        Ok(())
    }
}

/// The variables that a function has at a place, in Python's order.
fn names_at<'a>(reader: &Reader<'a>, owners: &Owners, at: usize, whole: Span, call: &str) -> Result<Vec<&'a str>> {
    if !owners.is_plain(at) {
        return unsupported(&format!("`{call}` inside of a comprehension or a `lambda` is"), whole);
    }
    match owners.locals(at) {
        Ok(names) => Ok(names.into_iter().map(|at| reader.text(at)).collect()),
        Err(name) => {
            let what = format!("`{call}` where `{}` isn't always set is", reader.text(name));
            let problem = Diagnostic::unsupported(&what, whole);
            Err(Box::new(problem.also(reader.span(&(name..name + 1)), "it gets a value here")))
        }
    }
}

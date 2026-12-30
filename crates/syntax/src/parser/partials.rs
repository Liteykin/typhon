//! Calls of what `functools.partial` returns. If a variable is only ever called, each call of it is
//! one of the function itself, with the arguments that were saved before. So this works for any
//! function, and arguments can have names. Everywhere else, the library makes an object of it.

use super::*;
use crate::examples::next_line;
use crate::texts::{Reader, bindings, scopes, starts_statement};
use std::ops::Range;

/// A variable that only stands for calls of a function with some arguments.
pub(super) struct Partial {
    /// The file and the function that have the variable.
    file: usize,
    function: Option<u32>,
    name: Sym,
    callee: Sym,
    args: Vec<Saved>,
}

/// An argument from before, with its name.
#[derive(Clone, Copy)]
struct Saved {
    name: Option<Name>,
    /// A constant, or the name of the variable that has it.
    value: Expr,
}

impl<'a> Parser<'a> {
    pub(super) fn find_partial(&mut self) {
        let library = self.source.module("functools").filter(|&file| Source::is_library(file));
        if let Some(file) = library.filter(|&file| self.files[file].is_read()) {
            self.partial = Some(self.of_library(file, "partial"));
            self.placeholder = Some(self.of_library(file, "Placeholder"));
        }
    }

    /// `name = partial(function, a, b=1)`: saves the arguments in variables of their own. Returns
    /// whether the calls of `name` can do the rest.
    pub(super) fn save_partial(&mut self, id: StmtId, value: ExprId) -> bool {
        let (StmtKind::AssignSame { target, .. }, Expr::Call { callee, args }) = (self.tree[id].kind, self.tree[value])
        else {
            return false;
        };
        let has_functions = self.next_stmt().0 != id.0 + 1;
        if self.in_library || self.partial != Some(callee) || args.len < 2 || has_functions || self.shown.is_some() {
            return false;
        }
        let (given, unused) = self.given_to_partial(args);
        if self.ends_open(&given) {
            return false;
        }
        let Some(callee) = self.callee_of_partial(&given) else { return false };
        let Some(callee) = self.is_only_called(target, callee, given[0].value) else { return false };

        // The function isn't a value here, and nobody calls `partial`.
        self.skip_all(&unused);
        debug_assert_eq!(value.index(), self.tree.exprs.len() - 1);
        self.tree.exprs.pop();
        self.tree.expr_spans.pop();
        let (text, span) = (self.tree.symbols.name(target.sym), self.tree.stmt_spans[id.0 as usize]);
        let mut saved = vec![];
        for (index, arg) in given[1..].iter().enumerate() {
            let own = Name { sym: self.tree.symbols.fresh(text), at: target.at };
            let id = if index == 0 { id } else { self.open() };
            self.close(id, StmtKind::Assign { target: own, value: arg.value });
            self.tree.stmt_spans[id.0 as usize].lo = span.lo;
            let is_known = is_constant(self.tree[arg.value]) || self.is_open(self.tree[arg.value]);
            let value = if is_known { self.tree[arg.value] } else { Expr::Name(own.sym) };
            saved.push(Saved { name: arg.name, value });
        }
        let (file, function) = (self.file, self.function);
        self.partials.push(Partial { file, function, name: target.sym, callee, args: saved });
        true
    }

    /// The arguments of a call of `partial`, and which expressions have no use once these are known.
    /// `partial(partial(function, a), b)` is `partial(function, a, b)`, as in Python.
    fn given_to_partial(&self, args: List) -> (Vec<Arg>, Vec<ExprId>) {
        let mut given = self.tree.args[args.range()].to_vec();
        let mut unused = vec![];
        while let Some(&Arg { value, name: None }) = given.first() {
            unused.push(value);
            let Expr::Call { callee, args } = self.tree[value] else { break };
            let inner = &self.tree.args[args.range()];
            let is_plain = |arg: &Arg| arg.name.is_none() && !self.is_open(self.tree[arg.value]);
            if self.partial != Some(callee) || !inner.iter().all(is_plain) {
                break;
            }
            given.splice(..1, inner.iter().copied());
        }
        (given, unused)
    }

    fn skip_all(&mut self, unused: &[ExprId]) {
        for id in unused {
            self.tree.exprs[id.index()] = Expr::Skip(ExprId::new(id.index() + 1));
        }
    }

    /// Whether a value is `Placeholder`.
    fn is_open(&self, value: Expr) -> bool {
        matches!(value, Expr::Name(name) if self.placeholder == Some(name))
    }

    fn is_spread(&self, arg: &Arg) -> bool {
        matches!(self.tree[arg.value], Expr::Spread(_))
    }

    /// Whether the last argument by its place is `Placeholder`. The library reports that.
    fn ends_open(&self, given: &[Arg]) -> bool {
        let last = given.iter().rfind(|arg| arg.name.is_none());
        last.is_some_and(|arg| self.is_open(self.tree[arg.value]))
    }

    /// The function in `partial(function, ...)`, if a call can name it.
    fn callee_of_partial(&self, given: &[Arg]) -> Option<Sym> {
        use Builtin::{Callable, Dict, IsInstance, Max, Min, Sorted, Super, Zip};
        let is_spread = |arg: &Arg| {
            matches!(self.tree[arg.value], Expr::Spread(_)) || arg.name.is_some_and(|name| name.sym == Sym::OTHERS)
        };
        let Expr::Name(callee) = self.tree[given.first()?.value] else { return None };
        // The parser looks at the arguments of these itself.
        let is_special = match callee.builtin() {
            Some(Callable | Dict | IsInstance | Super | Zip) => true,
            Some(Max | Min | Sorted) => self.key_among(given).is_some(),
            _ => matches!(self.tree.symbols.name(callee), "map" | "filter"),
        };
        (!is_special && self.helper(callee).is_none() && !given.iter().any(is_spread)).then_some(callee)
    }

    /// Where one of these arguments is called `key`.
    fn key_among(&self, given: &[Arg]) -> Option<Name> {
        given.iter().filter_map(|arg| arg.name).find(|&name| self.tree.name(name) == "key")
    }

    /// `max` and the like ask a function for each argument, which has to know all of them.
    fn needs_no_key(&self, callee: Option<Builtin>, saved: usize, given: &[Arg]) -> Result<()> {
        match self.key_among(given) {
            Some(key) if saved > 0 && matches!(callee, Some(Builtin::Max | Builtin::Min | Builtin::Sorted)) => {
                let what = "`key` for a function that `partial` gave other arguments is";
                unsupported(what, self.tree.name_span(key))
            }
            _ => Ok(()),
        }
    }

    /// Returns the function behind a variable if nothing but calls mention the variable, and if the
    /// function has the same name for as long as they can come.
    fn is_only_called(&self, target: Name, callee: Sym, function: ExprId) -> Option<Sym> {
        let reader = Reader::new(self.source, self.file)?;
        let words = &reader.words;
        let at = words.partition_point(|word| word.lo < target.at);
        let around: Vec<_> = scopes(words).into_iter().filter(|scope| scope.body.contains(&at)).collect();
        let within = around.last().map_or(0..words.len(), |scope| scope.body.clone());
        let name = reader.text(at);
        let is_set = |place: &Range<usize>, name: &str| {
            bindings(words, place.clone()).iter().filter(|binding| reader.text(binding.name) == name).count()
        };
        let is_use = |reader: &Reader, word: usize| {
            reader.text(word) == name && (word == 0 || reader.kind(word - 1) != Some(Kind::Dot))
        };
        let is_call = |reader: &Reader, word: usize| reader.kind(word + 1) == Some(Kind::OpenParen);
        let function = self.tree.span(function);
        let is_fine = |word: usize| word == at || words[word].lo == function.lo || word > at && is_call(&reader, word);
        if is_set(&within, name) != 1 || !within.clone().filter(|&word| is_use(&reader, word)).all(is_fine) {
            return None;
        }
        if around.is_empty() {
            // Other files can import it.
            for file in (0..self.source.files().len()).filter(|&file| !Source::is_library(file) && file != self.file) {
                let other = Reader::new(self.source, file)?;
                let is_there = |&word: &usize| other.text(word) == name && !is_call(&other, word);
                let gets_all = |&word: &usize| other.kind(word) == Some(Kind::Import) && other.text(word + 1) == "*";
                if (0..other.words.len()).any(|word| is_there(&word) || gets_all(&word)) {
                    return None;
                }
            }
        }

        let wanted = self.lexer.snippet(function);
        if wanted == name {
            // `print = partial(print, ...)` starts with the built-in one.
            let mut all = Builtin::ALL.iter().map(|&builtin| Sym::of(builtin));
            return all.find(|&sym| self.tree.symbols.name(sym) == name).filter(|_| around.is_empty());
        }
        let is_said = |word: usize| matches!(words[word].kind, Kind::Global | Kind::Nonlocal);
        let said = (0..words.len()).filter(|&word| is_said(word)).flat_map(|word| word..next_line(words, word));
        if { said }.any(|word| reader.text(word) == wanted) {
            return None;
        }
        for scope in around.iter().rev() {
            if is_set(&scope.body, wanted) > 0 {
                return None;
            }
            if scope.params.clone().any(|word| reader.text(word) == wanted) {
                return Some(callee);
            }
        }
        let all = bindings(words, 0..words.len());
        let mut all = all.iter().filter(|binding| reader.text(binding.name) == wanted);
        let is_fixed = all.next().is_none_or(|binding| {
            let first = (0..=binding.name).rev().find(|&at| starts_statement(words, at)).unwrap_or(0);
            matches!(words[first].kind, Kind::Def | Kind::Class | Kind::Import | Kind::From)
        });
        (is_fixed && all.next().is_none()).then_some(callee)
    }

    /// What a name saved, if it is one of these variables.
    pub(super) fn partial_of(&self, name: Sym) -> Option<usize> {
        // The library has names of its own.
        let is_it = |partial: &Partial| partial.name == name && partial.file == self.file && !self.in_library;
        self.partials.iter().rposition(is_it)
    }

    pub(super) fn callee_of(&self, partial: usize) -> Sym {
        self.partials[partial].callee
    }

    /// The arguments of a call with those from before.
    pub(super) fn with_saved(&mut self, partial: usize, args: List, lo: u32) -> Result<List> {
        let saved = self.partials[partial].args.clone();
        let given = self.tree.args[args.range()].to_vec();
        self.needs_no_key(self.callee_of(partial).builtin(), saved.len(), &given)?;
        self.joined_args(&saved, args, lo)
    }

    /// `partial(function, a)(b)`, right after the first call. Returns the function and all
    /// arguments.
    pub(super) fn call_of_partial(&mut self, callee: Token, args: List) -> Result<Option<(Token, List)>> {
        if self.in_library || self.partial != Some(callee.sym) || !self.is(Kind::OpenParen) {
            return Ok(None);
        }
        let (given, unused) = self.given_to_partial(args);
        let Some(function) = self.callee_of_partial(&given) else { return Ok(None) };
        let span = self.tree.span(given[0].value);
        self.skip_all(&unused);
        let more = self.arguments(None, function.builtin())?;
        let more: Vec<Arg> = self.tree.args[more.range()].to_vec();
        self.needs_no_key(function.builtin(), given.len() - 1, &more)?;
        let is_first = |arg: &&Arg| arg.name.is_none();
        let is_named = |arg: &&Arg| arg.name.is_some();
        let is_new =
            |arg: &&Arg| arg.name.is_some_and(|name| !more.iter().any(|a| a.name.is_some_and(|n| n.sym == name.sym)));
        // Python computes everything for `partial` first. A call on one side can change a variable of the other.
        let is_fixed = |arg: &Arg| is_constant(self.tree[arg.value]);
        let is_quiet = |arg: &Arg| is_fixed(arg) || matches!(self.tree[arg.value], Expr::Name(_));
        let is_any_order =
            |arg: &Arg| is_fixed(arg) || more.iter().all(is_fixed) || is_quiet(arg) && more.iter().all(is_quiet);
        if given.iter().any(|arg| self.is_open(self.tree[arg.value]))
            || given[1..].iter().any(|arg| is_named(&arg) && (!is_new(&arg) || !is_any_order(arg)))
        {
            let what = "calling what `partial` returns right away with such arguments is";
            return unsupported(what, Span::new(callee.lo, self.last));
        }
        let positional = given[1..].iter().filter(is_first).chain(more.iter().filter(is_first));
        let all: Vec<Arg> =
            positional.chain(given[1..].iter().filter(is_named)).chain(more.iter().filter(is_named)).copied().collect();
        let start = self.tree.args.len() as u32;
        self.tree.args.extend(&all);
        let all = List { start, len: all.len() as u32 };
        Ok(Some((Token { sym: function, lo: span.lo, hi: span.hi, ..callee }, all)))
    }

    /// Puts arguments from before to those of a call. A name in the call counts more.
    fn joined_args(&mut self, saved: &[Saved], args: List, lo: u32) -> Result<List> {
        let given = self.tree.args[args.range()].to_vec();
        let others = given.iter().find(|arg| arg.name.is_some_and(|name| name.sym == Sym::OTHERS));
        if let Some(others) = others.filter(|_| saved.iter().any(|saved| saved.name.is_some())) {
            let what = "`**` for a function that `partial` gave arguments with names is";
            return unsupported(what, self.tree.span(others.value));
        }
        let mut all = vec![];
        let mut given_here = given.iter();
        for saved in saved.iter().filter(|saved| saved.name.is_none()) {
            if !self.is_open(saved.value) {
                all.push(Arg { name: None, value: self.add(saved.value, lo) });
                continue;
            }
            let Some(next) = given_here.next().filter(|arg| arg.name.is_none() && !self.is_spread(arg)) else {
                let title = "this call needs a value for each `Placeholder`";
                return Err(Box::new(Diagnostic::new("E0205", title, Span::new(lo, self.last), "")));
            };
            all.push(*next);
        }
        all.extend(given_here);
        for saved in saved.iter().filter(|saved| saved.name.is_some()) {
            let is_same = |arg: &Arg| arg.name.is_some_and(|name| Some(name.sym) == saved.name.map(|name| name.sym));
            if !given.iter().any(is_same) {
                all.push(Arg {
                    name: saved.name.map(|name| Name { at: lo, ..name }),
                    value: self.add(saved.value, lo),
                });
            }
        }
        let start = self.tree.args.len() as u32;
        self.tree.args.extend(&all);
        Ok(List { start, len: all.len() as u32 })
    }

    /// Forgets the variables of a function at its end.
    pub(super) fn forget_partials(&mut self) {
        let function = self.function;
        self.partials.retain(|partial| partial.function != function);
    }
}

pub(super) fn is_constant(value: Expr) -> bool {
    matches!(value, Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::Str(_) | Expr::NoneValue)
}

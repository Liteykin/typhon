//! Names for types: `type Pair[T] = tuple[T, T]`, `Pair: TypeAlias = ...`, and just
//! `Pair = tuple[int, int]`. Wherever somebody uses one, the parser reads what it stands for
//! again, so nothing after it ever sees a name for a type.

use super::*;
use std::collections::HashMap;

pub(super) struct Alias {
    name: Sym,
    file: usize,
    /// Where it says what it stands for.
    value: Span,
    params: Vec<TypeParam>,
    kind: Written,
    /// Whether it contains itself. Then it stays a name in the tree.
    is_recursive: bool,
}

/// All of them. The parser asks for each name whether it is one.
#[derive(Default)]
pub(super) struct Aliases {
    all: Vec<Alias>,
    /// By the number of a name, one more than the place of the last one that is called like that.
    last: Vec<u32>,
}

impl Aliases {
    pub fn has_some(&self) -> bool {
        !self.all.is_empty()
    }

    fn find(&self, name: Sym) -> Option<usize> {
        self.last.get(name.0 as usize)?.checked_sub(1).map(|at| at as usize)
    }

    fn add(&mut self, alias: Alias) {
        let name = alias.name.0 as usize;
        self.last.resize(self.last.len().max(name + 1), 0);
        self.all.push(alias);
        self.last[name] = self.all.len() as u32;
    }

    /// The names that are variables too, in the order of the program.
    fn variables(&self) -> Vec<Sym> {
        let is_it =
            |&(at, alias): &(usize, &Alias)| alias.kind == Written::Variable && self.find(alias.name) == Some(at);
        self.all.iter().enumerate().filter(is_it).map(|(_, alias)| alias.name).collect()
    }
}

/// How somebody wrote it, which decides what it is as a value.
#[derive(Clone, Copy, PartialEq)]
enum Written {
    /// `type Name = ...`, whose value is only that name.
    Statement,
    /// `Name = list[int]`, which is the type itself.
    Type,
    /// `Number = int`, which is a variable too.
    Variable,
    /// `UserId = NewType("UserId", int)`, a function that gives back what it takes.
    New,
}

/// A name for a type that stands where a value does. If it is a variable there, only the end of
/// the function tells.
pub(super) struct AsValue {
    name: Name,
    /// The first expression of what it was replaced with, and the last one.
    from: ExprId,
    value: ExprId,
    is_called: bool,
}

impl AsValue {
    pub fn moved(&mut self, to: impl Fn(ExprId) -> ExprId) {
        (self.from, self.value) = (to(self.from), to(self.value));
    }
}

/// What names mean outside of the one that is being read.
pub(super) struct Outside {
    alias: usize,
    /// For each type parameter, where the type for it is written.
    given: Vec<(Sym, Span)>,
    file: usize,
    renamed: Vec<(Sym, Sym)>,
    class_name: Option<Sym>,
}

impl<'a> Parser<'a> {
    /// Whether `name = ...` says what a type is, if the lexer is at the `=`.
    pub(super) fn starts_alias(&mut self, written: Sym) -> bool {
        if self.in_function || self.class.is_some() || self.depth > 0 {
            return false;
        }
        let rest = self.lexer.rest_of_line(self.tok.hi).trim_start();
        let is_name = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
        let after = rest.trim_start_matches(is_name).trim_start();
        if !(after.is_empty() || after.starts_with(['[', '|', '#'])) || !self.lexer.is_type(self.tok.hi) {
            return false;
        }
        if self.alias(written).is_some() {
            // A type needed it before.
            return true;
        }
        let first = self.ahead.sym;
        // `Color.RED` is a value, and only a type of another file has a dot.
        let has_dot = rest.trim_start_matches(|c: char| is_name(c) && c != '.').starts_with('.');
        if self.is_type_helper(first) {
            return after.starts_with(['[', '|']) || self.is_anything(first);
        }
        let first = self.meaning(first);
        const PLAIN: [Builtin; 4] = [Builtin::Int, Builtin::Float, Builtin::Bool, Builtin::Str];
        const WITH_PARTS: [Builtin; 4] = [Builtin::List, Builtin::Dict, Builtin::Set, Builtin::Tuple];
        let class = || self.tree.classes.iter().find(|class| class.name.sym == first && !has_dot);
        match after.starts_with('[') {
            true => WITH_PARTS.iter().any(|&b| Sym::of(b) == first) || class().is_some_and(|c| c.generic.is_some()),
            false => PLAIN.iter().any(|&b| Sym::of(b) == first) || class().is_some() || self.alias(first).is_some(),
        }
    }

    /// `type Name[T] = ...`
    pub(super) fn type_statement(&mut self) -> Result<()> {
        let id = self.open();
        self.advance();
        let name = self.name("a name for the type")?;
        self.name_type(name, Written::Statement)?;
        self.close(id, StmtKind::Pass);
        Ok(())
    }

    /// `Name: TypeAlias = ...`, from the `:` on.
    pub(super) fn declared_alias(&mut self, name: Name) -> Result<()> {
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = name.at;
        self.advance();
        self.advance();
        self.name_type(name, Written::Type)?;
        self.close(id, StmtKind::Pass);
        Ok(())
    }

    /// `Name = ...`, from the `=` on, if [`Parser::starts_alias`]. A single name stays a variable,
    /// and its statement comes after this.
    pub(super) fn plain_alias(&mut self, name: Name) -> Result<bool> {
        if self.lexer.rest_of_line(self.ahead.hi).trim_start().is_empty() && !self.is_anything(self.ahead.sym) {
            self.add_variable(name);
            return Ok(false);
        }
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = name.at;
        self.name_type(name, Written::Type)?;
        self.close(id, StmtKind::Pass);
        Ok(true)
    }

    /// `Name = NewType("Name", int)`, from the `=` on.
    pub(super) fn new_type(&mut self, name: Name) -> Result<()> {
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = name.at;
        self.new_type_later(name)?;
        self.close(id, StmtKind::Pass);
        Ok(())
    }

    fn new_type_later(&mut self, name: Name) -> Result<()> {
        self.advance();
        self.advance();
        self.expect(Kind::OpenParen)?;
        self.expect(Kind::Str)?;
        self.expect(Kind::Comma)?;
        self.name_type(name, Written::New)?;
        self.expect(Kind::CloseParen)?;
        Ok(())
    }

    fn add_variable(&mut self, name: Name) {
        let value = Span::new(self.ahead.lo, self.ahead.hi);
        let name = self.meaning(name.sym);
        self.aliases.add(Alias {
            name,
            file: self.file,
            value,
            params: vec![],
            kind: Written::Variable,
            is_recursive: false,
        });
    }

    /// `[T] = ...` after a name. It is read once here to find what is wrong with it, and its type
    /// variables.
    fn name_type(&mut self, name: Name, kind: Written) -> Result<()> {
        if self.in_function || self.class.is_some() {
            return unsupported("a name for a type inside of other code is", self.tree.name_span(name));
        }
        let skip = self.add(Expr::Skip(ExprId::PLACEHOLDER), name.at);
        let start = self.start_generic();
        if kind != Written::New {
            self.type_parameters()?;
            self.expect(Kind::Assign)?;
        }
        let name = self.define(name)?;
        let from = self.tok.lo;
        let outer = std::mem::replace(&mut self.in_header, true);
        // An empty place says that it isn't complete, for those that mention it in itself.
        let value = Span::new(from, from);
        self.aliases.add(Alias { name: name.sym, file: self.file, value, params: vec![], kind, is_recursive: false });
        let ty = self.annotation()?;
        self.in_header = outer;
        let end = self.add(Expr::NoneValue, from);
        self.tree.exprs[skip.index()] = Expr::Skip(end);
        let number = self.aliases.find(name.sym).expect("it was just added");
        let alias = &mut self.aliases.all[number];
        alias.value.hi = self.last;
        alias.params = self.type_params.split_off(start.params);
        self.renamed.truncate(start.renamed);
        if alias.is_recursive {
            if !alias.params.is_empty() {
                let what = "a type with type parameters that contains itself is";
                return unsupported(what, self.tree.name_span(name));
            }
            self.tree.recursive.retain(|known| known.0.sym != name.sym);
            self.tree.recursive.push((name, ty));
        }
        Ok(())
    }

    /// Reads what a name for a type stands for if that only comes further down. A type can mention
    /// it before that, because nobody computes it.
    fn read_later(&mut self, name: Name) -> Result<()> {
        let source = self.source;
        if self.here().later.is_none() {
            let mut later = HashMap::new();
            let mut note = |text: &'a str, at: usize| {
                let is_name = |c: char| c.is_alphanumeric() || c == '_';
                let name = text.strip_prefix("type ").unwrap_or(text).trim_start();
                let rest = name.trim_start_matches(is_name);
                let name = &name[..name.len() - rest.len()];
                let has_value = match rest.trim_start().as_bytes() {
                    [b'=', after, ..] => *after != b'=',
                    [b'[' | b':', ..] => true,
                    _ => false,
                };
                if has_value && !name.is_empty() && !text.starts_with(' ') {
                    later.entry(self.tree.symbols.known(name)).or_insert(at as u32);
                }
            };
            if Source::is_library(self.file) {
                // Nobody has to look for the places where its statements start.
                let [first_level, _] = typhon_base::library::Part::of_file(self.file);
                first_level.for_each(|part| note(part.text(), library::span_of(source, part).lo as usize));
            } else {
                let mut at = source.range(self.file).start;
                for line in source.text_of(self.file).split_inclusive('\n') {
                    note(line, at);
                    at += line.len();
                }
            }
            self.here().later = Some(later);
        }
        let Some(at) = self.here().later.as_mut().and_then(|later| later.remove(&name.sym)) else { return Ok(()) };
        if at < self.last {
            return Ok(());
        }
        let after = (self.tok, self.ahead, self.last);
        let outside = (self.in_function, self.class.take(), self.in_type, self.in_header);
        (self.in_function, self.in_type, self.in_header) = (false, false, false);
        let renamed = std::mem::take(&mut self.renamed);
        let place = self.lexer.enter(at, self.lexer.end_of_statement(at));
        self.refill();
        self.name_type_later()?;
        self.lexer.leave(place);
        self.renamed = renamed;
        (self.in_function, self.class, self.in_type, self.in_header) = outside;
        (self.tok, self.ahead, self.last) = after;
        Ok(())
    }

    /// The statement that names a type, if it is one.
    fn name_type_later(&mut self) -> Result<()> {
        if self.tok.sym == Sym::TYPE && self.ahead.kind == Kind::Name {
            self.advance();
            let name = self.name("a name for the type")?;
            return self.name_type(name, Written::Statement);
        }
        let name = self.name("a name for the type")?;
        if self.is(Kind::Colon) && self.ahead.kind == Kind::Name && self.names_type(self.ahead.sym) {
            self.advance();
            self.advance();
            return self.name_type(name, Written::Type);
        }
        if self.is(Kind::Assign) && self.ahead.kind == Kind::Name && self.makes_new_type(self.ahead.sym) {
            return self.new_type_later(name);
        }
        if !self.is(Kind::Assign) || !self.lexer.is_type(self.tok.hi) {
            return Ok(());
        }
        if self.ahead.kind == Kind::Name && self.lexer.rest_of_line(self.ahead.hi).trim_start().is_empty() {
            self.add_variable(name);
            return Ok(());
        }
        self.name_type(name, Written::Type)
    }

    pub(super) fn alias(&self, name: Sym) -> Option<usize> {
        self.aliases.find(name)
    }

    /// What a name stands for, if it is one for a type. The lexer is after it. In code that isn't
    /// a type, one that is a variable too stays that.
    pub(super) fn behind_alias(&mut self, name: Name, in_other_file: bool) -> Result<Option<ExprId>> {
        if self.in_type
            && !in_other_file
            && let Some(Outside { given, .. }) = self.outside.last()
            && let Some(&(_, span)) = given.iter().find(|given| self.tree.symbols.look_same(given.0, name.sym))
        {
            let around = self.outside.pop().expect("it was just looked at");
            let inside = self.swap(around);
            let ty = self.read_again(span)?;
            let around = self.swap(inside);
            self.outside.push(around);
            return Ok(Some(ty));
        }
        let sym = if in_other_file { name.sym } else { self.meaning(name.sym) };
        if self.in_type && !in_other_file && !sym.has_meaning() && self.alias(sym).is_none() {
            self.read_later(name)?;
        }
        let Some(number) = self.alias(sym) else { return Ok(None) };
        let kind = self.aliases.all[number].kind;
        if !self.in_type && kind == Written::Variable {
            return Ok(None);
        }
        let span = self.tree.name_span(name);
        let text = self.tree.name(name);
        if !self.in_type && kind == Written::Statement {
            let problem = Diagnostic::unsupported(&format!("`{text}` from a `type` statement as a value is"), span);
            return Err(Box::new(problem.help(format!("`{text} = ...` without `type` can be used as a value too"))));
        }
        if !self.in_type && kind == Written::New {
            if !self.is(Kind::OpenParen) {
                return unsupported(&format!("`{text}`, which is a new type, as a value is"), span);
            }
            let value = self.parenthesized()?;
            if matches!(self.tree[value], Expr::Tuple(_)) {
                return fail(format!("`{text}` takes one value"), Span::new(span.lo, self.last), "");
            }
            return Ok(Some(value));
        }
        let alias = &mut self.aliases.all[number];
        alias.is_recursive |= alias.value.lo == alias.value.hi;
        if alias.is_recursive && self.in_type && kind != Written::New {
            return Ok(Some(self.add(Expr::Name(sym), span.lo)));
        }
        let alias = &self.aliases.all[number];
        if alias.is_recursive || self.outside.iter().any(|outside| outside.alias == number) {
            return unsupported(&format!("`{text}`, which contains itself, as a value is"), span);
        }
        let params: Vec<(Sym, Option<Span>)> =
            alias.params.iter().map(|param| (param.name.sym, param.default.map(|ty| self.tree.span(ty)))).collect();
        let (value, file) = (alias.value, alias.file);
        let written = if params.is_empty() { vec![] } else { self.types_of_alias()? };
        if written.len() > params.len() || params.iter().skip(written.len()).any(|param| param.1.is_none()) {
            let names: Vec<&str> = params.iter().map(|param| self.tree.symbols.name(param.0)).collect();
            let title = match written.len() {
                0 => {
                    let names: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
                    let names: Vec<&str> = names.iter().map(String::as_str).collect();
                    let types = if names.len() == 1 { "type" } else { "types" };
                    format!("`{text}` needs the {types} of its {}", typhon_base::listed(&names, "and"))
                }
                count => {
                    let types = if params.len() == 1 { "type" } else { "types" };
                    format!("`{text}` has {} {types}, not {count}", params.len())
                }
            };
            let problem = Diagnostic::new("E0204", title, Span::new(span.lo, self.last), "");
            let example = vec!["int"; params.len()].join(", ");
            return Err(Box::new(problem.help(format!("for example, `{text}[{example}]`"))));
        }
        let given = params
            .iter()
            .enumerate()
            .map(|(i, param)| (param.0, written.get(i).copied().or(param.1).expect("it was just checked")))
            .collect();
        let whole = Span::new(span.lo, self.last);
        let first = self.tree.exprs.len();
        let around = self.swap(Outside { alias: number, given, file, renamed: vec![], class_name: None });
        self.outside.push(around);
        let ty = self.read_again(value);
        let around = self.outside.pop().expect("every name for a type puts back what it takes");
        self.swap(around);
        let ty = ty?;
        if !self.in_type {
            let is_called = self.is(Kind::OpenParen);
            self.aliases_as_values.push(AsValue {
                name: Name { sym, ..name },
                from: ExprId::new(first),
                value: ty,
                is_called,
            });
        }
        for span in &mut self.tree.expr_spans[first..] {
            if value.lo <= span.lo && span.hi <= value.hi {
                *span = whole;
            }
        }
        Ok(Some(ty))
    }

    /// A variable of a function or of a comprehension that has the name of a type is a variable.
    pub(super) fn aliases_or_locals(&mut self) -> Result<()> {
        let all = std::mem::take(&mut self.aliases_as_values);
        if all.is_empty() {
            return Ok(());
        }
        let locals = self.locals(|sym| all.iter().any(|used| used.name.sym == sym));
        for AsValue { name, from, value, is_called } in all {
            let at = value.index() as u32;
            if !locals.iter().any(|local| local.0 == name.sym && local.1 <= at && at < local.2) {
                continue;
            }
            if is_called {
                let title = format!("calling `{}`, which is a type outside of this function, is", self.tree.name(name));
                return unsupported(&title, self.tree.name_span(name));
            }
            if from < value {
                self.tree.exprs[from.index()] = Expr::Skip(value);
            }
            self.tree.exprs[value.index()] = Expr::Name(name.sym);
        }
        Ok(())
    }

    /// `Number = int` is only a variable if somebody uses it as one, and not only in types.
    pub(super) fn aliases_or_variables(&mut self) {
        let names = self.aliases.variables();
        if names.is_empty() {
            return;
        }
        // How often each name is set and read, and the last statement that sets it.
        let mut uses = vec![(0, 0, 0); self.tree.symbols.len()];
        for (at, stmt) in self.tree.stmts.iter().enumerate() {
            if let Some((target, _)) = stmt.kind.sets() {
                let (sets, _, last) = &mut uses[target.sym.0 as usize];
                (*sets, *last) = (*sets + 1, at);
            }
        }
        for name in self.tree.exprs.iter().filter_map(|expr| expr.reads()) {
            uses[name.0 as usize].1 += 1;
        }
        for name in names {
            let (1, reads, only) = uses[name.0 as usize] else { continue };
            let StmtKind::Assign { value, .. } = self.tree.stmts[only].kind else { continue };
            if reads == 0 || self.name_its_class(name, only, value) {
                if let Some(other) = self.tree[value].reads() {
                    uses[other.0 as usize].1 -= 1;
                }
                self.tree.stmts[only].kind = StmtKind::Pass;
                self.tree.exprs[value.index()] = Expr::NoneValue;
            }
        }
    }

    /// After `F = Fraction`, `F` is the class of the library itself. Those can be made in several
    /// ways, and only a call that names the class can choose one. For that, `F` has to have a value
    /// wherever somebody uses it, so all of that comes after a statement that always runs. Whether
    /// nobody reads `F` after this.
    fn name_its_class(&mut self, name: Sym, stmt: usize, value: ExprId) -> bool {
        let tree = &self.tree;
        let Expr::Name(class) = tree[value] else { return false };
        let is_it = |known: &Class| known.name.sym == class && Source::is_library(self.source.file_of(known.name.at));
        let lo = tree.stmt_spans[stmt].lo;
        let always_runs = self.source.start_of_line(lo) == lo;
        if !tree.classes.iter().any(is_it) || !always_runs {
            return false;
        }
        let uses: Vec<usize> = (0..tree.exprs.len()).filter(|&at| tree.exprs[at].reads() == Some(name)).collect();
        // A file is in the tree where it is imported first, which is also when it runs.
        if !uses.iter().all(|&at| at > value.index()) || !self.locals(|sym| sym == name).is_empty() {
            return false;
        }
        for at in uses {
            self.tree.exprs[at] = match self.tree.exprs[at] {
                Expr::Call { args, .. } => Expr::Call { callee: class, args },
                _ => Expr::Name(class),
            };
        }
        true
    }

    /// Changes between what names mean in the text of an alias, and outside of it.
    fn swap(&mut self, mut other: Outside) -> Outside {
        std::mem::swap(&mut self.file, &mut other.file);
        std::mem::swap(&mut self.renamed, &mut other.renamed);
        std::mem::swap(&mut self.class_name, &mut other.class_name);
        other
    }

    /// After a mistake in one of them, names mean what they did outside of it again.
    pub(super) fn leave_aliases(&mut self) {
        while let Some(around) = self.outside.pop() {
            self.swap(around);
        }
    }

    /// Where the types in `[int, str]` after a name are written.
    fn types_of_alias(&mut self) -> Result<Vec<Span>> {
        let mut all = vec![];
        if !self.eat(Kind::OpenBracket) {
            return Ok(all);
        }
        let skip = self.add(Expr::Skip(ExprId::PLACEHOLDER), self.last);
        while !self.is(Kind::CloseBracket) {
            let lo = self.tok.lo;
            self.annotation()?;
            all.push(Span::new(lo, self.last));
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        let end = self.add(Expr::NoneValue, self.last);
        self.tree.exprs[skip.index()] = Expr::Skip(end);
        self.expect(Kind::CloseBracket)?;
        Ok(all)
    }

    /// Reads a type that stands somewhere else.
    fn read_again(&mut self, span: Span) -> Result<ExprId> {
        self.deeper()?;
        let after = (self.tok, self.ahead, self.last);
        let place = self.lexer.enter(span.lo, span.hi);
        self.refill();
        let ty = self.expression()?;
        self.lexer.leave(place);
        (self.tok, self.ahead, self.last) = after;
        self.depth -= 1;
        Ok(ty)
    }
}

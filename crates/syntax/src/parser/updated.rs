//! `update_wrapper(wrapper, function)` after a function `wrapper` inside of another one says the
//! same as `@wraps(function)` above it, and `name = partialmethod(method, 1)` is a method that
//! passes on its arguments.

use super::partials::is_constant;
use super::*;
use crate::texts::{Reader, scopes};

impl<'a> Parser<'a> {
    /// If the first use of the function that starts here is in `update_wrapper`, returns variables
    /// with what it gets there.
    pub(super) fn renamed_later(&mut self) -> Result<[Option<Name>; 4]> {
        if !self.files[self.file].helpers.iter().any(|helper| helper.1 == Helper::Update) {
            return Ok([None; 4]);
        }
        let Some(reader) = Reader::new(self.source, self.file) else { return Ok([None; 4]) };
        let words = &reader.words;
        let at = words.partition_point(|word| word.lo < self.ahead.lo);
        let name = reader.text(at);
        let Some(end) = scopes(words).iter().find(|scope| scope.body.start > at).map(|scope| scope.body.end) else {
            return Ok([None; 4]);
        };
        let is_use = |&word: &usize| reader.text(word) == name && words[word].kind == Kind::Name;
        let Some(first) = (end..words.len()).find(is_use) else { return Ok([None; 4]) };
        let calls = [Kind::Name, Kind::OpenParen, Kind::Name, Kind::Comma, Kind::Name, Kind::CloseParen];
        let is_call = calls.iter().enumerate().all(|(place, &kind)| reader.kind(first - 2 + place) == Some(kind));
        if !is_call || reader.text(first - 2) != "update_wrapper" {
            return Ok([None; 4]);
        }
        // The other function has to be the same one all the time.
        let other = self.tree.symbols.known(reader.text(first + 2));
        let around = scopes(words).into_iter().rfind(|scope| scope.body.contains(&at));
        let is_param = around.is_some_and(|scope| {
            scope.params.clone().any(|word| reader.text(word) == reader.text(first + 2))
                && crate::texts::bindings(words, scope.body.clone())
                    .iter()
                    .all(|binding| reader.text(binding.name) != reader.text(first + 2))
        });
        if !is_param {
            return Ok([None; 4]);
        }
        let (lo, id) = (self.tok.lo, self.open());
        let object = self.meaning(other);
        let object = self.add(Expr::Name(object), lo);
        self.updated.push(words[first].lo);
        self.names_of_wrapped(id, object, lo)
    }

    /// The call itself, which is the function.
    pub(super) fn updated_wrapper(&mut self, lo: u32) -> Result<ExprId> {
        self.expect(Kind::OpenParen)?;
        let start = self.tok.lo;
        let value = self.expression()?;
        if !self.updated.contains(&start) {
            let problem = Diagnostic::unsupported("`update_wrapper` for this is", Span::new(lo, self.last));
            return Err(Box::new(problem.help("write `@wraps(function)` above the `def` of the wrapper")));
        }
        self.expect(Kind::Comma)?;
        self.advance();
        self.expect(Kind::CloseParen)?;
        Ok(value)
    }

    /// `name = partialmethod(method, 1)`, from the value on.
    pub(super) fn partial_method(&mut self, name: Name) -> Result<()> {
        let from = self.advance().lo;
        self.expect(Kind::OpenParen)?;
        let target = self.name("a method")?;
        let is_it = |f: &Function| f.class == self.class && f.name.sym == target.sym && f.kind == MethodKind::Object;
        let code = self.tree.functions.iter().rev().find(|f| is_it(f)).copied();
        let mut given: Vec<(Option<Name>, Expr)> = vec![];
        while self.eat(Kind::Comma) && !self.is(Kind::CloseParen) {
            let mut named = None;
            if self.is(Kind::Name) && self.ahead.kind == Kind::Assign {
                named = Some(self.name("a name")?);
                self.advance();
            }
            let value = self.expression()?;
            if !is_constant(self.tree[value]) {
                return unsupported(
                    "`partialmethod` with an argument that has to be computed is",
                    self.tree.span(value),
                );
            }
            given.push((named, self.tree[value]));
        }
        self.expect(Kind::CloseParen)?;
        let span = Span::new(from, self.last);
        let Some(code) = code.filter(|code| code.generic.is_none() && !code.yields && !code.remarks.is_async) else {
            return unsupported("`partialmethod` for something like this is", span);
        };
        let places = given.iter().filter(|one| one.0.is_none()).count();
        let all = self.tree.params(&code).to_vec();
        let by_place = |param: &Param| matches!(param.given, Given::ByPlace | Given::ByPlaceOrName);
        if all.iter().take(places + 1).filter(|param| by_place(param)).count() != places + 1 {
            return fail("`partialmethod` has more arguments than the method takes", span, "");
        }
        let at = name.at;
        let (mut params, mut late, mut args) = (vec![], vec![], vec![]);
        let made = self.start_made(name.sym, at);
        for (index, param) in all.iter().enumerate() {
            let own = Name { sym: self.tree.symbols.fresh(self.tree.name(param.name)), at };
            let named = given.iter().find(|one| one.0.is_some_and(|name| name.sym == param.name.sym));
            let mut new = Param { name: own, default: None, ..*param };
            if (1..=places).contains(&index) {
                args.push((None, given.iter().filter(|one| one.0.is_none()).nth(index - 1).expect("counted").1));
                continue;
            }
            match named {
                Some(&(_, value)) => {
                    // A call can still give it another value by its name.
                    new.default = Some(self.add(value, at));
                    new.given = Given::ByName;
                    late.push(new);
                    args.push((Some(param.name), Expr::Name(own.sym)));
                }
                None if !late.is_empty() && by_place(param) => {
                    return unsupported("`partialmethod` with such names is", span);
                }
                None => {
                    new.default = param.default.map(|value| self.value_again(value));
                    let name = match param.given {
                        Given::ByName => Some(param.name),
                        Given::Rest | Given::Others | Given::All | Given::Parts => {
                            return unsupported("`partialmethod` for a method with `*args` is", span);
                        }
                        _ => None,
                    };
                    params.push(new);
                    args.push((name, Expr::Name(own.sym)));
                }
            }
        }
        if late.len() + places != given.len() {
            return fail("the method has no parameter with this name", span, "");
        }
        let first_named = params.iter().position(|param: &Param| param.given == Given::ByName).unwrap_or(params.len());
        params.splice(first_named..first_named, late);
        let returns = code.returns.map(|ty| self.type_again(ty));
        let placeholder = self.add(Expr::NoneValue, at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        // Arguments with names come after the others.
        args.sort_by_key(|arg| arg.0.is_some());
        let args: Vec<Arg> = args.into_iter().map(|(name, value)| Arg { name, value: self.add(value, at) }).collect();
        let list = List { start: self.tree.args.len() as u32, len: args.len() as u32 };
        self.tree.args.extend(args);
        let value = self.add(Expr::Method { name: target.sym, args: list }, at);
        self.close(id, StmtKind::Return(Some(value)));
        let number = made.number;
        self.end_made(made, &params, placeholder, exprs, Some(MethodKind::Object));
        self.tree.functions[number as usize].returns = returns;
        self.end_of_member()
    }
}

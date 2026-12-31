//! Things that give their items one by one, where something keeps them. For Python, a generator
//! expression is a function with a `yield`, and here it becomes one: `(f(x) for x in xs if x)` is
//! a call with `iter(xs)` of
//!
//! ```python
//! def <genexpr>(items):
//!     for x in items:
//!         if x:
//!             yield f(x)
//! ```
//!
//! What `zip`, `map` and the like return is written in the same way. They take their arguments
//! right away.

use super::closures::NO_FUNCTION;
use super::*;
use typhon_base::{Early, Kept, Part};

/// What the checker has found out about the program.
#[derive(Default)]
pub(super) struct KeptParts {
    pub all: Vec<Kept>,
    /// The arguments that are computed early, and the parameters for them.
    pub given: Vec<(Span, Sym)>,
    /// Where the calls start whose own code is being read.
    pub open: Vec<u32>,
}

/// `for target in items`, and each `if` after it.
struct Round {
    target: Span,
    items: Span,
    tests: Vec<Span>,
}

/// A comprehension, before it is read.
struct Rounds {
    item: Span,
    /// Whether that is a key and a value.
    is_dict: bool,
    all: Vec<Round>,
}

/// Something that Python computes before anybody wants the first item.
#[derive(Clone, Copy)]
struct Given {
    at: Span,
    how: Early,
    is_argument: bool,
}

/// The words of a part of the program, without those in brackets.
struct Words {
    all: Vec<Token>,
    /// Where the last one ends.
    hi: u32,
}

impl Words {
    fn span(&self, from: usize, to: usize) -> Span {
        Span::new(self.all[from].lo, self.all[to - 1].hi)
    }
}

impl<'a> Parser<'a> {
    /// Reads a part of the program that isn't what comes next.
    fn piece<T>(&mut self, at: Span, read: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let lexer = Lexer::inside(self.source, at.lo);
        let lexer = std::mem::replace(&mut self.lexer, lexer);
        let after = (self.tok, self.ahead, std::mem::replace(&mut self.last, at.lo));
        self.refill();
        let result = read(self);
        let is_done = self.tok.lo >= at.hi;
        self.lexer = lexer;
        (self.tok, self.ahead, self.last) = after;
        debug_assert!(is_done || result.is_err(), "all of it belongs together");
        result
    }

    /// Goes on after something that was read in pieces.
    fn go_past(&mut self, hi: u32) {
        while self.tok.lo < hi {
            self.tok = self.ahead;
            self.ahead = self.lexer.next(&mut self.tree.symbols);
        }
        self.last = hi;
        self.join_known();
    }

    /// The words from `at` up to the bracket that closes around them, or up to a comma. Those in
    /// brackets are left out, but not the brackets.
    fn words(&mut self, at: u32, ends: impl Fn(&[Token], Kind) -> bool) -> Words {
        let mut lexer = Lexer::inside(self.source, at);
        let mut words = Words { all: vec![], hi: at };
        let mut depth = 0;
        loop {
            let word = lexer.next(&mut self.tree.symbols);
            match word.kind {
                Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace if depth == 0 => return words,
                Kind::End | Kind::Error | Kind::Newline => return words,
                kind if depth == 0 && ends(&words.all, kind) => return words,
                Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                words.all.push(word);
            }
            depth += matches!(word.kind, Kind::OpenParen | Kind::OpenBracket | Kind::OpenBrace) as u32;
            words.hi = word.hi;
        }
    }

    /// The parts of a comprehension that starts here, if it has to be a function, and all of it.
    fn rounds_here(&mut self) -> Option<(Rounds, Span)> {
        if self.kept_parts.all.is_empty() {
            return None;
        }
        let lo = self.tok.lo;
        // A `lambda` or the names of a loop can have commas.
        let ends = |before: &[Token], kind: Kind| {
            let last =
                before.iter().rfind(|word| matches!(word.kind, Kind::Lambda | Kind::Colon | Kind::For | Kind::In));
            kind == Kind::Comma && last.is_none_or(|word| !matches!(word.kind, Kind::Lambda | Kind::For))
        };
        let words = self.words(lo, ends);
        let rounds = Rounds::find(&words)?;
        let first = rounds.all[0].target.lo;
        let is_kept = self.kept_parts.all.iter().any(|kept| kept.at == first && kept.what == Part::Generator);
        is_kept.then(|| (rounds, Span::new(lo, words.hi)))
    }

    /// A generator expression that starts here, if something keeps it.
    pub(super) fn kept_generator(&mut self) -> Result<Option<ExprId>> {
        let Some((rounds, whole)) = self.rounds_here() else { return Ok(None) };
        let given = self.given_for(rounds.all[0].items, false);
        let value = self.generator(whole, false, given, |this| this.round(&rounds.all, rounds.item, false))?;
        self.go_past(whole.hi);
        Ok(Some(value))
    }

    /// A list, a set or a dictionary of what a comprehension gives, if it has to be a function
    /// because others take its variables along. The bracket is at `lo`.
    pub(super) fn kept_comprehension(&mut self, lo: u32, gives: Gives) -> Result<Option<ExprId>> {
        let Some((rounds, whole)) = self.rounds_here() else { return Ok(None) };
        let given = vec![Given { at: rounds.all[0].items, how: Early::Value, is_argument: false }];
        let call = self.generator(whole, true, given, |this| this.round(&rounds.all, rounds.item, rounds.is_dict))?;
        self.go_past(whole.hi);
        self.advance();
        let target = self.fresh(whole.lo);
        let each = self.add(Expr::Each { target, items: call }, whole.lo);
        let mut names = vec![target];
        if rounds.is_dict {
            names = (0..2).map(|_| self.fresh(whole.lo)).collect();
            self.bind(names.iter().map(|&name| (Target::Name(name), whole)).collect(), each);
        }
        let mut item: Vec<ExprId> = names.into_iter().map(|name| self.each_item(name, whole)).collect();
        if rounds.is_dict {
            let from = self.items.len();
            self.items.append(&mut item);
            let pair = finish(from, &mut self.items, &mut self.tree.items);
            item.push(self.add(Expr::Tuple(pair), whole.lo));
        }
        let gives = if rounds.is_dict { Gives::Dict } else { gives };
        let value = self.add(Expr::Comprehension { gives, each, test: None, item: item[0] }, lo);
        self.tree.expr_spans[value.index()].hi = self.last;
        Ok(Some(value))
    }

    /// A call that starts here, if something keeps what it gives.
    pub(super) fn kept_call(&mut self) -> Result<Option<ExprId>> {
        let lo = self.tok.lo;
        let find = |kept: &Kept| match kept.what {
            Part::Object { hi } if kept.at == lo => Some(hi),
            _ => None,
        };
        let Some(hi) = self.kept_parts.all.iter().find_map(find).filter(|_| !self.kept_parts.open.contains(&lo)) else {
            return Ok(None);
        };
        let whole = Span::new(lo, hi);
        let given = self.given_for(whole, true);
        let value = self.generator(whole, true, given, |this| {
            this.kept_parts.open.push(lo);
            let id = this.open();
            let items = this.piece(whole, Self::primary);
            this.kept_parts.open.pop();
            this.give_each(id, items?, whole);
            Ok(())
        })?;
        self.go_past(hi);
        Ok(Some(value))
    }

    /// An argument that starts here, if it has to be an object that gives items.
    pub(super) fn kept_argument(&mut self) -> Result<Option<ExprId>> {
        let lo = self.tok.lo;
        let find = |kept: &Kept| match kept.what {
            Part::Items { hi } if kept.at == lo => Some(hi),
            _ => None,
        };
        let Some(hi) = self.kept_parts.all.iter().find_map(find) else { return self.kept_generator() };
        let whole = Span::new(lo, hi);
        let given = vec![Given { at: whole, how: Early::Iter, is_argument: true }];
        let value = self.generator(whole, true, given, |this| {
            let id = this.open();
            let items = this.piece(whole, |this| Ok(this.given_here().expect("it was just computed")))?;
            this.give_each(id, items, whole);
            Ok(())
        })?;
        self.go_past(hi);
        Ok(Some(value))
    }

    /// What is computed early of something that a loop goes over.
    fn given_for(&mut self, items: Span, is_argument: bool) -> Vec<Given> {
        let find = |kept: &Kept| match &kept.what {
            Part::Call(early) if kept.at == items.lo => Some(early.clone()),
            _ => None,
        };
        let Some(early) = self.kept_parts.all.iter().find_map(find) else {
            return vec![Given { at: items, how: Early::Iter, is_argument }];
        };
        let mut given = vec![];
        for (index, (at, is_several)) in self.arguments_at(items.lo).into_iter().enumerate() {
            let inner = |kept: &Kept| kept.at == at.lo && matches!(kept.what, Part::Call(_));
            match early.get(index).or(early.last()).copied().unwrap_or(Early::Nothing) {
                Early::Nothing => {}
                _ if self.kept_parts.all.iter().any(inner) => given.extend(self.given_for(at, true)),
                how @ (Early::Iter | Early::All) if !is_several => given.push(Given { at, how, is_argument: true }),
                _ => given.push(Given { at, how: Early::Value, is_argument: true }),
            }
        }
        given
    }

    /// The arguments of the call that starts at `lo`, and whether each has a `*`.
    fn arguments_at(&mut self, lo: u32) -> Vec<(Span, bool)> {
        let is = |word: &Token, kind: Kind| word.kind == kind;
        let call = self.words(lo, |before, _| before.last().is_some_and(|word| is(word, Kind::CloseParen)));
        let open = call.all.iter().find(|word| is(word, Kind::OpenParen));
        let mut at = open.expect("something is called here").hi;
        let ends = |before: &[Token], kind: Kind| {
            let last =
                before.iter().rfind(|word| matches!(word.kind, Kind::Lambda | Kind::Colon | Kind::For | Kind::In));
            kind == Kind::Comma && last.is_none_or(|word| !matches!(word.kind, Kind::Lambda | Kind::For))
        };
        let mut found = vec![];
        loop {
            let words = self.words(at, ends);
            let skipped = match words.all[..] {
                [] => return found,
                [Token { kind: Kind::Name, .. }, Token { kind: Kind::Assign, .. }, ..] => 2,
                [Token { kind: Kind::Star, .. }, ..] => 1,
                _ => 0,
            };
            found.push((Span::new(words.all[skipped].lo, words.hi), skipped == 1));
            // After the comma, or at the bracket, where nothing is left.
            at = words.hi;
            let mut lexer = Lexer::inside(self.source, at);
            let next = lexer.next(&mut self.tree.symbols);
            if next.kind != Kind::Comma {
                return found;
            }
            at = next.hi;
        }
    }

    /// The parameter for something that was computed early and is read here.
    pub(super) fn given_here(&mut self) -> Option<ExprId> {
        let at = self.tok.lo;
        let &(whole, sym) = self.kept_parts.given.iter().find(|given| given.0.lo == at)?;
        self.go_past(whole.hi);
        let id = self.add(Expr::Name(sym), whole.lo);
        self.tree.expr_spans[id.index()] = whole;
        Some(id)
    }

    /// Whether some of what is read now was computed early.
    #[inline]
    pub(super) fn has_given(&self) -> bool {
        !self.kept_parts.given.is_empty()
    }

    /// Makes a function with this code, and calls it. If it `is_hidden`, Python has no function there.
    fn generator(
        &mut self,
        whole: Span,
        is_hidden: bool,
        given: Vec<Given>,
        read: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<ExprId> {
        let (id, number) = (self.open(), self.new_function());
        let (start, defaults) = (self.add(Expr::Skip(ExprId::PLACEHOLDER), whole.lo), self.defaults.len());
        let outer = self.enter_function();
        let name = Name { sym: self.tree.symbols.fresh("<genexpr>"), at: whole.lo };
        let mut params = vec![itself(name)];
        let outside = std::mem::take(&mut self.kept_parts.given);
        for given in &given {
            let sym = self.tree.symbols.fresh(self.lexer.snippet(given.at));
            params.push(itself(Name { sym, at: given.at.lo }));
            self.kept_parts.given.push((given.at, sym));
        }
        self.sees_scope = false;
        let (first, exprs, named) = (self.next_stmt(), self.tree.exprs.len() as u32, self.tree.named.len());
        let result = read(self);
        self.last = whole.hi;
        self.kept_parts.given = outside;
        result?;
        if let Some(&set) = self.tree.named.get(named) {
            return unsupported("`:=` in a generator that something keeps is", self.tree.span(set));
        }
        self.tree.functions[number as usize] = Function {
            name,
            params: self.keep_params(&params),
            file: self.file as u32,
            header: whole,
            body: (first, self.next_stmt()),
            exprs: (exprs, self.tree.exprs.len() as u32),
            yields: true,
            inner: Some(Inner { outer: outer.function, taken: List::default(), is_lambda: true, is_alone: true }),
            remarks: Remarks { is_hidden, ..NO_FUNCTION.remarks },
            ..NO_FUNCTION
        };
        self.tree.has_kept = true;
        self.leave_function(outer);
        self.close_at(id, StmtKind::Def(number), whole);
        let mut values = vec![self.closure(start, number, defaults)];
        for Given { at, how, is_argument } in given {
            let value = self.piece(at, |this| if is_argument { this.argument_alone() } else { this.operators(OR) })?;
            values.push(value);
            let by = match how {
                Early::Iter => Builtin::Begin,
                Early::All => Builtin::List,
                Early::Value | Early::Nothing => continue,
            };
            let begun = self.call_with(Sym::of(by), &[value], at.lo);
            self.tree.expr_spans[begun.index()] = at;
            *values.last_mut().expect("it was just added") = begun;
        }
        let start = self.tree.args.len() as u32;
        self.tree.args.extend(values.iter().map(|&value| Arg { name: None, value }));
        let call = self.add(Expr::Apply(List { start, len: values.len() as u32 }), whole.lo);
        self.tree.expr_spans[call.index()] = whole;
        Ok(call)
    }

    /// An argument, which can be a generator expression without parentheses.
    fn argument_alone(&mut self) -> Result<ExprId> {
        if let Some(kept) = self.kept_generator()? {
            return Ok(kept);
        }
        let (lo, start) = (self.tok.lo, self.mark());
        let value = self.expression()?;
        match self.tok.kind {
            Kind::For | Kind::Async => self.comprehension(lo, start, value, Gives::Each(Way::Generator)),
            _ => Ok(value),
        }
    }

    /// The loops of a generator expression as statements, with the item inside of the last one.
    fn round(&mut self, rounds: &[Round], item: Span, is_dict: bool) -> Result<()> {
        let [Round { target, items, tests }, more @ ..] = rounds else {
            let id = self.open();
            let value = self.piece(item, |this| {
                let first = this.spread_or(Kind::Star, true)?;
                if !is_dict {
                    return Ok(first);
                }
                this.expect(Kind::Colon)?;
                let from = this.items.len();
                let second = this.expression()?;
                this.items.extend([first, second]);
                let pair = finish(from, &mut this.items, &mut this.tree.items);
                Ok(this.add(Expr::Tuple(pair), item.lo))
            })?;
            match self.tree[value] {
                Expr::Spread(items) => self.give_each(id, items, item),
                _ => self.close_at(id, StmtKind::Yield(value), item),
            }
            return Ok(());
        };
        let id = self.open();
        let (name, parts) = self.piece(*target, Self::loop_target)?;
        let items_at = *items;
        let items = self.piece(items_at, |this| match this.given_here() {
            Some(given) => Ok(given),
            None => this.operators(OR),
        })?;
        if !parts.is_empty() {
            self.last = target.hi;
            let whole = self.add(Expr::Name(name.sym), name.at);
            self.take_apart(parts, whole);
        }
        let mut open = vec![];
        for &at in tests {
            let id = self.open();
            open.push((id, self.piece(at, |this| this.operators(OR))?, at));
        }
        self.round(more, item, is_dict)?;
        for (id, test, at) in open.into_iter().rev() {
            self.close_at(id, StmtKind::If { test, other: self.next_stmt() }, at);
        }
        let other = self.next_stmt();
        self.close_at(id, StmtKind::For { target: name, items, other }, Span::new(target.lo, items_at.hi));
        Ok(())
    }

    /// Finishes a statement as `yield from items`: a loop that gives each item on.
    pub(super) fn give_each(&mut self, id: StmtId, items: ExprId, at: Span) {
        let target = Name { sym: self.tree.symbols.fresh("item"), at: at.lo };
        let inner = self.open();
        let value = self.add(Expr::Name(target.sym), at.lo);
        self.tree.expr_spans[value.index()] = at;
        self.close_at(inner, StmtKind::Yield(value), at);
        let other = self.next_stmt();
        self.close_at(id, StmtKind::For { target, items, other }, at);
    }
}

impl Rounds {
    fn find(words: &Words) -> Option<Rounds> {
        let mut at = words.all.iter().position(|word| word.kind == Kind::For)?;
        let is_colon = |index: usize| words.all[index].kind == Kind::Colon;
        let is_lambda = |index: usize| words.all[index].kind == Kind::Lambda;
        // Each `lambda` has one of its own.
        let is_dict =
            (0..at).filter(|&index| is_colon(index)).count() > (0..at).filter(|&index| is_lambda(index)).count();
        let item = words.span(0, at);
        let end = words.all.len();
        let mut all = vec![];
        while at < end {
            let find = |from: usize, kinds: &[Kind]| {
                let found = words.all[from..].iter().position(|word| kinds.contains(&word.kind));
                found.map_or(end, |found| from + found)
            };
            let items = find(at, &[Kind::In]);
            let mut next = find(items, &[Kind::If, Kind::For]);
            let (target, items) = (words.span(at + 1, items), words.span(items + 1, next));
            let mut round = Round { target, items, tests: vec![] };
            while next < end && words.all[next].kind == Kind::If {
                let from = next + 1;
                next = find(from, &[Kind::If, Kind::For]);
                round.tests.push(words.span(from, next));
            }
            all.push(round);
            at = next;
        }
        Some(Rounds { item, is_dict, all })
    }
}

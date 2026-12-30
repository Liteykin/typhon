//! `match`, as the chain of tests that it stands for.
//!
//! Each `case` becomes an `if` whose test has all parts of the pattern with `and` between them.
//! What a part looks into gets a variable that nobody can name. The names in the pattern are set
//! at the end of the test, as in Python, where they come after everything else fits.

use super::*;
use crate::lexer::Parts;

/// What a part of a pattern looks at.
#[derive(Clone, Copy)]
enum Place {
    Whole(Sym),
    Attribute(Sym, Sym),
    /// Counted from the end if it is negative.
    Item(Sym, i16),
    /// All items but these many at the start and at the end.
    Others(Sym, u16, u16),
    /// The value of a key that is written out.
    Key(Sym, Expr),
    /// All entries but those with a key from here to there in [`Subject::keys`].
    Without(Sym, u16, u16),
}

/// The value after `match`.
struct Subject {
    name: Name,
    /// Where this looks at a variable of the program, and not at a copy.
    reads: Vec<ExprId>,
    /// The keys of patterns with `**rest`.
    keys: Vec<Expr>,
}

/// What a pattern asks for.
#[derive(Default)]
struct Pattern {
    tests: Vec<ExprId>,
    /// The names that it sets, in order.
    takes: Vec<(Name, Place)>,
}

/// An attribute of a class that is only known by its position in `__match_args__`.
pub(super) struct ByPlace {
    /// Stands for its name until all classes are known.
    name: Sym,
    class: Name,
    index: usize,
    span: Span,
    /// The expressions that can use it.
    exprs: std::ops::Range<usize>,
}

impl<'a> Parser<'a> {
    /// Whether the line that starts here is `match value:` with a `case` below it. The word
    /// isn't reserved.
    pub(super) fn is_match(&self) -> bool {
        let is_value = matches!(
            self.ahead.kind,
            Kind::Name | Kind::Int | Kind::Float | Kind::Str | Kind::Bytes | Kind::Format | Kind::Template
        );
        self.tok.sym == Sym::MATCH && (is_value || self.lexer.has_cases(self.tok.hi))
    }

    pub(super) fn match_statement(&mut self) -> Result<()> {
        let first = self.open();
        let lo = self.advance().hi;
        let value = self.list_of(true)?;
        let text = self.lexer.snippet(Span::new(lo, self.last)).trim();
        let hidden = Name { sym: self.tree.symbols.fresh(text), at: self.tree.span(value).lo };
        let known = match self.tree[value] {
            Expr::Name(sym) => Some(Name { sym, at: hidden.at }),
            _ => None,
        };
        self.close(first, StmtKind::Expr(value));
        if !self.eat(Kind::Colon) || !self.eat(Kind::Newline) {
            return self.unexpected("`:` and a new line with a `case`");
        }
        if !self.eat(Kind::Indent) {
            return self.unexpected("an indented `case`");
        }
        let mut subject = Subject { name: known.unwrap_or(hidden), reads: vec![], keys: vec![] };
        let is_copy = self.cases(&mut subject)?;
        if known.is_none() || is_copy {
            self.tree.stmts[first.0 as usize].kind = StmtKind::Assign { target: hidden, value };
            for read in subject.reads {
                self.tree.exprs[read.index()] = Expr::Name(hidden.sym);
            }
        }
        if self.is(Kind::Dedent) {
            let last = self.last;
            self.advance();
            self.last = last;
        }
        Ok(())
    }

    /// Returns whether the variable that they look at can change on the way.
    fn cases(&mut self, subject: &mut Subject) -> Result<bool> {
        if !(self.is(Kind::Name) && self.lexer.text(self.tok) == "case") {
            return self.unexpected("a `case`");
        }
        let (id, named, by_place) = (self.open(), self.tree.named.len(), self.by_place.len());
        let start = self.advance().lo;
        let mut pattern = Pattern::default();
        let lo = self.tok.lo;
        self.open_pattern(subject, &mut pattern)?;
        let span = Span::new(lo, self.last);
        if let Some(twice) = (1..pattern.takes.len()).find(|&i| {
            let name = pattern.takes[i].0.sym;
            pattern.takes[..i].iter().any(|take| take.0.sym == name)
        }) {
            let name = pattern.takes[twice].0;
            let title = format!("this pattern sets `{}` twice", self.tree.name(name));
            return fail(title, self.tree.name_span(name), "");
        }
        if pattern.tests.is_empty() && !self.is(Kind::If) {
            // It always fits, so there is nothing to test.
            let takes = std::mem::take(&mut pattern.takes);
            for (index, &(target, place)) in takes.iter().enumerate() {
                let set = if index == 0 { id } else { self.open() };
                let value = self.look(place, self.tree.name_span(target), subject);
                self.close(set, StmtKind::Assign { target, value });
                self.tree.stmt_spans[set.0 as usize] = self.tree.name_span(target);
            }
            if takes.is_empty() {
                self.close(id, StmtKind::Pass);
            }
            self.block("case")?;
            if !self.is(Kind::Dedent) && !self.is(Kind::End) {
                let problem = Diagnostic::new("E0102", "this `case` is never reached", self.span(), "");
                return Err(Box::new(problem.also(span, "this one always fits, so it has to be the last")));
            }
            return Ok(takes.len() > 1 && takes.iter().any(|take| take.0.sym == subject.name.sym));
        }
        for (target, place) in std::mem::take(&mut pattern.takes) {
            self.take(target, place, subject, &mut pattern);
        }
        let mut can_change =
            self.tree.named[named..].iter().any(|&set| self.tree.named_by(set).0.sym == subject.name.sym);
        if self.eat(Kind::If) {
            let from = self.tree.exprs.len();
            let test = self.named_expression()?;
            pattern.tests.push(test);
            // A function could set a variable of the module before the next `case` looks at it.
            can_change |= !self.in_function
                && self.tree.exprs[from..]
                    .iter()
                    .any(|expr| matches!(expr, Expr::Call { .. } | Expr::Method { .. } | Expr::Apply(_)));
            can_change |= self.tree.named[named..].iter().any(|&set| self.tree.named_by(set).0.sym == subject.name.sym);
        }
        let test = self.all_of(&pattern.tests, start);
        let end = self.tree.exprs.len();
        self.by_place[by_place..].iter_mut().for_each(|part| part.exprs.end = end);
        self.block("case")?;
        let other = self.next_stmt();
        if self.is(Kind::Name) {
            self.deeper()?;
            can_change |= self.cases(subject)?;
            self.depth -= 1;
        }
        self.close(id, StmtKind::If { test, other });
        Ok(can_change)
    }

    /// `a and b and c`
    fn all_of(&mut self, tests: &[ExprId], lo: u32) -> ExprId {
        self.chain(tests, true, lo)
    }

    /// The same, or with `or` between them.
    fn chain(&mut self, tests: &[ExprId], is_and: bool, lo: u32) -> ExprId {
        let [first @ .., last] = tests else { unreachable!("there is always a test") };
        if first.is_empty() {
            return *last;
        }
        for &test in first {
            self.guard((ExprId::new(test.index() + 1), *last), test, is_and);
        }
        let start = self.tree.items.len() as u32;
        self.tree.items.extend_from_slice(tests);
        let list = List { start, len: tests.len() as u32 };
        self.add(if is_and { Expr::And(list) } else { Expr::Or(list) }, lo)
    }

    /// What is in a place, as an expression.
    fn look(&mut self, place: Place, span: Span, subject: &mut Subject) -> ExprId {
        let add = |parser: &mut Parser<'a>, expr| {
            let id = parser.add(expr, span.lo);
            parser.tree.expr_spans[id.index()] = span;
            id
        };
        let whole = match place {
            Place::Whole(sym) | Place::Attribute(sym, _) | Place::Item(sym, _) => sym,
            Place::Others(sym, ..) | Place::Key(sym, _) | Place::Without(sym, ..) => sym,
        };
        let of = add(self, Expr::Name(whole));
        if whole == subject.name.sym {
            subject.reads.push(of);
        }
        match place {
            Place::Whole(_) => of,
            Place::Attribute(_, name) => add(self, Expr::Attribute { object: of, name }),
            Place::Others(_, before, after) => add(self, Expr::OtherParts { of, before, after }),
            Place::Item(_, index) => {
                let mut number = add(self, Expr::Int(index.unsigned_abs().into()));
                if index < 0 {
                    number = add(self, Expr::Unary(UnaryOp::Neg, number));
                }
                add(self, Expr::Item { object: of, index: number })
            }
            Place::Key(_, key) => {
                let index = add(self, key);
                add(self, Expr::Item { object: of, index })
            }
            Place::Without(_, from, to) => {
                let keys: Vec<ExprId> =
                    subject.keys[from.into()..to.into()].iter().map(|&key| add(self, key)).collect();
                let start = self.tree.items.len() as u32;
                self.tree.items.extend_from_slice(&keys);
                let keys = add(self, Expr::List(List { start, len: keys.len() as u32 }));
                let start = self.tree.args.len() as u32;
                self.tree.args.extend([of, keys].map(|value| Arg { name: None, value }));
                let callee = self.of_library(Source::FUNCTIONS, "_without");
                add(self, Expr::Call { callee, args: List { start, len: 2 } })
            }
        }
    }

    /// Sets a variable. That is a part of the test that always holds.
    fn take(&mut self, target: Name, place: Place, subject: &mut Subject, pattern: &mut Pattern) {
        // Names that nobody can write aren't there in the text.
        let span = self.tree.name_span(target);
        let is_written = self.lexer.snippet(span) == self.tree.name(target);
        let span = if is_written { span } else { Span::new(target.at, target.at + 1) };
        let value = self.look(place, span, subject);
        let id = self.add(Expr::Take { target, value }, target.at);
        self.tree.expr_spans[id.index()] = span;
        self.tree.named.push(id);
        let around = self.open();
        self.close(around, StmtKind::Named { target, value });
        self.tree.stmt_spans[around.0 as usize] = span;
        pattern.tests.push(id);
    }

    /// Gives something that has to be looked at more than once a variable.
    fn held(&mut self, place: Place, subject: &mut Subject, pattern: &mut Pattern) -> Sym {
        if let Place::Whole(sym) = place {
            return sym;
        }
        let sym = self.tree.symbols.fresh(match place {
            Place::Attribute(_, name) => self.tree.symbols.name(name),
            _ => "item",
        });
        self.take(Name { sym, at: self.tok.lo }, place, subject, pattern);
        sym
    }

    /// A pattern where a comma makes a sequence.
    fn open_pattern(&mut self, subject: &mut Subject, pattern: &mut Pattern) -> Result<()> {
        let whole = Place::Whole(subject.name.sym);
        let parts = self.lexer.parts(self.tok.lo);
        if !parts.has_comma {
            return self.pattern(whole, subject, pattern);
        }
        self.sequence(whole, parts, subject, pattern)
    }

    /// The items of a sequence, without its brackets.
    fn sequence(
        &mut self,
        place: Place,
        Parts { count, star, .. }: Parts,
        subject: &mut Subject,
        pattern: &mut Pattern,
    ) -> Result<()> {
        let lo = self.tok.lo;
        let Ok(count) = u8::try_from(count) else {
            return unsupported("a pattern with so many parts is", self.span());
        };
        let of = self.held(place, subject, pattern);
        let value = self.look(Place::Whole(of), self.span(), subject);
        let parts = i16::from(count) - star as i16;
        let how = if star { Fit::AtLeast } else { Fit::Exactly };
        let test = self.add(Expr::Fits { value, how, parts: parts as u16 }, lo);
        pattern.tests.push(test);
        let mut rest = None;
        for index in 0..i16::from(count) {
            if self.is(Kind::Star) {
                if let Some(first) = rest {
                    let problem = Diagnostic::new("E0102", "only one name can get the rest", self.span(), "");
                    return Err(Box::new(problem.also(first, "this one gets it")));
                }
                rest = Some(self.span());
                self.advance();
                if self.lexer.text(self.tok) == "_" {
                    self.advance();
                } else {
                    let name = self.new_variable("a name for the rest")?;
                    pattern.takes.push((name, Place::Others(of, index as u16, (parts - index) as u16)));
                }
            } else {
                let index = if rest.is_some() { index - i16::from(count) } else { index };
                self.pattern(Place::Item(of, index), subject, pattern)?;
            }
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        let last = self.last;
        self.tree.expr_spans[test.index()] = Span::new(lo, last);
        Ok(())
    }

    /// One pattern, or several with `|` between them, and maybe a name for what fits.
    fn pattern(&mut self, place: Place, subject: &mut Subject, pattern: &mut Pattern) -> Result<()> {
        self.deeper()?;
        let (lo, tests, takes) = (self.tok.lo, pattern.tests.len(), pattern.takes.len());
        self.closed_pattern(place, subject, pattern)?;
        if self.is(Kind::Bar) {
            // Each alternative is a test of its own. The names that all of them set get their
            // value in one place at the end.
            let mut alternatives = vec![];
            let mut names: Vec<(Name, Name)> = vec![];
            loop {
                let mut own = Pattern { tests: pattern.tests.split_off(tests), takes: pattern.takes.split_off(takes) };
                let span = Span::new(lo, self.last);
                if own.tests.is_empty() {
                    let problem =
                        Diagnostic::new("E0102", "what comes after this `|` is never reached", self.span(), "");
                    return Err(Box::new(problem.also(span, "this always fits")));
                }
                let found = std::mem::take(&mut own.takes);
                let is_first = alternatives.is_empty();
                if is_first {
                    for &(name, _) in &found {
                        let sym = self.tree.symbols.fresh(self.tree.name(name));
                        self.tree.either.push(sym);
                        names.push((name, Name { sym, at: name.at }));
                    }
                }
                let is_known = |name: &Name| names.iter().any(|(known, _)| known.sym == name.sym);
                if found.len() != names.len() || !found.iter().all(|(name, _)| is_known(name)) {
                    return fail("all sides of a `|` have to set the same names", span, "");
                }
                for (name, place) in found {
                    let target = names.iter().find(|(known, _)| known.sym == name.sym).expect("it was looked for").1;
                    self.take(Name { at: name.at, ..target }, place, subject, &mut own);
                }
                alternatives.push(self.all_of(&own.tests, lo));
                if !self.eat(Kind::Bar) {
                    break;
                }
                self.closed_pattern(place, subject, pattern)?;
                if pattern.tests.len() == tests && !self.is(Kind::Bar) {
                    // The last one can fit always. Then there is nothing to choose.
                    let names_too = !names.is_empty() || pattern.takes.len() > takes;
                    if names_too {
                        return unsupported("a name as one side of a `|` is", Span::new(lo, self.last));
                    }
                    alternatives.push(self.add(Expr::Bool(true), lo));
                    break;
                }
            }
            let test = self.chain(&alternatives, false, lo);
            pattern.tests.push(test);
            pattern.takes.extend(names.into_iter().map(|(name, hidden)| (name, Place::Whole(hidden.sym))));
        }
        if self.eat(Kind::As) {
            let name = self.new_variable("a name")?;
            if self.tree.name(name) == "_" {
                return fail("`_` isn't a name in a pattern", self.tree.name_span(name), "");
            }
            pattern.takes.push((name, place));
        }
        self.depth -= 1;
        Ok(())
    }

    fn closed_pattern(&mut self, place: Place, subject: &mut Subject, pattern: &mut Pattern) -> Result<()> {
        let start = self.tok;
        match start.kind {
            Kind::Name if !matches!(self.ahead.kind, Kind::Dot | Kind::OpenParen) => {
                if self.lexer.text(start) == "_" {
                    self.advance();
                    return Ok(());
                }
                let name = self.new_variable("a name")?;
                pattern.takes.push((name, place));
                Ok(())
            }
            Kind::Name => self.class_or_value(place, subject, pattern),
            Kind::NoneValue | Kind::True | Kind::False => {
                let left = self.look(place, self.span(), subject);
                self.advance();
                let right = match start.kind {
                    Kind::NoneValue => Expr::NoneValue,
                    kind => Expr::Bool(kind == Kind::True),
                };
                let right = self.add(right, start.lo);
                pattern.tests.push(self.add(Expr::Compare(CompareOp::Is, left, right), start.lo));
                Ok(())
            }
            Kind::Int | Kind::Float | Kind::Str | Kind::Bytes | Kind::Minus => {
                let left = self.look(place, self.span(), subject);
                let right = self.number_in_pattern()?;
                pattern.tests.push(self.add(Expr::Compare(CompareOp::Eq, left, right), start.lo));
                Ok(())
            }
            Kind::OpenBracket | Kind::OpenParen => {
                let parts = self.lexer.parts(start.hi);
                self.advance();
                let close = if start.kind == Kind::OpenParen { Kind::CloseParen } else { Kind::CloseBracket };
                if start.kind == Kind::OpenParen && !parts.has_comma && parts.count == 1 {
                    // Only parentheses around one pattern.
                    self.pattern(place, subject, pattern)?;
                } else {
                    self.sequence(place, parts, subject, pattern)?;
                }
                self.expect(close)?;
                Ok(())
            }
            Kind::OpenBrace => self.mapping(place, subject, pattern),
            Kind::Star => fail("`*` only works between the brackets of a sequence", self.span(), ""),
            Kind::Format => fail("an f-string can't be a pattern", self.span(), ""),
            Kind::Template => fail("a t-string can't be a pattern", self.span(), ""),
            _ => self.unexpected("a pattern"),
        }
    }

    /// `{"key": pattern}`
    fn mapping(&mut self, place: Place, subject: &mut Subject, pattern: &mut Pattern) -> Result<()> {
        let lo = self.tok.lo;
        let of = self.held(place, subject, pattern);
        let value = self.look(Place::Whole(of), self.span(), subject);
        let test = self.add(Expr::Fits { value, how: Fit::Mapping, parts: 0 }, lo);
        pattern.tests.push(test);
        self.advance();
        let keys = subject.keys.len();
        let mut own = vec![];
        while !self.is(Kind::CloseBrace) {
            if self.eat(Kind::StarStar) {
                let name = self.new_variable("a name for the rest")?;
                if self.tree.name(name) == "_" {
                    return fail("`**_` isn't allowed, and every other key fits anyway", self.tree.name_span(name), "");
                }
                subject.keys.append(&mut own);
                pattern.takes.push((name, Place::Without(of, keys as u16, subject.keys.len() as u16)));
                self.eat(Kind::Comma);
                if !self.is(Kind::CloseBrace) {
                    return fail("`**` has to be the last thing between these braces", self.tree.name_span(name), "");
                }
                break;
            }
            if !matches!(self.tok.kind, Kind::Int | Kind::Str | Kind::Float | Kind::Minus) {
                return unsupported("a key that isn't written out here is", self.span());
            }
            let start = self.span();
            let key = self.unary()?;
            let copy = self.tree[key];
            if matches!(copy, Expr::Unary(..)) {
                return unsupported("a negative key in a pattern is", start);
            }
            let object = self.look(Place::Whole(of), start, subject);
            pattern.tests.push(self.add(Expr::Compare(CompareOp::In, key, object), start.lo));
            self.expect(Kind::Colon)?;
            own.push(copy);
            self.pattern(Place::Key(of, copy), subject, pattern)?;
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseBrace)?;
        self.tree.expr_spans[test.index()].hi = self.last;
        Ok(())
    }

    /// `Class(...)`, or a value with a dot in its name.
    fn class_or_value(&mut self, place: Place, subject: &mut Subject, pattern: &mut Pattern) -> Result<()> {
        let start = self.tok;
        if start.sym.is_exception() {
            self.need_prelude()?;
        }
        let mut place = place;
        if self.lexer.is_called(start.hi) {
            place = Place::Whole(self.held(place, subject, pattern));
        }
        let left = self.look(place, self.span(), subject);
        self.advance();
        let found = self.of_module(start)?;
        let sym = if found.hi == start.hi { self.meaning(start.sym) } else { found.sym };
        let sym = self.asked_enum(self.helper(sym))?.unwrap_or(sym);
        let mut right = self.add(Expr::Name(sym), start.lo);
        while self.eat(Kind::Dot) {
            let name = self.name("the name of an attribute")?.sym;
            right = self.add(Expr::Attribute { object: right, name }, start.lo);
        }
        if !self.is(Kind::OpenParen) {
            pattern.tests.push(self.add(Expr::Compare(CompareOp::Eq, left, right), start.lo));
            return Ok(());
        }
        if self.name_tested(right)? {
            return unsupported("a pattern with a class that `None` belongs to is", self.tree.span(right));
        }
        let Expr::Name(class) = self.tree[right] else {
            return unsupported("a class inside of something else is", self.tree.span(right));
        };
        let class = Name { sym: class, at: start.lo };
        let first = self.tree.args.len() as u32;
        self.tree.args.extend([left, right].map(|value| Arg { name: None, value }));
        let args = List { start: first, len: 2 };
        pattern.tests.push(self.add(Expr::Call { callee: Sym::of(Builtin::IsInstance), args }, start.lo));
        self.advance();
        let Place::Whole(of) = place else { unreachable!("it has a name by now") };
        let (mut index, mut by_name) = (0, false);
        while !self.is(Kind::CloseParen) {
            if self.is(Kind::Name) && self.ahead.kind == Kind::Assign {
                let name = self.name("the name of an attribute")?.sym;
                self.advance();
                by_name = true;
                self.pattern(Place::Attribute(of, name), subject, pattern)?;
            } else {
                if by_name {
                    return fail("a pattern without a name can't follow one with a name", self.span(), "");
                }
                let is_itself = class.sym.builtin().is_some();
                if is_itself && index > 0 {
                    let title = format!("`{}` has only one part here", self.tree.name(class));
                    return fail(title, self.span(), "");
                }
                let (span, from) = (self.span(), self.tree.exprs.len());
                let name = self.tree.symbols.fresh("__match_args__");
                let inner = if is_itself { Place::Whole(of) } else { Place::Attribute(of, name) };
                self.pattern(inner, subject, pattern)?;
                if !is_itself {
                    self.by_place.push(ByPlace { name, class, index, span, exprs: from..0 });
                }
                index += 1;
            }
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseParen)?;
        Ok(())
    }

    /// Finds the names of all attributes that patterns only know by their position.
    pub(super) fn match_args(&mut self) -> Result<()> {
        for ByPlace { name, class, index, span, exprs } in std::mem::take(&mut self.by_place) {
            let names = self.match_args_of(class)?;
            let Some(&found) = names.get(index) else {
                let text = self.tree.name(class);
                let title = match names.len() {
                    0 => format!("`{text}` doesn't say which attribute this is"),
                    1 => format!("`{text}` has only one attribute without a name in a pattern"),
                    count => format!("`{text}` has only {count} attributes without a name in a pattern"),
                };
                let problem = Diagnostic::new("E0102", title, span, "");
                return Err(Box::new(problem.help("write `name=` before it")));
            };
            for expr in &mut self.tree.exprs[exprs] {
                match expr {
                    Expr::Attribute { name: used, .. } if *used == name => *used = found,
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// The names in the `__match_args__` of a class. A data class has its attributes there.
    fn match_args_of(&mut self, class: Name) -> Result<Vec<Sym>> {
        let Some(found) = self.tree.classes.iter().position(|c| c.name.sym == class.sym) else {
            return unsupported("a class that isn't known here is", self.tree.name_span(class));
        };
        for one in Bases::line(&self.tree, found as u32) {
            if let Some(names) = self.own_match_args(one)? {
                return Ok(names);
            }
            if self.tree.classes[one as usize].data.is_some() {
                let given = self.attributes_of(one).into_iter().map(|field| field.param);
                return Ok(given
                    .filter(|param| param.given == Given::ByPlaceOrName)
                    .map(|param| param.name.sym)
                    .collect());
            }
        }
        Ok(vec![])
    }

    /// The same for one that the class itself says.
    fn own_match_args(&mut self, class: u32) -> Result<Option<Vec<Sym>>> {
        let tree = &self.tree;
        for shared in &tree.shared[tree.classes[class as usize].shared.range()] {
            if tree.name(shared.name) != "__match_args__" {
                continue;
            }
            let mut names = vec![];
            if let Expr::Tuple(items) = tree[shared.value] {
                names.extend(tree.items[items.range()].iter().map_while(|&item| match tree[item] {
                    Expr::Str(text) => match tree.texts[text as usize] {
                        Cow::Borrowed(name) => Some(name),
                        Cow::Owned(_) => None,
                    },
                    _ => None,
                }));
                if names.len() == items.len as usize {
                    return Ok(Some(names.into_iter().map(|name| self.tree.symbols.known(name)).collect()));
                }
            }
            return unsupported("a `__match_args__` that isn't a tuple of names is", tree.name_span(shared.name));
        }
        Ok(None)
    }
}

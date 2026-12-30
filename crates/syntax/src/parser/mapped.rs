//! `map`, `filter` and the `key` of `sorted` call a function for each of some items, and
//! `dict.fromkeys` has the same value for each. They become the same loops as comprehensions, so
//! nothing after the parser has to know them.

use super::*;
use crate::bases::Bases;

/// What is called for each item.
struct Called {
    whole: Expr,
    /// The object of a method, or a value with a function that is computed here.
    first: Option<ExprId>,
    is_method: bool,
    span: Span,
}

impl<'a> Parser<'a> {
    /// `map(f, items)` is `(f(x) for x in items)`, and `filter(f, items)` is
    /// `(x for x in items if f(x))`.
    pub(super) fn mapped(&mut self, name: Token) -> Result<ExprId> {
        let (lo, start) = (name.lo, self.mark());
        self.advance();
        if self.is(Kind::CloseParen) {
            return fail(format!("`{}` needs a function and what to go over", self.lexer.text(name)), self.span(), "");
        }
        let is_filter = self.lexer.text(name) == "filter";
        if self.is_short_lambda() {
            self.advance();
            let mut names = vec![];
            while !self.eat(Kind::Colon) {
                let name = self.variable("the name of a parameter")?;
                names.push((Target::Name(name), self.tree.name_span(name)));
                if !self.is(Kind::Colon) {
                    self.expect(Kind::Comma)?;
                }
            }
            let (value, middle) = (self.lambda_value()?, self.tree.exprs.len());
            let target = match names[..] {
                [(Target::Name(target), _)] => target,
                _ => self.fresh(lo),
            };
            let (each, count) = self.items_of_map(target, is_filter)?;
            if count != names.len() {
                let title = format!("this `lambda` takes {}, but gets {count}", plural(names.len(), "argument"));
                let span = Span::new(names[0].1.lo, names[names.len() - 1].1.hi);
                return Err(Box::new(Diagnostic::new("E0304", title, span, "")));
            }
            if count > 1 {
                self.bind(names, each);
            }
            let to = self.turn(start, middle);
            return Ok(self.each_of_map(Way::Lambda, to(each), to(value), is_filter.then_some(target), lo));
        }
        // `filter(None, items)` keeps what counts as true.
        let is_plain = is_filter && self.is(Kind::NoneValue) && self.ahead.kind == Kind::Comma;
        let called = if is_plain { None } else { Some(self.called()?) };
        if let Some(Called { whole: Expr::Name(function), span, .. }) = called {
            self.kept.push((function, span));
        }
        if is_plain {
            self.advance();
        }
        let target = self.fresh(lo);
        let (each, count) = self.items_of_map(target, is_filter)?;
        let mut values = vec![target];
        if count > 1 {
            values = (0..count).map(|_| self.fresh(lo)).collect();
            let names = values.iter().map(|&name| (Target::Name(name), self.tree.span(each))).collect();
            self.bind(names, each);
        }
        let Expr::Each { items, .. } = self.tree[each] else { unreachable!("just made") };
        let mut spans = vec![self.tree.span(items)];
        if let (Expr::Call { args, .. }, true) = (self.tree[items], count > 1) {
            spans = self.tree.args[args.range()].iter().map(|arg| self.tree.span(arg.value)).collect();
        }
        let values: Vec<ExprId> = values.iter().zip(spans).map(|(&name, span)| self.each_item(name, span)).collect();
        let value = called.map_or(values[0], |called| self.apply(&called, &values));
        Ok(self.each_of_map(Way::Calls, each, value, is_filter.then_some(target), lo))
    }

    /// The rest of the arguments: what to go over, which can be several at once for `map`.
    fn items_of_map(&mut self, target: Name, is_filter: bool) -> Result<(ExprId, usize)> {
        let (from, lo) = (self.args.len(), self.tok.lo);
        while self.eat(Kind::Comma) && !self.is(Kind::CloseParen) {
            if self.is(Kind::Star) || self.ahead.kind == Kind::Assign {
                return unsupported("this argument of `map` is", self.span());
            }
            let value = self.expression()?;
            self.args.push(Arg { name: None, value });
        }
        self.expect(Kind::CloseParen)?;
        let count = self.args.len() - from;
        if count == 0 || is_filter && count > 1 {
            let title = if is_filter { "`filter` takes 2 arguments" } else { "`map` needs something to go over" };
            return fail(title, Span::new(lo, self.last), "");
        }
        let mut items = self.args[from].value;
        if count > 1 {
            let args = finish(from, &mut self.args, &mut self.tree.args);
            items = self.add(Expr::Call { callee: Sym::of(Builtin::Zip), args }, lo);
        }
        self.args.truncate(from);
        Ok((self.add(Expr::Each { target, items }, target.at), count))
    }

    /// The whole loop. With a `kept` name, it gives the items for which `value` is true.
    fn each_of_map(&mut self, way: Way, each: ExprId, value: ExprId, kept: Option<Name>, lo: u32) -> ExprId {
        let (mut item, mut test) = (value, None);
        if let Some(kept) = kept {
            (item, test) = (self.add(Expr::Name(kept.sym), lo), Some(value));
            self.guard((item, item), value, true);
        }
        self.add(Expr::Comprehension { gives: Gives::Each(way), each, test, item }, lo)
    }

    /// `dict.fromkeys(keys, value)` is `{key: value for key in keys}` for a constant. Any other value
    /// is only computed once, so a function of the library puts it next to each key. The lexer is at
    /// the `.`.
    pub(super) fn dict_from_keys(&mut self, dict: Token) -> Result<ExprId> {
        let lo = dict.lo;
        self.advance();
        let name = self.advance();
        if !self.is(Kind::OpenParen) {
            return unsupported("`dict.fromkeys` without a call is", Span::new(lo, name.hi));
        }
        let args = self.arguments(None, None)?;
        let spread = |arg: &&Arg| matches!(self.tree[arg.value], Expr::Spread(_));
        if let Some(arg) = self.tree.args[args.range()].iter().find(spread) {
            return unsupported("unpacking the arguments of `dict.fromkeys` is", self.tree.span(arg.value));
        }
        let (keys, value) = match self.tree.args[args.range()] {
            [Arg { name: None, value: keys }] => (keys, None),
            [Arg { name: None, value: keys }, Arg { name: None, value }] => (keys, Some(value)),
            _ => {
                let title = "`dict.fromkeys` takes the keys, and a value without a name";
                return Err(Box::new(Diagnostic::new("E0205", title, Span::new(lo, self.last), "")));
            }
        };
        let value = value.unwrap_or_else(|| self.add(Expr::NoneValue, self.last));
        let (span, from) = (self.tree.span(keys), self.items.len());
        let each = if self.is_constant(value) {
            // The value comes after what it goes over.
            let start = Start { exprs: self.tree.first_of(value), ..self.mark() };
            let (middle, target) = (self.tree.exprs.len(), self.fresh(lo));
            let each = self.add(Expr::Each { target, items: keys }, lo);
            let key = self.each_item(target, span);
            let to = self.turn(start, middle);
            self.items.extend([to(key), to(value)]);
            to(each)
        } else {
            let callee = self.of_library(Source::FUNCTIONS, "_dict_fromkeys");
            let items = self.call_with(callee, &[keys, value], lo);
            let target = self.fresh(lo);
            let each = self.add(Expr::Each { target, items }, lo);
            let pair = [(self.fresh(lo), span), (self.fresh(lo), self.tree.span(value))];
            self.bind(pair.map(|(name, span)| (Target::Name(name), span)).into(), each);
            let pair = pair.map(|(name, span)| self.each_item(name, span));
            self.items.extend(pair);
            each
        };
        let pair = finish(from, &mut self.items, &mut self.tree.items);
        let item = self.add(Expr::Tuple(pair), lo);
        Ok(self.add(Expr::Comprehension { gives: Gives::Dict, each, test: None, item }, lo))
    }

    /// Whether `name.fromkeys` makes the same as `name(dict.fromkeys(...))`, for a class below `dict`
    /// or an `OrderedDict`.
    pub(super) fn is_made_from_keys(&self, name: Sym) -> bool {
        let base = self.library_base(name, &["__init__", "fromkeys"]);
        base.is_some_and(|base| ["OrderedDict", "_OrderedDict", "_dict"].contains(&base))
    }

    /// The first class of the library that a class has above it, if nothing between them has a
    /// method with one of these names.
    fn library_base(&self, name: Sym, others: &[&str]) -> Option<&str> {
        let tree = &self.tree;
        let class = tree.classes.iter().position(|class| class.name.sym == name)?;
        let line = Bases::line(tree, class as u32);
        let is_library = |&class: &u32| Source::is_library(tree.classes[class as usize].file as usize);
        let (above, own): (Vec<u32>, Vec<u32>) = line.into_iter().partition(is_library);
        let has_other = |class: &u32| {
            let (from, to) = tree.classes[*class as usize].methods;
            let mut names = tree.functions[from as usize..to as usize].iter().filter(|f| f.class == Some(*class));
            names.any(|f| others.contains(&tree.name(f.name)))
        };
        let base = tree.classes[*above.first()? as usize].name;
        (!own.iter().any(has_other)).then(|| tree.name(base))
    }

    /// The built-in type whose method `name.fromhex` or `name.from_bytes` means, for a class below
    /// it. Python gives the class what that returns. The lexer is at the `.`.
    pub(super) fn makes_as_base(&self, name: Sym) -> Option<Builtin> {
        let method = self.lexer.text(self.ahead);
        let of: &[(&str, Builtin)] = match method {
            "fromhex" => &[("_float", Builtin::Float), ("_bytes", Builtin::Bytes), ("_bytearray", Builtin::Bytes)],
            "from_bytes" => &[("_int", Builtin::Int)],
            _ => return None,
        };
        let base = self.library_base(name, &[method])?;
        of.iter().find(|of| of.0 == base).map(|of| of.1)
    }

    /// The value that `builtin.fromhex(...)` has, where a class below stands in the program.
    pub(super) fn made_as_base(&mut self, class: Token, builtin: Builtin) -> Result<ExprId> {
        self.advance();
        let name = self.name("a name")?;
        if !self.is(Kind::OpenParen) {
            let what = format!("`{}` without a call is", self.tree.name(name));
            return unsupported(&what, Span::new(class.lo, self.last));
        }
        let object = self.add(Expr::Name(Sym::of(builtin)), class.lo);
        let args = self.arguments(Some(object), None)?;
        if library::is_in_bytes(self.tree.name(name)) {
            self.library_file(Source::BYTES)?;
        }
        Ok(self.add(Expr::Method { name: name.sym, args }, class.lo))
    }

    fn is_constant(&self, value: ExprId) -> bool {
        match self.tree[value] {
            Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::NoneValue => true,
            Expr::Unary(UnaryOp::Neg, inner) => matches!(self.tree[inner], Expr::Int(_) | Expr::Float(_)),
            _ => false,
        }
    }

    /// `[*row for row in rows]` is `[item for row in rows for item in row]`. This is the inner loop
    /// for the `*row`, which is the last expression, or for a `**table`.
    pub(super) fn each_inside(&mut self, spread: ExprId, items: ExprId, is_dict: bool) -> ExprId {
        let span = self.tree.span(spread);
        let (target, mut each) = (self.fresh(span.lo), spread);
        let item = if is_dict {
            let args = List { start: self.tree.args.len() as u32, len: 1 };
            self.tree.args.push(Arg { name: None, value: items });
            let name = self.tree.symbols.known("items");
            self.tree.exprs[spread.index()] = Expr::Method { name, args };
            each = self.add(Expr::Each { target, items: spread }, span.lo);
            let pair = [self.fresh(span.lo), self.fresh(span.lo)];
            self.bind(pair.map(|name| (Target::Name(name), span)).into(), each);
            let from = self.items.len();
            let pair = pair.map(|name| self.each_item(name, span));
            self.items.extend(pair);
            let pair = finish(from, &mut self.items, &mut self.tree.items);
            self.add(Expr::Tuple(pair), span.lo)
        } else {
            self.tree.exprs[spread.index()] = Expr::Each { target, items };
            self.each_item(target, span)
        };
        self.add(Expr::Comprehension { gives: Gives::Inner, each, test: None, item }, span.lo)
    }

    /// The `key` of `sorted` and others. It is computed for each of `items`.
    pub(super) fn key(&mut self, items: ExprId) -> Result<ExprId> {
        if let Expr::Spread(_) = self.tree[items] {
            return unsupported("`*` next to a `key` is", self.tree.span(items));
        }
        let lo = self.tok.lo;
        let is_lambda = self.is_short_lambda();
        let way = if is_lambda { Way::Lambda } else { Way::Calls };
        let (each, item) = if is_lambda {
            self.advance();
            let target = self.variable("the name of its parameter")?;
            if self.is(Kind::Comma) {
                return fail("a `key` is called with one argument", self.span(), "this is one more parameter");
            }
            self.expect(Kind::Colon)?;
            let each = self.add(Expr::Each { target, items }, target.at);
            (each, self.lambda_value()?)
        } else {
            let target = self.fresh(lo);
            let each = self.add(Expr::Each { target, items }, lo);
            let called = self.called()?;
            let value = self.each_item(target, self.tree.span(items));
            (each, self.apply(&called, &[value]))
        };
        Ok(self.add(Expr::Comprehension { gives: Gives::Each(way), each, test: None, item }, lo))
    }

    /// `map` and `filter` look at their function once, before the loop over them starts.
    /// `kept` are the names of those functions, and `id` is the open statement.
    pub(super) fn stay_as_they_are(&mut self, kept: Vec<(Sym, Span)>, id: StmtId) -> Result<()> {
        for (name, span) in kept {
            let body = &self.tree.stmts[id.0 as usize + 1..];
            if body.iter().any(|stmt| stmt.kind.sets().is_some_and(|(target, _)| target.sym == name)) {
                let what = format!("changing `{}` in the loop that calls it is", self.tree.symbols.name(name));
                return unsupported(&what, span);
            }
        }
        Ok(())
    }

    /// Whether a `lambda` starts here with parameters that are only names.
    fn is_short_lambda(&self) -> bool {
        let start = self.tok.hi as usize;
        let is_name = |c: char| c == '_' || c == ',' || c == ' ' || c.is_alphanumeric();
        let rest = || self.source.padded()[start..].trim_start_matches(is_name);
        self.is(Kind::Lambda) && self.ahead.kind != Kind::Colon && rest().starts_with(':')
    }

    /// Reads a function that is called for each item.
    fn called(&mut self) -> Result<Called> {
        let id = self.expression()?;
        let (whole, span) = (self.tree[id], self.tree.span(id));
        let first = match whole {
            Expr::Name(_) => None,
            Expr::Attribute { object, .. } if self.is_path(object) => Some(object),
            _ => Some(id),
        };
        let is_method = first.is_some_and(|first| first != id);
        if matches!(whole, Expr::Name(_)) || is_method {
            // It is the last expression, and what is called right away isn't a value.
            self.tree.exprs.pop();
            self.tree.expr_spans.pop();
        }
        Ok(Called { whole, first, is_method, span })
    }

    /// Whether this is a name, or attributes of one.
    pub(super) fn is_path(&self, id: ExprId) -> bool {
        match self.tree[id] {
            Expr::Attribute { object, .. } => self.is_path(object),
            whole => matches!(whole, Expr::Name(_) | Expr::Str(_)),
        }
    }

    fn apply(&mut self, called: &Called, values: &[ExprId]) -> ExprId {
        let start = self.tree.args.len() as u32;
        let values = called.first.into_iter().chain(values.iter().copied());
        self.tree.args.extend(values.map(|value| Arg { name: None, value }));
        let args = List { start, len: self.tree.args.len() as u32 - start };
        let call = match called.whole {
            Expr::Name(callee) => Expr::Call { callee, args },
            Expr::Attribute { name, .. } if called.is_method => Expr::Method { name, args },
            _ => Expr::Apply(args),
        };
        let call = self.add(call, called.span.lo);
        self.tree.expr_spans[call.index()] = called.span;
        call
    }

    /// A variable for an item. No program can write such a name.
    pub(super) fn fresh(&mut self, at: u32) -> Name {
        Name { sym: self.tree.symbols.fresh(EACH_ITEM), at }
    }

    /// Reads such a variable. For the user, that is one of the items.
    pub(super) fn each_item(&mut self, name: Name, items: Span) -> ExprId {
        let id = self.add(Expr::Name(name.sym), items.lo);
        self.tree.expr_spans[id.index()] = items;
        id
    }

    /// Whether a name is `map` or `filter`, and Python's own at this point.
    pub(super) fn is_map(&mut self, name: Token) -> bool {
        matches!(self.lexer.text(name), "map" | "filter") && (self.in_library || self.is_pythons(name))
    }

    /// Whether a name that Python has built in still means that at this point.
    pub(super) fn is_pythons(&mut self, name: Token) -> bool {
        if self.here().other_maps.iter().all(|other| other.0 != name.sym) {
            let places = self.other_meanings(name.sym);
            self.here().other_maps.push((name.sym, places));
        }
        let other = self.here().other_maps.iter().find(|other| other.0 == name.sym).expect("it was just added");
        !other.1.iter().any(|span| span.lo <= name.lo && name.lo < span.hi)
    }

    /// Where the program gives a name another meaning: in the whole file, or in some functions.
    /// That can come after the function that uses it, so this looks at the file from its start.
    fn other_meanings(&mut self, name: Sym) -> Vec<Span> {
        let whole = Span::new(0, u32::MAX);
        let mut lexer = Lexer::new(self.source, self.file);
        let (mut places, mut depth) = (vec![], 0);
        let mut before = Token { kind: Kind::Newline, sym: name, lo: u32::MAX, hi: 0 };
        // The outermost function and class around this point, by how deep they are.
        let (mut function, mut class, mut is_there) = (None, None, false);
        loop {
            let token = lexer.next(&mut self.tree.symbols);
            let is_over = match token.kind {
                Kind::Indent => {
                    depth += 1;
                    false
                }
                Kind::Dedent => {
                    depth -= 1;
                    true
                }
                Kind::End | Kind::Error => true,
                // The whole function was in one line.
                _ => before.kind == Kind::Newline,
            };
            if is_over && let Some((start, _)) = function.filter(|&(_, around)| depth <= around) {
                places.extend(is_there.then_some(Span::new(start, token.lo)));
                (function, is_there) = (None, false);
            }
            if is_over && class.is_some_and(|around| depth <= around) {
                class = None;
            }
            match token.kind {
                Kind::End | Kind::Error => return places,
                Kind::Def if function.is_none() => function = Some((token.lo, depth)),
                Kind::Class if function.is_none() => class = class.or(Some(depth)),
                Kind::Name if token.sym == name && before.kind != Kind::Dot => {
                    // The name of the outermost function isn't something inside of it.
                    let is_outside = function.is_none_or(|(start, _)| before.lo == start);
                    let is_new = !lexer.is_call() || matches!(before.kind, Kind::Def | Kind::Class);
                    match (is_new, is_outside, class) {
                        (true, true, None) => return vec![whole],
                        (true, false, _) => is_there = true,
                        _ => {}
                    }
                }
                _ => {}
            }
            before = token;
        }
    }
}

fn plural(count: usize, what: &str) -> String {
    format!("{count} {what}{}", if count == 1 { "" } else { "s" })
}

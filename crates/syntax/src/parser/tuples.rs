//! Named tuples: the call of `namedtuple` that makes a class, and what each of these classes has.
//!
//! A call becomes the same class as `class Move(NamedTuple):` with a line for each part. Only the
//! types are missing then, and `typhon check --fix` writes that class with them. What Python gives such
//! a class are methods like any others. They are here if the program mentions them.

use super::*;

/// What a call of `namedtuple` says.
pub(super) struct Call {
    /// Where the text with the name of the class is.
    name: Span,
    pub span: Span,
    /// The parts, with their defaults.
    pub fields: Vec<Param>,
}

/// How a class came to be a named tuple.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Way {
    /// `class Move(NamedTuple):`, where Python refuses names that it needs itself.
    Written,
    /// `class Move(namedtuple("Move", "i j")):`, or one that is based on a named tuple.
    Based,
}

pub(super) const TUPLE: Data = Data { frozen: true, order: true, eq: true, slots: true };

/// What Python defines in each of these classes.
const TAKEN: [&str; 11] = [
    "__new__",
    "__init__",
    "__slots__",
    "__getnewargs__",
    "_fields",
    "_field_defaults",
    "_field_types",
    "_make",
    "_replace",
    "_asdict",
    "_source",
];

/// These change what a tuple is.
const CHANGING: [&str; 11] = [
    "__eq__",
    "__ne__",
    "__lt__",
    "__le__",
    "__gt__",
    "__ge__",
    "__hash__",
    "__len__",
    "__iter__",
    "__getitem__",
    "__contains__",
];

impl<'a> Parser<'a> {
    /// Whether `name = ...` calls `namedtuple`, if the parser is at the `=`.
    pub(super) fn makes_tuple(&self) -> bool {
        self.helper(self.ahead.sym) == Some(Helper::NewNamedTuple) && self.lexer.is_called(self.ahead.hi)
    }

    /// `Move = namedtuple("Move", "i j prom")`, from the `=` on.
    pub(super) fn tuple_class(&mut self, name: Name) -> Result<()> {
        if self.in_function || self.in_loop || self.depth > 0 || self.class.is_some() {
            return unsupported("a class inside other code is", self.tree.name_span(name));
        }
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = name.at;
        self.advance();
        let name = self.define(name)?;
        let methods = self.tree.functions.len() as u32;
        self.first_shared = self.tree.shared.len();
        let number = self.tree.classes.len() as u32;
        (self.class, self.class_name) = (Some(number), Some(name.sym));
        let start = self.advance();
        let callee = self.of_module(start)?;
        let call = self.call_of_namedtuple(Name { sym: callee.sym, at: start.lo })?;
        self.check_name_of(call.name, name, "namedtuple")?;
        self.as_tuple(name, &call.fields)?;
        (self.class, self.class_name) = (None, None);
        self.tree.untyped.push(Untyped { class: number, call: Span::new(name.at, call.span.hi), body: None });
        let class = Class {
            name,
            file: self.file as u32,
            data: Some(TUPLE),
            like: Like::Tuple,
            fields: self.keep_params(&call.fields),
            shared: List { start: self.first_shared as u32, len: (self.tree.shared.len() - self.first_shared) as u32 },
            methods: (methods, self.tree.functions.len() as u32),
            end: self.tree.exprs.len() as u32,
            kind: ClassKind::Written,
            ..NO_CLASS
        };
        self.tree.classes.push(class);
        self.last_defined = Some(name.sym);
        self.close(id, StmtKind::Class(number));
        Ok(())
    }

    /// Python shows objects with the name in the call, whatever the variable is called.
    pub(super) fn check_name_of(&self, text: Span, class: Name, function: &str) -> Result<()> {
        let (written, name) = (self.lexer.snippet(text), self.tree.name(class));
        if written.trim_matches(['"', '\'']) == name {
            return Ok(());
        }
        let problem = Diagnostic::unsupported("a class with another name than its variable is", text);
        Err(Box::new(problem.help(format!("write `{name} = {function}(\"{name}\", ...)`"))))
    }

    /// `("Move", "i j prom", defaults=(None,))`, right after the name of the function.
    pub(super) fn call_of_namedtuple(&mut self, callee: Name) -> Result<Call> {
        self.expect(Kind::OpenParen)?;
        let (mut name, mut parts, mut defaults, mut renames) = (None, None, vec![], false);
        while !self.is(Kind::CloseParen) {
            let mut option = "";
            if self.ahead.kind == Kind::Assign {
                option = self.lexer.text(self.tok);
                self.advance();
                self.advance();
            }
            match (option, self.tok.kind) {
                ("" | "typename", Kind::Str) if name.is_none() => {
                    let token = self.advance();
                    name = Some(Span::new(token.lo, token.hi));
                }
                ("" | "field_names", _) if name.is_some() && parts.is_none() => parts = Some(self.names_of_parts()?),
                ("rename", Kind::True | Kind::False) => renames = self.advance().kind == Kind::True,
                ("defaults", Kind::NoneValue) => _ = self.advance(),
                ("defaults", _) => defaults = self.defaults_of_parts()?,
                _ => return unsupported("this argument of `namedtuple` is", self.span()),
            }
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseParen)?;
        let span = Span::new(callee.at, self.last);
        let (Some(name), Some(parts)) = (name, parts) else {
            return fail("`namedtuple` takes the name of the class and the names of its parts", span, "");
        };
        if renames && let Some(odd) = parts.iter().find(|part| self.problem_with(**part, &parts).is_some()) {
            return unsupported("a part that gets another name from `rename=True` is", self.tree.name_span(*odd));
        }
        if defaults.len() > parts.len() {
            let title = format!("this has {} defaults for {} parts", defaults.len(), parts.len());
            return fail(title, span, "");
        }
        let without = parts.len() - defaults.len();
        let mut fields = vec![];
        for (place, name) in parts.into_iter().enumerate() {
            let default = place.checked_sub(without).map(|place| defaults[place]);
            let default = default.map(|(from, value)| self.kept_default(name, None, value, from)).transpose()?;
            fields.push(Param { name, ty: None, default, given: Given::ByPlaceOrName });
        }
        Ok(Call { name, span, fields })
    }

    /// `"i j prom"`, `"i, j, prom"` or `["i", "j", "prom"]`. Each name is where it stands in there.
    fn names_of_parts(&mut self) -> Result<Vec<Name>> {
        let end = match self.tok.kind {
            Kind::Str => None,
            Kind::OpenBracket => Some(Kind::CloseBracket),
            Kind::OpenParen => Some(Kind::CloseParen),
            _ => {
                let problem = Diagnostic::unsupported("a named tuple whose names are computed is", self.span());
                return Err(Box::new(problem.help("write them down here, as in `\"x y\"`")));
            }
        };
        let mut all = vec![];
        if end.is_some() {
            self.advance();
        }
        while self.is(Kind::Str) {
            let token = self.advance();
            all.extend(self.names_in(token, end.is_none(), "a part")?);
            if end.is_none() || !self.eat(Kind::Comma) {
                break;
            }
        }
        if let Some(end) = end {
            self.expect(end)?;
        }
        Ok(all)
    }

    /// The name in a text, or all names if there can be several. Each one is where it stands in there.
    pub(super) fn names_in(&mut self, token: Token, are_several: bool, what: &str) -> Result<Vec<Name>> {
        let (written, value) = (self.lexer.text(token), self.lexer.text_value(token)?);
        let odd = Span::new(token.lo, token.hi);
        let quote = written.find(['"', '\'']).unwrap_or(0);
        let inside = written[quote..].find(&*value).filter(|_| !matches!(self.tok.kind, Kind::Str | Kind::Format));
        let Some(start) = inside.map(|start| quote + start) else {
            return unsupported(&format!("this way to write the name of {what} is"), odd);
        };
        let text = &written[start..start + value.len()];
        let is_between = |c: char| are_several && (c == ',' || c.is_whitespace());
        let mut all = vec![];
        let mut at = token.lo + start as u32;
        for word in text.split(is_between) {
            if !word.is_empty() || !are_several {
                let is_letter = |c: char| c == '_' || c.is_alphanumeric();
                if word.starts_with(|c: char| c.is_ascii_digit()) || word.is_empty() || !word.chars().all(is_letter) {
                    let title = format!("`{word}` can't be the name of {what}");
                    return if what == "a part" {
                        fail(title, odd, "")
                    } else {
                        unsupported(&format!("`{word}` as the name of {what} is"), odd)
                    };
                }
                all.push(Name { sym: self.tree.symbols.known(word), at });
            }
            // What is between two of them is a single byte, or a space of another alphabet.
            at += word.len() as u32;
            at += text[(at - token.lo) as usize - start..].chars().next().map_or(0, char::len_utf8) as u32;
        }
        Ok(all)
    }

    /// `(0, None)`, `[None]` or `(None,) * 3`: each value after its first expression.
    fn defaults_of_parts(&mut self) -> Result<Vec<(u32, ExprId)>> {
        let end = match self.tok.kind {
            Kind::OpenBracket => Kind::CloseBracket,
            Kind::OpenParen => Kind::CloseParen,
            _ => return unsupported("defaults that aren't written down here are", self.span()),
        };
        let start = self.advance();
        let (mut all, mut has_comma) = (vec![], false);
        while !self.is(end) {
            let from = self.tree.exprs.len() as u32;
            all.push((from, self.default_value(false)?));
            has_comma = self.eat(Kind::Comma);
            if !has_comma {
                break;
            }
        }
        if end == Kind::CloseParen && all.len() == 1 && !has_comma {
            return fail(
                "`(value)` is only the value, and `(value,)` is a tuple with it",
                Span::new(start.lo, self.tok.hi),
                "",
            );
        }
        self.expect(end)?;
        if self.eat(Kind::Star) {
            let times = if self.is(Kind::Int) { self.lexer.int_value(self.tok) } else { None };
            let is_plain = all.iter().all(|value| self.is_plain(value.1));
            let Some(times) = times.filter(|&times| is_plain && times <= 1000) else {
                return unsupported("defaults that are computed are", Span::new(start.lo, self.tok.hi));
            };
            self.advance();
            let once = std::mem::take(&mut all);
            for _ in 0..times {
                for &(_, value) in &once {
                    let from = self.tree.exprs.len() as u32;
                    all.push((from, self.value_again(value)));
                }
            }
        }
        Ok(all)
    }

    /// What is wrong with the name of a part, next to the others.
    fn problem_with(&self, part: Name, all: &[Name]) -> Option<Box<Diagnostic>> {
        let (text, span) = (self.tree.name(part), self.tree.name_span(part));
        if let Some(first) = all.iter().find(|other| other.sym == part.sym && other.at < part.at) {
            let problem = Diagnostic::new("E0304", format!("two attributes are named `{text}`"), span, "");
            return Some(Box::new(problem.also(self.tree.name_span(*first), "the first one")));
        }
        let title = match text {
            _ if (part.sym.0 as usize) < crate::token::KEYWORDS.len() => {
                format!("`{text}` is a Python keyword, so it can't be used as a name")
            }
            _ if text.starts_with('_') => "the name of a part can't start with `_`".to_string(),
            _ => return None,
        };
        Some(Box::new(Diagnostic::new("E0102", title, span, "")))
    }

    /// Whether a class is a named tuple, or based on one.
    pub(super) fn is_tuple_class(&self, class: Name) -> bool {
        self.tree
            .classes
            .iter()
            .rfind(|known| known.name.sym == class.sym)
            .is_some_and(|known| known.like == Like::Tuple)
    }

    /// Whether this line only says `__slots__ = ()`. No object of a class that is based on a named
    /// tuple has more attributes here anyway.
    pub(super) fn is_without_slots(&self) -> bool {
        let rest = || self.lexer.rest_of_line(self.ahead.hi).split('#').next().unwrap_or_default().trim();
        self.in_tuple && self.lexer.text(self.tok) == "__slots__" && self.ahead.kind == Kind::Assign && rest() == "()"
    }

    /// Whether the program has this name somewhere.
    pub(super) fn mentions(&self, name: &str) -> bool {
        if let Some(&known) = self.mentioned.borrow().get(name) {
            return known;
        }
        let mut files = (0..self.source.files().len()).filter(|&file| !Source::is_library(file));
        let is_there = files.any(|file| self.source.text_of(file).contains(name));
        self.mentioned.borrow_mut().insert(name.into(), is_there);
        is_there
    }

    /// Notes what the next line in the body of a class is.
    pub(super) fn note_line(&self, body: &mut Body) {
        let here = Span::new(self.tok.lo, self.tok.hi);
        let is_first = body.first == Span::default();
        if is_first {
            body.first = here;
        }
        match self.tok.kind {
            Kind::Str if is_first => body.doc = Some(here),
            Kind::Pass | Kind::Ellipsis => body.idle.push(here),
            Kind::Name if self.is_without_slots() => {
                let end = self.lexer.end_of_statement(here.lo);
                body.idle.push(Span::new(here.lo, end));
            }
            _ => body.has_more = true,
        }
    }

    /// Refuses what a named tuple can't have. `first` is the first method of the class.
    pub(super) fn check_tuple(&self, first: u32, way: Way) -> Result<()> {
        let methods = self.tree.functions[first as usize..].iter().filter(|function| function.class == self.class);
        let shared = self.tree.shared[self.first_shared..].iter().filter(|shared| !shared.is_default);
        for name in methods.map(|method| method.name).chain(shared.map(|shared| shared.name)) {
            let (text, span) = (self.tree.name(name), self.tree.name_span(name));
            if TAKEN.contains(&text) && way == Way::Written {
                return fail(format!("a `NamedTuple` can't define its own `{text}`"), span, "");
            }
            if CHANGING.contains(&text) || TAKEN.contains(&text) {
                return unsupported(&format!("`{text}` in a `NamedTuple` is"), span);
            }
        }
        Ok(())
    }

    /// Adds what Python gives the class.
    pub(super) fn as_tuple(&mut self, class: Name, fields: &[Param]) -> Result<()> {
        if fields.is_empty() {
            return unsupported("a `NamedTuple` without names is", self.tree.name_span(class));
        }
        let names: Vec<Name> = fields.iter().map(|field| field.name).collect();
        if let Some(problem) = names.iter().find_map(|&name| self.problem_with(name, &names)) {
            return Err(problem);
        }
        let types: Option<Vec<ExprId>> = fields.iter().map(|field| field.ty).collect();
        self.write_plain(class, &names, types.as_deref());
        if self.mentions("_fields") {
            self.share("_fields", class.at, None, |p| {
                let texts: Vec<ExprId> = names.iter().map(|&name| p.name_as_text(name, class.at)).collect();
                p.tuple_expr(&texts, class.at)
            });
        }
        if self.mentions("_field_defaults") {
            let with_default = fields.iter().filter(|field| field.default.is_some());
            let types: Option<Vec<ExprId>> = with_default.map(|field| field.ty).collect();
            let defaults = fields.iter().filter_map(|field| Some((field.name, field.default?))).collect();
            self.share_defaults(class.at, defaults, types.as_deref());
        }
        if self.mentions("_asdict") {
            self.write_dict(class, &names, types.as_deref());
        }
        if self.mentions("_make") {
            self.write_make(class, fields.len(), types.as_deref())?;
        }
        Ok(())
    }

    /// Refuses attributes with a type next to the call. In the class with the types of the parts,
    /// they would be parts as well.
    pub(super) fn is_only_of(&self, call: &Call, fields: &[Param]) -> Result<()> {
        let shared = self.tree.shared[self.first_shared..].iter().filter(|shared| !shared.is_default);
        let typed = shared.filter(|shared| shared.ty.is_some()).map(|shared| shared.name);
        match fields[call.fields.len()..].iter().map(|field| field.name).chain(typed).next() {
            Some(name) => {
                let span = self.tree.name_span(name);
                let problem = Diagnostic::unsupported("an attribute with a type next to `namedtuple` is", span);
                Err(Box::new(problem.help("leave out the type, or write `class Name(NamedTuple):`")))
            }
            None => Ok(()),
        }
    }

    pub(super) fn name_as_text(&mut self, name: Name, at: u32) -> ExprId {
        self.text(self.tree.name(name).into(), at)
    }

    /// Something that all objects have in common, which a program can only read.
    pub(super) fn share(
        &mut self,
        name: &'static str,
        at: u32,
        ty: Option<ExprId>,
        value: impl FnOnce(&mut Self) -> ExprId,
    ) {
        let id = self.open();
        let from = self.tree.exprs.len() as u32;
        let value = value(self);
        let target = Name { sym: self.tree.symbols.fresh(name), at };
        let name = Name { sym: self.tree.symbols.known(name), at };
        let kind = match ty {
            Some(ty) => StmtKind::Declare { target, ty, value: Some(value) },
            None => StmtKind::Assign { target, value },
        };
        self.close(id, kind);
        self.tree.shared.push(Shared { is_default: false, name, target, ty, value, is_tuple: false, from });
    }

    /// `{"y": 0}`
    fn share_defaults(&mut self, at: u32, defaults: Vec<(Name, ExprId)>, types: Option<&[ExprId]>) {
        let ty = match types {
            // Nothing says what could be in an empty one.
            Some([]) => {
                let any = self.add(Expr::Name(Sym::of(Builtin::Int)), at);
                Some(self.dict_type(&[any], at))
            }
            Some(types) => Some(self.dict_type(types, at)),
            None => None,
        };
        self.share("_field_defaults", at, ty, |p| {
            let mut entries = vec![];
            for (name, value) in defaults {
                entries.extend([p.name_as_text(name, at), p.value_again(value)]);
            }
            p.dict_expr(&entries, at)
        });
    }

    pub(super) fn dict_expr(&mut self, entries: &[ExprId], at: u32) -> ExprId {
        let start = self.tree.items.len() as u32;
        self.tree.items.extend_from_slice(entries);
        self.add(Expr::Dict(List { start, len: entries.len() as u32 }), at)
    }

    /// `tuple[int, str]`
    pub(super) fn type_with(&mut self, whole: Builtin, parts: &[ExprId], at: u32) -> ExprId {
        let object = self.add(Expr::Name(Sym::of(whole)), at);
        let index = self.tuple_expr(parts, at);
        self.add(Expr::Item { object, index }, at)
    }

    /// The method that makes a plain tuple: `return (self.x, self.y)`
    fn write_plain(&mut self, class: Name, names: &[Name], types: Option<&[ExprId]>) {
        let at = class.at;
        let returns = |p: &mut Self| {
            let types: Vec<ExprId> = types?.iter().map(|&ty| p.type_again(ty)).collect();
            Some(p.type_with(Builtin::Tuple, &types, at))
        };
        self.write_method(Sym::AS_PLAIN, at, returns, |p, itself| {
            let parts: Vec<ExprId> = names.iter().map(|&name| p.part_of(itself, name, at)).collect();
            p.tuple_expr(&parts, at)
        });
    }

    /// `return {"x": self.x, "y": self.y}`
    fn write_dict(&mut self, class: Name, names: &[Name], types: Option<&[ExprId]>) {
        let at = class.at;
        let returns = |p: &mut Self| Some(p.dict_type(types?, at));
        let name = self.tree.symbols.known("_asdict");
        self.write_method(name, at, returns, |p, itself| {
            let mut entries = vec![];
            for &name in names {
                entries.extend([p.name_as_text(name, at), p.part_of(itself, name, at)]);
            }
            p.dict_expr(&entries, at)
        });
    }

    /// `dict[str, int | float]` for parts with these types.
    fn dict_type(&mut self, types: &[ExprId], at: u32) -> ExprId {
        let mut all: Vec<ExprId> = vec![];
        for &ty in types {
            if all.iter().all(|&other| !self.is_same_type(other, ty)) {
                all.push(ty);
            }
        }
        let all: Vec<ExprId> = all.into_iter().map(|ty| self.type_again(ty)).collect();
        let either = |p: &mut Self, a, b| p.add(Expr::Binary(BinaryOp::Or, a, b), at);
        let value = all[1..].iter().fold(all[0], |all, &ty| either(self, all, ty));
        let key = self.add(Expr::Name(Sym::of(Builtin::Str)), at);
        self.type_with(Builtin::Dict, &[key, value], at)
    }

    fn is_same_type(&self, a: ExprId, b: ExprId) -> bool {
        self.source.snippet(self.tree.span(a)) == self.source.snippet(self.tree.span(b))
    }

    fn part_of(&mut self, itself: Sym, name: Name, at: u32) -> ExprId {
        let object = self.add(Expr::Name(itself), at);
        self.add(Expr::Attribute { object, name: name.sym }, at)
    }

    /// A method that only returns something.
    fn write_method(
        &mut self,
        name: Sym,
        at: u32,
        returns: impl FnOnce(&mut Self) -> Option<ExprId>,
        value: impl FnOnce(&mut Self, Sym) -> ExprId,
    ) {
        let made = self.start_made(name, at);
        let number = made.number;
        let itself = Name { sym: self.tree.symbols.fresh("self"), at };
        let returns = returns(self);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let value = value(self, itself.sym);
        self.close(id, StmtKind::Return(Some(value)));
        let param = Param { name: itself, ty: None, default: None, given: Given::ByPlaceOrName };
        self.end_made(made, &[param], returns.unwrap_or(value), exprs, Some(MethodKind::Object));
        if returns.is_none() {
            // The parts say what it is once their types are known.
            self.tree.functions[number as usize].returns = None;
        }
    }

    /// `_make(iterable)`, which takes a tuple with the right types. If all parts have the same
    /// type, it takes everything with so many items. While nobody knows the types, each item only
    /// says something about its own part.
    fn write_make(&mut self, class: Name, count: usize, types: Option<&[ExprId]>) -> Result<()> {
        self.need_prelude()?;
        let at = class.at;
        let name = self.tree.symbols.known("_make");
        let made = self.start_made(name, at);
        let [class_itself, iterable, parts] =
            ["cls", "iterable", "parts"].map(|text| Name { sym: self.tree.symbols.fresh(text), at });
        let is_alike = types.is_some_and(|types| types.iter().all(|&ty| self.is_same_type(types[0], ty)));
        let ty = types.map(|types| match is_alike {
            true => {
                let object = self.add(Expr::Name(Sym::ITERABLE), at);
                let index = self.type_again(types[0]);
                self.add(Expr::Item { object, index }, at)
            }
            false => {
                let types: Vec<ExprId> = types.iter().map(|&ty| self.type_again(ty)).collect();
                self.type_with(Builtin::Tuple, &types, at)
            }
        });
        let returns = self.add(Expr::Name(class.sym), at);
        self.tree.note_own(at);
        let exprs = self.tree.exprs.len() as u32;
        let whole = if is_alike { parts } else { iterable };
        if is_alike {
            let id = self.open();
            let items = self.add(Expr::Name(iterable.sym), at);
            let value = self.call_with(Sym::of(Builtin::List), &[items], at);
            self.close(id, StmtKind::Assign { target: parts, value });
            self.check_count(parts.sym, count, at);
        }
        let id = self.open();
        let items: Vec<ExprId> = (0..count)
            .map(|place| {
                let object = self.add(Expr::Name(whole.sym), at);
                let index = self.add(Expr::Int(place as u64), at);
                self.add(Expr::Item { object, index }, at)
            })
            .collect();
        let value = self.call_with(class_itself.sym, &items, at);
        self.close(id, StmtKind::Return(Some(value)));
        let params = [(class_itself, None), (iterable, ty)];
        let params = params.map(|(name, ty)| Param { name, ty, default: None, given: Given::ByPlaceOrName });
        self.end_made(made, &params, returns, exprs, Some(MethodKind::Class));
        Ok(())
    }

    /// `if len(parts) != 3: raise TypeError(f"Expected 3 arguments, got {len(parts)}")`
    fn check_count(&mut self, parts: Sym, count: usize, at: u32) {
        let size = |p: &mut Self| {
            let parts = p.add(Expr::Name(parts), at);
            p.call_with(Sym::of(Builtin::Len), &[parts], at)
        };
        let id = self.open();
        let found = size(self);
        let wanted = self.add(Expr::Int(count as u64), at);
        let test = self.add(Expr::Compare(CompareOp::Ne, found, wanted), at);
        let inner = self.open();
        let start = self.text(format!("Expected {count} arguments, got ").into(), at);
        let found = size(self);
        let end = self.call_with(Sym::of(Builtin::Str), &[found], at);
        let text = self.add(Expr::Binary(BinaryOp::Add, start, end), at);
        let error = self.call_with(Sym::TYPE_ERROR, &[text], at);
        self.close(inner, StmtKind::Raise { value: Some(error), cause: None });
        self.close(id, StmtKind::If { test, other: self.next_stmt() });
    }
}

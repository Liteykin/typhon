//! `Color = Enum("Color", "RED GREEN")`, which makes the same class as `class Color(Enum)` with
//! these members in its body.

use super::enums::{Checks, Members};
use super::flags::Boundary;
use super::*;

/// A member in such a call: its name, and its value after the first expression of that.
type Given = (Name, Option<(u32, ExprId)>);

impl<'a> Parser<'a> {
    /// Whether `name = ...` makes an enum with a call, if the parser is at the `=`.
    pub(super) fn makes_enum(&self) -> bool {
        let is_enum = |helper| matches!(helper, Some(Helper::Enum(_) | Helper::Flag(_)));
        let is_it = match self.files[self.file].modules.get(&self.ahead.sym) {
            Some(&file) if self.source.files()[file].module == "enum" => {
                let after = self.source.padded()[self.ahead.hi as usize..].trim_start().strip_prefix('.');
                let name = after.and_then(|after| after.split('(').next()).unwrap_or_default();
                is_enum(helper("enum", name.trim()))
            }
            _ => is_enum(self.helper(self.ahead.sym)),
        };
        is_it && self.lexer.is_called(self.ahead.hi)
    }

    /// `Color = Enum("Color", "RED GREEN")`, from the `=` on.
    pub(super) fn enum_of_call(&mut self, name: Name) -> Result<()> {
        if self.in_function || self.in_loop || self.depth > 0 || self.class.is_some() {
            return unsupported("a class inside other code is", self.tree.name_span(name));
        }
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = name.at;
        self.advance();
        let name = self.define(name)?;
        let (first, start) = (self.tree.functions.len() as u32, self.tree.exprs.len() as u32);
        let first_name = self.tree.members.len() as u32;
        self.first_shared = self.tree.shared.len();
        let number = self.tree.classes.len() as u32;
        (self.class, self.class_name, self.init) = (Some(number), Some(name.sym), None);
        let sees = self.enter_scope(name.sym);

        let callee = self.advance();
        let callee = Name { sym: self.of_module(callee)?.sym, at: callee.lo };
        let helper = self.helper(callee.sym);
        let (like, boundary) = match helper {
            Some(Helper::Flag(like @ Like::Nothing)) => (like, Some(Boundary::Strict)),
            Some(Helper::Flag(like)) => (like, Some(Boundary::Keep)),
            Some(Helper::Enum(like)) => (like, None),
            _ => unreachable!("the caller has seen it"),
        };
        self.members = Some(Members::new(like, None, boundary, Checks::default()));
        self.members_of_call(name, callee)?;
        let base = match self.files[Source::ENUMS].is_read() {
            true => self.kind_of_enum(helper).map(|sym| Name { sym, at: callee.at }),
            false => None,
        };
        self.base = base;
        self.tree.bases.extend(base.map(|base| (number, Base::Class(base, None))));
        let members = self.members.as_ref().expect("nobody has taken them");
        if members.all.is_empty() {
            let problem =
                Diagnostic::unsupported("making an enum without members with a call is", self.tree.name_span(name));
            return Err(Box::new(problem.help(format!("write `class {}(Enum):`", self.tree.name(name)))));
        }
        let (like, boundary) = (members.like, members.boundary);
        self.leave_scope(sees);
        self.depth += 1;
        let above = self.methods_above(first, self.last);
        self.depth -= 1;
        let (mut fields, code) = (vec![], self.again());
        let members = self.end_members(name, first, &mut fields, &above?, code)?;
        (self.class, self.class_name) = (None, None);
        let fields = self.keep_params(&fields);
        self.tree.classes.push(Class {
            name,
            file: self.file as u32,
            base,
            data: Some(Data { frozen: true, order: false, eq: true, slots: false }),
            members,
            is_flag: boundary.is_some(),
            like,
            names: List { start: first_name, len: self.tree.members.len() as u32 - first_name },
            fields,
            shared: List { start: self.first_shared as u32, len: (self.tree.shared.len() - self.first_shared) as u32 },
            is_final: true,
            methods: (first, self.tree.functions.len() as u32),
            start,
            end: self.tree.exprs.len() as u32,
            ..NO_CLASS
        });
        self.last_defined = Some(name.sym);
        self.close(id, StmtKind::Class(number));
        self.after_enum(name)
    }

    /// `("Color", "RED GREEN", start=1)`, right after the name of the function.
    fn members_of_call(&mut self, class: Name, callee: Name) -> Result<()> {
        self.expect(Kind::OpenParen)?;
        let (mut name, mut names, mut first) = (None, None, 1);
        while !self.is(Kind::CloseParen) {
            let mut option = "";
            if self.ahead.kind == Kind::Assign {
                option = self.lexer.text(self.tok);
                self.advance();
                self.advance();
            }
            let members = self.members.as_mut().expect("an enum is being read");
            match (option, self.tok.kind) {
                ("" | "value", Kind::Str) if name.is_none() => {
                    let token = self.advance();
                    name = Some(Span::new(token.lo, token.hi));
                }
                ("" | "names", _) if name.is_some() && names.is_none() => names = Some(self.names_of_members()?),
                ("start", Kind::Int) => {
                    let token = self.advance();
                    first = match self.lexer.int_value(token) {
                        Some(first) if first < 1 << 62 => first,
                        _ => return unsupported("a first value like this is", Span::new(token.lo, token.hi)),
                    };
                }
                ("module", Kind::Name) if self.lexer.text(self.tok) == "__name__" => _ = self.advance(),
                ("qualname", Kind::Str) => {
                    let token = self.advance();
                    self.check_name_of(Span::new(token.lo, token.hi), class, self.tree.name(callee))?;
                }
                ("type", Kind::Name) if members.like == Like::Nothing && members.boundary.is_none() => {
                    members.like = match self.tok.sym.builtin() {
                        Some(Builtin::Int) => Like::Int { is_plain: false },
                        Some(Builtin::Str) => Like::Text { is_plain: false },
                        Some(Builtin::Float) => Like::Float,
                        _ => return unsupported("an enum with this type is", self.span()),
                    };
                    self.advance();
                }
                ("boundary", Kind::Name) if members.boundary.is_some() => {
                    let boundary = self.boundary()?;
                    self.members.as_mut().expect("an enum is being read").boundary = Some(boundary);
                }
                _ => return unsupported("this argument for making an enum is", self.span()),
            }
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseParen)?;
        if let Some(name) = name {
            self.check_name_of(name, class, self.tree.name(callee))?;
        }
        for (name, value) in names.unwrap_or_default() {
            self.check_member_of_call(name)?;
            let from = value.map_or(self.tree.exprs.len() as u32, |value| value.0);
            let value = match value {
                Some((_, value)) => value,
                None if self
                    .members
                    .as_ref()
                    .is_some_and(|of| of.all.is_empty() && !matches!(of.like, Like::Text { .. })) =>
                {
                    self.add(Expr::Int(first), name.at)
                }
                None => self.next_value(name, name.at)?,
            };
            self.keep_member(name, value, from)?;
        }
        Ok(())
    }

    /// `"RED GREEN"`, `["RED", "GREEN"]`, `[("RED", 1), ("GREEN", 2)]` or `{"RED": 1, "GREEN": 2}`.
    fn names_of_members(&mut self) -> Result<Vec<Given>> {
        let computed = |span: Span| {
            let problem = Diagnostic::unsupported("an enum whose members are computed is", span);
            Err(Box::new(problem.help("write them down here, as in `\"RED GREEN\"`")))
        };
        let lo = self.tok.lo;
        let end = match self.tok.kind {
            Kind::Str => {
                let token = self.advance();
                return Ok(self.names_in(token, true, "a member")?.into_iter().map(|name| (name, None)).collect());
            }
            Kind::OpenBracket => Kind::CloseBracket,
            Kind::OpenParen => Kind::CloseParen,
            Kind::OpenBrace => Kind::CloseBrace,
            _ => return computed(self.span()),
        };
        self.advance();
        let (mut all, mut has_comma): (Vec<Given>, bool) = (vec![], false);
        while !self.is(end) {
            let inner = match self.tok.kind {
                Kind::OpenBracket if end != Kind::CloseBrace => Some(Kind::CloseBracket),
                Kind::OpenParen if end != Kind::CloseBrace => Some(Kind::CloseParen),
                _ => None,
            };
            if inner.is_some() {
                self.advance();
            }
            if !self.is(Kind::Str) {
                return computed(self.span());
            }
            let token = self.advance();
            let Some(name) = self.names_in(token, false, "a member")?.pop() else {
                return unsupported("a member without a name is", Span::new(token.lo, token.hi));
            };
            let mut value = None;
            if inner.is_some() || end == Kind::CloseBrace {
                self.expect(if end == Kind::CloseBrace { Kind::Colon } else { Kind::Comma })?;
                let from = self.tree.exprs.len() as u32;
                value = Some((from, self.expression()?));
            }
            if let Some(inner) = inner {
                self.eat(Kind::Comma);
                self.expect(inner)?;
            }
            // The first one decides what all of them are.
            if all.first().is_some_and(|first| first.1.is_some() != value.is_some()) {
                return unsupported("a member without a value next to others with one is", self.tree.name_span(name));
            }
            all.push((name, value));
            has_comma = self.eat(Kind::Comma);
            if !has_comma {
                break;
            }
        }
        if !self.is(end) || end == Kind::CloseParen && !has_comma && all.len() == 1 {
            return computed(Span::new(lo, self.tok.hi));
        }
        self.advance();
        Ok(all)
    }

    fn check_member_of_call(&self, name: Name) -> Result<()> {
        let (text, span) = (self.tree.name(name), self.tree.name_span(name));
        let all = &self.members.as_ref().expect("an enum is being read").all;
        if let Some(first) = all.iter().find(|member| member.name.sym == name.sym) {
            let problem = Diagnostic::new("E0304", format!("two members are named `{text}`"), span, "");
            return Err(Box::new(problem.also(self.tree.name_span(first.name), "the first one")));
        }
        let is_keyword = (name.sym.0 as usize) < crate::token::KEYWORDS.len();
        if is_keyword || text.starts_with('_') || ["name", "value", "mro"].contains(&text) {
            return unsupported(&format!("a member with the name `{text}` is"), span);
        }
        Ok(())
    }
}

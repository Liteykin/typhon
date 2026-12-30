//! The functions of `operator`. Each is the `lambda` that somebody would write instead of it, so
//! `operator.add` takes whatever `+` does, and `itemgetter(1)` knows what a tuple has there.

use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Operator {
    Unary(UnaryOp),
    Binary(BinaryOp),
    Compare(CompareOp),
    Call(Builtin),
    /// `index(a)`
    Index,
    /// `length_hint(a, default=0)`
    LengthHint,
    /// `iadd(a, b)` is `a += b`, and gives `a`.
    InPlace(BinaryOp),
    /// `setitem(a, b, c)` and `delitem(a, b)`
    SetItem,
    DeleteItem,
    /// `is_none(a)` or `is_not_none(a)`
    None(CompareOp),
    /// `call(f, a, b=c)` is `f(a, b=c)`.
    Apply,
    /// `contains(a, b)` is `b in a`.
    Contains,
    /// `getitem(a, b)`
    Item,
    /// What `itemgetter(...)`, `attrgetter(...)` and `methodcaller(...)` give.
    Items,
    Attributes,
    Method,
}

/// Every name in `operator`.
const NAMES: &[&str] = &[
    "abs",
    "add",
    "and_",
    "attrgetter",
    "call",
    "concat",
    "contains",
    "countOf",
    "delitem",
    "eq",
    "floordiv",
    "ge",
    "getitem",
    "gt",
    "iadd",
    "iand",
    "iconcat",
    "ifloordiv",
    "ilshift",
    "imatmul",
    "imod",
    "imul",
    "index",
    "indexOf",
    "inv",
    "invert",
    "ior",
    "ipow",
    "irshift",
    "is_",
    "is_none",
    "is_not",
    "is_not_none",
    "isub",
    "itemgetter",
    "itruediv",
    "ixor",
    "le",
    "length_hint",
    "lshift",
    "lt",
    "matmul",
    "methodcaller",
    "mod",
    "mul",
    "ne",
    "neg",
    "not_",
    "or_",
    "pos",
    "pow",
    "rshift",
    "setitem",
    "sub",
    "truediv",
    "truth",
    "xor",
];

/// The function of `operator` with this name, as a helper that remembers it.
pub(super) fn with_name(name: &str) -> Option<Helper> {
    let known = NAMES.iter().find(|&&known| known == name)?;
    Some(Helper::Operator(operator(name)?, known))
}

fn operator(name: &str) -> Option<Operator> {
    use Operator::*;
    let in_place = match name.strip_prefix('i') {
        Some("and") => operator("and_"),
        Some("or") => operator("or_"),
        Some(name) if !name.ends_with('_') => operator(name),
        _ => Option::None,
    };
    if let Some(Binary(op)) = in_place {
        return Some(InPlace(op));
    }
    Some(match name {
        "add" | "concat" => Binary(BinaryOp::Add),
        "sub" => Binary(BinaryOp::Sub),
        "mul" => Binary(BinaryOp::Mul),
        "matmul" => Binary(BinaryOp::MatMul),
        "truediv" => Binary(BinaryOp::Div),
        "floordiv" => Binary(BinaryOp::FloorDiv),
        "mod" => Binary(BinaryOp::Mod),
        "pow" => Binary(BinaryOp::Pow),
        "and_" => Binary(BinaryOp::And),
        "or_" => Binary(BinaryOp::Or),
        "xor" => Binary(BinaryOp::Xor),
        "lshift" => Binary(BinaryOp::Shl),
        "rshift" => Binary(BinaryOp::Shr),
        "eq" => Compare(CompareOp::Eq),
        "ne" => Compare(CompareOp::Ne),
        "lt" => Compare(CompareOp::Lt),
        "le" => Compare(CompareOp::Le),
        "gt" => Compare(CompareOp::Gt),
        "ge" => Compare(CompareOp::Ge),
        "is_" => Compare(CompareOp::Is),
        "is_not" => Compare(CompareOp::IsNot),
        "neg" => Unary(UnaryOp::Neg),
        "pos" => Unary(UnaryOp::Pos),
        "inv" | "invert" => Unary(UnaryOp::Invert),
        "not_" => Unary(UnaryOp::Not),
        "truth" => Call(Builtin::Bool),
        "abs" => Call(Builtin::Abs),
        "index" => Index,
        "length_hint" => LengthHint,
        "contains" => Contains,
        "setitem" => SetItem,
        "delitem" => DeleteItem,
        "is_none" => None(CompareOp::Is),
        "is_not_none" => None(CompareOp::IsNot),
        "call" => Apply,
        "getitem" => Item,
        "itemgetter" => Items,
        "attrgetter" => Attributes,
        "methodcaller" => Method,
        _ => return Option::None,
    })
}

impl Operator {
    fn params(self) -> &'static [&'static str] {
        match self {
            Operator::Binary(_) | Operator::Compare(_) | Operator::Contains | Operator::Item => &["a", "b"],
            Operator::InPlace(_) | Operator::DeleteItem => &["a", "b"],
            Operator::SetItem => &["a", "b", "c"],
            Operator::Unary(_) | Operator::Call(_) | Operator::Index | Operator::None(_) => &["a"],
            Operator::LengthHint => &["obj", "default"],
            Operator::Items | Operator::Attributes | Operator::Method => &["obj"],
            Operator::Apply => &[],
        }
    }
}

impl<'a> Parser<'a> {
    /// The operator that a name stands for, unless something else has the name here.
    pub(super) fn operator_of(&self, name: Sym) -> Option<(Operator, &'static str)> {
        match self.helper(name)? {
            Helper::Operator(operator, name_there) if !self.files[self.file].hidden.contains(&name) => {
                Some((operator, name_there))
            }
            _ => None,
        }
    }

    /// The function that an operator is.
    pub(super) fn operator(&mut self, (operator, known_as): (Operator, &'static str)) -> Result<ExprId> {
        let (name, number) = (self.tok, self.tree.functions.len());
        if operator == Operator::Apply {
            return self.call_of_operator();
        }
        let value = self.function_of(
            |this, params| {
                this.advance();
                for param in operator.params() {
                    let name = Name { sym: this.tree.symbols.fresh(param), at: name.lo };
                    params.push(Param { name, ty: None, default: None, given: Given::ByPlace });
                }
                if operator == Operator::LengthHint {
                    let nothing = this.add(Expr::Int(0), name.lo);
                    params.last_mut().expect("it has two").default = Some(nothing);
                }
                Ok(())
            },
            |this, params| this.steps(operator, params, name.lo),
            |this, params| {
                let lo = name.lo;
                let param = |this: &mut Self, index: usize| this.add(Expr::Name(params[index + 1].name.sym), lo);
                let value = match operator {
                    Operator::Items | Operator::Attributes | Operator::Method => {
                        return this.getter(operator, name, params[1].name.sym);
                    }
                    Operator::SetItem | Operator::DeleteItem => Expr::NoneValue,
                    Operator::None(op) => {
                        let (value, nothing) = (param(this, 0), this.add(Expr::NoneValue, lo));
                        Expr::Compare(op, value, nothing)
                    }
                    Operator::Unary(op) => Expr::Unary(op, param(this, 0)),
                    Operator::Call(callee) => {
                        let value = param(this, 0);
                        return Ok(this.call_with(Sym::of(callee), &[value], lo));
                    }
                    Operator::Index => {
                        let (value, index) = (param(this, 0), this.of_library(Source::FUNCTIONS, "_index"));
                        return Ok(this.call_with(index, &[value], lo));
                    }
                    Operator::LengthHint => {
                        let (a, b) = (param(this, 0), param(this, 1));
                        let hint = this.of_library(Source::FUNCTIONS, "_length_hint");
                        return Ok(this.call_with(hint, &[a, b], lo));
                    }
                    _ => {
                        let (a, b) = (param(this, 0), param(this, 1));
                        match operator {
                            // If there is nothing to change.
                            Operator::Binary(op) | Operator::InPlace(op) => Expr::Binary(op, a, b),
                            Operator::Compare(op) => Expr::Compare(op, a, b),
                            Operator::Contains => Expr::Compare(CompareOp::In, b, a),
                            _ => Expr::Item { object: a, index: b },
                        }
                    }
                };
                Ok(this.add(value, lo))
            },
        )?;
        let makes_one = matches!(operator, Operator::Items | Operator::Attributes | Operator::Method);
        self.tree.functions[number].remarks.operator = (!makes_one).then_some(known_as);
        Ok(value)
    }

    /// What some operators do before they give anything.
    fn steps(&mut self, operator: Operator, params: &[Param], lo: u32) -> Result<()> {
        let param = |this: &mut Self, index: usize| this.add(Expr::Name(params[index + 1].name.sym), lo);
        match operator {
            Operator::InPlace(op) => {
                let target = Name { sym: self.tree.symbols.fresh("a"), at: lo };
                let (id, value) = (self.open(), param(self, 0));
                self.close(id, StmtKind::Assign { target, value });
                let (id, value) = (self.open(), param(self, 1));
                self.close(id, StmtKind::Update { target, op, value });
                let (id, value) = (self.open(), self.add(Expr::Name(target.sym), lo));
                self.close(id, StmtKind::Return(Some(value)));
            }
            Operator::SetItem => {
                let (id, object, index) = (self.open(), param(self, 0), param(self, 1));
                let (place, value) = (self.add(Expr::Item { object, index }, lo), param(self, 2));
                self.close(id, StmtKind::Put { place, value });
            }
            Operator::DeleteItem => {
                let (id, object, index) = (self.open(), param(self, 0), param(self, 1));
                let place = self.add(Expr::Item { object, index }, lo);
                self.close(id, StmtKind::Delete(place));
            }
            _ => {}
        }
        Ok(())
    }

    /// `call(f, a, b=c)`, which is `f(a, b=c)`.
    fn call_of_operator(&mut self) -> Result<ExprId> {
        let name = self.advance();
        if !self.is(Kind::OpenParen) || self.ahead.kind == Kind::CloseParen {
            let problem = Diagnostic::unsupported("`call` without its arguments is", Span::new(name.lo, name.hi));
            return Err(Box::new(problem.help("a `lambda` can do the same")));
        }
        self.advance();
        if self.ahead.kind == Kind::Comma && self.is(Kind::Name) && self.operator_of(self.tok.sym).is_none() {
            // Exactly as if it was called right here.
            self.ahead.kind = Kind::OpenParen;
            return self.primary();
        }
        let function = self.expression()?;
        if self.is(Kind::Comma) {
            self.tok.kind = Kind::OpenParen;
            let args = self.arguments(Some(function), None)?;
            return Ok(self.add(Expr::Apply(args), name.lo));
        }
        self.eat(Kind::Comma);
        self.expect(Kind::CloseParen)?;
        let start = self.tree.args.len() as u32;
        self.tree.args.push(Arg { name: None, value: function });
        Ok(self.add(Expr::Apply(List { start, len: 1 }), name.lo))
    }

    /// `itemgetter(1, 2)` gives `(obj[1], obj[2])`, `attrgetter("a.b")` gives `obj.a.b`, and
    /// `methodcaller("strip", "x")` gives `obj.strip("x")`.
    fn getter(&mut self, operator: Operator, name: Token, obj: Sym) -> Result<ExprId> {
        let text = self.lexer.text(name);
        if !self.eat(Kind::OpenParen) || self.is(Kind::CloseParen) {
            return unsupported(&format!("`{text}` without its arguments is"), Span::new(name.lo, self.last));
        }
        let (from, mut method) = (self.items.len(), None);
        while !self.is(Kind::CloseParen) {
            let mut value = if method.is_none() { self.add(Expr::Name(obj), name.lo) } else { ExprId::PLACEHOLDER };
            if operator == Operator::Items || method.is_some() {
                let index = self.expression()?;
                if !self.is_plain(index) || self.is(Kind::Assign) {
                    let problem =
                        Diagnostic::unsupported(&format!("this argument of `{text}` is"), self.tree.span(index));
                    return Err(Box::new(problem.help("a `lambda` can do the same")));
                }
                value = if method.is_some() { index } else { self.add(Expr::Item { object: value, index }, name.lo) };
            } else {
                let path = self.advance();
                let names = self.lexer.text(path).trim_matches(['"', '\'']);
                let is_part = |c: char| c == '_' || c.is_alphanumeric();
                let is_name = |name: &str| name.chars().all(is_part) && !name.starts_with(|c: char| c.is_ascii_digit());
                if path.kind != Kind::Str || !names.split('.').all(|name| !name.is_empty() && is_name(name)) {
                    return fail(format!("`{text}` needs the name of an attribute"), Span::new(path.lo, path.hi), "");
                }
                if operator == Operator::Method {
                    method = Some(self.tree.symbols.known(names));
                } else {
                    for part in names.split('.') {
                        let name = self.tree.symbols.known(part);
                        value = self.add(Expr::Attribute { object: value, name }, path.lo);
                    }
                }
            }
            self.items.push(value);
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseParen)?;
        if let Some(method) = method {
            let start = self.tree.args.len() as u32;
            self.tree.args.extend(self.items.drain(from..).map(|value| Arg { name: None, value }));
            let args = List { start, len: self.tree.args.len() as u32 - start };
            return Ok(self.add(Expr::Method { name: method, args }, name.lo));
        }
        if self.items.len() == from + 1 {
            return Ok(self.items.pop().expect("there is one"));
        }
        let list = finish(from, &mut self.items, &mut self.tree.items);
        Ok(self.add(Expr::Tuple(list), name.lo))
    }
}

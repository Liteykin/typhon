//! `auto()` in an enum, and `_generate_next_value_`, which says what that stands for. The compiler
//! finds out what such a method returns, because the values have to be known before the program runs.

use super::enums::Looks;
use super::*;
use crate::bases::Bases;

/// What a method can return.
#[derive(Clone)]
enum Found {
    Text(String),
    Number(i64),
}

/// What it gets: the name of the member and the number of members before it.
struct Given<'n> {
    params: [Sym; 3],
    name: &'n str,
    count: i64,
}

impl Parser<'_> {
    /// `auto()` is one more than the largest value `before`.
    pub(super) fn next_number(&mut self, before: &[ExprId], lo: u32) -> Result<ExprId> {
        let known: Option<Vec<i64>> = before.iter().map(|&value| self.tree.literal_int(value)).collect();
        if let Some(known) = known {
            let next = known.into_iter().max().map_or(1, |most| most.saturating_add(1));
            let value = self.add(Expr::Int(next.unsigned_abs()), lo);
            return Ok(if next < 0 { self.add(Expr::Unary(UnaryOp::Neg, value), lo) } else { value });
        }
        let members = self.members.as_ref().expect("an enum is being read");
        let is_number = |&value: &ExprId| match self.looks(value) {
            Some(looks) => matches!(looks, Looks::Is(Builtin::Int | Builtin::Float | Builtin::Bool)),
            None => members.like != Like::Nothing || members.declared().is_some(),
        };
        if !before.iter().all(is_number) {
            let title = "`auto()` has to come after members that are numbers";
            return fail(title, Span::new(lo, self.last), "");
        }
        let values: Vec<ExprId> = members.all.iter().map(|member| member.value).collect();
        let values: Vec<ExprId> = values.into_iter().map(|value| self.value_again(value)).collect();
        let most = match values[..] {
            [value] => value,
            _ => self.call_with(Sym::of(Builtin::Max), &values, lo),
        };
        let one = self.add(Expr::Int(1), lo);
        Ok(self.add(Expr::Binary(BinaryOp::Add, most, one), lo))
    }

    /// What `auto()` stands for, if the enum or a base of it has a method for that.
    pub(super) fn generated(&mut self, name: Name, at: u32) -> Result<Option<ExprId>> {
        let own = self.class.expect("an enum is being read");
        let mut line = Bases::line(&self.tree, own).into_iter();
        let is_it = |function: &&Function| self.tree.name(function.name) == "_generate_next_value_";
        let is_own = |function: &&Function| function.class == line.clone().next();
        let own = self.tree.functions.iter().rev().take_while(is_own).find(is_it);
        let classes = line.by_ref().skip(1).filter_map(|class| self.tree.classes.get(class as usize));
        let mut above = classes.filter_map(|class| {
            self.tree.functions[class.methods.0 as usize..class.methods.1 as usize].iter().rev().find(is_it)
        });
        let Some(&function) = own.or_else(|| above.next()) else { return Ok(None) };
        let count = self.members.as_ref().expect("an enum is being read").all.len() as i64;
        let params: Vec<Sym> = self.tree.params(&function).iter().map(|param| param.name.sym).collect();
        let [first, start, count_of, _] = params[..] else {
            let title = "`_generate_next_value_` takes the name, the start, the count and the last values";
            return fail(title, self.tree.name_span(function.name), "");
        };
        let given = Given { params: [first, start, count_of], name: self.tree.name(name), count };
        let is_code = |stmt: &&Stmt| match stmt.kind {
            StmtKind::Pass => false,
            StmtKind::Expr(value) => !matches!(self.tree[value], Expr::Str(_)),
            _ => true,
        };
        let code: Vec<Stmt> = self.tree.stmts[function.body.0.0 as usize..function.body.1.0 as usize]
            .iter()
            .filter(is_code)
            .copied()
            .collect();
        let found = match code[..] {
            [Stmt { kind: StmtKind::Return(Some(value)), .. }] => self.found(value, &given),
            _ => None,
        };
        match found {
            Some(Found::Text(text)) => Ok(Some(self.text(text.into(), at))),
            Some(Found::Number(number)) => {
                let value = self.add(Expr::Int(number.unsigned_abs()), at);
                Ok(Some(if number < 0 { self.add(Expr::Unary(UnaryOp::Neg, value), at) } else { value }))
            }
            None => {
                let what = "a `_generate_next_value_` that does more than changing the name or the count is";
                let problem = Diagnostic::unsupported(what, self.tree.name_span(function.name));
                Err(Box::new(problem.help("write the values of the members instead of `auto()`")))
            }
        }
    }

    fn found(&self, value: ExprId, given: &Given) -> Option<Found> {
        Some(match self.tree[value] {
            Expr::Int(number) => Found::Number(number.try_into().ok()?),
            Expr::Str(text) => Found::Text(self.tree.texts[text as usize].to_string()),
            Expr::Name(sym) => match given.params.iter().position(|&param| param == sym)? {
                0 => Found::Text(given.name.to_string()),
                1 => Found::Number(1),
                _ => Found::Number(given.count),
            },
            Expr::Join(parts) => {
                let mut all = String::new();
                for &part in &self.tree.items[parts.range()] {
                    let part = match self.tree[part] {
                        Expr::Show { value, how: Conversion::None, format: None } => value,
                        _ => part,
                    };
                    match self.found(part, given)? {
                        Found::Text(text) => all.push_str(&text),
                        Found::Number(number) => all.push_str(&number.to_string()),
                    }
                }
                Found::Text(all)
            }
            Expr::Binary(op, left, right) => match (op, self.found(left, given)?, self.found(right, given)?) {
                (BinaryOp::Add, Found::Text(left), Found::Text(right)) => Found::Text(left + &right),
                (BinaryOp::Add, Found::Number(left), Found::Number(right)) => Found::Number(left.checked_add(right)?),
                (BinaryOp::Sub, Found::Number(left), Found::Number(right)) => Found::Number(left.checked_sub(right)?),
                (BinaryOp::Mul, Found::Number(left), Found::Number(right)) => Found::Number(left.checked_mul(right)?),
                (BinaryOp::Pow, Found::Number(left), Found::Number(right)) => {
                    Found::Number(left.checked_pow(right.try_into().ok()?)?)
                }
                (BinaryOp::Shl, Found::Number(left), Found::Number(right)) if (0..62).contains(&right) => {
                    Found::Number(left.checked_mul(1 << right)?)
                }
                _ => return None,
            },
            Expr::Call { callee, args } if callee == Sym::of(Builtin::Str) && args.len == 1 => {
                match self.found(self.tree.args[args.start as usize].value, given)? {
                    Found::Number(number) => Found::Text(number.to_string()),
                    text => text,
                }
            }
            Expr::Method { name, args } => {
                let args = &self.tree.args[args.range()];
                let mut texts = vec![];
                for arg in args {
                    match self.found(arg.value, given)? {
                        Found::Text(text) if arg.name.is_none() && text.is_ascii() => texts.push(text),
                        _ => return None,
                    }
                }
                let texts: Vec<&str> = texts.iter().map(|text| &**text).collect();
                Found::Text(match (self.tree.symbols.name(name), &texts[..]) {
                    ("lower" | "casefold", [text]) => text.to_lowercase(),
                    ("upper", [text]) => text.to_uppercase(),
                    ("capitalize", [text]) => starts_large(text, |at| at == 0),
                    ("title", [text]) => {
                        starts_large(text, |at| at == 0 || !text.as_bytes()[at - 1].is_ascii_alphabetic())
                    }
                    ("replace", [text, old, new]) if !old.is_empty() => text.replace(old, new),
                    ("removeprefix", [text, start]) => text.strip_prefix(start).unwrap_or(text).into(),
                    ("removesuffix", [text, end]) => text.strip_suffix(end).unwrap_or(text).into(),
                    ("strip", [text, marks]) => text.trim_matches(|c| marks.contains(c)).into(),
                    _ => return None,
                })
            }
            _ => return None,
        })
    }

    /// Nobody calls the method while the program runs, so its types only have to fit each other.
    pub(super) fn settle_generated(&mut self, first: u32) {
        for number in first as usize..self.tree.functions.len() {
            let function = self.tree.functions[number];
            if self.tree.name(function.name) != "_generate_next_value_" || function.class != self.class {
                continue;
            }
            self.tree.functions[number].kind = MethodKind::Static;
            let at = function.name.at;
            let types = [Sym::of(Builtin::Str), Sym::of(Builtin::Int), Sym::of(Builtin::Int), Sym::OBJECT];
            for (param, ty) in function.params.range().zip(types) {
                if self.tree.params[param].ty.is_none() {
                    self.tree.params[param].ty = Some(self.add(Expr::Name(ty), at));
                }
            }
        }
    }
}

/// A text of plain letters in which only those at some places are large.
fn starts_large(text: &str, is_large: impl Fn(usize) -> bool) -> String {
    let letters = text.char_indices();
    letters.map(|(at, c)| if is_large(at) { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() }).collect()
}

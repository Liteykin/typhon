//! Type parameters: `def first[T](...)`, `class Stack[T]`, and `TypeVar` with `Generic[T]`,
//! which say the same in more words.

use super::*;
use crate::{Generic, Item, StandsFor, TypeParam};

/// Where something with type parameters starts.
pub(super) struct Start {
    pub params: usize,
    pub renamed: usize,
    pub exprs: u32,
    /// The first function that belongs to it.
    pub functions: u32,
}

impl<'a> Parser<'a> {
    /// Gets ready for something that can have type parameters. `T` only means something in there.
    pub(super) fn start_generic(&self) -> Start {
        Start {
            params: self.type_params.len(),
            renamed: self.renamed.len(),
            exprs: self.tree.exprs.len() as u32,
            functions: self.tree.functions.len() as u32,
        }
    }

    /// `[T, U: Shape, V: (int, str) = int]` after a name.
    pub(super) fn type_parameters(&mut self) -> Result<()> {
        if !self.eat(Kind::OpenBracket) {
            return Ok(());
        }
        while !self.is(Kind::CloseBracket) {
            let stands_for = match self.tok.kind {
                Kind::Star => StandsFor::Types,
                Kind::StarStar => StandsFor::Params,
                _ => StandsFor::Type,
            };
            if stands_for != StandsFor::Type {
                self.advance();
            }
            let written = self.name("a type parameter")?;
            let name = Name { sym: self.tree.symbols.fresh(self.tree.name(written)), ..written };
            self.renamed.push((written.sym, name.sym));
            let mut param = TypeParam { name, bound: None, choices: vec![], default: None, stands_for };
            if self.eat(Kind::Colon) {
                let bound = self.annotation()?;
                match self.tree[bound] {
                    Expr::Tuple(all) => param.choices = self.tree.items[all.range()].to_vec(),
                    _ => param.bound = Some(bound),
                }
            }
            if self.eat(Kind::Assign) {
                // `*Ts = *tuple[int, str]`
                let is_open = stands_for == StandsFor::Types && self.eat(Kind::Star);
                param.default = Some(self.annotation()?);
                if stands_for == StandsFor::Types && !is_open {
                    return fail("the default of several types needs a `*`", self.span(), "");
                }
            }
            self.type_params.push(param);
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseBracket)?;
        Ok(())
    }

    /// `T = TypeVar("T", bound=Shape)`, which only the parser has to know.
    pub(super) fn type_variable(&mut self, written: Sym, name: Name) -> Result<()> {
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = name.at;
        self.advance();
        let stands_for = match self.helper(self.tok.sym) {
            Some(Helper::NewParamSpec) => StandsFor::Params,
            Some(Helper::NewTypeVarTuple) => StandsFor::Types,
            _ => StandsFor::Type,
        };
        let lo = self.advance().lo;
        self.expect(Kind::OpenParen)?;
        let start = self.add(Expr::Skip(ExprId::PLACEHOLDER), lo);
        if !self.is(Kind::Str) {
            return self.unexpected("the name of the type variable as a string");
        }
        self.advance();
        let own = Name { sym: self.tree.symbols.fresh(self.tree.symbols.name(written)), ..name };
        let mut param = TypeParam { name: own, bound: None, choices: vec![], default: None, stands_for };
        while self.eat(Kind::Comma) && !self.is(Kind::CloseParen) {
            if !(self.is(Kind::Name) && self.ahead.kind == Kind::Assign) {
                param.choices.push(self.annotation()?);
                continue;
            }
            let option = self.name("an option")?;
            self.advance();
            match self.tree.name(option) {
                "bound" => param.bound = Some(self.annotation()?),
                "default" => param.default = Some(self.annotation()?),
                "covariant" | "contravariant" | "infer_variance" => _ = self.expression()?,
                text => {
                    let what = format!("the option `{text}` of `TypeVar` is");
                    return unsupported(&what, self.tree.name_span(option));
                }
            }
        }
        self.expect(Kind::CloseParen)?;
        let end = self.add(Expr::NoneValue, lo);
        self.tree.exprs[start.index()] = Expr::Skip(end);
        self.close(id, StmtKind::Pass);
        let number = self.tree.type_vars.len() as u16;
        self.tree.type_vars.push(param);
        self.here().helpers.push((written, Helper::TypeVar(number)));
        Ok(())
    }

    /// `AnyStr` in a type, which everybody shares.
    pub(super) fn text_or_bytes(&mut self) -> Sym {
        let number = match self.any_str {
            Some(number) => number,
            None => {
                let at = self.last;
                let name = Name { sym: self.tree.symbols.fresh("AnyStr"), at };
                let choices = [Builtin::Str, Builtin::Bytes].map(|ty| self.add(Expr::Name(Sym::of(ty)), at)).to_vec();
                let stands_for = StandsFor::Type;
                self.tree.type_vars.push(TypeParam { name, bound: None, choices, default: None, stands_for });
                *self.any_str.insert(self.tree.type_vars.len() as u16 - 1)
            }
        };
        self.type_var(number)
    }

    /// A type variable in a type. What mentions it first has it as a type parameter.
    pub(super) fn type_var(&mut self, number: u16) -> Sym {
        let param = &self.tree.type_vars[number as usize];
        let sym = param.name.sym;
        if self.type_params.iter().any(|known| known.name.sym == sym) {
            return sym;
        }
        if self.in_header {
            self.type_params.push(param.clone());
        }
        sym
    }

    /// `[int, str]` after the name of a base class, or of `Generic`.
    pub(super) fn types_of_base(&mut self) -> Result<Option<ExprId>> {
        if !self.eat(Kind::OpenBracket) {
            return Ok(None);
        }
        let outer = std::mem::replace(&mut self.in_type, true);
        let types = self.expression_list()?;
        self.in_type = outer;
        self.expect(Kind::CloseBracket)?;
        Ok(Some(types))
    }

    /// `Generic[T, U]` says which type parameters a class has, and in which order.
    pub(super) fn order_params(&mut self, start: &Start, types: ExprId) {
        let order = self.tree.each_type(types);
        let place = |param: &TypeParam| {
            let inner = |ty: ExprId| if let Expr::Spread(several) = self.tree[ty] { several } else { ty };
            order.iter().position(|&ty| matches!(self.tree[inner(ty)], Expr::Name(sym) if sym == param.name.sym))
        };
        let mut own = self.type_params.split_off(start.params);
        own.sort_by_key(|param| place(param).unwrap_or(usize::MAX));
        self.type_params.extend(own);
    }

    /// Whether there are type parameters since then.
    pub(super) fn has_type_params(&self, start: &Start) -> bool {
        self.type_params.len() > start.params
    }

    /// Notes the function or class that is complete now, with the statement that it is. Returns
    /// its number if it has type parameters.
    pub(super) fn end_generic(&mut self, start: Start, item: Item, stmt: StmtId) -> Option<u32> {
        self.renamed.truncate(start.renamed);
        let params = self.type_params.split_off(start.params);
        if params.is_empty() {
            return None;
        }
        self.check_several(&params, item, start.exprs as usize);
        self.tree.generics.push(Generic {
            params,
            item,
            stmts: (stmt.0, self.next_stmt().0),
            exprs: (start.exprs, self.tree.exprs.len() as u32),
            functions: (start.functions, self.tree.functions.len() as u32),
            written: vec![],
            code: vec![],
        });
        Some(self.tree.generics.len() as u32 - 1)
    }

    /// Reports a `Ts` without its `*`, and a class that couldn't tell which types belong to which.
    fn check_several(&mut self, params: &[TypeParam], item: Item, from: usize) {
        let several: Vec<Name> = params.iter().filter(|p| p.stands_for == StandsFor::Types).map(|p| p.name).collect();
        if let (Item::Class(_), [_, second, ..]) = (item, &several[..]) {
            let title = "only one type parameter of a class can stand for several types";
            self.note(Diagnostic::new("E0204", title, self.tree.name_span(*second), ""));
        }
        if several.is_empty() {
            return;
        }
        let exprs = &self.tree.exprs[from..];
        let with_star: Vec<ExprId> =
            exprs.iter().filter_map(|expr| if let Expr::Spread(id) = expr { Some(*id) } else { None }).collect();
        let is_alone = |id: &ExprId| {
            let is_it = |sym: Sym| several.iter().any(|name| name.sym == sym);
            matches!(self.tree[*id], Expr::Name(sym) if is_it(sym)) && !with_star.contains(id)
        };
        for id in (from..self.tree.exprs.len()).map(ExprId::new).filter(is_alone).collect::<Vec<_>>() {
            let span = self.tree.span(id);
            let name = self.source.snippet(span);
            let title = format!("`{name}` stands for several types");
            let before = self.source.snippet(Span::new(span.lo.saturating_sub(2), span.lo)).trim_end();
            let is_in_list = before.ends_with(['[', ',']);
            let new = if is_in_list { format!("*{name}") } else { format!("tuple[*{name}]") };
            self.note(Diagnostic::new("E0204", title, span, "").fix("unpack them with a `*`", vec![(span, new)]));
        }
    }

    /// Whether a type stands in the brackets after this, such as in `list[int]()`.
    pub(super) fn takes_types(&self, id: ExprId) -> bool {
        const CONTAINERS: [Builtin; 4] = [Builtin::List, Builtin::Dict, Builtin::Set, Builtin::Tuple];
        let name = match self.tree[id] {
            Expr::Name(name) => name,
            Expr::Item { object, .. } => match self.tree[object] {
                Expr::Name(name) => return CONTAINERS.iter().any(|&builtin| Sym::of(builtin) == name),
                _ => return false,
            },
            _ => return false,
        };
        CONTAINERS.iter().any(|&builtin| Sym::of(builtin) == name)
            || !self.tree.generics.is_empty() && self.is_generic_class(name)
    }

    /// Whether a name means a class with type parameters. `frozenset` does without an import.
    fn is_generic_class(&self, name: Sym) -> bool {
        let is_everywhere = |class: Name| self.source.file_of(class.at) == Source::FUNCTIONS;
        let is_it =
            |class: Name| class.sym == name || is_everywhere(class) && self.tree.symbols.look_same(class.sym, name);
        self.tree.classes.iter().any(|class| class.generic.is_some() && is_it(class.name))
    }

    /// Finds every `Stack[int](...)`, which is a call of `Stack` with types for it, and every
    /// decorator with type parameters, which is called too. Keeps what everything with type
    /// parameters looks like now.
    pub(super) fn generics(&mut self) {
        if self.tree.generics.is_empty() {
            return;
        }
        let tree = &self.tree;
        let functions: Vec<Sym> = tree.functions.iter().filter(|f| f.generic.is_some()).map(|f| f.name.sym).collect();
        for index in 1..self.tree.exprs.len() {
            let Expr::Apply(List { start, len }) = self.tree.exprs[index] else { continue };
            let callee = self.tree.args[start as usize].value;
            if let Expr::Name(name) = self.tree[callee]
                && functions.contains(&name)
            {
                let tree = &mut self.tree;
                tree.exprs[index] = Expr::Call { callee: name, args: List { start: start + 1, len: len - 1 } };
                tree.exprs[callee.index()] = Expr::NoneValue;
            }
            if let Expr::Item { object, .. } = self.tree[callee]
                && let Expr::Name(name) = self.tree[object]
                && self.is_generic_class(name)
            {
                self.tree.call_with_types(ExprId::new(index));
            }
        }
        let tree = &mut self.tree;
        tree.given_types.sort_by_key(|given| given.0);
        for number in 0..tree.generics.len() {
            let (from, to) = tree.generics[number].exprs;
            tree.generics[number].written = tree.exprs[from as usize..to as usize].to_vec();
        }
    }
}

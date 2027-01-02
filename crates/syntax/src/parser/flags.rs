//! `class Access(Flag)`, an enum whose members can be combined. The hidden number of an object is
//! its value here, so `|` and `&` only work with numbers. Which members are in a value is only
//! asked when somebody wants its name, or goes over them.

use super::enums::{Enum, FoundFlags, Members};
use super::*;

/// What happens to a value with bits that no member has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Boundary {
    /// It is an error.
    Strict,
    /// They are left out.
    Conform,
    /// They stay.
    Keep,
}

/// What is known about the values of all members, once the class has been read.
#[derive(Clone, Copy)]
pub(super) struct Bits {
    /// All bits that a member has, and those that a member has on its own. Without them, some
    /// value has to be computed.
    known: Option<(u64, u64)>,
    boundary: Boundary,
}

/// The methods that every flag has, apart from its operators.
pub(super) const METHODS: [Sym; 8] =
    [Sym::NAME, Sym::VALUE, Sym::REPR, Sym::STR, Sym::BOOL, Sym::LEN, Sym::ITER, Sym::CONTAINS];

pub(super) const OPERATORS: [Sym; 4] = [Sym::OR, Sym::AND, Sym::XOR, Sym::INVERT];

impl Bits {
    /// Whether each bit that a member has also is a member.
    fn are_all_named(self) -> bool {
        self.known.is_some_and(|(all, single)| all == single)
    }
}

fn is_single(value: u64) -> bool {
    value.is_power_of_two()
}

impl<'a> Parser<'a> {
    /// `boundary=KEEP`, from the value on.
    pub(super) fn boundary(&mut self) -> Result<Boundary> {
        let first = self.tok;
        let lo = first.lo;
        self.name("`STRICT`, `CONFORM` or `KEEP`")?;
        let mut name = self.of_module(first)?;
        if self.helper(name.sym) == Some(Helper::Boundaries) && self.eat(Kind::Dot) {
            let text = self.lexer.text(self.tok);
            let found = helper("enum", text);
            name = self.advance();
            if let Some(Helper::Boundary(boundary)) = found {
                return Ok(boundary);
            }
        }
        match self.helper(name.sym) {
            Some(Helper::Boundary(boundary)) => Ok(boundary),
            _ => {
                let problem = Diagnostic::unsupported("this `boundary` is", Span::new(lo, self.last));
                Err(Box::new(problem.help("`STRICT`, `CONFORM` and `KEEP` work")))
            }
        }
    }

    /// `auto()` is the first bit after those of all members before.
    pub(super) fn next_flag(&mut self, lo: u32) -> Result<ExprId> {
        let before = &self.members.as_ref().expect("an enum is being read").all;
        let known: Option<Vec<i64>> = before.iter().map(|member| member.known).collect();
        let Some(known) = known else {
            // Computed members already have a saved value. Their union has the same highest
            // bit as the largest member, even if the last member is smaller.
            let previous: Vec<_> = before.iter().map(|member| member.value).collect();
            let values: Vec<_> = previous.into_iter().map(|value| self.value_again(value)).collect();
            let list = self.list_expr(&values, lo);
            let all = self.flag_call("_flag_all", &[list], lo);
            return Ok(self.flag_call("_flag_above", &[all], lo));
        };
        let bits = known.into_iter().max().map_or(0, |most| 64 - most.unsigned_abs().leading_zeros());
        if bits > 62 {
            return unsupported("a flag with more than 63 bits is", Span::new(lo, self.last));
        }
        Ok(self.add(Expr::Int(1 << bits), lo))
    }

    /// The value of a member, which starts at the expression `from`.
    pub(super) fn flag_member(&mut self, name: Name, value: ExprId, from: u32) -> Result<()> {
        let known = self.flag_value(value).and_then(|value| i64::try_from(value).ok());
        let value = match known {
            Some(known) => {
                let span = self.tree.span(value);
                self.tree.exprs[from as usize..].fill(Expr::NoneValue);
                let value = self.add(Expr::Int(known.unsigned_abs()), span.lo);
                self.tree.expr_spans[value.index()] = span;
                value
            }
            None => self.computed_flag(name, value, from)?,
        };
        let members = self.members.as_mut().expect("an enum is being read");
        let number = members.all.len() as u32;
        members.all.push(enums::Member { name, value, written: value, number, known });
        self.show_default(name.sym, value);
        Ok(())
    }

    /// A value that has to be computed.
    fn computed_flag(&mut self, name: Name, value: ExprId, from: u32) -> Result<ExprId> {
        if let Expr::Tuple(_) = self.tree[value] {
            return unsupported("a flag with a tuple as its value is", self.tree.span(value));
        }
        self.library_file(Source::FUNCTIONS)?;
        let span = self.tree.span(value);
        let callee = self.of_library(Source::FUNCTIONS, "_flag_start");
        let value = self.call_with(callee, &[value], span.lo);
        self.tree.expr_spans[value.index()] = span;
        self.keep_value(name, value, from)
    }

    /// The value of an expression with nothing but numbers.
    pub(super) fn flag_value(&self, value: ExprId) -> Option<i128> {
        Some(match self.tree[value] {
            Expr::Int(value) => value.into(),
            Expr::Unary(op, inner) => {
                let inner = self.flag_value(inner)?;
                match op {
                    UnaryOp::Neg => -inner,
                    UnaryOp::Pos => inner,
                    UnaryOp::Invert => !inner,
                    UnaryOp::Not => return None,
                }
            }
            Expr::Binary(op, left, right) => {
                let (left, right) = (self.flag_value(left)?, self.flag_value(right)?);
                let small = || u32::try_from(right).ok().filter(|&right| right < 64);
                let found = match op {
                    BinaryOp::Add => left + right,
                    BinaryOp::Sub => left - right,
                    BinaryOp::Mul => left.checked_mul(right)?,
                    BinaryOp::Pow => left.checked_pow(small()?)?,
                    BinaryOp::And => left & right,
                    BinaryOp::Or => left | right,
                    BinaryOp::Xor => left ^ right,
                    BinaryOp::Shl => left.checked_mul(1 << small()?)?,
                    BinaryOp::Shr => left >> small()?,
                    _ => return None,
                };
                Some(found).filter(|found| found.unsigned_abs() < 1 << 64)?
            }
            _ => return None,
        })
    }

    /// Gives a negative value the bits of all others that it has.
    pub(super) fn settle_flags(&mut self, members: &mut Members) -> Result<Bits> {
        let boundary = members.boundary.expect("it is a flag");
        let known: Option<Vec<i64>> = members.all.iter().map(|member| member.known).collect();
        let Some(known) = known else {
            let negative = members.all.iter().find(|member| member.known.is_some_and(|value| value < 0));
            if let Some(member) = negative {
                let what = "a negative value next to one that has to be computed is";
                return unsupported(what, self.tree.span(member.value));
            }
            if members.checks.is_unique {
                let member = members.all.iter().find(|member| member.known.is_none()).expect("there is one");
                let what = "`@unique` for a value that has to be computed is";
                return unsupported(what, self.tree.span(member.value));
            }
            return Ok(Bits { known: None, boundary });
        };
        let given = known.iter().filter(|&&value| value >= 0).fold(0, |all, value| all | value);
        for member in &mut members.all {
            let value = member.known.map(|value| if value < 0 { value & given } else { value }).expect("all are known");
            member.known = Some(value);
            self.tree.exprs[member.value.index()] = Expr::Int(value as u64);
        }
        if members.checks.is_unique {
            for (at, member) in members.all.iter().enumerate() {
                if let Some(first) = members.all[..at].iter().find(|first| first.known == member.known) {
                    return Err(self.not_unique(member.name, first.name));
                }
            }
        }
        let values = || members.all.iter().filter_map(|member| member.known).map(|value| value as u64);
        let all = values().fold(0, |all, value| all | value);
        let single = values().filter(|&value| is_single(value)).fold(0, |all, value| all | value);
        Ok(Bits { known: Some((all, single)), boundary })
    }

    pub(super) fn list_expr(&mut self, items: &[ExprId], at: u32) -> ExprId {
        let start = self.tree.items.len() as u32;
        self.tree.items.extend_from_slice(items);
        self.add(Expr::List(List { start, len: items.len() as u32 }), at)
    }

    fn flag_values(&mut self, members: &Members, at: u32) -> ExprId {
        let values: Vec<ExprId> = members.all.iter().map(|member| self.value_again(member.value)).collect();
        self.list_expr(&values, at)
    }

    /// All bits that a member has.
    fn all_flags(&mut self, members: &Members, bits: Bits, at: u32) -> ExprId {
        match bits.known {
            Some((all, _)) => self.add(Expr::Int(all), at),
            None => {
                let values = self.flag_values(members, at);
                self.flag_call("_flag_all", &[values], at)
            }
        }
    }

    /// Those that a member has on its own, in the order of the members.
    fn single_flags(&mut self, members: &Members, bits: Bits, at: u32) -> ExprId {
        if bits.known.is_none() {
            let values = self.flag_values(members, at);
            return self.flag_call("_flag_singles", &[values], at);
        }
        let values: Vec<ExprId> =
            self.single_values(members).into_iter().map(|value| self.add(Expr::Int(value), at)).collect();
        self.list_expr(&values, at)
    }

    fn single_values(&self, members: &Members) -> Vec<u64> {
        let mut found = vec![];
        for value in members.all.iter().filter_map(|member| member.known).map(|value| value as u64) {
            if is_single(value) && !found.contains(&value) {
                found.push(value);
            }
        }
        found
    }

    fn flag_call(&mut self, name: &'a str, values: &[ExprId], at: u32) -> ExprId {
        let callee = self.of_library(Source::FUNCTIONS, name);
        self.call_with(callee, values, at)
    }

    /// A dictionary for a flag with its own `_missing_`. It starts with the values of all members, or
    /// with nothing.
    pub(super) fn flag_table(&mut self, class: Name, members: &Members, is_known: bool) -> ExprId {
        let (from, at) = (self.tree.exprs.len() as u32, class.at);
        let values = if is_known { self.flag_values(members, at) } else { self.list_expr(&[], at) };
        let table = self.flag_call("_flag_table", &[values], at);
        self.keep_for_all(class, table, from)
    }

    /// The member with a value, once the bits that no member has are looked at.
    fn checked_flag(&mut self, class: Name, members: &Members, bits: Bits, value: ExprId) -> ExprId {
        let value = self.checked_bits(class, members, bits, value);
        self.call_with(class.sym, &[value], class.at)
    }

    fn checked_bits(&mut self, class: Name, members: &Members, bits: Bits, value: ExprId) -> ExprId {
        let at = class.at;
        let mut value = value;
        let all = self.all_flags(members, bits, at);
        if bits.boundary == Boundary::Keep {
            return self.flag_call("_flag_kept", &[value, all], at);
        }
        let single = match bits.known {
            Some((_, single)) => self.add(Expr::Int(single), at),
            None => {
                let values = self.single_flags(members, bits, at);
                self.flag_call("_flag_all", &[values], at)
            }
        };
        if bits.boundary == Boundary::Conform {
            return self.flag_call("_flag_conform", &[value, all, single], at);
        }
        let name = self.text(self.tree.name(class).into(), at);
        value = self.flag_call("_flag_strict", &[value, all, single, name], at);
        if !bits.are_all_named() {
            let values = self.flag_values(members, at);
            let name = self.text(self.tree.name(class).into(), at);
            value = self.flag_call("_flag_whole", &[value, values, name], at);
        }
        value
    }

    /// Adds the methods of a flag that its class doesn't have itself. If it has a `_missing_`, that
    /// has a say in what the operators give, and `missing` is what finds a member then.
    pub(super) fn flag_methods(
        &mut self,
        class: Name,
        members: &Members,
        bits: Bits,
        index: Name,
        (own, usual): (&[Sym], &[(Sym, Sym)]),
        missing: Option<(Sym, FoundFlags)>,
    ) -> Result<()> {
        let at = class.at;
        let is_number = members.like != Like::Nothing;
        let mut wanted = METHODS.to_vec();
        wanted.extend(OPERATORS);
        if is_number {
            wanted.extend([Sym::RIGHT_OR, Sym::RIGHT_AND, Sym::RIGHT_XOR]);
        }
        let wanted = wanted.into_iter().filter(|name| !own.contains(name)).map(|name| (name, name));
        let wanted: Vec<(Sym, Sym)> = wanted.chain(usual.iter().copied()).collect();
        for (name, sym) in wanted {
            let made = self.start_made(sym, at);
            let itself = Name { sym: self.tree.symbols.fresh("self"), at };
            let other = Name { sym: self.tree.symbols.fresh("other"), at };
            let mut params = vec![Param { name: itself, ty: None, default: None, given: Given::ByPlaceOrName }];
            let takes_other = name == Sym::CONTAINS || name.is_operator();
            if takes_other {
                let ty = if is_number && name != Sym::CONTAINS { Sym::of(Builtin::Int) } else { class.sym };
                let ty = Some(self.add(Expr::Name(ty), at));
                params.push(Param { name: other, ty, default: None, given: Given::ByPlaceOrName });
            }
            let returns = match name {
                Sym::NAME => {
                    let text = self.add(Expr::Name(Sym::of(Builtin::Str)), at);
                    let nothing = self.add(Expr::NoneValue, at);
                    self.add(Expr::Binary(BinaryOp::Or, text, nothing), at)
                }
                Sym::VALUE | Sym::LEN => self.add(Expr::Name(Sym::of(Builtin::Int)), at),
                Sym::REPR | Sym::STR => self.add(Expr::Name(Sym::of(Builtin::Str)), at),
                Sym::BOOL | Sym::CONTAINS => self.add(Expr::Name(Sym::of(Builtin::Bool)), at),
                Sym::ITER => {
                    let object = self.add(Expr::Name(Sym::ITER), at);
                    let item = self.add(Expr::Name(class.sym), at);
                    self.add(Expr::Item { object, index: item }, at)
                }
                _ => self.add(Expr::Name(class.sym), at),
            };
            let exprs = self.tree.exprs.len() as u32;
            if name == Sym::ITER {
                self.each_flag(class, |this| {
                    let value = this.value_of(itself, index);
                    let singles = this.single_flags(members, bits, at);
                    let all = this.all_flags(members, bits, at);
                    this.flag_call("_flag_parts", &[value, singles, all], at)
                });
            } else if let (Sym::INVERT, Some((find, found))) = (name, missing) {
                self.invert_once(class, (members, bits), (itself, index), find, found);
            } else {
                let id = self.open();
                let value = self.value_of(itself, index);
                let result = match name {
                    Sym::NAME => {
                        let texts = members.all.iter().map(|member| self.tree.name(member.name)).collect::<Vec<_>>();
                        let texts: Vec<ExprId> = texts.into_iter().map(|text| self.text(text.into(), at)).collect();
                        let texts = self.list_expr(&texts, at);
                        let values = self.flag_values(members, at);
                        self.flag_call("_flag_name", &[value, texts, values], at)
                    }
                    Sym::VALUE => value,
                    Sym::STR if is_number => self.call_with(Sym::of(Builtin::Str), &[value], at),
                    Sym::STR | Sym::REPR => {
                        let object = self.add(Expr::Name(itself.sym), at);
                        let own = self.add(Expr::Attribute { object, name: Sym::NAME }, at);
                        let text = self.text(self.tree.name(class).into(), at);
                        let callee = if name == Sym::STR { "_flag_str" } else { "_flag_repr" };
                        self.flag_call(callee, &[text, own, value], at)
                    }
                    Sym::BOOL => {
                        let zero = self.add(Expr::Int(0), at);
                        self.add(Expr::Compare(CompareOp::Ne, value, zero), at)
                    }
                    Sym::LEN => self.flag_call("_flag_len", &[value], at),
                    Sym::CONTAINS => {
                        let part = self.value_of(other, index);
                        let both = self.add(Expr::Binary(BinaryOp::And, value, part), at);
                        let part = self.value_of(other, index);
                        self.add(Expr::Compare(CompareOp::Eq, both, part), at)
                    }
                    Sym::INVERT => {
                        let others = self.other_bits(members, bits, value, at);
                        match bits.boundary {
                            Boundary::Strict | Boundary::Conform => self.call_with(class.sym, &[others], at),
                            Boundary::Keep => self.checked_flag(class, members, bits, others),
                        }
                    }
                    _ => {
                        let op = match name {
                            Sym::OR | Sym::RIGHT_OR => BinaryOp::Or,
                            Sym::AND | Sym::RIGHT_AND => BinaryOp::And,
                            _ => BinaryOp::Xor,
                        };
                        let right = match is_number {
                            true => self.add(Expr::Name(other.sym), at),
                            false => self.value_of(other, index),
                        };
                        let both = self.add(Expr::Binary(op, value, right), at);
                        // Two members never have a bit that no member has.
                        let is_safe = !is_number && (bits.boundary != Boundary::Strict || bits.are_all_named());
                        match missing {
                            Some((find, _)) => self.call_with(find, &[both], at),
                            None if is_safe => self.call_with(class.sym, &[both], at),
                            None => self.checked_flag(class, members, bits, both),
                        }
                    }
                };
                self.close(id, StmtKind::Return(Some(result)));
            }
            let is_property = [Sym::NAME, Sym::VALUE].contains(&name);
            let kind = if is_property { MethodKind::Property } else { MethodKind::Object };
            self.end_made(made, &params, returns, exprs, Some(kind));
        }
        Ok(())
    }

    /// `~value`, only with bits that are members unless all are kept.
    fn other_bits(&mut self, members: &Members, bits: Bits, value: ExprId, at: u32) -> ExprId {
        let others = self.add(Expr::Unary(UnaryOp::Invert, value), at);
        let single = match (bits.boundary, bits.known) {
            (Boundary::Keep, _) => return others,
            (_, Some((_, single))) => self.add(Expr::Int(single), at),
            (_, None) => {
                let single = self.single_flags(members, bits, at);
                self.flag_call("_flag_all", &[single], at)
            }
        };
        self.add(Expr::Binary(BinaryOp::And, others, single), at)
    }

    /// The body of `__invert__` for a flag with its own `_missing_`. Each member remembers what that
    /// gave for it.
    fn invert_once(
        &mut self,
        class: Name,
        (members, bits): (&Members, Bits),
        (itself, index): (Name, Name),
        find: Sym,
        found: FoundFlags,
    ) {
        let at = class.at;
        self.return_known(class, found.inverted, |this| this.value_of(itself, index));
        // `other = find(~self.index)`, `return Access(_flag_noted(...))`
        let (id, other) = (self.open(), Name { sym: self.tree.symbols.fresh("other"), at });
        let value = self.value_of(itself, index);
        let others = self.other_bits(members, bits, value, at);
        let value = self.call_with(find, &[others], at);
        self.close(id, StmtKind::Assign { target: other, value });
        let id = self.open();
        let table = self.value_again(found.inverted);
        let (value, other) = (self.value_of(itself, index), self.value_of(other, index));
        let result = self.flag_call("_flag_noted", &[table, value, other], at);
        let object = self.call_with(class.sym, &[result], at);
        self.close(id, StmtKind::Return(Some(object)));
    }

    /// `known = _flag_known(table, value)`, and then `if known >= 0: return Access(known)`
    fn return_known(&mut self, class: Name, table: ExprId, value: impl FnOnce(&mut Self) -> ExprId) {
        let at = class.at;
        let (id, known) = (self.open(), Name { sym: self.tree.symbols.fresh("known"), at });
        let table = self.value_again(table);
        let value = value(self);
        let value = self.flag_call("_flag_known", &[table, value], at);
        self.close(id, StmtKind::Assign { target: known, value });
        let id = self.open();
        let left = self.add(Expr::Name(known.sym), at);
        let zero = self.add(Expr::Int(0), at);
        let test = self.add(Expr::Compare(CompareOp::Ge, left, zero), at);
        let inner = self.open();
        let value = self.add(Expr::Name(known.sym), at);
        let object = self.call_with(class.sym, &[value], at);
        self.close(inner, StmtKind::Return(Some(object)));
        self.close(id, StmtKind::If { test, other: self.next_stmt() });
    }

    /// What `_missing_` takes: what is written there, or anything.
    fn taken_by_missing(&mut self, of: &Enum, name: &'static str, at: u32) -> Param {
        let ty = match of.missing.and_then(|missing| missing.takes) {
            Some(ty) => self.type_again(ty),
            None => self.add(Expr::Name(Sym::OBJECT), at),
        };
        let name = Name { sym: self.tree.symbols.fresh(name), at };
        Param { name, ty: Some(ty), default: None, given: Given::ByPlaceOrName }
    }

    /// The functions that find a member by its value for a flag with its own `_missing_`: the one
    /// that asks that, and what `super()._missing_` does.
    fn find_with_missing(&mut self, class: Name, of: &Enum, bits: Bits, found: FoundFlags) -> Result<()> {
        let at = class.at;
        let made = self.start_made(found.usual, at);
        let param = self.taken_by_missing(of, "value", at);
        let returns = self.add(Expr::Name(class.sym), at);
        let exprs = self.tree.exprs.len() as u32;
        // `bits = _flag_number(value, "Access")`
        let (id, number) = (self.open(), Name { sym: self.tree.symbols.fresh("bits"), at });
        let value = self.add(Expr::Name(param.name.sym), at);
        let name = self.text(self.tree.name(class).into(), at);
        let value = self.flag_call("_flag_number", &[value, name], at);
        self.close(id, StmtKind::Assign { target: number, value });
        let id = self.open();
        let table = self.value_again(found.known);
        let given = self.add(Expr::Name(number.sym), at);
        let value = self.add(Expr::Name(number.sym), at);
        let value = self.checked_bits(class, &of.members, bits, value);
        let all = self.all_flags(&of.members, bits, at);
        let value = self.flag_call("_flag_found", &[table, given, value, all], at);
        let object = self.call_with(class.sym, &[value], at);
        self.close(id, StmtKind::Return(Some(object)));
        self.end_made(made, &[param], returns, exprs, None);

        let made = self.start_made(of.find, at);
        let param = self.taken_by_missing(of, "value", at);
        let returns = self.add(Expr::Name(class.sym), at);
        let exprs = self.tree.exprs.len() as u32;
        self.return_known(class, found.known, |this| this.add(Expr::Name(param.name.sym), at));
        self.ask_missing(class, of.missing.expect("it has one"), param.name);
        self.end_lookup(class, true, made, param, returns, exprs)
    }

    /// `self.index`
    fn value_of(&mut self, object: Name, index: Name) -> ExprId {
        let object = self.add(Expr::Name(object.sym), index.at);
        self.add(Expr::Attribute { object, name: index.sym }, index.at)
    }

    /// `for bit in ...: yield Access(bit)`
    fn each_flag(&mut self, class: Name, items: impl FnOnce(&mut Self) -> ExprId) {
        let at = class.at;
        let id = self.open();
        let items = items(self);
        let target = Name { sym: self.tree.symbols.fresh("bit"), at };
        let inner = self.open();
        let bit = self.add(Expr::Name(target.sym), at);
        let object = self.call_with(class.sym, &[bit], at);
        self.close(inner, StmtKind::Yield(object));
        self.close(id, StmtKind::For { target, items, other: self.next_stmt() });
        self.yields = true;
    }

    /// The functions that need the class: all members in a list and one after the other, and the
    /// ones that find a member by its value and by its name.
    pub(super) fn after_flags(&mut self, class: Name, of: &Enum) -> Result<()> {
        let (at, members) = (class.at, &of.members);
        let known: Option<Vec<u64>> = members.all.iter().map(|member| member.known.map(|value| value as u64)).collect();
        let known = known.map(|values| {
            let all = values.iter().fold(0, |all, value| all | value);
            (all, values.iter().filter(|&&value| is_single(value)).fold(0, |all, value| all | value))
        });
        let bits = Bits { known, boundary: members.boundary.expect("it is a flag") };

        let made = self.start_made(of.each, at);
        let returns = self.class_item(Sym::ITER, class);
        let exprs = self.tree.exprs.len() as u32;
        self.each_flag(class, |this| this.single_flags(members, bits, at));
        self.end_made(made, &[], returns, exprs, None);

        // `return [*each()]`
        let made = self.start_made(of.list, at);
        let returns = self.class_item(Sym::of(Builtin::List), class);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let each = self.call_with(of.each, &[], at);
        let all = self.call_with(Sym::of(Builtin::List), &[each], at);
        self.close(id, StmtKind::Return(Some(all)));
        self.end_made(made, &[], returns, exprs, None);

        if let Some(found) = of.found {
            self.find_with_missing(class, of, bits, found)?;
        } else {
            let made = self.start_made(of.find, at);
            let given = Name { sym: self.tree.symbols.fresh("value"), at };
            let ty = Some(self.add(Expr::Name(Sym::of(Builtin::Int)), at));
            let param = Param { name: given, ty, default: None, given: Given::ByPlaceOrName };
            let returns = self.add(Expr::Name(class.sym), at);
            let exprs = self.tree.exprs.len() as u32;
            let id = self.open();
            let value = self.add(Expr::Name(given.sym), at);
            let object = self.checked_flag(class, members, bits, value);
            self.close(id, StmtKind::Return(Some(object)));
            self.end_made(made, &[param], returns, exprs, None);
        }

        // Every object of the class is in it, also a combined one.
        let made = self.start_made(of.has, at);
        let given = Name { sym: self.tree.symbols.fresh("member"), at };
        let ty = Some(self.add(Expr::Name(class.sym), at));
        let param = Param { name: given, ty, default: None, given: Given::ByPlaceOrName };
        let returns = self.add(Expr::Name(Sym::of(Builtin::Bool)), at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let yes = self.add(Expr::Bool(true), at);
        self.close(id, StmtKind::Return(Some(yes)));
        self.end_made(made, &[param], returns, exprs, None);
        Ok(())
    }

    /// `list[Access]`
    pub(super) fn class_item(&mut self, of: Sym, class: Name) -> ExprId {
        let object = self.add(Expr::Name(of), class.at);
        let index = self.add(Expr::Name(class.sym), class.at);
        self.add(Expr::Item { object, index }, class.at)
    }
}

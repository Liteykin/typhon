//! `class Color(Enum)`. An object of it is only a number: `Color.RED` stands for `Color(0)` of a
//! data class with one attribute, which never needs any memory. Everything else that Python knows
//! about a member is a function that the parser adds: its name, its value, and how it looks.

use super::enum_init::Init;
use super::flags::Boundary;
use super::overloads::Again;
use super::*;

pub(super) struct Member {
    pub name: Name,
    pub value: ExprId,
    /// The same as it is written.
    pub written: ExprId,
    /// The number of its object. Several names can have the same one.
    pub number: u32,
    /// The value of a flag, if nothing has to be computed for it.
    pub known: Option<i64>,
}

/// What `@unique` and `@verify(...)` ask of the members.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Checks {
    pub is_unique: bool,
    /// No number between the smallest and the largest is left out.
    pub is_continuous: bool,
    /// Each bit of a member with several has a name.
    pub has_names: bool,
}

/// An enum whose members are being read.
pub(super) struct Members {
    pub like: Like,
    /// The type that all values have, if somebody wrote it down.
    ty: Option<ExprId>,
    pub all: Vec<Member>,
    pub checks: Checks,
    /// It is a `Flag` or an `IntFlag`.
    pub boundary: Option<Boundary>,
    /// `ReprEnum` is a base: `auto()` counts, even if the members are texts.
    pub counts: bool,
}

/// An enum that is complete, and the functions of it that nobody can mention.
pub(super) struct Enum {
    name: Sym,
    pub members: Members,
    /// A list of all members, and the same one after the other.
    pub list: Sym,
    pub each: Sym,
    /// `Color(1)` and `Color["RED"]`, which only exist if somebody uses exceptions.
    pub find: Sym,
    by_name: Sym,
    /// `color in Color`, for flags.
    pub has: Sym,
    /// All members by their names, which only exists if the program mentions `__members__`.
    named: Sym,
    pub missing: Option<Missing>,
    /// What a flag with its own `_missing_` needs for that.
    pub found: Option<FoundFlags>,
    init: Option<Init>,
    /// Everything that the parser added to it.
    exprs: (u32, u32),
    /// The first statement of that.
    stmts: StmtId,
}

/// All enums of a program.
struct Enums {
    all: Vec<Enum>,
    /// The names in order, each with the place of its enum in `all`.
    names: Vec<(u32, usize)>,
}

impl Enums {
    fn new(all: Vec<Enum>) -> Enums {
        let mut names: Vec<_> = all.iter().enumerate().map(|(at, of)| (of.name.0, at)).collect();
        names.sort_unstable();
        Enums { all, names }
    }

    fn named(&self, name: Sym) -> Option<&Enum> {
        let &(found, at) = self.names.get(self.names.partition_point(|of| of.0 < name.0))?;
        (found == name.0).then(|| &self.all[at])
    }
}

/// The method that an enum asks about a value without a member.
#[derive(Clone, Copy)]
pub(super) struct Missing {
    /// The type of what it takes. Without a type, it takes anything.
    pub takes: Option<ExprId>,
    gives: Found,
}

/// Python only asks `_missing_` of a flag for a value that it doesn't know yet.
#[derive(Clone, Copy)]
pub(super) struct FoundFlags {
    /// A dictionary with the known values.
    pub known: ExprId,
    /// A dictionary with what `~` gave for a value.
    pub inverted: ExprId,
    /// What `super()._missing_(value)` calls.
    pub usual: Sym,
}

#[derive(Clone, Copy, PartialEq)]
enum Found {
    Nothing,
    /// A member or `None`.
    Member,
    Anything,
}

impl Enum {
    fn member(&self, name: Sym) -> Option<&Member> {
        self.members.all.iter().find(|member| member.name.sym == name)
    }

    /// How Python writes the class.
    /// What `Color(...)` gets for the object of a member.
    fn number_of(&self, tree: &Tree, member: &Member) -> Expr {
        match self.members.boundary {
            Some(_) => tree[member.value],
            None => Expr::Int(member.number.into()),
        }
    }

    fn shown(&self, tree: &Tree) -> String {
        let kind = if self.members.boundary.is_some() { "flag" } else { "enum" };
        format!("<{kind} '{}'>", tree.symbols.name(self.name))
    }

    /// The name of the first member with the value that the object of a flag is made from.
    fn name_of(&self, value: Expr) -> Option<Name> {
        let Expr::Int(value) = value else { return None };
        let mut members = self.members.all.iter().filter(|_| self.members.boundary.is_some());
        members.find(|member| member.known == Some(value as i64)).map(|member| member.name)
    }
}

/// A function that nobody wrote, while the parser adds it.
pub(super) struct Made {
    id: StmtId,
    pub number: u32,
    name: Name,
    outer: closures::Outer,
    stmts: StmtId,
}

/// What a lookup compares with.
enum Test {
    Value(ExprId),
    Name(Name),
}

const NO_ARGS: List = List { start: 0, len: 0 };

/// What a value looks like, as far as that can be seen before it has a type.
#[derive(Clone, PartialEq)]
pub(super) enum Looks {
    Is(Builtin),
    Nothing,
    Tuple(Vec<Looks>),
}

impl Members {
    pub fn declared(&self) -> Option<ExprId> {
        self.ty
    }

    pub fn new(like: Like, ty: Option<ExprId>, boundary: Option<Boundary>, checks: Checks) -> Members {
        Members { like, ty, all: vec![], checks, boundary, counts: false }
    }

    /// Whether nothing says yet what the values are.
    pub fn is_unknown(&self) -> bool {
        let is_nothing = self.like == Like::Nothing && self.ty.is_none() && self.boundary.is_none();
        is_nothing && self.all.is_empty()
    }

    /// The first name and the value of each object.
    fn objects(&self) -> Vec<(Name, ExprId)> {
        let mut objects = vec![];
        for member in &self.all {
            if objects.len() == member.number as usize {
                objects.push((member.name, member.value));
            }
        }
        objects
    }
}

impl<'a> Parser<'a> {
    /// What `_missing_` can return, as far as its type says that right away.
    fn given_by_missing(&self, class: Sym, returns: Option<ExprId>) -> Found {
        let is_above = |name: Sym| {
            let own = self.class.expect("an enum is being read");
            let classes = Bases::line(&self.tree, own).into_iter().filter_map(|c| self.tree.classes.get(c as usize));
            name == class || classes.into_iter().any(|above| above.name.sym == name)
        };
        let (mut open, mut result) = (Vec::from_iter(returns), Found::Nothing);
        if open.is_empty() {
            return Found::Anything;
        }
        while let Some(ty) = open.pop() {
            match self.tree[ty] {
                Expr::NoneValue => {}
                Expr::Name(name) if is_above(name) => result = Found::Member,
                Expr::Binary(BinaryOp::Or, either, other) => open.extend([either, other]),
                _ => return Found::Anything,
            }
        }
        result
    }

    /// `super()._missing_(value)` is `None`, unless a base has one too. For a flag, it calls `usual`.
    fn settle_missing(&mut self, exprs: (u32, u32), usual: Option<Sym>) {
        for id in exprs.0 as usize..exprs.1 as usize {
            if let Expr::Method { name, args: List { start, len: 2 } } = self.tree.exprs[id]
                && self.tree.symbols.name(name) == "_missing_"
                && let [object, value] = [start, start + 1].map(|at| self.tree.args[at as usize].value)
                && let Expr::Call { callee, args: List { len: 0, .. } } = self.tree[object]
                && callee == Sym::of(Builtin::Super)
                && (usual.is_some() || matches!(self.tree[value], Expr::Name(_)))
            {
                self.tree.exprs[id] = match usual {
                    Some(callee) => Expr::Call { callee, args: List { start: start + 1, len: 1 } },
                    None => Expr::NoneValue,
                };
                self.tree.exprs[object.index()] = Expr::NoneValue;
            }
        }
    }

    /// Lets `super().__str__()` in the methods of an enum call what it would have without its own
    /// `__str__`. Returns those methods, and what each of them is called. `above` has the names of
    /// the methods that come from other bases.
    fn usual_methods(&mut self, first: u32, above: &[Sym], members: &Members) -> Result<Vec<(Sym, Sym)>> {
        let is_open = members.all.is_empty();
        let mut found: Vec<(Sym, Sym)> = vec![];
        for number in first as usize..self.tree.functions.len() {
            let function = self.tree.functions[number];
            let is_method = matches!(function.kind, MethodKind::Object | MethodKind::Property);
            let Some(own) = self.tree.params(&function).first().filter(|_| is_method) else { continue };
            let own = own.name.sym;
            for id in function.exprs.0 as usize..function.exprs.1 as usize {
                let Expr::Method { name, args } = self.tree.exprs[id] else { continue };
                let object = self.tree.args[args.start as usize].value;
                let is_super = matches!(self.tree[object], Expr::Call { callee, args: List { len: 0, .. } } if callee == Sym::of(Builtin::Super));
                let text = self.tree.symbols.name(name);
                if !is_super || above.contains(&name) || !(text.starts_with("__") && text.ends_with("__")) {
                    continue;
                }
                let is_known = match members.boundary {
                    // Python looks at the built-in type first, but only right below it.
                    _ if [Sym::REPR, Sym::STR].contains(&name) => {
                        !members.like.is_mixed() || !is_open && !self.has_open_base()
                    }
                    Some(_) => flags::METHODS.contains(&name) || flags::OPERATORS.contains(&name),
                    None if [Sym::LT, Sym::LE, Sym::GT, Sym::GE].contains(&name) => members.like != Like::Nothing,
                    None => name == Sym::HASH,
                };
                if !is_known {
                    let title = format!("`super().{text}` in an enum is");
                    return unsupported(&title, self.tree.span(ExprId::new(id)));
                }
                let usual = match found.iter().find(|known| known.0 == name) {
                    // No member has this class itself.
                    _ if is_open => name,
                    Some(known) => known.1,
                    None => {
                        let usual = self.tree.symbols.fresh("usual");
                        found.push((name, usual));
                        usual
                    }
                };
                self.tree.exprs[object.index()] = Expr::Name(own);
                self.tree.exprs[id] = Expr::Method { name: usual, args };
            }
        }
        Ok(found)
    }

    /// `RED = 1`, from the `=` on.
    pub(super) fn enum_member(&mut self, name: Name) -> Result<()> {
        let text = self.tree.name(name);
        if text.starts_with('_') && text.ends_with('_') {
            return unsupported(&format!("`{text}` in an enum is"), self.tree.name_span(name));
        }
        self.advance();
        let is_marked = self.helper(self.tok.sym) == Some(Helper::Member(true)) && self.ahead.kind == Kind::OpenParen;
        if is_marked {
            self.advance();
            self.advance();
        }
        let lo = self.tok.lo;
        let from = self.tree.exprs.len() as u32;
        let value = if self.is(Kind::Name) && self.ahead.kind == Kind::OpenParen && self.is_auto(self.tok.sym) {
            self.advance();
            self.advance();
            self.expect(Kind::CloseParen)?;
            self.next_value(name, lo)?
        } else if is_marked {
            self.expression()?
        } else {
            self.expression_list()?
        };
        if is_marked {
            self.expect(Kind::CloseParen)?;
        }
        self.keep_member(name, value, from)?;
        self.end_of_member()
    }

    /// Whether `= nonmember(...)` follows.
    pub(super) fn is_no_member(&self) -> bool {
        self.ahead.kind == Kind::Name && self.helper(self.ahead.sym) == Some(Helper::Member(false))
    }

    /// `@verify(UNIQUE, CONTINUOUS)`, from the bracket on.
    pub(super) fn verified(&mut self, checks: &mut Checks) -> Result<()> {
        let file = self.source.module("builtins.checks").expect("the library has it");
        let [unique, continuous, named] =
            ["UNIQUE", "CONTINUOUS", "NAMED_FLAGS"].map(|name| self.of_library(file, name));
        self.expect(Kind::OpenParen)?;
        while !self.eat(Kind::CloseParen) {
            let first = self.tok;
            let name = self.name("`UNIQUE`, `CONTINUOUS` or `NAMED_FLAGS`")?;
            let found = self.of_module(first)?;
            let mut check = if self.last == first.hi { self.meaning(name.sym) } else { found.sym };
            if self.eat(Kind::Dot) {
                let member = self.advance();
                check = self.of_library(file, self.tree.symbols.name(member.sym));
            }
            match check {
                check if check == unique => checks.is_unique = true,
                check if check == continuous => checks.is_continuous = true,
                check if check == named => checks.has_names = true,
                _ => return unsupported("this argument of `verify` is", Span::new(first.lo, self.last)),
            }
            if !self.eat(Kind::Comma) && !self.is(Kind::CloseParen) {
                return self.unexpected("`)`");
            }
        }
        Ok(())
    }

    /// What `@verify(CONTINUOUS, NAMED_FLAGS)` asks for.
    fn check_members(&self, class: Name, members: &Members) -> Result<()> {
        let Checks { is_continuous, has_names, .. } = members.checks;
        if !is_continuous && !has_names {
            return Ok(());
        }
        let is_flag = members.boundary.is_some();
        let value_of = |member: &Member| match member.known {
            Some(value) => Some(value),
            None => self.flag_value(member.value).and_then(|value| i64::try_from(value).ok()),
        };
        let Some(values) = members.all.iter().map(value_of).collect::<Option<Vec<i64>>>() else {
            return unsupported("`@verify` for a value that isn't a plain number is", self.tree.name_span(class));
        };
        let is_named = |value: i64| values.contains(&value);
        let missing = if is_flag {
            let single = values.iter().filter(|value| value.count_ones() == 1 && **value > 0);
            let (low, high) = single.fold((i64::MAX, 0), |(low, high), &value| (low.min(value), high.max(value)));
            let bits = (0..63).map(|bit| 1 << bit);
            bits.filter(|&bit| is_continuous && low < bit && bit < high && !is_named(bit)).take(4).collect::<Vec<i64>>()
        } else {
            let (low, high) = (values.iter().min(), values.iter().max());
            let between = low.zip(high).map_or(1..1, |(&low, &high)| low.saturating_add(1)..high);
            between.filter(|&value| is_continuous && !is_named(value)).take(4).collect()
        };
        if !missing.is_empty() {
            let shown: Vec<String> = missing.iter().map(|value| format!("{value}")).collect();
            let title = format!("`{}` leaves out {}", self.tree.name(class), shown.join(", "));
            let problem = Diagnostic::new("E0304", title, self.tree.name_span(class), "");
            return Err(Box::new(problem.help("`CONTINUOUS` allows no gap between the smallest and the largest")));
        }
        let has_unnamed = |value: i64| (0..63).any(|bit| value >> bit & 1 == 1 && !is_named(1 << bit));
        let odd = members.all.iter().zip(&values).find(|(_, value)| has_names && is_flag && has_unnamed(**value));
        if let Some((member, _)) = odd {
            let title = format!("`{}` has a bit that no other member has", self.tree.name(member.name));
            let problem = Diagnostic::new("E0304", title, self.tree.name_span(member.name), "");
            return Err(Box::new(problem.help("`NAMED_FLAGS` allows only bits with a name")));
        }
        Ok(())
    }

    /// What `auto()` stands for, which starts at `lo`.
    pub(super) fn next_value(&mut self, name: Name, lo: u32) -> Result<ExprId> {
        if let Some(value) = self.generated(name, lo)? {
            return Ok(value);
        }
        let members = self.members.as_ref().expect("an enum is being read");
        let before: Vec<ExprId> = members.all.iter().map(|member| member.written).collect();
        match members.like {
            _ if members.boundary.is_some() => self.next_flag(lo),
            Like::Text { is_plain: true } if !members.counts => {
                let text = self.tree.name(name).to_lowercase();
                Ok(self.text(text.into(), lo))
            }
            Like::Text { .. } => unsupported("`auto()` for a `str` is", Span::new(lo, self.last)),
            _ => self.next_number(&before, lo),
        }
    }

    /// Adds a member. Its value starts at the expression `from`.
    pub(super) fn keep_member(&mut self, name: Name, value: ExprId, from: u32) -> Result<()> {
        let members = self.members.as_ref().expect("an enum is being read");
        if members.boundary.is_some() {
            return self.flag_member(name, value, from);
        }
        let (like, before) = (members.like, members.all.iter().map(|member| member.written).collect::<Vec<_>>());
        let value = self.whole_value(value);
        let value = if like == Like::Float { self.as_float(value) } else { value };
        // Python compares the values: `1`, `1.0` and `True` are the same member.
        let same = before.iter().position(|&other| self.is_same(other, value) == Some(true));
        let members = self.members.as_ref().expect("an enum is being read");
        // Another name for a member whose value has to be computed is a variable.
        let is_kept = |member: &Member| matches!((self.tree[member.value], self.tree[value]), (Expr::Name(a), Expr::Name(b)) if a == b);
        let same = same.or_else(|| members.all.iter().position(is_kept));
        if let Some(same) = same.filter(|_| members.checks.is_unique) {
            return Err(self.not_unique(name, members.all[same].name));
        }
        let (value, written) = match same {
            Some(same) => (members.all[same].value, members.all[same].written),
            None if self.is_plain(value) => (value, value),
            None => (self.keep_value(name, value, from)?, value),
        };
        let members = self.members.as_mut().expect("an enum is being read");
        let next = members.all.iter().map(|member| member.number + 1).max().unwrap_or(0);
        let number = same.map_or(next, |same| members.all[same].number);
        members.all.push(Member { name, value, written, number, known: None });
        self.show_default(name.sym, value);
        Ok(())
    }

    /// `1 << 3` is a constant like `8`.
    fn whole_value(&mut self, value: ExprId) -> ExprId {
        if self.is_plain(value) {
            return value;
        }
        let Some(whole) = self.flag_value(value).and_then(|whole| i64::try_from(whole).ok()) else { return value };
        let span = self.tree.span(value);
        let number = self.add(Expr::Int(whole.unsigned_abs()), span.lo);
        let value = if whole < 0 { self.add(Expr::Unary(UnaryOp::Neg, number), span.lo) } else { number };
        self.tree.expr_spans[value.index()] = span;
        value
    }

    /// Stops the program if two values are only the same once they are computed. Python makes a
    /// single member of those.
    fn tell_apart(&mut self, class: Name, members: &Members) -> Result<()> {
        let at = class.at;
        let mut objects: Vec<&Member> = vec![];
        for member in &members.all {
            if objects.len() == member.number as usize {
                objects.push(member);
            }
        }
        let from = self.tree.exprs.len() as u32;
        let mut pairs = vec![];
        for (index, second) in objects.iter().enumerate() {
            let same = objects[..index].iter().filter(|first| self.is_same(first.written, second.written).is_none());
            pairs.extend(same.map(|first| (first.value, second.value)));
        }
        // The library knows that its own are different.
        if pairs.is_empty() || Source::is_library(self.file) {
            return Ok(());
        }
        let first = self.looks(objects[0].written).filter(|looks| matches!(looks, Looks::Is(_)));
        let are_alike = match members.ty {
            Some(ty) => matches!(self.tree[ty], Expr::Name(sym) if sym.builtin().is_some()),
            None => first.is_some() && objects.iter().all(|member| self.looks(member.written) == first),
        };
        let is_same = if members.like != Like::Nothing || are_alike {
            // `len({A, B, C}) < 3`
            let values: Vec<ExprId> = objects.iter().map(|member| self.value_again(member.value)).collect();
            let start = self.tree.items.len() as u32;
            self.tree.items.extend_from_slice(&values);
            let all = self.add(Expr::Set(List { start, len: values.len() as u32 }), at);
            let count = self.call_with(Sym::of(Builtin::Len), &[all], at);
            let most = self.add(Expr::Int(values.len() as u64), at);
            self.add(Expr::Compare(CompareOp::Lt, count, most), at)
        } else {
            let tests: Vec<ExprId> = pairs
                .into_iter()
                .map(|(first, second)| {
                    let (first, second) = (self.value_again(first), self.value_again(second));
                    self.add(Expr::Compare(CompareOp::Eq, first, second), at)
                })
                .collect();
            match tests[..] {
                [test] => test,
                _ => {
                    let start = self.tree.items.len() as u32;
                    self.tree.items.extend_from_slice(&tests);
                    self.add(Expr::Or(List { start, len: tests.len() as u32 }), at)
                }
            }
        };
        self.library_file(Source::FUNCTIONS)?;
        let callee = self.of_library(Source::FUNCTIONS, "_told_apart");
        let value = self.call_with(callee, &[is_same], at);
        self.keep_for_all(class, value, from);
        Ok(())
    }

    /// `HEAVY = 2` below `float` is `2.0`.
    fn as_float(&mut self, value: ExprId) -> ExprId {
        if self.looks(value) == Some(Looks::Is(Builtin::Float)) {
            return value;
        }
        let at = self.tree.span(value).lo;
        match self.number(value) {
            Some(number) if number < 0.0 => {
                let number = self.add(Expr::Float(-number), at);
                self.add(Expr::Unary(UnaryOp::Neg, number), at)
            }
            Some(number) => self.add(Expr::Float(number), at),
            None => self.call_with(Sym::of(Builtin::Float), &[value], at),
        }
    }

    pub(super) fn not_unique(&self, name: Name, first: Name) -> Box<Diagnostic> {
        let title = format!("`{}` has the same value as `{}`", self.tree.name(name), self.tree.name(first));
        let problem = Diagnostic::new("E0304", title, self.tree.name_span(name), "");
        let problem = problem.also(self.tree.name_span(first), "the first one");
        Box::new(problem.help("`@unique` allows each value only once"))
    }

    /// `_value_: int` says what all values are.
    pub(super) fn enum_value_type(&mut self) -> Result<()> {
        self.advance();
        self.advance();
        let ty = self.annotation()?;
        self.members.as_mut().expect("an enum is being read").ty = Some(ty);
        self.end_of_member()
    }

    /// A value that has to be computed is computed once, where the class is.
    pub(super) fn keep_value(&mut self, name: Name, value: ExprId, from: u32) -> Result<ExprId> {
        let has_type = self
            .members
            .as_ref()
            .is_some_and(|of| of.ty.is_some() || of.like != Like::Nothing || of.boundary.is_some());
        if !has_type && self.looks(value).is_none() {
            let title = format!("the type of the value of `{}` isn't clear here", self.tree.name(name));
            let problem = Diagnostic::new("E0204", title, self.tree.span(value), "");
            let help = "say what all values are at the start of the class, for example `_value_: int`";
            return Err(Box::new(problem.help(help)));
        }
        Ok(self.keep_for_all(name, value, from))
    }

    pub(super) fn keep_for_all(&mut self, name: Name, value: ExprId, from: u32) -> ExprId {
        let span = self.tree.span(value);
        let target = Name { sym: self.tree.symbols.fresh(self.tree.name(name)), at: name.at };
        self.keep_as(target, value, from);
        self.add(Expr::Name(target.sym), span.lo)
    }

    /// Sets a variable that nobody can mention, where the class is.
    pub(super) fn keep_as(&mut self, target: Name, value: ExprId, from: u32) {
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = target.at;
        self.close(id, StmtKind::Assign { target, value });
        self.tree.shared.push(Shared {
            is_default: false,
            name: target,
            target,
            ty: None,
            value,
            is_tuple: false,
            from,
        });
    }

    /// Another expression that says the same type.
    pub(super) fn type_again(&mut self, ty: ExprId) -> ExprId {
        let from = self.tree.first_of(ty);
        let by = self.tree.exprs.len() - from;
        for index in from..=ty.index() {
            let moved = self.tree.exprs[index].moved(|id| ExprId::new(id.index() + by));
            let moved = match moved {
                Expr::Tuple(items) => {
                    let start = self.tree.items.len() as u32;
                    for item in items.range() {
                        let item = self.tree.items[item];
                        self.tree.items.push(ExprId::new(item.index() + by));
                    }
                    Expr::Tuple(List { start, ..items })
                }
                other => other,
            };
            self.tree.exprs.push(moved);
            self.tree.expr_spans.push(self.tree.expr_spans[index]);
        }
        ExprId::new(ty.index() + by)
    }

    /// Whether two values are equal, if that can be said before the program runs.
    fn is_same(&self, a: ExprId, b: ExprId) -> Option<bool> {
        let is_nothing = |value: ExprId| matches!(self.tree[value], Expr::NoneValue);
        match (self.tree[a], self.tree[b]) {
            (Expr::Str(a), Expr::Str(b)) => Some(self.tree.texts[a as usize] == self.tree.texts[b as usize]),
            (Expr::Name(a), Expr::Name(b)) if a == b => Some(true),
            (Expr::Tuple(a), Expr::Tuple(b)) if a.len != b.len => Some(false),
            (Expr::Tuple(a), Expr::Tuple(b)) => {
                let (a, b) = (&self.tree.items[a.range()], &self.tree.items[b.range()]);
                let parts: Vec<Option<bool>> = a.iter().zip(b).map(|(&a, &b)| self.is_same(a, b)).collect();
                match parts.contains(&Some(false)) {
                    true => Some(false),
                    false => parts.into_iter().all(|part| part.is_some()).then_some(true),
                }
            }
            _ if is_nothing(a) || is_nothing(b) => {
                let are_clear = [a, b].into_iter().all(|value| self.looks(value).is_some());
                are_clear.then(|| is_nothing(a) && is_nothing(b))
            }
            _ => match (self.number(a), self.number(b)) {
                (Some(a), Some(b)) => Some(a == b),
                _ => match (self.looks(a)?, self.looks(b)?) {
                    (Looks::Is(a), Looks::Is(b)) if (a == Builtin::Str) == (b == Builtin::Str) => None,
                    _ => Some(false),
                },
            },
        }
    }

    fn number(&self, value: ExprId) -> Option<f64> {
        match self.tree[value] {
            Expr::Float(value) => Some(value),
            Expr::Bool(value) => Some(value as u8 as f64),
            Expr::Unary(UnaryOp::Neg, inner) => self.number(inner).map(|value| -value),
            _ => self.tree.literal_int(value).filter(|value| value.unsigned_abs() < 1 << 53).map(|value| value as f64),
        }
    }

    pub(super) fn looks(&self, value: ExprId) -> Option<Looks> {
        Some(match self.tree[value] {
            Expr::Name(sym) => {
                let kept = self.tree.shared[self.first_shared..].iter().find(|kept| kept.target.sym == sym);
                self.looks(kept?.value)?
            }
            Expr::Int(_) | Expr::HugeInt(_) => Looks::Is(Builtin::Int),
            Expr::Float(_) => Looks::Is(Builtin::Float),
            Expr::Bool(_) | Expr::Compare(..) | Expr::Unary(UnaryOp::Not, _) => Looks::Is(Builtin::Bool),
            Expr::Str(_) => Looks::Is(Builtin::Str),
            Expr::NoneValue => Looks::Nothing,
            Expr::Unary(_, inner) => self.looks(inner)?,
            Expr::Call { callee, args } => match callee.builtin()? {
                Builtin::Max => {
                    let args = self.tree.args[args.range()].iter();
                    let looks: Vec<Looks> = args.map(|arg| self.looks(arg.value)).collect::<Option<_>>()?;
                    looks.iter().all(|other| *other == looks[0]).then(|| looks[0].clone())?
                }
                made @ (Builtin::Int | Builtin::Float | Builtin::Bool | Builtin::Str) => Looks::Is(made),
                Builtin::Len | Builtin::Ord => Looks::Is(Builtin::Int),
                Builtin::Chr | Builtin::Hex | Builtin::Oct | Builtin::Bin | Builtin::Repr => Looks::Is(Builtin::Str),
                _ => return None,
            },
            Expr::Tuple(items) => {
                let items = &self.tree.items[items.range()];
                Looks::Tuple(items.iter().map(|&item| self.looks(item)).collect::<Option<_>>()?)
            }
            Expr::Binary(op, left, right) => match (op, self.looks(left)?, self.looks(right)?) {
                (BinaryOp::Div, ..) => Looks::Is(Builtin::Float),
                (_, left, right) if left == right => left,
                _ => return None,
            },
            _ => return None,
        })
    }

    fn type_of(&mut self, looks: &Looks, at: u32) -> ExprId {
        match looks {
            Looks::Is(builtin) => self.add(Expr::Name(Sym::of(*builtin)), at),
            Looks::Nothing => self.add(Expr::NoneValue, at),
            Looks::Tuple(parts) => {
                let object = self.add(Expr::Name(Sym::of(Builtin::Tuple)), at);
                let parts: Vec<ExprId> = parts.iter().map(|part| self.type_of(part, at)).collect();
                let start = self.tree.items.len() as u32;
                self.tree.items.extend_from_slice(&parts);
                let index = self.add(Expr::Tuple(List { start, len: parts.len() as u32 }), at);
                self.add(Expr::Item { object, index }, at)
            }
        }
    }

    /// The type of the values, or the types that they can have.
    pub(super) fn type_of_values(&mut self, members: &Members, class: Name) -> Result<ExprId> {
        if let Some(ty) = members.ty {
            return Ok(self.type_again(ty));
        }
        let mut all: Vec<Looks> = match members.like {
            Like::Int { .. } => vec![Looks::Is(Builtin::Int)],
            Like::Text { .. } => vec![Looks::Is(Builtin::Str)],
            Like::Float => vec![Looks::Is(Builtin::Float)],
            Like::Nothing if members.boundary.is_some() => vec![Looks::Is(Builtin::Int)],
            Like::Nothing | Like::Tuple | Like::Dict => vec![],
        };
        for member in members.all.iter().filter(|_| members.like == Like::Nothing && members.boundary.is_none()) {
            let looks = self.looks(member.value).expect("its own type was found the same way");
            if !all.contains(&looks) {
                all.push(looks);
            }
        }
        let first = all.first().cloned().unwrap_or(Looks::Is(Builtin::Int));
        let mut ty = self.type_of(&first, class.at);
        for looks in all.iter().skip(1) {
            let other = self.type_of(looks, class.at);
            ty = self.add(Expr::Binary(BinaryOp::Or, ty, other), class.at);
        }
        Ok(ty)
    }

    /// Adds the attribute and the methods of an enum, at the end of its body. `first` is its first
    /// method, `above` has the names of the methods that come from its bases, and `code` is where
    /// its body starts. Returns how many different members there are.
    pub(super) fn end_members(
        &mut self,
        class: Name,
        first: u32,
        fields: &mut Vec<Param>,
        above: &[Sym],
        code: Again<'a>,
    ) -> Result<u32> {
        let mut members = self.members.take().expect("an enum is being read");
        self.settle_generated(first);
        self.declared_by_init(fields);
        // A name without a value isn't a member, and nothing else makes it an attribute.
        fields.clear();
        let (from, stmts) = (self.tree.exprs.len() as u32, self.next_stmt());
        let (at, own_name) = (class.at, self.tree.name(class));
        let own = self.tree.functions[first as usize..].iter().map(|function| function.name.sym);
        let own: Vec<Sym> = own.chain(above.iter().copied()).collect();
        // They change what a member is, or are those of the number or the text that it is.
        let can_have = |function: &&Function| match self.tree.name(function.name) {
            "__str__" | "__repr__" => true,
            "_missing_" => function.kind == MethodKind::Class,
            "value" | "name" | "__init__" | "__new__" => false,
            _ => true,
        };
        if let Some(odd) = self.tree.functions[first as usize..].iter().find(|function| !can_have(function)) {
            let title = format!("`{}` in an enum is", self.tree.name(odd.name));
            return unsupported(&title, self.tree.name_span(odd.name));
        }
        if let Some(&odd) = above.iter().find(|name| [Sym::NAME, Sym::VALUE].contains(name)) {
            let title = format!("a base of an enum with its own `{}` is", self.tree.symbols.name(odd));
            return unsupported(&title, self.tree.name_span(class));
        }
        let functions = ["list", "each", "find", "by_name", "has", "named"];
        let [list, each, find, by_name, has, named] = functions.map(|text| self.tree.symbols.fresh(text));
        let missing = (first as usize..self.tree.functions.len())
            .find(|&number| self.tree.name(self.tree.functions[number].name) == "_missing_");
        let usual = members.boundary.is_some().then(|| self.tree.symbols.fresh("usual"));
        let missing = missing.map(|number| {
            let function = self.tree.functions[number];
            self.settle_missing(function.exprs, usual);
            let takes = self.tree.params(&function).get(1).and_then(|param| param.ty);
            Missing { takes, gives: self.given_by_missing(class.sym, function.returns) }
        });
        let usual_methods = self.usual_methods(first, above, &members)?;
        self.check_members(class, &members)?;
        if members.all.is_empty() {
            if self.init.take().is_some() {
                return unsupported("`__init__` in an enum without members is", self.tree.name_span(class));
            }
            self.end_open(class, first, &members, code, &own)?;
            let (each, exprs) = (list, (from, from));
            let name = class.sym;
            self.enums.push(Enum {
                name,
                members,
                list,
                each,
                find,
                by_name,
                has,
                named,
                missing: None,
                found: None,
                init: None,
                exprs,
                stmts,
            });
            return Ok(0);
        }
        self.note_values(&members, class)?;
        if members.boundary.is_none() {
            self.tell_apart(class, &members)?;
        }
        let ty = self.add(Expr::Name(Sym::of(Builtin::Int)), at);
        let index = Name { sym: self.tree.symbols.fresh("index"), at };
        fields.push(Param { name: index, ty: Some(ty), default: None, given: Given::ByPlaceOrName });

        let mut init = self.init.take();
        if let Some(init) = &mut init {
            self.properties_of_init(init, &members, index, &own)?;
        }
        let objects = members.objects();
        let is_flag = members.boundary.is_some();
        let mut found = None;
        if let Some(usual) = usual {
            self.library_file(Source::FUNCTIONS)?;
            self.need_prelude()?;
            let bits = self.settle_flags(&mut members)?;
            if missing.is_some() {
                let [known, inverted] = [true, false].map(|is_known| self.flag_table(class, &members, is_known));
                found = Some(FoundFlags { known, inverted, usual });
            }
            let wanted = (&own[..], &usual_methods[..]);
            self.flag_methods(class, &members, bits, index, wanted, found.map(|found| (find, found)))?;
        }
        let mut wanted = vec![];
        if !is_flag {
            let names = [Sym::NAME, Sym::VALUE, Sym::REPR, Sym::STR].into_iter().filter(|name| !own.contains(name));
            wanted.extend(names.map(|name| (name, name)));
            wanted.extend(usual_methods.iter().filter(|(name, _)| [Sym::REPR, Sym::STR].contains(name)));
        }
        for (name, sym) in wanted {
            let is_usual = name != sym;
            let is_property = [Sym::NAME, Sym::VALUE].contains(&name);
            let made = self.start_made(sym, at);
            let itself = self.tree.symbols.fresh("self");
            let param = Param { name: Name { sym: itself, at }, ty: None, default: None, given: Given::ByPlaceOrName };
            let returns = match name == Sym::VALUE {
                true => self.type_of_values(&members, class)?,
                false => self.add(Expr::Name(Sym::of(Builtin::Str)), at),
            };
            let exprs = self.tree.exprs.len() as u32;
            self.choose((itself, index), (0, objects.len()), &mut |this, place| {
                let (text, value) = objects[place];
                let text = this.tree.name(text);
                match name {
                    Sym::REPR if is_usual && members.like.is_mixed() => {
                        let value = this.value_again(value);
                        this.call_with(Sym::of(Builtin::Repr), &[value], at)
                    }
                    // `int` and `float` have no `__str__`, so that of `Enum` is next.
                    Sym::STR if is_usual && members.like == (Like::Text { is_plain: false }) => this.value_again(value),
                    Sym::REPR => {
                        let start = this.text(format!("<{own_name}.{text}: ").into(), at);
                        let value = this.value_again(value);
                        let value = this.call_with(Sym::of(Builtin::Repr), &[value], at);
                        let start = this.add(Expr::Binary(BinaryOp::Add, start, value), at);
                        let end = this.text(">".into(), at);
                        this.add(Expr::Binary(BinaryOp::Add, start, end), at)
                    }
                    Sym::STR => match members.like {
                        Like::Int { is_plain: true } => {
                            let value = this.value_again(value);
                            this.call_with(Sym::of(Builtin::Str), &[value], at)
                        }
                        Like::Text { is_plain: true } => this.value_again(value),
                        _ => this.text(format!("{own_name}.{text}").into(), at),
                    },
                    Sym::NAME => this.text(text.into(), at),
                    _ => this.value_again(value),
                }
            });
            let kind = if is_property { MethodKind::Property } else { MethodKind::Object };
            self.end_made(made, &[param], returns, exprs, Some(kind));
        }
        if members.like != Like::Nothing && !own.contains(&Sym::LT) {
            self.order_by_value(class, CompareOp::Lt, Sym::LT);
        } else if members.like != Like::Nothing && !own.contains(&Sym::GT) {
            self.order_by_value(class, CompareOp::Gt, Sym::GT);
        }
        for (name, sym) in usual_methods.into_iter().filter(|_| !is_flag) {
            let ops = [CompareOp::Lt, CompareOp::Le, CompareOp::Gt, CompareOp::Ge];
            match ops.into_iter().find(|&op| Sym::comparison(op) == name) {
                Some(op) => self.order_by_value(class, op, sym),
                None if name == Sym::HASH => self.usual_hash(class, sym, members.like),
                None => {}
            }
        }
        self.tree.members.extend(members.all.iter().map(|member| (member.name, member.number)));
        let (name, exprs) = (class.sym, (from, from));
        self.enums.push(Enum {
            name,
            members,
            list,
            each,
            find,
            by_name,
            has,
            named,
            missing,
            found,
            init,
            exprs,
            stmts,
        });
        Ok(objects.len() as u32)
    }

    /// The members of an `IntEnum` have the order of their values.
    pub(super) fn order_by_value(&mut self, class: Name, op: CompareOp, name: Sym) {
        let at = class.at;
        // `return self.value < other.value`
        let made = self.start_made(name, at);
        let ty = self.add(Expr::Name(class.sym), at);
        let params = ["self", "other"].map(|text| {
            let ty = (text == "other").then_some(ty);
            let name = Name { sym: self.tree.symbols.fresh(text), at };
            Param { name, ty, default: None, given: Given::ByPlaceOrName }
        });
        let returns = self.add(Expr::Name(Sym::of(Builtin::Bool)), at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let [left, right] = params.map(|param| {
            let object = self.add(Expr::Name(param.name.sym), at);
            self.add(Expr::Attribute { object, name: Sym::VALUE }, at)
        });
        let value = self.add(Expr::Compare(op, left, right), at);
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &params, returns, exprs, Some(MethodKind::Object));
    }

    /// The hash of a member is that of its name, or of the number or the text that it is.
    fn usual_hash(&mut self, class: Name, name: Sym, like: Like) {
        let at = class.at;
        let made = self.start_made(name, at);
        let itself = Name { sym: self.tree.symbols.fresh("self"), at };
        let param = Param { name: itself, ty: None, default: None, given: Given::ByPlaceOrName };
        let returns = self.add(Expr::Name(Sym::of(Builtin::Int)), at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let object = self.add(Expr::Name(itself.sym), at);
        let name = if like == Like::Nothing { Sym::NAME } else { Sym::VALUE };
        let value = self.add(Expr::Attribute { object, name }, at);
        let hash = self.call_with(Sym::of(Builtin::Hash), &[value], at);
        self.close(id, StmtKind::Return(Some(hash)));
        self.end_made(made, &[param], returns, exprs, Some(MethodKind::Object));
    }

    pub(super) fn tuple_expr(&mut self, items: &[ExprId], at: u32) -> ExprId {
        let start = self.tree.items.len() as u32;
        self.tree.items.extend_from_slice(items);
        self.add(Expr::Tuple(List { start, len: items.len() as u32 }), at)
    }

    /// Adds the functions that need the class, after it.
    pub(super) fn after_enum(&mut self, class: Name) -> Result<()> {
        let Some(of) = self.enums.pop_if(|of| of.name == class.sym) else { return Ok(()) };
        let objects = of.members.objects();
        let (count, at) = (objects.len() as u64, class.at);
        if count == 0 {
            self.after_open(class, &of)?;
            self.named_members(class, &of);
            return self.end_enum(class, of);
        }
        if of.members.boundary.is_some() {
            self.after_flags(class, &of)?;
            self.named_members(class, &of);
            let names = of.members.all.iter().map(|member| (Test::Name(member.name), member.value));
            self.lookup(class, of.by_name, None, names.collect())?;
            return self.end_enum(class, of);
        }
        if let Some(init) = &of.init {
            self.call_init(class, init, &of.members)?;
        }

        // `return [Color(0), Color(1)]`
        let made = self.start_made(of.list, at);
        let object = self.add(Expr::Name(Sym::of(Builtin::List)), at);
        let item = self.add(Expr::Name(class.sym), at);
        let returns = self.add(Expr::Item { object, index: item }, at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let all: Vec<ExprId> = (0..count).map(|number| self.member_object(class.sym, number, at)).collect();
        let start = self.tree.items.len() as u32;
        self.tree.items.extend_from_slice(&all);
        let value = self.add(Expr::List(List { start, len: count as u32 }), at);
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &[], returns, exprs, None);

        // `for number in range(2): yield Color(number)`
        let made = self.start_made(of.each, at);
        let object = self.add(Expr::Name(Sym::ITER), at);
        let item = self.add(Expr::Name(class.sym), at);
        let returns = self.add(Expr::Item { object, index: item }, at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let end = self.add(Expr::Int(count), at);
        let items = self.call_with(Sym::of(Builtin::Range), &[end], at);
        let target = Name { sym: self.tree.symbols.fresh("number"), at };
        let inner = self.open();
        let number = self.add(Expr::Name(target.sym), at);
        let object = self.call_with(class.sym, &[number], at);
        self.close(inner, StmtKind::Yield(object));
        self.close(id, StmtKind::For { target, items, other: self.next_stmt() });
        self.yields = true;
        self.end_made(made, &[], returns, exprs, None);

        if self.has_prelude {
            let objects: Vec<ExprId> = (0..count).map(|number| self.add(Expr::Int(number), at)).collect();
            let values = of.members.objects().into_iter().zip(&objects);
            let values = values.map(|(object, &number)| (Test::Value(object.1), number));
            let names = of.members.all.iter();
            let names = names.map(|member| (Test::Name(member.name), objects[member.number as usize]));
            self.lookup(class, of.find, Some(&of), values.collect())?;
            self.lookup(class, of.by_name, None, names.collect())?;
        }
        self.named_members(class, &of);
        self.end_enum(class, of)
    }

    /// `return {"RED": Color(0), "BLUE": Color(1)}`
    fn named_members(&mut self, class: Name, of: &Enum) {
        if !self.mentions("__members__") {
            return;
        }
        let at = class.at;
        let made = self.start_made(of.named, at);
        let object = self.add(Expr::Name(Sym::of(Builtin::Dict)), at);
        let name = self.add(Expr::Name(Sym::of(Builtin::Str)), at);
        let member = self.add(Expr::Name(class.sym), at);
        let index = self.tuple_expr(&[name, member], at);
        let returns = self.add(Expr::Item { object, index }, at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let mut all = vec![];
        for member in &of.members.all {
            let name = self.text(self.tree.name(member.name).into(), at);
            let number = self.add(of.number_of(&self.tree, member), at);
            all.extend([name, self.call_with(class.sym, &[number], at)]);
        }
        let start = self.tree.items.len() as u32;
        self.tree.items.extend_from_slice(&all);
        let value = self.add(Expr::Dict(List { start, len: all.len() as u32 }), at);
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &[], returns, exprs, None);
    }

    /// The same for an enum without members, which has nothing to find.
    fn after_open(&mut self, class: Name, of: &Enum) -> Result<()> {
        let at = class.at;
        let made = self.start_made(of.list, at);
        let returns = self.class_item(Sym::of(Builtin::List), class);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let start = self.tree.items.len() as u32;
        let value = self.add(Expr::List(List { start, len: 0 }), at);
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &[], returns, exprs, None);
        if !self.has_prelude {
            return Ok(());
        }
        let made = self.start_made(of.find, at);
        let given = Name { sym: self.tree.symbols.fresh("value"), at };
        let ty = Some(self.add(Expr::Name(Sym::OBJECT), at));
        let param = Param { name: given, ty, default: None, given: Given::ByPlaceOrName };
        let returns = self.add(Expr::Name(class.sym), at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let why = "has no members; specify `names=()` if you meant to create a new, empty, enum";
        let text = self.text(format!("{} {why}", of.shown(&self.tree)).into(), at);
        let error = self.call_with(Sym::TYPE_ERROR, &[text], at);
        self.close(id, StmtKind::Raise { value: Some(error), cause: None });
        self.end_made(made, &[param], returns, exprs, None);
        self.lookup(class, of.by_name, None, vec![])
    }

    fn end_enum(&mut self, class: Name, of: Enum) -> Result<()> {
        let at = class.at;
        // Whatever goes wrong in what nobody wrote is about the class.
        let exprs = (of.exprs.0, self.tree.exprs.len() as u32);
        let name = self.tree.name_span(class);
        for span in &mut self.tree.expr_spans[exprs.0 as usize..exprs.1 as usize] {
            if span.lo == at {
                *span = name;
            }
        }
        let by_name = self.tree.functions.iter().rfind(|function| function.name.sym == of.by_name);
        let by_name = by_name.map(|function| function.body.0.0 as usize);
        for (index, span) in self.tree.stmt_spans.iter_mut().enumerate().skip(of.stmts.0 as usize) {
            // The error of a wrong value is told apart from that of a wrong name.
            *span = if by_name.is_some_and(|first| index >= first) { name.before() } else { name };
        }
        self.enums.push(Enum { exprs, ..of });
        Ok(())
    }

    /// A function that finds a member: `if value == 1: return Color(0)`, and so on.
    /// The one that looks for a value gets the enum.
    fn lookup(&mut self, class: Name, name: Sym, of: Option<&Enum>, tests: Vec<(Test, ExprId)>) -> Result<()> {
        let (at, by_value) = (class.at, of.is_some());
        let made = self.start_made(name, at);
        let given = Name { sym: self.tree.symbols.fresh(if by_value { "value" } else { "name" }), at };
        let missing = of.and_then(|of| of.missing);
        let ty = match of {
            _ if let Some(Missing { takes: Some(ty), .. }) = missing => self.type_again(ty),
            _ if missing.is_some() => self.add(Expr::Name(Sym::OBJECT), at),
            Some(of) => self.type_of_values(&of.members, class)?,
            None => self.add(Expr::Name(Sym::of(Builtin::Str)), at),
        };
        let param = Param { name: given, ty: Some(ty), default: None, given: Given::ByPlaceOrName };
        let returns = self.add(Expr::Name(class.sym), at);
        let exprs = self.tree.exprs.len() as u32;
        for (test, number) in tests {
            let id = self.open();
            let left = self.add(Expr::Name(given.sym), at);
            let right = match test {
                Test::Value(value) => self.value_again(value),
                Test::Name(name) => self.text(self.tree.name(name).into(), at),
            };
            let is_none = matches!(self.tree[right], Expr::NoneValue);
            let op = if is_none { CompareOp::Is } else { CompareOp::Eq };
            let test = self.add(Expr::Compare(op, left, right), at);
            let inner = self.open();
            let number = self.value_again(number);
            let object = self.call_with(class.sym, &[number], at);
            self.close(inner, StmtKind::Return(Some(object)));
            self.close(id, StmtKind::If { test, other: self.next_stmt() });
        }
        if let Some(missing) = missing {
            self.ask_missing(class, missing, given);
        }
        self.end_lookup(class, by_value, made, param, returns, exprs)
    }

    /// `found = Color._missing_(value)`, and then `if isinstance(found, Color): return found`
    pub(super) fn ask_missing(&mut self, class: Name, missing: Missing, given: Name) {
        let at = class.at;
        let (id, found) = (self.open(), Name { sym: self.tree.symbols.fresh("found"), at });
        let object = self.add(Expr::Name(class.sym), at);
        let value = self.add(Expr::Name(given.sym), at);
        let start = self.tree.args.len() as u32;
        self.tree.args.extend([object, value].map(|value| Arg { name: None, value }));
        let name = self.tree.symbols.known("_missing_");
        let value = self.add(Expr::Method { name, args: List { start, len: 2 } }, at);
        if missing.gives == Found::Nothing {
            return self.close(id, StmtKind::Expr(value));
        }
        self.close(id, StmtKind::Assign { target: found, value });
        let id = self.open();
        let member = self.add(Expr::Name(found.sym), at);
        let of_class = self.add(Expr::Name(class.sym), at);
        let test = self.call_with(Sym::of(Builtin::IsInstance), &[member, of_class], at);
        let inner = self.open();
        let member = self.add(Expr::Name(found.sym), at);
        self.close(inner, StmtKind::Return(Some(member)));
        self.close(id, StmtKind::If { test, other: self.next_stmt() });
        if missing.gives == Found::Anything {
            let id = self.open();
            let name = self.text(self.tree.name(class).into(), at);
            let member = self.add(Expr::Name(found.sym), at);
            let callee = self.of_library(Source::FUNCTIONS, "_no_member");
            let value = self.call_with(callee, &[name, member], at);
            self.close(id, StmtKind::Expr(value));
        }
    }

    /// Nothing was found, which is an exception.
    pub(super) fn end_lookup(
        &mut self,
        class: Name,
        by_value: bool,
        made: Made,
        param: Param,
        returns: ExprId,
        exprs: u32,
    ) -> Result<()> {
        let (at, given) = (class.at, param.name);
        let id = self.open();
        let left = self.add(Expr::Name(given.sym), at);
        let error = match by_value {
            true => {
                let left = self.call_with(Sym::of(Builtin::Repr), &[left], at);
                let right = self.text(format!(" is not a valid {}", self.tree.name(class)).into(), at);
                let text = self.add(Expr::Binary(BinaryOp::Add, left, right), at);
                self.call_with(Sym::VALUE_ERROR, &[text], at)
            }
            false => self.call_with(Sym::KEY_ERROR, &[left], at),
        };
        self.close(id, StmtKind::Raise { value: Some(error), cause: None });
        self.end_made(made, &[param], returns, exprs, None);
        Ok(())
    }

    /// Starts a function that nobody wrote. Its parameters and what it returns come next.
    pub(super) fn start_made(&mut self, name: Sym, at: u32) -> Made {
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize] = Span::new(at, at);
        let number = self.new_function();
        Made { id, number, name: Name { sym: name, at }, outer: self.enter_function(), stmts: self.next_stmt() }
    }

    /// Completes it. `exprs` is the first expression of its body, and `kind` is for a method.
    pub(super) fn end_made(
        &mut self,
        made: Made,
        params: &[Param],
        returns: impl Into<Option<ExprId>>,
        exprs: u32,
        kind: Option<MethodKind>,
    ) {
        self.tree.functions[made.number as usize] = Function {
            name: made.name,
            params: self.keep_params(params),
            returns: returns.into(),
            file: self.file as u32,
            header: self.tree.name_span(made.name),
            body: (made.stmts, self.next_stmt()),
            exprs: (exprs, self.tree.exprs.len() as u32),
            class: if kind.is_some() { self.class } else { None },
            yields: self.yields,
            kind: kind.unwrap_or_default(),
            remarks: Remarks { is_hidden: true, ..Remarks::default() },
            defaults: List { start: self.tree.shared.len() as u32, len: 0 },
            ..NO_FUNCTION
        };
        self.leave_function(made.outer);
        self.close(made.id, StmtKind::Def(made.number));
    }

    /// Returns one of several values, by the number of the member: `if self.index == 0: ...`
    pub(super) fn choose(
        &mut self,
        (itself, index): (Sym, Name),
        (from, to): (usize, usize),
        leaf: &mut dyn FnMut(&mut Self, usize) -> ExprId,
    ) {
        /// How many tests may follow each other before there is one that leaves out half of them.
        const MOST_TESTS: usize = 4;
        let is_long = to - from > MOST_TESTS;
        let middle = if is_long { (from + to) / 2 } else { from + 1 };
        if to - from == 1 {
            let id = self.open();
            let value = leaf(self, from);
            return self.close(id, StmtKind::Return(Some(value)));
        }
        let id = self.open();
        let object = self.add(Expr::Name(itself), index.at);
        let left = self.add(Expr::Attribute { object, name: index.sym }, index.at);
        let right = self.add(Expr::Int(if is_long { middle } else { from } as u64), index.at);
        let op = if is_long { CompareOp::Lt } else { CompareOp::Eq };
        let test = self.add(Expr::Compare(op, left, right), index.at);
        self.choose((itself, index), (from, middle), leaf);
        self.close(id, StmtKind::If { test, other: self.next_stmt() });
        self.choose((itself, index), (middle, to), leaf);
    }

    pub(super) fn call_with(&mut self, callee: Sym, values: &[ExprId], at: u32) -> ExprId {
        let start = self.tree.args.len() as u32;
        self.tree.args.extend(values.iter().map(|&value| Arg { name: None, value }));
        self.add(Expr::Call { callee, args: List { start, len: values.len() as u32 } }, at)
    }

    /// `Color(0)`
    pub(super) fn member_object(&mut self, class: Sym, number: u64, at: u32) -> ExprId {
        let number = self.add(Expr::Int(number), at);
        self.call_with(class, &[number], at)
    }

    /// The value of a member, which is a constant, or a variable that has it.
    pub(super) fn value_again(&mut self, value: ExprId) -> ExprId {
        let span = self.tree.span(value);
        let expr = match self.tree[value] {
            Expr::Unary(op, inner) => Expr::Unary(op, self.value_again(inner)),
            expr => expr,
        };
        let id = self.add(expr, span.lo);
        self.tree.expr_spans[id.index()] = span;
        id
    }

    /// `type(self)` in a method of an enum is the enum, and so is `self` in `self.RED`. Then
    /// `type(Color.RED)` is `Color`, and `_value_` is another name for `value`.
    fn enums_of_members(&mut self, enums: &Enums, locals: &[(Sym, u32, u32)]) {
        let [name, value] = ["_name_", "_value_"].map(|text| self.tree.symbols.known(text));
        for expr in &mut self.tree.exprs {
            match expr {
                Expr::Attribute { name: asked, .. } if *asked == name => *asked = Sym::NAME,
                Expr::Attribute { name: asked, .. } if *asked == value => *asked = Sym::VALUE,
                _ => {}
            }
        }
        let typed = |tree: &Tree, id: usize| match tree.exprs[id] {
            Expr::Call { callee: Sym::TYPE, args } if args.len == 1 => Some(tree.args[args.start as usize].value),
            _ => None,
        };
        for class in 0..self.tree.classes.len() {
            let class = self.tree.classes[class];
            let Some(of) = enums.named(class.name.sym).filter(|_| class.members > 0) else { continue };
            for method in class.methods.0 as usize..class.methods.1 as usize {
                let method = self.tree.functions[method];
                let Some(own) = self.tree.params(&method).first().map(|own| own.name.sym) else { continue };
                if !matches!(method.kind, MethodKind::Object | MethodKind::Property) {
                    continue;
                }
                if locals.iter().any(|local| local.0 == of.name && local.1 < method.exprs.1 && method.exprs.0 < local.2)
                {
                    continue;
                }
                for id in method.exprs.0 as usize..method.exprs.1 as usize {
                    if let Expr::Attribute { object, name } = self.tree.exprs[id]
                        && matches!(self.tree[object], Expr::Name(sym) if sym == own)
                        && of.member(name).is_some()
                    {
                        self.tree.exprs[object.index()] = Expr::Name(of.name);
                    }
                    if let Some(value) = typed(&self.tree, id)
                        && matches!(self.tree[value], Expr::Name(sym) if sym == own)
                    {
                        self.tree.exprs[value.index()] = Expr::NoneValue;
                        self.tree.exprs[id] = Expr::Name(of.name);
                    }
                }
            }
        }
        for id in 1..self.tree.exprs.len() {
            if let Some(value) = typed(&self.tree, id)
                && let Expr::Attribute { object, name } = self.tree[value]
                && let Expr::Name(class) = self.tree[object]
                && enums.named(class).is_some_and(|of| of.member(name).is_some())
            {
                self.tree.exprs[object.index()] = Expr::NoneValue;
                self.tree.exprs[value.index()] = Expr::NoneValue;
                self.tree.exprs[id] = Expr::Name(class);
            }
        }
    }

    /// `Color.__members__`, where the program only looks into it.
    fn uses_of_names<'e>(&mut self, find: &dyn Fn(&Tree, ExprId) -> Option<&'e Enum>) -> Result<()> {
        let name = self.tree.symbols.known("__members__");
        let is_it = |expr: &Expr| matches!(expr, Expr::Attribute { name: asked, .. } if *asked == name);
        let places: Vec<usize> = (1..self.tree.exprs.len()).filter(|&id| is_it(&self.tree.exprs[id])).collect();
        for id in places.into_iter().map(ExprId::new) {
            let Expr::Attribute { object, .. } = self.tree[id] else { unreachable!("it was one just before") };
            let Some(of) = find(&self.tree, object) else { continue };
            let reads = ["copy", "get", "items", "join", "keys", "values"];
            let builtins = [
                Builtin::All,
                Builtin::Any,
                Builtin::Begin,
                Builtin::Dict,
                Builtin::Enumerate,
                Builtin::Iter,
                Builtin::Len,
                Builtin::List,
                Builtin::Max,
                Builtin::Min,
                Builtin::Print,
                Builtin::Reversed,
                Builtin::Set,
                Builtin::Sorted,
                Builtin::Str,
                Builtin::Tuple,
                Builtin::Zip,
            ];
            let is_among = |args: List| self.tree.args[args.range()].iter().any(|arg| arg.value == id);
            let is_read = self.tree.exprs[id.index() + 1..].iter().any(|expr| match *expr {
                Expr::Method { name, args } => is_among(args) && reads.contains(&self.tree.symbols.name(name)),
                Expr::Call { callee, args } => {
                    is_among(args) && callee.builtin().is_some_and(|callee| builtins.contains(&callee))
                }
                Expr::Item { object, .. } => object == id,
                Expr::Show { value, how, .. } => value == id && how == Conversion::None,
                Expr::Compare(CompareOp::In | CompareOp::NotIn, _, items) => items == id,
                Expr::Compare(CompareOp::Eq | CompareOp::Ne, left, right) => left == id || right == id,
                Expr::Each { items, .. } | Expr::Spread(items) => items == id,
                _ => false,
            });
            let is_loop = |stmt: &Stmt| matches!(stmt.kind, StmtKind::For { items, .. } if items == id);
            let is_changed = |stmt: &Stmt| {
                let (StmtKind::Put { place, .. }
                | StmtKind::PutSame { place, .. }
                | StmtKind::PutTyped { place, .. }
                | StmtKind::Change { place, .. }
                | StmtKind::Delete(place)) = stmt.kind
                else {
                    return false;
                };
                matches!(self.tree[place], Expr::Item { object, .. } if object == id)
            };
            if self.tree.stmts.iter().any(is_changed) {
                let title = "`__members__` of an enum never changes";
                return Err(Box::new(Diagnostic::new("E0203", title, self.tree.span(id), "")));
            }
            if !is_read && !self.tree.stmts.iter().any(is_loop) {
                let problem = Diagnostic::unsupported("`__members__` as a value is", self.tree.span(id));
                return Err(Box::new(problem.help("`dict(...)` around it makes a copy, which can be one")));
            }
            self.tree.exprs[object.index()] = Expr::NoneValue;
            self.tree.exprs[id.index()] = Expr::Call { callee: of.named, args: NO_ARGS };
        }
        Ok(())
    }

    /// Finds everything that mentions a member, or an enum as a whole.
    pub(super) fn enums(&mut self) -> Result<()> {
        if self.enums.is_empty() {
            return Ok(());
        }
        self.check_shared()?;
        self.settle_open()?;
        let enums = Enums::new(std::mem::take(&mut self.enums));
        let locals = self.locals(|sym| enums.named(sym).is_some());
        self.enums_of_members(&enums, &locals);
        // No class can be below one with members, so `cls` in its methods is the class itself.
        let mut in_methods = vec![];
        for class in &self.tree.classes {
            let Some(of) = enums.named(class.name.sym) else { continue };
            for method in &self.tree.functions[class.methods.0 as usize..class.methods.1 as usize] {
                if let (MethodKind::Class, Some(own)) = (method.kind, self.tree.params(method).first()) {
                    in_methods.push((own.name.sym, method.exprs.0, method.exprs.1, of));
                }
            }
        }
        let named = |sym: Sym, id: ExprId| {
            let is_in =
                |method: &&(Sym, u32, u32, _)| method.0 == sym && (method.1..method.2).contains(&(id.index() as u32));
            if let Some(method) = in_methods.iter().find(is_in) {
                return Some(method.3);
            }
            let is_here = |range: &&(Sym, u32, u32)| (range.1..range.2).contains(&(id.index() as u32));
            let is_local = locals.iter().filter(is_here).any(|local| local.0 == sym);
            enums.named(sym).filter(|_| !is_local)
        };
        let find = |tree: &Tree, id: ExprId| match tree[id] {
            Expr::Name(sym) => named(sym, id),
            _ => None,
        };
        for stmt in &self.tree.stmts {
            let (StmtKind::Put { place, .. }
            | StmtKind::PutSame { place, .. }
            | StmtKind::PutTyped { place, .. }
            | StmtKind::Change { place, .. }
            | StmtKind::Delete(place)) = stmt.kind
            else {
                continue;
            };
            if let Expr::Attribute { object, name } = self.tree[place]
                && let Some(of) = find(&self.tree, object)
                && of.member(name).is_some()
            {
                let title = format!("`{}` is a member of an enum, which never changes", self.tree.symbols.name(name));
                return Err(Box::new(Diagnostic::new("E0203", title, self.tree.span(place), "")));
            }
        }
        self.tree.member_lists.extend(enums.all.iter().map(|of| (of.name, of.list, of.has)));
        if self.has_prelude {
            self.tree.finders.extend(enums.all.iter().map(|of| (of.name, of.find, of.by_name)));
        }
        self.uses_of_names(&find)?;
        // What the parser added comes in the order of the enums.
        let mut made = enums.all.iter().map(|of| of.exprs).peekable();
        let mut index = 1;
        while index < self.tree.exprs.len() {
            if let Some(&(from, to)) = made.peek()
                && index >= from as usize
            {
                index = index.max(to as usize);
                made.next();
                continue;
            }
            let id = ExprId::new(index);
            index += 1;
            let is_type = |tree: &Tree, object: ExprId| matches!(tree[object], Expr::Call { callee: Sym::TYPE, .. });
            let asks_value = match self.tree[id] {
                // `type[Color]`, whose values can be asked for a member
                Expr::Item { object, index } => {
                    is_type(&self.tree, object)
                        || matches!(self.tree[object], Expr::Name(Sym::TYPE)) && find(&self.tree, index).is_some()
                }
                Expr::Apply(List { start, .. }) => is_type(&self.tree, self.tree.args[start as usize].value),
                Expr::Attribute { object, name } => {
                    is_type(&self.tree, object) && enums.all.iter().any(|of| of.member(name).is_some())
                }
                _ => false,
            };
            if asks_value {
                self.need_prelude()?;
            }
            let tree = &mut self.tree;
            match tree[id] {
                Expr::Attribute { object, name } => {
                    if let Expr::Call { callee, args } = tree[object]
                        && name == Sym::NAME
                        && let Some(of) = enums.named(callee)
                        && let Some(first) = of.name_of(tree[tree.args[args.start as usize].value])
                    {
                        // A combined flag can have no name, but a member has one.
                        let text = tree.name(first).to_string();
                        tree.exprs[object.index()] = Expr::NoneValue;
                        tree.texts.push(text.into());
                        tree.exprs[id.index()] = Expr::Str(tree.texts.len() as u32 - 1);
                    } else if let Some(of) = find(tree, object)
                        && let Some(member) = of.member(name)
                    {
                        tree.exprs[object.index()] = of.number_of(tree, member);
                        tree.args.push(Arg { name: None, value: object });
                        let args = List { start: tree.args.len() as u32 - 1, len: 1 };
                        tree.exprs[id.index()] = Expr::Call { callee: of.name, args };
                    }
                }
                // `type(self)(1)`
                Expr::Apply(List { start, len: 2 }) if let Some(of) = find(tree, tree.args[start as usize].value) => {
                    tree.exprs[tree.args[start as usize].value.index()] = Expr::NoneValue;
                    let args = List { start: start + 1, len: 1 };
                    tree.exprs[id.index()] = Expr::Call { callee: of.find, args };
                    self.need_prelude()?;
                }
                // `Op.ADD(1, 2)`
                Expr::Method { name, args }
                    if let object = tree.args[args.start as usize].value
                        && let Some(of) = find(tree, object)
                        && let Some(member) = of.member(name)
                        && let slot = object.index() + 1
                        && let Expr::Skip(_) = tree.exprs[slot] =>
                {
                    tree.exprs[object.index()] = of.number_of(tree, member);
                    tree.args.push(Arg { name: None, value: object });
                    let number = List { start: tree.args.len() as u32 - 1, len: 1 };
                    tree.exprs[slot] = Expr::Call { callee: of.name, args: number };
                    tree.args[args.start as usize].value = ExprId::new(slot);
                    tree.exprs[id.index()] = Expr::Apply(args);
                }
                Expr::Item { object, index } => {
                    if let Some(of) = find(tree, object) {
                        tree.exprs[object.index()] = Expr::NoneValue;
                        tree.args.push(Arg { name: None, value: index });
                        let args = List { start: tree.args.len() as u32 - 1, len: 1 };
                        tree.exprs[id.index()] = Expr::Call { callee: of.by_name, args };
                        self.need_prelude()?;
                    }
                }
                Expr::Call { callee, args } => {
                    if let Some(of) = named(callee, id) {
                        if args.len != 1 {
                            let title = format!("`{}(...)` takes the value of a member", tree.symbols.name(callee));
                            return fail(title, tree.span(id), "");
                        }
                        tree.exprs[id.index()] = Expr::Call { callee: of.find, args };
                        self.need_prelude()?;
                        continue;
                    }
                    let values: Vec<ExprId> = tree.args[args.range()].iter().map(|arg| arg.value).collect();
                    if ["getattr", "hasattr"].contains(&tree.symbols.name(callee)) {
                        self.need_prelude()?;
                        if let [object, name, ..] = values[..]
                            && let Some(of) = find(&self.tree, object)
                            && let Expr::Str(name) = self.tree[name]
                            && let text = &self.tree.texts[name as usize]
                            && let mut names = of.members.all.iter()
                            && let Some(member) = names.find(|member| self.tree.name(member.name) == *text)
                        {
                            let value = of.number_of(&self.tree, member);
                            values.iter().for_each(|value| self.tree.exprs[value.index()] = Expr::NoneValue);
                            self.tree.exprs[object.index()] = value;
                            let args = List { start: args.start, len: 1 };
                            let is_asked = self.tree.symbols.name(callee) == "hasattr";
                            self.tree.exprs[id.index()] =
                                if is_asked { Expr::Bool(true) } else { Expr::Call { callee: of.name, args } };
                        }
                        continue;
                    }
                    let is_passed = |tree: &Tree| values.iter().any(|&value| find(tree, value).is_some());
                    match callee.builtin() {
                        // As a function, it finds a member too.
                        None if is_passed(tree) => self.need_prelude()?,
                        Some(Builtin::Len)
                            if let Some(of) = values.first().and_then(|&value| find(tree, value))
                                && of.members.boundary.is_none() =>
                        {
                            tree.exprs[values[0].index()] = Expr::NoneValue;
                            tree.exprs[id.index()] = Expr::Int(of.members.objects().len() as u64);
                        }
                        // These want the text of the class, all others below go over the members.
                        Some(Builtin::Print | Builtin::Str | Builtin::Format) => {
                            for value in values {
                                if let Some(text) = find(tree, value).map(|of| of.shown(tree)) {
                                    tree.texts.push(text.into());
                                    tree.exprs[value.index()] = Expr::Str(tree.texts.len() as u32 - 1);
                                }
                            }
                        }
                        Some(Builtin::Repr | Builtin::Ascii)
                            if let Some(of) = values.first().and_then(|&value| find(tree, value)) =>
                        {
                            let text = of.shown(tree);
                            tree.exprs[values[0].index()] = Expr::NoneValue;
                            tree.texts.push(text.into());
                            tree.exprs[id.index()] = Expr::Str(tree.texts.len() as u32 - 1);
                        }
                        Some(
                            Builtin::All
                            | Builtin::Any
                            | Builtin::Begin
                            | Builtin::Enumerate
                            | Builtin::Iter
                            | Builtin::Len
                            | Builtin::List
                            | Builtin::Max
                            | Builtin::Min
                            | Builtin::Reversed
                            | Builtin::Set
                            | Builtin::Sorted
                            | Builtin::Sum
                            | Builtin::Tuple
                            | Builtin::Zip,
                        ) => {
                            for value in values {
                                if let Some(of) = find(tree, value) {
                                    tree.exprs[value.index()] = Expr::Call { callee: of.list, args: NO_ARGS };
                                }
                            }
                        }
                        Some(_) | None => {}
                    }
                }
                Expr::Each { items, .. } | Expr::Spread(items) => {
                    if let Some(of) = find(tree, items) {
                        let is_each = matches!(tree[id], Expr::Each { .. });
                        let callee = if is_each { of.each } else { of.list };
                        tree.exprs[items.index()] = Expr::Call { callee, args: NO_ARGS };
                    }
                }
                // In a list of functions, it finds a member too.
                Expr::List(items) | Expr::Set(items) | Expr::Dict(items)
                    if items.range().any(|item| find(tree, tree.items[item]).is_some()) =>
                {
                    self.need_prelude()?;
                }
                Expr::Compare(op @ (CompareOp::In | CompareOp::NotIn), member, items)
                    if let Some(of) = find(tree, items).filter(|of| of.members.boundary.is_some()) =>
                {
                    let args = List { start: tree.args.len() as u32, len: 1 };
                    tree.args.push(Arg { name: None, value: member });
                    let call = Expr::Call { callee: of.has, args };
                    let is_in = op == CompareOp::In;
                    tree.exprs[items.index()] = if is_in { Expr::NoneValue } else { call };
                    tree.exprs[id.index()] = if is_in { call } else { Expr::Unary(UnaryOp::Not, items) };
                }
                Expr::Compare(CompareOp::In | CompareOp::NotIn, _, items)
                | Expr::Part { of: items, .. }
                | Expr::PartOfMany { of: items, .. }
                | Expr::OtherParts { of: items, .. } => {
                    if let Some(of) = find(tree, items) {
                        tree.exprs[items.index()] = Expr::Call { callee: of.list, args: NO_ARGS };
                    }
                }
                _ => {}
            }
        }
        for at in 0..self.tree.stmts.len() {
            if let StmtKind::Assign { value, .. }
            | StmtKind::Declare { value: Some(value), .. }
            | StmtKind::Return(Some(value)) = self.tree.stmts[at].kind
                && find(&self.tree, value).is_some()
            {
                self.need_prelude()?;
            }
            if let StmtKind::For { items, .. } = self.tree.stmts[at].kind
                && let Some(of) = find(&self.tree, items)
            {
                self.tree.exprs[items.index()] = Expr::Call { callee: of.each, args: NO_ARGS };
            }
        }
        Ok(())
    }
}

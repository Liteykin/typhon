//! `class Labeled(Enum)` without members, which other enums are based on. Its methods are read
//! again for each of them, as if somebody had written them there. So `self.value` has the type of
//! exactly these values, and `cls` is an enum with members. The class itself stays above the
//! others, for `isinstance` and for a place that takes a member of any of them.

use super::classes::Above;
use super::enums::Members;
use super::library::words;
use super::overloads::Again;
use super::*;
use crate::bases::Bases;
use std::ops::Range;

/// An enum without members.
pub(super) struct Open<'a> {
    pub class: Sym,
    /// Where its code starts, if others need it.
    body: Again<'a>,
    file: usize,
    pub like: Like,
    pub boundary: Option<flags::Boundary>,
    /// The type of the values, if somebody wrote it down.
    pub ty: Option<ExprId>,
    /// The methods that give the name and the value.
    name: u32,
    value: u32,
    /// Whether a flag is below it, whose combinations have no name.
    has_flags: bool,
    /// The types that the enums below it have for their values.
    below: Vec<ExprId>,
    /// The methods that all enums below share.
    pub shared: Vec<Sym>,
    /// Whether one of its methods uses `super()`.
    has_super: bool,
    /// Whether it got a method that compares the values.
    has_order: bool,
}

/// A method of an enum or of a class above it.
struct Version {
    name: Sym,
    /// How many classes are asked before.
    place: usize,
    /// What the enum itself calls it, if it has the same code.
    own: Option<Sym>,
}

impl<'a> Parser<'a> {
    pub(super) fn open_enum(&self, class: Sym) -> Option<&Open<'a>> {
        self.open_enums.iter().find(|open| open.class == class)
    }

    /// Whether the enum that is being read has one without members above it.
    pub(super) fn has_open_base(&self) -> bool {
        let line = Bases::line(&self.tree, self.class.expect("an enum is being read"));
        let mut above = line.iter().skip(1).filter_map(|&class| self.tree.classes.get(class as usize));
        above.any(|class| self.open_enum(class.name.sym).is_some())
    }

    /// The class that stands for `Enum` and the like where the program asks for one of them.
    pub(super) fn kind_of_enum(&mut self, helper: Option<Helper>) -> Option<Sym> {
        let name = match helper? {
            Helper::Enum(Like::Nothing) => "_Enum",
            Helper::Enum(Like::Int { .. }) => "_IntEnum",
            Helper::Enum(_) => "_StrEnum",
            Helper::Flag(Like::Nothing) => "_Flag",
            Helper::Flag(_) => "_IntFlag",
            _ => return None,
        };
        Some(self.of_library(Source::ENUMS, name))
    }

    /// The same for an expression, which needs this part of the library.
    pub(super) fn asked_enum(&mut self, helper: Option<Helper>) -> Result<Option<Sym>> {
        if !matches!(helper, Some(Helper::Enum(_) | Helper::Flag(_))) {
            return Ok(None);
        }
        self.library_file(Source::ENUMS)?;
        Ok(self.kind_of_enum(helper))
    }

    /// Reads the methods of all enums without members above this one. `from` is where its own code
    /// starts. Returns the names of all methods that something above it has.
    pub(super) fn methods_above(&mut self, first: u32, from: u32) -> Result<Vec<Sym>> {
        let own = self.class.expect("an enum is being read");
        let line = Bases::line(&self.tree, own);
        let has_super = words(self.source.snippet(Span::new(from, self.last))).any(|word| word == "super");
        let is_above = |open: &Open| {
            line.iter()
                .any(|&class| self.tree.classes.get(class as usize).is_some_and(|class| class.name.sym == open.class))
        };
        let has_super = has_super || self.open_enums.iter().any(|open| open.has_super && is_above(open));
        let has_order = self.open_enums.iter().any(|open| open.has_order && is_above(open));
        let own_methods = first as usize..self.tree.functions.len();
        let names = self.tree.functions[own_methods.clone()].iter().filter(|function| function.class == Some(own));
        let mut versions: Vec<Version> =
            names.map(|function| Version { name: function.name.sym, place: 0, own: Some(function.name.sym) }).collect();
        let mut parts = vec![(own_methods, 0)];
        for (place, &class) in line.iter().enumerate().skip(1) {
            let of = self.tree.classes[class as usize];
            let Some(open) = self.open_enums.iter().position(|open| open.class == of.name.sym) else {
                let methods = &self.tree.functions[of.methods.0 as usize..of.methods.1 as usize];
                let written = methods.iter().filter(|method| !method.remarks.is_hidden);
                versions.extend(written.map(|method| Version { name: method.name.sym, place, own: None }));
                continue;
            };
            let from = self.tree.functions.len();
            self.inherit(open, place, has_super, &mut versions)?;
            let functions = from..self.tree.functions.len();
            self.tree.functions[functions.clone()].iter_mut().for_each(|function| function.remarks.is_again = true);
            parts.push((functions, place));
        }
        if has_super {
            for (functions, place) in parts {
                self.settle_super(functions, place, &versions)?;
            }
        }
        let names = versions.into_iter().filter(|version| version.place > 0).map(|version| version.name);
        Ok(names.chain(has_order.then_some(Sym::LT)).collect())
    }

    /// Reads the methods of one of them, if they are the first ones with their name, or if
    /// something can call them with `super()`.
    fn inherit(&mut self, open: usize, place: usize, has_super: bool, versions: &mut Vec<Version>) -> Result<()> {
        let Open { class, file, ref body, .. } = self.open_enums[open];
        let (begin, body) = (self.again(), body.clone());
        let around = std::mem::replace(&mut self.file, file);
        let sees = self.enter_scope(class);
        self.start_body(&body);
        while !matches!(self.tok.kind, Kind::Dedent | Kind::End) {
            let start = self.again();
            let Some((name, is_shared)) = self.next_method()? else { continue };
            let is_known = versions.iter().any(|version| version.name == name && version.place < place);
            let is_wanted = !is_shared && (!is_known || has_super);
            let own = is_wanted.then(|| match is_known {
                true => self.tree.symbols.fresh(self.tree.symbols.name(name)),
                false => name,
            });
            versions.push(Version { name, place, own });
            if is_wanted {
                let end = self.again();
                self.go_again(&start);
                let mut above = if self.is(Kind::At) { self.above()? } else { Above::default() };
                above.name = own;
                match self.tok.kind {
                    Kind::Async => self.async_statement(above)?,
                    _ => self.function(above)?,
                }
                self.go_again(&end);
            }
        }
        self.leave_scope(sees);
        self.go_again(&begin);
        self.file = around;
        Ok(())
    }

    /// `super()` in the methods of a class at some place in the line stands for the object itself,
    /// and for the next method with this name.
    fn settle_super(&mut self, functions: Range<usize>, place: usize, versions: &[Version]) -> Result<()> {
        for number in functions {
            let function = self.tree.functions[number];
            let Some(own) = self.tree.params(&function).first().filter(|_| function.class.is_some()) else { continue };
            let own = own.name.sym;
            for id in function.exprs.0 as usize..function.exprs.1 as usize {
                let (object, name) = match self.tree.exprs[id] {
                    Expr::Method { name, args } => (self.tree.args[args.start as usize].value, name),
                    Expr::Attribute { object, name } => (object, name),
                    _ => continue,
                };
                if !matches!(self.tree[object], Expr::Call { callee, .. } if callee == Sym::of(Builtin::Super)) {
                    continue;
                }
                let mut same = versions.iter().filter(|version| version.name == name);
                let next = same.clone().find(|version| version.place > place);
                if let Some(&Version { own: Some(next), .. }) = next {
                    self.tree.exprs[object.index()] = Expr::Name(own);
                    match &mut self.tree.exprs[id] {
                        Expr::Method { name, .. } | Expr::Attribute { name, .. } => *name = next,
                        _ => unreachable!("it was one of these"),
                    }
                } else if same.any(|version| version.place > 0 && version.place <= place) {
                    return unsupported("this `super()` in an enum without members is", self.tree.span(object));
                }
            }
        }
        Ok(())
    }

    /// Goes to the first line in the body of a class.
    fn start_body(&mut self, body: &Again<'a>) {
        self.go_again(body);
        if self.eat(Kind::Newline) {
            self.advance();
        }
    }

    /// Goes past a line or a method in a class. Returns the name of the method, and whether all
    /// enums below have to share it. What takes a `Self` has to take the members of all of them.
    pub(super) fn next_method(&mut self) -> Result<Option<(Sym, bool)>> {
        while self.is(Kind::At) {
            self.pass_line();
        }
        let is_async = self.is(Kind::Async);
        if !is_async && !self.is(Kind::Def) {
            self.pass_line();
            return Ok(None);
        }
        let lo = self.tok.lo;
        if is_async {
            self.advance();
        }
        let name = self.ahead.sym;
        self.pass_block()?;
        let text = self.source.snippet(Span::new(lo, self.last));
        let header = text.split(":\n").next().and_then(|header| header.split("->").next());
        Ok(Some((name, words(header.unwrap_or(text)).any(|word| word == "Self"))))
    }

    pub(super) fn pass_line(&mut self) {
        while !matches!(self.advance().kind, Kind::Newline | Kind::End) {}
    }

    /// Notes the type of the values of an enum for all that are above it.
    pub(super) fn note_values(&mut self, members: &Members, class: Name) -> Result<()> {
        if members.is_unknown() {
            return Ok(());
        }
        let own = self.class.expect("an enum is being read");
        for number in Bases::line(&self.tree, own).into_iter().skip(1) {
            let name = self.tree.classes[number as usize].name.sym;
            if let Some(open) = self.open_enums.iter().position(|open| open.class == name) {
                let ty = self.type_of_values(members, class)?;
                let open = &mut self.open_enums[open];
                open.below.push(ty);
                open.has_flags |= members.boundary.is_some();
            }
        }
        Ok(())
    }

    /// Completes an enum without members, whose first method is `first`.
    /// `own` has the names of all methods that it has, also from its bases.
    pub(super) fn end_open(
        &mut self,
        class: Name,
        first: u32,
        members: &Members,
        body: Again<'a>,
        own: &[Sym],
    ) -> Result<()> {
        let at = class.at;
        let (begin, mut shared) = (self.again(), vec![]);
        self.start_body(&body);
        let from = self.tok.lo;
        while !matches!(self.tok.kind, Kind::Dedent | Kind::End) {
            shared.extend(self.next_method()?.filter(|method| method.1).map(|method| method.0));
        }
        let has_super = words(self.source.snippet(Span::new(from, self.last))).any(|word| word == "super");
        self.go_again(&begin);
        if members.boundary.is_some() && self.tree.functions.len() as u32 > first {
            let span = self.tree.name_span(self.tree.functions[first as usize].name);
            return unsupported("a method of a flag without members is", span);
        }
        let (name, value) = (self.tree.functions.len() as u32, self.tree.functions.len() as u32 + 1);
        for name in [Sym::NAME, Sym::VALUE] {
            // Every member is one of an enum below, which has its own.
            let made = self.start_made(name, at);
            let itself = Name { sym: self.tree.symbols.fresh("self"), at };
            let param = Param { name: itself, ty: None, default: None, given: Given::ByPlaceOrName };
            let returns = match name {
                Sym::NAME => self.type_of_name(members.boundary.is_some(), at),
                _ => self.type_of_values(members, class)?,
            };
            let exprs = self.tree.exprs.len() as u32;
            let id = self.open();
            let object = self.add(Expr::Name(itself.sym), at);
            let same = self.add(Expr::Attribute { object, name }, at);
            self.close(id, StmtKind::Return(Some(same)));
            self.end_made(made, &[param], returns, exprs, Some(MethodKind::Property));
        }
        let (like, boundary) = (members.like, members.boundary);
        let has_order = like != Like::Nothing && boundary.is_none() && !own.contains(&Sym::LT);
        if has_order {
            self.order_by_value(class, CompareOp::Lt, Sym::LT);
        }
        self.note_values(members, class)?;
        self.open_enums.push(Open {
            class: class.sym,
            body,
            file: self.file,
            like,
            boundary,
            ty: members.declared(),
            name,
            value,
            has_flags: false,
            below: vec![],
            shared,
            has_super,
            has_order,
        });
        Ok(())
    }

    /// In a method that all enums below share, nobody knows which of them `cls` is.
    pub(super) fn check_shared(&self) -> Result<()> {
        for open in &self.open_enums {
            let class = self.tree.classes.iter().find(|class| class.name.sym == open.class);
            let methods = class.map_or(0..0, |class| class.methods.0 as usize..class.methods.1 as usize);
            for method in self.tree.functions[methods].iter().filter(|method| open.shared.contains(&method.name.sym)) {
                let Some(own) = self.tree.params(method).first().filter(|_| method.kind == MethodKind::Class) else {
                    continue;
                };
                let range = method.exprs.0 as usize..method.exprs.1 as usize;
                let is_asked = |id: usize| {
                    self.tree.exprs[range.clone()].iter().any(|expr| match *expr {
                        Expr::Attribute { object, .. } => object.index() == id,
                        Expr::Method { args, .. } => self.tree.args[args.start as usize].value.index() == id,
                        _ => false,
                    })
                };
                let is_enum = |&id: &usize| match self.tree.exprs[id] {
                    Expr::Name(sym) => sym == own.name.sym && !is_asked(id),
                    Expr::Call { callee, .. } => callee == own.name.sym,
                    _ => false,
                };
                if let Some(id) = range.clone().find(is_enum) {
                    let what = "using the class in a method that takes a `Self`, in an enum without members, is";
                    return unsupported(what, self.tree.span(ExprId::new(id)));
                }
            }
        }
        Ok(())
    }

    fn type_of_name(&mut self, is_flag: bool, at: u32) -> ExprId {
        let text = self.add(Expr::Name(Sym::of(Builtin::Str)), at);
        if !is_flag {
            return text;
        }
        let nothing = self.add(Expr::NoneValue, at);
        self.add(Expr::Binary(BinaryOp::Or, text, nothing), at)
    }

    /// Now that all enums are known, says what a member of any of them has as its value.
    pub(super) fn settle_open(&mut self) -> Result<()> {
        for open in std::mem::take(&mut self.open_enums) {
            if open.has_flags && open.boundary.is_none() {
                let ty = self.type_of_name(true, self.tree.functions[open.name as usize].name.at);
                self.tree.functions[open.name as usize].returns = Some(ty);
            }
            if open.like != Like::Nothing || open.boundary.is_some() || open.ty.is_some() {
                continue;
            }
            let at = self.tree.functions[open.value as usize].name.at;
            let mut all: Option<ExprId> = None;
            let mut known: Vec<ExprId> = vec![];
            for ty in open.below {
                if known.iter().any(|&other| self.tree.is_same_type(other, ty)) {
                    continue;
                }
                known.push(ty);
                let ty = self.type_again(ty);
                all = Some(match all {
                    Some(before) => self.add(Expr::Binary(BinaryOp::Or, before, ty), at),
                    None => ty,
                });
            }
            let ty = match all {
                Some(ty) => ty,
                None => self.add(Expr::Name(Sym::ANY), at),
            };
            self.tree.functions[open.value as usize].returns = Some(ty);
            if all.is_none() {
                self.library_file(Source::ANY)?;
            }
        }
        Ok(())
    }
}

impl Tree<'_> {
    /// Whether two types are written the same way.
    fn is_same_type(&self, a: ExprId, b: ExprId) -> bool {
        match (self[a], self[b]) {
            (Expr::Name(a), Expr::Name(b)) => a == b,
            (Expr::NoneValue, Expr::NoneValue) => true,
            (Expr::Binary(BinaryOp::Or, a, more), Expr::Binary(BinaryOp::Or, b, other)) => {
                self.is_same_type(a, b) && self.is_same_type(more, other)
            }
            (Expr::Item { object: a, index: x }, Expr::Item { object: b, index: y }) => {
                self.is_same_type(a, b) && self.is_same_type(x, y)
            }
            (Expr::Tuple(a), Expr::Tuple(b)) => {
                let pairs = a.range().zip(b.range());
                a.len == b.len && pairs.into_iter().all(|(a, b)| self.is_same_type(self.items[a], self.items[b]))
            }
            _ => false,
        }
    }
}

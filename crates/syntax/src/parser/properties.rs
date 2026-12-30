//! What else can make an attribute that calls a method: `@x.deleter`, `property(get, set)` in the
//! body of a class, and `@cached_property`.
//!
//! `x = property(_get, _set)` becomes the methods that `@property` and `@x.setter` make. Each calls
//! the method that was given, under another name that no class below can replace.
//!
//! A `@cached_property` is a property, too. It keeps its value in an attribute that looks as if it
//! had the same name, which is what `object.__dict__` shows, and only computes it if that isn't
//! there. The attribute that says so is the one that the checker adds for each that can be missing.

use super::enums::Made;
use super::*;

/// The methods of a property.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Get,
    Set,
    Delete,
}

impl Part {
    /// The last statement of its method.
    fn ends_with(self, value: ExprId) -> StmtKind {
        if self == Part::Get { StmtKind::Return(Some(value)) } else { StmtKind::Expr(value) }
    }
}

impl<'a> Parser<'a> {
    /// What comes after the name of a property in `@x.setter`.
    pub(super) fn changes_property(&mut self) -> Result<&'a str> {
        self.advance();
        let part = self.name("`setter`")?;
        Ok(self.tree.name(part))
    }

    /// The name of the methods that set or delete a property.
    pub(super) fn accessor_of(&mut self, property: Sym, name: Name, deletes: bool) -> Result<Sym> {
        if name.sym != property {
            let what = if deletes { "deleter" } else { "setter" };
            let what = format!("a {what} with another name than `{}` is", self.tree.symbols.name(property));
            return unsupported(&what, self.tree.name_span(name));
        }
        if !deletes {
            return Ok(self.setter_of(property));
        }
        if let Some(known) = self.tree.deleter(property) {
            return Ok(known);
        }
        let own = self.tree.symbols.fresh(self.tree.symbols.name(property));
        self.tree.deleters.push((property, own));
        self.tree.apart.push(own);
        Ok(own)
    }

    pub(super) fn setter_of(&mut self, property: Sym) -> Sym {
        if let Some(known) = self.tree.setter(property) {
            return known;
        }
        let own = self.tree.symbols.fresh(self.tree.symbols.name(property));
        self.tree.setters.push((property, own));
        self.tree.apart.push(own);
        own
    }

    /// `cached_property` or `functools.cached_property`, right after an `@` or before a `(`.
    pub(super) fn is_cached(&mut self) -> bool {
        self.is_decorator("functools", "cached_property", Helper::Cached)
    }

    /// Whether something of a module comes next, by itself or after the name of its module.
    pub(super) fn is_decorator(&mut self, module: &str, name: &str, helper: Helper) -> bool {
        if !self.is(Kind::Name) || self.in_library {
            return false;
        }
        let file = self.files[self.file].modules.get(&self.tok.sym);
        if let (Some(&file), Kind::Dot) = (file, self.ahead.kind) {
            let after = &self.source.padded()[self.ahead.hi as usize..];
            let is_word = |c: char| c.is_alphanumeric() || c == '_';
            let is_it = after.trim_start().strip_prefix(name).is_some_and(|rest| !rest.starts_with(is_word));
            return is_it && self.source.files()[file].module == module;
        }
        self.helper(self.tok.sym) == Some(helper)
    }

    /// Goes past that name.
    pub(super) fn skip_cached(&mut self) {
        while self.is(Kind::Name) || self.is(Kind::Dot) {
            self.advance();
        }
    }

    /// Reads `property(...)` or `cached_property(...)` as the value of an attribute of a class.
    /// Returns whether it is one.
    pub(super) fn made_property(&mut self, name: Name) -> Result<bool> {
        let is_call = self.is(Kind::Name) && self.ahead.kind == Kind::OpenParen && !self.in_library;
        if is_call && self.tree.symbols.name(self.tok.sym) == "property" && !self.is_written(self.tok.sym) {
            self.advance();
            self.property_of(name)?;
            return Ok(true);
        }
        if !self.is_cached() {
            return Ok(false);
        }
        self.skip_cached();
        self.expect(Kind::OpenParen)?;
        if self.is(Kind::Lambda) {
            let problem = Diagnostic::unsupported("a `lambda` as a `cached_property` is", self.span());
            return Err(Box::new(problem.help("write a method with `@cached_property`")));
        }
        let compute = self.tree.symbols.fresh(self.tree.name(name));
        self.tree.apart.push(compute);
        let number = self.part_of_property(name, (Part::Get, compute))?;
        self.tree.functions[number as usize].kind = MethodKind::Object;
        self.eat(Kind::Comma);
        self.expect(Kind::CloseParen)?;
        self.keep_result(name, number)?;
        Ok(true)
    }

    /// The parts of `property(get, set, delete, doc)`, from the `(` on.
    fn property_of(&mut self, name: Name) -> Result<()> {
        const NAMES: [(&str, Option<Part>); 4] =
            [("fget", Some(Part::Get)), ("fset", Some(Part::Set)), ("fdel", Some(Part::Delete)), ("doc", None)];
        let start = self.advance();
        let (mut at, mut has_getter) = (0, false);
        while !self.is(Kind::CloseParen) {
            if self.is(Kind::Name) && self.ahead.kind == Kind::Assign {
                let text = self.tree.symbols.name(self.tok.sym);
                let Some(place) = NAMES.iter().position(|known| known.0 == text) else {
                    return fail(format!("`property` has no parameter `{text}`"), self.span(), "");
                };
                at = place;
                self.advance();
                self.advance();
            }
            let Some(&(_, part)) = NAMES.get(at) else {
                return fail("`property` takes at most four values", self.span(), "");
            };
            at += 1;
            match part {
                _ if self.is(Kind::NoneValue) => _ = self.advance(),
                Some(part) => {
                    has_getter |= part == Part::Get;
                    let sym = match part {
                        Part::Get => name.sym,
                        Part::Set => self.accessor_of(name.sym, name, false)?,
                        Part::Delete => self.accessor_of(name.sym, name, true)?,
                    };
                    self.part_of_property(name, (part, sym))?;
                }
                // A text on its own is a comment, which is what this one is, too.
                None => {
                    let id = self.open();
                    let text = self.expression()?;
                    self.close(id, StmtKind::Expr(text));
                }
            }
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseParen)?;
        if self.is(Kind::Dot) {
            return unsupported("a method of a property is", self.span());
        }
        if !has_getter {
            return unsupported("a property without a method that reads it is", Span::new(start.lo, self.last));
        }
        Ok(())
    }

    /// Makes the method for one part of a property, which calls the function that is written here.
    /// Returns its number.
    fn part_of_property(&mut self, name: Name, (part, sym): (Part, Sym)) -> Result<u32> {
        let written = self.tok;
        let of = match (written.kind, self.ahead.kind) {
            (Kind::Lambda, _) if part != Part::Set => Some(self.lambda_as_method(part)?),
            (Kind::Name, Kind::Comma | Kind::CloseParen) => {
                let found = self.function_named(written.sym);
                found.inspect(|_| _ = self.advance())
            }
            _ => None,
        };
        let Some(of) = of else {
            let problem = Diagnostic::unsupported("this as a part of a property is", self.span());
            return Err(Box::new(problem.help("give it a method of this class or a function, by its name")));
        };
        let code = self.tree.functions[of as usize];
        let at = name.at;
        let callee = match code.class {
            Some(class) => {
                // No class below can replace the method under this name.
                let same = Name { sym: self.tree.symbols.fresh(self.tree.symbols.name(code.name.sym)), at: written.lo };
                self.tree.same_methods.push((class, same, code.name.sym));
                self.tree.apart.push(same.sym);
                same.sym
            }
            None => code.name.sym,
        };
        let made = self.start_made(sym, at);
        let own = Name { sym: self.tree.symbols.fresh("self"), at };
        let value = Name { sym: self.tree.symbols.fresh(self.tree.name(name)), at };
        let names = if part == Part::Set { &[own, value][..] } else { &[own] };
        let nothing = self.add(Expr::NoneValue, at);
        let id = self.open();
        let call = match code.class {
            Some(_) => self.call_own(own, callee, &names[1..]),
            None => {
                let values: Vec<ExprId> = names.iter().map(|name| self.add(Expr::Name(name.sym), at)).collect();
                self.call_with(callee, &values, at)
            }
        };
        self.close_at(id, part.ends_with(call), self.tree.name_span(name));
        let number = made.number;
        if part == Part::Get {
            self.end_getter(made, own, (call, nothing.index() as u32 + 1), of);
        } else {
            let ty = self.tree.params(&code).get(1).and_then(|param| param.ty);
            let params = [(own, None), (value, ty)];
            self.end_accessor(made, &params[..names.len()], nothing);
        }
        Ok(number)
    }

    /// Makes a method of a `lambda` that gets the object. Returns its number.
    fn lambda_as_method(&mut self, part: Part) -> Result<u32> {
        let written = self.advance();
        let sym = self.tree.symbols.fresh("<lambda>");
        self.tree.apart.push(sym);
        let made = self.start_made(sym, written.lo);
        let nothing = self.add(Expr::NoneValue, written.lo);
        let mut params = vec![];
        self.parameters(&mut params, Kind::Colon, Of::Lambda)?;
        self.expect(Kind::Colon)?;
        let [Param { name: own, default: None, given: Given::ByPlaceOrName | Given::ByPlace, .. }] = params[..] else {
            return fail("this gets the object and nothing else", Span::new(written.lo, written.hi), "");
        };
        self.note_own_object(own);
        let id = self.open();
        let value = self.expression()?;
        self.close(id, part.ends_with(value));
        let number = made.number;
        self.end_made(made, &params, nothing, nothing.index() as u32 + 1, Some(MethodKind::Object));
        // The type of its value is the one of the property.
        let forwards = (part == Part::Get).then_some(number);
        self.tree.functions[number as usize].remarks = Remarks { forwards, ..Remarks::default() };
        Ok(number)
    }

    /// Whether the program has its own function or class with this name.
    fn is_written(&mut self, name: Sym) -> bool {
        let own = self.meaning(name);
        self.function_named(name).is_some() || self.tree.classes.iter().any(|class| class.name.sym == own)
    }

    /// The method of this class so far, or else the function of the module, that a name means.
    fn function_named(&mut self, name: Sym) -> Option<u32> {
        let class = self.class;
        if self.tree.shared[self.first_shared..].iter().any(|shared| shared.name.sym == name) {
            return None;
        }
        let same = self.tree.same_methods.iter().find(|same| Some(same.0) == class && same.1.sym == name);
        let name = same.map_or(name, |same| same.2);
        let is_method = |code: &Function| code.class == class && code.name.sym == name;
        let found = self.tree.functions.iter().rposition(is_method).or_else(|| {
            let own = self.meaning(name);
            let is_it = |code: &Function| code.class.is_none() && code.inner.is_none() && code.name.sym == own;
            self.tree.functions.iter().rposition(is_it)
        })?;
        let code = &self.tree.functions[found];
        let is_plain = code.kind == MethodKind::Object && code.generic.is_none() && !code.remarks.is_abstract;
        is_plain.then_some(found as u32)
    }

    /// The attribute behind each `@cached_property` with this name, and the one that says whether an
    /// object lacks it.
    fn kept_of(&mut self, name: Name) -> (Sym, Sym) {
        if let Some(known) = self.tree.kept.iter().find(|kept| kept.0 == name.sym) {
            return (known.1, known.2);
        }
        let [place, lacks] = [(); 2].map(|()| self.tree.symbols.fresh(self.tree.name(name)));
        self.tree.kept.push((name.sym, place, lacks));
        self.tree.apart.push(place);
        (place, lacks)
    }

    /// Makes the property for a method that computes its value.
    pub(super) fn keep_result(&mut self, name: Name, number: u32) -> Result<()> {
        let code = self.tree.functions[number as usize];
        if code.yields || code.remarks.is_async || code.kind != MethodKind::Object || code.remarks.is_abstract {
            let what = "a `cached_property` for this kind of method is";
            let problem = Diagnostic::unsupported(what, self.tree.name_span(name));
            return Err(Box::new(problem.help("write it for a plain method that returns the value")));
        }
        let kept = self.kept_of(name);
        self.kept_getter(name, kept, number)?;
        self.kept_setter(name, kept.0, number)?;
        self.kept_deleter(name, kept.0)
    }

    /// ```python
    /// if self.lacks:
    ///     value = self.compute()
    ///     self.place = value
    ///     return value
    /// return self.place
    /// ```
    fn kept_getter(&mut self, name: Name, (place, lacks): (Sym, Sym), number: u32) -> Result<()> {
        let (at, span) = (name.at, self.tree.name_span(name));
        let made = self.start_made(name.sym, at);
        let exprs = self.tree.exprs.len() as u32;
        let own = Name { sym: self.tree.symbols.fresh("self"), at };
        let value = Name { sym: self.tree.symbols.fresh(self.tree.name(name)), at };
        let choice = self.open();
        let test = self.kept_place(own, lacks, span);

        let id = self.open();
        let compute = self.tree.functions[number as usize].name.sym;
        let call = self.call_own(own, compute, &[]);
        self.close_at(id, StmtKind::Assign { target: value, value: call }, span);
        self.keep(name, place, (own, value), number);

        let id = self.open();
        let result = self.add(Expr::Name(value.sym), at);
        self.close_at(id, StmtKind::Return(Some(result)), span);
        self.close_at(choice, StmtKind::If { test, other: self.next_stmt() }, span);

        let id = self.open();
        let result = self.kept_place(own, place, self.source.nowhere());
        self.close_at(id, StmtKind::Return(Some(result)), self.source.nowhere());
        self.end_getter(made, own, (result, exprs), number);
        Ok(())
    }

    /// `self.place = value`
    fn kept_setter(&mut self, name: Name, place: Sym, number: u32) -> Result<()> {
        let sym = self.accessor_of(name.sym, name, false)?;
        let made = self.start_made(sym, name.at);
        let nothing = self.add(Expr::NoneValue, name.at);
        let own = Name { sym: self.tree.symbols.fresh("self"), at: name.at };
        let value = Name { sym: self.tree.symbols.fresh(self.tree.name(name)), at: name.at };
        let id = self.open();
        let place = self.kept_place(own, place, self.tree.name_span(name));
        let kept = self.add(Expr::Name(value.sym), name.at);
        self.close_at(id, StmtKind::Put { place, value: kept }, self.tree.name_span(name));
        let ty = self.tree.functions[number as usize].returns;
        self.end_accessor(made, &[(own, None), (value, ty)], nothing);
        Ok(())
    }

    /// `del self.place`
    fn kept_deleter(&mut self, name: Name, place: Sym) -> Result<()> {
        let sym = self.accessor_of(name.sym, name, true)?;
        let made = self.start_made(sym, name.at);
        let nothing = self.add(Expr::NoneValue, name.at);
        let own = Name { sym: self.tree.symbols.fresh("self"), at: name.at };
        let id = self.open();
        // If it isn't there, whoever wants to delete it is to blame.
        let place = self.kept_place(own, place, self.source.nowhere());
        self.close_at(id, StmtKind::Delete(place), self.source.nowhere());
        self.end_accessor(made, &[(own, None)], nothing);
        Ok(())
    }

    /// Completes a method that returns nothing, where `nothing` is the type that says so.
    fn end_accessor(&mut self, made: Made, params: &[(Name, Option<ExprId>)], nothing: ExprId) {
        let param = |&(name, ty)| Param { name, ty, default: None, given: Given::ByPlaceOrName };
        let params: Vec<Param> = params.iter().map(param).collect();
        self.end_made(made, &params, nothing, nothing.index() as u32 + 1, Some(MethodKind::Object));
    }

    /// `self.place: T = value`, with the type that the method for the value returns.
    fn keep(&mut self, name: Name, place: Sym, (own, value): (Name, Name), number: u32) {
        let id = self.open();
        let place = self.kept_place(own, place, self.tree.name_span(name));
        let ty = self.tree.functions[number as usize].returns.map(|ty| self.type_again(ty));
        let kept = self.add(Expr::Name(value.sym), name.at);
        let kind = match ty {
            Some(ty) => StmtKind::PutTyped { place, ty, value: Some(kept) },
            None => StmtKind::Put { place, value: kept },
        };
        self.close_at(id, kind, self.tree.name_span(name));
    }

    /// `self.place`, without any of the methods that have a say in what an attribute is.
    fn kept_place(&mut self, own: Name, place: Sym, at: Span) -> ExprId {
        let object = self.add(Expr::Name(own.sym), own.at);
        let id = self.add(Expr::Attribute { object, name: place }, own.at);
        self.tree.expr_spans[id.index()] = at;
        self.tree.own_attributes.insert(id);
        id
    }

    /// `self.method(values)`
    fn call_own(&mut self, own: Name, method: Sym, values: &[Name]) -> ExprId {
        let values: Vec<Arg> = [own]
            .iter()
            .chain(values)
            .map(|name| Arg { name: None, value: self.add(Expr::Name(name.sym), own.at) })
            .collect();
        let start = self.tree.args.len() as u32;
        self.tree.args.extend(&values);
        self.add(Expr::Method { name: method, args: List { start, len: values.len() as u32 } }, own.at)
    }

    /// Completes a method that returns what another one returns.
    fn end_getter(&mut self, made: Made, own: Name, (result, exprs): (ExprId, u32), of: u32) {
        let code = self.tree.functions[of as usize];
        let number = made.number;
        let param = Param { name: own, ty: None, default: None, given: Given::ByPlaceOrName };
        self.end_made(made, &[param], result, exprs, Some(MethodKind::Property));
        let method = &mut self.tree.functions[number as usize];
        (method.returns, method.header) = (code.returns, code.header);
        method.remarks.forwards = Some(of);
    }
}

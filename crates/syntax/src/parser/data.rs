//! Data classes with options, such as `field(compare=False)` and `kw_only=True`.
//!
//! The compiler knows what the objects of a plain data class do. For one with options, the
//! methods that Python's `@dataclass` writes are added right here, with the same code as
//! there. From then on, they are methods like any others.

use super::*;

/// What `field(...)` says about an attribute.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Options {
    /// Whether the text of an object mentions it.
    pub is_shown: bool,
    /// Whether it matters for `==` and the order.
    pub is_compared: bool,
    /// Whether it matters for the hash, if that is something else.
    pub is_hashed: Option<bool>,
    /// Whether a call has to give it by its name, even if no call gives it.
    pub is_by_name: bool,
    /// What the program itself wants to know about it.
    pub metadata: Option<ExprId>,
    pub doc: Option<ExprId>,
}

impl Options {
    pub const USUAL: Options =
        Options { is_shown: true, is_compared: true, is_hashed: None, is_by_name: false, metadata: None, doc: None };
}

/// An attribute of a data class, and what is special about it.
#[derive(Clone, Copy)]
pub(super) struct Attribute {
    pub param: Param,
    pub options: Options,
    /// The class that it comes from.
    pub class: u32,
    /// Whether it is an `InitVar`, which objects don't keep.
    pub is_passed: bool,
}

/// Makes `self.name` and the like. All of it is at the name of the class.
#[derive(Clone, Copy)]
pub(super) struct Side(pub Sym);

/// One that a base has too keeps its place.
fn add(all: &mut Vec<Attribute>, field: Attribute) {
    match all.iter_mut().find(|known| known.param.name.sym == field.param.name.sym) {
        Some(known) => *known = field,
        None => all.push(field),
    }
}

impl<'a> Parser<'a> {
    /// Adds what `@dataclass` writes, if something about the attributes isn't as usual.
    pub(super) fn data_methods(&mut self, class: Name, base: Option<Name>, data: &mut Data, own: List) -> Result<()> {
        let has_table = self.has_tables && !self.in_library;
        if !self.has_options && !has_table {
            return Ok(());
        }
        let number = self.class.expect("it is being read");
        let mut all = self.attributes_above(number, base);
        self.add_attributes(&mut all, number, own);
        if has_table {
            self.write_table(class, &all);
        }
        if all.iter().any(|field| field.param.given != Given::ByPlaceOrName || field.is_passed)
            && !self.has_method(number, Sym::DUNDER_INIT)
        {
            self.write_init(class, base, &all)?;
        }
        all.retain(|field| !field.is_passed);
        if all.iter().any(|field| !field.options.is_shown) && !self.has_method(number, Sym::REPR) {
            self.write_repr(class, &all);
        }
        let names_of = |is_it: fn(&Options) -> bool| {
            let those = all.iter().filter(|field| is_it(&field.options));
            those.map(|field| field.param.name.sym).collect::<Vec<Sym>>()
        };
        let hashed = names_of(Options::counts_for_hash);
        let is_special = hashed.len() < all.len() || all.iter().any(|field| !field.options.is_compared);
        if data.eq && data.frozen && is_special && !self.has_method(number, Sym::HASH) {
            let types = all.iter().filter(|field| field.options.counts_for_hash()).filter_map(|field| field.param.ty);
            match self.without_hash(types) {
                Some(ty) => self.write_no_hash(class, ty.into())?,
                None => self.write_hash(class, &hashed),
            }
        }
        if data.eq && all.iter().any(|field| !field.options.is_compared) {
            let names = names_of(|options| options.is_compared);
            if !self.has_method(number, Sym::EQ) {
                self.write_equality(class, &names);
            }
            if std::mem::take(&mut data.order) {
                use CompareOp::*;
                for (name, op) in [(Sym::LT, Lt), (Sym::LE, Le), (Sym::GT, Gt), (Sym::GE, Ge)] {
                    self.write_order(class, name, op, &names);
                }
            }
        }
        Ok(())
    }

    fn has_method(&self, class: u32, name: Sym) -> bool {
        self.tree.functions.iter().rev().any(|f| f.class == Some(class) && f.name.sym == name)
    }

    /// The attributes of a class that was read before, from the first base on.
    pub(super) fn attributes_of(&self, class: u32) -> Vec<Attribute> {
        let of = &self.tree.classes[class as usize];
        let mut all = self.attributes_above(class, of.base);
        if of.data.is_some() {
            self.add_attributes(&mut all, class, of.fields);
        }
        all
    }

    /// Those of all bases. If there are several, the next one in Python's order says what an
    /// attribute is, even if it only has it from a base of its own.
    fn attributes_above(&self, class: u32, base: Option<Name>) -> Vec<Attribute> {
        if !self.has_more_bases(class) {
            return self.class_of_base(base).map_or(vec![], |base| self.attributes_of(base));
        }
        let mut all = vec![];
        for above in Bases::line(&self.tree, class).into_iter().skip(1).rev() {
            self.attributes_of(above).into_iter().for_each(|field| add(&mut all, field));
        }
        all
    }

    fn has_more_bases(&self, class: u32) -> bool {
        self.tree.more_bases.iter().any(|base| base.0 == class)
    }

    fn class_of_base(&self, base: Option<Name>) -> Option<u32> {
        let base = base?.sym;
        self.tree.classes.iter().rposition(|class| class.name.sym == base).map(|class| class as u32)
    }

    /// Whether objects of a class that is being read have a `__post_init__`.
    fn has_post_init(&self, own: u32, base: Option<Name>) -> bool {
        if self.has_more_bases(own) {
            return Bases::line(&self.tree, own).into_iter().any(|class| self.has_method(class, Sym::POST_INIT));
        }
        let mut line = std::iter::successors(self.class_of_base(base), |&class| {
            self.class_of_base(self.tree.classes[class as usize].base)
        });
        self.has_method(own, Sym::POST_INIT) || line.any(|class| self.has_method(class, Sym::POST_INIT))
    }

    fn add_attributes(&self, all: &mut Vec<Attribute>, class: u32, own: List) {
        let passed = || self.passed_on.iter().filter(|passed| passed.class == class);
        let mut give = |param: Param, is_passed: bool| {
            let is_it = |known: &&(u32, Sym, Options)| known.0 == class && known.1 == param.name.sym;
            let options = self.options.iter().find(is_it).map_or(Options::USUAL, |known| known.2);
            add(all, Attribute { param, options, class, is_passed });
        };
        for (at, &param) in self.tree.params[own.range()].iter().enumerate() {
            passed().filter(|passed| passed.before as usize == at).for_each(|passed| give(passed.param, true));
            give(param, false);
        }
        passed().filter(|passed| passed.before == own.len).for_each(|passed| give(passed.param, true));
    }

    fn write_init(&mut self, class: Name, base: Option<Name>, all: &[Attribute]) -> Result<()> {
        let at = class.at;
        let made = self.start_made(Sym::DUNDER_INIT, at);
        let itself = self.itself(at);
        let mut params = vec![itself];
        let mut optional: Option<Name> = None;
        for given in [Given::ByPlaceOrName, Given::ByName] {
            for &Attribute { param, .. } in all.iter().filter(|field| field.param.given == given) {
                match (param.default, optional) {
                    _ if given == Given::ByName => {}
                    (Some(_), _) => optional = Some(param.name),
                    (None, Some(before)) => {
                        let (name, other) = (self.tree.name(param.name), self.tree.name(before));
                        let title = format!("`{name}` needs a default, because `{other}` has one");
                        let problem = Diagnostic::new("E0205", title, self.tree.name_span(param.name), "");
                        return Err(Box::new(problem.also(self.tree.name_span(before), "this one can be left out")));
                    }
                    (None, None) => {}
                }
                let ty = param.ty.map(|ty| self.type_again(ty));
                let default = param.default.map(|value| self.value_again(value));
                params.push(Param { ty, default, ..param });
            }
        }
        let returns = self.add(Expr::NoneValue, at);
        let exprs = self.tree.exprs.len() as u32;
        for &Attribute { param, .. } in all.iter().filter(|field| !field.is_passed) {
            let is_given = param.given != Given::Never;
            if !is_given && param.default.is_none() {
                continue;
            }
            let id = self.open();
            let place = self.part(Side(itself.name.sym), param.name.sym, at);
            let value = match param.default.filter(|_| !is_given) {
                Some(default) => self.value_again(default),
                None => self.add(Expr::Name(param.name.sym), at),
            };
            self.close(id, StmtKind::Put { place, value });
        }
        if self.has_post_init(self.class.expect("it is being read"), base) {
            let id = self.open();
            let object = self.add(Expr::Name(itself.name.sym), at);
            let passed = all.iter().filter(|field| field.is_passed).map(|field| field.param.name.sym);
            let passed: Vec<ExprId> = passed.map(|name| self.add(Expr::Name(name), at)).collect();
            let call = self.method(object, Sym::POST_INIT, &passed);
            self.close(id, StmtKind::Expr(call));
        }
        self.end_made(made, &params, returns, exprs, Some(MethodKind::Object));
        Ok(())
    }

    /// `return f"{type(self).__name__}(name={self.name!r})"`
    fn write_repr(&mut self, class: Name, all: &[Attribute]) {
        let at = class.at;
        let made = self.start_made(Sym::REPR, at);
        let itself = self.itself(at);
        let returns = self.add(Expr::Name(Sym::of(Builtin::Str)), at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let object = self.add(Expr::Name(itself.name.sym), at);
        // `Tree.Node` shows up as that, while its `__name__` is only the last part.
        let what = if self.tree.nested.is_empty() { Detail::Name } else { Detail::Qualified };
        let with_classes = self.add(what.as_number(), at);
        let name = self.call_with(Sym::of(Builtin::Named), &[object, with_classes], at);
        let mut pieces = vec![self.add(Expr::Show { value: name, how: Conversion::Str, format: None }, at)];
        let mut before = "(";
        for field in all.iter().filter(|field| field.options.is_shown) {
            let Name { sym: name, at: place } = field.param.name;
            let is_own = place > at;
            let text = if is_own { self.tree.full_name_in(class, name) } else { self.tree.full_name(field.param.name) };
            let text = format!("{before}{text}=");
            pieces.push(self.text(text.into(), at));
            let value = self.part(Side(itself.name.sym), name, at);
            pieces.push(self.add(Expr::Show { value, how: Conversion::Repr, format: None }, at));
            before = ", ";
        }
        pieces.push(self.text(if before == "(" { "()" } else { ")" }.into(), at));
        let start = self.tree.items.len() as u32;
        self.tree.items.extend_from_slice(&pieces);
        let value = self.add(Expr::Join(List { start, len: pieces.len() as u32 }), at);
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &[itself], returns, exprs, Some(MethodKind::Object));
    }

    fn write_hash(&mut self, class: Name, names: &[Sym]) {
        let at = class.at;
        let made = self.start_made(Sym::HASH, at);
        let itself = self.itself(at);
        let returns = self.add(Expr::Name(Sym::of(Builtin::Int)), at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let all = self.all_parts(Side(itself.name.sym), names, at);
        let value = self.call_with(Sym::of(Builtin::Hash), &[all], at);
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &[itself], returns, exprs, Some(MethodKind::Object));
    }

    /// `if self is other: return True`, a test of the class, and one of each attribute.
    fn write_equality(&mut self, class: Name, names: &[Sym]) {
        let at = class.at;
        let made = self.start_made(Sym::EQ, at);
        let ty = self.add(Expr::Name(Sym::OBJECT), at);
        let (itself, other) = (self.itself(at), self.other(ty, at));
        let returns = self.add(Expr::Name(Sym::of(Builtin::Bool)), at);
        let exprs = self.tree.exprs.len() as u32;
        self.return_if(at, Expr::Bool(true), |p| {
            let [left, right] = [itself, other].map(|side| p.add(Expr::Name(side.name.sym), at));
            p.add(Expr::Compare(CompareOp::Is, left, right), at)
        });
        self.same_class(itself, other, at);
        for &name in names {
            self.return_if(at, Expr::Bool(false), |p| {
                let [left, right] = [itself, other].map(|side| p.part(Side(side.name.sym), name, at));
                let same = p.add(Expr::Compare(CompareOp::Eq, left, right), at);
                p.add(Expr::Unary(UnaryOp::Not, same), at)
            });
        }
        let id = self.open();
        let value = self.add(Expr::Bool(true), at);
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &[itself, other], returns, exprs, Some(MethodKind::Object));
    }

    /// `return (self.a, self.b) < (other.a, other.b)`, if both have the same class
    fn write_order(&mut self, class: Name, name: Sym, op: CompareOp, names: &[Sym]) {
        let at = class.at;
        let made = self.start_made(name, at);
        let ty = self.add(Expr::Name(class.sym), at);
        let (itself, other) = (self.itself(at), self.other(ty, at));
        let returns = self.add(Expr::Name(Sym::of(Builtin::Bool)), at);
        let exprs = self.tree.exprs.len() as u32;
        self.same_class(itself, other, at);
        let id = self.open();
        let [left, right] = [itself, other].map(|side| self.all_parts(Side(side.name.sym), names, at));
        let value = self.add(Expr::Compare(op, left, right), at);
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &[itself, other], returns, exprs, Some(MethodKind::Object));
    }

    pub(super) fn itself(&mut self, at: u32) -> Param {
        let name = Name { sym: self.tree.symbols.fresh("self"), at };
        Param { name, ty: None, default: None, given: Given::ByPlaceOrName }
    }

    fn other(&mut self, ty: ExprId, at: u32) -> Param {
        let name = Name { sym: self.tree.symbols.fresh("other"), at };
        Param { name, ty: Some(ty), default: None, given: Given::ByPlaceOrName }
    }

    pub(super) fn part(&mut self, Side(object): Side, name: Sym, at: u32) -> ExprId {
        let object = self.add(Expr::Name(object), at);
        self.add(Expr::Attribute { object, name }, at)
    }

    /// `(self.a, self.b)`
    fn all_parts(&mut self, side: Side, names: &[Sym], at: u32) -> ExprId {
        let parts: Vec<ExprId> = names.iter().map(|&name| self.part(side, name, at)).collect();
        self.tuple_expr(&parts, at)
    }

    /// `if type(other) is not type(self): return NotImplemented`
    fn same_class(&mut self, itself: Param, other: Param, at: u32) {
        self.return_if(at, Expr::Name(Sym::NOT_IMPLEMENTED), |p| {
            let [left, right] = [other, itself].map(|side| {
                let object = p.add(Expr::Name(side.name.sym), at);
                p.call_with(Sym::TYPE, &[object], at)
            });
            p.add(Expr::Compare(CompareOp::IsNot, left, right), at)
        });
    }

    fn return_if(&mut self, at: u32, value: Expr, test: impl FnOnce(&mut Self) -> ExprId) {
        let id = self.open();
        let test = test(self);
        let inner = self.open();
        let value = self.add(value, at);
        self.close(inner, StmtKind::Return(Some(value)));
        self.close(id, StmtKind::If { test, other: self.next_stmt() });
    }
}

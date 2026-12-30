//! `__init__` in an enum. A member is only a number, so what this method sets is kept in an object
//! of a class that nobody can mention. Python calls the method once for each member, right after
//! the body of the enum. `member.mass` is a property that asks the object of that member.

use super::enums::{Looks, Member, Members};
use super::overloads::Again;
use super::*;

/// The `__init__` of the enum that is being read.
pub(super) struct Init {
    /// The class that has it.
    class: Name,
    number: u32,
    /// The attributes that it sets.
    names: Vec<Name>,
    /// The variable with the member whose turn it is, if the method asks for its name or value.
    turn: Option<Sym>,
    /// The method that gives the object of a member.
    kept: Sym,
    /// The variables with the objects, one for each number of a member.
    objects: Vec<Sym>,
    /// Where the enum starts.
    lo: u32,
}

impl<'a> Parser<'a> {
    /// Reads the `__init__` of an enum, whose body comes next. Its class takes the place of the
    /// statement `id`, and the enum gets the one after it.
    pub(super) fn read_init(&mut self, class: Name, id: StmtId) -> Result<StmtId> {
        let begin = self.again();
        let found = self.find_init().unwrap_or(None);
        self.go_again(&begin);
        let Some(start) = found else { return Ok(id) };
        let own = Name { sym: self.tree.symbols.fresh(self.tree.name(class)), at: class.at };
        let number = self.tree.classes.len() as u32;
        let (first, from) = (self.tree.functions.len() as u32, self.tree.exprs.len() as u32);
        (self.class, self.class_name) = (Some(number), Some(own.sym));
        let members = self.members.take();
        let sees = self.enter_scope(class.sym);
        self.go_again(&start);
        self.depth += 1;
        let read = self.function(Above::default());
        self.depth -= 1;
        self.leave_scope(sees);
        self.go_again(&begin);
        self.members = members;
        read?;
        let methods = (first, self.tree.functions.len() as u32);
        let end = self.tree.exprs.len() as u32;
        let file = self.file as u32;
        self.tree.classes.push(Class { name: own, file, methods, start: from, end, ..NO_CLASS });
        let lo = self.tree.stmt_spans[id.0 as usize].lo;
        self.close(id, StmtKind::Class(number));
        let (names, turn) = self.settle_init(first)?;
        let kept = self.tree.symbols.fresh("kept");
        self.init = Some(Init { class: own, number, names, turn, kept, objects: vec![], lo });
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = lo;
        Ok(id)
    }

    /// Where `def __init__` is in the body that comes next.
    fn find_init(&mut self) -> Result<Option<Again<'a>>> {
        self.advance();
        if !self.eat(Kind::Newline) {
            return Ok(None);
        }
        self.advance();
        while !matches!(self.tok.kind, Kind::Dedent | Kind::End) {
            let start = self.again();
            let is_decorated = self.is(Kind::At);
            while self.is(Kind::At) {
                self.pass_line();
            }
            if self.is(Kind::Class) {
                self.pass_block()?;
            } else if self.next_method()?.is_some_and(|method| method.0 == Sym::DUNDER_INIT) && !is_decorated {
                return Ok(Some(start));
            }
        }
        Ok(None)
    }

    /// Goes past it in the body of the enum, if it has been read already.
    pub(super) fn pass_init(&mut self) -> Result<bool> {
        let is_it =
            self.init.is_some() && self.members.is_some() && self.is(Kind::Def) && self.ahead.sym == Sym::DUNDER_INIT;
        if is_it {
            self.pass_block()?;
        }
        Ok(is_it)
    }

    /// Finds the attributes that an `__init__` sets. Its object isn't the member, so it can't be
    /// used for anything else than those, and for the name and the value of the member.
    fn settle_init(&mut self, number: u32) -> Result<(Vec<Name>, Option<Sym>)> {
        let function = self.tree.functions[number as usize];
        let Some(own) = self.tree.params(&function).first().map(|param| param.name.sym) else {
            return Ok((vec![], None));
        };
        let is_own = |tree: &Tree, id: ExprId| matches!(tree[id], Expr::Name(sym) if sym == own);
        let mut names: Vec<Name> = vec![];
        for index in function.body.0.0 as usize..function.body.1.0 as usize {
            let (StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } | StmtKind::PutTyped { place, .. }) =
                self.tree.stmts[index].kind
            else {
                continue;
            };
            let Expr::Attribute { object, name } = self.tree[place] else { continue };
            if !is_own(&self.tree, object) {
                continue;
            }
            let text = self.tree.symbols.name(name);
            if ["value", "name", "_value_", "_name_"].contains(&text) {
                return unsupported(
                    &format!("setting `{text}` in the `__init__` of an enum is"),
                    self.tree.span(place),
                );
            }
            if !names.iter().any(|known| known.sym == name) {
                names.push(Name { sym: name, at: self.tree.span(place).hi - text.len() as u32 });
            }
        }

        let mut turn = None;
        let mut uses: Vec<usize> = vec![];
        let exprs = function.exprs.0 as usize..function.exprs.1 as usize;
        for id in exprs.clone() {
            match self.tree.exprs[id] {
                Expr::Attribute { object, name } if is_own(&self.tree, object) => {
                    let text = self.tree.symbols.name(name);
                    if names.iter().any(|known| known.sym == name) {
                        uses.push(object.index());
                    } else if ["value", "name", "_value_", "_name_"].contains(&text) {
                        let turn = *turn.get_or_insert_with(|| self.tree.symbols.fresh("turn"));
                        self.tree.exprs[object.index()] = Expr::Name(turn);
                    }
                }
                // `Enum` has one that does nothing.
                Expr::Method { name: Sym::DUNDER_INIT, args } => {
                    let object = self.tree.args[args.start as usize].value;
                    let is_super = matches!(self.tree[object], Expr::Call { callee, args: List { len: 0, .. } } if callee == Sym::of(Builtin::Super));
                    if is_super && args.len == 1 {
                        self.tree.exprs[object.index()] = Expr::NoneValue;
                        self.tree.exprs[id] = Expr::NoneValue;
                    }
                }
                _ => {}
            }
        }
        let is_free = |id: &usize| is_own(&self.tree, ExprId::new(*id)) && !uses.contains(id);
        if let Some(free) = exprs.clone().find(is_free) {
            let title = "using a member in its own `__init__` for something else than its attributes is";
            let problem = Diagnostic::unsupported(title, self.tree.span(ExprId::new(free)));
            return Err(Box::new(problem.help("a property can compute the same later, from the attributes")));
        }
        // It would ask for the member when it is called, and not when it is made.
        let has_inner = self.tree.functions.len() > number as usize + 1;
        if turn.is_some() && has_inner {
            let title = "asking for the name or the value in an `__init__` with other functions inside is";
            return unsupported(title, self.tree.name_span(function.name));
        }
        Ok((names, turn))
    }

    /// Takes the attributes out of `fields` that the body of the enum only declares.
    pub(super) fn declared_by_init(&mut self, fields: &mut Vec<Param>) {
        let Some(init) = &self.init else { return };
        let is_set = |field: &mut Param| init.names.iter().any(|name| name.sym == field.name.sym);
        let declared: Vec<Param> = fields.extract_if(.., is_set).collect();
        let list = List { start: self.tree.params.len() as u32, len: declared.len() as u32 };
        self.tree.params.extend(declared);
        self.tree.classes[init.number as usize].fields = list;
    }

    /// Adds a property for each attribute that the `__init__` sets. `index` is the attribute with the
    /// number of a member, and `own` has the names of all methods.
    pub(super) fn properties_of_init(
        &mut self,
        init: &mut Init,
        members: &Members,
        index: Name,
        own: &[Sym],
    ) -> Result<()> {
        for member in &members.all {
            if member.number as usize == init.objects.len() {
                init.objects.push(self.tree.symbols.fresh(self.tree.name(member.name)));
            }
        }
        // `if self.index == 0: return first`, and so on.
        let at = index.at;
        let made = self.start_made(init.kept, at);
        let itself = Name { sym: self.tree.symbols.fresh("self"), at };
        let param = Param { name: itself, ty: None, default: None, given: Given::ByPlaceOrName };
        let returns = self.add(Expr::Name(init.class.sym), at);
        let exprs = self.tree.exprs.len() as u32;
        self.choose((itself.sym, index), (0, init.objects.len()), &mut |this, place| {
            this.add(Expr::Name(init.objects[place]), at)
        });
        self.end_made(made, &[param], returns, exprs, Some(MethodKind::Object));
        for &name in &init.names {
            let is_taken = own.contains(&name.sym) || members.all.iter().any(|member| member.name.sym == name.sym);
            if is_taken {
                let title = format!("an attribute `{}` next to something else with this name is", self.tree.name(name));
                return unsupported(&title, self.tree.name_span(name));
            }
            self.property_of_init(name, init, at);
        }
        Ok(())
    }

    /// Calls the `__init__` for each member, right after the class.
    pub(super) fn call_init(&mut self, class: Name, init: &Init, members: &Members) -> Result<()> {
        let at = class.at;
        let mut count = 0;
        for member in &members.all {
            let is_new = member.number == count;
            if let Some(sym) = init.turn {
                if !is_new {
                    let title = "a second name for a member whose `__init__` asks for the name or the value is";
                    return unsupported(title, self.tree.name_span(member.name));
                }
                let id = self.open();
                let value = self.member_object(class.sym, member.number.into(), at);
                self.close(id, StmtKind::Assign { target: Name { sym, at }, value });
            }
            let id = self.open();
            let values = self.values_for_init(member, members.like)?;
            let value = self.call_with(init.class.sym, &values, at);
            self.tree.expr_spans[value.index()] = self.tree.span(member.written);
            self.tree.shown.push((value, Span::new(init.lo, self.last)));
            // Python calls it for a second name too, and then forgets that object.
            let sym = match is_new {
                true => init.objects[member.number as usize],
                false => self.tree.symbols.fresh(self.tree.name(member.name)),
            };
            count += u32::from(is_new);
            self.close(id, StmtKind::Assign { target: Name { sym, at }, value });
        }
        Ok(())
    }

    /// The arguments that an `__init__` gets for a member: the parts of a tuple, or the value.
    fn values_for_init(&mut self, member: &Member, like: Like) -> Result<Vec<ExprId>> {
        let at = member.name.at;
        if let Expr::Tuple(items) = self.tree[member.written] {
            let items = self.tree.items[items.range()].to_vec();
            if member.value == member.written {
                return Ok(items.into_iter().map(|item| self.value_again(item)).collect());
            }
            if !items.iter().any(|&item| matches!(self.tree[item], Expr::Spread(_))) {
                let part = |(place, item): (usize, ExprId)| {
                    let object = self.value_again(member.value);
                    let index = self.add(Expr::Int(place as u64), at);
                    let part = self.add(Expr::Item { object, index }, at);
                    self.tree.expr_spans[part.index()] = self.tree.span(item);
                    part
                };
                return Ok(items.into_iter().enumerate().map(part).collect());
            }
        } else if like != Like::Nothing || matches!(self.looks(member.value), Some(Looks::Is(_) | Looks::Nothing)) {
            return Ok(vec![self.value_again(member.value)]);
        }
        let problem = Diagnostic::unsupported(
            "a value like this for the `__init__` of an enum is",
            self.tree.span(member.written),
        );
        Err(Box::new(problem.help("write the tuple itself, for example `EARTH = (5.976e24, 6.37814e6)`")))
    }

    /// `return self.kept().mass`, and `self.kept().mass = value`
    fn property_of_init(&mut self, name: Name, init: &Init, at: u32) {
        for sets in [false, true] {
            let called = if sets { self.setter_of(name.sym) } else { name.sym };
            let made = self.start_made(called, at);
            self.tree.set_by_init.push((made.number, init.number, name.sym));
            let [itself, value] = ["self", "value"].map(|text| Name { sym: self.tree.symbols.fresh(text), at });
            let param = |name: Name| Param { name, ty: None, default: None, given: Given::ByPlaceOrName };
            let exprs = self.tree.exprs.len() as u32;
            let id = self.open();
            let member = self.add(Expr::Name(itself.sym), at);
            let start = self.tree.args.len() as u32;
            self.tree.args.push(Arg { name: None, value: member });
            let object = self.add(Expr::Method { name: init.kept, args: List { start, len: 1 } }, at);
            let place = self.add(Expr::Attribute { object, name: name.sym }, at);
            if sets {
                let given = self.add(Expr::Name(value.sym), at);
                self.close(id, StmtKind::Put { place, value: given });
                self.end_made(made, &[param(itself), param(value)], None, exprs, Some(MethodKind::Object));
            } else {
                self.close(id, StmtKind::Return(Some(place)));
                self.end_made(made, &[param(itself)], None, exprs, Some(MethodKind::Property));
            }
        }
    }
}

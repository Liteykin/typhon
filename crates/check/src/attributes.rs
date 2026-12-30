//! `vars(x)` and `x.__dict__`: the attributes of an object by their names. Python has them in the
//! order in which they were set, which is the order of the statements in `__init__`. What only
//! some objects have comes in between, unless nobody can say where.

use crate::by_name::OBJECT;
use crate::types::Field;
use crate::walk::Checker;
use crate::{Kind, Ty};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{
    Arg, Builtin, ClassKind, Do, Expr, ExprId, Function, Like, MethodKind, Name, Say, Stmt, StmtId, StmtKind, Sym,
};

/// Somebody who only reads the program can't say in which order the attributes are.
struct Unclear;

/// The attributes in the order in which an object gets them.
#[derive(Clone, Default, PartialEq)]
struct Order {
    /// Each with whether every path has set it.
    names: Vec<(Sym, bool)>,
    /// Whether some path has left the function already.
    may_be_over: bool,
    /// Whether other code gets the object, and could set some of them.
    is_out: bool,
}

impl Order {
    fn add(&mut self, name: Sym) -> Result<(), Unclear> {
        let is_sure = !self.may_be_over;
        match self.names.iter().position(|known| known.0 == name) {
            Some(place) if self.names[place].1 => {}
            Some(place) if place + 1 == self.names.len() => self.names[place].1 = is_sure,
            // If it isn't there yet, it comes after the others.
            Some(_) => return Err(Unclear),
            None => self.names.push((name, is_sure)),
        }
        Ok(())
    }

    /// What is there after one of two ways through the code.
    fn or(self, other: Order) -> Result<Order, Unclear> {
        let (mut names, mut rest) = (vec![], &other.names[..]);
        for &(name, is_sure) in &self.names {
            let Some(place) = other.names.iter().position(|known| known.0 == name) else {
                names.push((name, false));
                continue;
            };
            // Both ways have to agree about the order.
            let before = (place + rest.len()).checked_sub(other.names.len()).ok_or(Unclear)?;
            names.extend(rest[..before].iter().map(|&(name, _)| (name, false)));
            names.push((name, is_sure && other.names[place].1));
            rest = &rest[before + 1..];
        }
        names.extend(rest.iter().map(|&(name, _)| (name, false)));
        let may_be_over = self.may_be_over || other.may_be_over;
        Ok(Order { names, may_be_over, is_out: self.is_out || other.is_out })
    }

    fn has(&self, name: Sym) -> bool {
        self.names.iter().any(|known| known.0 == name)
    }
}

/// The attributes of the classes that a value can have, as far as their order is known.
type ByClass = Vec<(u16, Result<Vec<Name>, Unclear>)>;

impl Checker<'_, '_> {
    /// Finds nothing for values without a dictionary. For an `Any`, these are the classes that have
    /// one.
    fn attributes_of(&self, ty: Ty) -> Option<ByClass> {
        if self.out.known.anything(ty) == Some(Sym::ANY) {
            let mut all = self.classes_by_name(ty);
            all.retain(|&class| self.classes_of(Ty::Class(class)).is_some() && self.has_dictionary(class));
            return Some(all.into_iter().map(|class| (class, self.attribute_order(class))).collect());
        }
        if let (Ty::Class(class), true) = (ty, self.is_parsed(ty)) {
            return Some(vec![(class, Ok(vec![]))]);
        }
        let all = self.classes_of(ty)?;
        if !all.iter().all(|&class| self.has_dictionary(class)) {
            return None;
        }
        Some(all.into_iter().map(|class| (class, self.attribute_order(class))).collect())
    }

    /// Puts the attributes of an object into a dictionary.
    pub(crate) fn fill_attributes(&self, ty: Ty) -> Vec<Do> {
        let mut body = vec![];
        // Whoever calls `vars` hears about it if there are none.
        for (class, names) in self.attributes_of(ty).unwrap_or_default() {
            let is_space = |&class: &u16| self.is_namespace(class) || self.is_parsed(Ty::Class(class));
            if let Some(space) = self.bases_of(class).find(is_space) {
                let file = self.source.file_of(self.tree.classes[space as usize].name.at);
                let all = self.function_of_file(file, "_attributes_of");
                body.push(Do::If(self.test_for(ty, class), vec![Do::Return(Say::Call(all, vec![OBJECT]))]));
                continue;
            }
            let known = &self.out.known.classes[class as usize];
            let mut own = vec![];
            let is_ordered = names.is_err();
            for name in names.unwrap_or_else(|_| self.names_of_fields(class)) {
                let text = Say::Text(self.tree.full_name(name).into_owned());
                let put = Do::PutItem(Say::Param(1), text, OBJECT.attribute(name.sym));
                let index = known.fields.iter().position(|field| field.name.sym == name.sym);
                own.push(match index.and_then(|index| known.hidden(index)) {
                    Some(hidden) => Do::If(Say::Not(Box::new(OBJECT.attribute(hidden))), vec![put]),
                    None => put,
                });
            }
            own.push(Do::Return(match known.extras.map(|at| OBJECT.attribute(known.fields[at as usize].name.sym)) {
                Some(extras) if is_ordered => {
                    let args = vec![Say::Param(1), extras, Say::Text(self.names_from_start(class))];
                    Say::Call(self.library_name("_in_order"), args)
                }
                Some(extras) => Say::Call(self.library_name("_with_extras"), vec![Say::Param(1), extras]),
                None => Say::Param(1),
            }));
            body.push(Do::If(self.test_for(ty, class), own));
        }
        if self.out.known.anything(ty) == Some(Sym::ANY) {
            for class in self.classes_by_name(ty).into_iter().filter(|&class| self.lacks_dictionary(class)) {
                let kind = self.tree.symbols.name(self.out.known.classes[class as usize].name.sym);
                let args = vec![Say::Text(kind.into()), Say::Text("__dict__".into()), Say::Text(String::new())];
                let fail = Do::Say(Say::Call(self.library_name("_missing"), args));
                body.push(Do::If(self.test_for(ty, class), vec![fail]));
            }
            body.push(Do::Say(Say::Call(self.library_name("_no_attributes"), vec![OBJECT])));
        }
        body.push(Do::Return(Say::Param(1)));
        body
    }

    /// Whether this is a class of the program with only `__slots__`.
    fn lacks_dictionary(&self, class: u16) -> bool {
        let is_own = !Source::is_library(self.source.file_of(self.tree.classes[class as usize].name.at));
        is_own && self.classes_of(Ty::Class(class)).is_some() && !self.has_dictionary(class)
    }

    /// The attributes that the dictionary of an object can show.
    fn names_of_fields(&self, class: u16) -> Vec<Name> {
        let known = &self.out.known.classes[class as usize];
        let slots: Vec<&str> = self.bases_of(class).flat_map(|class| self.slots(class).unwrap_or_default()).collect();
        let is_filled = |name: Name| {
            Source::is_library(self.source.file_of(name.at)) || slots.contains(&self.tree.symbols.name(name.sym))
        };
        let seen = known.fields.iter().enumerate().filter(|(index, _)| !known.is_hidden(*index));
        seen.map(|(_, field)| field.name).filter(|&name| !is_filled(name)).collect()
    }

    /// The names of the attributes that a data class sets before any other code runs.
    fn names_from_start(&self, class: u16) -> String {
        let known = &self.out.known.classes[class as usize];
        let count = known.shown.filter(|_| known.taken.is_some() && known.init.is_none()).unwrap_or(0);
        let names = known.fields[..count.into()].iter().map(|field| self.tree.full_name(field.name));
        names.collect::<Vec<_>>().join(" ")
    }

    /// Whether this is the dictionary that `vars` gives.
    pub(crate) fn is_attributes(&self, ty: Ty) -> bool {
        let Some(class) = self.out.known.class_number(ty) else { return false };
        let name = self.tree.classes[class as usize].name;
        self.tree.name(name) == "dict" && self.source.is_built_in(self.tree.name_span(name))
    }

    /// Whether the attributes of a class have fixed places in Python, too.
    pub(crate) fn has_slots(&self, class: u16) -> bool {
        self.tree.has_slots(class.into())
    }

    /// All classes that an object with this type can have, if they are ordinary ones. An object of a
    /// class is one of its base, too, so that comes later.
    pub(crate) fn classes_of(&self, ty: Ty) -> Option<Vec<u16>> {
        let known = &self.out.known;
        let mut found = vec![];
        for ty in known.alternatives(ty) {
            let Ty::Class(class) = ty else { return None };
            let kind = known.classes[class as usize].kind;
            if kind == ClassKind::Union {
                return None;
            }
            found.extend(known.family(class));
        }
        let is_plain = |&class: &u16| {
            let code = &self.tree.classes[class as usize];
            let is_library = Source::is_library(self.source.file_of(code.name.at));
            let is_open = !is_library || known.is_exception(class) || self.is_namespace(class);
            code.members == 0 && code.like == Like::Nothing && is_open
        };
        found.iter().all(is_plain).then(|| {
            found.sort_by_key(|&class| std::cmp::Reverse(self.bases_of(class).count()));
            found
        })
    }

    /// Whether this is `SimpleNamespace`, which has its attributes in a dictionary.
    pub(crate) fn is_namespace(&self, class: u16) -> bool {
        let name = self.tree.classes[class as usize].name;
        self.tree.name(name) == "SimpleNamespace" && self.source.is_built_in(self.tree.name_span(name))
    }

    /// The same for a class below it, too.
    pub(crate) fn is_namespace_below(&self, class: u16) -> bool {
        self.bases_of(class).any(|class| self.is_namespace(class))
    }

    /// Reports a class below `SimpleNamespace` with its own `__init__`. Python calls that one
    /// without any arguments for a new object like another.
    pub(crate) fn check_new_space(&mut self, class: u16, what: &str, span: Span) {
        let space = self.bases_of(class).find(|&class| self.is_namespace(class));
        let init = |class: u16| self.out.known.classes[class as usize].init;
        if space.is_some_and(|space| init(space) != init(class)) {
            let what = format!("{what} {}, which has its own `__init__`, is", self.a(Ty::Class(class)));
            self.report(Diagnostic::unsupported(&what, span));
        }
    }

    /// The class, and all below which it is.
    pub(crate) fn bases_of(&self, class: u16) -> impl Iterator<Item = u16> {
        self.out.known.above(class)
    }

    /// The attributes that the objects of exactly this class have.
    fn attribute_order(&self, class: u16) -> Result<Vec<Name>, Unclear> {
        let mut order = Order::default();
        self.init_order(class, class, &mut order)?;
        let known = &self.out.known.classes[class as usize];
        let all = self.names_of_fields(class);
        let others: Vec<Name> = all.iter().copied().filter(|name| !order.has(name.sym)).collect();
        // A class also has a value for one of these, and nobody can say whether an object has its own.
        let has_value = |field: &Field| field.default.is_some();
        let is_shared = |name: &Name| known.fields.iter().any(|field| field.name.sym == name.sym && has_value(field));
        let moves =
            |&(name, is_sure): &(Sym, bool)| (!is_sure || self.is_deleted_somewhere(name)) && self.is_set_outside(name);
        let has_lacks = !others.is_empty() || order.names.iter().any(|known| !known.1);
        // Other code could give an object any name before it has all of these.
        let can_mix = known.extras.is_some() && !(order.names.is_empty() && others.is_empty());
        if others.len() > 1
            || others.iter().any(is_shared)
            || order.names.iter().any(moves)
            || order.is_out && (has_lacks || can_mix)
            || can_mix && !others.is_empty()
        {
            return Err(Unclear);
        }
        let name = |&(sym, _): &(Sym, bool)| all.iter().copied().find(|name| name.sym == sym);
        // Whatever only another method sets comes last.
        Ok(order.names.iter().filter_map(name).chain(others).collect())
    }

    /// Whether anything but an `__init__` sets an attribute with this name.
    fn is_set_outside(&self, name: Sym) -> bool {
        let tree = self.tree;
        let inits = tree.functions.iter().filter(|code| [Sym::DUNDER_INIT, Sym::POST_INIT].contains(&code.name.sym));
        let inits: Vec<_> = inits.map(|code| code.body).collect();
        (0..).zip(&tree.stmts).any(|(at, stmt)| {
            let (StmtKind::Put { place, .. }
            | StmtKind::PutSame { place, .. }
            | StmtKind::PutTyped { place, value: Some(_), .. }) = stmt.kind
            else {
                return false;
            };
            matches!(tree[place], Expr::Attribute { name: other, .. } if other == name)
                && !inits.iter().any(|body| (body.0.0..body.1.0).contains(&at))
        })
    }

    /// Whether other code gets the object that is called `own` in a function.
    fn gives_away(&self, code: &Function, own: Sym) -> bool {
        let exprs = &self.tree.exprs[code.exprs.0 as usize..code.exprs.1 as usize];
        let calls = |stmt: &Stmt| if let StmtKind::Expr(call) = stmt.kind { Some(call) } else { None };
        let calls: Vec<ExprId> =
            self.tree.stmts[code.body.0.0 as usize..code.body.1.0 as usize].iter().filter_map(calls).collect();
        (code.exprs.0..).zip(exprs).filter(|(_, expr)| matches!(expr, Expr::Name(sym) if *sym == own)).any(|(at, _)| {
            let is_read =
                |expr: &Expr| matches!(*expr, Expr::Attribute { object, .. } if object.index() == at as usize);
            let is_called = |&call: &ExprId| match self.tree[call] {
                Expr::Method { args, .. } => self.tree.args[args.start as usize].value.index() == at as usize,
                _ => false,
            };
            !exprs.iter().any(is_read) && !calls.iter().any(is_called)
        })
    }

    /// Adds what the `__init__` of a class sets for an object of the class `of`.
    fn init_order(&self, class: u16, of: u16, order: &mut Order) -> Result<(), Unclear> {
        let known = &self.out.known.classes[class as usize];
        if Source::is_library(self.source.file_of(known.name.at)) {
            return Ok(());
        }
        if let Some(init) = known.init {
            return self.body_order(init, of, order);
        }
        if let Some(shown) = known.shown.filter(|_| known.taken.is_some()) {
            for field in &known.fields[..shown as usize] {
                order.add(field.name.sym)?;
            }
            if let Some(post) = known.method(Sym::POST_INIT) {
                self.body_order(post, of, order)?;
            }
            return Ok(());
        }
        known.base.map_or(Ok(()), |base| self.init_order(base, of, order))
    }

    fn body_order(&self, function: u32, of: u16, order: &mut Order) -> Result<(), Unclear> {
        let code = &self.tree.functions[function as usize];
        let own = self.tree.params(code).first().map(|param| param.name.sym).ok_or(Unclear)?;
        order.is_out |= self.gives_away(code, own);
        let is_over = order.may_be_over;
        self.block_order(code.body, (own, code.class, of), order)?;
        order.may_be_over = is_over;
        Ok(())
    }

    /// `own` is the name of the object, the class of the function, and that of the object.
    fn block_order(
        &self,
        block: (StmtId, StmtId),
        own: (Sym, Option<u32>, u16),
        order: &mut Order,
    ) -> Result<(), Unclear> {
        let tree = self.tree;
        for at in tree.block(block.0, block.1) {
            let inside = (StmtId(at.0 + 1), tree[at].end);
            match tree[at].kind {
                StmtKind::Put { place, .. }
                | StmtKind::PutSame { place, .. }
                | StmtKind::PutTyped { place, value: Some(_), .. } => {
                    let Expr::Attribute { object, name } = tree[place] else { continue };
                    if !matches!(tree[object], Expr::Name(sym) if sym == own.0) {
                        continue;
                    }
                    match tree.setter(name).and_then(|setter| self.out.known.classes[own.2 as usize].method(setter)) {
                        Some(setter) => self.body_order(setter, own.2, order)?,
                        None => order.add(name)?,
                    }
                }
                StmtKind::Expr(call) => self.call_order(call, own, order)?,
                StmtKind::If { other, .. } => {
                    let mut second = order.clone();
                    self.block_order((inside.0, other), own, order)?;
                    self.block_order((other, inside.1), own, &mut second)?;
                    *order = std::mem::take(order).or(second)?;
                }
                StmtKind::While { .. } | StmtKind::For { .. } => {
                    // The second round finds what depends on the first one.
                    for _ in 0..2 {
                        let before = order.clone();
                        self.block_order(inside, own, order)?;
                        *order = std::mem::take(order).or(before)?;
                    }
                }
                StmtKind::Try { handlers, other, last } => {
                    let before = order.clone();
                    self.block_order((inside.0, handlers), own, order)?;
                    // An exception can come before any of these.
                    let failed = order.clone().or(before)?;
                    self.block_order((other, last), own, order)?;
                    for handler in tree.block(handlers, other) {
                        let mut second = failed.clone();
                        self.block_order((StmtId(handler.0 + 1), tree[handler].end), own, &mut second)?;
                        *order = std::mem::take(order).or(second)?;
                    }
                    self.block_order((last, inside.1), own, order)?;
                }
                StmtKind::Return(_) => order.may_be_over = true,
                StmtKind::Together { .. } => self.block_order(inside, own, order)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// `self.set_up()` and `super().__init__()` can set some, too.
    fn call_order(&self, call: ExprId, own: (Sym, Option<u32>, u16), order: &mut Order) -> Result<(), Unclear> {
        let Expr::Method { name, args } = self.tree[call] else { return Ok(()) };
        let first = self.tree.args[args.start as usize].value;
        let object = self.tree[first];
        let known = &self.out.known;
        if matches!(object, Expr::Name(sym) if sym == own.0) {
            let method = known.classes[own.2 as usize].method(name);
            let method = method.filter(|&method| self.tree.functions[method as usize].kind == MethodKind::Object);
            let before = order.names.len();
            // What a method sets belongs to the object only if nothing stops it before.
            return match method.filter(|&method| !self.calls_itself(method)) {
                Some(method) => self.body_order(method, own.2, order),
                None if order.names.len() == before => Ok(()),
                None => Err(Unclear),
            };
        }
        if let (Sym::DUNDER_INIT, Ty::Type(base)) = (name, self.out.types[first.index()]) {
            return self.init_order(base, own.2, order);
        }
        let is_super = matches!(object, Expr::Call { callee, .. } if callee == Sym::of(Builtin::Super));
        let base = own.1.and_then(|class| known.classes[class as usize].base).filter(|_| is_super);
        let Some(base) = base else { return Ok(()) };
        if name == Sym::DUNDER_INIT {
            return self.init_order(base, own.2, order);
        }
        known.classes[base as usize].method(name).map_or(Ok(()), |method| self.body_order(method, own.2, order))
    }

    /// Whether a method calls one with its own name, which could go on forever here.
    fn calls_itself(&self, method: u32) -> bool {
        let code = &self.tree.functions[method as usize];
        let calls = (code.body.0.0..code.body.1.0).filter_map(|at| match self.tree[StmtId(at)].kind {
            StmtKind::Expr(call) => Some(self.tree[call]),
            _ => None,
        });
        let mut names = calls.filter_map(|call| if let Expr::Method { name, .. } = call { Some(name) } else { None });
        names.any(|name| name == code.name.sym)
    }

    fn has_names_method(&self, class: u16) -> bool {
        self.out.known.classes[class as usize].method(Sym::OWN_DIR).is_some()
    }

    /// Says what is wrong with the object that `vars` or `dir` got.
    pub(crate) fn check_vars(&mut self, id: ExprId, function: u32, args: &[Arg]) -> Option<Ty> {
        let name = self.tree.functions[function as usize].name;
        let text = self.tree.name(name);
        if !["_vars", "_own_dict", "_dir", "_dir_of_class"].contains(&text)
            || !self.source.is_built_in(self.tree.name_span(name))
        {
            return None;
        }
        let value = args.first()?.value;
        let ty = self.value(value);
        if text == "_dir" && self.classes_by_name(ty).into_iter().any(|class| self.has_names_method(class)) {
            if self.classes_by_name(ty).into_iter().all(|class| self.has_names_method(class)) {
                return self.becomes_library_call(id, "_dir_by_class", Source::VALUES);
            }
            let what = format!("`dir` for {}, where only some of the classes have a `__dir__`, is", self.a(ty));
            self.report(Diagnostic::unsupported(&what, self.tree.span(value)));
            return Some(Ty::Unknown);
        }
        let space = match ty {
            Ty::Class(class) if !text.starts_with("_dir") => {
                self.bases_of(class).find(|&class| self.is_namespace(class))
            }
            _ => None,
        };
        if let Some(space) = space {
            let file = self.source.file_of(self.tree.classes[space as usize].name.at);
            return self.becomes_library_call(id, "_attributes_of", file);
        }
        if text.starts_with("_dir") {
            if ty != Ty::Unknown && self.listed_names(ty).is_none() {
                let what = format!("`dir` for {} is", self.a(ty));
                let problem = Diagnostic::unsupported(&what, self.tree.span(value));
                self.report(problem);
                return Some(Ty::Unknown);
            } else if text == "_dir" && matches!(ty, Ty::Type(_) | Ty::ClassOf(_)) {
                return self.becomes_library_call(id, "_dir_of_class", Source::VALUES);
            }
            return None;
        }
        if self.is_asked_first(id, ty, "__dict__") {
            return Some(Ty::Unknown);
        }
        if text == "_own_dict" && self.is_parsed(ty) {
            // Nothing can tell which arguments there are, so this looks into all of them.
            return self.becomes_library_call(id, "_vars", Source::VALUES);
        }
        // Whoever only looks for one of them needs no order, and finds out about each object.
        let is_part = text == "_own_dict";
        if ty == Ty::Unknown || is_part && (self.classes_of(ty).is_some() || self.out.known.anything(ty).is_some()) {
            return None;
        }
        if let Some(all) = self.attributes_of(ty) {
            let unclear = all.into_iter().filter(|(_, names)| names.is_err()).map(|(class, _)| class);
            unclear.collect::<Vec<_>>().into_iter().for_each(|class| self.note_ordered(class));
            if self.out.known.anything(ty) != Some(Sym::ANY) {
                return None;
            }
            let is_attribute = self.source.snippet(self.tree.span(id)).ends_with("__dict__");
            let name = if is_attribute { "_dict_of_any" } else { "_vars_of_any" };
            return self.becomes_library_call(id, name, Source::VALUES);
        }
        let span = self.tree.span(value);
        let has_none = match ty {
            Ty::Class(class) => !self.has_dictionary(class),
            _ => !matches!(ty, Ty::Union(_) | Ty::Type(_) | Ty::ClassOf(_) | Ty::Maybe(_)),
        };
        if has_none || self.out.known.kind(ty) == Some(Kind::Tuple) {
            let title = format!("{} has no attributes that it keeps in a dictionary", self.a(ty));
            self.report(Diagnostic::new("E0203", title, span, ""));
            return Some(Ty::Unknown);
        }
        let what = format!("the dictionary with the attributes of {} is", self.a(ty));
        let problem = Diagnostic::unsupported(&what, span);
        self.report(problem.help("it works for objects of the classes in the program"));
        Some(Ty::Unknown)
    }
}

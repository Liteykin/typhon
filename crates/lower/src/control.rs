//! Statements: branches, loops, and what comes after them.

use crate::build::{Builder, High, Join, LoopScope, Mutations, NOTHING, UNSET, What};
use crate::closures::Home;
use crate::generators::Consumer;
use crate::lists::Source;
use crate::managers::Way;
use crate::shapes::Effects;
use std::ops::Range;
use typhon_base::Span;
use typhon_check::{Place, Ty, Use};
use typhon_ir::*;
use typhon_syntax::{CompareOp, Expr, ExprId, Name, Pause, Stmt, StmtId, StmtKind, Sym};

/// What decides if a loop goes around again.
enum Repeat {
    Always,
    While(ExprId),
    /// Only the first part of an `and` is tested at the end. The others are tested at the
    /// start of a round, where the code after them can use what they computed.
    WhileAll(typhon_syntax::List),
    /// Counts from a parameter of the loop by `step`. With `left`, a second parameter
    /// holds how many rounds are left. Otherwise the next number is compared with `high`.
    Count {
        target: Name,
        high: Val,
        step: Val,
        order: Order,
        left: bool,
    },
    /// Goes over anything else. The parameter of the loop is the number of the round.
    Items {
        target: Name,
        source: Source,
        high: High,
        step: Val,
    },
}

impl<'c, 'a> Builder<'_, 'c, 'a> {
    /// All statements of a function.
    pub fn body(&mut self, function: u32) {
        let tree = self.program.tree;
        let (first, end) = match tree.functions.get(function as usize) {
            Some(function) => function.body,
            None => (StmtId(0), StmtId(tree.stmts.len() as u32)),
        };
        match tree.at_exit.filter(|_| function == self.program.module()) {
            Some(last) => self.try_statement(first, [last, last, last, end]),
            None => self.statements(first, end),
        }
        if self.reachable && self.is_measured() {
            self.keep_variables();
        }
        if self.reachable {
            self.keep_all_open();
        }
    }

    pub fn statements(&mut self, first: StmtId, end: StmtId) {
        let tree = self.program.tree;
        let mut at = first;
        while at < end && self.reachable {
            if self.is_module && at.0 >= tree.prelude.stmts {
                self.imported.get_or_insert(self.f.ops.len());
            }
            at = if self.is_managed(at) {
                self.at(tree.stmt_span(at), |b| b.managed(at))
            } else {
                self.at(tree.stmt_span(at), |b| b.statement(at));
                tree[at].end
            };
        }
    }

    /// The type that a variable of the current function was declared with, or got from its
    /// first value.
    pub fn variable_type(&self, name: Name) -> Type {
        self.program.machine(self.type_of_variable(name))
    }

    pub fn type_of_variable(&self, name: Name) -> Option<Ty> {
        let checked = self.program.checked;
        let variable = match self.locals.resolve(&checked.scope, name.sym) {
            Use::Local(number) => &self.own_variables()[number as usize],
            Use::Global(number) => &checked.module[number as usize],
            _ => unreachable!("only variables can be set"),
        };
        variable.ty
    }

    /// Whether nothing but `None` is ever in a variable.
    pub fn has_only_none(&self, name: Name) -> bool {
        let found = self.locals.resolve(&self.program.checked.scope, name.sym);
        matches!(found, Use::Local(_) | Use::Global(_)) && self.type_of_variable(name) == Some(Ty::None)
    }

    pub fn write_variable(&mut self, name: Name, value: Val) {
        // `items = list(items)`: from here on it is a variable like any other.
        self.scope.sources.retain(|source| source.0 != name.sym);
        // Whoever reads one that has nothing but `None` doesn't look at what is there.
        let value = if self.has_only_none(name) { self.int(0) } else { self.fit(value, self.variable_type(name)) };
        let value = self.with_name_set(name, value);
        self.keep_in_variable(name, value);
        self.empty_others(name);
    }

    /// The value as its variable has it, which can be together with whether it is set.
    pub fn with_name_set(&mut self, name: Name, value: Val) -> Val {
        self.loose(name.sym).map_or(value, |ty| self.with_flag(ty, true, value))
    }

    /// Puts a value that has the right form into a variable.
    pub fn keep_in_variable(&mut self, name: Name, value: Val) {
        match self.home(name.sym) {
            Home::Slot(slot) => {
                self.keep_open(self.vars[slot as usize]);
                self.set(slot, value);
            }
            Home::Cell { slot, class, .. } => self.write_cell(slot, class, value),
            Home::Module(global) => {
                let ty = self.program.whole.globals[global as usize];
                let old = self.holds_objects(ty).then(|| self.emit(Op::Load(global), ty));
                self.emit(Op::Store(global, value), Type::Nothing);
                if let Some(old) = old {
                    let old = self.release(old);
                    self.let_go_of(&[old]);
                }
            }
        }
    }

    pub fn read(&mut self, name: Name) -> Val {
        let value = self.read_as_kept(name);
        if self.loose(name.sym).is_none() {
            return value;
        }
        let is_set = self.field(value, 0);
        self.has_to_be_set(name, is_set);
        self.field(value, 1)
    }

    /// Fails like Python if a variable of this function isn't set at this point.
    pub fn has_to_be_set(&mut self, name: Name, is_set: Val) {
        let tree = self.program.tree;
        let text = tree.name(name);
        let (failure, text) = match self.locals.resolve(&self.program.checked.scope, name.sym) {
            Use::Global(_) => (Failure::NotSet, format!("name '{text}' is not defined")),
            _ => {
                let text = format!("cannot access local variable '{text}' where it is not associated with a value");
                (Failure::NotSetHere, text)
            }
        };
        self.at(tree.name_span(name), |b| {
            let text = b.text(text);
            b.emit(Op::Check(is_set, failure, Some(text)), Type::Nothing);
        });
    }

    /// The type of a variable of this code that might not be set where it is needed, together
    /// with whether it is. One in a cell has that in the cell.
    pub fn loose(&self, name: Sym) -> Option<Type> {
        let checked = self.program.checked;
        let variable = match self.locals.resolve(&checked.scope, name) {
            Use::Local(number) => &self.own_variables()[number as usize],
            Use::Global(number) => &checked.module[number as usize],
            _ => return None,
        };
        variable.loose.filter(|_| variable.cell.is_none()).map(|ty| self.program.machine(Some(ty)))
    }

    pub fn with_flag(&mut self, ty: Type, is_set: bool, value: Val) -> Val {
        let is_set = self.constant(crate::Constant::Bool(is_set));
        match ty {
            Type::Value(shape) => self.group(shape, &[is_set, value]),
            _ => self.list_of(ty, &[is_set, value]),
        }
    }

    /// What a variable is before it is set, or once it is gone. `None` if nobody asks for it then.
    pub fn without_value(&mut self, name: Name) -> Option<Val> {
        let ty = self.loose(name.sym)?;
        let nothing = self.zero(self.variable_type(name));
        Some(self.with_flag(ty, false, nothing))
    }

    /// `del name`
    fn delete_variable(&mut self, name: Name) {
        self.read(name);
        match self.home(name.sym) {
            Home::Cell { slot, class, .. } => self.empty_cell(slot, class),
            _ => {
                let nothing = self.without_value(name).expect("the checker knows that it can be gone");
                self.keep_in_variable(name, nothing);
            }
        }
    }

    /// What a variable has. If it might not be set, that says whether it is.
    fn read_as_kept(&mut self, name: Name) -> Val {
        let slot = match self.locals.resolve(&self.program.checked.scope, name.sym) {
            Use::Local(_) => match self.home(name.sym) {
                Home::Cell { slot, class, is_own } => return self.read_cell(name.sym, slot, class, is_own),
                Home::Slot(slot) | Home::Module(slot) => slot,
            },
            Use::Function(function) => {
                let class = self.program.tree.functions[function as usize].object.expect("it is a value");
                return self.function_object(class as u16, &[]);
            }
            Use::Global(number) => {
                if let Some(value) = self.constant_of(number) {
                    return if self.is_measured() { self.hide(value) } else { value };
                }
                if self.program.checked.module[number as usize].shared {
                    if let Some(value) = self.recall(NOTHING, What::Global(number)) {
                        return value;
                    }
                    let value = self.emit(Op::Load(number), self.program.whole.globals[number as usize]);
                    if self.program.fixed[number as usize] {
                        self.remember(NOTHING, What::Global(number), value);
                    }
                    return value;
                }
                number
            }
            Use::Class(class) => return self.int(self.program.shape_of_class(class).0.into()),
            _ => unreachable!("the checker rejects functions used as values"),
        };
        let value = self.vars[slot as usize];
        assert!(value != UNSET, "`{}` has no value, but the checker said it does", self.program.tree.name(name));
        value
    }

    /// The variables that a stretch of code sets, except those in memory.
    pub fn set_in(&mut self, first: StmtId, end: StmtId) -> Vec<u32> {
        let program = self.program;
        let sets = program.own_statements(first, end).filter_map(|id| program.tree[id].kind.sets());
        let names: Vec<Name> = sets.map(|(name, _)| name).collect();
        let mut slots = self.slots_of(&names);
        if let Some(consumer) = self.consumer_in(&program.tree.stmts[first.0 as usize..end.0 as usize]) {
            slots.extend(&consumer.slots);
        }
        self.distinct(slots.into_iter())
    }

    /// Where these variables are, and all that change together with them.
    fn slots_of(&self, names: &[Name]) -> Vec<u32> {
        let others = names.iter().flat_map(|&name| self.namesakes(name));
        names.iter().copied().chain(others).filter_map(|name| self.slot(name)).collect()
    }

    /// The loop whose code runs in these statements, if they have a `yield`.
    fn consumer_in(&self, stmts: &[Stmt]) -> Option<&Consumer> {
        let turn = self.turns.last()?;
        stmts.iter().any(|stmt| matches!(stmt.kind, StmtKind::Yield(_))).then_some(&turn.consumer)
    }

    /// What a loop may change in objects, by its expressions and statements. `target` is the
    /// variable that it goes over them with.
    pub fn changes_in(&mut self, exprs: Range<usize>, stmts: Range<u32>, target: Option<Sym>) -> Mutations {
        let Effects { changes, named, .. } = self.program.effects_in(exprs.clone(), stmts.clone());
        let mut found = Mutations { any: changes, own: vec![] };
        if self.program.ends {
            found.any.add_all(&self.program.objects.asked.changes);
        }
        let stops = |expr: &Expr| matches!(expr, Expr::Pause { .. });
        if self.going.is_some() && self.program.tree.exprs[exprs.clone()].iter().any(stops) {
            return self.anything();
        }
        if let Some(consumer) = self.consumer_in(&self.program.tree.stmts[stmts.start as usize..stmts.end as usize]) {
            found.add(&consumer.changes);
        }
        if named.is_empty() {
            return found;
        }
        let set = self.set_in(StmtId(stmts.start), StmtId(stmts.end));
        for (name, number) in named {
            let is_target = |e: &Expr| matches!(e, Expr::Each { target, .. } if target.sym == name);
            let is_set = target == Some(name) || self.program.tree.exprs[exprs.clone()].iter().any(is_target);
            let slot = match self.locals.resolve(&self.program.checked.scope, name) {
                Use::Local(_) | Use::Global(_) => self.slot(Name { sym: name, at: 0 }),
                _ => None,
            };
            let value = slot.filter(|slot| !is_set && !set.contains(slot)).map(|slot| self.vars[slot as usize]);
            match value.filter(|&v| v != UNSET && self.is_new(v)) {
                Some(list) => found.own.push((list, number)),
                None => found.any.insert(number),
            }
        }
        found
    }

    fn statement(&mut self, id: StmtId) {
        let tree = self.program.tree;
        let stmt = tree[id];
        let (body, end) = (StmtId(id.0 + 1), stmt.end);
        match stmt.kind {
            StmtKind::Assign { value, .. } | StmtKind::Put { value, .. } => {
                let value = self.value(value);
                // The further targets of `a = b.c = value` get the same value.
                let mut at = id;
                while let Some(stmt) = tree.stmts.get(at.0 as usize) {
                    match stmt.kind {
                        StmtKind::Assign { target, .. } if at == id => self.write_variable(target, value),
                        StmtKind::Put { place, .. } if at == id => self.put(place, value),
                        StmtKind::AssignSame { target, .. } => self.write_variable(target, value),
                        StmtKind::PutSame { place, .. } => self.put(place, value),
                        _ => break,
                    }
                    at = StmtId(at.0 + 1);
                }
            }
            StmtKind::Together { value } => {
                let whole =
                    value.filter(|&value| self.is_apart(value).is_none()).map(|value| (value, Some(self.value(value))));
                self.wholes.extend(whole);
                let before = self.apart.len();
                let is_part = |id: &StmtId| !matches!(tree[*id].kind, StmtKind::Def(_));
                let parts: Vec<StmtId> = tree.block(body, end).filter(is_part).collect();
                let value_of = |id: StmtId| match tree[id].kind {
                    StmtKind::Assign { value, .. } | StmtKind::Put { value, .. } => value,
                    _ => unreachable!("only targets are inside"),
                };
                let span = |id: Option<&StmtId>| id.map_or(tree.stmt_span(body), |&id| tree.stmt_span(id));
                let targets = Span::new(span(parts.first()).lo, span(parts.last()).hi);
                let outer = std::mem::replace(&mut self.targets, value.map(|value| (value, targets)));
                let values: Vec<Val> = parts.iter().map(|&id| self.side(value_of(id))).collect();
                self.targets = outer;
                self.wholes.truncate(self.wholes.len() - whole.is_some() as usize);
                self.apart.truncate(before);
                for (id, value) in parts.into_iter().zip(values) {
                    match tree[id].kind {
                        StmtKind::Assign { target, .. } => self.write_variable(target, value),
                        StmtKind::Put { place, .. } => self.put(place, value),
                        _ => unreachable!("see above"),
                    }
                }
            }
            StmtKind::PutTyped { place, value, .. } => {
                if let Some(value) = value {
                    let value = self.value(value);
                    self.put(place, value);
                }
            }
            StmtKind::Change { place, op, value } => self.change(place, op, value),
            // The default of something in the library that nobody uses has no type.
            StmtKind::Declare { value: Some(value), .. } if self.program.checked.ty(value) == Ty::Unknown => {}
            StmtKind::Declare { target, value: Some(value), .. } => {
                let value = self.value(value);
                self.write_variable(target, value);
            }
            StmtKind::Update { target, op, value } => {
                let left = self.read(target);
                if self.is_shared(target.sym) {
                    self.not_none(left, Failure::NoneAgain, "");
                }
                let left = match self.program.checked.updated.get(&value) {
                    Some(&now) => {
                        if let Some(declared) = self.outer(target.sym) {
                            self.still_has(left, declared, now);
                        }
                        self.fit(left, self.program.machine(Some(now)))
                    }
                    None => left,
                };
                // The checker made sure that it isn't `None`.
                let left = match self.is_maybe(self.f.ty(left)) {
                    Some(sure) => self.fit(left, sure),
                    None => left,
                };
                // A local variable can have what a module variable has, and only one of them changes.
                if let Home::Module(global) = self.home(target.sym)
                    && self.f.op(left) == Op::Load(global)
                    && self.is_text(left)
                {
                    let (new, is_empty) = self.grow(left, value, op);
                    if is_empty {
                        self.emit(Op::Store(global, new), Type::Nothing);
                    } else {
                        self.write_variable(target, new);
                    }
                    return;
                }
                if self.program.checked.helpers.contains_key(&Place::Changed(value)) {
                    let right = self.side(value);
                    let new = self.helped(Place::Changed(value), &[left, right]).expect("there is one");
                    return self.write_variable(target, new);
                }
                if let Some(special) = self.program.checked.special(Place::Changed(value)) {
                    let right = self.value(value);
                    // Neither of them can be `None` here.
                    let sides = [Ty::Unknown, Ty::Unknown];
                    let new = self.operate(special, left, right, sides);
                    return self.write_variable(target, new);
                }
                if self.changes_itself(left) {
                    self.change_object(op, left, value);
                    if self.may_replace(target.sym, value) {
                        self.write_variable(target, left);
                    }
                    return;
                }
                let (wanted, found) = (self.variable_type(target), self.f.ty(left));
                // A variable for several types gets one with the type of the value.
                let is_wider = found.is_ref() && self.choices(wanted).is_some() && !self.is_union(left);
                let result = self.operator(op, left, value, if is_wider { found } else { wanted });
                let result = if is_wider { self.fit(result, wanted) } else { result };
                self.write_variable(target, result);
            }
            StmtKind::Named { .. } => {}
            StmtKind::If { test, other } => self.if_else(test, (body, other), (other, end)),
            StmtKind::While { from, test, other } => {
                let repeat = match (tree.literal_truth(test), tree[test]) {
                    (Some(true), _) => Repeat::Always,
                    (_, Expr::And(items)) if !self.all_simple(test) => Repeat::WhileAll(items),
                    _ => Repeat::While(test),
                };
                // The test is a part of every round, also of one without expressions such as `pass`.
                let exprs = self.program.tree.expressions(from as usize, body, other);
                let exprs = exprs.start..exprs.end.max(test.index() + 1);
                let changes = self.changes_in(exprs, body.0..other.0, None);
                self.looping(repeat, &[], &changes, (body, other, end));
            }
            StmtKind::For { items, .. } if self.own_object().is_some() && self.program.passes_all_on(id) => {
                self.stop_for(items, Pause::From, items);
            }
            StmtKind::For { target, items, other } => self.for_loop(target, items, (body, other, end)),
            StmtKind::Return(value) => self.return_(value),
            StmtKind::Yield(value) => {
                let value = self.value(value);
                self.give(value);
            }
            StmtKind::Assert { test, message } => {
                let plain = message.and_then(|m| match tree[m] {
                    Expr::Str(text) => Some(self.text(tree.texts[text as usize].to_string())),
                    _ => None,
                });
                let computed = message.filter(|_| plain.is_none());
                // `assert a and b` is the same as one after the other, and tells more.
                let parts = match tree[test] {
                    Expr::And(items) => &tree.items[items.range()],
                    _ => &[test],
                };
                let check = |b: &mut Self, holds| {
                    b.at(tree.span(test), |b| match computed {
                        Some(message) => b.explain(holds, message),
                        None => _ = b.emit(Op::Check(holds, Failure::Assertion, plain), Type::Nothing),
                    });
                };
                for &part in parts {
                    if let Expr::Chain(links) = tree[part] {
                        let links = &tree.links[links.range()];
                        let mut left = self.side(links[0].1);
                        let mut before = links[0].1;
                        for &(op, id) in &links[1..] {
                            let right = self.side(id);
                            let holds = self.at(tree.span(part), |b| b.compare_sides(op, (left, before), (right, id)));
                            before = id;
                            check(self, holds);
                            left = right;
                        }
                    } else {
                        let holds = self.truth(part);
                        check(self, holds);
                    }
                }
                if tree.literal_truth(test) == Some(false) {
                    self.end(End::Never);
                }
            }
            StmtKind::Expr(value) => {
                let outer = self.unused.replace(tree.span(value));
                match tree[value] {
                    Expr::Method { args, .. } if tree.set_names.contains(&value) => self.name_value(value, args),
                    _ => self.effect(value),
                }
                self.unused = outer;
                if self.program.checked.endless.contains(&value) {
                    self.end(End::Never);
                }
            }
            StmtKind::Break => self.leave_loop(true),
            StmtKind::Continue => self.leave_loop(false),
            StmtKind::AssignSame { .. } | StmtKind::PutSame { .. } | StmtKind::Declare { .. } => {}
            StmtKind::Class(_) => {
                // What its objects share gets its value here.
                let mut at = body;
                while at < end {
                    if let StmtKind::Assign { .. } | StmtKind::Declare { .. } | StmtKind::Def(_) = tree[at].kind {
                        self.statement(at);
                    }
                    at = tree[at].end;
                }
            }
            // The statement after it makes the object.
            StmtKind::Def(function) if tree.functions[function as usize].inner.is_some() => {}
            StmtKind::Def(function) => {
                // The defaults of its parameters.
                let first = tree.functions[function as usize].body.0;
                tree.block(body, first).for_each(|at| self.statement(at));
            }
            StmtKind::Pass => {}
            StmtKind::Try { handlers, other, last } => self.try_statement(body, [handlers, other, last, end]),
            StmtKind::Except { .. } => unreachable!("its `try` does this"),
            // What this function catches itself is part of what it does.
            StmtKind::Raise { value, cause } if self.is_caught_here(value) => self.raise(value, cause),
            StmtKind::Raise { value, cause } => self.rarely(|b| b.raise(value, cause)),
            StmtKind::Leave { left, .. } => self.effect(left),
            StmtKind::Global(_) | StmtKind::Nonlocal(_) => {}
            StmtKind::Forget(name) => self.delete_variable(name),
            StmtKind::Delete(place) => self.at(tree.span(place), |b| b.delete_place(place)),
        }
    }

    /// `del object[index]` or `del object.name`
    fn delete_place(&mut self, place: ExprId) {
        let tree = self.program.tree;
        let (object, index) = match tree[place] {
            Expr::Item { object, index } => (object, index),
            Expr::Attribute { object, name } => return self.delete_attribute(place, object, name),
            _ => unreachable!("the parser only allows attributes and items"),
        };
        if self.program.checked.helpers.contains_key(&Place::Stored(place)) {
            let values = [self.side(object), self.side(index)];
            self.helped(Place::Stored(place), &values);
            return;
        }
        let list = self.sure(object, Failure::NoneItems, "'NoneType' object doesn't support item deletion");
        let checked = self.program.checked;
        if matches!(checked.ty(object), Ty::List(_)) && checked.is_slice(tree, index) {
            let bounds = self.bounds(index);
            return self.replace(list, None, bounds);
        }
        let (at, index) = (index, self.side(index));
        if let Ty::Class(class) = self.program.checked.ty(object) {
            let method = self.program.checked.item_method(at, Sym::DELETE_ITEM);
            self.dispatch(class, method, list, &[Some(index)]);
            return;
        }
        let delete = |b: &mut Self, list: Val| match b.is_map(list) {
            true => b.delete_key(list, index, Some(at)),
            false => b.delete(list, index),
        };
        if !self.is_union(list) {
            self.stays_whole(self.program.checked.ty(object), at);
            return delete(self, list);
        }
        self.by_type(list, self.program.checked.ty(object), &mut |b, found| {
            let (list, ty) = found.expect("the checker made sure of it");
            b.stays_whole(ty, at);
            delete(b, list);
            None
        });
    }

    /// `break` and `continue`
    pub fn leave_loop(&mut self, is_break: bool) {
        let mark = self.mark();
        let inner = self.loops.last().expect("the parser only allows this in a loop");
        let (left, way) = if is_break { (inner.tries, Way::Break) } else { (inner.inner_tries, Way::Continue) };
        if !self.is_left_later(left, way, None) {
            self.leave_tries(left);
            let mut inner = self.loops.pop().expect("it is still there");
            self.jump_to(if is_break { &mut inner.breaks } else { &mut inner.continues });
            self.loops.push(inner);
        }
        self.go_back(mark);
    }

    /// `return`, once its value is known.
    pub fn leave_function(&mut self, value: Option<Val>) {
        let mark = self.mark();
        let left = self.scope.tries;
        if self.is_left_later(left, Way::Return, value) {
            // Something else comes first.
        } else if self.scope.ends.is_some() {
            self.leave_tries(left);
            self.end_generator();
        } else {
            self.leave_tries(left);
            if self.reachable {
                self.keep_all_open();
                match &mut self.scope.returns {
                    Some(returns) => {
                        returns.push((self.block, value));
                        self.reachable = false;
                    }
                    None => self.end(End::Return(value)),
                }
            }
        }
        self.go_back(mark);
    }

    fn return_(&mut self, value: Option<ExprId>) {
        if let Some(value) = value.filter(|value| self.program.checked.endless.contains(value)) {
            self.effect(value);
            return self.end(End::Never);
        }
        let function = self.scope.function;
        if let Some(going) = self.own_object() {
            return self.return_from(going, value);
        }
        if self.scope.ends.is_some() {
            return match value.filter(|&value| !matches!(self.program.tree[value], Expr::NoneValue)) {
                Some(items) => self.give_all(items),
                None => self.leave_function(None),
            };
        }
        let mut value = value.and_then(|v| match self.program.tree[v] {
            Expr::Name(Sym::NOT_IMPLEMENTED) => None,
            Expr::Method { name, args }
                if name.is_operator() && self.program.checked.declines.contains_key(&function) =>
            {
                let (object, args) =
                    self.program.tree.args[args.range()].split_first().expect("the object comes first");
                self.at(self.program.tree.span(v), |b| b.own_method(v, object.value, name, args))
            }
            _ => self.value_or_nothing(v),
        });
        if let Some(ty) = self.program.whole.signatures[function as usize].returns {
            value = match (self.made(function), value) {
                (Some(made), _) => Some(made),
                (None, Some(value)) => Some(self.fit(value, ty)),
                (None, None) => Some(self.zero(ty)),
            };
        }
        self.leave_function(value);
    }

    fn if_else(&mut self, test: ExprId, then: (StmtId, StmtId), other: (StmtId, StmtId)) {
        for (is_sure, holds, (first, end)) in [
            (self.program.checked.never.contains(&test), false, other),
            (self.program.checked.certain.contains(&test), true, then),
        ] {
            if is_sure {
                self.known_test(test, holds);
                return self.statements(first, end);
            }
        }
        if self.program.checked.asks_for_rest.contains(&test) {
            let holds = self.truth(test);
            self.check(holds, Failure::OtherLiteral);
            return self.statements(then.0, then.1);
        }
        // Where the whole test is a `:=`, both ways know the same.
        if !matches!(self.program.tree[test], Expr::SetName { .. }) && !self.sets_in(test).is_empty() {
            return self.if_with_sets(test, then, other);
        }
        if self.choose(test, then, other) {
            return;
        }
        let (yes, no) = (self.new_block(), self.new_block());
        let (to_yes, to_no) = (self.target(yes), self.target(no));
        self.branch(test, to_yes, to_no);
        let mark = self.mark();
        let (mut paths, mut places, mut lost) = (vec![], vec![], vec![]);
        let outer = self.note_lost(None);
        for (block, (first, end)) in [(yes, then), (no, other)] {
            self.note_lost(Some(vec![]));
            self.start(block);
            self.statements(first, end);
            let last = self.reachable.then_some(self.block);
            places.extend(last.map(|_| self.known_places()));
            // The other way starts with what was known before this one.
            let forgotten = self.note_lost(None).unwrap_or_default();
            self.know_again(&forgotten);
            if last.is_some() || self.goes_elsewhere(first, end) {
                lost.extend(forgotten);
            }
            paths.push((last, self.go_back(mark)));
        }
        self.note_lost(outer);
        self.lose(lost);
        let slots = paths.iter().filter(|p| p.0.is_some()).flat_map(|p| &p.1).map(|c| c.0);
        let slots: Vec<u32> = slots.collect();
        let mut join = Join { slots: self.distinct(slots.into_iter()), jumps: vec![] };
        for (last, changes) in paths {
            if let Some(last) = last {
                let mark = self.mark();
                changes.into_iter().for_each(|(slot, value)| self.set(slot, value));
                join.jumps.push((last, self.values(&join.slots)));
                self.go_back(mark);
            }
        }
        // Both ways may know where a key is, but at different places.
        let mut both = vec![];
        if let [yes, no] = &places[..] {
            for &(map, key, place) in yes {
                let same = |&&(m, k, _): &&(Val, Val, Val)| (m, k) == (map, key);
                if both.iter().all(|&(m, k)| (m, k) != (map, key))
                    && let Some(&(.., other)) = no.iter().find(same)
                    && place != other
                {
                    both.push((map, key));
                    join.slots.push(self.vars.len() as u32 + both.len() as u32 - 1);
                    join.jumps.iter_mut().zip([place, other]).for_each(|(jump, place)| jump.1.push(place));
                }
            }
        }
        if both.is_empty() {
            return self.meet(join);
        }
        let start = vec![UNSET; both.len()];
        let ends = self.with_slots(&start, |b, _| b.meet(join));
        for ((map, key), place) in both.into_iter().zip(ends) {
            self.remember(map, What::Place(key), place);
        }
    }

    /// Computes a test whose answer is known. It can still do something, and set variables.
    fn known_test(&mut self, test: ExprId, holds: bool) {
        let slots = self.sets_in(test);
        if slots.is_empty() {
            self.truth(test);
            return;
        }
        let (mut goes_on, mut never) = (Join { slots, jumps: vec![] }, Join { slots: vec![], jumps: vec![] });
        let (yes, no) = if holds { (&mut goes_on, &mut never) } else { (&mut never, &mut goes_on) };
        self.decide(test, yes, no);
        never.jumps.iter().for_each(|&(block, _)| self.end_block(block, End::Never));
        self.meet(goes_on);
    }

    /// An `if` where the variables can differ between the ways to its `else`.
    fn if_with_sets(&mut self, test: ExprId, then: (StmtId, StmtId), other: (StmtId, StmtId)) {
        // What the test sets is a statement at the start of `then`.
        let slots = self.set_in(then.0, then.1);
        let (mut holds, mut fails) = (Join { slots: slots.clone(), jumps: vec![] }, Join { slots, jumps: vec![] });
        self.decide(test, &mut holds, &mut fails);
        let mut join = Join { slots: self.set_in(then.0, other.1), jumps: vec![] };
        let mark = self.mark();
        self.meet(holds);
        self.statements(then.0, then.1);
        self.jump_to(&mut join);
        self.go_back(mark);
        self.meet(fails);
        self.statements(other.0, other.1);
        self.jump_to(&mut join);
        self.meet(join);
    }

    /// Only continues if `test` holds, and otherwise where all of `fails` meet.
    pub fn need(&mut self, test: ExprId, fails: &mut Join) {
        let mut holds = Join::of(&self.sets_in(test));
        self.decide(test, &mut holds, fails);
        self.meet(holds);
    }

    /// Goes to one of two places. Each way there knows what the parts of the test have set on it.
    pub fn decide(&mut self, test: ExprId, yes: &mut Join, no: &mut Join) {
        let tree = self.program.tree;
        if !self.reachable {
            return;
        }
        match tree[test] {
            _ if tree.literal_truth(test) == Some(true) => self.jump_to(yes),
            Expr::Unary(typhon_syntax::UnaryOp::Not, inner) => self.decide(inner, no, yes),
            Expr::And(items) | Expr::Or(items) if !self.sets_in(test).is_empty() => {
                let (last, first) = tree.items[items.range()].split_last().expect("`and` has two sides");
                for &item in first {
                    let mut next = Join::of(&yes.slots);
                    match tree[test] {
                        Expr::And(_) => self.decide(item, &mut next, no),
                        _ => self.decide(item, yes, &mut next),
                    }
                    self.meet(next);
                }
                self.decide(*last, yes, no);
            }
            Expr::Take { .. } => {
                self.truth(test);
                self.jump_to(yes);
            }
            _ => {
                let (holds, fails) = (self.new_block(), self.new_block());
                let (to_yes, to_no) = (self.target(holds), self.target(fails));
                self.branch(test, to_yes, to_no);
                self.start(fails);
                self.jump_to(no);
                self.start(holds);
                self.jump_to(yes);
            }
        }
    }

    /// The answer of `and` or `or` where some of the parts set variables.
    pub fn decided(&mut self, test: ExprId) -> Val {
        self.with_slots(&[UNSET], |b, answer| {
            let slots: Vec<u32> = b.sets_in(test).into_iter().chain([answer[0]]).collect();
            let (mut yes, mut no, mut both) = (Join::of(&slots), Join::of(&slots), Join::of(&slots));
            b.decide(test, &mut yes, &mut no);
            for (way, is_yes) in [(yes, true), (no, false)] {
                b.meet(way);
                let value = b.constant(crate::Constant::Bool(is_yes));
                b.set(answer[0], value);
                b.jump_to(&mut both);
            }
            b.meet(both);
        })[0]
    }

    /// Whether code that doesn't get to its end may still go on somewhere in this function, such
    /// as after a loop or in an `except`.
    fn goes_elsewhere(&self, first: StmtId, end: StmtId) -> bool {
        let stmts = &self.program.tree.stmts[first.0 as usize..end.0 as usize];
        let is_in_place = self.scope.returns.is_some() || self.scope.ends.is_some();
        !self.tries.is_empty()
            || stmts.iter().any(|stmt| match stmt.kind {
                StmtKind::Return(_) => is_in_place,
                kind => matches!(kind, StmtKind::Break | StmtKind::Continue | StmtKind::Yield(_)),
            })
    }

    /// `if a: x = y` without a jump, when both ways are only copies. Then there is
    /// nothing for the processor to guess wrong.
    fn choose(&mut self, test: ExprId, then: (StmtId, StmtId), other: (StmtId, StmtId)) -> bool {
        const MOST: u32 = 2;
        let tree = self.program.tree;
        let size = other.1.0 - then.0.0;
        let stmts = &tree.stmts[then.0.0 as usize..other.1.0 as usize];
        let copies = |kind| match kind {
            StmtKind::Assign { target, value } => {
                matches!(tree[value], Expr::Name(_) | Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::NoneValue)
                    && self.slot(target).is_some_and(|slot| self.vars[slot as usize] != UNSET)
            }
            StmtKind::Pass => true,
            _ => false,
        };
        if size > MOST || !stmts.iter().all(|s| copies(s.kind)) || !self.is_simple(test) {
            return false;
        }
        let test = self.truth(test);
        let mark = self.mark();
        self.statements(then.0, then.1);
        let yes = self.go_back(mark);
        self.statements(other.0, other.1);
        let no = self.go_back(mark);
        let slots = yes.iter().chain(&no).map(|c| c.0).collect::<Vec<_>>();
        for slot in self.distinct(slots.into_iter()) {
            let value =
                |changes: &[(u32, Val)]| changes.iter().find(|c| c.0 == slot).map_or(self.vars[slot as usize], |c| c.1);
            let (a, b) = (value(&yes), value(&no));
            let chosen = if a == b { a } else { self.emit(Op::Select(test, a, b), self.f.ty(a)) };
            self.set(slot, chosen);
        }
        true
    }

    /// Tests once before the loop and then at the end of each round, so every round
    /// has a single jump. `first` holds what a counting loop starts with.
    /// `changes` is what the loop may change in objects.
    fn looping(
        &mut self,
        repeat: Repeat,
        first: &[Val],
        changes: &Mutations,
        (body, other, end): (StmtId, StmtId, StmtId),
    ) {
        let changed = self.set_in(body, other);
        let anywhere = {
            let after = self.set_in(other, end);
            self.distinct(changed.iter().copied().chain(after).collect::<Vec<_>>().into_iter())
        };
        let target = match repeat {
            Repeat::Count { target, .. } | Repeat::Items { target, .. } => Some(target),
            _ => None,
        };
        // The loop's own variable gets a new value in every round.
        let own = target.map_or(vec![], |target| self.slots_of(&[target]));
        let anywhere = self.distinct(anywhere.into_iter().chain(own.iter().copied()));
        let carried = self.distinct(changed.into_iter().chain(own));
        let carried: Vec<u32> = carried.into_iter().filter(|&s| self.vars[s as usize] != UNSET).collect();

        let fresh: Vec<u32> = anywhere.iter().copied().filter(|&s| self.vars[s as usize] == UNSET).collect();

        let (header, done) = (self.new_block(), self.new_block());
        let mut is_done_reached = false;
        self.repeat(&repeat, first, &carried, header, done, &mut is_done_reached);
        self.forget_all(changes);
        self.start(header);
        let counters: Vec<Val> = first.iter().map(|_| self.param(Type::Int)).collect();
        self.receive(&carried);
        let index = self.new_loop(header);
        match &repeat {
            Repeat::Count { target, .. } => self.write_variable(*target, counters[0]),
            Repeat::Items { target, source, .. } => {
                let item = self.nth(source, counters[0]);
                self.write_variable(*target, item);
            }
            _ => {}
        }
        if let Repeat::WhileAll(items) = repeat {
            let out = Target { block: done, args: self.carry(&carried) };
            for &item in &self.program.tree.items[items.range()][1..] {
                let next = self.new_block();
                self.branch(item, self.target(next), out);
                self.start(next);
            }
        }
        let continues = Join { slots: anywhere.clone(), jumps: vec![] };
        let breaks = Join { slots: anywhere, jumps: vec![] };
        self.enter_loop(breaks, continues, Some(index));
        self.statements(body, other);
        let LoopScope { mut breaks, mut continues, .. } = self.loops.pop().expect("pushed above");
        self.jump_to(&mut continues);
        self.meet(continues);
        if self.reachable {
            let next: Vec<Val> = match repeat {
                Repeat::Count { step, left, .. } => {
                    let one = self.int(1);
                    let next = self.emit(Op::Binary(Binary::Add, counters[0], step), Type::Int);
                    let rest = left.then(|| self.emit(Op::Binary(Binary::Sub, counters[1], one), Type::Int));
                    [next].into_iter().chain(rest).collect()
                }
                Repeat::Items { step, .. } => vec![self.emit(Op::Binary(Binary::Add, counters[0], step), Type::Int)],
                _ => vec![],
            };
            self.repeat(&repeat, &next, &carried, header, done, &mut is_done_reached);
        }
        if let Repeat::Count { high, step, .. } | Repeat::Items { high: High::Fixed(high), step, .. } = repeat {
            let low = first[0];
            self.f.loops[index as usize].counter = Some(Counter { param: counters[0], low, high, step });
        }
        self.f.loops[index as usize].end = self.next_place();
        if is_done_reached {
            self.start(done);
            // The loop's counters aren't needed any more.
            self.receive(&carried);
            // What was first set inside may not be there, if the loop never ran.
            fresh.into_iter().for_each(|slot| self.set(slot, UNSET));
            self.statements(other, end);
        }
        if !breaks.jumps.is_empty() {
            self.jump_to(&mut breaks);
            self.meet(breaks);
        }
    }

    fn enter_loop(&mut self, breaks: Join, continues: Join, index: Option<u32>) {
        let tries = self.tries.len();
        self.loops.push(LoopScope { breaks, continues, index, tries, inner_tries: tries });
    }

    /// A loop that only code inside of it ends.
    pub fn forever(&mut self, slots: &[u32], changes: &Mutations, round: &mut dyn FnMut(&mut Self)) {
        let carried: Vec<u32> = slots.iter().copied().filter(|&slot| self.vars[slot as usize] != UNSET).collect();
        let header = self.new_block();
        let args = self.carry(&carried);
        self.end(End::Jump(Target { block: header, args }));
        self.forget_all(changes);
        self.start(header);
        self.receive(&carried);
        let index = self.new_loop(header);
        self.enter_loop(Join::default(), Join::default(), Some(index));
        round(self);
        self.loops.pop();
        if self.reachable {
            let args = self.carry(&carried);
            self.end(End::Jump(Target { block: header, args }));
        }
        self.f.loops[index as usize].end = self.next_place();
    }

    fn new_loop(&mut self, header: Block) -> u32 {
        let outer = self.loops.last().and_then(|l| l.index);
        self.f.loops.push(Loop { header, end: header, outer, counter: None, runs: true });
        self.f.loops.len() as u32 - 1
    }

    /// A loop that isn't one in the program, but does the work of an operation. Calls `body`
    /// with each number from `low` to right before `high`, and with what the round before
    /// left. Returns what the last round leaves.
    pub fn rounds(
        &mut self,
        low: Val,
        high: High,
        start: &[Val],
        changes: &Mutations,
        body: impl FnOnce(&mut Self, Val, &[Val]) -> Vec<Val>,
    ) -> Vec<Val> {
        let step = self.int(1);
        let (header, done) = (self.new_block(), self.new_block());
        let fixed = if let High::Fixed(high) = high { Some(high) } else { None };
        let go_on = |b: &mut Self, number: Val, state: &[Val]| {
            let more = b.is_below(number, &high);
            let inside: Vec<Val> = [number].iter().chain(state).copied().collect();
            let (inside, after) = (b.list(&inside), b.list(state));
            b.end(End::Branch(more, Target { block: header, args: inside }, Target { block: done, args: after }));
        };
        go_on(self, low, start);
        self.forget_all(changes);
        self.start(header);
        let number = self.param(Type::Int);
        let state: Vec<Val> = start.iter().map(|&v| self.param(self.f.ty(v))).collect();
        let index = self.new_loop(header);
        self.enter_loop(Join::default(), Join::default(), Some(index));
        let left = body(self, number, &state);
        self.loops.pop();
        let next = self.emit(Op::Binary(Binary::Add, number, step), Type::Int);
        go_on(self, next, &left);
        let end = self.next_place();
        let this = &mut self.f.loops[index as usize];
        this.end = end;
        if let Some(high) = fixed {
            this.counter = Some(Counter { param: number, low, high, step });
        }
        self.start(done);
        start.iter().map(|&v| self.param(self.f.ty(v))).collect()
    }

    pub fn is_below(&mut self, number: Val, high: &High) -> Val {
        let high = match *high {
            High::Fixed(high) => high,
            High::Length(list) => self.part(Part::Length, list),
            High::Back { list, length } => {
                let place = self.counted_back(length, number);
                let now = self.part(Part::Length, list);
                return self.emit(Op::Within(place, now), Type::Bool);
            }
            High::Map { map, length, version, span } => {
                self.same_map(map, length, version, span);
                length
            }
            High::OneOf { whole, length, version, is_back, span } => {
                return self.each_choice(whole, &mut |b, part| {
                    if b.is_map(part) {
                        b.same_map(part, length, version, span);
                        return b.compare_ints(Order::Lt, number, length);
                    }
                    b.is_below(number, &if is_back { High::Back { list: part, length } } else { High::Length(part) })
                });
            }
            High::First(ref all) => {
                let tests: Vec<Val> = all.iter().map(|high| self.is_below(number, high)).collect();
                return self.combine(Binary::And, &tests);
            }
        };
        self.compare_ints(Order::Lt, number, high)
    }

    /// Makes the carried variables parameters of the block that was just started.
    pub fn receive(&mut self, carried: &[u32]) {
        for &slot in carried {
            let param = self.param(self.f.ty(self.vars[slot as usize]));
            self.set(slot, param);
        }
    }

    pub fn carry(&mut self, carried: &[u32]) -> List {
        let values = self.values(carried);
        self.list(&values)
    }

    /// Goes to `header` for another round, or to `done`.
    fn repeat(
        &mut self,
        repeat: &Repeat,
        counters: &[Val],
        carried: &[u32],
        header: Block,
        done: Block,
        is_done_reached: &mut bool,
    ) {
        let values = self.values(carried);
        let inside: Vec<Val> = counters.iter().chain(&values).copied().collect();
        let (inside, after) = (self.list(&inside), self.list(&values));
        let (again, out) = (Target { block: header, args: inside }, Target { block: done, args: after });
        *is_done_reached |= !matches!(repeat, Repeat::Always);
        match *repeat {
            Repeat::Always => self.end(End::Jump(again)),
            Repeat::While(test) => self.branch(test, again, out),
            Repeat::WhileAll(items) => self.branch(self.program.tree.items[items.start as usize], again, out),
            Repeat::Count { high, order, left, .. } => {
                let more = if left {
                    let zero = self.int(0);
                    self.compare_ints(Order::Ne, counters[1], zero)
                } else {
                    self.compare_ints(order, counters[0], high)
                };
                self.end(End::Branch(more, again, out));
            }
            Repeat::Items { ref high, .. } => {
                let more = self.is_below(counters[0], high);
                self.end(End::Branch(more, again, out));
            }
        }
    }

    /// `for x in range(...)`, without ever letting the counter overflow, and `for x in list`.
    fn for_loop(&mut self, target: Name, items: ExprId, parts: (StmtId, StmtId, StmtId)) {
        let exprs = self.program.tree.expressions(items.index() + 1, parts.0, parts.1);
        let changes = self.changes_in(exprs, parts.0.0..parts.1.0, Some(target.sym));
        let source = self.source_for(items, Some(&changes));
        if !self.has_places(&source) {
            // `yield from items` is such a loop too, with all of it at the same place.
            let (tree, first) = (self.program.tree, parts.0);
            let is_yield = first < parts.1
                && tree.stmt_span(first).lo == target.at
                && tree.stmt_span(first).hi >= tree.span(items).hi;
            let span = match source {
                _ if is_yield => tree.stmt_span(first),
                // Python blames the whole loop.
                Source::Async { .. } => tree.stmt_span(StmtId(first.0 - 1)),
                _ => tree.span(items),
            };
            return self.at(span, |b| b.pushed_loop(target, &source, &changes, parts));
        }
        let (one, zero) = (self.int(1), self.int(0));
        // By one, comparing with the end is enough. Otherwise count the rounds first,
        // because the last step could pass the largest number.
        let (repeat, first) = match source {
            Source::Numbers(low, high) => {
                (Repeat::Count { target, high, step: one, order: Order::Lt, left: false }, vec![low])
            }
            Source::Down(low, high) => {
                let step = self.int(-1);
                (Repeat::Count { target, high, step, order: Order::Gt, left: false }, vec![low])
            }
            Source::Steps { first, high, step, count } => {
                (Repeat::Count { target, high, step, order: Order::Ne, left: true }, vec![first, count])
            }
            source => {
                let high = self.end_of(&source, &changes);
                (Repeat::Items { target, source, high, step: one }, vec![zero])
            }
        };
        self.looping(repeat, &first, &changes, parts);
    }

    /// The same for what comes from a generator or an object: the loop's code is put where a
    /// value comes from, which can be more than one place.
    fn pushed_loop(
        &mut self,
        target: Name,
        source: &Source,
        changes: &Mutations,
        (body, other, end): (StmtId, StmtId, StmtId),
    ) {
        let own = self.slots_of(&[target]);
        let changed: Vec<u32> = self.set_in(body, other).into_iter().chain(own).collect();
        let changed = self.distinct(changed.into_iter());
        let anywhere: Vec<u32> = changed.iter().copied().chain(self.set_in(other, end)).collect();
        let anywhere = self.distinct(anywhere.into_iter());
        let fresh: Vec<u32> = anywhere.iter().copied().filter(|&slot| self.vars[slot as usize] == UNSET).collect();
        let (tries, mut breaks) = (self.tries.len(), Join::of(&anywhere));
        self.push(source, &changed, changes, &mut |b, item| {
            b.write_variable(target, item);
            let index = b.loops.last().and_then(|around| around.index);
            b.enter_loop(std::mem::take(&mut breaks), Join::of(&anywhere), index);
            b.loops.last_mut().expect("added right here").tries = tries;
            b.statements(body, other);
            let LoopScope { breaks: more, mut continues, .. } = b.loops.pop().expect("added above");
            breaks = more;
            b.jump_to(&mut continues);
            b.meet(continues);
        });
        if self.reachable {
            // What was first set inside may not be there, if there were no items.
            fresh.into_iter().for_each(|slot| self.set(slot, UNSET));
            self.statements(other, end);
        }
        if !breaks.jumps.is_empty() {
            self.jump_to(&mut breaks);
            self.meet(breaks);
        }
    }

    /// Whether finding the value is cheaper than jumping around it, and can't fail.
    pub fn is_simple(&self, id: ExprId) -> bool {
        let tree = self.program.tree;
        let is_plain = |id| matches!(tree[id], Expr::Name(_) | Expr::Int(_) | Expr::Float(_) | Expr::Bool(_));
        let is_object = |id| matches!(tree[id], Expr::Name(_) | Expr::NoneValue);
        let is_value = |id| match tree[id] {
            Expr::Unary(typhon_syntax::UnaryOp::Neg, inner) => !matches!(tree[inner], Expr::Name(_)) && is_plain(inner),
            _ => is_plain(id),
        };
        match tree[id] {
            Expr::Compare(CompareOp::Is | CompareOp::IsNot, left, right) => {
                let is_choice = |id| self.choices(self.program.ty(id)).is_some();
                let is_none = matches!(tree[right], Expr::NoneValue);
                is_object(left) && is_object(right) && (is_none || !is_choice(left) && !is_choice(right))
            }
            Expr::Compare(_, left, right) => {
                // Two lists can take long to compare.
                let is_number = self.program.checked.ty(right).is_number();
                is_number && is_value(left) && is_value(right) && !self.is_special(Place::Compared(right))
            }
            Expr::Unary(typhon_syntax::UnaryOp::Not, inner) => self.is_simple(inner),
            Expr::IsMain => true,
            _ => is_value(id) && !self.asks_truth(self.program.checked.ty(id)),
        }
    }

    /// Goes to `yes` or `no`, skipping the parts of `and` and `or` that don't matter.
    pub fn branch(&mut self, id: ExprId, yes: Target, no: Target) {
        let tree = self.program.tree;
        self.at(tree.span(id), |b| match tree[id] {
            Expr::Unary(typhon_syntax::UnaryOp::Not, inner) => b.branch(inner, no, yes),
            Expr::And(_) | Expr::Or(_) if !b.sets_in(id).is_empty() => {
                let test = b.truth(id);
                b.end(End::Branch(test, yes, no));
            }
            Expr::And(items) | Expr::Or(items) if !b.all_simple(id) => {
                let is_and = matches!(tree[id], Expr::And(_));
                let (last, first) = tree.items[items.range()].split_last().expect("`and` has two sides");
                for &item in first {
                    let next = b.new_block();
                    let to_next = b.target(next);
                    if is_and {
                        b.branch(item, to_next, no);
                    } else {
                        b.branch(item, yes, to_next);
                    }
                    b.start(next);
                }
                b.branch(*last, yes, no);
            }
            Expr::Chain(links) if !b.all_simple(id) => {
                let links = &tree.links[links.range()];
                let mut left = (b.side(links[0].1), links[0].1);
                for (i, &(op, right)) in links.iter().enumerate().skip(1) {
                    let right = (b.side(right), right);
                    let holds = b.at(tree.span(id), |b| b.compare_sides(op, left, right));
                    if i + 1 == links.len() {
                        b.end(End::Branch(holds, yes, no));
                    } else {
                        let next = b.new_block();
                        b.end(End::Branch(holds, b.target(next), no));
                        b.start(next);
                    }
                    left = right;
                }
            }
            _ => {
                let test = b.truth(id);
                b.end(End::Branch(test, yes, no));
            }
        });
    }

    /// Whether all parts of an `and`, an `or` or a chain can be computed at once.
    pub fn all_simple(&self, id: ExprId) -> bool {
        const MOST: usize = 3;
        let tree = self.program.tree;
        match tree[id] {
            Expr::And(items) | Expr::Or(items) => {
                items.len as usize <= MOST && tree.items[items.range()].iter().all(|&i| self.is_simple(i))
            }
            Expr::Chain(links) => {
                let links = &tree.links[links.range()];
                // The code of a method only runs if everything before it holds.
                let is_simple = |value: ExprId| self.is_simple(value) && !self.is_special(Place::Compared(value));
                links.len() <= MOST && links.iter().all(|link| is_simple(link.1))
            }
            _ => false,
        }
    }
}

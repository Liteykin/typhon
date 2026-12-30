//! What the checker tells while it looks at code without types.

use super::*;
use crate::Member;
use typhon_syntax::{Arg, BinaryOp, Item};

impl Checker<'_, '_> {
    pub(super) fn slot_of_variable(&self, variable: &Variable) -> Slot {
        let clues = self.clues.as_ref().expect("only called with clues");
        if let Some(&slot) = self.current.and_then(|function| clues.taken.get(&(function, variable.sym))) {
            return slot;
        }
        if clues.names.contains(&variable.first) {
            return variable.first | MADE_UP;
        }
        if !is_name_at(self.source, variable.first, self.tree.symbols.name(variable.sym)) {
            return NAMELESS | variable.sym.0;
        }
        if clues.shared.contains(&variable.sym) { variable.first | MADE_UP } else { variable.first }
    }

    pub(crate) fn note(&mut self, slot: Slot, ty: Ty, at: Span) {
        self.note_with(slot, ty, at, false);
    }

    /// Notes a type, for generic code with the types that are given there. For what a call gives,
    /// those are the ones of the function that gets it.
    fn note_with(&mut self, slot: Slot, ty: Ty, at: Span, is_given: bool) {
        // The methods that `namedtuple` adds only say something if they are called.
        let is_added = |function: u32| self.tree.is_untyped(self.tree.functions[function as usize].name);
        if ty == Ty::Unknown && !self.tree.untyped.is_empty() && self.current.is_some_and(is_added) {
            return;
        }
        if let Some(clues) = &mut self.clues {
            clues.facts.entry(slot).or_default().add(ty, at);
            if clues.is_generic(slot) {
                let here = clues.callee.as_ref().filter(|_| is_given).unwrap_or(&self.given);
                let all = clues.given.entry(slot).or_default();
                let place = all.iter().position(|(given, _)| given == here).unwrap_or(all.len());
                if place == all.len() {
                    all.push((here.clone(), Evidence::default()));
                }
                all[place].1.add(ty, at);
            }
        }
    }

    /// What the last round found out, with the types that generic code has at this point.
    pub(super) fn known_here(&self, slot: Slot) -> Option<Ty> {
        self.clues.as_ref()?.known_with(slot, &self.given)
    }

    /// Remembers which function gets the next arguments. Returns what was there before.
    pub(crate) fn enter_callee(&mut self, function: u32) -> Option<TypesGiven> {
        if self.clues.is_none() || self.tree.generics.is_empty() {
            return None;
        }
        let outside = std::mem::take(&mut self.given);
        self.enter_types(Item::Function(function));
        let there = std::mem::replace(&mut self.given, outside);
        self.clues.as_mut()?.callee.replace(there)
    }

    pub(crate) fn leave_callee(&mut self, before: Option<TypesGiven>) {
        if let Some(clues) = &mut self.clues {
            clues.callee = before;
        }
    }

    /// There is a call of the function with these parameters.
    pub(crate) fn note_call_with(&mut self, params: &[Param]) {
        if self.clues.is_none() {
            return;
        }
        let slots: Vec<Slot> = params.iter().map(|param| self.slot_named(param.name)).collect();
        if let Some(clues) = &mut self.clues {
            clues.called.extend(slots);
        }
    }

    /// What a variable or an attribute can hold, if that isn't everything that gives items one by
    /// one. Then somebody has to make a list of it.
    pub(crate) fn as_list(&mut self, ty: Ty) -> Ty {
        self.out.known.as_list(ty)
    }

    /// The type of a parameter without one.
    #[cold]
    pub(crate) fn untyped_parameter(&mut self, param: &Param, default: Option<(ExprId, Ty)>) -> Ty {
        let slot = self.slot_named(param.name);
        if let Some((value, ty)) = default {
            let at = self.tree.span(value);
            let clues = self.clues.as_mut().expect("only called with clues");
            // Anything but a plain constant is computed next to the function.
            let ty = if ty == Ty::Unknown { clues.known(slot | MADE_UP).unwrap_or(ty) } else { ty };
            clues.defaults.insert(slot, (ty, at));
        }
        let ty = self.known_here(slot).unwrap_or(Ty::Unknown);
        if param.takes_many() { self.out.known.kept_by(param.given, ty) } else { self.out.known.as_list(ty) }
    }

    /// The tuple that an object is whose class comes from `namedtuple`, as far as it is known.
    #[cold]
    pub(crate) fn untyped_tuple(&mut self, function: &Function) -> Ty {
        let class = &self.tree.classes[function.class.expect("it is a method") as usize];
        let mut parts = vec![];
        for param in &self.tree.params[class.fields.range()] {
            let known = self.known_here(self.slot_named(param.name)).unwrap_or(Ty::Unknown);
            parts.push(self.as_list(known));
        }
        self.out.known.tuple_of(parts)
    }

    /// The type of what a function returns, if nobody wrote it down.
    pub(crate) fn untyped_result(&mut self, function: &Function) -> Option<Ty> {
        self.clues.as_ref()?;
        let (name, at) = (function.name.sym, self.tree.name_span(function.name));
        if function.class.is_some() {
            let class = function.class.unwrap_or_default() as u16;
            let skip = (function.kind != MethodKind::Static) as usize;
            let other = self.tree.params(function).get(skip).map(|param| self.slot_named(param.name));
            if let (Sym::EXIT, Some(slot)) = (name, other) {
                let any = self.out.known.maybe(Ty::Class(Types::EXCEPTION));
                self.note(slot, any, at);
            } else if let (true, Some(slot)) = (crate::hooks::takes_name(name), other) {
                self.note(slot, Ty::Str, at);
            } else if let (true, Some(slot)) = (self.tree.name(function.name).starts_with("__"), other)
                && !matches!(
                    name,
                    Sym::NEW | Sym::DUNDER_INIT | Sym::GET_ITEM | Sym::SET_ITEM | Sym::DELETE_ITEM | Sym::CALL
                )
                && let Some(clues) = &mut self.clues
            {
                // The other side of an operator usually has the same class.
                clues.hints.entry(slot).or_default().add(Ty::Class(class), at);
            }
            if let Some(ty) = crate::special::result_of(name) {
                self.note(self.slot_named(function.name), ty, at);
            }
        }
        self.known_here(self.slot_named(function.name))
    }

    /// A method that replaces another one takes and returns the same types. If the first one can
    /// return `None`, one without any `return` never returns anything else.
    pub(crate) fn link(&mut self, old: &Function, new: &Function) {
        let number = |function: &Function| self.tree.functions.iter().position(|f| f.name.at == function.name.at);
        let known = number(old).filter(|_| old.returns.is_some());
        let known = known.and_then(|index| self.out.signatures[index].returns);
        let is_open = known.is_some_and(|ty| ty != Ty::None && self.out.known.fits(Ty::None, ty));
        let is_nothing = is_open && new.returns.is_none() && self.gives_nothing(new);
        let (before, after) = (self.tree.params(old), self.tree.params(new));
        let params = after.iter().zip(before).skip((new.kind != MethodKind::Static) as usize);
        // In an enum below another one, the same code can return something else.
        let result = (!is_nothing && !new.remarks.is_again).then_some((new.name, old.name));
        let params = params.map(|(new, old)| (new.name, old.name)).chain(result);
        let same: Vec<_> = params.map(|(new, old)| (self.slot_named(new), self.slot_named(old))).collect();
        if let Some(clues) = &mut self.clues {
            same.into_iter().for_each(|(new, old)| _ = clues.unite(new, old));
        }
        // If the first one has types, they are facts.
        let Some(signature) = number(old).map(|index| &self.out.signatures[index]) else { return };
        let (types, returns) = (signature.params.clone(), signature.returns);
        let written = before.iter().zip(types).filter(|(param, _)| param.ty.is_some());
        let written = written.filter_map(|(param, ty)| {
            let ty = match param.given {
                Given::Rest => self.out.known.item(ty)?,
                Given::Others => self.out.known.entry(ty)?.1,
                _ => ty,
            };
            Some((param.name, ty))
        });
        let returns = returns.filter(|_| old.returns.is_some()).map(|ty| (old.name, ty));
        for (name, ty) in written.chain(returns).collect::<Vec<_>>() {
            let (slot, at) = (self.slot_named(name), self.tree.name_span(name));
            self.note(slot, ty, at);
            if let Some(clues) = self.clues.as_mut().filter(|clues| !clues.is_generic(slot)) {
                clues.written.insert(slot, (ty, at));
            }
        }
    }

    fn gives_nothing(&self, function: &Function) -> bool {
        let is_value =
            |kind| matches!(kind, StmtKind::Return(Some(value)) if !matches!(self.tree[value], Expr::NoneValue));
        let has_code = !function.yields && !function.remarks.is_abstract;
        has_code && !own::statements(self.tree, function).any(is_value)
    }

    /// A value goes where this type belongs.
    pub(crate) fn note_wanted(&mut self, value: ExprId, wanted: Ty) {
        if self.clues.is_none() {
            return;
        }
        let found = self.out.types[value.index()];
        // The object that a generator becomes doesn't say more about it.
        let is_same = matches!((wanted, found), (Ty::Class(class), Ty::Each(_)) if self.is_iterator(class));
        if self.out.known.is_complete(wanted) && !self.out.known.is_complete(found) && !is_same {
            self.hint(value, wanted);
        }
    }

    pub(crate) fn note_assigned(&mut self, target: Name, value: ExprId) {
        let Some((slot, _)) = self.slot_of_name(target.sym) else { return };
        if let Some(known) = self.known_here(slot) {
            self.note_wanted(value, known);
        }
        self.note_meant(slot, value);
        self.note_wrapped(Some(slot), value);
        self.note_origin(slot, value, self.tree.name_span(target));
    }

    fn note_meant(&mut self, slot: Slot, value: ExprId) {
        self.note_opened(slot, value);
        let whole = self.tree.span(value);
        let is_inside = |mix: Span| whole.lo <= mix.lo && mix.hi <= whole.hi;
        let Some(clues) = &mut self.clues else { return };
        if clues.number_mixes.iter().any(|&mix| is_inside(mix)) {
            clues.meant.insert(slot);
        }
        if let Some(number) = clues.mixed_values.iter().position(|values| is_inside(values[0].1)) {
            clues.mixed_in.entry(slot).or_insert(number);
        }
    }

    /// `isinstance(value, ...)`
    pub(crate) fn note_asked(&mut self, value: ExprId) {
        if self.clues.is_none() {
            return;
        }
        let slot = self.slot_of(value);
        let ty = self.out.types[value.index()];
        if let Some(clues) = &mut self.clues {
            clues.asked.extend(slot.map(|slot| slot.0));
            clues.shows_numbers |= self.out.known.has_mixed_numbers(ty);
        }
    }

    pub(crate) fn note_argument(&mut self, param: &Param, value: ExprId) {
        let slot = self.slot_named(param.name);
        let clues = self.clues.as_ref();
        let known = clues.and_then(|clues| clues.known_with(slot, clues.callee.as_ref().unwrap_or(&self.given)));
        if let Some(known) = known {
            self.note_wanted(value, known);
        }
        let ty = self.value(value);
        self.note_part(param, ty, value);
        if self.clues.as_ref().is_some_and(|clues| clues.is_needed(slot)) && self.out.known.sure(ty) != ty {
            self.note_needed(value);
        }
    }

    /// While types are being found, what is used as if it couldn't be `None` isn't. So one such
    /// place doesn't hide what the code after it says, and the check tells about it later. A program
    /// that nobody wrote types for never asks for a test, and stops if it is `None`.
    #[inline]
    pub(crate) fn presume(&mut self, value: ExprId) {
        let ty @ Ty::Maybe(_) = self.out.types[value.index()] else { return };
        if self.clues.is_some() {
            self.note_needed(value);
        } else if self.source.presumes(self.tree.span(value).lo)
            && matches!(self.tree[value], Expr::Name(_) | Expr::Attribute { .. })
        {
            self.out.presumed.insert(value);
        } else {
            return;
        }
        self.out.types[value.index()] = self.out.known.sure(ty);
    }

    /// The same for a value whose type is at hand already.
    pub(crate) fn presumed(&mut self, value: ExprId, ty: Ty) -> Ty {
        self.presume(value);
        if self.clues.is_some() || self.out.presumed.contains(&value) { self.out.known.sure(ty) } else { ty }
    }

    /// Something is used here as if it couldn't be `None`.
    pub(crate) fn note_needed(&mut self, value: ExprId) {
        if let (Expr::Name(_), Some((slot, _))) = (&self.tree[value], self.slot_of(value))
            && let Some(clues) = self.clues.as_mut().filter(|clues| clues.params.contains(&slot))
        {
            clues.needed.insert(slot);
        }
    }

    pub(crate) fn note_part(&mut self, param: &Param, ty: Ty, value: ExprId) {
        let slot = self.slot_named(param.name);
        self.note_with(slot, ty, self.tree.span(value), true);
        self.note_meant(slot, value);
        if let (Ty::Lambda(_), Some(known @ Ty::Class(_))) = (ty, self.known_here(slot)) {
            // `str` next to a function: that one says how many arguments there are.
            self.learn_from_place(ty, known);
        }
        let view = match (self.out.known.sure(ty), self.tree[value]) {
            (Ty::Each(_), Expr::Call { callee, .. }) if callee == Sym::of(Builtin::Range) => View::Sequence,
            // A generator can't have a method that is called.
            (Ty::Each(_), Expr::Method { .. }) | (Ty::Dict(_) | Ty::Set(_), _) => View::Collection,
            (Ty::Class(class), _) if self.out.known.range == Some(class) => View::Sequence,
            (Ty::Each(_) | Ty::Class(_), _) => View::Iterable,
            _ => View::Sequence,
        };
        if let Some(facts) = self.clues.as_mut().and_then(|clues| clues.facts.get_mut(&slot)) {
            facts.view = facts.view.max(view);
        }
    }

    /// The type of several values, as far as it is known.
    pub(crate) fn agree_untyped(&mut self, items: &[(ExprId, Ty)]) -> Ty {
        let mut all = Ty::Unknown;
        let mut clashes = false;
        for &(id, ty) in items {
            match self.out.known.blend(all, ty) {
                Some(both) => all = both.0,
                None => clashes = true,
            }
            self.out.types[id.index()] = ty;
        }
        if clashes {
            self.clues.iter_mut().for_each(|clues| clues.clashes = true);
            // The check makes a union too, so nobody has to write it down.
            let types: Vec<Ty> = items.iter().map(|item| item.1).collect();
            if types.iter().all(|&ty| ty == Ty::None || self.can_be_one_of_several(ty)) {
                all = self.union_of(&types);
            }
        }
        for &(id, _) in items {
            self.note_wanted(id, all);
        }
        let mut numbers = items.iter().map(|item| item.1).filter(|ty| ty.is_number());
        let first = numbers.next();
        // `[(1, 0.5), (2, 1)]`
        let is_other = |ty: Ty| ty != all && self.out.known.is_complete(ty);
        let has_parts = self.out.known.is_tuple(all) || self.out.known.kind(all).is_some();
        let has_mixed_parts = has_parts && items.iter().any(|item| is_other(item.1));
        if (numbers.any(|ty| Some(ty) != first) || has_mixed_parts)
            && self.out.known.mixes_numbers()
            && let Some(clues) = &mut self.clues
        {
            clues.number_mixes.push(self.tree.span(items[0].0));
        }
        if self.out.known.is_union(self.out.known.sure(all)) {
            let values = items.iter().map(|&(id, ty)| (ty, self.tree.span(id))).collect();
            if let Some(clues) = &mut self.clues {
                clues.mixed_values.push(values);
            }
        }
        all
    }

    /// One call can mean any of these methods, so they have to take and return the same.
    pub(crate) fn note_methods(&mut self, all: &[u32]) {
        if let (Some(clues), Some((&first, others))) = (&mut self.clues, all.split_first()) {
            clues.methods.extend(others.iter().map(|&other| (first, other)));
        }
    }

    /// What a function returns has the type of all that it returns.
    pub(crate) fn note_returned(&mut self, value: ExprId) {
        if self.clues.is_none() {
            return;
        }
        let function = self.current.map(|function| &self.tree.functions[function as usize]);
        if let Some(function) = function.filter(|function| function.returns.is_none()) {
            self.note_opened(self.slot_named(function.name), value);
        }
        if self.out.types[value.index()] != Ty::Unknown {
            return;
        }
        if let Some(known) = function.and_then(|function| self.known_here(self.slot_named(function.name))) {
            self.note_wanted(value, known);
        }
    }

    pub(crate) fn note_result(&mut self, function: &Function, ty: Ty, at: Span) {
        if function.returns.is_none() && !function.makes_manager() {
            let ty = if function.is_init() { Ty::None } else { ty };
            self.note(self.slot_named(function.name), ty, at);
        }
    }

    /// The type of an attribute that is first set at this place, and what the checker would
    /// say about it.
    pub(crate) fn untyped_field(&mut self, at: u32, plain: Option<Ty>) -> Option<Ty> {
        self.clues.as_mut()?.plain.extend(plain.map(|ty| (at, ty)));
        self.known_here(at)
    }

    /// Sets a variable, whatever it was before. Returns what it can be.
    #[cold]
    pub(crate) fn set_untyped(&mut self, name: Name, number: u32, ty: Ty, value: Option<ExprId>) -> Ty {
        let (ty, at) = (self.as_held(value, ty), self.tree.name_span(name));
        let variable = &self.variables[number as usize];
        let (slot, before, declared) = (self.slot_of_variable(variable), variable.ty, variable.declared);
        let sym = variable.sym;
        self.note(slot, ty, at);
        if before.is_none()
            && let (StmtKind::For { .. }, Some(clues)) = (self.tree[self.at].kind, &mut self.clues)
        {
            clues.passing.insert(slot);
        }
        let is_taken = self.is_taken_along(sym);
        let is_typed = !is_taken && variable_is_typed(self.tree, self.current, declared, number);
        let known = self.known_here(slot);
        let before = before.or(known).unwrap_or(Ty::Unknown);
        let all = match self.out.known.blend(before, ty) {
            Some((all, _)) if !is_typed => all,
            Some(_) => before,
            None => {
                self.starts_anew(name, false);
                before
            }
        };
        self.variables[number as usize].ty = Some(all);
        all
    }

    /// Whether a variable is that of a function around this one.
    fn is_taken_along(&self, sym: Sym) -> bool {
        let taken = self.clues.as_ref().map(|clues| &clues.taken);
        self.current.is_some_and(|function| taken.is_some_and(|taken| taken.contains_key(&(function, sym))))
    }

    /// The same for a variable of the module that a function sets.
    pub(crate) fn set_untyped_outer(&mut self, number: u32, ty: Ty, value: Option<ExprId>, at: Span) {
        let ty = self.as_held(value, ty);
        self.note(self.slot_of_variable(&self.out.module[number as usize]), ty, at);
    }

    /// What the type of `args` or `options` as a whole says about one of the arguments in it.
    pub(super) fn of_one(&self, slot: Slot, ty: Ty) -> Ty {
        let given = self.clues.as_ref().and_then(|clues| clues.many.get(&slot));
        let one = match given {
            Some(Given::Rest) => self.out.known.item(self.out.known.sure(ty)),
            Some(_) => self.out.known.entry(self.out.known.sure(ty)).map(|entry| entry.1),
            None => Some(ty),
        };
        one.unwrap_or(Ty::Unknown)
    }

    /// What was just seen about a list, a dictionary or a set, such as what goes in.
    pub(crate) fn note_whole(&mut self, id: ExprId, ty: Ty) {
        let is_open = match self.tree[id] {
            Expr::Item { object, index } => self.note_open_item(object, index, Some(ty)),
            _ => self.note_open_wanted(id, ty),
        };
        if is_open {
            return;
        }
        let at = self.tree.span(id);
        match self.tree[id] {
            Expr::Name(_) => {
                let Some((slot, number)) = self.slot_of(id) else { return };
                self.note(slot, self.of_one(slot, ty), at);
                if let Some(number) = number
                    && !variable_is_typed(self.tree, self.current, self.variables[number as usize].declared, number)
                {
                    let before = self.variables[number as usize].ty.unwrap_or(Ty::Unknown);
                    let all = self.out.known.blend(before, ty).map_or(before, |both| both.0);
                    self.variables[number as usize].ty = Some(all);
                }
            }
            Expr::Attribute { .. } => {
                if let Some((slot, _)) = self.slot_of(id) {
                    self.note(slot, ty, at);
                }
            }
            // An object of a class stays what it is.
            Expr::Item { object, .. } if matches!(self.out.types[object.index()], Ty::Class(_)) => {}
            Expr::Item { object, index } => {
                let whole = self.whole_with(object, index, ty);
                self.note_whole(object, whole);
            }
            // `groups.setdefault(key, []).append(item)`
            Expr::Method { name, args } if self.tree.symbols.name(name) == "setdefault" && args.len == 3 => {
                let args = &self.tree.args[args.range()];
                let whole = self.out.known.dict_of(self.out.types[args[1].value.index()], ty);
                self.note_whole(args[0].value, whole);
            }
            _ => {}
        }
    }

    /// What has an item of a type at this index.
    pub(crate) fn whole_with(&mut self, object: ExprId, index: ExprId, item: Ty) -> Ty {
        let (whole, at) = (self.out.types[object.index()], self.out.types[index.index()]);
        match self.out.known.kind(whole) {
            Some(Kind::Dict) => self.out.known.dict_of(at, item),
            // Most keys are texts.
            None if at == Ty::Unknown && self.is_looked_up(object, index) => self.out.known.dict_of(Ty::Str, item),
            None if !matches!(at, Ty::Int | Ty::Unknown) => self.out.known.dict_of(at, item),
            _ => self.out.known.list_of(item),
        }
    }

    /// What calling a method says about its object.
    pub(crate) fn note_method(&mut self, object: ExprId, method: &str, args: &[Arg]) {
        if self.note_open_method(object, method, args) {
            return;
        }
        self.note_opened_method(object, method, args);
        let types: Vec<Ty> = args.iter().map(|arg| self.out.types[arg.value.index()]).collect();
        let ty = self.out.types[object.index()];
        if method == "update" && matches!(ty, Ty::Dict(_) | Ty::Empty(Kind::Dict)) {
            // `d.update(a=1)`
            let is_entry = |arg: &Arg| arg.name.is_some_and(|name| name.sym != Sym::OTHERS);
            for (_, &value) in args.iter().zip(&types).filter(|(arg, _)| is_entry(arg)) {
                let whole = self.out.known.dict_of(Ty::Str, value);
                self.note_whole(object, whole);
            }
        }
        let known = &mut self.out.known;
        let whole = match (method, &types[..]) {
            ("append", &[item]) | ("insert", &[_, item]) => known.list_of(item),
            ("extend", &[more]) => match known.item(more) {
                Some(item) => known.list_of(item),
                None => Ty::Unknown,
            },
            ("add", &[item]) => known.set_of(item),
            ("setdefault", &[key, value]) => known.dict_of(key, value),
            ("get", &[key, value]) if value != Ty::None => known.dict_of(key, value),
            ("update", &[more, ..]) if args[0].name.is_none() => more,
            _ => Ty::Unknown,
        };
        if known.kind(ty).is_some() {
            let only_looks = method == "get" && !matches!(ty, Ty::Empty(_));
            if known.kind(whole) == known.kind(ty) && !only_looks {
                self.note_whole(object, whole);
            }
            return;
        }
        if !is_open(ty) {
            return;
        }
        let hint = match method {
            _ if whole != Ty::Unknown => whole,
            "get" | "setdefault" if types.len() == 2 && types[0] == Ty::Unknown && !is_open(types[1]) => {
                // Most keys are texts.
                let whole = self.out.known.dict_of(Ty::Str, types[1]);
                return self.hint_at(object, whole, true);
            }
            "append" | "insert" | "extend" | "sort" | "reverse" => Ty::Empty(Kind::List),
            "keys" | "values" | "items" | "setdefault" | "popitem" => Ty::Empty(Kind::Dict),
            "add" | "discard" | "union" | "intersection" | "difference" | "issubset" | "issuperset" => {
                Ty::Empty(Kind::Set)
            }
            // Lists have these too.
            "index" | "count" | "copy" | "clear" | "pop" | "remove" | "get" | "update" => return,
            _ if crate::TextMethod::named(method).is_some() => Ty::Str,
            "bit_length" | "bit_count" => Ty::Int,
            _ => return self.hint_member(object, method),
        };
        self.hint(object, hint);
    }

    /// `name op= value`
    pub(crate) fn note_update(&mut self, target: Name, op: BinaryOp, left: Ty, value: ExprId) {
        let right = self.out.types[value.index()];
        let Some((slot, _)) = self.slot_of_name(target.sym) else { return };
        let at = self.tree.name_span(target);
        let is_known = !matches!(right, Ty::Unknown | Ty::Mixed | Ty::Each(_));
        if left == Ty::Unknown && is_known {
            let hint = if op == BinaryOp::Div { Ty::Float } else { right };
            if let Some(clues) = &mut self.clues {
                clues.hints.entry(slot).or_default().add(hint, at);
            }
        } else if let Some(all) = self.out.known.added(left, right) {
            self.note(slot, all, at);
        } else if right == Ty::Unknown {
            self.hint(value, left);
        }
    }

    /// Sets an attribute or an item, whatever it was before. Returns whether that is all.
    pub(crate) fn put_untyped(&mut self, place: ExprId, value: ExprId) -> bool {
        let found = self.as_held(Some(value), self.out.types[value.index()]);
        self.note_wanted(value, self.out.types[place.index()]);
        if let Some((slot, _)) = self.slot_of(place) {
            self.note_meant(slot, value);
        }
        match self.tree[place] {
            Expr::Attribute { object, name } => {
                let ty = self.out.known.sure(self.out.types[object.index()]);
                let (Ty::Class(class) | Ty::Type(class)) = ty else { return false };
                let is_elsewhere = self.field_of_init(class, name).is_some()
                    || matches!(self.out.known.classes[class as usize].member(name), Some(Member::Shared(_)));
                if let Some((slot, _)) = self.slot_of(place).filter(|_| is_elsewhere) {
                    self.note(slot, found, self.tree.span(place));
                    return false;
                }
                let Ty::Class(_) = ty else { return false };
                let fields = &self.out.known.classes[class as usize].fields;
                let Some(index) = fields.iter().position(|field| field.name.sym == name) else { return false };
                let (slot, before) = (fields[index].name.at, fields[index].ty.unwrap_or(Ty::Unknown));
                let is_hidden = self.out.known.classes[class as usize].extras == Some(index as u32);
                if fields[index].declared.is_some() || is_hidden {
                    return false;
                }
                self.note(slot, found, self.tree.span(place));
                let all = self.out.known.blend(before, found).map_or(before, |both| both.0);
                self.out.known.classes[class as usize].fields[index].ty = Some(all);
                self.set_attribute(object, index, place, (all, found));
                true
            }
            Expr::Item { object, index } => {
                let ty = self.out.types[object.index()];
                if self.note_open_item(object, index, Some(found)) {
                    return ty == Ty::Unknown;
                }
                self.note_opened_put(object, value);
                let whole = self.whole_with(object, index, found);
                match self.out.known.kind(ty) {
                    Some(_) if !self.out.is_slice(self.tree, index) => self.note_whole(object, whole),
                    None if ty == Ty::Unknown => {
                        let is_weak = self.out.types[index.index()] == Ty::Unknown;
                        self.hint_at(object, whole, is_weak);
                    }
                    _ => return false,
                }
                true
            }
            _ => false,
        }
    }

    /// `place op= value`
    pub(crate) fn change_untyped(&mut self, place: ExprId, op: BinaryOp, value: ExprId) {
        if op == BinaryOp::Add && self.note_open_change(place, value) {
            return;
        }
        let (left, right) = (self.out.types[place.index()], self.out.types[value.index()]);
        self.hint_both(place, value, Some(op));
        let sides = ((left, self.tree.span(place)), (right, self.tree.span(value)));
        if let Some(ty) = self.mixed_arithmetic(op, sides.0, sides.1, value) {
            self.put_type(place, ty);
        } else if self.special_change(op, left, value, right).is_none()
            && let Some(all) = self.out.known.added(left, right)
        {
            self.note_whole(place, all);
        }
    }

    fn put_type(&mut self, place: ExprId, ty: Ty) {
        match self.tree[place] {
            Expr::Attribute { .. } => {
                if let Some((slot, _)) = self.slot_of(place) {
                    self.note(slot, ty, self.tree.span(place));
                }
            }
            // An object of a class stays what it is.
            Expr::Item { object, .. } if matches!(self.out.types[object.index()], Ty::Class(_)) => {}
            Expr::Item { object, index } => {
                let whole = self.whole_with(object, index, ty);
                self.note_whole(object, whole);
            }
            _ => {}
        }
    }

    /// What a name or an attribute stands for, and the number of the variable, if it is one of
    /// this function.
    pub(crate) fn slot_of(&self, id: ExprId) -> Option<(Slot, Option<u32>)> {
        match self.tree[id] {
            Expr::Name(sym) => self.slot_of_name(sym),
            // The item of a comprehension, which its names take apart.
            Expr::Each { target, .. } => self.slot_of_name(target.sym),
            Expr::Attribute { object, name } => {
                let ty = self.out.known.sure(self.out.types[object.index()]);
                let (Ty::Class(class) | Ty::Type(class)) = ty else { return None };
                if let Some(field) = self.field_of_init(class, name) {
                    return Some((field.name.at, None));
                }
                let class = &self.out.known.classes[class as usize];
                if let Some(Member::Shared(number)) = class.member(name) {
                    let of_module = self.current.is_some();
                    let all = if of_module { &self.out.module } else { &self.variables };
                    return Some((self.slot_of_variable(all.get(number as usize)?), None));
                }
                let field = class.fields.iter().find(|field| field.name.sym == name)?;
                Some((field.name.at, None))
            }
            _ => None,
        }
    }

    /// The attribute behind a property of an enum, if its `__init__` sets that.
    fn field_of_init(&self, class: u16, name: Sym) -> Option<&crate::types::Field> {
        let function = self.out.known.classes[class as usize].method(name)?;
        let &(_, class, name) = self.tree.set_by_init.iter().find(|set| set.0 == function)?;
        self.out.known.classes[class as usize].fields.iter().find(|field| field.name.sym == name)
    }

    pub(super) fn slot_of_name(&self, sym: Sym) -> Option<(Slot, Option<u32>)> {
        match self.locals.resolve(&self.out.scope, sym) {
            Use::Global(number) if self.current.is_some() => {
                Some((self.slot_of_variable(&self.out.module[number as usize]), None))
            }
            Use::Local(number) | Use::Global(number) => {
                Some((self.slot_of_variable(&self.variables[number as usize]), Some(number)))
            }
            _ => None,
        }
    }
}

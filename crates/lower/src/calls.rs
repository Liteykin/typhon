//! Calls: of the program's own functions, of built-in ones, and `print`.

use crate::build::{Builder, Mutations, Options, Scope, Sources, What};
use crate::forms::full_name;
use crate::generators::{Consumer, Turn};
use crate::lists::Source;
use crate::text::Piece;
use typhon_check::{Ty, Use};
use typhon_ir::*;
use typhon_syntax::{Arg, Builtin, CompareOp, Expr, ExprId, Given, Like, List as Range, Name, Param, Sym};

/// Functions up to this many expressions are put in place of the call.
const SMALL: u32 = 40;
/// How many calls deep that goes, and how large the function around them may get.
const DEEPEST: u32 = 6;
const LARGEST: usize = 20_000;
/// The same for code that only runs once. In place, it knows its values, which is worth something
/// in a small program. In a long one, it would be compiled again after every change. What a module
/// does when it is imported doesn't count, or strict mode would prove less after each `import`.
const LARGEST_ONCE: usize = 1_000;
/// How much code a single call may add, with everything that is put in place inside of it. Without
/// that, a few levels of small functions that each call several others multiply.
const ROOM: usize = 400;
/// The same for functions that call themselves. A few steps at once save most calls.
const STEPS: usize = 3;
const LARGEST_RECURSIVE: usize = 200;

/// Whose parameters get values. The checker doesn't know that a data class has an `__init__`.
#[derive(Clone, Copy)]
pub enum Callee {
    Function(u32),
    Init(u16),
}

impl Builder<'_, '_, '_> {
    pub fn call(&mut self, id: ExprId, callee: Sym, args: Range) -> Option<Val> {
        let tree = self.program.tree;
        let args = &tree.args[args.range()];
        match self.locals.resolve(&self.program.checked.scope, callee) {
            Use::Function(function) => {
                let before = self.passed.len();
                let values =
                    self.arguments(Callee::Function(function), tree.params(&tree.functions[function as usize]), args);
                let result = self.call_function(function, &values);
                for (call, view) in self.passed.split_off(before) {
                    if call == id && self.reachable {
                        let viewed = self.program.checked.viewed.as_ref().expect("the program has some");
                        self.call_function(viewed.passed, &[view]);
                    }
                }
                result
            }
            Use::Local(_) | Use::Global(_) => {
                let value = self.read(Name { sym: callee, at: tree.span(id).lo });
                if self.is_shared(callee) {
                    self.not_none(value, Failure::NoneItems, "'NoneType' object is not callable");
                }
                self.call_value(id, value, args)
            }
            Use::Builtin(builtin @ (Builtin::Len | Builtin::Abs | Builtin::Int | Builtin::Float))
                if let Some(Ty::Class(class)) = args.first().map(|arg| self.program.checked.ty(arg.value)) =>
            {
                Some(self.own_number(class, Sym::asked_by(builtin), args[0].value))
            }
            Use::Builtin(Builtin::Int | Builtin::Float | Builtin::Bool) if args.is_empty() => {
                Some(self.zero(self.program.ty(id)))
            }
            Use::Builtin(Builtin::Str) if args.is_empty() => Some(self.literal_text("")),
            Use::Class(class) if self.program.tree.classes[class as usize].like == Like::Dict => {
                Some(self.new_record(self.program.ty(id), args))
            }
            Use::Class(class) => Some(self.construct(id, class, args)),
            Use::Builtin(Builtin::IsInstance) => Some(self.instance_test(args)),
            // Its base gets asked for the built-in type that it stands for.
            Use::Builtin(Builtin::Super) => Some(self.behind_super(id)),
            Use::Builtin(Builtin::Print) => {
                self.print(args);
                None
            }
            Use::Builtin(
                builtin @ (Builtin::Len
                | Builtin::List
                | Builtin::Tuple
                | Builtin::Bytes
                | Builtin::ByteArray
                | Builtin::Sorted
                | Builtin::Sum
                | Builtin::All
                | Builtin::Any),
            ) => Some(self.list_builtin(id, builtin, args)),
            Use::Builtin(Builtin::Dict | Builtin::Set) => {
                Some(self.map_of(self.program.ty(id), args.first().map(|arg| arg.value)))
            }
            Use::Builtin(builtin @ (Builtin::Min | Builtin::Max)) => Some(self.best_call(id, builtin, args)),
            Use::Builtin(Builtin::AssertType) => Some(self.value(args[0].value)),
            // Whatever `iter` does here was written out by the checker.
            Use::Builtin(Builtin::Begin) => Some(self.value(args[0].value)),
            Use::Builtin(Builtin::Cast) => Some(self.cast(args[1].value, self.program.checked.ty(id))),
            Use::Builtin(Builtin::Next) => Some(self.next(id, args)),
            Use::Builtin(Builtin::Type) => Some(self.type_of(args[0].value)),
            Use::Builtin(Builtin::Named) => Some(self.detail_of_type(args)),
            Use::Builtin(Builtin::Below) => Some(self.subclass_test(args[0].value, args[1].value)),
            Use::Builtin(Builtin::Hash) => Some(self.hash(args[0].value)),
            Use::Builtin(Builtin::Id) => {
                let (value, ty) = (self.value(args[0].value), self.program.checked.ty(args[0].value));
                let Ty::Union(_) = ty else { return Some(self.routine(Routine::PlaceOf, &[value], Type::Int)) };
                self.by_type(value, ty, &mut |b, found| {
                    let (object, _) = found.expect("the checker rejects `None`");
                    Some(b.routine(Routine::PlaceOf, &[object], Type::Int))
                })
            }
            Use::Builtin(
                builtin @ (Builtin::Str
                | Builtin::Repr
                | Builtin::Ascii
                | Builtin::Format
                | Builtin::Ord
                | Builtin::Chr
                | Builtin::Hex
                | Builtin::Oct
                | Builtin::Bin
                | Builtin::Input),
            ) => Some(self.text_builtin(id, builtin, args)),
            Use::Builtin(Builtin::Bool) => Some(self.truth_of_whole(args[0].value)),
            Use::Builtin(builtin) => {
                let values: Vec<Val> = args.iter().map(|a| self.value(a.value)).collect();
                Some(self.builtin(builtin, &values, self.program.ty(id)))
            }
            _ => unreachable!("the checker rejects other calls"),
        }
    }

    /// The value of each parameter, in their order.
    pub fn arguments(&mut self, callee: Callee, params: &[Param], args: &[Arg]) -> Vec<Val> {
        let mut given = self.given(callee, params, args);
        self.names_fit(callee, params, &given, None);
        for index in 0..params.len() {
            if given[index].is_none() {
                let default = params[index].default.map(|default| self.value_of_default(default));
                given[index] = Some(self.left_out(params, index, given[params.len() - 1], default));
            }
        }
        self.options = None;
        given.into_iter().flatten().collect()
    }

    /// The value of a default. If that is a call, what is after its own `**` is something else.
    pub fn value_of_default(&mut self, default: ExprId) -> Val {
        let around = (self.options.take(), self.unpacked);
        let value = self.value(default);
        (self.options, self.unpacked) = around;
        value
    }

    /// The same for those that aren't left out.
    pub fn given(&mut self, callee: Callee, params: &[Param], args: &[Arg]) -> Vec<Option<Val>> {
        if let (Callee::Function(function), Some(Given::All)) = (callee, params.last().map(|param| param.given)) {
            let (own, more) = args.split_at(params.len() - 1);
            let mut values: Vec<Option<Val>> = own.iter().map(|arg| Some(self.argument(arg.value))).collect();
            let signature = &self.program.checked.signatures[function as usize];
            let all = self.program.checked.known.parts(*signature.params.last().expect("it has this one"));
            let more = self.all_arguments(signature.like, all.expect("it is a tuple"), more);
            values.push(Some(self.whole_of(function, &more)));
            return values;
        }
        self.sources.push(Sources::default());
        let (mut values, list) = self.written(callee, params, args);
        let last = self.sources.last_mut().expect("it was just pushed");
        last.is_ready = true;
        if last.sources.is_empty() {
            self.sources.pop();
        }
        if let Some(list) = list {
            self.names_fit(callee, params, &values, Some(list));
            self.give_items(callee, params, list, &mut values);
        }
        if params.last().is_some_and(|param| param.name.sym == Sym::FORM)
            && let Some(&form) = args.last().and_then(|arg| self.program.checked.forms.get(&arg.value))
        {
            values[params.len() - 1] = Some(self.int(form));
        }
        values
    }

    /// What the function goes over whose arguments were just computed.
    pub fn take_sources(&mut self) -> Vec<(Sym, Source)> {
        self.sources.pop_if(|given| given.is_ready).map_or(vec![], |given| given.sources)
    }

    /// The values of all that are written out, and a list for those from some place on.
    fn written(&mut self, callee: Callee, params: &[Param], args: &[Arg]) -> (Vec<Option<Val>>, Option<(Val, usize)>) {
        let tree = self.program.tree;
        let mut values = vec![None; params.len()];
        let rest = params.iter().position(|p| matches!(p.given, Given::Rest | Given::Parts));
        let (unnamed, named) = args.split_at(args.iter().take_while(|a| a.name.is_none()).count());
        let (mut place, mut list) = (0, None);
        let mut singles = unnamed.iter();
        while rest != Some(place)
            && list.is_none()
            && let Some(arg) = singles.next()
        {
            if let Expr::Spread(items) = tree[arg.value]
                && let Ty::List(_) = self.program.checked.ty(arg.value)
            {
                list = Some((self.as_items(items, self.program.ty(arg.value)), place));
            } else if let Expr::Spread(items) = tree[arg.value] {
                for value in self.parts_of(items) {
                    values[place] = Some(value);
                    place += 1;
                }
            } else {
                values[place] = Some(self.argument_for(&params[place], arg.value));
                place += 1;
            }
        }
        if let (Some(rest), None) = (rest, list) {
            let ids: Vec<ExprId> = singles.map(|arg| arg.value).collect();
            let ty = self.program.type_of_param(&params[rest]);
            values[rest] = Some(match params[rest].given {
                Given::Parts => {
                    let mut parts = vec![];
                    for id in ids {
                        match tree[id] {
                            Expr::Spread(items) => parts.extend(self.parts_of(items)),
                            _ => parts.push(self.argument(id)),
                        }
                    }
                    self.tuple(ty, &parts)
                }
                _ => self.literal(ty, &ids),
            });
        }
        let others = params.last().filter(|p| p.given == Given::Others);
        let by_name = |arg: &Arg| {
            let name = arg.name.expect("these have one");
            let is_it = |p: &Param| {
                (others.is_none() || matches!(p.given, Given::ByPlaceOrName | Given::ByName))
                    && tree.symbols.look_same(p.name.sym, name.sym)
            };
            params.iter().position(is_it)
        };
        let Some(others) = others else {
            let mut options = None;
            for arg in named {
                if arg.name.is_some_and(|name| name.sym == Sym::OTHERS) {
                    options = Some(self.list_value(arg.value));
                    continue;
                }
                let position = by_name(arg).expect("the checker matched the names");
                values[position] = Some(self.argument_for(&params[position], arg.value));
            }
            if let Some(options) = options {
                for name in named.iter().filter_map(|arg| arg.name).filter(|name| name.sym != Sym::OTHERS) {
                    self.only_once(callee, options, name, true);
                }
            }
            self.options = options.map(|map| Options { map, fits: false });
            return (values, list);
        };
        // All others go into a new dictionary.
        let more: Vec<&Arg> = named.iter().filter(|arg| by_name(arg).is_none()).collect();
        let spread = more.iter().position(|arg| arg.name.is_some_and(|name| name.sym == Sym::OTHERS));
        let map = self.new_map(self.program.type_of_param(others), more.len() as i64);
        let mut count = 0;
        for arg in named {
            if let Some(position) = by_name(arg) {
                values[position] = Some(self.argument(arg.value));
            } else if Some(count) == spread {
                let names = more[..count].iter().filter_map(|arg| arg.name);
                self.unpack_into(
                    callee,
                    map,
                    arg.value,
                    names.chain(named.iter().filter_map(|arg| arg.name.filter(|_| by_name(arg).is_some()))),
                );
                count += 1;
            } else {
                let name = arg.name.expect("these have one");
                let value = self.side(arg.value);
                let key = self.literal_text(tree.name(name));
                if spread.is_some_and(|spread| spread < count) {
                    self.only_once(callee, map, name, true);
                }
                self.set_key(map, key, value);
                count += 1;
            }
        }
        if spread.is_some() {
            self.unpacked = Some(map);
            for (param, _) in params[..place.min(params.len())].iter().zip(0..place) {
                if param.given == Given::ByPlaceOrName {
                    self.only_once(callee, map, param.name, false);
                }
            }
        }
        *values.last_mut().expect("there is one") = Some(map);
        if spread.is_some() {
            self.has_needed(callee, params, (&values, list), map);
        }
        (values, list)
    }

    /// Adds what `**id` has to the named arguments, none of which can be in there.
    fn unpack_into(&mut self, callee: Callee, map: Val, id: ExprId, names: impl Iterator<Item = Name>) {
        let more = self.list_value(id);
        for name in names {
            self.only_once(callee, more, name, true);
        }
        self.merge(map, more, self.program.tree.span(id));
    }

    /// The file of a function, and its name in messages.
    fn about(&self, callee: Callee) -> (u32, String) {
        let tree = self.program.tree;
        match callee {
            Callee::Function(function) => (tree.functions[function as usize].file, self.program.full_name(function)),
            Callee::Init(class) => {
                let class = &tree.classes[class as usize];
                (class.file, format!("{}.__init__", tree.name_of_class(class.name)))
            }
        }
    }

    /// Python wants each argument only once.
    fn only_once(&mut self, callee: Callee, map: Val, name: Name, by_name: bool) {
        let tree = self.program.tree;
        let (file, function) = self.about(callee);
        let name = tree.name(name);
        let text = if by_name {
            let function = full_name(tree, file, &function);
            format!("{function}() got multiple values for keyword argument '{name}'")
        } else {
            format!("{function}() got multiple values for argument '{name}'")
        };
        let (key, text) = (self.literal_text(name), self.text(text));
        let holds = self.contains_key(key, map, false);
        self.emit(Op::Check(holds, Failure::GivenTwice, Some(text)), Type::Nothing);
    }

    /// What a parameter gets without an argument of its own: the default, unless it is in what
    /// `**` gives to it or to the `others`.
    pub fn left_out(&mut self, params: &[Param], index: usize, others: Option<Val>, default: Option<Val>) -> Val {
        let (param, all) = (&params[index], params.last());
        if let Some(options) = self.options.filter(|_| param.takes_name()) {
            let key = self.literal_text(self.program.tree.name(param.name));
            let ty = self.program.type_of_param(param);
            return self.option(options.map, key, ty, default);
        }
        let Some(map) = others.filter(|_| others == self.unpacked && param.takes_name()) else {
            return default.expect("the checker counted the arguments");
        };
        let key = self.literal_text(self.program.tree.name(param.name));
        let ty = self.program.type_of_param(param);
        let Some(default) = default else {
            // A test before this made sure that it is there.
            let value = self.take_value(map, key);
            let found = self.program.ty_of_param(all.expect("its map comes from there"));
            let found = self.program.checked.known.entry(found).map_or(Ty::Unknown, |entry| entry.1);
            return self.cast_value(value, found, self.program.ty_of_param(param), Failure::OtherOption);
        };
        if self.value_type(map) == ty {
            return self.take_or(map, key, ty, (Some(default), None));
        }
        let holds = self.contains_key(key, map, false);
        self.check(holds, Failure::OtherOption);
        default
    }

    /// Something that the function goes over once has no value of its own.
    fn argument_for(&mut self, param: &Param, id: ExprId) -> Val {
        if !self.program.checked.sources.contains(&id) {
            return self.argument(id);
        }
        let source = match self.program.checked.iterators.get(&id) {
            Some(&iteration) => Source::Object(self.list_value(id), iteration),
            None => self.source(id),
        };
        let source = self.bind(source);
        let given = self.sources.last_mut().expect("the arguments of a call are being computed");
        given.sources.push((param.name.sym, source));
        self.zero(self.program.type_of_param(param))
    }

    /// Computes what Python computes before it calls a function with a generator.
    fn bind(&mut self, source: Source) -> Source {
        match source {
            Source::Zip(ty, parts) => Source::Zip(ty, parts.into_iter().map(|part| self.bind(part)).collect()),
            Source::Each(id) => {
                self.give_sets_a_value(id);
                let function = self.function_of(id).map(|function| (function, self.value(function)));
                let first = self.first_source(id, None);
                Source::Bound { id, function, first: Box::new(self.bind(first)), turns: self.turns.len() }
            }
            Source::Counted(ty, first, items) => Source::Counted(ty, first, Box::new(self.bind(*items))),
            source => source,
        }
    }

    pub fn argument(&mut self, id: ExprId) -> Val {
        let checked = self.program.checked;
        if checked.as_texts.contains(&id) {
            let path = self.value(id);
            return self.text_of_path(path, checked.ty(id));
        }
        if let Some(&wanted) = checked.as_bytes.get(&id) {
            let buffer = self.value(id);
            return self.bytes_of_buffer(buffer, checked.ty(id), wanted);
        }
        match checked.as_lists.get(&id) {
            Some(&list) => {
                let list = self.program.forms.machine(checked, Some(list));
                if let Ty::Maybe(_) = checked.ty(id) {
                    let text = self.value(id);
                    let is_none = self.is_none(text, true);
                    return self.either(is_none, |b| b.emit(Op::Null, list), |b| b.as_list(list, &Source::List(text)));
                }
                if !matches!(checked.ty(id), Ty::Tuple(_)) {
                    return self.as_items(id, list);
                }
                let whole = self.value(id);
                let count = self.tuple_parts(self.f.ty(whole)).map_or(0, <[Type]>::len);
                let parts: Vec<Val> = (0..count).map(|index| self.field(whole, index as u32)).collect();
                self.list_of(list, &parts)
            }
            None => self.value(id),
        }
    }

    pub fn call_function(&mut self, function: u32, values: &[Val]) -> Option<Val> {
        if !self.is_measured() || self.program.is_of_library(function) {
            return self.call_plainly(function, values);
        }
        let values: Vec<Val> = values.iter().map(|&value| self.hide(value)).collect();
        let result = self.call_plainly(function, &values);
        if let Some(value) = result.filter(|_| self.reachable) {
            self.keep(value);
        }
        result
    }

    /// Fits an argument for a function of the library. They take an `int | float` for a float, and
    /// a bool for a whole number.
    fn fit_for_library(&mut self, value: Val, ty: Type) -> Val {
        let have = self.f.ty(value);
        match ty {
            _ if have == ty => value,
            Type::Float if self.is_union(value) => self.each_number(value, ty, &mut |b, value| b.float(value)),
            Type::Int if have == Type::Bool => self.widen(value),
            _ if self.is_union(value) && self.is_maybe(ty) == Some(Type::Float) => {
                let is_there = self.is_none(value, false);
                let number = |b: &mut Self| {
                    let number = b.each_number(value, Type::Float, &mut |b, value| b.float(value));
                    b.fit(number, ty)
                };
                self.either(is_there, number, |b| b.zero(ty))
            }
            _ if self.has_mixed_numbers(have, ty) => {
                let parts = |b: &mut Self| {
                    let wanted = b.tuple_parts(ty).expect("it has numbers in it").to_vec();
                    let part = |(index, &ty): (usize, &Type)| {
                        let part = b.field(value, index as u32);
                        b.fit_for_library(part, ty)
                    };
                    let parts: Vec<Val> = wanted.iter().enumerate().map(part).collect();
                    b.tuple(ty, &parts)
                };
                if !have.is_ref() {
                    return parts(self);
                }
                let is_there = self.is_none(value, false);
                self.either(is_there, parts, |b| b.zero(ty))
            }
            _ => self.fit(value, ty),
        }
    }

    /// Whether a tuple has an `int | float` where another one of the same length has a float.
    fn has_mixed_numbers(&self, have: Type, wanted: Type) -> bool {
        let (Some(have), Some(wanted)) = (self.tuple_parts(have), self.tuple_parts(wanted)) else { return false };
        let is_mixed = |(&have, &wanted): (&Type, &Type)| {
            wanted == Type::Float && self.choices(have).is_some() || self.has_mixed_numbers(have, wanted)
        };
        have.len() == wanted.len() && have.iter().zip(wanted).any(is_mixed)
    }

    fn call_plainly(&mut self, function: u32, values: &[Val]) -> Option<Val> {
        let sources = self.take_sources();
        let signature = &self.program.whole.signatures[function as usize];
        let is_library = self.program.is_of_library(function);
        let fit = |(&value, &ty)| if is_library { self.fit_for_library(value, ty) } else { self.fit(value, ty) };
        let values: Vec<Val> = values.iter().zip(&signature.params).map(fit).collect();
        if self.program.is_generator(function) {
            return Some(self.keep_generator(function, &values));
        }
        if !sources.is_empty() {
            return self.inline(function, &values, sources);
        }
        let callee = &self.program.tree.functions[function as usize];
        if callee.remarks.is_native {
            return self.call_native(function, &values);
        }
        let small = callee.exprs.1 - callee.exprs.0 <= SMALL && self.scope.depth < DEEPEST;
        let small = small && self.scope.room.is_none_or(|room| self.f.ops.len() < room);
        let small = small && !self.program.has_try(function) && !callee.remarks.never_ends && !self.is_rare;
        // An exception that leaves it takes these along.
        let small = small && !self.program.keeps_ending(function) && self.program.limits_of(function).is_none();
        let runs_once = self.is_module && self.loops.is_empty();
        let room = match self.program.recursive[function as usize] {
            false if runs_once => self.f.ops.len() - self.imported.unwrap_or(0) < LARGEST_ONCE,
            false => self.f.ops.len() < LARGEST,
            true => self.f.ops.len() < LARGEST_RECURSIVE && self.steps(function) < STEPS,
        };
        if small && room {
            return self.inline(function, &values, vec![]);
        }
        let returns = signature.returns;
        let args = self.list(&values);
        let result = self.emit(Op::Call(function, args), returns.unwrap_or(Type::Nothing));
        if self.program.layouts().len() > 1 {
            self.forget_some(self.program.objects.changes(function), &[]);
        }
        returns.map(|_| result)
    }

    /// Calls the routine of the runtime that a function of the library stands for.
    fn call_native(&mut self, function: u32, values: &[Val]) -> Option<Val> {
        let returns = self.program.whole.signatures[function as usize].returns;
        let plain = match self.program.name(function) {
            "FloatRoot" => Unary::Root,
            "FloatFloor" => Unary::Floor,
            "RefuseValue" => return self.refuse(values, Failure::WrongValue),
            "RefuseZero" => return self.refuse(values, Failure::DivideByZero),
            "RefuseLarge" => return self.refuse(values, Failure::BeyondRange),
            "RefuseLater" => return self.refuse(values, Failure::NotYet),
            "SetErrorText" => {
                self.set_error_text(values[0], values[1]);
                return None;
            }
            "RecursionLimit" => return Some(self.recursion_limit()),
            "RecursionDepth" => return Some(self.recursion_depth()),
            "SureLimit" => return Some(self.sure_limit()),
            "SetRecursionLimit" => {
                self.set_recursion_limit(values[0]);
                return None;
            }
            "Take" => return Some(self.take_item(values[0], values[1])),
            "Put" => {
                self.put_item(values[0], values[1], values[2]);
                return None;
            }
            "ObjectCopy" => {
                let checked = self.program.checked;
                let class = checked.known.class_number(checked.signatures[function as usize].params[0]);
                let method = class.and_then(|class| self.program.tree.copy_method(class.into()));
                return Some(self.twin_of(values[0], method));
            }
            // The same without asking its class, which wants to know what is in it.
            "ObjectTwin" => return Some(self.routine(Routine::ObjectCopy, &[values[0]], self.f.ty(values[0]))),
            name @ ("IteratorNext" | "GeneratorNext" | "IteratorStops" | "CoroutineNext" | "CoroutineStops"
            | "CoroutineLooks" | "AsyncStops")
                if let Some(&Ty::Class(class)) = self.program.checked.signatures[function as usize].params.first() =>
            {
                return Some(match name {
                    "IteratorNext" | "GeneratorNext" => self.next_kept_or_stop(values[0], class),
                    "CoroutineNext" => self.waits_next(values[0], class),
                    "CoroutineLooks" => self.looks_first(values[0], class),
                    _ => self.stops(values[0], class),
                });
            }
            "WeakObject" => return returns.map(|ty| self.routine(Routine::WeakObject, values, ty)),
            "CoroutineThrown" => return Some(self.take_thrown()),
            "CoroutineUnused" => {
                if let Some(&Ty::Class(class)) = self.program.checked.signatures[function as usize].params.first() {
                    self.complain_about(values[0], class);
                }
                return None;
            }
            "Blank" => return returns.map(|ty| self.zero(ty)),
            "Same" if returns == Some(self.f.ty(values[0])) => return Some(values[0]),
            "Same" => {
                let no = self.constant(crate::Constant::Bool(false));
                let text = self.literal_text("this value has another type in Python");
                self.refuse(&[no, text], Failure::NotYet);
                return returns.map(|ty| self.zero(ty));
            }
            "MathDomain" => {
                if !self.is_handled_quietly("ValueError") {
                    self.routine(Routine::MathDomain, values, Type::Nothing);
                    self.end(End::Never);
                }
                self.reachable = false;
                let dead = self.new_block();
                self.start_dead(dead);
                return None;
            }
            name => {
                let mut values = values.to_vec();
                if name == "JsonRead" {
                    let checked = self.program.checked;
                    let of = checked.known.item(checked.signatures[function as usize].params[1]);
                    let shape_of = |ty| match self.program.machine(Some(ty)) {
                        Type::Ref(shape) => shape.0,
                        _ => unreachable!("lists and dictionaries are objects"),
                    };
                    let form = checked.known.json_form(of.expect("the value goes into a list"), &shape_of);
                    values[2] = self.literal_text(form);
                }
                if let "JsonWrite" | "JsonStarts" = name {
                    let last = values.len() - 1;
                    values[last] = self.literal_text(self.program.classes_in_json());
                }
                if let "PickleWrite" | "PickleRead" = name {
                    let checked = self.program.checked;
                    let list = checked.signatures[function as usize].params[(name == "PickleRead") as usize];
                    let of = checked.known.item(list).expect("the value is in a list");
                    values[3] = self.literal_text(self.program.types_in_pickle(of));
                }
                if name == "PrettyWrite" {
                    values[5] = self.literal_text(self.program.classes_in_print());
                }
                if name == "PatternTake" {
                    let checked = self.program.checked;
                    let of = checked.known.item(checked.signatures[function as usize].params[5]);
                    let form = checked.known.form_of_groups(of.expect("the value goes into a list"));
                    values[6] = self.literal_text(form);
                }
                let routine = Routine::named(name).expect("the library only names routines");
                let result = self.call_routine(routine, &values, returns.unwrap_or(Type::Nothing));
                match name {
                    "JsonRead" | "JsonGoesOn" | "JsonTake" | "PickleRead" | "PatternUnpack" => {
                        self.forget(values[1], What::Part(Part::Length));
                    }
                    "JsonParts" => values[3..].iter().for_each(|&list| self.forget(list, What::Part(Part::Length))),
                    "PatternRead" => self.forget(values[2], What::Part(Part::Length)),
                    "PatternTake" => self.forget(values[5], What::Part(Part::Length)),
                    "FileWrite" => self.printed(),
                    _ => {}
                }
                return returns.map(|_| result);
            }
        };
        Some(self.emit(Op::Unary(plain, values[0]), Type::Float))
    }

    /// A copy of an object, and anything else as it is. Its class can have a method for that.
    fn twin_of(&mut self, value: Val, method: Option<u32>) -> Val {
        let ty = self.f.ty(value);
        match ty {
            Type::Ref(_) if let Some(method) = method => {
                let is_there = self.is_none(value, false);
                let copy = |b: &mut Self| b.call_function(method, &[value]).expect("it returns the new one");
                self.either(is_there, copy, |b| b.zero(ty))
            }
            Type::Ref(_) => self.routine(Routine::ObjectCopy, &[value], ty),
            // One of the parts is there, and the others are empty.
            Type::Value(shape) if self.is_union(value) || self.is_maybe(ty).is_some() => {
                let count = self.program.layouts()[shape.0 as usize].fields().len() as u32;
                let parts: Vec<Val> = (0..count).map(|index| self.field(value, index)).collect();
                let parts: Vec<Val> = parts.into_iter().map(|part| self.twin_of(part, method)).collect();
                self.group(shape, &parts)
            }
            _ => value,
        }
    }

    /// Fails with a text if something isn't so.
    fn refuse(&mut self, values: &[Val], failure: Failure) -> Option<Val> {
        let Op::Text(text) = self.f.op(values[1]) else { unreachable!("the library writes it out") };
        self.emit(Op::Check(values[0], failure, Some(text)), Type::Nothing);
        None
    }

    /// Adds code that only runs right before something fails.
    pub fn rarely<T>(&mut self, code: impl FnOnce(&mut Self) -> T) -> T {
        let before = std::mem::replace(&mut self.is_rare, true);
        let made = code(self);
        self.is_rare = before;
        made
    }

    /// How often a function is already around this point.
    fn steps(&self, function: u32) -> usize {
        let place = Some(self.place);
        let around = std::iter::successors(place, |p| self.f.frames[p.frame as usize].called);
        around.filter(|p| self.f.frames[p.frame as usize].function == function).count()
    }

    /// Where the code that a call here adds has to end.
    pub fn room(&self) -> usize {
        self.scope.room.unwrap_or(self.f.ops.len() + ROOM)
    }

    /// Puts the function's own code here. That saves the call, and what is known about
    /// the arguments helps to simplify the code. It goes over `sources` right where they are.
    fn inline(&mut self, function: u32, args: &[Val], sources: Vec<(Sym, Source)>) -> Option<Val> {
        self.check_call_of(function);
        let goes_over = !sources.is_empty();
        let mark = self.mark();
        let base = self.vars.len() as u32;
        let scope = Scope {
            function,
            base,
            tries: self.tries.len(),
            returns: Some(vec![]),
            depth: self.scope.depth + 1,
            room: Some(self.room()),
            sources,
            ..Scope::default()
        };
        let mut outer = std::mem::replace(&mut self.scope, scope);
        self.enter_variables(function);
        let before = self.place;
        self.f.frames.push(Frame { function: self.program.shown(function), called: Some(before), untold: None });
        let place = std::mem::replace(&mut self.place.frame, self.f.frames.len() as u32 - 1);
        // The next class of the object still needs what is after `**`, but no call in here.
        let after_stars = (self.options.take(), self.unpacked);
        self.enter_params(function, args);
        let around = self.selves.len();
        self.enter_self(function, args);
        if goes_over {
            // What it goes over belongs to the code around the call.
            let consumer = Consumer { scope: outer, place: before, tries: self.tries.len(), ..Consumer::default() };
            let mut turn = [Turn { body: &mut |_, _| unreachable!("it has no `yield`"), consumer, state: None }];
            self.take_turns(&mut turn, |b| b.body(function));
            let [Turn { consumer, .. }] = turn;
            outer = consumer.scope;
        } else {
            self.body(function);
        }
        self.selves.truncate(around);
        (self.options, self.unpacked) = after_stars;
        let made = if self.reachable { self.made(function) } else { None };
        self.place.frame = place;
        let mut returns = std::mem::replace(&mut self.scope, outer).returns.expect("set above");
        if self.reachable {
            returns.push((self.block, made));
        }
        self.stay(mark);
        self.vars.truncate(base as usize);
        self.re_enter();
        match returns[..] {
            [] => {
                // It never returns. The rest still needs a value to talk about.
                self.reachable = false;
                let dead = self.new_block();
                self.start_dead(dead);
                self.program.whole.signatures[function as usize].returns.map(|ty| self.zero(ty))
            }
            [(block, value)] if self.is_last(block) => {
                (self.block, self.reachable) = (block, true);
                value
            }
            _ => {
                let values: Vec<(Block, Val)> = returns.iter().filter_map(|r| Some((r.0, r.1?))).collect();
                if values.len() == returns.len() {
                    return Some(self.meet_with_value(&values));
                }
                self.meet_without_value(returns.iter().map(|r| r.0));
                None
            }
        }
    }

    /// Lets names refer to the variables of the current function again.
    pub fn re_enter(&mut self) {
        match self.program.checked.functions.get(self.scope.function as usize) {
            Some(variables) => self.locals.enter(variables),
            None => self.locals.clear(),
        }
        for &(name, number) in &self.scope.each {
            self.locals.shadow(name, number);
        }
    }

    /// `min(...)` or `max(...)`
    fn best_call(&mut self, id: ExprId, builtin: Builtin, args: &[Arg]) -> Val {
        let (tree, checked) = (self.program.tree, self.program.checked);
        // The answer is one of the values that get compared, unless there is a `key`.
        let has_key = args.iter().any(|arg| arg.name.is_some_and(|name| tree.name(name) == "key"));
        let class = checked.known.class_number(checked.ty(id)).filter(|_| !has_key);
        let before = std::mem::replace(&mut self.best_of, class);
        let best = if args.iter().any(|arg| matches!(tree[arg.value], Expr::Spread(_))) {
            self.best_of_spread(id, builtin, args)
        } else if args.iter().filter(|arg| arg.name.is_none()).count() == 1 {
            self.list_builtin(id, builtin, args)
        } else {
            let values: Vec<Val> = args.iter().map(|arg| self.value(arg.value)).collect();
            self.builtin(builtin, &values, self.program.ty(id))
        };
        self.best_of = before;
        best
    }

    fn builtin(&mut self, builtin: Builtin, args: &[Val], whole: Type) -> Val {
        let (first, ty) = (args[0], self.f.ty(args[0]));
        if let Builtin::Max | Builtin::Min = builtin {
            // Their type is the one of all, in case that some are of a union or can be `None` inside.
            let first = self.fit(first, whole);
            let best = args[1..].iter().fold(first, |best, &next| {
                let next = self.fit(next, whole);
                self.better(builtin, best, next)
            });
            self.let_go_of(args);
            return best;
        }
        if self.is_union(first) {
            return self.each_number(first, whole, &mut |b, first| {
                let args: Vec<Val> = std::iter::once(first).chain(args[1..].iter().copied()).collect();
                b.builtin(builtin, &args, whole)
            });
        }
        if matches!(builtin, Builtin::Int | Builtin::Float) && ty == Type::Text {
            return self.number_of_text(builtin, first, args.get(1).copied());
        }
        match builtin {
            Builtin::Float => self.float(first),
            Builtin::Round
                if let [value, places] = *args
                    && ty == Type::Float =>
            {
                let places = self.widen(places);
                self.call_routine(Routine::RoundTo, &[value, places], Type::Float)
            }
            Builtin::Int | Builtin::Round if ty == Type::Float => {
                let value = match builtin {
                    Builtin::Round => self.emit(Op::Unary(Unary::Nearest, first), Type::Float),
                    _ => first,
                };
                self.emit(Op::Unary(Unary::CheckedTruncate, value), Type::Int)
            }
            Builtin::Int | Builtin::Round => self.widen(first),
            Builtin::Abs if ty == Type::Float => self.emit(Op::Unary(Unary::Absolute, first), Type::Float),
            Builtin::Abs => {
                let value = self.widen(first);
                self.emit(Op::Unary(Unary::CheckedAbsolute, value), Type::Int)
            }
            _ => unreachable!("handled by the callers"),
        }
    }

    /// The larger or the smaller of two values. The first one wins a tie, as in Python.
    pub fn better(&mut self, builtin: Builtin, best: Val, next: Val) -> Val {
        let better = self.is_better(builtin, best, next);
        self.emit(Op::Select(better, next, best), self.f.ty(best))
    }

    pub fn is_better(&mut self, builtin: Builtin, best: Val, next: Val) -> Val {
        let order = if builtin == Builtin::Max { Order::Gt } else { Order::Lt };
        let ty = self.f.ty(best);
        if let Type::Ref(shape) | Type::Value(shape) = ty
            && let Some(class) = self.program.class_with(shape)
            && let name = if builtin == Builtin::Max { Sym::GT } else { Sym::LT }
            && let all = self.program.all_asked(class, self.best_of, name)
            && let Some(&(class, special)) = all.first()
        {
            // Then nobody knows here which of them it is.
            if all.len() > 1 {
                let no = self.constant(crate::Constant::Bool(false));
                let text = self.literal_text("finding the best of objects among others with another order");
                self.refuse(&[no, text], Failure::NotYet);
            }
            return self.operate(special, next, best, [Ty::Class(class); 2]);
        }
        if self.is_ordered(ty) {
            return self.order_tuples(order, next, best);
        }
        if ty == Type::Text || self.is_union(best) {
            return self.compare(if builtin == Builtin::Max { CompareOp::Gt } else { CompareOp::Lt }, next, best);
        }
        let (a, b) = if ty == Type::Bool { (self.widen(next), self.widen(best)) } else { (next, best) };
        self.emit(Op::Compare(order, a, b), Type::Bool)
    }

    /// Lets the program pass on what it has written, if that can go elsewhere.
    pub fn printed(&mut self) {
        if let Some(function) = self.program.printed.filter(|_| self.reachable) {
            self.call_function(function, &[]);
        }
    }

    /// Every argument is computed before anything is written.
    fn print(&mut self, args: &[Arg]) {
        let tree = self.program.tree;
        let (mut pieces, mut between) = (vec![], [None, None]);
        let mut ends = vec![];
        // What each `*items` adds, by its place in `ends`.
        let mut spread: Vec<(usize, Val)> = vec![];
        let is_spread = |arg: &Arg| arg.name.is_none() && matches!(tree[arg.value], Expr::Spread(_));
        let (mut file, mut flush, mut kept) = (None, None, vec![]);
        for (index, arg) in args.iter().enumerate() {
            if let Some(name) = arg.name {
                match tree.name(name) {
                    "file" => {
                        file = Some((self.class_of(arg.value), self.value(arg.value)));
                        continue;
                    }
                    "flush" => {
                        flush = Some(self.truth(arg.value));
                        continue;
                    }
                    _ => {}
                }
                let is_end = tree.name(name) == "end";
                let mut value = self.value_or_nothing(arg.value);
                if let (Some(given), Ty::Maybe(_)) = (value, self.program.checked.ty(arg.value)) {
                    let is_there = self.is_none(given, false);
                    let default = self.literal_text(if is_end { "\n" } else { " " });
                    value = Some(self.emit(Op::Select(is_there, given, default), Type::Text));
                }
                between[is_end as usize] = value;
                continue;
            }
            if let Expr::Spread(items) = tree[arg.value] {
                let is_first = args[..index].iter().all(is_spread);
                let is_only = is_first && args[index..].iter().all(|a| a.name.is_some() || is_spread(a));
                if let Some(&(_, texts)) = spread.last().filter(|_| is_only) {
                    self.add_texts(texts, items, self.program.checked.ty(arg.value));
                    continue;
                }
                // Joined with the separator, an empty text at one end stands for the arguments there.
                let texts = self.no_texts();
                let nothing = self.literal_text("");
                if !is_first {
                    self.append(texts, nothing);
                }
                self.add_texts(texts, items, self.program.checked.ty(arg.value));
                if is_first && !is_only {
                    self.append(texts, nothing);
                }
                spread.push((ends.len(), texts));
                pieces.push(Piece::Text(String::new()));
                ends.push(pieces.len());
                continue;
            }
            let is_last = args[index + 1..].iter().all(|a| self.is_quiet(a.value));
            match tree[arg.value] {
                Expr::Join(items) => self.pieces(items, is_last, &mut pieces),
                Expr::Fill { items, values, .. } if !self.program.ends => {
                    _ = self.filled(items, values, is_last, &mut pieces);
                }
                Expr::Str(text) => pieces.push(Piece::Text(tree.texts[text as usize].to_string())),
                _ => {
                    let value = self.value_or_nothing(arg.value);
                    kept.extend(value);
                    let ty = self.program.checked.ty(arg.value);
                    pieces.push(match value {
                        // `sep` and `end` show what is text without looking at it.
                        Some(value) if ty == Ty::Str => Piece::Value(value),
                        Some(value) => self.piece(value, ty, false),
                        None => Piece::Text("None".into()),
                    });
                }
            }
            ends.push(pieces.len());
        }
        let mut between =
            between.into_iter().zip([" ", "\n"]).map(|(value, default)| match value.map(|v| (v, self.f.op(v))) {
                Some((_, Op::Text(text))) => Err(self.f.texts[text as usize].clone()),
                Some((value, _)) => Ok(value),
                None => Err(default.to_string()),
            });
        let piece = |text: &Result<Val, String>| match text {
            Ok(value) => Piece::Value(*value),
            Err(text) => Piece::Text(text.clone()),
        };
        let (sep, end) = (between.next().expect("there are two"), between.next().expect("there are two"));
        for &(at, texts) in &spread {
            let sep = self.text_of(vec![piece(&sep)]);
            let all = self.call_routine(Routine::TextJoin, &[sep, texts], Type::Text);
            pieces[ends[at] - 1] = Piece::Same(all);
        }
        let is_spread = |at: usize| spread.iter().any(|s| s.0 == at);
        let has_sep = |at: usize| !is_spread(at) && !(0..at).all(is_spread);
        if let Some((class, _)) = file
            && !self.program.is_file(class)
        {
            // It sees every part on its own.
            let mut rest = pieces.into_iter();
            let mut parts = vec![];
            let mut from = 0;
            for (place, at) in ends.into_iter().enumerate() {
                parts.extend(has_sep(place).then(|| vec![piece(&sep)]));
                parts.push(rest.by_ref().take(at - from).collect());
                from = at;
            }
            parts.push(vec![piece(&end)]);
            parts.into_iter().for_each(|part| self.write_to(file, part));
        } else {
            for place in (1..ends.len()).rev().filter(|&place| has_sep(place)) {
                pieces.insert(ends[place - 1], piece(&sep));
            }
            pieces.push(piece(&end));
            self.write_to(file, pieces);
            self.printed();
        }
        if let Some(flush) = flush {
            self.only_if(flush, |b| match file {
                Some((class, file)) => {
                    let (name, _) =
                        b.program.checked.known.method_called(tree, class, "flush").expect("it was checked");
                    b.dispatch(class, name, file, &[]);
                }
                None => {
                    // No file at all stands for where `print` writes on its own.
                    let output = b.emit(Op::Null, Type::Object);
                    b.call_routine(Routine::FileFlush, &[output], Type::Nothing);
                }
            });
        }
        self.let_go_of(&kept);
    }

    fn no_texts(&mut self) -> Val {
        let checked = self.program.checked;
        self.literal(self.program.forms.machine(checked, checked.known.list_of_texts()), &[])
    }

    /// Adds what `str` makes of each item to a list.
    fn add_texts(&mut self, texts: Val, items: ExprId, ty: Ty) {
        let source = self.source(items);
        let own = vec![self.length_of_list(texts)];
        self.go_over(&source, &[], &Mutations { own, ..Mutations::default() }, &mut |b, item, _, _| {
            let piece = b.piece(item, ty, false);
            let text = b.text_of(vec![piece]);
            b.append(texts, text);
            vec![]
        });
    }

    /// Writes pieces to a file, or to where `print` writes on its own.
    fn write_to(&mut self, file: Option<(u16, Val)>, mut pieces: Vec<Piece>) {
        let Some((class, file)) = file else { return self.write(pieces) };
        // A method for the text of an object can write something too, which comes after this.
        if let Some(own) = pieces.iter().skip(1).position(|piece| matches!(piece, Piece::Own(_))) {
            let rest = pieces.split_off(own + 1);
            self.write_to(Some((class, file)), pieces);
            return self.write_to(Some((class, file)), rest);
        }
        let write = self.program.checked.known.method_called(self.program.tree, class, "write");
        let text = self.text_of(pieces);
        self.dispatch(class, write.expect("the checker found it").0, file, &[Some(text)]);
    }

    /// Runs code if a test holds. It sets no variables.
    pub fn only_if(&mut self, test: Val, code: impl FnOnce(&mut Self)) {
        if self.f.op(test) == Op::Bool(false) {
            return;
        }
        let (yes, after) = (self.new_block(), self.new_block());
        self.end(End::Branch(test, self.target(yes), self.target(after)));
        self.start(yes);
        code(self);
        if self.reachable {
            self.end(End::Jump(self.target(after)));
        }
        self.start(after);
    }

    pub fn text(&mut self, text: String) -> u32 {
        self.f.texts.push(text);
        self.f.texts.len() as u32 - 1
    }
}

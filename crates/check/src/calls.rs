//! Calls: which function, and whether the arguments fit.

use crate::dynamic::Need;
use crate::flow::ModuleCall;
use crate::inside::Native;
use crate::walk::Checker;
use crate::{Kind, SetMethod, Ty, Types, Use};
use typhon_abi::{Hook, Routine};
use typhon_base::{Diagnostic, Source, Span, listed};
use typhon_syntax::{
    Act, Arg, BinaryOp, Builtin, CompareOp, Detail, Expr, ExprId, Fact, Given, Gives, Item, Like, List, Name, Param,
    StmtKind, Sym, instead,
};

impl Checker<'_, '_> {
    #[inline]
    pub(crate) fn call(&mut self, id: ExprId, callee: Sym, args: List) -> Ty {
        let args = &self.tree.args[args.range()];
        if let Some(watcher) = self.runs_while_waiting(callee) {
            self.note_use(id, watcher);
        }
        let meant = match self.locals.resolve(&self.out.scope, callee) {
            Use::Class(class) => {
                self.members_for_class(class, args);
                self.maker(id, class, args).map_or(Use::Class(class), Use::Function)
            }
            meant => meant,
        };
        match meant {
            Use::Function(function) if let Some(ty) = self.call_again(id, function, args) => ty,
            Use::Function(function) => {
                if self.is_partial_by_name(function, args) {
                    return Ty::Unknown;
                }
                let remarks = &self.tree.functions[function as usize].remarks;
                if remarks.is_native && self.convert(function, args) {
                    return Ty::Unknown;
                }
                if remarks.never_ends && self.is_never(callee, args) {
                    self.out.endless.insert(id);
                    return Ty::None;
                }
                self.read_pattern(function, args);
                if self.is_rest_of_others(callee, args) {
                    return Ty::Unknown;
                }
                if self.clues.is_some() {
                    self.note_wrapped(None, id);
                }
                if let Some(ty) = self.asks_object(id, function, args) {
                    return ty;
                }
                if self.is_operator(id, function, args) {
                    return Ty::Unknown;
                }
                self.numbers_for(function, args, 0);
                if let Some(ty) = self.zip_of_iterators(id, function, args) {
                    return ty;
                }
                let function = self.version(id, function, args);
                self.begin_arguments(function, args);
                if self.source.timed_file().is_some() {
                    self.note_code(id, args);
                }
                if self.tree.functions[function as usize].generic.is_none() {
                    return self.call_known(id, function, args);
                }
                if self.has_versions(function) && self.are_vague(args) {
                    // Once their types are there, it may be another one.
                    return Ty::Unknown;
                }
                match self.generic_function(id, function, args, 0) {
                    Ok(function) => {
                        self.about = Some(Item::Function(function));
                        self.numbers_for(function, args, 0);
                        let ty = self.call_known(id, function, args);
                        self.about = None;
                        ty
                    }
                    Err(ty) => ty,
                }
            }
            Use::Builtin(builtin @ (Builtin::List | Builtin::Dict | Builtin::Set | Builtin::Tuple))
                if let Some(types) = self.tree.types_given(id) =>
            {
                self.out.types[id.index()] = self.builtin(id, builtin, args);
                let wanted = self.container_of(builtin, types);
                self.fit(id, wanted, None);
                wanted
            }
            Use::Builtin(builtin) => self.builtin(id, builtin, args),
            Use::Class(class) if self.tree.classes[class as usize].generic.is_some() => {
                let Some(class) = self.generic_class(id, class, args) else { return Ty::Unknown };
                self.about = Some(Item::Class(class.into()));
                let ty = self.construct(id, class, args);
                self.about = None;
                ty
            }
            Use::Class(class) if self.tree.classes[class as usize].like == Like::Dict => {
                self.new_record(id, class, args)
            }
            Use::Class(class) => self.construct(id, class, args),
            Use::Nothing if let Some(ty) = self.asks(id, callee, args) => ty,
            // `gettext.install` makes `_` a function everywhere.
            Use::Nothing if let Some(function) = self.installed(callee) => self.becomes_call_of(id, function, None),
            Use::Nothing => {
                for arg in args {
                    self.value(arg.value);
                }
                self.undefined(Name { sym: callee, at: self.tree.span(id).lo });
                Ty::Unknown
            }
            Use::Local(_) | Use::Global(_) if let Some(ty) = self.call_variable(id, callee, args) => ty,
            found @ (Use::Local(_) | Use::Global(_)) => {
                let variable = match (found, self.current) {
                    (Use::Global(i), Some(_)) => &self.out.module[i as usize],
                    (Use::Local(i) | Use::Global(i), _) => &self.variables[i as usize],
                    _ => unreachable!("both patterns are variables"),
                };
                let first = self.tree.name_span(variable.name());
                let title = format!("`{}` is a variable, so it can't be called", self.tree.symbols.name(callee));
                let problem = Diagnostic::new("E0205", title, self.callee_span(id), "");
                self.report(problem.also(first, "set here"));
                Ty::Unknown
            }
        }
    }

    /// `partial(f, b=1)`: in Python it takes any name, for the function that it calls.
    fn is_partial_by_name(&mut self, function: u32, args: &[Arg]) -> bool {
        let Some(label) = args.iter().find_map(|arg| arg.name) else { return false };
        let name = self.tree.functions[function as usize].name;
        if self.tree.name(name) != "partial" || !Source::is_library(self.source.file_of(name.at)) {
            return false;
        }
        args.iter().for_each(|arg| _ = self.value(arg.value));
        let span = self.tree.name_span(label);
        self.report(Diagnostic::unsupported("`partial` with an argument by name is", span));
        true
    }

    #[inline]
    pub(crate) fn call_known(&mut self, id: ExprId, function: u32, args: &[Arg]) -> Ty {
        self.note_call(id, function);
        self.note_pattern_call(id, function);
        self.arguments(id, function, args, 0);
        let code = &self.tree.functions[function as usize];
        if code.remarks.is_native && self.tree.name(code.name) == "ErrorLine" {
            self.shows_any();
        }
        if code.remarks.is_native
            && let Some(native) = Native::named(self.tree.name(code.name))
        {
            let at = self.asked_at(self.tree.span(id));
            let is_second = matches!(native, Native::WaitForJson | Native::ReadJson | Native::ReadPickle);
            let ty = self.out.types[args[is_second as usize].value.index()];
            let of = self.out.known.item(ty).filter(|_| native != Native::Copy).unwrap_or(ty);
            self.natives.push((at, of, native, self.current));
            match native {
                Native::ReadJson => self.learn_from_json(of),
                Native::WriteJson => self.note_written(id, of),
                Native::WaitForJson => self.learn_without_json(of),
                Native::WritePickle => self.learn_pickled(of),
                Native::ReadPickle => self.makes_pickled(of),
                Native::Pretty => {
                    self.can_show(id, of, true);
                    self.ask(id, of, Sym::REPR);
                }
                _ => {}
            }
            if let (Ty::Class(class), Native::Copy) = (self.out.known.sure(ty), native)
                && let Some(copy) = self.tree.copy_method(class as u32)
            {
                self.note_call(id, copy);
            }
        }
        self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown)
    }

    /// `name(...)`, for a variable with a function, or an object that has `__call__`.
    fn call_variable(&mut self, id: ExprId, name: Sym, args: &[Arg]) -> Option<Ty> {
        if self.clues.is_some() {
            self.note_wrapped_call(name, args);
        }
        let variable = match self.locals.resolve(&self.out.scope, name) {
            Use::Global(number) if self.current.is_some() => &self.out.module[number as usize],
            Use::Local(number) | Use::Global(number) => &self.variables[number as usize],
            _ => return None,
        };
        let known = &self.out.known;
        let can_be_called = |ty: Ty| known.is_function(ty) || known.can_be_called(ty);
        let is_possible = |ty: Ty| {
            known.alternatives(ty).into_iter().any(|ty| match ty {
                // A test can have found out that it is one of those below.
                Ty::Class(class) => known.family(class).any(|class| can_be_called(Ty::Class(class))),
                ty => can_be_called(ty),
            })
        };
        if variable.ty.is_some_and(|ty| ty != Ty::Unknown && !can_be_called(ty) && !is_possible(ty)) {
            return None;
        }
        let name = Name { sym: name, at: self.tree.span(id).lo };
        let declared = self.read(name);
        let ty = self.narrowed_name(name.sym, declared);
        Some(self.call_value(id, ty, args, self.callee_span(id)))
    }

    /// What can run while a function of the runtime waits for a file: whatever looks at signals.
    pub(crate) fn runs_while_waiting(&self, callee: Sym) -> Option<u32> {
        let Use::Function(watcher) = self.out.scope.get(self.tree.watcher?) else { return None };
        let routine = match self.out.scope.get(callee) {
            Use::Builtin(Builtin::Input) => Some(Routine::TextInput),
            Use::Function(function) => {
                let code = &self.tree.functions[function as usize];
                code.remarks.is_native.then(|| Routine::named(self.tree.name(code.name))).flatten()
            }
            _ => None,
        };
        routine.is_some_and(|routine| routine.hooks().contains(&Hook::Signal)).then_some(watcher)
    }

    /// Notes that an expression calls a function, and nothing else in its place.
    #[inline]
    pub(crate) fn note_call(&mut self, id: ExprId, callee: u32) {
        self.note_use(id, callee);
        if self.tree.functions[callee as usize].remarks.never_ends {
            self.out.endless.insert(id);
        }
        if self.tree.has_guards {
            self.note_guard(id, callee);
        }
    }

    /// Notes that a call of `timeit` runs the code in its text, and nothing else ever does.
    #[cold]
    fn note_code(&mut self, id: ExprId, args: &[Arg]) {
        if let Some(Expr::Name(name)) = args.last().map(|last| self.tree[last.value])
            && let Use::Function(function) = self.out.scope.get(name)
            && self.is_timed(function)
        {
            self.note_use(id, function);
        }
    }

    /// Reports a call of something that the library only has to say that it isn't supported yet.
    /// After a semicolon, it says what does the same.
    #[cold]
    fn refused(&mut self, id: ExprId, callee: u32) {
        let span = self.tree.span(id);
        let first = self.tree.functions[callee as usize].body.0;
        if self.source.is_built_in(span) {
            return;
        }
        let Some(text) = self.tree.refusal(first) else { return };
        let (what, help) = text.split_once("; ").map_or((text, None), |(what, help)| (what, Some(help)));
        let problem = Diagnostic::unsupported(what.trim_end_matches(" not supported yet"), span);
        self.report(match help {
            Some(help) => problem.help(help.to_string()),
            None => problem,
        });
    }

    /// Notes that an expression can call a function.
    #[inline]
    pub(crate) fn note_use(&mut self, id: ExprId, callee: u32) {
        self.need_helper(callee);
        if self.tree.functions[callee as usize].remarks.is_refused {
            self.refused(id, callee);
        }
        if !self.lessons.operators.is_empty()
            && let Some(&method) = self.lessons.operators.get(&id)
        {
            self.only_plain(id, method);
        }
        if !self.flow.facts.is_empty() {
            self.flow.hidden.push((id, Some(callee)));
        }
        if Types::is_each(self.out.signatures[callee as usize].returns) {
            self.generator_calls.add(id, callee);
        }
        let Some(function) = self.current else {
            if self.flow.reachable {
                let is_tried = self.tries > 0;
                let by_value = self.is_picked;
                self.module_calls.push(ModuleCall { callee, at: self.at, expr: id, is_tried, by_value });
            }
            return;
        };
        if self.is_picked {
            self.by_value.insert((function, callee));
        }
        if self.tries > 0 && std::mem::replace(&mut self.seen_tried[callee as usize], function + 1) != function + 1 {
            self.out.tried.call(callee);
        }
        if std::mem::replace(&mut self.seen_calls[callee as usize], function + 1) != function + 1 {
            self.out.calls.call(callee);
        }
    }

    /// Almost every call names no argument and gives them all, with the right types. The first
    /// `skip` parameters aren't written as arguments.
    #[inline]
    pub(crate) fn arguments(&mut self, id: ExprId, function: u32, args: &[Arg], skip: usize) {
        if let Some(like) = self.tree.functions[function as usize].remarks.forwards {
            let code = &self.tree.functions[function as usize];
            self.note_odd_call(id, like, args, self.tree.params(code).len() - skip);
        }
        let params = self.out.signatures[function as usize].params.get(skip..).unwrap_or_default();
        let fits = |(arg, wanted): (&Arg, &Ty)| arg.name.is_none() && self.out.types[arg.value.index()] == *wanted;
        let written = &self.tree.functions[function as usize];
        let any_place = |p: &Param| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace);
        let simple = self.clues.is_none()
            && self.mixes.is_empty()
            && !self.tree.has_literals
            && !self.has_own_views
            && args.len() == params.len()
            && args.iter().zip(params).all(fits)
            && !params.contains(&Ty::Unknown)
            && self.tree.params(written).last().is_none_or(any_place);
        if self.tree.params(written).last().is_some_and(|param| param.given == Given::All) {
            return self.arguments_for_all(id, function, args, skip);
        }
        if !simple {
            let (wanted, callee) = (params.to_vec(), &self.tree.functions[function as usize]);
            let params = self.tree.params(callee).get(skip..).unwrap_or_default();
            let before = self.enter_callee(function);
            self.match_arguments(id, callee.name, params, &wanted, args);
            self.leave_callee(before);
            self.defaults_are_known(function, params, args);
        }
        self.note_form(&self.tree.functions[function as usize], args);
    }

    #[inline(never)]
    pub(crate) fn match_arguments(&mut self, id: ExprId, callee: Name, params: &[Param], types: &[Ty], args: &[Arg]) {
        let tree = self.tree;
        self.note_call_with(params);
        self.note_site(id, callee);
        let here = tree.name_span(callee);
        // Making an object calls `__init__`, but the program only says the name of the class.
        let name = match tree[id] {
            Expr::Call { callee: class, .. } if callee.sym == Sym::DUNDER_INIT => tree.symbols.name(class),
            _ => tree.name(callee),
        };
        let mut given = vec![false; params.len()];
        let count = args.iter().take_while(|a| a.name.is_none()).count();
        let places =
            params.iter().take_while(|p| !matches!(p.given, Given::ByName | Given::Others | Given::Here)).count();
        let rest = params.iter().position(|p| p.given == Given::Rest);
        let several = params.iter().position(|p| p.given == Given::Parts);
        let (mut position, mut first_extra) = (0, None);
        let mut misspelled = false;
        let mut from_list = 0..0;
        for (number, arg) in args[..count].iter().enumerate() {
            if let Some(rest) = rest.filter(|&rest| position >= rest) {
                given[rest] = true;
                let item = self.out.known.item(types[rest]).unwrap_or(Ty::Unknown);
                if let Some(view) = self.view_of(&params[rest])
                    && !matches!(tree[arg.value], Expr::Spread(_))
                {
                    self.view_argument(id, &params[rest], view, item, arg.value);
                    continue;
                }
                let mut found = self.value_or_items(arg.value);
                if !matches!(tree[arg.value], Expr::Spread(_)) {
                    found = self.plain_argument(&params[rest], arg.value, item);
                }
                if params[rest].ty.is_none() {
                    self.note_part(&params[rest], found, arg.value);
                    continue;
                }
                if found == item
                    || !self.path_argument(&params[rest], arg.value, found, item)
                        && !self.buffer_argument(&params[rest], arg.value, found, item)
                        && !self.is_converted(&params[rest], found, item)
                {
                    self.same(arg.value, found, item, || (params[rest].ty, "declared here"));
                }
                continue;
            }
            if let Some(several) = several.filter(|&several| position >= several) {
                given[several] = true;
                position += self.give_part(id, (&params[several], types[several]), position - several, arg.value);
                continue;
            }
            if let Expr::Spread(items) = tree[arg.value]
                && self.is_open_spread(items)
                && position < places
            {
                let end = self.give_items(arg.value, (params, types), position, &args[number + 1..]);
                given[position..end].fill(true);
                from_list = position..end;
                position = end;
                if number + 1 < count {
                    // They could be anywhere.
                    args[number + 1..].iter().for_each(|arg| _ = self.value_or_items(arg.value));
                    return;
                }
                continue;
            }
            if let Expr::Spread(items) = tree[arg.value] {
                let parts = self.spread_parts(arg.value, items);
                misspelled |= parts.is_none();
                for part in parts.unwrap_or_default() {
                    let Some(param) = params.get(position).filter(|_| position < rest.unwrap_or(places)) else {
                        first_extra.get_or_insert(arg.value);
                        position += 1;
                        continue;
                    };
                    given[position] = true;
                    if self.clues.is_some() && param.ty.is_none() {
                        self.note_part(param, part, arg.value);
                    }
                    let is_learned = self.learn_part(types[position], part);
                    if !is_learned && (!self.out.known.fits(part, types[position]) || self.view_of(param).is_some()) {
                        self.wrong_part(param, types[position], part, arg.value);
                    }
                    position += 1;
                }
                continue;
            }
            if position < places {
                given[position] = true;
                self.argument(id, &params[position], types[position], arg.value);
            } else {
                first_extra.get_or_insert(arg.value);
                self.value(arg.value);
            }
            position += 1;
        }
        let others = params.iter().position(|p| p.given == Given::Others);
        rest.into_iter().chain(several).chain(others).for_each(|many| given[many] = true);
        if let Some((place, parts)) = several.and_then(|p| Some((p, self.out.known.parts(types[p])?.len())))
            && position.max(place) != place + parts
        {
            let title = format!("`{name}` takes {} arguments here, not {position}", place + parts);
            self.report(Diagnostic::new("E0205", title, tree.span(id), "").also(here, "defined here"));
        }
        let by_name = params.iter().zip(&given).position(|(p, given)| p.given == Given::ByName && !given);
        if let (Some(value), Some(p)) = (first_extra, by_name)
            && position == places + 1
        {
            let (text, at) = (tree.name(params[p].name), tree.span(value));
            given[p] = true;
            self.argument(id, &params[p], types[p], value);
            let problem = Diagnostic::new("E0205", format!("`{name}` takes `{text}` only with its name"), at, "");
            let edit = vec![(Span::new(at.lo, at.lo), format!("{text}="))];
            self.report(problem.also(here, "defined here").fix("name it", edit));
        } else if let Some(first) = first_extra {
            let extra = tree.span(first).to(tree.span(args[count - 1].value));
            let wants = match places {
                0 => "no arguments".into(),
                1 => "1 argument".into(),
                n => format!("{n} arguments"),
            };
            let by_name = if params[places..].iter().any(|p| p.given != Given::Here) { " without a name" } else { "" };
            let title = format!("`{name}` takes {wants}{by_name}, not {position}");
            self.report(Diagnostic::new("E0205", title, extra, "not expected").also(here, "defined here"));
        }
        // What goes to `others`.
        let mut seen: Vec<&str> = vec![];
        let mut map = None;
        for arg in &args[count..] {
            let label = arg.name.expect("named arguments come last");
            let (text, span) = (tree.name(label), tree.name_span(label));
            let same = params.iter().position(|p| tree.symbols.look_same(p.name.sym, label.sym));
            match same
                .filter(|&p| others.is_none() || !matches!(params[p].given, Given::ByPlace) && !params[p].takes_many())
            {
                Some(p) if params[p].given == Given::ByPlace || params[p].takes_many() => {
                    self.value(arg.value);
                    let title = format!("`{name}` takes `{text}` without its name");
                    self.report(Diagnostic::new("E0205", title, span, "").also(here, "defined here"));
                    misspelled = true;
                }
                Some(p) if given[p] => {
                    self.value(arg.value);
                    self.report(Diagnostic::new("E0205", format!("`{text}` is given twice"), span, ""));
                }
                Some(p) => {
                    given[p] = true;
                    self.argument(id, &params[p], types[p], arg.value);
                }
                None if label.sym == Sym::OTHERS && others.is_none() && map.is_none() => {
                    map = Some(arg);
                    misspelled = true;
                }
                None if label.sym == Sym::OTHERS => {
                    let is_second = seen.contains(&text);
                    seen.push(text);
                    self.unpack(arg, others.map(|others| (&params[others], types[others])), is_second);
                    // They can be in there.
                    misspelled = true;
                }
                None if let Some(others) = others => {
                    if seen.contains(&text) {
                        self.report(Diagnostic::new("E0205", format!("`{text}` is given twice"), span, ""));
                    }
                    seen.push(text);
                    let found = self.value(arg.value);
                    if self.clues.is_some() && params[others].ty.is_none() {
                        self.note_part(&params[others], found, arg.value);
                        continue;
                    }
                    let value = self.out.known.entry(types[others]).map_or(Ty::Unknown, |entry| entry.1);
                    self.same(arg.value, found, value, || (params[others].ty, "declared here"));
                }
                None if self.source.is_later(self.source.file_of(here.lo), &format!("{name}({text})")) => {
                    self.value(arg.value);
                    misspelled = true;
                    let problem = Diagnostic::unsupported(&format!("the parameter `{text}` of `{name}` is"), span);
                    let module = &self.source.files()[self.source.file_of(here.lo)].module;
                    self.report(match instead(&format!("{module}.{name}({text})")) {
                        Some(instead) => problem.help(instead),
                        None => problem,
                    });
                }
                None => {
                    self.value(arg.value);
                    misspelled = true;
                    let title = format!("`{name}` has no parameter named `{text}`");
                    let problem = Diagnostic::new("E0205", title, span, "").also(here, "defined here");
                    self.report(match self.closest(text, params.iter().map(|p| tree.name(p.name))) {
                        Some(near) => problem.fix(format!("did you mean `{near}`?"), vec![(span, near.to_string())]),
                        None => problem,
                    });
                }
            }
        }
        if let Some(map) = map {
            let is_left = |&p: &usize| params[p].takes_name() && (!given[p] || from_list.contains(&p));
            let left: Vec<(&Param, Ty)> = (0..params.len()).filter(is_left).map(|p| (&params[p], types[p])).collect();
            self.unpack_by_name(name, map, &left);
        }
        let missing: Vec<String> = (params.iter().zip(&given))
            .filter(|(param, given)| !**given && param.default.is_none())
            .map(|(param, _)| format!("`{}`", tree.name(param.name)))
            .collect();
        if !missing.is_empty() && !misspelled {
            let missing: Vec<&str> = missing.iter().map(String::as_str).collect();
            // Only the library itself gives these to its own functions.
            let is_private = self.source.is_built_in(here) && missing.iter().any(|name| name.starts_with("`_"));
            let title = match is_private {
                true => format!("`{name}` doesn't take these arguments"),
                false => format!("this call to `{name}` is missing {}", listed(&missing, "and")),
            };
            self.report(Diagnostic::new("E0205", title, tree.span(id), "").also(here, "defined here"));
        }
    }

    /// `**map` in a call of something without a `**` of its own. Only the running program knows
    /// which of the parameters that are `left` it has, so its values have to be right for each.
    fn unpack_by_name(&mut self, name: &str, arg: &Arg, left: &[(&Param, Ty)]) {
        let (found, span) = (self.value(arg.value), self.tree.span(arg.value));
        let entry = self.out.known.entry(found).filter(|entry| entry.0 == Ty::Str);
        let Some((_, value)) = entry.filter(|_| left.iter().all(|(param, _)| self.view_of(param).is_none())) else {
            if found != Ty::Unknown {
                let what = format!("unpacking {} for `{name}` is", self.a(found));
                let problem = Diagnostic::unsupported(&what, span);
                self.report(problem.help("write `name=value` for each"));
            }
            return;
        };
        if self.clues.is_some() {
            if let [(param, _)] = left
                && param.ty.is_none()
            {
                self.note_part(param, value, arg.value);
            }
            return;
        }
        for &(param, wanted) in left {
            if wanted != Ty::Unknown && !self.out.known.fits(value, wanted) {
                let param_name = self.tree.name(param.name);
                let title = format!("`{param_name}` takes {}, not {}", self.a(wanted), self.a(value));
                let label = format!("this is {}", self.a(found));
                let problem = Diagnostic::new("E0201", title, span, label);
                let problem = problem.also(self.tree.name_span(param.name), "declared here");
                return self.report(problem.note(format!("a dictionary can have a value for `{param_name}` too")));
            }
        }
    }

    /// `**map` in a call of something that has a `**` itself.
    fn unpack(&mut self, arg: &Arg, others: Option<(&Param, Ty)>, is_second: bool) {
        let (found, span) = (self.dict_or_like(arg.value), self.tree.span(arg.value));
        let Some((param, wanted)) = others.filter(|_| !is_second) else {
            let problem = Diagnostic::unsupported("a second `**` in one call is", span);
            return self.report(problem.help("write `**{**first, **second}`"));
        };
        if self.clues.is_some() && param.ty.is_none() {
            if let Some((_, value)) = self.out.known.entry(found) {
                self.note_part(param, value, arg.value);
            }
            return;
        }
        let entries = (self.out.known.entry(found), self.out.known.entry(wanted));
        if let (Some((key, value)), Some((_, wanted))) = entries
            && key == Ty::Str
            && value != wanted
        {
            // The function gets a new dictionary, so its values can become wider.
            if let Some(name) = self.out.known.anything(wanted) {
                return self.out.known.alternatives(value).into_iter().for_each(|ty| self.learn_anything(name, ty));
            } else if self.out.known.fits(value, wanted) {
                return;
            }
            let title = format!("`**{}` takes {}, not {}", self.tree.name(param.name), self.a(wanted), self.a(value));
            let label = format!("this is {}", self.a(found));
            let problem = Diagnostic::new("E0201", title, span, label);
            return self.report(problem.also(self.tree.name_span(param.name), "declared here"));
        }
        self.same(arg.value, found, wanted, || (param.ty, "declared here"));
    }

    pub(crate) fn argument(&mut self, call: ExprId, param: &Param, wanted: Ty, value: ExprId) {
        if self.clues.is_some() && param.ty.is_none() {
            return self.note_argument(param, value);
        }
        if let Some(view) = self.view_of(param) {
            return self.view_argument(call, param, view, wanted, value);
        }
        self.value(value);
        let mut found = self.plain_argument(param, value, wanted);
        if let Ty::Dict(_) = wanted
            && Source::is_library(self.source.file_of(param.name.at))
            && (self.is_attributes(found) || self.is_frozen_dict(found))
        {
            // The library only reads the dictionaries that it gets.
            found = self.dict_or_like(value);
        }
        if found == wanted
            || !self.path_argument(param, value, found, wanted)
                && !self.buffer_argument(param, value, found, wanted)
                && !self.is_converted(param, found, wanted)
        {
            self.same(value, found, wanted, || (param.ty, "declared here"));
        }
    }

    /// `type(value).__name__` and the others
    fn name_of(&mut self, id: ExprId, args: &[Arg]) -> Ty {
        let value = args[0].value;
        self.value(value);
        let ty = self.settle(value);
        if ty == Ty::Unknown {
            return Ty::Str;
        }
        let known = &self.out.known;
        // The library asks for the names of its own classes to tell them apart.
        let is_library = self.source.is_built_in(self.tree.span(id));
        let about = |class: u16| self.tree.about_class(&self.tree.classes[class as usize], Detail::Name);
        let is_named = |class: u16| is_library || known.family(class).any(|class| about(class) != Fact::Unknown);
        let has_name = |&ty: &Ty| match ty {
            Ty::Class(class) if !known.is_function(ty) => is_named(class),
            Ty::Int | Ty::Float | Ty::Bool | Ty::Str | Ty::None | Ty::Function(_) => true,
            _ => known.kind(ty).is_some() || known.is_tuple(ty) || known.class_number(ty).is_some(),
        };
        if let Some(odd) = known.alternatives(ty).into_iter().find(|ty| !has_name(ty)) {
            let what = format!("the type of {} is", self.a(odd));
            self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
            return Ty::Str;
        }
        match Detail::asked(self.tree, args) {
            Detail::Name => Ty::Str,
            what => self.detail_of_type(id, value, what),
        }
    }

    fn builtin(&mut self, id: ExprId, builtin: Builtin, args: &[Arg]) -> Ty {
        let (name, span) = (builtin.name(), self.tree.span(id));
        if builtin == Builtin::Print {
            return self.print(args);
        }
        if let (Builtin::Min | Builtin::Max, true) = (builtin, args.iter().any(|arg| self.is_spread(arg)))
            && args.iter().all(|arg| arg.name.is_none())
        {
            return self.best_of_spread(id, builtin, args);
        }
        if let Some(arg) = args.iter().find(|arg| self.is_spread(arg)) {
            if let (Builtin::Range, Some(class)) = (builtin, self.out.known.range) {
                self.becomes_call_to(id, self.tree.classes[class as usize].name.sym, None);
                return Ty::Class(class);
            }
            let what = format!("unpacking arguments of `{name}` is");
            self.report(Diagnostic::unsupported(&what, self.tree.span(arg.value)));
            return Ty::Unknown;
        }
        match builtin {
            Builtin::Range => return self.range(id, args),
            Builtin::Super => return self.super_of(id, args),
            Builtin::Named => return self.name_of(id, args),
            Builtin::Below => return self.is_below_class(id, args),
            Builtin::Cast => return self.cast(args),
            Builtin::Begin => return self.begin(id, args[0].value),
            Builtin::AssertType => return self.assert_type(args),
            Builtin::Type
                if self.has_hooks
                    && self.source.snippet(self.tree.span(id)).ends_with("__class__")
                    && self.is_asked_first(id, self.out.types[args[0].value.index()], "__class__") =>
            {
                return Ty::Unknown;
            }
            Builtin::Type => return self.type_of(id, args),
            Builtin::IsInstance => return self.is_instance(id, args),
            Builtin::Callable => {
                let title = "`callable` takes one value";
                self.report(Diagnostic::new("E0205", title, self.tree.span(id), ""));
                return Ty::Bool;
            }
            Builtin::Bytes | Builtin::ByteArray => return self.make_bytes(id, builtin, args),
            // `str(data, "utf-8")` is `data.decode("utf-8")`.
            Builtin::Str if args.len() > 1 => {
                let ty = self.value(args[0].value);
                if self.out.known.has_bytes(ty) {
                    // The parser calls `_bytes_decode` like the method that it is.
                    let function = self.method_outside(Builtin::Bytes, "decode");
                    let decoded = function.map(|function| self.becomes_call_of(id, function, None));
                    return decoded.expect("a program with `str(` has this function");
                }
            }
            _ => {}
        }
        let names: &[&str] = match builtin {
            Builtin::Sorted => &["key", "reverse"],
            Builtin::Min | Builtin::Max => &["key", "default"],
            Builtin::Sum | Builtin::Enumerate => &["start"],
            Builtin::Int => &["base"],
            Builtin::Round => &["ndigits"],
            _ => &[],
        };
        let named = self.named(name, args, names);
        if let (Builtin::Str, [Arg { value, .. }]) = (builtin, args) {
            self.shows_type(*value);
        }
        if let (Builtin::Repr, [Arg { value, .. }]) = (builtin, args)
            && let Some(ty) = self.becomes_text_of_type(id, *value)
        {
            return ty;
        }
        let mut value = |id: ExprId| match self.out.types[id.index()] {
            each @ Ty::Each(_) => (id, each),
            _ => (id, self.value(id)),
        };
        let mut args: Vec<_> = args.iter().filter(|a| a.name.is_none()).map(|a| value(a.value)).collect();
        if let (Builtin::Sum | Builtin::Enumerate | Builtin::Int | Builtin::Round, [Some(start), _]) = (builtin, named)
        {
            args.push(value(start));
        }
        if self.clues.is_some() {
            self.hint_taken(builtin, &args);
        }
        if let Some(ty) = self.any_call(id, builtin, &args) {
            return ty;
        }
        if let (Builtin::Len, &[(value, _)]) = (builtin, &args[..]) {
            self.need(value, Need::Length);
            args[0].1 = self.out.types[value.index()];
        }
        match (builtin, &args[..]) {
            (Builtin::Min | Builtin::Max, [_, _, ..]) if let Some(default) = named[1] => {
                let title = format!("`{name}` of several values never needs a `default`");
                self.report(Diagnostic::new("E0205", title, self.tree.span(default), "").help("leave it out"));
                return Ty::Unknown;
            }
            (Builtin::Min | Builtin::Max, [_, _, ..]) if named[0].is_some() => {
                let function = if builtin == Builtin::Min { "_smallest_by" } else { "_largest_by" };
                let ty = self.becomes_library_call(id, function, Source::FUNCTIONS);
                return ty.expect("a program with `key=` has this function");
            }
            (Builtin::Min | Builtin::Max, [_, _, ..]) => {
                let title = format!("`{name}` needs values of one type");
                // The answer is one of them as it is, so it can be of either type.
                let is_plain = |arg: &(ExprId, Ty)| matches!(arg.1, Ty::Int | Ty::Float);
                if args.iter().all(is_plain) && args.iter().any(|arg| arg.1 != args[0].1) {
                    return self.union_of(&[Ty::Int, Ty::Float]);
                }
                if args.iter().all(|&(_, ty)| self.have_order(ty, ty)) {
                    let ty = self.agree(&args, &title);
                    self.ask_order(id, ty, if builtin == Builtin::Min { Sym::LT } else { Sym::GT });
                    return ty;
                }
                if let Some(ty) = self.best_of_types(id, builtin, &args) {
                    return ty;
                }
                if let Some(&(value, ty)) =
                    args.iter().find(|a| matches!(a.1, Ty::Class(_)) && !self.have_order(a.1, a.1))
                {
                    self.report(self.no_order(value, ty, ""));
                    return Ty::Unknown;
                }
                let numbers: Vec<_> = args.iter().map(|&(id, _)| (id, self.number(id))).collect();
                return self.agree(&numbers, &title);
            }
            (Builtin::Enumerate, &[(items, _), (start, _)]) => {
                self.fit_whole(start);
                let own = (self.tree.first_of(start)..=start.index()).map(|index| self.tree.exprs[index]);
                let is_quiet = |expr: Expr| match expr {
                    Expr::Call { callee, .. } => callee.builtin().is_some(),
                    Expr::Method { .. } | Expr::Apply(_) | Expr::SetName { .. } => false,
                    _ => true,
                };
                if matches!(self.tree[items], Expr::Comprehension { .. }) && !own.into_iter().all(is_quiet) {
                    let what = "a generator next to a call or a `:=` for `start` is";
                    let problem = Diagnostic::unsupported(what, self.tree.span(start));
                    self.report(problem.help("compute it in a line before"));
                }
                return self.pairs(id, items);
            }
            (Builtin::Enumerate, &[(items, _)]) => return self.pairs(id, items),
            (Builtin::Zip, [_, _, ..]) => {
                let parts = args.iter().map(|&(items, _)| self.part_of_pair(items)).collect();
                // The code of a generator is around all rounds.
                let generators: Vec<ExprId> = args.iter().map(|arg| arg.0).filter(|&id| self.is_pushed(id)).collect();
                for &items in generators.iter().skip(1) {
                    if !self.is_asked_each_time(self.numbered(items)) {
                        self.keep_later(self.numbered(items));
                        self.needs_places(items, "`zip` of more than one generator is");
                    }
                }
                let item = self.out.known.tuple_of(parts);
                return self.source(id, item);
            }
            (Builtin::Round, [(_, object @ Ty::Class(_)), ..])
                if let Some(ty) = self.becomes_own_method(id, Sym::ROUND, *object) =>
            {
                return ty;
            }
            (Builtin::Round, &[(value, ty), (places, _)]) => {
                self.fit_whole(places);
                // The digits after the point of an `int` are all zero.
                let is_plain = matches!(self.tree[places], Expr::Int(_));
                if let Ty::Union(_) = ty
                    && is_plain
                    && self.out.known.choices(ty).iter().all(|&ty| ty == Ty::Int || ty == Ty::Float)
                {
                    return ty;
                }
                return match self.number(value) {
                    Ty::Int | Ty::Bool if !is_plain && ty.is_number() => {
                        self.report(Diagnostic::unsupported("rounding an `int` to tens is", span));
                        Ty::Unknown
                    }
                    ty => ty,
                };
            }
            (Builtin::Sum, &[(list, _), (start, from)]) => {
                let item = self.items(list);
                if self.out.known.is_complex(item)
                    && (from == item || from.is_number())
                    && let Some(ty) = self.becomes_library_call(id, "_sum_complex", Source::VALUES)
                {
                    return ty;
                }
                let item = if from.is_number() { self.numbers_of_members(list, item) } else { item };
                if let (Ty::Class(_), Ty::Class(_)) = (item, from)
                    && let Some(ty) = self.becomes_library_call(id, "_sum_of", Source::FUNCTIONS)
                {
                    return ty;
                }
                if self.out.known.kind(item) == Some(Kind::List) {
                    // With another start and no items, Python's answer is that very list.
                    if self.fit(start, item, None) && !matches!(self.tree[start], Expr::List(_)) {
                        let problem =
                            Diagnostic::unsupported("joining lists to one like this is", self.tree.span(start));
                        self.report(problem.help("`sum(xs, [])` works"));
                    }
                    return item;
                }
                if self.out.known.is_tuple(item) {
                    let Some(row) = self.row_of(item).or_else(|| self.out.known.item(item).map(|_| item)) else {
                        let what = "joining tuples whose parts have different types is";
                        self.report(Diagnostic::unsupported(what, self.tree.span(list)));
                        return Ty::Unknown;
                    };
                    self.fit(start, row, None);
                    return row;
                }
                if self.out.known.is_union(item) && !from.is_number() && from != Ty::Unknown {
                    let what = format!("`sum` with a start that is {} is", self.a(from));
                    self.report(Diagnostic::unsupported(&what, self.tree.span(start)));
                    return Ty::Unknown;
                }
                let is_other = !from.is_number() || (item == Ty::Float) != (from == Ty::Float);
                if item.is_number() && from != Ty::Unknown && is_other {
                    let title = "`sum` needs a start of the same type as the items";
                    let problem =
                        Diagnostic::new("E0201", title, self.tree.span(start), format!("this is {}", self.a(from)));
                    self.report(problem);
                }
                let sum = self.sum(list, item);
                // A start that is a `float` makes one of whole numbers too.
                let is_float = self.out.known.is_union(item) && from == Ty::Float && sum != Ty::Unknown;
                return if is_float { Ty::Float } else { sum };
            }
            (Builtin::Next, &[(items, _), (default, _)]) => return self.next_item(id, items, Some(default)),
            (Builtin::Int, []) => return Ty::Int,
            (Builtin::Float, []) => return Ty::Float,
            (Builtin::Bool, []) => return Ty::Bool,
            (Builtin::Str, []) => return Ty::Str,
            (Builtin::List, []) => return Ty::Empty(Kind::List),
            (Builtin::Tuple, []) => return Ty::Empty(Kind::Tuple),
            (Builtin::Tuple, &[(value, ty)]) if self.is_named_tuple(ty) => return self.plain(value),
            (Builtin::Tuple, &[(value, tuple @ Ty::Tuple(_))]) => {
                self.out.types[value.index()] = tuple;
                return tuple;
            }
            (Builtin::Dict, []) => return Ty::Empty(Kind::Dict),
            (Builtin::Set, []) => return Ty::Empty(Kind::Set),
            (
                Builtin::Str
                | Builtin::Repr
                | Builtin::Ascii
                | Builtin::Format
                | Builtin::Ord
                | Builtin::Chr
                | Builtin::Hex
                | Builtin::Oct
                | Builtin::Bin
                | Builtin::Input,
                _,
            ) => return self.text_function(id, builtin, &args),
            (Builtin::Hash, &[(value, _)]) => {
                let ty = self.settle(value);
                if !matches!(self.out.known.sure(ty), Ty::Class(_)) && self.out.known.shows_class(ty).is_some() {
                    let problem = Diagnostic::unsupported("the hash of a class is", self.tree.span(value));
                    self.report(problem.help("in Python, it is another one in each run"));
                    return Ty::Int;
                }
                self.hash(value, ty);
                return Ty::Int;
            }
            (Builtin::Id, &[(value, ty)]) => {
                self.asks_class(id, ty, None);
                let ty = self.settle(value);
                let known = &self.out.known;
                let is_member = |class: u16| self.tree.classes[class as usize].members > 0;
                let is_object = |&ty: &Ty| {
                    matches!(ty, Ty::Class(class) if !is_member(class))
                        || matches!(known.kind(ty), Some(Kind::List | Kind::Dict | Kind::Set | Kind::ByteArray))
                };
                let all = if let Ty::Union(_) = ty { known.alternatives(ty) } else { vec![ty] };
                if !all.iter().all(is_object) && ty != Ty::Unknown {
                    let what = format!("`id` of {} is", self.a(ty));
                    let problem = Diagnostic::unsupported(&what, self.tree.span(value));
                    self.report(problem.help("it tells objects apart that can change"));
                }
                if !self.source.is_built_in(self.tree.span(id)) {
                    self.out.told_apart.extend(all);
                }
                return Ty::Int;
            }
            // Bytes that write a number are read as the text that they stand for.
            (Builtin::Int | Builtin::Float, &[(_, ty), ..]) if self.out.known.has_bytes(ty) => {
                let name = if builtin == Builtin::Int { "_whole_of" } else { "_real_of" };
                return self.becomes_library_call(id, name, Source::BYTES).unwrap_or(Ty::Unknown);
            }
            (Builtin::Int, &[(value, _), (base, _)]) => {
                self.fit(value, Ty::Str, None);
                self.fit_whole(base);
                return Ty::Int;
            }
            (Builtin::Int, &[(value, _)]) if self.plain_for(value, &[Sym::INT]) == Ty::Str => return Ty::Int,
            (Builtin::Float, &[(value, _)]) if self.plain_for(value, &[Sym::FLOAT]) == Ty::Str => return Ty::Float,
            _ => {}
        }
        let [(value, ty)] = args[..] else {
            let title = format!("`{name}` takes 1 argument, not {}", args.len());
            self.report(Diagnostic::new("E0205", title, span, ""));
            return Ty::Unknown;
        };
        match builtin {
            // What comes out doesn't depend on what goes in.
            Builtin::Len | Builtin::Int if ty == Ty::Unknown && self.clues.is_some() => Ty::Int,
            Builtin::Float if ty == Ty::Unknown && self.clues.is_some() => Ty::Float,
            _ if ty == Ty::Unknown => Ty::Unknown,
            Builtin::Int | Builtin::Float | Builtin::Abs | Builtin::Round | Builtin::Len if let Ty::Union(_) = ty => {
                self.number_of_any(id, value, builtin)
            }
            Builtin::Len | Builtin::Abs | Builtin::Int | Builtin::Float
                if let name = Sym::asked_by(builtin)
                    && let Ty::Class(_) = self.plain_for(value, &[name]) =>
            {
                // Without a method for that, the whole number that it stands for does.
                let wants = [if builtin == Builtin::Float { Ty::Float } else { Ty::Int }];
                if matches!(builtin, Builtin::Int | Builtin::Float)
                    && self.out.known.special(ty, name).is_none()
                    && self.as_number(value, &wants)
                {
                    return wants[0];
                }
                self.special_call(id, ty, name, &[]).unwrap_or_else(|| {
                    let title = format!("{} has no `{}`", self.a(ty), self.tree.symbols.name(name));
                    self.report(Diagnostic::new(
                        "E0201",
                        title,
                        self.tree.span(value),
                        format!("`{}` needs it", builtin.name()),
                    ));
                    Ty::Unknown
                })
            }
            Builtin::Len => {
                if matches!(ty, Ty::Each(_)) && self.is_view_of_object(value) {
                    self.value(value);
                }
                match self.settle(value) {
                    Ty::List(_) | Ty::Dict(_) | Ty::Set(_) | Ty::Tuple(_) | Ty::Str | Ty::Unknown => {}
                    Ty::Maybe(_) | Ty::None => self.might_be_none(value),
                    ty if self.members_instead(value).is_some()
                        || self.goes_into_enum(self.tree.span(value), ty).is_some() => {}
                    ty => {
                        let title = format!("{} has no length", self.a(ty));
                        self.report(Diagnostic::new("E0201", title, self.tree.span(value), ""));
                    }
                }
                Ty::Int
            }
            Builtin::List => {
                let item = self.items(value);
                self.out.known.list_of(item)
            }
            Builtin::Tuple => {
                let item = self.items(value);
                self.out.known.row_of(item)
            }
            Builtin::Set => {
                let item = self.items(value);
                self.need_key(value, item);
                self.out.known.set_of(item)
            }
            Builtin::Dict => match self.dict_given(value) {
                Ty::Dict(_) | Ty::Empty(Kind::Dict) => self.settle(value),
                Ty::Empty(_) => Ty::Empty(Kind::Dict),
                Ty::Class(class) if let Some(function) = self.own_dict(class) => {
                    let name = self.tree.functions[function as usize].name.sym;
                    self.note_calls(id, class, name, function);
                    self.out.versions.insert(id, name);
                    self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown)
                }
                Ty::Class(_) | Ty::Union(_) if let Ty::Dict(_) = self.plain_for(value, &[Sym::ITER]) => {
                    self.settle(value)
                }
                _ if let Some(dict) = self.dict_by_keys(id, value) => dict,
                _ => self.entries(value),
            },
            Builtin::Sorted => {
                let item = self.items(value);
                self.sorting(id, item, &named);
                self.out.known.list_of(item)
            }
            Builtin::Sum => {
                let item = self.items(value);
                if self.out.known.is_complex(item)
                    && let Some(ty) = self.becomes_library_call(id, "_sum_complex", Source::VALUES)
                {
                    return ty;
                }
                let item = self.numbers_of_members(value, item);
                if self.out.known.special(item, Sym::RIGHT_ADD).is_some()
                    && let Some(ty) = self.becomes_library_call(id, "_sum_own", Source::FUNCTIONS)
                {
                    return ty;
                }
                if self.clues.is_none() {
                    self.sums.push(id);
                }
                self.sum(value, item)
            }
            Builtin::Min | Builtin::Max => {
                let item = self.items(value);
                named[0].inspect(|&key| self.wants_values(key));
                let by = named[0].map_or(item, |key| self.items(key));
                let by = self.in_order(named[0].unwrap_or(id), by);
                if item == Ty::Unknown || by == Ty::Unknown {
                    return Ty::Unknown;
                }
                if !self.have_order(by, by) {
                    self.report(self.no_order(id, by, &format!("`{name}` of")));
                    return Ty::Unknown;
                }
                self.ask_order(id, by, if builtin == Builtin::Min { Sym::LT } else { Sym::GT });
                let Some(default) = named[1] else { return item };
                let found = self.value(default);
                if self.out.known.fits(found, item) || found != Ty::None {
                    self.fit(default, item, None);
                    return item;
                }
                self.out.known.maybe(item)
            }
            Builtin::Bool => {
                self.test(value);
                Ty::Bool
            }
            Builtin::All | Builtin::Any => {
                let item = self.items(value);
                self.note_truth(value, item);
                Ty::Bool
            }
            Builtin::Reversed => {
                if matches!(ty, Ty::Each(_)) && !self.is_range(value) {
                    if self.dictionary_viewed(value).is_none() {
                        let title = "`reversed` needs something that has an end, such as a list";
                        self.report(Diagnostic::new("E0201", title, self.tree.span(value), ""));
                    } else if self.is_view_of_object(value) {
                        self.value(value);
                    }
                }
                self.presume(value);
                self.need(value, Need::Back);
                let item = match self.plain_for(value, &[Sym::REVERSED]) {
                    Ty::Class(class) if let Some(item) = self.iterate(value, class, Sym::REVERSED) => item,
                    ty @ Ty::Class(_) if let Some(item) = self.iterate_by_place(value, ty, true) => item,
                    _ if let Some(item) = self.split_items(value, Act::Back) => item,
                    Ty::Class(_) if !self.is_named_tuple(ty) => {
                        let title = format!("`reversed` can't go over {}", self.a(ty));
                        let problem = Diagnostic::new("E0203", title, self.tree.span(value), "");
                        self.report(problem.help("its class needs the method `__reversed__`"));
                        Ty::Unknown
                    }
                    _ => self.items(value),
                };
                self.source(id, item)
            }
            Builtin::Iter => {
                let item = self.items(value);
                self.source(id, item)
            }
            Builtin::Next => self.next_item(id, value, None),
            Builtin::Zip => {
                let item = self.items(value);
                let item = self.out.known.tuple_of(vec![item]);
                self.source(id, item)
            }
            _ => match (builtin, self.number(value)) {
                (_, Ty::Unknown) => Ty::Unknown,
                (Builtin::Float, _) | (Builtin::Abs, Ty::Float) => Ty::Float,
                _ => Ty::Int,
            },
        }
    }

    /// `float(value)` and the like, for a value of a union.
    fn number_of_any(&mut self, id: ExprId, value: ExprId, builtin: Builtin) -> Ty {
        let name = if builtin == Builtin::Round { Sym::ROUND } else { Sym::asked_by(builtin) };
        let ty = self.plain_for(value, &[name]);
        let is_conversion = matches!(builtin, Builtin::Int | Builtin::Float);
        let works = move |known: &Types, ty: Ty| match builtin {
            Builtin::Len => ty == Ty::Str || known.is_container(ty) || known.special(ty, Sym::LEN).is_some(),
            _ => ty.is_number() || is_conversion && ty == Ty::Str,
        };
        if let Some(ty) = self.split_number(id, Act::Call(builtin), value) {
            return ty;
        }
        let all = self.out.known.choices(ty);
        if !all.iter().all(|&ty| works(&self.out.known, ty)) {
            if !self.might_be_other(value, ty, works) {
                let title = format!("`{}` doesn't work on {}", builtin.name(), self.a(ty));
                self.report(Diagnostic::new("E0201", title, self.tree.span(value), ""));
            }
            return Ty::Unknown;
        }
        for ty in all.iter().copied().filter(|_| builtin == Builtin::Len) {
            self.special_call(id, ty, Sym::LEN, &[]);
        }
        match builtin {
            Builtin::Float => Ty::Float,
            Builtin::Abs => {
                let all: Vec<Ty> = all.iter().map(|&ty| if ty == Ty::Bool { Ty::Int } else { ty }).collect();
                self.union_of(&all)
            }
            _ => Ty::Int,
        }
    }

    /// `sum(sizes)`, where each member of an `IntEnum` counts as its number. Returns the type of
    /// what is added.
    fn numbers_of_members(&mut self, items: ExprId, item: Ty) -> Ty {
        let plain = self.plain_type(item);
        let Ty::Class(class) = item else { return item };
        // Nothing asks a member for its `__add__`, because the sum before it is a number.
        let names = if self.is_based(item) { &[Sym::ADD, Sym::RIGHT_ADD][..] } else { &[Sym::RIGHT_ADD] };
        if !plain.is_number() || self.has_own(item, names) {
            return item;
        }
        let Some(method) = self.plain_method(class) else { return item };
        self.note_call(items, method);
        self.out.plain_items.insert(items, method);
        plain
    }

    fn sum(&mut self, list: ExprId, item: Ty) -> Ty {
        match item {
            Ty::Int | Ty::Bool => Ty::Int,
            Ty::Float | Ty::Unknown => item,
            Ty::Union(_) if let Some(numbers) = self.out.known.numbers_in(item) => {
                // It is an `int` until the first `float`.
                if numbers.contains(&Ty::Float) { self.union_of(&[Ty::Int, Ty::Float]) } else { Ty::Int }
            }
            _ => {
                let title = format!("`sum` needs numbers, not {}", self.a(item));
                let problem = Diagnostic::new("E0201", title, self.tree.span(list), "");
                self.report(match self.out.known.kind(item) {
                    Some(Kind::List) => problem.help("a start joins lists to one: `sum(xs, [])`"),
                    _ if self.out.known.is_tuple(item) => problem.help("a start joins tuples to one: `sum(xs, ())`"),
                    _ if item == Ty::Str => problem.help("`\"\".join(xs)` joins texts"),
                    _ => problem,
                });
                Ty::Unknown
            }
        }
    }

    /// Finds the arguments with these names, and reports any others.
    pub(crate) fn named(&mut self, function: &str, args: &[Arg], names: &[&str]) -> [Option<ExprId>; 2] {
        let mut found = [None; 2];
        for arg in args {
            let Some(name) = arg.name else { continue };
            let text = self.tree.name(name);
            match names.iter().position(|&n| n == text) {
                Some(index) if found[index].is_some() => {
                    let span = self.tree.name_span(name);
                    self.report(Diagnostic::new("E0205", format!("`{text}` is given twice"), span, ""));
                }
                Some(index) => found[index] = Some(arg.value),
                None => self.no_named(function, &[*arg]),
            }
        }
        found
    }

    pub(crate) fn no_named(&mut self, function: &str, args: &[Arg]) {
        if let Some(name) = args.iter().find_map(|a| a.name) {
            if name.sym == Sym::OTHERS {
                let what = format!("unpacking a dictionary for `{function}` is");
                return self.report(Diagnostic::unsupported(&what, self.tree.name_span(name)));
            }
            let (text, span) = (self.tree.name(name), self.tree.name_span(name));
            self.report(match (function, text) {
                ("round", "number") => {
                    Diagnostic::unsupported(&format!("the argument `{text}` of `{function}` is"), span)
                }
                _ => Diagnostic::new("E0205", format!("`{function}` has no argument named `{text}`"), span, ""),
            });
        }
    }

    /// `enumerate(items)`
    fn pairs(&mut self, id: ExprId, items: ExprId) -> Ty {
        let item = self.part_of_pair(items);
        let pair = self.out.known.tuple_of(vec![Ty::Int, item]);
        self.source(id, pair)
    }

    /// The items of something, as a part of a tuple. What is always `None` could be a text.
    fn part_of_pair(&mut self, items: ExprId) -> Ty {
        let item = self.items(items);
        if item == Ty::None { self.out.known.maybe(Ty::Str) } else { item }
    }

    /// What a call gives one by one, if there is a loop that takes it.
    pub(crate) fn source(&mut self, id: ExprId, item: Ty) -> Ty {
        let each = self.out.known.each_of(item);
        if item == Ty::Unknown || self.is_source(id) { each } else { self.not_a_value(id, each) }
    }

    /// Reports a generator where each item has to be found without the ones before it.
    pub(crate) fn needs_places(&mut self, id: ExprId, what: &str) {
        let at = self.numbered(id);
        if matches!(self.tree[at], Expr::Comprehension { gives: Gives::Each(_), .. }) {
            let problem = Diagnostic::unsupported(what, self.tree.span(at));
            self.report(problem.fix("with `[...]` instead, it is a list", self.listed_items(at)));
        } else if self.gives_one_by_one(at) {
            let problem = Diagnostic::unsupported(what, self.tree.span(at));
            self.report(problem.fix("with `list(...)` around it, it is a list", self.listed_items(at)));
        }
    }

    /// What an `enumerate` goes over, if this is one.
    pub(crate) fn numbered(&self, id: ExprId) -> ExprId {
        match self.tree[id] {
            Expr::Call { callee, args } if callee == Sym::of(Builtin::Enumerate) && args.len > 0 => {
                self.numbered(self.tree.args[args.start as usize].value)
            }
            _ => id,
        }
    }

    /// Whether something gives its items one by one, and nobody can ask it for just the next one.
    fn is_pushed(&self, id: ExprId) -> bool {
        let is_object = self.out.iterators.get(&id).is_some_and(|iteration| iteration.by.is_some());
        !is_object && self.gives_one_by_one(self.numbered(id))
    }

    pub(crate) fn is_range(&self, id: ExprId) -> bool {
        matches!(self.tree[id], Expr::Call { callee, .. } if callee == Sym::of(Builtin::Range))
    }

    /// The outermost `a or b` or `a if test else b` that gives this expression.
    pub(crate) fn whole_choice(&self, id: ExprId) -> ExprId {
        let after = id.index() + 1..self.tree.exprs.len();
        // They follow what they are made of.
        let around = after.map_while(|at| match self.tree.exprs[at] {
            Expr::Or(items) => Some((at, self.tree.items[items.range()].contains(&id))),
            Expr::IfElse { then, other, .. } => Some((at, then == id || other == id)),
            _ => None,
        });
        match { around }.find(|around| around.1) {
            Some((at, _)) => self.whole_choice(ExprId::new(at)),
            None => id,
        }
    }

    /// Whether `any` or `all` goes over what a comprehension gives. Then only the truth of the
    /// items counts, so they can have different types.
    pub(crate) fn is_only_tested(&self, id: ExprId) -> bool {
        let after = self.tree.exprs[id.index() + 1..].iter().zip(id.index() + 1..);
        let taken = after.map(|(expr, at)| (*expr, at)).find_map(|(expr, at)| match expr {
            Expr::Comprehension { gives: Gives::Each(_) | Gives::Inner, item, .. } if item == id => {
                Some(self.is_only_tested(ExprId::new(at)))
            }
            Expr::Call { callee, args } if self.tree.args[args.range()].iter().any(|arg| arg.value == id) => {
                let meaning = self.locals.resolve(&self.out.scope, callee);
                Some(matches!(meaning, Use::Builtin(Builtin::Any | Builtin::All)))
            }
            Expr::Method { args, .. } if self.tree.args[args.range()].iter().any(|arg| arg.value == id) => Some(false),
            Expr::Each { items, .. } | Expr::Spread(items) if items == id => Some(false),
            _ => None,
        });
        taken == Some(true)
    }

    /// Whether this expression is something to go over, in a loop or for `list(...)`.
    pub(crate) fn is_source(&self, id: ExprId) -> bool {
        if self.clues.is_some() {
            // Whoever gets it finds out right now that this can happen.
            return true;
        }
        match self.tree[self.at].kind {
            StmtKind::For { items, .. } if items == id => return true,
            StmtKind::Together { value: Some(value) } if value == id => return true,
            // A function can pass on what another one gives.
            StmtKind::Return(Some(value)) if value == id && self.gives_items() => return true,
            StmtKind::Update { target, op: BinaryOp::Add, value } if value == id => {
                return self.type_of_name(target.sym).is_some_and(|ty| self.out.known.kind(ty) == Some(Kind::List));
            }
            StmtKind::Change { place, op: BinaryOp::Add, value } if value == id => {
                return self.out.known.kind(self.out.types[place.index()]) == Some(Kind::List);
            }
            _ => {}
        }
        let takes = |builtin: Builtin| {
            use Builtin::*;
            matches!(
                builtin,
                All | Any
                    | ByteArray
                    | Bytes
                    | Dict
                    | Enumerate
                    | Iter
                    | List
                    | Max
                    | Min
                    | Next
                    | Reversed
                    | Set
                    | Sorted
                    | Sum
                    | Tuple
                    | Zip
            )
        };
        // It is an argument of the next call that isn't inside of it.
        let after = &self.tree.exprs[id.index() + 1..];
        let taken = after.iter().find_map(|expr| match *expr {
            Expr::Each { items, .. } | Expr::Spread(items) if items == id => Some(true),
            Expr::Call { callee, args } if self.tree.args[args.range()].iter().any(|a| a.value == id) => {
                let meaning = self.locals.resolve(&self.out.scope, callee);
                let takes = matches!(meaning, Use::Builtin(builtin) if takes(builtin));
                Some(takes || self.taken_as(*expr, id).is_some())
            }
            Expr::Method { name, args } if self.tree.args[args.range()].iter().any(|a| a.value == id) => {
                let name = self.tree.symbols.name(name);
                Some(
                    matches!(name, "sort" | "extend" | "join")
                        || self.taken_as(*expr, id).is_some()
                        || SetMethod::named(name).is_some_and(SetMethod::takes_items),
                )
            }
            Expr::Compare(CompareOp::In | CompareOp::NotIn, _, items) if items == id => Some(true),
            _ => None,
        });
        taken == Some(true)
    }

    fn range(&mut self, id: ExprId, args: &[Arg]) -> Ty {
        let span = self.tree.span(id);
        self.no_named("range", args);
        let args: Vec<ExprId> = args.iter().filter(|a| a.name.is_none()).map(|a| a.value).collect();
        if args.is_empty() || args.len() > 3 {
            let title = format!("`range` takes 1 to 3 numbers, not {}", args.len());
            self.report(Diagnostic::new("E0205", title, span, ""));
        }
        for arg in args {
            self.value(arg);
            self.plain(arg);
            let found = self.whole(arg);
            self.note_wanted(arg, Ty::Int);
            self.same(arg, found, Ty::Int, || (None, ""));
        }
        self.source(id, Ty::Int)
    }

    fn print(&mut self, args: &[Arg]) -> Ty {
        let named = |text: &str| args.iter().find(|arg| arg.name.is_some_and(|name| self.tree.name(name) == text));
        let (file, flush) = (named("file").map(|arg| arg.value), named("flush").is_some());
        for (i, arg) in args.iter().enumerate() {
            let Some(name) = arg.name else {
                if let Expr::Spread(_) = self.tree[arg.value] {
                    let ty = self.value_or_items(arg.value);
                    self.printable(arg.value, ty);
                    self.out.known.list_of(Ty::Str);
                    continue;
                }
                self.shows_type(arg.value);
                self.value(arg.value);
                let ty = self.settle(arg.value);
                self.printable(arg.value, ty);
                continue;
            };
            let (text, span) = (self.tree.name(name), self.tree.name_span(name));
            match text {
                "sep" | "end" => {
                    if args[..i].iter().any(|a| a.name.is_some_and(|n| n.sym == name.sym)) {
                        self.report(Diagnostic::new("E0205", format!("`{text}` is given twice"), span, ""));
                    }
                    let ty = self.value(arg.value);
                    if ty != Ty::None && self.out.known.sure(ty) != Ty::Str {
                        self.fit(arg.value, Ty::Str, None);
                    }
                }
                "flush" => {
                    self.test(arg.value);
                }
                "file" => {
                    self.value(arg.value);
                }
                _ => self.no_named("print", &[*arg]),
            }
        }
        if let Some(file) = file {
            self.written_to(file, flush);
            // An object of the program would see each part on its own.
            let class = self
                .out
                .known
                .class(self.out.types[file.index()])
                .and_then(|_| self.out.known.class_number(self.out.types[file.index()]));
            let spread = args.iter().find(|a| a.name.is_none() && matches!(self.tree[a.value], Expr::Spread(_)));
            if let (Some(class), Some(arg)) = (class, spread)
                && self.out.known.family(class).any(|class| u32::from(class) >= self.tree.prelude.classes)
            {
                let what = "unpacking arguments of `print` for an object of your own is";
                self.report(Diagnostic::unsupported(what, self.tree.span(arg.value)));
            }
        }
        Ty::None
    }

    /// What `print` writes to. Python only asks for a method `write`, and maybe for `flush`.
    fn written_to(&mut self, file: ExprId, flush: bool) {
        let ty = self.out.types[file.index()];
        if ty == Ty::Unknown {
            return;
        }
        for (method, count) in [("write", 2), ("flush", 1)].into_iter().take(1 + flush as usize) {
            let class = self.out.known.class_number(ty).filter(|_| matches!(ty, Ty::Class(_)));
            let found = class.and_then(|class| Some((class, self.out.known.method_called(self.tree, class, method)?)));
            let Some((class, (name, function))) = found else {
                let title = format!("`print` can't write to {}", self.a(ty));
                let problem = Diagnostic::new("E0201", title, self.tree.span(file), "");
                let help = if class.is_some() {
                    format!("its class needs the method `{method}`")
                } else {
                    "it needs a file, like `sys.stderr` or what `open` returns".into()
                };
                return self.report(problem.help(help));
            };
            let params = &self.out.signatures[function as usize].params;
            if params.len() != count || params[1..].iter().any(|&ty| ty != Ty::Str) {
                let title = format!("`print` calls `{method}` with {}", if count == 1 { "nothing" } else { "a text" });
                let problem = Diagnostic::new("E0201", title, self.tree.span(file), "");
                let place = self.tree.name_span(self.tree.functions[function as usize].name);
                return self.report(problem.also(place, "it takes something else"));
            }
            self.note_calls(file, class, name, function);
        }
    }

    pub(crate) fn printable(&mut self, id: ExprId, ty: Ty) {
        self.can_show(id, ty, false);
    }

    /// Whether a value can be turned into text, by `str` or by `repr`.
    pub(crate) fn can_show(&mut self, id: ExprId, ty: Ty, is_repr: bool) {
        let is_any = self.shows_anything(id, ty);
        self.can_show_part(id, ty, is_repr, is_any);
    }

    /// Whether it is fine to show an address. `argparse` keeps the text of every default, which
    /// nobody sees most of the time, `doctest` can leave out a part of what an example shows, and
    /// `unittest` only shows what a test got if that is wrong.
    pub(crate) fn shows_anything(&self, id: ExprId, ty: Ty) -> bool {
        self.out.known.reaches_any(ty, &[Sym::ANY, Sym::OBJECT])
            || self.is_inside(id)
            || ["argparse", "doctest", "unittest"]
                .iter()
                .any(|name| self.is_inside_library(self.tree.span(id).lo, name))
    }

    /// Nobody would write a program that prints an address. But what an `Any` is isn't known
    /// before, and neither is what an `object` is, so everything that can be one has to have a text.
    fn can_show_part(&mut self, id: ExprId, ty: Ty, is_repr: bool, is_any: bool) {
        if let Some(clues) = &mut self.clues {
            clues.shows_numbers |= self.out.known.has_mixed_numbers(ty);
        }
        if let union @ Ty::Union(_) = self.out.known.sure(ty) {
            return self
                .out
                .known
                .choices(union)
                .into_iter()
                .for_each(|ty| self.can_show_part(id, ty, is_repr, is_any || self.out.known.is_function(ty)));
        }
        if let Ty::ClassOf(_) = self.out.known.sure(ty) {
            return;
        }
        if let Some(class) = self.out.known.shows_class(ty) {
            if self.out.known.any_class == Some(class) {
                // The objects for classes have a text.
                self.source.hold_types();
            }
            let problem = Diagnostic::unsupported("printing a class inside of something else is", self.tree.span(id));
            return self.report(problem.help("print its `__name__`"));
        }
        self.note_text(id, ty, is_repr);
        // Its own method is called right there. The runtime asks what is inside.
        let known = &self.out.known;
        let Some(class) = known.class_number(ty) else { return self.ask_part(id, ty, Sym::REPR, is_any) };
        let default = |&class: &u16| known.text_method(class, is_repr).is_none();
        for class in known.family(class).filter(default).collect::<Vec<_>>() {
            let class_data = &self.out.known.classes[class as usize];
            let Some(shown) = class_data.shown else {
                if is_any {
                    self.out.addresses.insert(class);
                    continue;
                }
                self.report_if_made(class, self.not_printable(id, Ty::Class(class)));
                continue;
            };
            for ty in class_data.fields.iter().take(shown.into()).filter_map(|f| f.ty).collect::<Vec<_>>() {
                self.ask_part(id, ty, Sym::REPR, is_any);
            }
        }
    }

    /// Whether a name is `os.environ`, or a copy of it.
    fn is_environment(&self, name: Sym) -> bool {
        let Use::Global(number) = self.out.scope.get(name) else { return false };
        let variables = if self.current.is_some() { &self.out.module } else { &self.variables };
        let variable = &variables[number as usize];
        if Source::is_library(self.source.file_of(variable.first)) {
            return self.tree.symbols.name(name) == "environ";
        }
        matches!(variable.value.map(|value| self.tree[value]), Some(Expr::Name(other))
            if other != name && self.is_environment(other))
    }

    /// `os.environ["TZ"] = zone`. The functions for local times only know about it after a call of
    /// `time.tzset()`.
    pub(crate) fn check_zone(&mut self, place: ExprId) {
        const LOCAL: [&str; 10] = [
            "localtime",
            "mktime",
            "strftime",
            "ctime",
            "today",
            "now",
            "fromtimestamp",
            "astimezone",
            "timestamp",
            "formatTime",
        ];
        if let Expr::Item { object, index } = self.tree[place]
            && let (Expr::Name(name), Expr::Str(key)) = (self.tree[object], self.tree[index])
            && self.tree.texts[key as usize] == "TZ"
            && self.is_environment(name)
        {
            let functions = &self.tree.functions[..self.tree.prelude.functions as usize];
            let has = |name: &str| functions.iter().any(|function| self.tree.name(function.name) == name);
            if !has("tzset") && LOCAL.iter().any(|name| has(name)) {
                let what = "a change of the time zone without `time.tzset()` is";
                let problem = Diagnostic::unsupported(what, self.tree.span(place));
                // Windows doesn't have that function.
                let ways = ["call `time.tzset()` after it", "set `TZ` before the program starts"];
                self.report(problem.help(ways[usize::from(cfg!(windows))]));
            }
        }
    }

    #[cold]
    pub(crate) fn not_printable(&self, id: ExprId, ty: Ty) -> Diagnostic {
        // What a `deque` can't show are its items.
        let is_silent = |ty: &&Ty| {
            let class = self.out.known.class_number(**ty);
            class.is_some_and(|class| self.out.known.text_method(class, true).is_none())
        };
        let ty = self.types_in_library(ty).iter().find(is_silent).copied().unwrap_or(ty);
        let title = format!("Python would print the address of {}", self.a(ty));
        let problem = Diagnostic::new("E0203", title, self.tree.span(id), "different in every run");
        if self.out.known.is_function(ty) && ty != self.out.types[id.index()] {
            return problem.help("print what they return, or their names");
        }
        if self.out.known.is_function(ty) {
            let text = self.source.snippet(self.tree.span(id));
            return problem.help(format!("`{text}` is a function, and `{text}(...)` calls it"));
        }
        problem.help("print its attributes, or give the class a `__repr__`")
    }
}

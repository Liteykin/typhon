//! The answer: every type that was found, and every place that no type fits.

use super::functions::Problem;
use super::*;
use typhon_syntax::{ClassKind, Like, Protocol, UnaryOp, Untyped};

impl Checker<'_, '_> {
    /// Everything that was found, in the order of the text.
    pub(super) fn found(&mut self, clues: &Clues) -> Answer {
        let tree = self.tree;
        let (mut all, mut problems, mut implied, mut varied) = (vec![], vec![], vec![], vec![]);
        let own = clues.own.clone().unwrap_or_else(|| self.methods_with_own());
        let is_used = |function: &Function, name: Sym| {
            let (from, end) = (function.exprs.0 as usize, function.exprs.1 as usize);
            tree.exprs[from..end].iter().any(|expr| matches!(*expr, Expr::Name(sym) if sym == name))
        };
        for (number, function) in tree.functions.iter().enumerate().skip(tree.prelude.functions as usize) {
            if is_maker(self.source, function) {
                continue;
            }
            let skip = (function.class.is_some() && function.kind != MethodKind::Static) as usize;
            let before = problems.len();
            // Nobody can write a type into a `lambda`, but it can be wrong too.
            let is_lambda = function.inner.is_some_and(|inner| inner.is_lambda);
            // It shares its places in the text with what somebody wrote.
            let is_made = function.remarks.is_hidden && tree.apart.contains(&function.name.sym);
            let params = tree.params(function).iter().skip(skip).filter(|param| param.ty.is_none() && !is_made);
            for param in params {
                let name = tree.name_span(param.name);
                let end = param.default.map_or(name.after(), |value| {
                    // The text of a default like `[]` is that of the variable that holds it.
                    Span::new(name.hi, tree.span(value).lo)
                });
                let slot = self.slot_named(param.name);
                if self.is_varied(clues, slot) && varied.last() != Some(&(number as u32)) {
                    varied.push(number as u32);
                }
                match self.type_at(clues, slot, What::Parameter) {
                    Ok(_) if is_lambda => {}
                    Err(_) if function.remarks.is_hidden => {}
                    Err(_) if param.takes_many() && !is_used(function, param.name.sym) => {
                        // Nobody gives it anything, and it could take everything.
                        let mut found = self.found_type(clues, What::Parameter, name, end, (Ty::Unknown, true));
                        (found.ty, found.classes) = ("object".into(), vec![]);
                        all.push(found);
                    }
                    Ok(ty) => {
                        let mut ty = ty;
                        self.widen(clues, name.lo, &mut ty.0);
                        let mut found = self.found_type(clues, What::Parameter, name, end, ty);
                        if clues.objects.contains(&name.lo) || self.takes_anything(clues, function, ty.0) {
                            (found.ty, found.classes) = ("object".into(), vec![]);
                        }
                        all.push(found);
                    }
                    Err(problem) => problems.push(problem),
                }
            }
            let is_like_another = function.remarks.forwards.is_some() || function.makes_manager();
            if function.returns.is_none() && !is_lambda && !is_like_another {
                let name = tree.name_span(function.name);
                match self.type_at(clues, self.slot_named(function.name), What::Result) {
                    Ok(ty) => {
                        let mut found = self.found_type(clues, What::Result, name, function.header.after(), ty);
                        if function.yields && function.remarks.is_async {
                            found.ty.insert_str(0, "Async");
                        }
                        if own.contains(&(number as u32)) {
                            match self.out.known.sure(ty.0) {
                                Ty::Class(_) if self.out.known.sure(ty.0) == ty.0 => found.ty = "Self".into(),
                                Ty::Class(_) => found.ty = "Self | None".into(),
                                _ => {}
                            }
                            if found.ty.starts_with("Self") {
                                found.classes.clear();
                            }
                        }
                        all.push(found);
                    }
                    // Without its parameters, nobody can know the result either.
                    Err(problem) if problem.others.is_empty() && problems.len() > before => implied.push(name),
                    Err(problem) => problems.push(problem),
                }
            }
        }
        let classes = &self.out.known.classes[self.out.known.prelude as usize..];
        let classes = classes.iter().filter(|class| class.kind == ClassKind::Written);
        let fields = classes.flat_map(|class| {
            // One that says that another one is missing isn't in the program.
            let is_hidden =
                |at: usize| class.fields.iter().any(|field| field.lack.is_some_and(|l| l.at as usize == at));
            class.fields.iter().enumerate().filter(move |&(at, _)| !is_hidden(at)).map(|(_, field)| field)
        });
        let fields = fields.filter(|field| field.declared.is_none() && !tree.apart.contains(&field.name.sym));
        let fields: Vec<Name> = fields.map(|field| field.name).collect();
        let known = |name: &Name| Some((name_at(self.source, name.at), self.out.known.name(clues.known(name.at)?)));
        let attributes = fields.iter().filter_map(known).collect();
        let tuples = tree.untyped.iter().filter_map(|of| self.found_tuple(clues, of, &mut problems)).collect();
        for name in fields.into_iter().filter(|&name| !tree.is_untyped(name)) {
            if clues.generic.get(&clues.root(name.at)).is_some_and(|found| found.is_plain || found.text.is_none()) {
                continue;
            }
            let is_plain = clues.plain.get(&name.at).is_some_and(|&plain| clues.known(name.at) == Some(plain));
            let is_told = clues.vague.contains_key(&name.at) || clues.meant.contains(&name.at);
            if is_plain && !is_told && !clues.needs_opened(name.at) {
                continue;
            }
            self.found_name(clues, (What::Attribute, name.at, tree.name_span(name)), &mut all, &mut problems);
        }
        let params = tree.functions.iter().flat_map(|function| tree.params(function)).map(|param| param.name);
        let functions = tree.functions.iter().map(|function| function.name);
        let done: HashSet<Slot> =
            params.chain(functions).map(|name| name.at).chain(all.iter().map(|found| found.name.lo)).collect();
        let set = tree.stmts.iter().filter_map(|stmt| match stmt.kind {
            StmtKind::Assign { target, .. }
            | StmtKind::AssignSame { target, .. }
            | StmtKind::Named { target, .. }
            | StmtKind::For { target, .. } => Some(target.at),
            _ => None,
        });
        let set: HashSet<Slot> = set.collect();
        let targets = tree.stmts.iter().filter_map(|stmt| stmt.kind.sets()).map(|set| set.0);
        let after_type: HashSet<Slot> =
            targets.filter(|name| tree.after_type.contains(&name.sym)).map(|name| name.at).collect();
        let displays = tree.stmts.iter().filter_map(|stmt| match stmt.kind {
            StmtKind::Assign { target, value } if self.is_display(value) => Some(target.at),
            _ => None,
        });
        let displays: HashSet<Slot> = displays.collect();
        let facts = clues.facts.iter().filter(|(slot, _)| set.contains(slot));
        for (&slot, evidence) in facts {
            if clues.generic.get(&clues.root(slot)).is_some_and(|found| found.is_plain || found.text.is_none()) {
                continue;
            }
            // Without a type, a variable has that of its first value.
            let first = evidence.seen.first().map(|first| first.0);
            let known = clues.known(slot);
            let is_plain = first == known && known.is_some_and(|ty| self.out.known.is_complete(ty));
            // One that can be several functions needs to say so.
            let is_several = || evidence.seen.len() > 1 && known.is_some_and(|ty| self.has_function(ty));
            // `[Circle(), Square()]` alone is no list of `Shape`, if that is a protocol.
            let is_wider = || displays.contains(&slot) && known.is_some_and(|ty| self.holds_protocol(ty));
            let is_told = clues.vague.contains_key(&slot)
                || clues.meant.contains(&slot)
                || clues.needs_opened(slot)
                || after_type.contains(&slot);
            let needs_one = is_told || is_several() || is_wider();
            let is_plain = is_plain && !needs_one;
            if !done.contains(&slot) && !self.source.is_built_in(Span::new(slot, slot)) && !is_plain {
                self.found_name(clues, (What::Variable, slot, name_at(self.source, slot)), &mut all, &mut problems);
            }
        }
        all.sort_by_key(|found| found.at.lo);
        all.dedup_by_key(|found| (found.at.lo, found.name.lo));
        let (calls, varied) = (self.calls(clues, &clues.values), self.varied(&varied));
        let mixed = self.mixed(clues);
        let clashes = clues.clashes || !mixed.is_empty();
        let in_loops = self.out.known.in_loops.iter();
        let in_loops =
            in_loops.map(|(&class, &item)| (self.out.known.name(Ty::Class(class)), self.out.known.name(item)));
        let in_loops = in_loops.collect();
        Answer {
            found: all,
            tuples,
            problems,
            implied,
            calls,
            attributes,
            in_loops,
            varied,
            mixed,
            clashes,
            has_met_numbers: self.out.known.has_met_numbers,
            shows_numbers: clues.shows_numbers,
            other: self.out.known.mixes.as_ref().map_or(Mixing::Classes, |mixes| mixes.other),
        }
    }

    /// The types of all parts that a call of `namedtuple` names, or nothing if one isn't known.
    fn found_tuple(&mut self, clues: &Clues, of: &Untyped, problems: &mut Vec<Diagnostic>) -> Option<FoundTuple> {
        let tree = self.tree;
        let class = &tree.classes[of.class as usize];
        let (before, mut parts) = (problems.len(), vec![]);
        for param in &tree.params[class.fields.range()] {
            let name = tree.name_span(param.name);
            match self.type_at(clues, self.slot_named(param.name), What::Attribute) {
                Ok(ty) => {
                    let found = self.found_type(clues, What::Attribute, name, name.after(), ty);
                    parts.push(TypedPart { found, default: param.default.map(|value| self.span_of_default(value)) });
                }
                Err(problem) => problems.push(problem),
            }
        }
        let is_whole = problems.len() == before;
        is_whole.then(|| FoundTuple { of: of.clone(), class: tree.name_span(class.name), parts })
    }

    /// Where the value of a default is written, which can be that of a hidden variable.
    fn span_of_default(&self, value: ExprId) -> Span {
        let variable = |sym: Sym| self.tree.shared.iter().find(|shared| shared.target.sym == sym);
        let shared = if let Expr::Name(sym) = self.tree[value] { variable(sym) } else { None };
        self.tree.span(shared.map_or(value, |shared| shared.value))
    }

    /// Whether an `__eq__`, or one that it replaces, is ready for objects of other classes.
    fn takes_anything(&self, clues: &Clues, function: &Function, ty: Ty) -> bool {
        let name = function.name.sym;
        let Some(class) = function.class.filter(|_| matches!(name, Sym::EQ | Sym::NE)) else { return false };
        let base = Ty::Class(self.out.known.root(class as u16));
        let slot = clues.root(self.slot_named(function.name));
        self.out.known.sure(ty) != ty && self.out.known.sure(ty) == base
            || self.tree.functions.iter().filter(|other| clues.root(self.slot_named(other.name)) == slot).any(|other| {
                let first = self.tree[other.body.0].kind;
                other.returns.is_some() && other.name.at != function.name.at
                    || matches!(first, StmtKind::If { test, .. } if self.tests_class(test))
                    || matches!(first, StmtKind::Return(Some(test)) if self.tests_class(test))
            })
    }

    fn tests_class(&self, test: ExprId) -> bool {
        match self.tree[test] {
            Expr::Unary(UnaryOp::Not, inner) => self.tests_class(inner),
            Expr::And(items) | Expr::Or(items) => self.tests_class(self.tree.items[items.start as usize]),
            Expr::Call { callee, .. } => callee == Sym::of(Builtin::IsInstance),
            _ => false,
        }
    }

    /// `self.name`, where only the name is known.
    fn whole_attribute(&self, name: Span) -> Span {
        let before = &self.source.padded()[..name.lo as usize];
        let start = before.trim_end_matches(|c: char| c == '.' || c == '_' || c.is_alphanumeric()).len();
        Span::new(start as u32, name.hi)
    }

    /// An attribute or a variable only needs a type if the checker doesn't see it at once.
    fn found_name(
        &mut self,
        clues: &Clues,
        (what, slot, name): (What, Slot, Span),
        all: &mut Vec<Found>,
        problems: &mut Vec<Diagnostic>,
    ) {
        let text = self.source.padded();
        let after = text[name.hi as usize..].trim_start_matches(' ');
        let line = text[..name.lo as usize].rsplit(['\n', ';']).next().unwrap_or("").trim();
        let is_alone =
            if what == What::Attribute { line.ends_with('.') && !line.contains([',', '=']) } else { line.is_empty() };
        let is_alone = is_alone && after.starts_with('=') && !after.starts_with("==") && !self.is_chained(name);
        let class = self.class_with_fields(name.lo).map(|class| class.like);
        if class == Some(Like::Tuple) {
            // Python makes a part of the tuple of everything that has a type.
            return;
        }
        let is_vague = clues.vague.contains_key(&slot);
        match self.type_at(clues, slot, what) {
            Ok(ty) if is_alone || is_vague => {
                let mut found = self.found_type(clues, what, name, name.after(), ty);
                if class.is_some() {
                    found.ty = format!("ClassVar[{}]", found.ty);
                }
                all.push(found);
            }
            Ok(ty) => {
                let mut found = self.found_type(clues, what, name, name.after(), ty);
                let whole = if what == What::Attribute { self.whole_attribute(name) } else { name };
                if let Some((at, line)) = self.declaration(whole, &found.ty) {
                    (found.at, found.line) = (at, Some(line));
                    all.push(found);
                }
            }
            Err(problem) if is_vague => problems.push(problem),
            _ => {}
        }
    }

    /// The type that everything at a slot fits, or why there is none.
    fn type_at(&mut self, clues: &Clues, slot: Slot, what: What) -> Result<(Ty, bool), Diagnostic> {
        let root = clues.root(slot);
        if let Some(found) = clues.generic.get(&root).filter(|found| found.text.is_some()) {
            return Ok((found.ty, found.is_guess));
        }
        let name = name_at(self.source, slot);
        let text = self.source.snippet(name);
        // What is wrong is the type, if there is one.
        let name = clues.vague.get(&slot).copied().unwrap_or(name);
        let slots = clues.same.get(&root).map_or(&[][..], |slots| slots);
        let same: Vec<&Evidence> = slots.iter().filter_map(|other| clues.facts.get(other)).collect();
        let mut seen: Vec<(Ty, Span)> = same.iter().flat_map(|facts| facts.seen.iter().copied()).collect();
        let is_open = same.iter().any(|facts| facts.is_open) && !clues.is_proven(slot);
        let is_called = !seen.is_empty() || clues.called.contains(&slot);
        seen.extend(slots.iter().filter_map(|other| clues.defaults.get(other)));
        seen.extend(clues.guesses.get(&slot));
        let written = slots.iter().find_map(|slot| clues.written.get(slot));
        if let Some(&written) = written {
            seen = vec![written];
        }
        if clues.endless.contains(&root) {
            let title = format!("`{text}` would have to contain itself");
            let problem = Diagnostic::new("E0204", title, name, "");
            let problem = seen.iter().fold(problem, |problem, &(_, at)| problem.also(at, ""));
            return Err(problem.help("give what is made of it a name of its own"));
        }
        let is_asked = slots.iter().any(|slot| clues.asked.contains(slot));
        let is_loop = slots.iter().any(|slot| clues.loops.contains(slot));
        let mut all = Ty::Unknown;
        for (index, &(ty, at)) in seen.iter().enumerate() {
            let blend = |types: &mut Types, a: Ty, b: Ty| match what {
                What::Parameter => types.blend_given(a, b, is_asked, is_loop),
                _ => types.blend(a, b).map(|both| both.0),
            };
            let Some(both) = blend(&mut self.out.known, all, ty) else {
                let (first, before) = seen[..index]
                    .iter()
                    .copied()
                    .find(|&(before, _)| blend(&mut self.out.known, before, ty).is_none())
                    .unwrap_or(seen[0]);
                let title = format!("no type fits everything that `{text}` {}", what.verb());
                let problem = Diagnostic::new("E0204", title, name, "")
                    .also(before, format!("this is {}", self.a(first)))
                    .also(at, format!("this is {}", self.a(ty)));
                return Err(problem.help(what.way_out()));
            };
            all = both;
        }
        if written.is_none() && clues.is_needed(slot) || what == What::Result && self.is_always_there(clues, slot) {
            all = self.out.known.sure(all);
        }
        let is_function = what == What::Result;
        all = match self.as_written(clues, all, 0) {
            Ok(ty) => ty,
            Err(Problem::Endless) => {
                let title = format!("`{text}` would have to take or return itself");
                let problem = Diagnostic::new("E0204", title, name, "");
                return Err(problem.help("a class with a method `__call__` can do that"));
            }
            Err(Problem::Count([(first, one), (second, other)])) => {
                let which = if what == What::Result { "that" } else { "in" };
                let ends = if what == What::Result { " returns" } else { "" };
                let title = format!("the function {which} `{text}`{ends} gets different numbers of arguments");
                let problem = Diagnostic::new("E0204", title, name, "")
                    .also(one, format!("here it is {first}"))
                    .also(other, format!("here it is {second}"));
                return Err(problem.help("`Callable[...]` always takes the same number, so write down all of them"));
            }
        };
        let is_asked_for = |function: &&Function| {
            let class = function.class.map(|class| &self.tree.classes[class as usize]);
            function.remarks.is_abstract && class.is_some_and(|class| class.protocol != Protocol::No)
        };
        let named = |function: &&Function| slot_for(self.source, self.tree, function.name) == slot;
        if seen.is_empty() && is_function && self.tree.functions.iter().filter(is_asked_for).any(|f| named(&f)) {
            let title = format!("nothing says what `{text}` returns");
            let problem = Diagnostic::new("E0204", title, name, "");
            return Err(problem.help("no class here has all that this protocol asks for, so only you can tell"));
        }
        if seen.is_empty() && !is_open && is_function {
            // It never returns, or only with an exception.
            return Ok((Ty::None, false));
        }
        if !self.out.known.is_complete(all)
            && !matches!(self.out.known.sure(all), Ty::Each(_))
            && !(is_function && all == Ty::None)
        {
            let title = match (all, what) {
                (Ty::Unknown, What::Result) => format!("nothing says what `{text}` returns"),
                (Ty::Unknown, _) => format!("nothing says what type `{text}` has"),
                (Ty::None, _) => format!("nothing says what type `{text}` has when it isn't `None`"),
                _ => format!("nothing says what is in `{text}`"),
            };
            let problem = Diagnostic::new("E0204", title, name, "");
            return Err(match what {
                What::Parameter if !is_called => problem.help("nobody calls the function, so only you can tell"),
                _ => problem.help("what it depends on needs a type first"),
            });
        }
        let is_guess = clues.guesses.contains_key(&slot) || is_open || !is_called;
        Ok((all, is_guess))
    }

    /// Whether a function never returns `None`, although another one does that is used in the same
    /// places. Whoever is ready for `None` can do without it.
    fn is_always_there(&self, clues: &Clues, slot: Slot) -> bool {
        let is_method = |function: &&Function| function.name.at == slot && function.class.is_some();
        let is_there = |ty: Ty| ty != Ty::None && self.out.known.sure(ty) == ty;
        let own = clues.facts.get(&slot).filter(|own| !own.is_open && !own.seen.is_empty());
        own.is_some_and(|own| own.seen.iter().all(|seen| is_there(seen.0)))
            && !self.tree.functions.iter().any(|function| is_method(&function))
    }

    /// A tuple whose items are all the same to the function can be anything else with items.
    fn widen(&mut self, clues: &Clues, slot: Slot, ty: &mut Ty) {
        let tuple = self.out.known.sure(*ty);
        let all = clues.same.get(&clues.root(slot)).into_iter().flatten();
        let mut uses = all.map(|slot| clues.uses.get(slot));
        if let Some(part) = self.out.known.same_parts(tuple)
            && uses.all(|uses| uses.is_some_and(|uses| !uses.takes_apart))
        {
            let each = self.out.known.each_of(part);
            *ty = if tuple == *ty { each } else { self.out.known.maybe(each) };
        }
    }

    /// The least that a parameter needs, if all that it gets can do that.
    fn view_of_all(&self, clues: &Clues, slot: Slot) -> View {
        let slots = clues.same.get(&clues.root(slot)).map_or(&[][..], |slots| slots);
        let given = slots.iter().filter_map(|slot| clues.facts.get(slot)).map(|facts| facts.view).max();
        let given = given.unwrap_or_default();
        let needed = slots.iter().map(|slot| clues.uses.get(slot).map_or(View::Sequence, |uses| uses.view)).min();
        given.max(needed.unwrap_or_default())
    }

    fn found_type(&self, clues: &Clues, what: What, name: Span, at: Span, (ty, is_guess): (Ty, bool)) -> Found {
        let mut classes = vec![];
        self.out.known.classes_in(ty, &mut classes);
        // `Stack[Card]` has a `Card` in it too.
        let mut next = 0;
        while let Some(&class) = classes.get(next) {
            next += 1;
            for &ty in self.types_given_to(class) {
                self.out.known.classes_in(ty, &mut classes);
            }
        }
        let class = |class: u16| {
            let class = &self.out.known.classes[class as usize];
            let name = class.text.split('[').next().unwrap_or_default();
            (name.to_string(), self.source.file_of(class.name.at))
        };
        let generic = clues.generic.get(&clues.root(name.lo)).and_then(|found| found.text.clone());
        let mut text = generic.unwrap_or_else(|| self.out.known.name(ty));
        if what == What::Parameter && matches!(self.out.known.sure(ty), Ty::Each(_)) {
            text = text.replace("Iterator[", &format!("{}[", self.view_of_all(clues, name.lo).name()));
        }
        let first = clues.facts.get(&name.lo).and_then(|facts| facts.seen.first()).map(|first| first.1);
        let guess = clues.guesses.get(&name.lo).map(|guess| guess.1).filter(|at| at.lo < at.hi);
        let because = guess.or(first);
        let classes = classes.into_iter().map(class).collect();
        let sides = if text.replace(" | None", "").contains(" | ") { self.sides(clues, name.lo, ty) } else { vec![] };
        let there = clues.vague.get(&name.lo);
        let at = there.copied().unwrap_or(at);
        Found { what, name, at, is_there: there.is_some(), ty: text, classes, is_guess, line: None, because, sides }
    }

    /// The first place for each type that a union is made of, or for each of the values if they
    /// are in the same list.
    fn sides(&self, clues: &Clues, slot: Slot, all: Ty) -> Vec<(String, Span)> {
        let known = &self.out.known;
        let slots = clues.same.get(&clues.root(slot)).map_or(&[][..], |slots| slots);
        let slots = || slots.iter().chain([&slot]);
        let facts = slots().filter_map(|slot| clues.facts.get(slot));
        let seen: Vec<(Ty, Span)> = facts.flat_map(|facts| facts.seen.iter().copied()).collect();
        let first_of_each = |mut seen: Vec<(Ty, Span)>| {
            seen.sort_by_key(|(_, at)| at.lo);
            let mut sides: Vec<(String, Span)> = vec![];
            for (ty, at) in seen {
                let text = known.name(known.sure(ty));
                let is_part = known.is_complete(ty) && known.sure(ty) != known.sure(all);
                if is_part && sides.iter().all(|side| side.0 != text) {
                    sides.push((text, at));
                }
            }
            Some(sides).filter(|sides| sides.len() > 1)
        };
        let values = slots().filter_map(|slot| clues.mixed_values.get(*clues.mixed_in.get(slot)?));
        first_of_each(seen).or_else(|| values.cloned().find_map(first_of_each)).unwrap_or_default()
    }
}

//! Types for decorators that fit any function. A function with `*args, **kwargs` that passes both
//! on to another function has the same parameters as that one. `P` stands for those parameters, and
//! `R` for the result.

use super::{Group, Project};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use typhon_base::{Source, Span};
use typhon_check::{Found, Mixing, What};
use typhon_syntax::{Expr, ExprId, Function, Given, List, Param, StmtId, StmtKind, Sym, Tree};

/// The class for the results of unknown functions, only used during the search for types.
const ANY_RESULT: &str = "AnyResult__";

/// A function that gets another function, and those that pass their arguments on to it.
struct Passing {
    /// The parameter that is called with `*args, **kwargs`.
    called: Param,
    /// The function with that parameter. It passes the arguments on itself, or contains the
    /// function that does.
    taker: usize,
    /// All functions that pass their arguments on to `called`.
    wrappers: Vec<usize>,
    /// The function that returns the decorator, as `retry` does in `@retry(3)`.
    maker: Option<usize>,
}

impl Passing {
    /// The function that has the type parameters.
    fn top(&self) -> usize {
        self.maker.unwrap_or(self.taker)
    }
}

/// A type as text, with the classes in it.
type Returned = (String, Vec<(String, usize)>);

/// What is known about one `Passing`.
#[derive(Default)]
struct Choice {
    /// The type that the wrappers return.
    result: Option<Returned>,
    /// The type that the called function returns, if it has to be a certain one.
    value: Option<Returned>,
}

/// The names of the type parameters in one file, and whether the file has them already.
struct Names {
    params: String,
    result: String,
    are_there: bool,
}

struct Finder<'a, 't> {
    source: &'a Source,
    tree: &'a Tree<'t>,
}

/// The program with types for all such functions, if there are any.
pub fn typed(project: &Project, group: &Group, source: &Source) -> Result<Option<Project>, String> {
    let (tree, _) = typhon_syntax::parse_partly(source);
    let finder = Finder { source, tree: &tree };
    let all = finder.all();
    if all.is_empty() {
        return Ok(None);
    }
    // The result of such a function can depend on that of the called one, which can be anything.
    let found = finder.look(project, group, (vec![], finder.with_any_result(&all)))?;
    let result = |one: &Passing, found: &BTreeMap<usize, Returned>| finder.only(one.wrappers.iter().copied(), found);
    let mut choices: Vec<Choice> = all.iter().map(|one| Choice { result: result(one, &found), value: None }).collect();
    let open: Vec<usize> = (0..all.len()).filter(|&at| choices[at].result.is_none()).collect();
    if !open.is_empty() {
        // `func(*args, **kwargs) + 1` needs a number.
        let found = finder.look(project, group, finder.types(&all, &choices))?;
        for &at in &open {
            choices[at].value = finder.value(&all, &choices, at, &found);
        }
        let found = finder.look(project, group, finder.types(&all, &choices))?;
        for &at in &open {
            let result = result(&all[at], &found).or_else(|| choices[at].value.clone());
            choices[at].result = result.or_else(|| Some((ANY_RESULT.into(), vec![])));
        }
    }
    let mut new = project.copy();
    let (types, edits) = finder.types(&all, &choices);
    new.write(source, &types, edits);
    Ok(Some(new))
}

impl Finder<'_, '_> {
    /// The type that each function returns, by its number, in a program with these changes.
    fn look(
        &self,
        project: &Project,
        group: &Group,
        (types, edits): (Vec<Found>, Vec<(Span, String)>),
    ) -> Result<BTreeMap<usize, Returned>, String> {
        let mut draft = project.copy();
        draft.write(self.source, &types, edits);
        let source = draft.source(group)?;
        let (tree, _) = typhon_syntax::parse_partly(&source);
        let places = Finder { source: &source, tree: &tree }.places();
        let answer = project.answers.types(&source, Mixing::Nothing);
        let results = answer.found.iter().filter(|found| found.what == What::Result);
        let results: BTreeMap<u32, Returned> =
            results.map(|found| (found.name.lo, (found.ty.clone(), found.classes.clone()))).collect();
        let before = self.places();
        let result = |(number, function): (usize, &Function)| {
            let place = before.binary_search(&function.name.at).ok()?;
            Some((number, results.get(places.get(place)?)?.clone()))
        };
        Ok(self.tree.functions.iter().enumerate().filter_map(result).collect())
    }

    /// The type that all of these functions return, if it is the same.
    fn only(&self, mut all: impl Iterator<Item = usize>, found: &BTreeMap<usize, Returned>) -> Option<Returned> {
        // `None` is only certain for a function without any `return` of a value.
        let result = |number: usize| {
            found.get(&number).filter(|returned| returned.0 != "None" || self.results(number).is_empty())
        };
        let first = result(all.next()?)?;
        all.all(|number| result(number).is_some_and(|other| other.0 == first.0)).then(|| first.clone())
    }

    /// The type that all functions return that are passed to `all[at]`, if it is the same.
    fn value(
        &self,
        all: &[Passing],
        choices: &[Choice],
        at: usize,
        found: &BTreeMap<usize, Returned>,
    ) -> Option<Returned> {
        let exprs = (1..self.tree.exprs.len()).map(ExprId::new);
        let given = exprs.filter_map(|id| self.given(all, id)).filter(|given| given.0 == at);
        let mut values = given.map(|(_, value)| self.returned(all, choices, value, found));
        let first = values.next()??;
        values.all(|other| other.is_some_and(|other| other.0 == first.0)).then_some(first)
    }

    /// Which of these a call is for, and the function that it passes.
    fn given(&self, all: &[Passing], id: ExprId) -> Option<(usize, ExprId)> {
        let tree = self.tree;
        let is = |number: usize, name: Sym| tree.functions[number].name.sym == name;
        let (callee, is_made, args) = match tree[id] {
            Expr::Call { callee, args } => (callee, false, args),
            Expr::Apply(args) => match tree[tree.args[args.start as usize].value] {
                Expr::Name(name) => (name, false, List { start: args.start + 1, len: args.len - 1 }),
                Expr::Call { callee, .. } => (callee, true, List { start: args.start + 1, len: args.len - 1 }),
                _ => return None,
            },
            _ => return None,
        };
        let is_it = |one: &Passing| match one.maker {
            Some(maker) => is_made && is(maker, callee),
            None => !is_made && is(one.taker, callee),
        };
        let at = all.iter().position(is_it)?;
        let taker = &tree.functions[all[at].taker];
        let place = tree.params(taker).iter().position(|param| param.name.at == all[at].called.name.at)?;
        let arg = tree.args[args.range()].get(place - usize::from(taker.inner.is_some()))?;
        arg.name.is_none().then_some((at, arg.value))
    }

    /// The type that the function returns that is the value of an expression.
    fn returned(
        &self,
        all: &[Passing],
        choices: &[Choice],
        value: ExprId,
        found: &BTreeMap<usize, Returned>,
    ) -> Option<Returned> {
        if let Expr::Name(name) = self.tree[value] {
            let number = self.tree.functions.iter().position(|function| function.name.sym == name)?;
            let written = self.tree.functions[number].returns;
            let written = written.map(|ty| (self.source.snippet(self.tree.span(ty)).to_string(), vec![]));
            return written.or_else(|| found.get(&number).cloned());
        }
        let (at, inner) = self.given(all, value)?;
        let (ty, mut classes) = choices[at].result.clone()?;
        if !ty.contains(ANY_RESULT) {
            return Some((ty, classes));
        }
        let (inner, more) = self.returned(all, choices, inner, found)?;
        classes.extend(more);
        Some((ty.replace(ANY_RESULT, &inner), classes))
    }

    /// The places of the names of all functions of the program, in the order of the text.
    fn places(&self) -> Vec<u32> {
        let own = self.tree.functions.iter().map(|function| function.name.at);
        let mut own: Vec<u32> = own.filter(|&at| !Source::is_library(self.source.file_of(at))).collect();
        own.sort_unstable();
        own.dedup();
        own
    }

    fn all(&self) -> Vec<Passing> {
        let mut all: Vec<Passing> = vec![];
        for (number, function) in self.tree.functions.iter().enumerate() {
            let is_own = !Source::is_library(self.source.file_of(function.name.at)) && !function.remarks.is_hidden;
            let Some(found) = is_own.then_some(number).and_then(|number| self.passing(number)) else { continue };
            match all.iter_mut().find(|other| other.top() == found.top()) {
                Some(other) if other.called.name.at == found.called.name.at => other.wrappers.extend(found.wrappers),
                // One `P` can't stand for two functions.
                Some(_) => {}
                None => all.push(found),
            }
        }
        all
    }

    /// The function around another one, if it returns that one.
    fn around(&self, inner: usize) -> Option<usize> {
        let outer = self.tree.functions[inner].inner?.outer? as usize;
        self.results(outer).iter().any(|&value| self.is_function(value, inner)).then_some(outer)
    }

    fn passing(&self, wrapper: usize) -> Option<Passing> {
        let tree = self.tree;
        let code = &tree.functions[wrapper];
        let [own @ .., args, others] = tree.params(code) else { return None };
        let is_pair = args.given == Given::Rest && others.given == Given::Others;
        if !is_pair || code.yields || ![args, others].iter().all(|param| self.is_open(param.ty)) {
            return None;
        }
        let exprs = (code.exprs.0..code.exprs.1).map(|id| ExprId::new(id as usize));
        let called = exprs.filter_map(|id| self.passed_to(id, args.name.sym, others.name.sym)).next()?;
        let takes = |function: usize| {
            let param = tree.params(&tree.functions[function]).iter().find(|param| param.name.sym == called)?;
            (param.given == Given::ByPlaceOrName && param.default.is_none() && self.is_open(param.ty)).then_some(*param)
        };
        if let Some(called) = takes(wrapper) {
            return self.checked(Passing { called, taker: wrapper, wrappers: vec![wrapper], maker: None });
        }
        // The first parameter of a function inside of another one is the function itself.
        let taker = self.around(wrapper).filter(|_| own.len() == 1)?;
        let called = takes(taker)?;
        let maker = if tree.functions[taker].inner.is_some() { Some(self.around(taker)?) } else { None };
        let is_only = tree.params(&tree.functions[taker]).len() == 2;
        self.checked(Passing { called, taker, wrappers: vec![wrapper], maker }).filter(|_| maker.is_none() || is_only)
    }

    fn checked(&self, found: Passing) -> Option<Passing> {
        let top = &self.tree.functions[found.top()];
        let headers = found.wrappers.iter().copied().chain([found.taker, found.top()]);
        let is_open = headers.map(|function| &self.tree.functions[function]).all(|code| self.is_open(code.returns));
        (is_open && top.inner.is_none() && top.class.is_none() && top.generic.is_none()).then_some(found)
    }

    /// Whether a type is missing, or says nothing about the function.
    fn is_open(&self, ty: Option<ExprId>) -> bool {
        let Some(ty) = ty else { return true };
        let text = self.source.snippet(self.tree.span(ty));
        let text = text.strip_prefix("typing.").unwrap_or(text);
        matches!(text, "Any" | "object" | "Callable" | "Callable[..., Any]" | "FunctionType")
    }

    /// The name in `name(*args, **kwargs)`.
    fn passed_to(&self, id: ExprId, args: Sym, others: Sym) -> Option<Sym> {
        let Expr::Call { callee, args: given } = self.tree[id] else { return None };
        let [first, second] = &self.tree.args[given.range()] else { return None };
        let Expr::Spread(items) = self.tree[first.value] else { return None };
        let is_all = matches!(self.tree[items], Expr::Name(name) if name == args)
            && matches!(self.tree[second.value], Expr::Name(name) if name == others)
            && second.name.is_some_and(|name| name.sym == Sym::OTHERS);
        is_all.then_some(callee)
    }

    fn is_function(&self, value: ExprId, number: usize) -> bool {
        match self.tree[value] {
            Expr::Name(name) => name == self.tree.functions[number].name.sym,
            Expr::Closure { function, .. } => function as usize == number,
            _ => false,
        }
    }

    /// The values that a function returns, without those of the functions inside of it.
    fn results(&self, number: usize) -> Vec<ExprId> {
        let (mut at, end) = self.tree.functions[number].body;
        let mut all = vec![];
        while at < end {
            let stmt = &self.tree[at];
            if let StmtKind::Return(Some(value)) = stmt.kind {
                all.push(value);
            }
            at = if let StmtKind::Def(_) = stmt.kind { stmt.end } else { StmtId(at.0 + 1) };
        }
        all
    }

    /// The names that the file has for `P` and `R`, or free ones.
    fn names(&self, file: usize) -> Names {
        let text = self.source.text_of(file);
        let made = |by: &str| {
            text.lines().find_map(|line| {
                let (name, value) = line.split_once(" = ")?;
                let value = ["typing.", "t."].iter().find_map(|module| value.strip_prefix(module)).unwrap_or(value);
                let is_it = ['"', '\''].iter().any(|quote| value.trim_end() == format!("{by}({quote}{name}{quote})"));
                is_it.then(|| name.to_string())
            })
        };
        if let (Some(params), Some(result)) = (made("ParamSpec"), made("TypeVar")) {
            return Names { params, result, are_there: true };
        }
        let words: HashSet<&str> = text.split(|c: char| c != '_' && !c.is_alphanumeric()).collect();
        let free =
            |names: [&str; 3]| names.into_iter().find(|name| !words.contains(name)).unwrap_or(names[2]).to_string();
        Names { params: free(["P", "Q", "_P"]), result: free(["R", "T", "_R"]), are_there: false }
    }

    /// The calls with which a function passes everything on.
    fn calls(&self, wrapper: usize) -> Vec<ExprId> {
        let code = &self.tree.functions[wrapper];
        let Some([args, others]) = self.tree.params(code).last_chunk() else { return vec![] };
        let exprs = (code.exprs.0..code.exprs.1).map(|id| ExprId::new(id as usize));
        exprs.filter(|&id| self.passed_to(id, args.name.sym, others.name.sym).is_some()).collect()
    }

    /// Edits that replace the result of the called function with an object of a new class.
    fn with_any_result(&self, all: &[Passing]) -> Vec<(Span, String)> {
        let mut edits = vec![];
        let mut files = BTreeSet::new();
        for id in all.iter().flat_map(|one| &one.wrappers).flat_map(|&wrapper| self.calls(wrapper)) {
            let span = self.tree.span(id);
            files.insert(self.source.file_of(span.lo));
            edits.push((span, format!("{ANY_RESULT}()")));
        }
        for file in files {
            let end = self.source.range(file).end as u32;
            edits.push((Span::new(end, end), format!("\n\nclass {ANY_RESULT}:\n    pass\n")));
        }
        edits
    }

    /// The types to write, and the type parameters. If only `value` is known, the result is left
    /// out and still has to be found.
    fn types(&self, all: &[Passing], choices: &[Choice]) -> (Vec<Found>, Vec<(Span, String)>) {
        let (mut types, mut edits) = (vec![], vec![]);
        for (one, choice) in all.iter().zip(choices) {
            let top = &self.tree.functions[one.top()];
            let Names { params, result: free, are_there } = self.names(self.source.file_of(top.name.at));
            let (value, classes) = choice.value.clone().unwrap_or_else(|| (free.clone(), vec![]));
            if !are_there {
                let all =
                    if choice.value.is_some() { format!("[**{params}]") } else { format!("[**{params}, {free}]") };
                edits.push((self.tree.name_span(top.name).after(), all));
            }
            types.push(self.param(&one.called, format!("Callable[{params}, {value}]"), &classes));
            for &wrapper in &one.wrappers {
                let Some([args, others]) = self.tree.params(&self.tree.functions[wrapper]).last_chunk() else {
                    continue;
                };
                types.push(self.param(args, format!("{params}.args"), &[]));
                types.push(self.param(others, format!("{params}.kwargs"), &[]));
            }
            let returns = match &choice.result {
                Some((result, classes)) => (result.replace(ANY_RESULT, &value), classes.clone()),
                None if choice.value.is_some() => continue,
                None => (value.clone(), classes.clone()),
            };
            for &wrapper in &one.wrappers {
                types.push(self.result(wrapper, returns.0.clone(), &returns.1));
            }
            let made = format!("Callable[{params}, {}]", returns.0);
            if !one.wrappers.contains(&one.taker) {
                types.push(self.result(one.taker, made.clone(), &returns.1));
            }
            if let Some(maker) = one.maker {
                let classes: Vec<_> = classes.iter().chain(&returns.1).cloned().collect();
                types.push(self.result(maker, format!("Callable[[Callable[{params}, {value}]], {made}]"), &classes));
            }
        }
        (types, edits)
    }

    fn param(&self, param: &Param, ty: String, classes: &[(String, usize)]) -> Found {
        let name = self.tree.name_span(param.name);
        self.found(What::Parameter, name, param.ty, name.after(), (ty, classes.to_vec()))
    }

    fn result(&self, number: usize, ty: String, classes: &[(String, usize)]) -> Found {
        let function = &self.tree.functions[number];
        let name = self.tree.name_span(function.name);
        self.found(What::Result, name, function.returns, function.header.after(), (ty, classes.to_vec()))
    }

    fn found(&self, what: What, name: Span, there: Option<ExprId>, at: Span, (ty, classes): Returned) -> Found {
        Found {
            what,
            name,
            at: there.map_or(at, |ty| self.tree.span(ty)),
            is_there: there.is_some(),
            ty,
            classes,
            is_guess: false,
            line: None,
            because: None,
            sides: vec![],
        }
    }
}

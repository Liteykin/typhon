//! Which variables are certainly set at a point.
//!
//! Code is made of blocks, so a variable that is set stays set until its block ends.
//! Keeping a list of what each block added, and taking it back at the end, answers
//! every question in one step and never copies a set.

use crate::Ty;
use crate::narrow::Fact;
use crate::walk::Checker;
use typhon_base::{Diagnostic, Set, Span};
use typhon_syntax::{ExprId, MethodKind, Name, StmtId, Tree};

const NEVER: u32 = u32::MAX;

/// Places in time are numbers of statements. A statement's effect counts from the next one.
#[derive(Default)]
pub(crate) struct Flow {
    /// For each variable, since when it is set, or [`NEVER`] for "not here".
    since: Vec<u32>,
    /// What was set, in order.
    trail: Vec<u32>,
    /// False after a `return`, `break` or `continue`.
    pub reachable: bool,
    /// What tests say about this point. See `narrow.rs`.
    pub facts: Vec<Fact>,
    /// The calls that ended what was known about the type of a path.
    pub ended: Vec<(u32, ExprId)>,
    /// The paths whose type comes from a value that belongs to a `Literal`.
    pub by_kind: Vec<u32>,
    /// What was called since the last look at these facts, and where. `None` stands for any
    /// generator.
    pub hidden: Vec<(ExprId, Option<u32>)>,
    /// One entry per loop around this point: what holds at every `break` so far.
    breaks: Vec<(usize, Exit)>,
    /// Stretches of the module's code where a variable was set only for a while.
    stretches: Vec<(u32, u32, u32)>,
    /// What the objects of a class share, if that is set wherever the class is there.
    with_class: Set,
    log: bool,
}

/// What a block set, and what isn't `None` at its end. `None` if that can't be reached.
pub(crate) type Exit = Option<(Vec<u32>, Vec<Fact>)>;

impl Flow {
    pub fn start(&mut self, variables: usize, is_module: bool) {
        self.since.clear();
        self.since.resize(variables, NEVER);
        self.trail.clear();
        self.facts.clear();
        self.ended.clear();
        self.by_kind.clear();
        self.hidden.clear();
        self.reachable = true;
        self.log = is_module;
    }

    /// Makes room for the variable of a comprehension, which is set wherever it can be read.
    pub fn add(&mut self, from: StmtId) {
        self.since.push(from.0);
    }

    #[inline]
    pub fn set(&mut self, variable: u32, from: StmtId) {
        let since = &mut self.since[variable as usize];
        if self.reachable && *since == NEVER {
            *since = from.0;
            self.trail.push(variable);
        }
    }

    #[inline]
    pub fn has(&self, variable: u32) -> bool {
        !self.reachable || self.since[variable as usize] != NEVER
    }

    pub fn mark(&self) -> usize {
        self.trail.len()
    }

    /// Takes back everything since `mark`.
    fn undo(&mut self, mark: usize, end: StmtId) {
        for variable in self.trail.drain(mark..) {
            let since = std::mem::replace(&mut self.since[variable as usize], NEVER);
            if self.log {
                self.stretches.push((variable, since, end.0));
            }
        }
    }

    /// Ends one of two alternatives, and returns to the state at `mark`.
    pub fn leave(&mut self, mark: usize, end: StmtId) -> Exit {
        let exit = self.reachable.then(|| (self.trail[mark..].to_vec(), self.facts.clone()));
        self.undo(mark, end);
        exit
    }

    /// Continues after either this path or one that ended with `other`.
    pub fn join(&mut self, mark: usize, other: Exit, at: StmtId) {
        let Some((mut both, mut facts)) = other else { return };
        if self.reachable {
            both.retain(|&v| self.since[v as usize] != NEVER);
            facts.retain(|f| self.facts.contains(f));
        }
        self.undo(mark, at);
        self.reachable = true;
        self.facts = facts;
        both.into_iter().for_each(|v| self.set(v, at));
    }

    /// Continues at the end of a path that was left before, right after [`Flow::leave`].
    pub fn resume(&mut self, exit: Exit, at: StmtId) {
        self.reachable = exit.is_some();
        if let Some((sets, facts)) = exit {
            self.facts = facts;
            sets.into_iter().for_each(|v| self.set(v, at));
        }
    }

    pub fn enter_loop(&mut self) {
        self.breaks.push((self.trail.len(), None));
    }

    pub fn in_loop(&self) -> bool {
        !self.breaks.is_empty()
    }

    /// Returns what holds at every `break` of the loop, if there is one.
    pub fn leave_loop(&mut self) -> Exit {
        self.breaks.pop().expect("a loop was entered").1
    }

    pub fn add_break(&mut self) {
        let (mark, exit) = self.breaks.last_mut().expect("the parser only allows `break` in a loop");
        if self.reachable {
            match exit {
                Some((sets, facts)) => {
                    sets.retain(|&v| self.since[v as usize] != NEVER);
                    facts.retain(|fact| self.facts.contains(fact));
                }
                None => *exit = Some((self.trail[*mark..].to_vec(), self.facts.clone())),
            }
        }
        self.reachable = false;
    }

    /// Whether a variable of the module was set at an earlier point of the walk.
    fn was_set(&self, variable: u32, at: StmtId) -> bool {
        let still = self.since[variable as usize] <= at.0;
        still || self.stretches.iter().any(|&(v, from, to)| v == variable && (from..to).contains(&at.0))
    }

    /// Whether some of the code before a point sets a variable of the module.
    fn was_ever_set(&self, variable: u32, at: StmtId) -> bool {
        self.stretches.iter().any(|&(v, from, _)| v == variable && from <= at.0)
    }
}

/// A call in the module's own code. It needs everything its function uses to exist.
pub(crate) struct ModuleCall {
    pub callee: u32,
    pub at: StmtId,
    pub expr: ExprId,
    pub is_tried: bool,
    /// Whether it is only one of the functions that the called value can be.
    pub by_value: bool,
}

impl Checker<'_, '_> {
    /// Module-level code runs from top to bottom, so calling a function also needs
    /// everything that function reads to exist already.
    pub(crate) fn check_module_calls(&mut self) {
        let module = self.tree.functions.len() as u32;
        // The compiler made functions of the examples in docstrings, so these were always there.
        if let Some(file) = self.source.examples() {
            let is_made = |at: u32| self.source.file_of(at) == file;
            let made = self.tree.functions.iter().zip(&mut self.defined);
            made.filter(|(function, _)| is_made(function.name.at)).for_each(|(_, defined)| *defined = 0);
        }
        if let Some(tests) = self.tree.tests {
            self.defined[tests as usize] = 0;
        }
        // The functions for `getattr` and the like were always there, with everything in them.
        for number in 0..module as usize {
            let code = &self.tree.functions[number];
            let outer = code.inner.and_then(|inner| inner.outer);
            let is_made = [Some(number as u32), outer].into_iter().flatten().any(|f| self.lessons.written.has(f));
            if is_made || code.remarks.is_split {
                self.defined[number] = 0;
            }
        }
        for class in &self.out.known.classes {
            let end = self.flow.since[class.variable as usize];
            let shared = class.shared.iter().map(|&(_, variable)| variable);
            let is_set = |&variable: &u32| end != NEVER && self.flow.since[variable as usize] <= end;
            shared.filter(is_set).for_each(|variable| self.flow.with_class.insert(variable));
        }
        // The point from which everything a function needs is there for good.
        let mut ready = vec![0; self.tree.functions.len()];
        for group in self.out.calls.groups(module) {
            let mut latest = 0;
            for &function in group.iter().filter(|&&f| f != module) {
                let reads = self.out.reads.calls(function).iter().filter(|&&v| !self.is_set_with(function, v));
                let reads = reads.map(|&v| self.flow.since[v as usize]);
                let calls = self.out.calls.calls(function).iter().filter(|&&c| !self.is_called_elsewhere(function, c));
                // One inside of other code is in a variable, which is looked at like any other.
                let is_there = |c: u32| self.needs_object(c) || self.is_made_there(c);
                let defined = |c: u32| if is_there(c) { 0 } else { self.defined[c as usize] };
                let calls = calls.map(|&c| defined(c).max(ready[c as usize]));
                latest = reads.chain(calls).fold(latest, u32::max);
            }
            group.iter().filter(|&&f| f != module).for_each(|&f| ready[f as usize] = latest);
        }
        let mut tops = vec![];
        for call in std::mem::take(&mut self.module_calls) {
            if call.by_value {
                // Nothing is this function before it is defined.
                let is_there = self.defined[call.callee as usize] <= self.last_before(call.at, &mut tops);
                if is_there && call.at.0 < ready[call.callee as usize] {
                    self.explain_early_call(&call, &mut tops);
                }
            } else if call.at.0 < self.defined[call.callee as usize] {
                if self.needs_object(call.callee) {
                    // There is no object of its class yet, so another method runs.
                    continue;
                }
                let name = self.tree.functions[call.callee as usize].name;
                let title = format!("`{}` is called before it is defined", self.tree.name(name));
                let problem = Diagnostic::new("E0303", title, self.callee_span(call.expr), "");
                self.report(problem.also(self.tree.name_span(name), "defined here"));
            } else if call.at.0 < ready[call.callee as usize] {
                self.explain_early_call(&call, &mut tops);
            }
        }
    }

    /// Whether a function is only called for an object. Before its class is defined, there is none.
    fn needs_object(&self, function: u32) -> bool {
        let code = &self.tree.functions[function as usize];
        let has_object = matches!(code.kind, MethodKind::Object | MethodKind::Property);
        self.overrides.has(function) || code.class.is_some() && has_object && !code.is_init()
    }

    /// Whether a call only goes to the code in a text, or to that of a generator or coroutine,
    /// because the library runs whatever it gets. Whoever made that has a call of its own.
    fn is_called_elsewhere(&self, caller: u32, callee: u32) -> bool {
        let (from, to) = (&self.tree.functions[caller as usize], &self.tree.functions[callee as usize]);
        self.is_timed(callee) && self.by_value.contains(&(caller, callee))
            || from.remarks.is_native && (to.yields || to.remarks.is_async)
    }

    /// Whether a function is only a value at the place where it is made.
    fn is_made_there(&self, function: u32) -> bool {
        self.tree.functions[function as usize].inner.is_some() || self.is_timed(function)
    }

    /// Whether the code of a function is in a text that `timeit` got.
    pub(crate) fn is_timed(&self, function: u32) -> bool {
        let at = self.tree.functions[function as usize].name.at;
        self.source.timed_file().is_some_and(|file| file == self.source.file_of(at))
    }

    /// Whether a variable of the module is set wherever a function inside of other code is
    /// made. Then it is also set whenever that function runs, even after the loop around it.
    /// What a class has is there whenever one of its objects is, and naming the class itself
    /// is a read of its own.
    fn is_set_with(&self, function: u32, variable: u32) -> bool {
        if self.flow.with_class.has(variable) {
            return true;
        }
        let defined = self.defined[function as usize];
        self.is_made_there(function)
            && defined != NEVER
            && !self.caught.contains(&self.out.module[variable as usize].name().sym)
            && (self.flow.was_set(variable, StmtId(defined)) || self.set_before.contains(&(function, variable)))
    }

    /// Something the function needs is only set later, or only set for a while. This
    /// looks at everything in reach, but only after a cheaper test has failed.
    fn explain_early_call(&mut self, call: &ModuleCall, tops: &mut Vec<StmtId>) {
        let (mut variables, mut functions, mut open) = (Set::default(), Set::default(), vec![call.callee]);
        let (last, mut seen) = (self.last_before(call.at, tops), Set::default());
        while let Some(function) = open.pop() {
            let reads = self.out.reads.calls(function).iter().filter(|&&v| !self.is_set_with(function, v));
            reads.for_each(|&v| variables.insert(v));
            for &callee in self.out.calls.calls(function).iter().filter(|&&c| !self.is_called_elsewhere(function, c)) {
                if self.needs_object(callee) && self.defined[callee as usize] > last {
                    continue;
                }
                if self.by_value.contains(&(function, callee)) {
                    if self.defined[callee as usize] > last {
                        continue;
                    }
                } else if !self.is_made_there(callee) {
                    functions.insert(callee);
                }
                if !seen.has(callee) {
                    seen.insert(callee);
                    open.push(callee);
                }
            }
        }
        let not_set: Vec<u32> = variables.iter().filter(|&v| !self.flow.was_set(v, call.at)).collect();
        let (maybe, never): (Vec<u32>, Vec<u32>) = not_set
            .into_iter()
            .partition(|&v| !self.out.module[v as usize].hidden && self.flow.was_ever_set(v, call.at));
        // Those may well be there, so the function looks when it needs them.
        maybe.into_iter().for_each(|v| self.out.module[v as usize].loose = Some(Ty::Unknown));
        let missing = never.first().copied();
        let undefined = functions.iter().find(|&f| self.defined[f as usize] > call.at.0 && !self.overrides.has(f));
        let (what, verb) = match (missing, undefined) {
            (Some(variable), _) => {
                let variable = &self.out.module[variable as usize];
                (variable.name(), if variable.hidden { "defined" } else { "set" })
            }
            (None, Some(function)) => (self.tree.functions[function as usize].name, "defined"),
            (None, None) => return,
        };
        let name = self.source.snippet(self.callee_span(call.expr));
        let (text, first) = (self.tree.name(what), self.tree.name_span(what));
        let title = format!("`{name}` uses `{text}`, which might not be {verb} yet");
        let problem = Diagnostic::new("E0301", title, self.callee_span(call.expr), "called here");
        let problem = problem.also(first, format!("{verb} here"));
        self.report(problem.help(format!("move this call below the line where `{text}` is {verb}")));
    }

    /// Finds the types for the variables that aren't set wherever the program needs them.
    pub(crate) fn type_loose(&mut self) {
        let known = &mut self.out.known;
        let variables = self.out.functions.iter_mut().chain([&mut self.out.module]).flatten();
        for variable in variables.filter(|variable| variable.loose.is_some()) {
            variable.loose = variable.ty.map(|ty| known.tuple_of(vec![Ty::Bool, ty]));
        }
    }
}

/// What there is to say about a variable that isn't set on every path to a point. `first` is where
/// that happens first.
pub fn not_always_set(tree: &Tree, name: Name, first: u32) -> Diagnostic {
    let (text, span) = (tree.name(name), tree.name_span(name));
    let mut problem = Diagnostic::new("E0301", format!("`{text}` might not be set here"), span, "");
    if first < name.at {
        let first = Span::new(first, first + text.len() as u32);
        let is_named = |&set: &ExprId| tree.named_by(set).0.at == first.lo;
        let what = if tree.named.iter().any(is_named) { "part" } else { "line" };
        problem = problem.also(first, format!("this {what} doesn't always run"));
    }
    problem.help(format!("give `{text}` a value before this point on every path"))
}

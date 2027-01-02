//! The walk over statements, in the order of the source.

use crate::changes::Changes;
use crate::classes::Building;
use crate::closures::Edges;
use crate::clues::{Clues, Found};
use crate::copies::Copied;
use crate::descriptors::has_descriptors;
use crate::flow::{Flow, ModuleCall};
use crate::forms::Taken;
use crate::generators::{Around, Placed, has_last};
use crate::generics::Open;
use crate::hooks::has_hooks;
use crate::inside::Native;
use crate::lessons::Lessons;
use crate::limits::Depth;
use crate::literals::Literals;
use crate::mixins::Rest;
use crate::narrow::{Fact, Guarded, Paths};
use crate::nesting::Nesting;
use crate::patterns::Patterns;
use crate::protocols::Anything;
use crate::scope::{Locals, Scope, Shadow, Use, Variable};
use crate::views::View;
use crate::waiting::Waiting;
use crate::{Checked, Kind, Signature, Ty, Types};
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use typhon_base::{Diagnostic, Graph, Help, Kept, Set, Source, Span};
use typhon_syntax::{
    BinaryOp, Builtin, Expr, ExprId, Function, Item, Like, List, MethodKind, Name, Param, Protocol, Shared, Side, Stmt,
    StmtId, StmtKind, Sym, Tree, UnaryOp,
};

/// Types that Python has, and this version doesn't.
const BUILT_IN: [&str; 6] = ["bytes", "bytearray", "complex", "object", "range", "type"];

/// What is known at the end.
pub(crate) struct Outcome {
    pub checked: Checked,
    pub problems: Vec<Diagnostic>,
    pub lessons: Lessons,
    pub clues: Option<Box<Clues>>,
    pub widened: Option<Vec<Found>>,
    pub keeps: Vec<Kept>,
}

pub(crate) struct Checker<'t, 'a> {
    pub source: &'t Source,
    pub tree: &'t Tree<'a>,
    pub out: Checked,
    pub problems: Vec<Diagnostic>,
    pub locals: Locals,
    /// The function being checked, or `None` for the module's own code.
    pub current: Option<u32>,
    /// The variables of that function or of the module.
    pub variables: Vec<Variable>,
    pub flow: Flow,
    /// The first value returned, to suggest a missing return type.
    pub(crate) returned: Option<Ty>,
    /// The types of what the branches of a function with one for each type return.
    pub(crate) split: Vec<Ty>,
    /// The next expression without a type.
    pub next: usize,
    /// The next of [`Tree::guards`], and where it starts.
    guard: usize,
    guarded: usize,
    /// The guards around this point: where each ends, and what was known before it.
    pub guards: Vec<Guarded>,
    /// The last pattern that the value can't have.
    pub unfit: Option<Span>,
    /// Whether something is known that only the next `elif` or `case` can use.
    pub has_fleeting: bool,
    /// The comprehensions around this point: what their names meant before.
    /// Only the first name of each has the facts from before it.
    pub shadows: Vec<(Shadow, Option<Around>)>,
    pub paths: Paths,
    /// Each `TypedDict` whose keys are being read, and those that turned out to contain themselves.
    pub(crate) reading: Vec<Ty>,
    pub(crate) inside_itself: Vec<Ty>,
    /// A dictionary that doesn't need all keys of its type.
    pub(crate) is_part: Option<ExprId>,
    /// The hidden variables that a `match` looks at, and what they stand for.
    pub(crate) subjects: HashMap<Sym, ExprId>,
    /// How many loops are being followed before they are checked.
    pub(crate) ahead: u32,
    /// The variables of these loops, and what they get.
    pub(crate) rounds: Vec<(Sym, Ty)>,
    pub building: Option<Building>,
    /// Whether any class has a method like `__getattr__`.
    pub has_hooks: bool,
    /// Whether one of its classes has a method like `__get__`.
    pub has_descriptors: bool,
    /// Whether the current `__init__` lets others see its object, and all that do.
    pub lets_out: bool,
    pub leaks: Vec<u32>,
    /// What each `__init__` leaves to others, in a class that is there for several bases.
    pub inits: HashMap<u32, Rest>,
    /// Each `__init__` that runs when some attributes may have a value already.
    pub distrusted: Vec<u32>,
    /// Methods that replace one of a base.
    pub overrides: Set,
    /// The attributes that any code sets on an object.
    pub set_in_objects: HashSet<(bool, Sym)>,
    pub set_in_classes: HashSet<Sym>,
    /// Whether this function is there for some types of several, and if those have already
    /// decided a test.
    pub for_types: bool,
    pub is_decided: bool,
    /// Whether it is there for one `@overload`.
    pub is_overload: bool,
    /// The last call that no version of a function takes, and the first of those.
    pub no_version: Option<(Span, u32)>,
    /// The statement being checked, and the first expression in it.
    pub at: StmtId,
    pub start: usize,
    pub module_calls: Vec<ModuleCall>,
    /// Every call of a function that gives its values one by one.
    pub generator_calls: Placed,
    /// What the parser has to write as a generator function.
    pub keeps: Vec<Kept>,
    /// The functions with code that can raise a `StopIteration`.
    pub can_stop: Set,
    /// The class of the library for generators that are objects, before it has a type.
    pub iterator: Option<u32>,
    /// The same for all code that stops and goes on.
    pub waiting: Vec<(Waiting, u32)>,
    /// Calls whose function goes over a generator, so that its code goes in their place.
    pub in_place: Vec<(ExprId, u32)>,
    /// Calls that name an argument or leave one out, for a function like the second.
    pub odd_calls: Vec<(ExprId, u32)>,
    /// Calls of functions with `TypeIs[...]` or `TypeGuard[...]`.
    pub says: HashMap<ExprId, u32>,
    /// The statement after each function's definition.
    pub defined: Vec<u32>,
    /// The last function that mentioned each function or module variable, plus one.
    pub seen_calls: Vec<u32>,
    /// The functions that can make the text of an exception, once somebody has asked.
    pub texts_of_exceptions: Option<Vec<u32>>,
    /// The functions whose code was looked at.
    pub checked: Vec<u32>,
    pub seen_reads: Vec<u32>,
    /// The same for calls inside of a `try`.
    pub seen_tried: Vec<u32>,
    /// How many `try` around this point would see an exception, and how many `except`.
    pub tries: u32,
    pub handlers: u32,
    /// Whether there is a generator that has to do something before it ends. Then a loop over
    /// one is like a `try`.
    pub holds: bool,
    /// The names that `except` gives to exceptions.
    pub caught: Set,
    /// The names that the current function declares with `global`.
    pub outer: Vec<Sym>,
    /// All names that any function declares with `global`.
    globals: OnceCell<HashSet<Sym>>,
    pub(crate) nesting: OnceCell<Nesting>,
    /// The first function with each parameter.
    pub(crate) takers: OnceCell<HashMap<Name, u32>>,
    /// What has a name outside of functions, apart from exceptions.
    pub(crate) outside: OnceCell<HashMap<&'t str, (&'static str, Name)>>,
    /// Where each variable is read.
    pub(crate) reads: OnceCell<HashMap<Sym, Vec<ExprId>>>,
    /// What `object` means in the signature of a comparison.
    pub(crate) any_object: Option<Ty>,
    /// What `Any` means here.
    pub(crate) anything: Anything,
    /// Problems that only matter if the program makes objects of a class.
    pub if_made: Vec<(u16, Diagnostic)>,
    /// Attributes that such objects start without.
    pub late_if_made: Vec<(u16, Sym)>,
    /// Problems in the code of a class that has copies, and which class calls such code by its
    /// name. Without that and without objects of its own, nobody runs it.
    pub in_copied: Vec<(u16, Diagnostic)>,
    pub by_name: Vec<(Option<u16>, u16)>,
    /// Where an `isinstance` asks for the only class with some types that there was then.
    pub asked_for_one: Vec<(ExprId, Ty, u16)>,
    /// Types that are used as keys, and where.
    pub keys: Vec<(ExprId, Ty, Option<u32>)>,
    /// The same for what is only looked for. It doesn't have to be a key.
    pub sought: Vec<(ExprId, Ty)>,
    /// The types of values that the program compares with each other.
    pub meetings: Vec<(Ty, Ty)>,
    /// Calls whose values must not have everything in them that their types allow, and the
    /// function that each is in.
    pub natives: Vec<(Span, Ty, Native, Option<u32>)>,
    /// The types of parameters that take several kinds of values.
    pub views: HashMap<ExprId, View>,
    /// Whether the program itself has such parameters, and not only the library.
    pub has_own_views: bool,
    /// What calls give to those parameters, by where their types are.
    pub taken: HashMap<u32, Taken>,
    /// Functions with the parameters that they make groups of exceptions of, and where.
    pub shown_groups: Vec<(u32, Sym, ExprId)>,
    /// The arguments that are passed as a list with the same items.
    pub copied: Vec<Copied>,
    /// The generators that functions of the library get as a list, and whether these use one item
    /// before they need the next one.
    pub gathered: Vec<(ExprId, bool)>,
    /// The calls of `sum` without a start.
    pub sums: Vec<ExprId>,
    /// The classes with a built-in type as their base whose objects went where one of that type is
    /// wanted.
    pub handed: Vec<u16>,
    /// What asks for the class of a value, with the type of that value and maybe the class.
    pub class_asked: Vec<(ExprId, Ty, Option<Ty>)>,
    /// Every `lambda`, and the calls and reads in those that have their types.
    pub lambdas: Vec<(ExprId, u32)>,
    pub edges: HashMap<u32, Edges>,
    /// What earlier looks at the program found out.
    pub lessons: Lessons,
    pub patterns: Patterns,
    pub literals: Literals<'t>,
    /// What the type parameters around this point stand for.
    pub given: Vec<(Sym, Ty)>,
    /// The function or class whose types are being looked at.
    pub entered: Option<Item>,
    /// The call whose result is being looked at, while nobody has made its function yet.
    pub asking: Option<Span>,
    /// What a call that is being checked stands for, if it has type parameters.
    pub about: Option<Item>,
    /// Values of different types whose place has to say that it wants that, by the first of them.
    pub(crate) mixes: Vec<(ExprId, Diagnostic)>,
    /// Calls of something generic that don't say everything alone.
    pub(crate) open: Vec<Open>,
    /// Calls in an `__init__` that have to be known before anything else.
    pub awaited: Vec<ExprId>,
    /// Whether what is called now is a value of the program, and so is certainly there.
    pub is_picked: bool,
    /// The calls that only happen because a value can be that function. Who calls comes first.
    pub by_value: HashSet<(u32, u32)>,
    /// The methods that calls of an `Any` can run, by the class of the object.
    pub unclear: HashMap<u16, Vec<u32>>,
    /// Each `Any` that is taken for a function, with the type of that.
    pub taken_out: Vec<(Ty, Ty)>,
    /// Functions of the module's own code, with the variables that a `:=` in the same statement
    /// had set when they were made.
    pub set_before: HashSet<(u32, u32)>,
    /// What is collected about code without types. Then nothing is reported.
    pub clues: Option<Box<Clues>>,
    /// The declarations that are too narrow, if somebody asked for them.
    pub widened: Option<Vec<Found>>,
    pub(crate) changes: Option<Changes>,
    /// The calls of generators that manage a `with`.
    pub managed: HashSet<ExprId>,
    /// Whether the generator that is being looked at can end an exception from its `yield`.
    pub swallows: bool,
}

impl<'t, 'a> Checker<'t, 'a> {
    pub fn new(source: &'t Source, tree: &'t Tree<'a>) -> Self {
        let out = Checked {
            nowhere: source.nowhere(),
            kept: HashMap::new(),
            kept_generators: vec![],
            stops: Set::default(),
            certain: HashSet::new(),
            asks_for_rest: HashSet::new(),
            never: HashSet::new(),
            nothings: HashSet::new(),
            plain: HashMap::new(),
            casts: HashMap::new(),
            taken_plain: HashSet::new(),
            addresses: HashSet::new(),
            by_class: HashMap::new(),
            helpers: HashMap::new(),
            viewed: None,
            plain_items: HashMap::new(),
            asked_too: HashMap::new(),
            unmade: HashSet::new(),
            updated: HashMap::new(),
            types: vec![Ty::Unknown; tree.exprs.len()],
            known: Types::default(),
            signatures: Vec::with_capacity(tree.functions.len()),
            scope: Scope::new(&tree.symbols),
            module: vec![],
            functions: vec![vec![]; tree.functions.len()],
            calls: Graph::default(),
            tried: Graph::default(),
            reads: Graph::default(),
            each: Default::default(),
            first_sets: Default::default(),
            sets: Default::default(),
            gets: Default::default(),
            notes: Default::default(),
            made: Default::default(),
            gives_new: Default::default(),
            counts_calls: false,
            depth: Depth::Module,
            no_init: Default::default(),
            alike: Default::default(),
            ends_early: Default::default(),
            told_apart: vec![],
            forms: Default::default(),
            sees_group: Default::default(),
            specials: Default::default(),
            declines: Default::default(),
            unsure: Default::default(),
            strangers: Default::default(),
            equalities: Default::default(),
            details: HashMap::new(),
            guards: HashMap::new(),
            held: HashMap::new(),
            makes: HashMap::new(),
            presumed: Default::default(),
            members: Default::default(),
            unset: Default::default(),
            sure_keys: Default::default(),
            open_keys: Default::default(),
            never_set: Default::default(),
            near: Default::default(),
            per_class: Default::default(),
            wanted: Default::default(),
            of_a_kind: Default::default(),
            has_default: false,
            iterators: Default::default(),
            managers: Default::default(),
            asked: vec![],
            as_lists: Default::default(),
            as_texts: Default::default(),
            as_bytes: Default::default(),
            apart: Default::default(),
            sources: Default::default(),
            any_zero: Default::default(),
            unused: Default::default(),
            taken: vec![None; tree.taken.len()],
            late: Default::default(),
            called: Default::default(),
            endless: Default::default(),
            versions: Default::default(),
            inits: Default::default(),
            starts: Default::default(),
            item_versions: Default::default(),
            outside: HashMap::new(),
            patterns: Default::default(),
        };
        Checker {
            source,
            tree,
            out,
            problems: vec![],
            locals: Locals::new(&tree.symbols),
            current: None,
            variables: vec![],
            flow: Flow::default(),
            returned: None,
            split: vec![],
            next: 1,
            guard: 0,
            guarded: 0,
            guards: vec![],
            has_fleeting: false,
            unfit: None,
            shadows: vec![],
            paths: Paths::default(),
            reading: vec![],
            inside_itself: vec![],
            is_part: None,
            subjects: HashMap::new(),
            ahead: 0,
            rounds: vec![],
            building: None,
            has_hooks: has_hooks(tree),
            has_descriptors: has_descriptors(tree),
            lets_out: false,
            leaks: vec![],
            inits: HashMap::new(),
            distrusted: vec![],
            overrides: Set::default(),
            set_in_objects: HashSet::new(),
            set_in_classes: HashSet::new(),
            for_types: false,
            is_decided: false,
            is_overload: false,
            no_version: None,
            at: StmtId(0),
            module_calls: vec![],
            generator_calls: Placed::default(),
            keeps: vec![],
            can_stop: Set::default(),
            waiting: vec![],
            iterator: None,
            managed: HashSet::new(),
            swallows: false,
            in_place: vec![],
            odd_calls: vec![],
            says: HashMap::new(),
            defined: vec![u32::MAX; tree.functions.len()],
            seen_calls: vec![0; tree.functions.len()],
            texts_of_exceptions: None,
            checked: vec![],
            seen_reads: vec![],
            seen_tried: vec![0; tree.functions.len()],
            tries: 0,
            handlers: 0,
            holds: tree.functions.iter().any(|function| has_last(tree, function)),
            caught: Set::default(),
            outer: vec![],
            any_object: None,
            anything: Anything::Unclear,
            if_made: vec![],
            late_if_made: vec![],
            in_copied: vec![],
            by_name: vec![],
            asked_for_one: vec![],
            keys: vec![],
            sought: vec![],
            meetings: vec![],
            natives: vec![],
            has_own_views: false,
            taken: Default::default(),
            shown_groups: vec![],
            views: HashMap::new(),
            copied: vec![],
            gathered: vec![],
            sums: vec![],
            handed: vec![],
            class_asked: vec![],
            clues: None,
            widened: None,
            changes: None,
            lambdas: vec![],
            edges: HashMap::new(),
            lessons: Lessons::default(),
            patterns: Patterns::default(),
            literals: Literals::default(),
            given: vec![],
            entered: None,
            asking: None,
            about: None,
            mixes: vec![],
            open: vec![],
            awaited: vec![],
            is_picked: false,
            by_value: HashSet::new(),
            unclear: HashMap::new(),
            taken_out: vec![],
            set_before: HashSet::new(),
            start: 0,
            globals: OnceCell::new(),
            nesting: OnceCell::new(),
            takers: OnceCell::new(),
            outside: OnceCell::new(),
            reads: OnceCell::new(),
        }
    }

    pub fn run(mut self) -> Outcome {
        self.lessons.is_new = false;
        self.lessons.protocols.is_new = false;
        self.lessons.written.start();
        self.lessons.is_early = false;
        self.find_patterns();
        self.find_waiting();
        self.find_iterator();
        let end = StmtId(self.tree.stmts.len() as u32);
        self.collect(StmtId(0), end);
        self.name_definitions();
        for (index, function) in self.tree.functions.iter().enumerate() {
            let number = index as u32;
            let is_known = self.enter_types(Item::Function(number)) && !self.lessons.gone.contains(&number);
            let is_known = is_known && !self.is_waiting(number);
            let written = self.written_signature(number);
            let mut signature = match is_known {
                _ if let Some(signature) = written => signature,
                true => self.signature(function),
                false => Signature {
                    params: vec![Ty::Unknown; function.params.len as usize],
                    returns: Some(Ty::Unknown),
                    like: None,
                },
            };
            if let Some(&ty) = self.lessons.forwards.get(&(index as u32)) {
                signature.returns = Some(ty);
            }
            self.takes_object(number, &mut signature);
            signature.returns = self.object_for(number, signature.returns);
            signature.returns = self.returned_object(function, signature.returns);
            self.out.signatures.push(signature);
        }
        self.classes();
        self.leave_types();
        // Functions can read module variables, so the types of those come first.
        self.skip_to(1);
        let mut module = Flow::default();
        module.start(self.variables.len(), true);
        std::mem::swap(&mut self.flow, &mut module);
        self.block(StmtId(0), end);
        self.check_types();
        std::mem::swap(&mut self.flow, &mut module);
        self.out.module = std::mem::take(&mut self.variables);
        self.seen_reads = vec![0; self.out.module.len()];
        for index in 0..self.tree.functions.len() {
            self.function(index as u32);
        }
        // A `lambda` that is looked at again doesn't see the names of the last function.
        self.locals.clear();
        self.leave_types();
        if self.clues.is_none() {
            self.link_asked();
        }
        self.write_again();
        self.check_values_of_classes();
        self.remember_unclear();
        self.settle_arguments();
        self.check_lambdas();
        self.find_protocols();
        self.check_open();
        self.check_several();
        self.find_crossed();
        for (class, name) in std::mem::take(&mut self.late_if_made) {
            if self.out.made.has(class.into()) {
                self.note_lack(class, name, true);
            }
        }
        self.learn_inits();
        self.lessons.is_new |= self.needs_another_look();
        self.try_unused();
        self.try_tested();
        self.lessons.is_new |= self.needs_another_look();
        self.note_own_arguments();
        self.lessons.finish_replies();
        if self.clues.is_none() {
            self.drop_distrusted();
            self.check_generators();
            self.check_in_place();
            self.check_odd_calls();
            self.share_names();
        }
        self.check_keys();
        self.learn_meetings();
        self.check_views();
        self.note_uses();
        self.find_viewed();
        if self.clues.is_none() {
            self.check_whole(module);
        }
        self.settle_left_out();
        self.forget_meetings();
        let Checker { out: checked, problems, lessons, clues, widened, keeps, .. } = self;
        Outcome { checked, problems, lessons, clues, widened, keeps }
    }

    /// Looks for problems that only the whole program shows. While types are being found, nobody
    /// wants to know about them.
    fn check_whole(&mut self, module: Flow) {
        self.current = None;
        self.check_hidden_changes();
        self.check_order();
        self.check_sums();
        self.check_handed();
        self.check_asked_for_one();
        for (class, problem) in std::mem::take(&mut self.if_made) {
            if self.out.made.has(class.into()) {
                self.report(problem);
            }
        }
        let used = self.used_copied();
        for (class, problem) in std::mem::take(&mut self.in_copied) {
            if used.contains(&class) {
                self.report(problem);
            }
        }
        self.leave_out_copied(&used);
        self.module_calls.iter().for_each(|c| self.out.calls.call(c.callee));
        self.note_weak();
        self.call_asked();
        self.out.calls.finish();
        self.module_calls.iter().filter(|c| c.is_tried).for_each(|c| self.out.tried.call(c.callee));
        self.out.tried.finish();
        self.resolve_functions();
        self.find_stops();
        self.check_natives();
        self.check_asked();
        self.out.depth = self.find_depth();
        self.flow = module;
        self.check_module_calls();
        self.type_places();
        self.type_loose();
        self.note_ends();
        self.find_near();
    }

    #[cold]
    pub fn report(&mut self, mut problem: Diagnostic) {
        if self.clues.is_some() {
            return;
        }
        // What is wrong with the parts of a pattern doesn't matter if it never fits.
        if self.unfit.is_some_and(|unfit| unfit.lo <= problem.main.span.lo && problem.main.span.hi <= unfit.hi) {
            return;
        }
        if self.is_only_missing(problem.main.span) {
            return;
        }
        if let Some(class) = self.class_with_copies() {
            // Its copies have the same code, and know what comes after them.
            let problem = self.explain_await(problem);
            return self.in_copied.push((class, problem));
        }
        if let Some((span, what)) = self.current.and_then(|function| self.lessons.written.asked_at(function)) {
            problem = Diagnostic::unsupported(what, span).help(problem.title);
        }
        // Nobody can look at what is built in.
        problem.others.retain(|label| !self.source.is_built_in(label.span));
        let is_for_library = |help: &mut Help| help.edits.iter().any(|edit| self.source.is_built_in(edit.0));
        problem.help.take_if(is_for_library);
        if !self.given.is_empty() {
            problem.main.span = self.asked_at(problem.main.span);
            // What is wrong for one type is often wrong for others.
            let is_same = |old: &Diagnostic| (old.main.span, old.code) == (problem.main.span, problem.code);
            if self.problems.iter().any(is_same) {
                return;
            }
            problem = self.explain_given(problem);
        } else if let Some(item) = self.about {
            problem = self.explain_call(problem, item);
        }
        problem = self.explain_await(self.explain_overload(problem));
        // An annotation can be read twice.
        if self.problems.iter().all(|old| (old.main.span, &old.title) != (problem.main.span, &problem.title)) {
            self.problems.push(problem);
        }
    }

    /// What somebody probably meant. While types are being found, nobody reads that.
    pub(crate) fn closest<'n>(&self, text: &str, known: impl Iterator<Item = &'n str>) -> Option<&'n str> {
        if self.clues.is_some() { None } else { typhon_base::closest(text, known) }
    }

    /// Python decides what is local by looking for assignments first.
    fn collect(&mut self, first: StmtId, end: StmtId) {
        let tree = self.tree;
        self.outer.clear();
        let mut at = first;
        while at < end && self.current.is_some() {
            if let StmtKind::Global(name) = tree[at].kind {
                self.outer.push(name.sym);
            }
            // A function in here speaks for itself.
            at = if let StmtKind::Def(_) = tree[at].kind { tree[at].end } else { StmtId(at.0 + 1) };
        }
        let mut at = first;
        while at < end {
            at = match tree[at].kind {
                StmtKind::Assign { target, .. }
                | StmtKind::AssignSame { target, .. }
                | StmtKind::Declare { target, .. }
                | StmtKind::Update { target, .. }
                | StmtKind::Named { target, .. }
                | StmtKind::For { target, .. } => {
                    self.variable(target);
                    StmtId(at.0 + 1)
                }
                StmtKind::Except { name: Some(name), .. } => {
                    self.caught.insert(name.sym.0);
                    self.variable(name);
                    StmtId(at.0 + 1)
                }
                StmtKind::Leave { error, .. } => {
                    self.variable(error);
                    StmtId(at.0 + 1)
                }
                StmtKind::Forget(name) => {
                    let is_name = |other: Name| other.sym == name.sym;
                    let is_other = || {
                        tree.functions.iter().any(|f| f.class.is_none() && is_name(f.name))
                            || tree.classes.iter().any(|class| is_name(class.name))
                    };
                    if self.current.is_some() || !is_other() {
                        self.variable(name);
                    }
                    if let Some(number) = self.own_number(name.sym) {
                        self.variables[number as usize].is_deleted = true;
                    }
                    StmtId(at.0 + 1)
                }
                StmtKind::Def(_) | StmtKind::Class(_) => tree[at].end,
                _ => StmtId(at.0 + 1),
            };
        }
    }

    /// Adds a variable of the current scope, unless it is there already.
    pub(crate) fn variable(&mut self, name: Name) {
        let number = self.variables.len() as u32;
        if self.current.is_some() {
            if self.locals.get(name.sym).is_some() || self.outer.contains(&name.sym) {
                return;
            }
            self.locals.set(name.sym, number);
        } else {
            if matches!(self.out.scope.get(name.sym), Use::Global(_)) {
                return;
            }
            self.out.scope.set(name.sym, Use::Global(number));
        }
        self.variables.push(Variable::new(name));
    }

    fn signature(&mut self, function: &Function) -> Signature {
        let mut params = self.tree.params(function);
        if function.inner.is_some_and(|inner| inner.is_lambda) {
            if self.clues.is_some() {
                return self.untyped_signature(function);
            }
            // Its place says what it takes.
            return Signature { params: vec![Ty::Unknown; params.len()], returns: None, like: None };
        }
        let mut types = vec![];
        if let Some(class) = function.class.filter(|_| function.kind != MethodKind::Static) {
            match params.split_first() {
                Some((own, rest)) => {
                    let is_class = function.kind == MethodKind::Class;
                    let ty = if is_class { Ty::ClassOf(class as u16) } else { Ty::Class(class as u16) };
                    if let Some(id) = own.ty
                        && self.annotation(id, false) != ty
                    {
                        let title = format!("`{}` is always the object itself", self.tree.name(own.name));
                        let problem = Diagnostic::new("E0201", title, self.tree.span(id), "");
                        self.report(problem.help("leave out its type"));
                    }
                    (types, params) = (vec![ty], rest);
                }
                None => {
                    let own = if function.kind == MethodKind::Class { "cls" } else { "self" };
                    let title = format!("the method `{}` needs the parameter `{own}`", self.tree.name(function.name));
                    self.report(Diagnostic::new("E0205", title, function.header, ""));
                }
            }
        }
        self.any_object = self.meaning_of_object(function);
        if function.class.is_some_and(|class| self.tree.classes[class as usize].protocol != Protocol::No) {
            self.anything = Anything::Fits;
        }
        // A setter that nobody wrote takes what another function does, which has its own problem.
        let is_made = function.remarks.is_hidden && self.tree.apart.contains(&function.name.sym);
        for param in params {
            let has_problem = is_made && param.ty.is_none() && self.clues.is_none();
            types.push(if has_problem { Ty::Unknown } else { self.parameter(param, false) });
        }
        self.any_object = None;
        if let (Some(class), Sym::EQ, [_, other, ..]) = (function.class, function.name.sym, &mut types[..]) {
            *other = self.with_met(function, class as u16, *other);
        }
        let params = types;
        // A missing return type is reported after the body, which can suggest one.
        let returns = match function.returns {
            Some(ty) => {
                let ty = self.annotation(ty, true);
                Some(self.in_place_if_quiet(function, ty))
            }
            None if function.remarks.is_split => Some(self.lessons.splits.returned_by(function)),
            None if function.name.sym == Sym::AS_PLAIN => Some(self.untyped_tuple(function)),
            // Python allows nothing else there.
            None if self.clues.is_none() && function.is_init() => Some(Ty::None),
            None => self.untyped_result(function),
        };
        self.anything = Anything::Unclear;
        let returns = if function.remarks.is_manager && !function.yields { self.no_yield(function) } else { returns };
        Signature { params, returns, like: self.like_of(function) }
    }

    /// The type of a parameter, or of an attribute that is written in the body of a class.
    pub fn parameter(&mut self, param: &Param, is_field: bool) -> Ty {
        // Of the `...` in a protocol, nobody knows more than that there is one.
        let default = param.default.filter(|&default| default != ExprId::PLACEHOLDER);
        let default = default.map(|default| (default, self.default(default)));
        let ty = match param.ty {
            Some(ty) if is_field => self.annotation(ty, false),
            Some(ty) => self.parameter_type(ty, param.given),
            None if self.clues.is_some() => return self.untyped_parameter(param, default),
            // The class says that all of its parts need types.
            None if self.tree.is_untyped(param.name) => Ty::Unknown,
            None => {
                let (text, span) = (self.tree.name(param.name), self.tree.name_span(param.name));
                let problem = Diagnostic::new("E0204", format!("the parameter `{text}` needs a type"), span, "");
                self.report(match default {
                    Some((_, ty)) if ty.is_number() => {
                        let ty = self.out.known.name(ty);
                        problem.fix("its default suggests this type", vec![(span.after(), format!(": {ty}"))])
                    }
                    _ => problem.help(format!("for example, `{text}: int`")),
                });
                Ty::Unknown
            }
        };
        match default {
            // It is a variable that gets its value next to the function.
            Some((value, _)) if matches!(self.tree[value], Expr::Name(_)) => self.out.types[value.index()] = ty,
            // The parser only leaves an empty one here.
            Some((value, _)) if matches!(self.tree[value], Expr::List(_)) => {
                self.out.types[value.index()] = self.out.known.sure(ty);
            }
            Some((value, Ty::Unknown)) => self.report(Diagnostic::unsupported(
                "a default that isn't a plain number, text, `True`, `False` or `None` is",
                self.tree.span(value),
            )),
            // A 0 means the same for every type of number that the library is asked for.
            Some((_, Ty::Int)) if ty == Ty::Float && self.source.is_built_in(self.tree.name_span(param.name)) => {}
            Some((value, found)) => self.same(value, found, ty, || (param.ty, "declared here")),
            None => {}
        }
        ty
    }

    /// The type of a default: that of a constant, or what a function makes for each object.
    fn default(&mut self, id: ExprId) -> Ty {
        if let Expr::Call { callee, .. } = self.tree[id]
            && let Use::Function(function) = self.out.scope.get(callee)
            && self.tree.functions[function as usize].class.is_none()
            && self.tree.name_span(self.tree.functions[function as usize].name).lo == self.tree.span(id).lo
        {
            let ty = self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown);
            self.out.types[id.index()] = ty;
            return ty;
        }
        self.constant(id)
    }

    /// The type of a plain constant, or `Unknown` for anything else.
    pub(crate) fn constant(&mut self, id: ExprId) -> Ty {
        let inner = match self.tree[id] {
            Expr::Unary(UnaryOp::Neg, inner) => inner,
            _ => id,
        };
        match self.tree[inner] {
            Expr::Int(_) | Expr::HugeInt(_) | Expr::Float(_) => {}
            Expr::Bool(_) | Expr::NoneValue | Expr::Str(_) | Expr::Place if inner == id => {}
            _ => return Ty::Unknown,
        }
        self.skip_to(inner.index());
        self.expr(id)
    }

    /// The type of what a list or a tuple has in it. Only a type parameter can stand for what is always
    /// `None`.
    fn type_of_item(&mut self, id: ExprId) -> Ty {
        let ty = self.annotation(id, false);
        self.out.known.kept_as(ty)
    }

    pub fn annotation(&mut self, id: ExprId, returns: bool) -> Ty {
        const INT: Sym = Sym::of(Builtin::Int);
        const FLOAT: Sym = Sym::of(Builtin::Float);
        const BOOL: Sym = Sym::of(Builtin::Bool);
        const STR: Sym = Sym::of(Builtin::Str);
        const BYTES: Sym = Sym::of(Builtin::Bytes);
        const BYTEARRAY: Sym = Sym::of(Builtin::ByteArray);
        const LIST: Sym = Sym::of(Builtin::List);
        const TUPLE: Sym = Sym::of(Builtin::Tuple);
        const DICT: Sym = Sym::of(Builtin::Dict);
        const SET: Sym = Sym::of(Builtin::Set);
        let tree = self.tree;
        let is_abstract =
            |name: Sym| name.concrete().is_some() || View::named(name).is_some_and(|view| view != View::Once);
        match tree[id] {
            Expr::Name(INT) => return Ty::Int,
            Expr::Name(FLOAT) => return Ty::Float,
            Expr::Name(BOOL) => return Ty::Bool,
            Expr::Name(STR) => return Ty::Str,
            Expr::Name(BYTES) => return self.out.known.bytes(),
            Expr::Name(BYTEARRAY) => return self.out.known.sequence_of(Ty::Int, Kind::ByteArray),
            Expr::Name(Sym::OBJECT) if let Some(ty) = self.any_object => return ty,
            Expr::Name(Sym::ANY) if self.anything == Anything::Fits => return Ty::Unknown,
            // There is also a class with that name, for what `object()` makes.
            Expr::Name(name @ (Sym::ANY | Sym::OBJECT)) => return self.whatever(name),
            Expr::NoneValue if returns => return Ty::None,
            Expr::Name(sym) if let Some(ty) = self.type_given(sym) => {
                if ty == Ty::None && !returns && !Source::is_library(self.source.file_of(tree.span(id).lo)) {
                    let what = format!("`None` for the type of `{}` here is", tree.symbols.name(sym));
                    self.report(Diagnostic::unsupported(&what, tree.span(id)));
                    return Ty::Unknown;
                }
                return ty;
            }
            Expr::Name(sym) if let Use::Class(class) = self.out.scope.get(sym) => {
                let ty = match tree.classes[class as usize] {
                    of if of.generic.is_some() => self.class_in_type(tree.span(id), class, None),
                    of if of.like == Like::Dict => self.record(class),
                    _ => Ty::Class(class),
                };
                let ty = self.as_callable(id, ty);
                return self.with_others(ty);
            }
            Expr::Item { object, index }
                if let Expr::Name(sym) = tree[object]
                    && let Use::Class(class) = self.out.scope.get(sym) =>
            {
                let ty = self.class_in_type(tree.span(id), class, Some(index));
                let ty = self.as_callable(id, ty);
                return self.with_others(ty);
            }
            Expr::Item { object, index }
                if returns && matches!(tree[object], Expr::Name(Sym::ITERABLE)) && !self.views.contains_key(&id) =>
            {
                let item = self.annotation(index, false);
                return self.out.known.each_of(item);
            }
            Expr::Item { object, index }
                if let Expr::Name(name) = tree[object]
                    && is_abstract(name) =>
            {
                return self.abstract_type(id, name, index);
            }
            Expr::Name(name) if is_abstract(name) || name == Sym::ITER => {
                let text = self.source.snippet(tree.span(id));
                let types = if matches!(name, Sym::MAPPING | Sym::MUTABLE_MAPPING) { "str, int" } else { "int" };
                let title = format!("`{text}` needs the types of what is in it");
                let problem = Diagnostic::new("E0204", title, tree.span(id), "");
                self.report(problem.help(format!("for example, `{text}[{types}]`")));
                return Ty::Unknown;
            }
            Expr::Item { object, index } if matches!(tree[object], Expr::Name(Sym::ITER)) => {
                // A generator for `with` can have nothing to give.
                let is_nothing = returns && matches!(tree[index], Expr::NoneValue);
                let item = if is_nothing { Ty::None } else { self.annotation(index, false) };
                if returns {
                    return self.out.known.each_of(item);
                }
                if self.views.contains_key(&id) {
                    return self.out.known.list_of(item);
                }
                if self.iterator.is_some() {
                    return self.iterator_of(tree.span(id), item).map_or(Ty::Unknown, Ty::Class);
                }
                let what =
                    format!("`{}` for anything but what a function returns is", self.source.snippet(tree.span(id)));
                let problem = Diagnostic::unsupported(&what, tree.span(id));
                let item = self.out.known.name(item);
                self.report(problem.help(format!("`list[{item}]` works everywhere")));
                return Ty::Unknown;
            }
            Expr::Name(name) if name == Sym::of(Builtin::Range) && self.out.known.range.is_some() => {
                return self.out.known.range.map_or(Ty::Unknown, Ty::Class);
            }
            Expr::Name(LIST) => {
                let problem = Diagnostic::new("E0204", "`list` needs the type of its items", tree.span(id), "");
                self.report(problem.help("for example, `list[int]`"));
                return Ty::Unknown;
            }
            Expr::Name(DICT) => {
                let title = "`dict` needs the types of its keys and values";
                let problem = Diagnostic::new("E0204", title, tree.span(id), "");
                self.report(problem.help("for example, `dict[str, int]`"));
                return Ty::Unknown;
            }
            Expr::Name(SET) => {
                let problem = Diagnostic::new("E0204", "`set` needs the type of its items", tree.span(id), "");
                self.report(problem.help("for example, `set[int]`"));
                return Ty::Unknown;
            }
            Expr::Name(TUPLE) => {
                let problem = Diagnostic::new("E0204", "`tuple` needs the types of its parts", tree.span(id), "");
                self.report(
                    problem.help("for example, `tuple[int, float]`, or `tuple[int, ...]` for any number of them"),
                );
                return Ty::Unknown;
            }
            Expr::Item { object, index } if matches!(tree[object], Expr::Name(LIST)) => {
                let item = self.type_of_item(index);
                return self.out.known.list_of(item);
            }
            Expr::Item { object, index } if matches!(tree[object], Expr::Name(SET)) => {
                let item = self.annotation(index, false);
                self.need_key(index, item);
                return self.out.known.set_of(item);
            }
            Expr::Item { object, index } if matches!(tree[object], Expr::Name(DICT)) => {
                let Expr::Tuple(List { start, len: 2 }) = tree[index] else {
                    let title = "`dict` needs two types: one for its keys and one for its values";
                    let problem = Diagnostic::new("E0204", title, tree.span(id), "");
                    self.report(problem.help("for example, `dict[str, int]`"));
                    return Ty::Unknown;
                };
                let (key, value) = (tree.items[start as usize], tree.items[start as usize + 1]);
                let key_type = self.annotation(key, false);
                self.need_key(key, key_type);
                let value = self.type_of_item(value);
                return self.out.known.dict_of(key_type, value);
            }
            Expr::Name(Sym::CALLABLE) => return self.open_callable(id),
            Expr::Item { object, index } if matches!(tree[object], Expr::Name(Sym::CALLABLE)) => {
                let Expr::Tuple(List { start, len: 2 }) = tree[index] else { return self.open_callable(id) };
                let (params, returns) = (tree.items[start as usize], tree.items[start as usize + 1]);
                let (params, like) = match tree[params] {
                    Expr::List(params) => (self.types_in(&tree.items[params.range()], false), None),
                    Expr::Name(name) if self.is_params(name) => match self.params_given(name) {
                        Some(signed) => (signed.params.clone(), signed.like),
                        None => return Ty::Unknown,
                    },
                    _ => {
                        let Some((first, last)) = self.parts_before(params) else { return self.open_callable(id) };
                        let Expr::Name(name) = tree[last] else { return self.open_callable(id) };
                        let first = first.to_vec();
                        let mut types = self.types_in(&first, false);
                        let Some(signed) = self.params_given(name) else { return Ty::Unknown };
                        types.extend_from_slice(&signed.params);
                        (types, signed.like.map(|like| like.with(first.len())))
                    }
                };
                let result = self.annotation(returns, true);
                return self.out.known.function_like(params, result, like);
            }
            // `P.args`, for all arguments at once.
            Expr::Attribute { object, .. }
                if let Expr::Name(name) = tree[object]
                    && self.is_params(name) =>
            {
                let Some(signed) = self.params_given(name) else { return Ty::Unknown };
                let params = signed.params.clone();
                return self.out.known.tuple_of(params);
            }
            // Only the library has these, to find the version for a number.
            Expr::Item { object, index }
                if matches!(tree[object], Expr::Name(Sym::LITERAL)) && !tree.is_nothing(index) =>
            {
                return self.type_of_literals(index);
            }
            Expr::Item { object, index } if matches!(tree[object], Expr::Name(Sym::LITERAL)) => {
                return match tree[index] {
                    Expr::NoneValue => self.out.known.maybe(Ty::Bool),
                    // What the function itself says about something that is always `None` here.
                    Expr::Tuple(both) => self.annotation(tree.items[both.start as usize + 1], false),
                    _ => unreachable!("it only says `None`"),
                };
            }
            Expr::Item { object, index } if matches!(tree[object], Expr::Name(TUPLE)) => {
                if let Expr::Spread(item) = tree[index] {
                    let item = self.type_of_item(item);
                    return self.out.known.row_of(item);
                }
                let parts = match tree[index] {
                    Expr::Tuple(parts) => &tree.items[parts.range()],
                    _ => &[index],
                };
                let parts = self.types_in(parts, false).into_iter();
                let parts = parts.map(|ty| self.out.known.kept_as(ty)).collect();
                return self.out.known.tuple_of(parts);
            }
            Expr::Item { index, .. } if crate::guards::guarded(tree, id).is_some() => {
                // What it says about the argument doesn't matter to anybody else.
                self.annotation(index, false);
                return Ty::Bool;
            }
            Expr::Item { object, index } if matches!(tree[object], Expr::Name(Sym::TYPE)) => {
                return match self.annotation(index, false) {
                    Ty::Class(class) if self.can_be_picked(class) => Ty::ClassOf(class),
                    Ty::Unknown => Ty::Unknown,
                    ty if self.out.known.anything(ty).is_some() => self.any_class(id),
                    _ => self.unknown_type(id),
                };
            }
            Expr::Name(Sym::TYPE) if matches!(self.out.scope.get(Sym::TYPE), Use::Nothing | Use::Builtin(_)) => {
                return self.any_class(id);
            }
            Expr::Binary(BinaryOp::Or, ..) => {
                let (mut open, mut parts) = (vec![id], vec![]);
                while let Some(part) = open.pop() {
                    match tree[part] {
                        Expr::Binary(BinaryOp::Or, left, right) => open.extend([right, left]),
                        Expr::NoneValue => parts.push(Ty::None),
                        _ => parts.push(self.annotation(part, false)),
                    }
                }
                let whole = self.union_of(&parts);
                let choices = self.out.known.choices(self.out.known.sure(whole));
                if choices.contains(&Ty::Int) && choices.iter().any(|ty| matches!(ty, Ty::ClassOf(_))) {
                    // Both are only a number while the program runs.
                    let span = tree.span(id);
                    let what = format!("the type `{}` is", self.source.snippet(span));
                    let problem = Diagnostic::unsupported(&what, span);
                    self.report(problem.help("a value can't be a class or an `int`, so keep them in two places"));
                    return Ty::Unknown;
                }
                return whole;
            }
            Expr::Name(sym) if let Some(&(name, value)) = tree.recursive.iter().find(|known| known.0.sym == sym) => {
                return self.recursive(name, value);
            }
            Expr::Name(sym)
                if self.out.scope.get(sym) == Use::Nothing && !BUILT_IN.contains(&tree.symbols.name(sym)) =>
            {
                self.undefined(Name { sym, at: tree.span(id).lo });
                return Ty::Unknown;
            }
            _ => {}
        }
        self.unknown_type(id)
    }

    #[cold]
    fn open_callable(&mut self, id: ExprId) -> Ty {
        let title = "`Callable` needs the types of its parameters and of what it returns";
        let problem = Diagnostic::new("E0204", title, self.tree.span(id), "");
        self.report(problem.help("for example, `Callable[[int, str], bool]`"));
        Ty::Unknown
    }

    /// `type`, which can be any class of the program.
    fn any_class(&mut self, id: ExprId) -> Ty {
        if let Some(held) = self.out.known.held.filter(|_| self.source.holds_types()) {
            return Ty::Class(held.class);
        }
        self.out.known.any_class.map_or_else(|| self.unknown_type(id), Ty::ClassOf)
    }

    #[cold]
    fn unknown_type(&mut self, id: ExprId) -> Ty {
        let span = self.tree.span(id);
        let problem = Diagnostic::unsupported(&format!("the type `{}` is", self.source.snippet(span)), span);
        self.report(problem.help(
            "this version knows `int`, `float`, `bool`, `str`, your classes, `list[...]`, `dict[...]`, `set[...]`, `tuple[...]`, `Callable[[...], ...]`, and `... | None`",
        ));
        Ty::Unknown
    }

    /// For messages.
    pub fn a(&self, ty: Ty) -> String {
        self.out.known.a(ty)
    }

    fn function(&mut self, index: u32) {
        let function = &self.tree.functions[index as usize];
        let is_known = self.enter_types(Item::Function(index))
            && !self.lessons.missing.contains(&index)
            && !self.lessons.gone.contains(&index)
            && !self.is_waiting(index);
        if !is_known {
            self.out.unused.insert(index);
        }
        if !is_known || function.inner.is_some_and(|inner| inner.is_lambda) {
            // It was looked at where it is written, or nobody needs it.
            let [calls, tried, reads] = self.edges.remove(&index).unwrap_or_default();
            let out = &mut self.out;
            for (graph, edges) in [(&mut out.calls, calls), (&mut out.tried, tried), (&mut out.reads, reads)] {
                edges.into_iter().for_each(|callee| graph.call(callee));
                graph.finish();
            }
            return;
        }
        self.current = Some(index);
        (self.for_types, self.is_decided) = (self.is_for_types(index), false);
        self.is_overload = function.remarks.is_overload;
        self.returned = None;
        self.skip_to(function.exprs.0 as usize);
        self.locals.clear();
        self.variables = Vec::with_capacity(function.params.len as usize + 4);
        self.enter_params(index, |checker, sym, number| checker.locals.set(sym, number));
        let given = self.variables.len() as u32;
        let (first, end) = function.body;
        self.collect(first, end);
        self.check_outside(index);
        let is_init = function.class.is_some_and(|c| self.out.known.classes[c as usize].init == Some(index))
            || function.remarks.is_version && self.name_of_first(index) == Sym::DUNDER_INIT;
        if is_init {
            self.start_init(index);
        }
        self.flow.start(self.variables.len(), false);
        (0..given).for_each(|p| self.flow.set(p, first));
        self.mark_cells(index);
        self.set_defaults(first);
        self.know_nothings(function);
        if is_init {
            self.has_start(index);
        }
        self.block(first, end);
        if is_init {
            self.complete_init(index);
        }
        self.end_init();
        self.check_types();
        self.check_end(function);
        self.note_cells(index);
        self.out.functions[index as usize] = std::mem::take(&mut self.variables);
        self.checked.push(index);
        self.out.calls.finish();
        self.out.tried.finish();
        self.out.reads.finish();
    }

    /// Reports where a function returns that says it doesn't.
    #[cold]
    fn gets_out(&mut self, function: &Function, at: Span) {
        let title = format!("`{}` can return, but says that it never does", self.tree.name(function.name));
        let problem = Diagnostic::new("E0302", title, at, "some path gets past this");
        self.report(problem.also(function.header, "declared here"));
    }

    /// A function that promises a value must return one on every path.
    fn check_end(&mut self, function: &Function) {
        let tree = self.tree;
        if function.yields {
            self.check_generator(function);
            if self.only_gives_items() || self.wanted() == Ty::None {
                return;
            }
        }
        let (first, end) = function.body;
        let remarks = &function.remarks;
        let has_code = (!remarks.is_abstract || remarks.has_code) && !remarks.is_native;
        if self.flow.reachable && has_code {
            self.note_result(function, Ty::None, tree.name_span(function.name));
            if function.remarks.never_ends {
                self.gets_out(function, tree.block(first, end).last().map_or(function.header, |s| tree.stmt_span(s)));
            }
        }
        let Some(declared) = function.returns else {
            if function.remarks.is_split {
                return self.end_split(function);
            }
            if self.clues.is_none() && (function.is_init() || function.remarks.is_hidden) {
                return;
            }
            let ty = self.returned.unwrap_or(Ty::None);
            let title = format!("`{}` needs a return type", tree.name(function.name));
            let edit = (function.header.after(), format!(" -> {}", self.out.known.name(ty)));
            let problem = Diagnostic::new("E0204", title, tree.name_span(function.name), "");
            self.report(match ty {
                Ty::None => problem.safe_fix("it returns `None`", vec![edit]),
                // Something that it calls may not have a type either.
                Ty::Unknown => problem.help("for example, `-> int`"),
                _ if self.out.known.is_complete(ty) => {
                    problem.safe_fix(format!("it returns {}", self.a(ty)), vec![edit])
                }
                _ => problem.help("for example, `-> list[int]`"),
            });
            return;
        };
        let returns = self.wanted();
        let is_open = self.flow.reachable && has_code && !function.is_init();
        if is_open && !matches!(returns, Ty::None | Ty::Unknown) {
            let title = format!("`{}` can end without returning {}", tree.name(function.name), self.a(returns));
            let last = tree.block(first, end).last().map_or(function.header, |s| tree.stmt_span(s));
            let promise = format!("promises {}", self.a(returns));
            let problem = Diagnostic::new("E0302", title, tree.span(declared), promise);
            let missing = tree.block(first, end).last().and_then(|stmt| self.missing_members(stmt));
            self.report(match missing {
                Some(missing) => {
                    problem.also(last, format!("{missing} gets past this")).help("return something for it")
                }
                None => {
                    let problem = problem.also(last, "some path gets past this without a `return`");
                    problem.help("add a `return` at the end")
                }
            });
        }
    }

    /// Every variable needs a type that says what it holds.
    pub fn check_types(&mut self) {
        for number in 0..self.variables.len() {
            let variable = &self.variables[number];
            // The function around this one tells about those that come from there.
            let Some(ty) = variable.ty.filter(|_| !variable.hidden && !variable.declared) else { continue };
            // `result = function()` in a generic function, for a function that returns nothing, or
            // `for _ in steps()`.
            let is_loop = variable.value.is_none();
            let is_fine = |&part: &Ty| part == Ty::None || self.out.known.is_complete(part);
            let is_nothing = ty == Ty::None && (is_loop || !self.given.is_empty())
                || is_loop && self.out.known.parts(ty).is_some_and(|parts| parts.iter().all(is_fine));
            let is_open = !matches!(ty, Ty::Unknown | Ty::Type(_)) && !is_nothing && !self.out.known.is_complete(ty);
            if is_open && !self.out.known.has_lambda(ty) {
                self.open_type(number as u32, ty);
            }
        }
    }

    /// What the current function returns.
    pub(crate) fn wanted(&self) -> Ty {
        let current = self.current.expect("the parser only allows `return` in a function");
        let returns = self.out.signatures[current as usize].returns.unwrap_or(Ty::Unknown);
        self.promised(returns)
    }

    pub fn block(&mut self, first: StmtId, end: StmtId) {
        let mut at = first;
        while at < end && !self.leaves_rest(at, end) {
            (self.at, self.start) = (at, self.next);
            self.statement(at);
            self.unmix(Ty::Unknown);
            self.look_at_calls();
            at = self.tree[at].end;
        }
    }

    fn statement(&mut self, id: StmtId) {
        let stmt = self.tree[id];
        let (body, end) = (StmtId(id.0 + 1), stmt.end);
        if !matches!(stmt.kind, StmtKind::If { .. }) {
            self.forget_fleeting();
        }
        // It runs even if the program never gets to its end.
        self.flow.reachable |= self.tree.at_exit == Some(id);
        match stmt.kind {
            StmtKind::Assign { target, value } => {
                self.places(id);
                // The class of a sentinel has no statement of its own.
                if let Some(sentinel) = self.tree.sentinels.iter().find(|sentinel| sentinel.0 == target.sym)
                    && let Use::Class(class) = self.out.scope.get(sentinel.1)
                {
                    self.flow.set(self.out.known.classes[class as usize].variable, id);
                }
                self.expr(value);
                if target.at == self.tree.span(value).lo {
                    // Only the hidden variable of a `match` is where its value is.
                    self.subjects.insert(target.sym, value);
                }
                if !self.manage(target, value, end) {
                    self.assign(target, value);
                }
            }
            StmtKind::AssignSame { target, value } => {
                self.set_as_well(value, |checker| checker.assign(target, value));
            }
            StmtKind::Declare { target, ty, value } => self.declare(target, ty, value),
            StmtKind::Together { value } => self.together(body, end, value),
            StmtKind::Update { target, op, value } => {
                let declared = self.read(target);
                let left = self.narrowed_name(target.sym, declared);
                self.expr(value);
                if left != declared && matches!(self.out.known.sure(declared), Ty::Union(_)) {
                    self.out.updated.insert(value, left);
                }
                let right = self.more_or_value(op, left, value);
                let span = self.tree.name_span(target);
                if self.clues.is_some() {
                    self.note_update(target, op, left, value);
                }
                if let Some(ty) = self.any_change(op, (left, declared), value) {
                    return self.set(target, ty, None);
                }
                if left.is_number() && right.is_number() {
                    let ty = self.arithmetic(op, (left, span), (right, self.tree.span(value)), value);
                    return self.set(target, ty, None);
                }
                if let Some(ty) = self.special_change(op, left, value, right) {
                    return self.set(target, ty, None);
                }
                if let Some(ty) = self.mixed_arithmetic(op, (left, span), (right, self.tree.span(value)), value) {
                    if let Ty::Union(_) = declared {
                        // It can be any of them.
                        self.mixes.clear();
                    }
                    return self.set(target, ty, None);
                }
                self.update_object(span, op, (left, span), value);
            }
            StmtKind::Put { place, value } => {
                self.places(id);
                self.expr(value);
                // In `setattr(object, "name", value)` the place comes last, and it isn't a read.
                self.next = self.next.max(place.index() + 1);
                self.put(place, value);
            }
            StmtKind::PutSame { place, value } => self.set_as_well(value, |checker| checker.put(place, value)),
            StmtKind::PutTyped { place, ty, value } => self.put_typed(place, ty, value),
            StmtKind::Change { place, op, value } => self.change(place, op, value),
            StmtKind::Delete(place) => {
                self.place(place);
                if self.delete_own(place) {
                    return;
                }
                if let Expr::Attribute { object, name } = self.tree[place] {
                    return self.delete_attribute(place, object, name);
                }
                self.forget_place(place);
                self.is_never_missing(place);
                if self.any_store(place, None, place) {
                    return;
                }
                if let Expr::Item { object, index } = self.tree[place]
                    && self.any_change_inside(object, index, None)
                {
                    return;
                }
                if let Expr::Item { object, index } = self.tree[place]
                    && let ty @ Ty::Class(_) = self.out.types[object.index()]
                    && self.special_call(index, ty, Sym::DELETE_ITEM, &[index]).is_none()
                {
                    self.no_items(object, ty, Sym::DELETE_ITEM);
                }
            }
            StmtKind::Global(name) => self.global(name),
            StmtKind::Forget(name) => self.delete(name),
            StmtKind::Nonlocal(_) => {}
            StmtKind::If { test, other } => {
                self.condition(test);
                let (mark, before) = (self.flow.mark(), self.flow.reachable);
                let is_certain = self.is_certain(test, true);
                let is_rest = !is_certain && other == end && self.asks_for_rest(test);
                let facts = self.flow.facts.clone();
                if self.decided(test) == Some(false) {
                    self.out.never.insert(test);
                    self.flow.reachable = false;
                }
                self.assume(test, true);
                self.block(body, other);
                let then = self.flow.leave(mark, other);
                (self.flow.reachable, self.flow.facts) = (before, facts);
                self.has_fleeting = true;
                self.assume(test, false);
                if is_certain {
                    self.out.certain.insert(test);
                    self.flow.reachable = false;
                } else if is_rest && self.needs_rest(&then, end) {
                    self.out.asks_for_rest.insert(test);
                    self.flow.reachable = false;
                }
                self.block(other, end);
                let both = match &then {
                    Some((_, facts)) if self.flow.reachable && *facts != self.flow.facts => {
                        let here = std::mem::take(&mut self.flow.facts);
                        let both = self.common_facts(facts, &here);
                        self.flow.facts = here;
                        Some(both)
                    }
                    _ => None,
                };
                self.flow.join(mark, then, end);
                both.into_iter().for_each(|facts| self.flow.facts = facts);
            }
            StmtKind::Named { .. } => {}
            StmtKind::While { test, other, .. } => {
                self.enter_rounds(None, Some(test), (body, other));
                self.condition(test);
                self.looping(None, Some(test), (body, other, end));
            }
            StmtKind::For { target, items, other } => {
                self.expr(items);
                let declared = self.items_as_declared(target, items);
                let item = self.items(items);
                let item = declared.unwrap_or(self.unmix(item));
                self.look_at_calls();
                if self.clues.is_some() {
                    self.note_items(self.slot(target), items);
                }
                self.note_round(target, Some(item), (body, other));
                self.enter_rounds(Some(target), None, (body, other));
                self.rounds.clear();
                let tries = self.tries;
                self.tries += self.is_held(items) as u32;
                self.looping(Some((target, item, items)), None, (body, other, end));
                self.tries = tries;
            }
            StmtKind::Try { handlers, other, last } => self.try_statement(body, [handlers, other, last, end]),
            StmtKind::Except { .. } => unreachable!("only a `try` has these"),
            StmtKind::Leave { error, left, raised } => {
                self.expr(left);
                self.set(error, Ty::Class(Types::EXCEPTION), None);
                self.expr(raised);
            }
            StmtKind::Raise { value, cause } => self.raise(value, cause),
            StmtKind::Return(value) => {
                self.check_return(value);
                self.flow.reachable = false;
            }
            StmtKind::Yield(value) => {
                self.expr(value);
                self.check_yield(value);
            }
            StmtKind::Assert { test, message } => {
                self.condition(test);
                if let Some(message) = message {
                    self.expr(message);
                    self.value(message);
                    let ty = self.settle(message);
                    self.printable(message, ty);
                    self.failed_assertion(message);
                }
                let is_wrong = self.tree.literal_truth(test) == Some(false) || self.decided(test) == Some(false);
                self.assume(test, true);
                self.flow.reachable &= !is_wrong;
            }
            StmtKind::Expr(value) => {
                let ty = self.expr(value);
                // Text on its own is a comment, usually a docstring. So is `None`.
                if matches!(ty, Ty::Mixed | Ty::Each(_)) {
                    self.value(value);
                }
                self.check_awaited(value, ty);
                self.flow.reachable &= !self.out.endless.contains(&value);
            }
            StmtKind::Def(function) if let Some(inner) = self.tree.functions[function as usize].inner => {
                // The statement after it makes the object.
                if !inner.is_lambda {
                    self.skip_to(self.tree.functions[function as usize].exprs.1 as usize);
                }
            }
            StmtKind::Def(function) => {
                let code = &self.tree.functions[function as usize];
                self.enter_types(Item::Function(function));
                self.compute_once(code.defaults);
                self.leave_types();
                self.skip_to(code.exprs.1 as usize);
                if self.flow.reachable && !self.is_copy(Item::Function(function)) {
                    self.define_with_copies(function, body.0);
                }
            }
            StmtKind::Class(class) => {
                let is_known = self.enter_types(Item::Class(class));
                let written = &self.tree.classes[class as usize];
                if is_known && !self.is_copy(Item::Class(class)) {
                    for method in written.methods.0..written.methods.1 {
                        // A decorator in the class can ask for the function that a method became.
                        if self.flow.reachable && self.code_of(method).class.is_none() {
                            self.define_with_copies(method, body.0);
                        }
                    }
                    self.compute_once(written.shared);
                    self.note_descriptors(class as usize);
                }
                self.leave_types();
                self.skip_to(written.end as usize);
                for class in self.with_copies(Item::Class(class)) {
                    let Item::Class(number) = class else { continue };
                    let class = &self.tree.classes[number as usize];
                    if self.flow.reachable {
                        (class.methods.0..class.methods.1).for_each(|m| self.define_with_copies(m, end.0));
                    }
                    if let Use::Class(number) = self.out.scope.get(class.name.sym) {
                        self.flow.set(self.out.known.classes[number as usize].variable, end);
                    }
                }
            }
            StmtKind::Break => self.flow.add_break(),
            StmtKind::Continue => self.flow.reachable = false,
            StmtKind::Pass => {}
        }
    }

    /// What is computed where a function or a class is defined.
    fn compute_once(&mut self, all: List) {
        for shared in &self.tree.shared[all.range()] {
            self.skip_to(shared.from as usize);
            match shared.ty {
                Some(ty) => {
                    self.declare(shared.target, ty, Some(shared.value).filter(|&value| value != ExprId::PLACEHOLDER));
                }
                None => {
                    self.expr(shared.value);
                    self.assign(shared.target, shared.value);
                }
            }
            if let Use::Global(number) = self.out.scope.get(shared.target.sym)
                && shared.is_default
            {
                (self.variables[number as usize].shared, self.variables[number as usize].outer) = (true, true);
            }
        }
    }

    /// Going around again only ever sets more, so one walk over the body is enough. What is
    /// known at the start of a round was adjusted for that.
    fn looping(
        &mut self,
        target: Option<(Name, Ty, ExprId)>,
        test: Option<ExprId>,
        (body, other, end): (StmtId, StmtId, StmtId),
    ) {
        let endless = test.is_some_and(|t| self.tree.literal_truth(t) == Some(true));
        let (mark, before) = (self.flow.mark(), self.flow.reachable);
        let facts = self.flow.facts.clone();
        self.flow.enter_loop();
        test.inspect(|&t| self.assume(t, true));
        if let Some((target, item, items)) = target {
            self.set(target, item, None);
            self.note_pattern(target.sym, items);
        }
        self.block(body, other);
        self.flow.leave(mark, other);
        let exit = self.flow.leave_loop();
        self.flow.reachable = before && !endless;
        self.flow.facts = facts;
        test.inspect(|&t| self.assume(t, false));
        self.block(other, end);
        self.flow.join(mark, exit, end);
    }

    /// In `for x in [int, 5]`, a type that `x` has before the loop says what the list can hold.
    fn items_as_declared(&mut self, target: Name, items: ExprId) -> Option<Ty> {
        if !matches!(self.tree[items], Expr::List(_)) {
            return None;
        }
        let variable = &self.variables[self.slot(target) as usize];
        let ty = variable.ty.filter(|_| variable.declared)?;
        if self.out.known.anything(ty).is_none() && !matches!(ty, Ty::Union(_)) {
            return None;
        }
        let all = self.out.known.list_of(ty);
        self.fit(items, all, Some((self.tree.name_span(target), "this has a type already")));
        Some(ty)
    }

    /// `a, b = value`, where each target is a statement of its own.
    fn together(&mut self, first: StmtId, end: StmtId, whole: Option<ExprId>) {
        let parts = first.0..end.0;
        for at in parts.clone() {
            if let StmtKind::Put { place, .. } = self.tree[StmtId(at)].kind {
                self.place(place);
            }
        }
        if let Some(whole) = whole {
            self.expr(whole);
        }
        for at in parts.clone() {
            if let StmtKind::Put { value, .. } | StmtKind::Assign { value, .. } = self.tree[StmtId(at)].kind {
                self.expr(value);
            }
        }
        for at in parts {
            self.at = StmtId(at);
            match self.tree[self.at].kind {
                StmtKind::Put { place, value } => self.put(place, value),
                StmtKind::Assign { target, value } => self.assign(target, value),
                StmtKind::Def(_) => {}
                _ => unreachable!("only targets are inside"),
            }
        }
    }

    pub(crate) fn assign(&mut self, target: Name, value: ExprId) {
        if let Some(written) = self.written_for(target.sym) {
            if self.type_of_name(target.sym) != Some(self.out.types[value.index()]) {
                self.learn_form(written, self.out.types[value.index()]);
            }
            if self.tree.has_literals {
                self.check_literals(value, written, "declared here");
            }
        }
        if !self.open.is_empty()
            && let Some(known) = self.type_of_name(target.sym).filter(|&known| known != Ty::Unknown)
        {
            // `queue: deque[int] | None = None`, and `queue = deque()` later
            if let Some((odd, wanted)) = self.fill_open(value, known) {
                self.mismatch(odd, self.out.types[odd.index()], wanted, None);
            }
        }
        let mut ty = self.value(value);
        if !self.mixes.is_empty() {
            match self.type_of_name(target.sym) {
                Some(declared) => {
                    _ = self.adopt(value, declared);
                    ty = self.in_its_place(value, ty);
                }
                None => ty = self.unmix(ty),
            }
        }
        if self.clues.is_some() {
            self.note_assigned(target, value);
        }
        if let Ty::Lambda(_) = ty
            && !self.outer.contains(&target.sym)
        {
            ty = self.settle(value);
        }
        if let Ty::Class(_) = ty
            && self.out.known.is_function(ty)
            && !matches!(self.tree[value], Expr::Closure { function, .. } if self.is_def(function))
            && self.is_set_again(target)
        {
            // It can be another function later.
            ty = self.out.known.widened(ty);
        }
        self.set(target, ty, Some(value));
        self.note_pattern(target.sym, value);
    }

    /// Whether a function inside of other code has a name. The parser knows if that is its only use.
    fn is_def(&self, function: u32) -> bool {
        self.tree.functions[function as usize].inner.is_some_and(|inner| !inner.is_lambda)
    }

    /// Whether anything else sets a variable too.
    pub(crate) fn is_set_again(&mut self, target: Name) -> bool {
        let tree = self.tree;
        let (first, end) = match self.current {
            Some(function) => tree.functions[function as usize].body,
            None => (StmtId(0), StmtId(tree.stmts.len() as u32)),
        };
        let mut at = first;
        while at < end {
            let kind = tree[at].kind;
            let is_it = |name: Name| name.sym == target.sym && name.at != target.at;
            if kind.sets().is_some_and(|(name, _)| is_it(name)) {
                return true;
            }
            at = if let StmtKind::Def(_) = kind { tree[at].end } else { StmtId(at.0 + 1) };
        }
        if self.current.is_some() {
            // One that is no variable of this function was set outside of it.
            return self.own_number(target.sym).is_none_or(|number| self.variables[number as usize].cell.is_some());
        }
        self.is_global_somewhere(target.sym)
    }

    /// Whether any function declares a name with `global`.
    pub(crate) fn is_global_somewhere(&self, name: Sym) -> bool {
        let global = |stmt: &Stmt| if let StmtKind::Global(name) = stmt.kind { Some(name.sym) } else { None };
        self.globals.get_or_init(|| self.tree.stmts.iter().filter_map(global).collect()).contains(&name)
    }

    /// The type of what stands right of `op=`. A list takes all items that a loop would get.
    pub(crate) fn more_or_value(&mut self, op: BinaryOp, left: Ty, right: ExprId) -> Ty {
        match self.out.types[right.index()] {
            each @ Ty::Each(_) if op == BinaryOp::Add && self.out.known.kind(left) == Some(Kind::List) => each,
            Ty::Class(_) | Ty::Union(_)
                if left.is_number()
                    || left == Ty::Str
                    || self.out.known.has_bytes(left)
                    || matches!(left, Ty::Set(_)) =>
            {
                self.plain_for(right, &[Sym::binary(op, Side::Right)])
            }
            _ => self.value(right),
        }
    }

    /// `items += more` changes the list itself, like `extend`.
    pub(crate) fn update_object(&mut self, target: Span, op: BinaryOp, (left, span): (Ty, Span), value: ExprId) {
        match (left, self.out.types[value.index()]) {
            (Ty::Unknown, _) | (_, Ty::Unknown) => {}
            (Ty::Str, Ty::Str) if op == BinaryOp::Add => {}
            (Ty::Str, Ty::Int | Ty::Bool) if op == BinaryOp::Mul => {}
            (Ty::Str, ty) if op == BinaryOp::Add => self.only_text(value, ty),
            (Ty::List(_), right) if op == BinaryOp::Add && self.are_bytes(left, right) => {}
            (Ty::List(_), right) if self.out.known.has_bytes(left) && self.out.known.is_view(right) => {
                self.wants_bytes_of_view(value);
            }
            (Ty::List(_), right) if op == BinaryOp::Add && self.out.known.has_bytes(left) => {
                let title = format!("only bytes can be added to a `bytearray`, not {}", self.a(right));
                let problem = Diagnostic::new("E0203", title, self.tree.span(value), "");
                let is_list = self.out.known.item(right).is_some_and(|item| matches!(item, Ty::Int | Ty::Bool));
                let help = format!("`{}.extend(...)` takes all numbers of a list", self.source.snippet(target));
                self.report(if is_list { problem.help(help) } else { problem });
            }
            (Ty::List(_), right)
                if op == BinaryOp::Add
                    && self.out.known.kind(left) == Some(Kind::List)
                    && self.out.known.kind(right) != Some(Kind::List) =>
            {
                let item = self.out.known.item(left).unwrap_or(Ty::Unknown);
                self.more_items(value, item);
            }
            (Ty::List(_), right) if op == BinaryOp::Add && self.can_be_part(right, left) => {}
            (Ty::List(_), _) if op == BinaryOp::Add => {
                let is_tuple = self.out.known.kind(left) == Some(Kind::Tuple);
                self.fit(value, left, Some((span, if is_tuple { "this is the tuple" } else { "this is the list" })));
            }
            (Ty::List(_), Ty::Int | Ty::Bool) if op == BinaryOp::Mul => {}
            (Ty::Dict(_), _) if op == BinaryOp::Or && self.out.known.record(left).is_some() => {
                self.fit_part(value, left);
            }
            (Ty::Dict(_), _) if op == BinaryOp::Or => _ = self.fit(value, left, Some((span, "this is the dictionary"))),
            (Ty::Set(_), _) if op.is_of_sets() => _ = self.fit(value, left, Some((span, "this is the set"))),
            (Ty::Maybe(_), _) => {
                let title = format!("`{}` might be `None` here", self.source.snippet(target));
                self.report(Diagnostic::new("E0206", title, span, ""));
            }
            (_, right) => {
                let title = format!("`{}=` doesn't work on {} and {}", op.symbol(), self.a(left), self.a(right));
                self.report(Diagnostic::new("E0203", title, self.tree.stmt_span(self.at), ""));
            }
        }
    }

    fn declare(&mut self, target: Name, ty: ExprId, value: Option<ExprId>) {
        let declared = self.annotation(ty, false);
        if self.outer.contains(&target.sym) {
            let title = format!("the type of `{}` is decided outside of the function", self.tree.name(target));
            return self.report(Diagnostic::new("E0202", title, self.tree.span(ty), "").help("leave it out here"));
        }
        // The type of a class value can be one that a base before it says.
        self.skip_to(self.next.max(ty.index() + 1));
        let number = self.slot(target);
        let variable = &mut self.variables[number as usize];
        match variable.ty {
            Some(known) if known != declared && known != Ty::Unknown && declared != Ty::Unknown => {
                if self.starts_anew(target, self.clues.is_none()) {
                    return;
                }
                let variable = &self.variables[number as usize];
                let first = variable.name();
                let title = format!("`{}` already has a type", self.tree.name(target));
                let now = format!("declared as {} here", self.a(declared));
                let problem = Diagnostic::new("E0202", title, self.tree.name_span(target), now);
                let problem = problem.also(self.tree.name_span(first), format!("{} since here", self.a(known)));
                self.report(problem.help("use a second variable"));
            }
            _ => (variable.ty, variable.declared, variable.first) = (Some(declared), true, target.at),
        }
        self.variables[number as usize].written = Some(ty);
        if let Some(value) = value {
            self.expr(value);
            let found = self.value(value);
            let is_tuple = |shared: &Shared| shared.is_tuple && shared.value == value;
            if let Expr::List(_) = self.tree[value]
                && !self.views.contains_key(&ty)
                && self.tree.shared.iter().any(is_tuple)
            {
                self.learn_form(ty, Ty::Empty(Kind::Tuple));
            } else if found != declared {
                self.learn_form(ty, found);
            }
            let because = Some((self.tree.name_span(target), "declared here"));
            if self.fit(value, declared, because) && self.tree.has_literals {
                self.check_literals(value, ty, "declared here");
            }
            self.flow.set(number, self.after());
            self.learn(target.sym, declared, found, Some(value));
            self.note_pattern(target.sym, value);
        }
    }

    /// Updates what is known after a variable got a new value.
    fn learn(&mut self, name: Sym, declared: Ty, found: Ty, value: Option<ExprId>) {
        let found = value.map_or(found, |value| self.in_its_place(value, found));
        self.forget_variable(name);
        if let Some(class) = self.learned(declared, found) {
            self.know_variable(name, class);
        }
    }

    fn check_return(&mut self, value: Option<ExprId>) {
        let code = &self.tree.functions[self.current.expect("inside a function") as usize];
        if self.only_gives_items() {
            if let Some(value) = value.filter(|&value| !matches!(self.tree[value], Expr::NoneValue)) {
                self.returns_from_iterator(value);
            }
            return;
        }
        if value.is_some_and(|value| self.declines(value)) {
            return;
        }
        if let (Some(value), true) = (value, self.gives_items()) {
            return self.check_passed_on(value);
        }
        if let (Some(value), true) = (value, code.remarks.is_split) {
            return self.returns_from_split(value);
        }
        let found = value.map_or(Ty::None, |v| match self.expr(v) {
            // `return fail("...")`: nothing comes back.
            _ if self.out.endless.contains(&v) => Ty::None,
            Ty::Mixed | Ty::BuiltIn(_) | Ty::Type(_) => self.value(v),
            Ty::Each(_) if matches!(self.wanted(), Ty::Class(_)) => self.value(v),
            _ if self.is_range(v) => self.value(v),
            ty => ty,
        });
        if value.is_some_and(|value| self.out.endless.contains(&value)) {
            return;
        }
        if code.remarks.never_ends {
            return self.gets_out(code, self.tree.stmt_span(self.at));
        }
        value.inspect(|&value| self.passes_on(value, found));
        value.inspect(|&value| self.note_returned(value));
        let span = self.tree.stmt_span(self.at);
        self.returned = match self.returned {
            None | Some(Ty::Unknown) => Some(found),
            Some(before) => Some(self.out.known.join(before, found).unwrap_or(before)),
        };
        self.check_complete(span, "when `__init__` ends here");
        let function = &self.tree.functions[self.current.expect("inside a function") as usize];
        self.note_result(function, found, span);
        if let (Some(value), true) = (value, self.clues.is_some()) {
            self.note_wanted(value, self.wanted());
        }
        let Some(declared) = function.returns else {
            let wanted = self.wanted();
            let is_written = || self.current.is_some_and(|function| self.lessons.written.has(function));
            if let Some(value) = value.filter(|_| wanted == Ty::None || is_written()) {
                self.fit(value, wanted, None);
            }
            return;
        };
        if function.remarks.forwards.is_some() && found != Ty::Unknown && found != self.wanted() {
            let number = self.current.expect("inside a function");
            self.lessons.is_new |= self.lessons.forwards.insert(number, found).is_none();
            return;
        }
        let (wanted, reason) = (self.wanted(), "the return type is declared here");
        match value {
            Some(value) => {
                self.same(value, found, wanted, || (Some(declared), reason));
                self.is_of_own_class(value, declared);
            }
            None if wanted != Ty::None && wanted != Ty::Unknown => {
                let title = format!("`{}` must return {}", self.tree.name(function.name), self.a(wanted));
                let problem = Diagnostic::new("E0201", title, span, "this returns `None`");
                self.report(problem.also(self.tree.span(declared), reason));
            }
            None => {}
        }
    }

    /// The point from which the current statement's effects count.
    pub fn after(&self) -> StmtId {
        StmtId(self.at.0 + 1)
    }

    /// The number of a variable that the current scope sets.
    pub(crate) fn slot(&self, name: Name) -> u32 {
        self.own_number(name.sym).expect("assigned names were collected first")
    }

    pub(crate) fn own_number(&self, name: Sym) -> Option<u32> {
        match self.current {
            Some(_) => self.locals.get(name),
            None => match self.out.scope.get(name) {
                Use::Global(number) => Some(number),
                _ => None,
            },
        }
    }

    /// `del name`
    fn delete(&mut self, name: Name) {
        let is_set = |number: u32| self.variables[number as usize].first != name.at;
        if self.outer.contains(&name.sym) || !self.own_number(name.sym).is_some_and(is_set) {
            let what = format!("`del` of `{}` is", self.tree.name(name));
            return self.report(Diagnostic::unsupported(&what, self.tree.name_span(name)));
        }
        self.read(name);
        self.forget_variable(name.sym);
    }

    /// `global name`
    fn global(&mut self, name: Name) {
        let (text, span) = (self.tree.name(name), self.tree.name_span(name));
        if self.current.is_none() {
            let title = "`global` only means something in a function";
            return self.report(Diagnostic::new("E0304", title, span, "").help("leave it out"));
        }
        match self.out.scope.get(name.sym) {
            Use::Global(number) if self.out.module[number as usize].ty.is_some() => {
                let variable = &mut self.out.module[number as usize];
                (variable.shared, variable.outer) = (true, true);
            }
            _ => {
                let title = format!("the module never sets `{text}` itself");
                let problem = Diagnostic::new("E0303", title, span, "");
                self.report(problem.help("give it a first value outside of the function, so that its type is clear"));
            }
        }
    }

    /// Sets a variable of the module from a function.
    fn set_outer(&mut self, name: Name, ty: Ty, value: Option<ExprId>) {
        let Use::Global(number) = self.out.scope.get(name.sym) else { return };
        let variable = &self.out.module[number as usize];
        let Some(known) = variable.ty else { return };
        let first = self.tree.name_span(variable.name());
        if self.clues.is_some() {
            self.set_untyped_outer(number, ty, value, self.tree.name_span(name));
            return self.learn(name.sym, known, ty, value);
        }
        match value {
            Some(value) => _ = self.fit(value, known, Some((first, "this decides its type"))),
            None if self.out.known.fits(ty, known) => {}
            None => {
                let title =
                    format!("`{}` is {}, so it can't become {}", self.tree.name(name), self.a(known), self.a(ty));
                let problem = Diagnostic::new("E0202", title, self.tree.stmt_span(self.at), "");
                self.report(problem.also(first, "this decides its type"));
            }
        }
        self.learn(name.sym, known, ty, value);
    }

    /// Records that a variable is set to a value of this type.
    #[inline]
    pub fn set(&mut self, name: Name, ty: Ty, value: Option<ExprId>) {
        if self.outer.contains(&name.sym) {
            return self.set_outer(name, ty, value);
        }
        let number = self.slot(name);
        self.flow.set(number, self.after());
        if self.clues.is_some() {
            let declared = self.set_untyped(name, number, ty, value);
            return self.learn(name.sym, declared, ty, value);
        }
        let either = self.lessons.either.get(&(self.current, name.sym)).copied();
        let variable = &mut self.variables[number as usize];
        match variable.ty {
            None if let Some(both) = either => {
                (variable.ty, variable.first) = (Some(both), name.at);
                _ = value.map(|value| self.adopt(value, both));
            }
            None => {
                (variable.ty, variable.first, variable.value) = (Some(ty), name.at, value);
                if let Some(value) =
                    value.filter(|_| matches!(ty, Ty::Class(_) | Ty::List(_) | Ty::Dict(_) | Ty::Set(_)))
                {
                    self.variables[number as usize].ty = Some(self.declared_type(value).unwrap_or(ty));
                }
            }
            Some(known) if known == ty || known == Ty::Unknown || ty == Ty::Unknown => {}
            Some(known) => self.other_type(name, number, known, ty, value),
        }
        let declared = self.variables[number as usize].ty.unwrap_or(ty);
        if !declared.is_number() {
            self.learn(name.sym, declared, ty, value);
        }
    }

    /// The type of a variable or an attribute everywhere, and not just at this point.
    fn declared_type(&self, id: ExprId) -> Option<Ty> {
        match self.tree[id] {
            Expr::Name(sym) => match self.locals.resolve(&self.out.scope, sym) {
                Use::Global(number) if self.current.is_some() => self.out.module[number as usize].ty,
                Use::Local(number) | Use::Global(number) => self.variables[number as usize].ty,
                _ => None,
            },
            Expr::Attribute { object, name } => {
                let class = self.out.known.class(self.out.types[object.index()])?;
                class.fields.iter().find(|f| f.name.sym == name)?.ty
            }
            _ => None,
        }
    }

    /// A value whose type isn't exactly the one of the variable.
    fn other_type(&mut self, name: Name, number: u32, known: Ty, ty: Ty, value: Option<ExprId>) {
        let fits = match value {
            Some(value) => self.adopt(value, known).is_none(),
            None => self.out.known.fits(ty, known),
        };
        // In a method that a class below has too, `self` is one of those, and others may not be.
        let as_written = |ty: Ty| if let Ty::Class(class) = ty { Some(self.out.known.as_written(class)) } else { None };
        let is_same = as_written(known).is_some_and(|class| as_written(ty) == Some(class));
        if fits || self.starts_anew(name, self.clues.is_none() && !is_same) {
            return;
        }
        if is_same {
            let text = self.tree.name(name);
            let what = format!("changing `{text}` like this is");
            let problem = Diagnostic::unsupported(&what, self.tree.name_span(name));
            let problem = problem.note("a class with several bases has this method too");
            self.report(problem.help(format!("use a second variable that starts as `{text}`")));
            self.variables[number as usize].ty = Some(Ty::Unknown);
            return;
        }
        // One name for several files is so common that nobody should have to say what it can be.
        let is_file = |ty: Ty| match self.out.known.sure(ty) {
            Ty::Class(class) => self.tree.classes[class as usize].file as usize == Source::IO,
            Ty::Union(_) => self.lessons.either.get(&(self.current, name.sym)) == Some(&known),
            _ => false,
        };
        let are_files = is_file(known) && is_file(ty) && !self.variables[number as usize].declared;
        if are_files || self.tree.either.contains(&name.sym) {
            let both = self.out.known.join(known, ty).filter(|_| are_files);
            let both = both.unwrap_or_else(|| self.union_of(&[known, ty]));
            if both != Ty::Unknown {
                self.lessons.either.insert((self.current, name.sym), both);
                self.lessons.is_new = true;
                return;
            }
        }
        let variable = &self.variables[number as usize];
        if !variable.declared
            && let Some(both) = self.out.known.join(known, ty)
        {
            // It can hold both, if its type says so from the start.
            let span = self.tree.name_span(variable.name());
            if self.out.known.is_complete(both) && variable.value.is_some() {
                self.variables[number as usize].ty = Some(both);
                let (text, both) = (self.tree.name(name), self.out.known.name(both));
                let title = format!("`{text}` needs a type, because it is {} later", self.a(ty));
                let problem = Diagnostic::new("E0204", title, span, format!("this makes it {}", self.a(known)));
                let problem = problem.also(self.tree.name_span(name), format!("this makes it {}", self.a(ty)));
                return self.report(match self.declaration(span, &both) {
                    Some(edit) => problem.safe_fix("write down what it can be", vec![edit]),
                    None => problem.help(format!("write down what it can be on a line before this: `{text}: {both}`")),
                });
            }
        }
        self.change_of_type(name, number, known, ty, value);
        if !self.out.known.is_complete(known) {
            self.variables[number as usize].ty = Some(Ty::Unknown);
        }
    }

    /// Whether a name that gets another type is one of several variables with this name. The
    /// next look sees each of them on its own. A type can hold until the next one.
    pub(crate) fn starts_anew(&mut self, name: Name, types_hold: bool) -> bool {
        if !self.lessons.with_lives.insert((self.current, name.sym)) {
            return false;
        }
        let lives = self.tree.lives(self.current, name.sym, types_hold);
        let has_several = lives.is_some();
        self.lessons.is_new |= has_several;
        self.lessons.lives.extend(lives);
        has_several
    }

    /// Whether a name is all that its statement sets, so that a type can follow it.
    pub(crate) fn stands_alone(&self, name: Span) -> bool {
        let text = self.source.padded();
        let (before, after) = (&text[..name.lo as usize], text[name.hi as usize..].trim_start());
        let line = before.rsplit(['\n', ';']).next().unwrap_or(before);
        line.trim().is_empty() && after.starts_with('=') && !after.starts_with("==") && !self.is_chained(name)
    }

    /// Gives the value to a further place in `a = b = value`. A list that is written out there can
    /// only have the type that one of them wants.
    fn set_as_well(&mut self, value: ExprId, set: impl FnOnce(&mut Self)) {
        let inside = self.tree.first_of(value)..value.index() + 1;
        let is_new = |id: &ExprId| self.is_display(*id) && self.out.known.is_complete(self.out.types[id.index()]);
        let new = inside.map(ExprId::new).filter(is_new).map(|id| (id, self.out.types[id.index()]));
        let new: Vec<_> = new.collect();
        set(self);
        if let Some(&(id, first)) = new.iter().find(|&&(id, first)| self.out.types[id.index()] != first) {
            let (first, next) = (self.a(first), self.a(self.out.types[id.index()]));
            let problem = Diagnostic::unsupported(&format!("{first} that is {next} too is"), self.tree.span(id));
            self.report(problem.help("give all places the same type, or set one of them first and the others from it"));
        }
    }

    /// Whether this is the first name in `a = b = value`.
    pub(crate) fn is_chained(&self, name: Span) -> bool {
        let is_it = |pair: &[Stmt]| match (pair[0].kind, pair[1].kind) {
            (StmtKind::Assign { target, .. }, StmtKind::AssignSame { .. } | StmtKind::PutSame { .. }) => {
                target.at == name.lo
            }
            (StmtKind::Put { place, .. }, StmtKind::AssignSame { .. } | StmtKind::PutSame { .. }) => {
                self.tree.span(place).hi == name.hi
            }
            _ => false,
        };
        self.tree.stmts.windows(2).any(is_it)
    }

    /// The class of a variable in a class where only a type makes a field, and it has none.
    pub(crate) fn class_with_fields(&self, at: u32) -> Option<&typhon_syntax::Class> {
        let is_it = |shared: &Shared| !shared.is_default && shared.name.at == at && shared.ty.is_none();
        let has_fields = |class: &&typhon_syntax::Class| class.data.is_some() || class.like == Like::Tuple;
        let mut classes = self.tree.classes.iter().filter(has_fields);
        classes.find(|class| self.tree.shared[class.shared.range()].iter().any(is_it))
    }

    /// Where a name gets its type, and what to write there: after the name, or in a line of its
    /// own if the statement sets something else too.
    pub(crate) fn declaration(&self, name: Span, ty: &str) -> Option<(Span, String)> {
        if self.stands_alone(name) {
            return match self.class_with_fields(name.lo) {
                Some(class) if class.like == Like::Tuple => None,
                Some(_) => Some((name.after(), format!(": ClassVar[{ty}]"))),
                None => Some((name.after(), format!(": {ty}"))),
            };
        }
        let text = self.source.padded();
        let start = |span: &Span| text[..span.lo as usize].rfind('\n').map_or(0, |at| at + 1);
        let is_first = |span: &&Span| text[start(span)..span.lo as usize].trim().is_empty();
        let is_around = |span: &&Span| span.lo <= name.lo && name.hi <= span.hi;
        let around = self.tree.stmt_spans.iter().filter(is_around).filter(is_first);
        let whole = around.min_by_key(|span| span.hi - span.lo)?;
        // These go on with the statement before them.
        let word = text[whole.lo as usize..].split(|c: char| !c.is_alphanumeric()).next()?;
        if matches!(word, "elif" | "else" | "except" | "finally" | "case") {
            return None;
        }
        let start = start(whole);
        let line = format!("{}{}: {ty}\n", &text[start..whole.lo as usize], self.source.snippet(name));
        Some((Span::new(start as u32, start as u32), line))
    }

    #[cold]
    fn change_of_type(&mut self, name: Name, number: u32, known: Ty, ty: Ty, value: Option<ExprId>) {
        let tree = self.tree;
        let variable = &self.variables[number as usize];
        let (first, declared, start) = (tree.name_span(variable.name()), variable.declared, variable.value);
        let (was, now) = (self.a(known), self.a(ty));
        let title = format!("`{}` is {was}, so it can't become {now}", tree.name(name));
        let is_loop = matches!(tree[self.at].kind, StmtKind::For { .. });
        let label = if value.is_some() || is_loop { tree.name_span(name) } else { tree.stmt_span(self.at) };
        self.note_wider(value, label, (ty, known), Some(tree.name_span(variable.name())));
        let mut problem = Diagnostic::new("E0202", title, label, format!("this makes it {now}"));
        problem = match start {
            _ if declared => problem.also(first, format!("declared as {was} here")),
            Some(start) => problem.also(tree.span(start), format!("it starts as {was} here")),
            None => problem.also(first, format!("it starts as {was} here")),
        };
        let lives = declared.then(|| tree.lives(self.current, name.sym, false)).flatten();
        if lives.is_some_and(|lives| lives.starts_another(self.at))
            && self.out.known.is_complete(ty)
            && self.stands_alone(tree.name_span(name))
        {
            let text = format!(": {}", self.out.known.name(ty));
            let what = "say its type, and it's a new variable with the same name";
            // What comes after this is about the new one.
            self.variables[number as usize].ty = Some(Ty::Unknown);
            return self.report(problem.safe_fix(what, vec![(tree.name_span(name).after(), text)]));
        }
        let fix = match start {
            Some(start) if !declared => self.conversion(start, known, ty),
            _ => None,
        };
        let both = if declared || start.is_none() { Ty::Unknown } else { self.union_of(&[known, ty]) };
        self.report(match fix {
            Some(edits) => problem.fix(format!("start with {now}"), edits),
            None if both != Ty::Unknown && self.out.known.is_complete(both) && self.stands_alone(first) => {
                let both = self.out.known.name(both);
                problem.help(format!("use a second variable, or start with `{}: {both} = ...`", tree.name(name)))
            }
            None => problem.help("use a second variable"),
        });
    }

    /// Continues with another expression. Those in between belong to something else.
    pub fn skip_to(&mut self, index: usize) {
        self.next = index;
        self.guard = self.tree.guards.partition_point(|g| g.from.index() < index);
        self.find_guard();
    }

    fn find_guard(&mut self) {
        self.guarded = self.tree.guards.get(self.guard).map_or(usize::MAX, |g| g.from.index());
    }

    /// Gives a type to an expression and everything in it.
    #[inline]
    pub fn expr(&mut self, id: ExprId) -> Ty {
        self.walk(id.index() + 1);
        self.out.types[id.index()]
    }

    /// Gives a type to every expression before `end`. Parts come before the whole in the
    /// list, so one step forward per expression is all it takes.
    #[inline]
    pub fn walk(&mut self, end: usize) {
        if self.guarded < end || !self.guards.is_empty() {
            return self.walk_guarded(end);
        }
        let mut index = self.next;
        while index < end {
            while let Expr::Skip(to) = self.tree.exprs[index] {
                index = to.index();
                self.next = index;
            }
            self.infer_one(index);
            index += 1;
        }
        self.next = end;
    }

    #[inline]
    fn infer_one(&mut self, index: usize) {
        let ty = self.infer(index);
        self.out.types[index] = self.out.known.opened(ty);
        if !self.flow.facts.is_empty()
            && let Expr::Call { .. } | Expr::Method { .. } | Expr::Apply(_) = self.tree.exprs[index]
        {
            self.forget_called(ExprId::new(index));
        }
        self.look_at_calls();
    }

    #[inline]
    fn look_at_calls(&mut self) {
        if !self.flow.hidden.is_empty() {
            self.forget_hidden();
        }
    }

    /// The same, where some expressions only run if a test before them had some answer.
    #[inline(never)]
    fn walk_guarded(&mut self, end: usize) {
        let mut index = self.next;
        while index < end {
            while let Expr::Skip(to) = self.tree.exprs[index] {
                index = to.index();
                self.skip_to(index);
            }
            self.next = index;
            while self.guarded == index {
                let guard = self.tree.guards[self.guard];
                self.guards.push((guard.to.index(), self.flow.facts.clone(), self.flow.mark()));
                self.assume(guard.test, guard.holds);
                self.guard += 1;
                self.find_guard();
            }
            self.infer_one(index);
            while let Some((_, facts, mark)) = self.guards.pop_if(|g| g.0 == index) {
                self.leave_guard(facts, mark);
            }
            index += 1;
        }
        self.next = end;
    }

    /// Continues after something that may not run. What it sets isn't sure to be there.
    fn leave_guard(&mut self, facts: Vec<Fact>, mark: usize) {
        self.flow.facts = facts;
        if self.flow.mark() == mark {
            return;
        }
        self.flow.leave(mark, self.at);
    }

    /// The test of an `if`, `while` or `assert`. Any value works.
    fn condition(&mut self, id: ExprId) {
        self.expr(id);
        self.test(id);
        self.look_at_calls();
    }

    /// The part of a mismatch explanation that points at a declaration.
    pub fn same(
        &mut self,
        id: ExprId,
        found: Ty,
        wanted: Ty,
        because: impl FnOnce() -> (Option<ExprId>, &'static str),
    ) {
        if found != wanted || !self.mixes.is_empty() || self.tree.has_literals {
            let (declared, text) = because();
            if let Some(declared) = declared.filter(|_| found != wanted) {
                self.learn_form(declared, found);
            }
            let fits = self.fit(id, wanted, declared.map(|d| (self.tree.span(d), text)));
            if let (true, true, Some(declared)) = (fits, self.tree.has_literals, declared) {
                self.check_literals(id, declared, text);
            }
        }
    }

    /// Where the name of the called function stands.
    pub fn callee_span(&self, call: ExprId) -> Span {
        match self.tree[call] {
            Expr::Call { callee, .. } => {
                // It can have another name here, and stand behind the one of its module.
                let (at, whole) = (self.tree.span(call).lo, self.source.snippet(self.tree.span(call)));
                let is_part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.');
                let written = &whole[..whole.find(|c| !is_part(c)).unwrap_or(whole.len())];
                let start = written.rfind('.').map_or(0, |dot| dot + 1);
                match written.len() {
                    0 => self.tree.name_span(Name { sym: callee, at }),
                    end => Span::new(at + start as u32, at + end as u32),
                }
            }
            Expr::Method { name, args } => self.member_span(self.tree.args[args.range()][0].value, name),
            _ => self.tree.span(call),
        }
    }

    /// What `a op b` gives, for two values that can be used.
    #[inline]
    pub fn arithmetic(&mut self, op: BinaryOp, left: (Ty, Span), right: (Ty, Span), power: ExprId) -> Ty {
        use BinaryOp::*;
        if left.0 == Ty::Unknown || right.0 == Ty::Unknown {
            return Ty::Unknown;
        }
        let float = left.0 == Ty::Float || right.0 == Ty::Float;
        match op {
            Div => Ty::Float,
            And | Or | Xor | Shl | Shr if float => {
                self.bits_of_float(op, left, right);
                Ty::Unknown
            }
            MatMul | DivMod => {
                let title = format!("`{}` doesn't work on {} and {}", op.symbol(), self.a(left.0), self.a(right.0));
                let mut problem = Diagnostic::new("E0203", title, left.1.to(right.1), "");
                if op == MatMul {
                    problem = problem.help("`*` multiplies numbers");
                }
                self.report(problem);
                Ty::Unknown
            }
            And | Or | Xor if left.0 == Ty::Bool && right.0 == Ty::Bool => Ty::Bool,
            // `2 ** -1` is a `float` in Python, while `2 ** 1` is an `int`.
            Pow if !float && self.tree.literal_int(power).is_some_and(|p| p < 0) => Ty::Float,
            _ if float => Ty::Float,
            _ => Ty::Int,
        }
    }
}

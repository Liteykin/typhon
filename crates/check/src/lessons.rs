//! What one look at a program teaches the next one. Only later code says what a `lambda` takes
//! that nobody gave a type: `twice = lambda n: 2 * n` needs `twice(21)`. Then the checker
//! looks at everything again, and knows it from the start. A program without that needs one look.

use crate::above::Above;
use crate::arguments::Arguments;
use crate::asked::Reply;
use crate::converted::Made;
use crate::dynamic::{Operator, Rewrite};
use crate::extras::Extras;
use crate::forms::{Form, Forms};
use crate::generics::Instances;
use crate::lacks::Lacks;
use crate::mixins::Rest;
use crate::protocols::Protocols;
use crate::split::Splits;
use crate::unions::Unions;
use crate::walk::Checker;
use crate::written::Written;
use crate::{Ty, Types, Use, left_out};
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use typhon_abi::pattern::Pattern;
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{
    Arg, Builtin, ClassKind, Expr, ExprId, Given, Item, Left, LeftOut, List, Lives, MethodKind, Param, StmtId,
    StmtKind, Sym, Tree,
};

/// What some use of a `lambda` says about it.
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Lesson {
    /// The types of its parameters, as far as the use gives them.
    pub params: Vec<Option<Ty>>,
    pub returns: Option<Ty>,
}

/// Something that can be called, in the place of a value. It becomes a function as soon as
/// somebody says what it takes. Until then, this number and its own stand for the class of that.
pub(crate) struct Callable {
    id: ExprId,
    left: Left,
    /// The function around it.
    outer: Option<u32>,
    /// What it takes, if that is written in Python.
    params: Option<Vec<Param>>,
}

const CALLABLE: u16 = 1 << 15;

/// Whether this is something that can be called, and that the next look knows as a function.
pub(crate) fn becomes_function(ty: Ty) -> bool {
    matches!(ty, Ty::Lambda(class) if class >= CALLABLE)
}

#[derive(Default)]
pub(crate) struct Lessons {
    /// By the class of the `lambda`.
    pub lambdas: HashMap<u16, Lesson>,
    pub callables: Vec<Callable>,
    /// Calls such as `str.upper(text)`, which are `text.upper()`.
    on_first: Vec<ExprId>,
    /// `Track("a")(function)`, if the `__call__` of that object has type parameters.
    pub(crate) by_method: Vec<ExprId>,
    /// What is `match[1]`, and becomes `match.group(1)`.
    pub groups: Vec<ExprId>,
    /// What was made for some types.
    pub instances: Instances,
    pub unions: Unions,
    /// What gets to places for an `Any` or an `object`.
    pub anything: HashMap<Sym, Vec<Ty>>,
    /// What the functions among these return.
    pub unclear: HashMap<u16, Ty>,
    /// The classes that get to such places.
    pub held: Vec<Ty>,
    /// The names of classes that are no functions, because they get to such a place.
    pub held_names: HashSet<ExprId>,
    /// The values that are taken for such an object, because no other one has the method that is
    /// called, and those that wait for the end of a look that finds nothing else.
    pub only_held: HashSet<ExprId>,
    pub last_held: Vec<ExprId>,
    /// What the program writes with `pickle`.
    pub pickled: Vec<Ty>,
    /// Methods of the library that make no sense for the types of their class: there is no `<`
    /// between two `deque[Point]` if there is none between two points.
    pub missing: HashSet<u32>,
    pub protocols: Protocols,
    /// The types of attributes that only the checked code of their class says.
    pub fields: HashMap<(usize, Sym), Ty>,
    /// The types of what the sides of a `|` in a pattern set, by the function around it.
    pub either: HashMap<(Option<u32>, Sym), Ty>,
    /// The regular expressions that are written out, by their text and their flags.
    pub patterns: Vec<(u32, u32, Rc<Pattern>)>,
    /// The pattern of the matches that a `lambda` gets.
    pub matches: HashMap<u32, u32>,
    /// What methods return that a decorator changed.
    pub forwards: HashMap<u32, Ty>,
    /// The generators with `@contextmanager` that can end an exception from their `with`.
    pub swallows: HashSet<u32>,
    /// The functions without a `yield` that return an object for the items they promise.
    pub gives_objects: HashSet<u32>,
    /// What an `__eq__` without a test of its own was asked about, by where its name is.
    pub compared: HashMap<u32, Vec<Ty>>,
    /// What the `__eq__` of the classes below one get while the program compares values, by where the
    /// name of that is, and the classes with code that can't work with it.
    pub met: HashMap<u32, Vec<Ty>>,
    pub unmet: HashSet<u32>,
    /// The generic classes of which objects with different types are compared with each other.
    pub crossed: HashSet<u32>,
    /// The functions of `asdict` and `astuple` that this look found the meaning of.
    pub converted: Vec<(u32, Made)>,
    /// What the parsers of `argparse` make.
    pub arguments: Arguments,
    /// What places with a type like `Sequence[int]` are for, by where that type is.
    pub forms: HashMap<u32, Forms>,
    /// The functions with one branch for each type of a value.
    pub splits: Splits,
    /// What the `__init__` of classes for several bases leaves to others.
    pub inits: HashMap<u32, Rest>,
    /// Code that never runs for its types, and the functions in it.
    pub left_out: Vec<LeftOut>,
    pub gone: HashSet<u32>,
    /// The functions for an `Any` that somebody calls, and what becomes such a call.
    pub helpers: HashSet<u32>,
    pub rewrites: Vec<Rewrite>,
    pub made_operators: Vec<Operator>,
    pub replies: Vec<Reply>,
    /// Those that only hold if this look finds nothing else.
    pub last_replies: Vec<Reply>,
    pub last_rewrites: Vec<Rewrite>,
    /// Places that `object.__setattr__` and the like set, past the methods of the class.
    pub raw: HashSet<ExprId>,
    /// Each `super()` that stands for what its class has as its base.
    pub plain_supers: HashSet<ExprId>,
    /// The reads of `super().name`, and what they mean.
    pub(crate) above: Vec<(ExprId, Above)>,
    /// The classes and names of descriptors that nobody can tell from how they are made.
    pub descriptors: HashSet<(usize, Sym)>,
    /// Calls of what `__getattr__` finds, with the place for that.
    pub found_methods: Vec<(ExprId, ExprId, Span)>,
    /// Uses of a proxy, with the place for the call that gets the object behind it.
    pub proxies: Vec<(ExprId, ExprId)>,
    /// Each `del` whose place is a call now.
    pub as_calls: Vec<StmtId>,
    /// The operators that became such a call, by the names of their methods.
    pub operators: HashMap<ExprId, Sym>,
    /// Names that stand for several variables, and those that were looked at.
    pub lives: Vec<Lives>,
    pub with_lives: HashSet<(Option<u32>, Sym)>,
    /// The attributes that an object can lack.
    pub lacks: Lacks,
    /// The classes whose objects can have attributes with any name.
    pub extras: Extras,
    pub written: Written,
    /// Whether another look will find more.
    pub is_new: bool,
    /// Whether a test asked for a type that an `Any` only has from the next look on. Until then,
    /// what stays an `Any` after the test says nothing.
    pub is_early: bool,
}

/// The lessons that a look can change without a need for another one.
#[derive(Clone, PartialEq)]
pub(crate) struct Learned {
    lambdas: HashMap<u16, Lesson>,
    fields: HashMap<(usize, Sym), Ty>,
    forwards: HashMap<u32, Ty>,
    forms: HashMap<u32, Forms>,
    meant: HashMap<ExprId, Item>,
}

impl Lessons {
    pub fn learned(&self) -> Learned {
        let Lessons { lambdas, fields, forwards, forms, .. } = self;
        let (lambdas, fields) = (lambdas.clone(), fields.clone());
        let meant = self.instances.meant.clone();
        Learned { lambdas, fields, forwards: forwards.clone(), forms: forms.clone(), meant }
    }

    /// Goes back to what was known before another look.
    pub fn start_with(&mut self, learned: Learned, tree: &mut Tree) {
        self.lambdas = learned.lambdas;
        self.fields = learned.fields;
        self.forwards = learned.forwards;
        self.forms = learned.forms;
        self.instances.meant = learned.meant;
        self.instances.write_names(tree);
    }

    /// Whether all calls mean the same as before that look.
    pub fn has_same_calls(&self, before: &Learned) -> bool {
        self.instances.meant == before.meant
    }

    pub fn add(&mut self, class: u16, lesson: Lesson) {
        match self.lambdas.entry(class) {
            Entry::Vacant(place) => _ = place.insert(lesson),
            // `counts: defaultdict[str, list[str]] = defaultdict(list)`: first the call says
            // what it takes, and then the variable says what it returns.
            Entry::Occupied(mut known) if known.get().returns.is_none() && lesson.returns.is_some() => {
                known.get_mut().returns = lesson.returns;
            }
            Entry::Occupied(_) => return,
        }
        self.is_new = true;
    }

    /// Leaves it to its place what the name of a class is, instead of making a function of it.
    pub fn hold_name(&mut self, id: ExprId) {
        if let Some(number) = self.callables.iter().position(|callable| callable.id == id) {
            self.lambdas.remove(&(CALLABLE + number as u16));
            self.is_new |= self.held_names.insert(id);
        }
    }

    /// Leaves what a function returns to the next look.
    pub fn forget(&mut self, ty: Ty) {
        if let Ty::Lambda(class) = ty
            && self.lambdas.get(&class).is_some_and(|lesson| lesson.returns.is_none())
        {
            self.lambdas.remove(&class);
        }
    }

    /// Uses the answers that needed everything else to be known, if it is.
    pub fn finish_replies(&mut self) {
        let last = (std::mem::take(&mut self.last_replies), std::mem::take(&mut self.last_rewrites));
        if !self.is_new && !(last.0.is_empty() && last.1.is_empty()) {
            (self.replies, self.rewrites) = last;
            self.is_new = true;
        }
        let held = std::mem::take(&mut self.last_held);
        if !self.is_new && !held.is_empty() {
            self.only_held.extend(held);
            self.is_new = true;
        }
    }

    /// Makes functions of what this look found out about. Returns whether the program has other
    /// parts than before. What calls mean can change without that.
    pub fn apply(&mut self, tree: &mut Tree) -> bool {
        let has_more = self.instances.apply(tree);
        self.arguments.apply(tree, &mut self.instances);
        for (function, made) in self.converted.drain(..) {
            made.write(tree, function);
        }
        self.unions.apply(tree);
        self.splits.apply(tree);
        self.lives.drain(..).for_each(|lives| tree.rename(&lives));
        self.lacks.apply(tree);
        self.extras.apply(tree);
        self.rewrites.drain(..).for_each(|rewrite| rewrite.apply(tree));
        self.made_operators.drain(..).for_each(|operator| operator.apply(tree));
        self.replies.drain(..).for_each(|reply| reply.apply(tree));
        for id in self.on_first.drain(..) {
            if let Expr::Method { name, args: List { start, len } } = tree[id] {
                tree.exprs[id.index()] = Expr::Method { name, args: List { start: start + 1, len: len - 1 } };
            }
        }
        for id in self.by_method.drain(..) {
            if let Expr::Apply(args) = tree[id] {
                tree.exprs[id.index()] = Expr::Method { name: Sym::CALL, args };
            }
        }
        for (id, found, span) in self.found_methods.drain(..) {
            tree.expr_spans[found.index()] = span;
            if let Expr::Method { args, .. } = tree[id] {
                let mut args = tree.args[args.range()].to_vec();
                args[0].value = found;
                let start = tree.args.len() as u32;
                tree.args.extend(&args);
                tree.exprs[id.index()] = Expr::Apply(List { start, len: args.len() as u32 });
            }
        }
        self.above.drain(..).for_each(|(id, above)| above.apply(tree, id));
        for (id, behind) in self.proxies.drain(..) {
            match &mut tree.exprs[id.index()] {
                Expr::Attribute { object, .. } => *object = behind,
                Expr::Method { args, .. } => tree.args[args.start as usize].value = behind,
                _ => {}
            }
        }
        for at in self.as_calls.drain(..) {
            if let StmtKind::Delete(place) = tree[at].kind {
                tree.stmts[at.0 as usize].kind = StmtKind::Expr(place);
            }
        }
        for at in 0..tree.shared.len() {
            let (value, ty) = (tree.shared[at].value, tree.shared[at].ty);
            if let (true, Some(ty), Expr::List(items)) = (tree.shared[at].is_tuple, ty, tree[value])
                && self.forms.get(&tree.span(tree.unless_none(ty)).lo).is_some_and(|forms| forms.has(Form::Row))
            {
                tree.exprs[value.index()] = Expr::Tuple(items);
            }
        }
        for id in self.groups.drain(..) {
            if let Expr::Item { object, index } = tree[id] {
                let name = tree.symbols.known("group");
                let start = tree.args.len() as u32;
                tree.args.extend([object, index].map(|value| Arg { name: None, value }));
                tree.exprs[id.index()] = Expr::Method { name, args: List { start, len: 2 } };
            }
        }
        for (number, callable) in std::mem::take(&mut self.callables).into_iter().enumerate() {
            if let Some(lesson) = self.lambdas.remove(&(CALLABLE + number as u16))
                && !self.held_names.contains(&callable.id)
            {
                let id = callable.id;
                let params = callable.params.unwrap_or_else(|| tree.plain_params(id, lesson.params.len()));
                let class = tree.wrap(id, callable.left, &params, callable.outer);
                self.lambdas.insert(class as u16, lesson);
            }
        }
        left_out::apply(std::mem::take(&mut self.left_out), &mut self.gone, tree);
        // Everything else is about the bodies that these functions had in this look.
        self.written.apply(tree, &mut self.gone);
        // An `Any` can't hold a function that isn't there any more.
        let of = |class: u16| tree.classes[class as usize].methods.0;
        let is_gone = |ty: &Ty| matches!(*ty, Ty::Class(class) if tree.classes[class as usize].kind == ClassKind::Function && self.gone.contains(&of(class)));
        self.anything.values_mut().for_each(|all| all.retain(|ty| !is_gone(ty)));
        has_more || self.is_new
    }

    /// What can be in the same place takes the same.
    pub fn share(&mut self, links: &[(u16, u16)]) {
        let mut is_done = false;
        while !std::mem::replace(&mut is_done, true) {
            for &(a, b) in links {
                for (from, to) in [(a, b), (b, a)] {
                    if let Some(lesson) = self.lambdas.get(&from).cloned()
                        && !self.lambdas.contains_key(&to)
                    {
                        self.add(to, lesson);
                        is_done = false;
                    }
                }
            }
        }
    }
}

impl Types {
    /// Keeps the numbers of all types, but not the classes, which are added in each round.
    pub(crate) fn again(mut self) -> Types {
        self.recursive.iter_mut().for_each(|known| known.is_read = false);
        self.records.iter_mut().for_each(|known| known.is_read = false);
        let takers = vec![vec![]; self.functions.len()];
        let (classes, links) = (vec![], vec![]);
        self.copied = Default::default();
        Types { classes, prelude: 0, has_exceptions: false, takers, flows: Default::default(), links, ..self }
    }

    /// Whether a type is only open because of a `lambda`.
    pub(crate) fn has_lambda(&self, ty: Ty) -> bool {
        match ty {
            Ty::Lambda(_) => true,
            Ty::Maybe(_) => self.has_lambda(self.sure(ty)),
            Ty::Tuple(number) => self.tuples[number as usize].iter().any(|&part| self.has_lambda(part)),
            Ty::Dict(_) => self.entry(ty).is_some_and(|(_, value)| self.has_lambda(value)),
            _ => self.item(ty).is_some_and(|item| self.has_lambda(item)),
        }
    }
}

impl<'t> Checker<'t, '_> {
    /// The parameters of a `lambda`. Nobody knows those of other things yet.
    pub(crate) fn params_of(&self, class: u16) -> Option<&'t [Param]> {
        let tree = self.tree;
        (class < CALLABLE).then(|| {
            let function = tree.classes[class as usize].methods.0;
            &tree.params(&tree.functions[function as usize])[1..]
        })
    }

    /// Something in the place of a value that isn't one, but can be called.
    pub(crate) fn callable(&mut self, id: ExprId, left: Left) -> Ty {
        if let Expr::Name(name) = self.tree[id]
            && let Use::Class(class) = self.out.scope.get(name)
            && self.tree.classes[class as usize].members > 0
            && self.finder_of(class).is_none()
        {
            let name = self.source.snippet(self.tree.span(id));
            let problem = Diagnostic::unsupported("using an enum as a function here is", self.tree.span(id));
            self.report(problem.help(format!("`lambda value: {name}(value)` does the same")));
            return Ty::Unknown;
        }
        if let (Left::Nothing, Some(print)) = (&left, self.print_as_value(id)) {
            self.lessons.replies.push(print);
            self.lessons.is_new = true;
            return Ty::Unknown;
        }
        let known = self.lessons.callables.iter().position(|callable| callable.id == id);
        let number = known.unwrap_or_else(|| {
            let number = self.lessons.callables.len();
            let (params, types) = self.taken_by(id, left).unzip();
            if let Some(types) = types.filter(|_| !self.lessons.held_names.contains(&id)) {
                self.lessons.add(CALLABLE + number as u16, Lesson { params: types, returns: None });
            }
            self.lessons.callables.push(Callable { id, left, outer: self.current, params });
            number
        });
        self.out.types[id.index()] = Ty::Lambda(CALLABLE + number as u16);
        self.out.types[id.index()]
    }

    /// The class before the dot is only there to find the method.
    pub(crate) fn call_on_first(&mut self, id: ExprId) -> Ty {
        self.lessons.on_first.push(id);
        self.lessons.is_new = true;
        Ty::Unknown
    }

    /// What something takes that the program defines.
    fn taken_by(&self, id: ExprId, left: Left) -> Option<(Vec<Param>, Vec<Option<Ty>>)> {
        let (tree, known) = (self.tree, &self.out.known);
        let (function, skip) = match (left, tree[id], self.out.types[id.index()]) {
            (Left::Nothing, _, Ty::Type(class)) if tree.classes[class as usize].members > 0 => {
                (self.finder_of(class)?, 0)
            }
            (Left::Nothing, _, Ty::Type(class)) => {
                let class = &known.classes[class as usize];
                match (class.init, class.taken) {
                    // The place says which of the functions that make its objects is meant.
                    (Some(init), _) if self.has_private(init) => return None,
                    (Some(init), _) => (init, 1),
                    (None, Some(count)) => {
                        let fields = &class.fields[..count as usize];
                        let is_open = self.clues.is_some();
                        let types = fields.iter().map(|field| field.ty.map(Some).or(is_open.then_some(None)));
                        let types = types.collect::<Option<_>>()?;
                        return Some((fields.iter().map(|field| field.as_param()).collect(), types));
                    }
                    _ => return None,
                }
            }
            (_, Expr::Attribute { object, name }, _) => {
                let (Ty::Class(class) | Ty::Type(class)) = self.out.types[object.index()] else { return None };
                let function = known.classes[class as usize].method(name)?;
                let has_object = tree.functions[function as usize].kind != MethodKind::Static;
                (function, usize::from(has_object && !matches!(left, Left::Class | Left::Type)))
            }
            _ => return None,
        };
        let params = &tree.params(&tree.functions[function as usize])[skip..];
        let types = self.out.signatures[function as usize].params[skip..].iter().zip(params).map(|(&ty, param)| {
            let ty = match param.given {
                Given::Rest => known.item(ty).unwrap_or(Ty::Unknown),
                Given::Others => known.entry(ty).map_or(Ty::Unknown, |entry| entry.1),
                _ => ty,
            };
            // While types are being found, it is enough to know how many there are.
            (ty != Ty::Unknown).then_some(Some(ty)).or(self.clues.is_some().then_some(None))
        });
        Some((params.to_vec(), types.collect::<Option<_>>()?))
    }

    /// The function that finds a member of an enum by its value.
    pub(crate) fn finder_of(&self, class: u16) -> Option<u32> {
        let name = self.tree.classes[class as usize].name.sym;
        let finder = self.tree.finders.iter().find(|of| of.0 == name)?.1;
        self.tree.functions.iter().position(|function| function.name.sym == finder).map(|function| function as u32)
    }

    /// Those that nothing says anything about.
    pub(crate) fn check_callables(&mut self) {
        for number in 0..self.lessons.callables.len() {
            let id = self.lessons.callables[number].id;
            let is_known = self.lessons.lambdas.contains_key(&(CALLABLE + number as u16));
            let span = self.tree.span(id);
            let is_told = self.problems.iter().any(|problem| problem.main.span == span);
            if !is_known && !is_told && matches!(self.out.types[id.index()], Ty::Lambda(_)) {
                let what = format!("using `{}` as a value here is", self.source.snippet(span));
                let problem = Diagnostic::unsupported(&what, span);
                self.report(problem.help("its place has to say what it takes, for example `Callable[[int], str]`"));
            }
        }
    }

    /// Puts a function of the library in the place of `print`, which takes the same, also by name.
    pub(crate) fn print_as_value(&self, id: ExprId) -> Option<Reply> {
        const PRINT: Sym = Sym::of(Builtin::Print);
        let print = match self.tree[id] {
            Expr::Name(PRINT) => self.library_function("_print", Source::FUNCTIONS)?,
            _ => return None,
        };
        Some(Reply::Name(id, self.tree.functions[print as usize].name.sym))
    }

    /// What a call gives to a `lambda`.
    pub(crate) fn learn_from_call(&mut self, class: u16, args: &[Arg]) {
        let tree = self.tree;
        let params = self.params_of(class);
        let last = params.and_then(|all| all.iter().position(|p| p.given == Given::Rest)).unwrap_or(usize::MAX);
        let count = params.map_or(args.len(), <[Param]>::len);
        let (mut lesson, mut position) = (Lesson { params: vec![None; count], returns: None }, 0);
        for arg in args {
            let mut place = position;
            let found = match (arg.name, tree[arg.value]) {
                (Some(name), _) => {
                    let Some(params) = params else { return };
                    let named = params.iter().position(|p| tree.symbols.look_same(p.name.sym, name.sym));
                    let others = || params.iter().position(|p| p.given == Given::Others);
                    place = named.or_else(others).unwrap_or(params.len());
                    let ty = self.value(arg.value);
                    vec![if name.sym == Sym::OTHERS { self.out.known.entry(ty).map_or(ty, |e| e.1) } else { ty }]
                }
                (None, Expr::Spread(items)) => self.spread_parts(arg.value, items).unwrap_or(vec![Ty::Unknown]),
                _ => vec![self.value(arg.value)],
            };
            for ty in found {
                let ty = self.out.known.widened(ty);
                if !self.out.known.is_complete(ty) && self.clues.is_none() {
                    // Another look can know more.
                    return;
                }
                if params.is_none() {
                    lesson.params.resize(lesson.params.len().max(place + 1), None);
                }
                self.add_param(&mut lesson, if arg.name.is_none() { place.min(last) } else { place }, ty);
                place += 1;
            }
            position = place;
        }
        self.lessons.add(class, lesson);
    }

    fn add_param(&mut self, lesson: &mut Lesson, place: usize, ty: Ty) {
        if let Some(param) = lesson.params.get_mut(place) {
            *param = Some(param.map_or(ty, |before| self.out.known.join(before, ty).unwrap_or(before)));
        }
    }

    /// What a `Callable[...]` says about a `lambda` in its place.
    pub(crate) fn lesson_of(&mut self, class: u16, wanted: u16) -> Lesson {
        let signed = self.out.known.functions[wanted as usize].clone();
        self.lesson_with(class, signed.params, Some(signed.returns))
    }

    /// The same for something that takes and returns these types.
    pub(crate) fn lesson_with(&mut self, class: u16, types: Vec<Ty>, returns: Option<Ty>) -> Lesson {
        let Some(params) = self.params_of(class) else {
            return Lesson { params: types.into_iter().map(Some).collect(), returns };
        };
        let by_place = params.iter().take_while(|p| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace)).count();
        let rest = params.iter().position(|p| p.given == Given::Rest).unwrap_or(usize::MAX);
        let mut lesson = Lesson { params: vec![None; params.len()], returns };
        for (index, ty) in types.into_iter().enumerate() {
            let place = if index < by_place { index } else { rest };
            self.add_param(&mut lesson, place, ty);
        }
        lesson
    }

    /// Learns from a place for a type with a `lambda` somewhere in it. Returns whether the rest
    /// of the type is right there.
    pub(crate) fn learn_from_place(&mut self, found: Ty, wanted: Ty) -> bool {
        let known = &mut self.out.known;
        match (found, known.sure(wanted)) {
            _ if found == wanted => true,
            (Ty::Lambda(lambda), function @ Ty::Class(class)) | (function @ Ty::Class(class), Ty::Lambda(lambda))
                if known.is_function(function) =>
            {
                let count = known.callee(class).map_or(0, |callee| callee.params.len());
                self.lessons.add(lambda, Lesson { params: vec![None; count], returns: None });
                true
            }
            (Ty::Maybe(_), Ty::Lambda(_) | Ty::Function(_)) if known.sure(wanted) != wanted => {
                self.learn_from_place(self.out.known.sure(found), wanted)
            }
            (Ty::Lambda(a), Ty::Lambda(b)) => {
                known.links.push((a, b));
                true
            }
            (Ty::Lambda(class), Ty::Function(number)) | (Ty::Function(number), Ty::Lambda(class)) => {
                let lesson = self.lesson_of(class, number);
                self.lessons.add(class, lesson);
                true
            }
            (Ty::Tuple(a), Ty::Tuple(b)) => {
                let (a, b) = (known.tuples[a as usize].clone(), known.tuples[b as usize].clone());
                a.len() == b.len() && a.into_iter().zip(b).all(|(a, b)| self.learn_from_place(a, b))
            }
            (Ty::Dict(_), sure @ Ty::Dict(_)) => match (known.entry(found), known.entry(sure)) {
                (Some(a), Some(b)) => a.0 == b.0 && self.learn_from_place(a.1, b.1),
                _ => false,
            },
            (Ty::List(_), sure @ Ty::List(_)) => match (known.item(found), known.item(sure)) {
                (Some(a), Some(b)) => self.learn_from_place(a, b),
                _ => false,
            },
            _ => false,
        }
    }

    /// Nobody calls it, but it doesn't need anything either.
    pub(crate) fn learn_nothing(&mut self, class: u16) -> bool {
        let Some(params) = self.params_of(class) else { return false };
        let is_open = params.iter().any(|p| p.default.is_none() && !p.takes_many());
        if !is_open {
            self.lessons.add(class, Lesson { params: vec![None; params.len()], returns: None });
        }
        !is_open
    }
}

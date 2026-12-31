//! From a checked syntax tree to the IR, one function at a time.
//!
//! Functions don't wait for each other, so a backend can ask for them in any order and
//! from several threads. Asking for the same function twice gives the same answer.

#![forbid(unsafe_code)]

mod about;
mod attributes;
mod awaited;
mod build;
mod by_class;
mod calls;
mod classes;
mod closures;
mod control;
mod depth;
mod errors;
mod forms;
mod generators;
mod held;
mod hooks;
mod kept;
mod lacks;
mod lists;
mod managers;
mod maps;
mod measured;
mod new;
mod objects;
mod opened;
mod per_class;
mod picked;
mod pickled;
mod refused;
mod shapes;
mod special;
mod spread;
mod stops;
mod text;
mod unclear;
mod unions;
mod values;
mod waiting;
mod zipped;

pub use classes::SHAPE;
use errors::Errors;
use forms::Forms;
pub use hooks::Hooked;
use kept::Step;
use shapes::Objects;
use std::sync::{Arc, Mutex};
use typhon_base::Set;
use typhon_check::{Checked, Locals, Ty, Types, Use};
use typhon_ir::layout::exception;
use typhon_ir::{
    Ends, Function, GENERATOR, HOOK, Hook, LAMBDA, Layout, Shape, Shapes, Signature, Type, first_parts, own_objects,
    split, split_types, vanish, write_out,
};
use typhon_syntax::{Builtin, Expr, ExprId, Like, StmtId, StmtKind, Sym, Tree};

/// A value that is written out in the code.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Constant {
    Int(i64),
    Float(f64),
    Bool(bool),
    /// One of the texts of the tree.
    Text(u32),
}

/// A checked program, with the few facts about it as a whole that lowering needs.
pub struct Program<'c, 'a> {
    pub tree: &'c Tree<'a>,
    pub checked: &'c Checked,
    pub signatures: Vec<Signature>,
    /// The types of the module's variables.
    pub globals: Vec<Type>,
    /// The same as in the code, before values with several parts are taken apart.
    whole: Whole,
    forms: Forms,
    /// The class of each function that makes a value, instead of filling an object.
    makes: Vec<Option<u16>>,
    /// Module variables that are set once, to a number. Reading one is as good as
    /// writing the number.
    constants: Vec<Option<Constant>>,
    /// Module variables that are set once and not in a loop. Nobody ever sees another value.
    fixed: Vec<bool>,
    /// Functions that can end up calling themselves.
    pub recursive: Vec<bool>,
    /// Everything the module can call, directly or not, and the module itself.
    reachable: Vec<u32>,
    /// The same as a set.
    can_run: Set,
    objects: Objects,
    shapes: Shapes,
    /// See [`Function::mixed`].
    mixed: Arc<Set>,
    /// For each method, the shapes that the object can have when it runs.
    selves: Vec<Vec<u16>>,
    /// For each function, whether it is told which class it was called on.
    picks: Vec<bool>,
    /// The functions with code that `timeit` measures.
    measured: Set,
    /// The shapes of files, of objects with a `__del__`, and of everything that can have one.
    opened: Set,
    /// The function that passes on what was printed, if output can go elsewhere.
    pub printed: Option<u32>,
    /// The same without files.
    ending: Arc<Set>,
    last: Arc<Ends>,
    /// Whether any object has a `__del__`, so code of the program can run wherever one goes away.
    pub ends: bool,
    /// What the runtime can ask the program's objects.
    pub hooks: Vec<Hooked>,
    /// The functions that go on with a generator that is an object, and their code.
    steps: Vec<Step>,
    cuts: Vec<Function>,
    errors: Errors,
    limits: Option<depth::Limits>,
    /// Functions that somebody looked at, and that are still wanted, see [`Program::keep`].
    kept: Vec<Mutex<Option<Function>>>,
}

struct Whole {
    signatures: Vec<Signature>,
    globals: Vec<Type>,
    /// What [`first_parts`] says about the variables of the module.
    first: Vec<u32>,
}

impl<'c, 'a> Program<'c, 'a> {
    pub fn new(tree: &'c Tree<'a>, checked: &'c Checked) -> Self {
        let forms = Forms::new(tree, checked);
        let machine = |ty| forms.machine(checked, ty);
        let mut makes = vec![None; tree.functions.len() + 1];
        for (number, class) in checked.known.classes.iter().enumerate() {
            let class_type = machine(Some(Ty::Class(number as u16)));
            if let (Some(init), Type::Value(_)) = (class.init, class_type) {
                makes[init as usize] = Some(number as u16);
            }
        }
        let picks = picked::which_pick(tree, checked);
        let signature = |(function, (s, makes)): (u32, (&typhon_check::Signature, &Option<u16>))| Signature {
            // It gets no object, but gives one back. And most don't need to know their class.
            params: s
                .params
                .iter()
                .skip((makes.is_some() || picked::is_of_class(tree, function) && !picks[function as usize]) as usize)
                .map(|&p| machine(Some(p)))
                .collect(),
            returns: match makes {
                Some(class) => Some(machine(Some(Ty::Class(*class)))),
                None if let Some(kept) = checked.kept_generators.iter().find(|kept| kept.0 == function) => {
                    Some(machine(Some(Ty::Class(kept.1))))
                }
                // Some can return `NotImplemented` too.
                None => (s.returns != Some(Ty::None) && !Types::is_each(s.returns))
                    .then(|| machine(checked.declines.get(&function).copied().or(s.returns))),
            },
        };
        let mut whole: Vec<Signature> = (0..).zip(checked.signatures.iter().zip(&makes)).map(signature).collect();
        whole.push(Signature { params: vec![], returns: None });
        let apart = |types: &[Type]| split_types(types.iter().copied(), &forms.layouts);
        let first = |ty: Type| apart(&[ty])[0];
        let signatures =
            (whole.iter()).map(|s| Signature { params: apart(&s.params), returns: s.returns.map(first) }).collect();
        let mut recursive = vec![false; tree.functions.len() + 1];
        let (mut reachable, mut can_run) = (vec![], Set::default());
        let module = tree.functions.len() as u32;
        let groups = checked.calls.all_groups(module);
        let mut is_reachable = true;
        for group in &groups {
            if is_reachable {
                reachable.extend(group);
                group.iter().for_each(|&function| can_run.insert(function));
                is_reachable = !group.contains(&module);
            }
            for &function in group {
                recursive[function as usize] = group.len() > 1 || checked.calls.calls(function).contains(&function);
            }
        }
        let variables: Vec<Type> = checked.module.iter().map(|v| machine(v.loose.or(v.ty))).collect();
        let globals = apart(&variables);
        let first = first_parts(&variables, &forms.layouts);
        let whole = Whole { signatures: whole, globals: variables, first };
        let objects = Objects::new(tree, checked, &forms, &groups);
        let (constants, selves, hooks, shapes) = (vec![], vec![], vec![], Shapes::default());
        let mut program = Program {
            tree,
            checked,
            signatures,
            globals,
            whole,
            forms,
            makes,
            constants,
            fixed: vec![],
            recursive,
            reachable,
            can_run,
            objects,
            shapes,
            mixed: Arc::default(),
            selves,
            picks,
            measured: Set::default(),
            opened: Set::default(),
            printed: None,
            ending: Arc::default(),
            last: Arc::default(),
            ends: false,
            hooks,
            steps: vec![],
            cuts: vec![],
            errors: Errors::default(),
            limits: None,
            kept: vec![],
        };
        program.constants = program.find_constants();
        program.fixed = program.find_fixed();
        program.measured = program.find_measured();
        let ends = program.with_del().next().is_some();
        program.ends = ends;
        program.errors = program.find_errors();
        program.add_limits();
        program.selves = program.find_selves();
        program.add_hooks();
        program.add_steps();
        program.errors.passes = program.find_passes();
        program.shapes = program.objects.reach(checked, &program.forms.layouts);
        program.ending = Arc::new(program.find_ending());
        program.opened = program.find_opened();
        let library = program.tree.prelude.functions;
        let is_printed = |&function: &u32| function < library && program.name(function) == "_printed";
        program.printed = program.reachable.iter().copied().find(is_printed);
        let mut mixed = Set::default();
        program.shapes.kinds.keys().for_each(|&shape| mixed.insert(shape));
        program.mixed = Arc::new(mixed);
        program.cut_steps();
        program.last = Arc::new(program.find_last());
        program.shapes.ends_with(&program.last.shapes);
        program.kept.resize_with(program.count() as usize, Mutex::default);
        program
    }

    fn add_hooks(&mut self) {
        for hooked in self.find_hooks() {
            let methods = self.methods_of(&hooked);
            let signature = self.signature_of(&hooked);
            self.signatures.push(self.signature_of(&hooked));
            self.whole.signatures.push(signature);
            self.recursive.push(methods.iter().any(|&method| self.recursive[method as usize]));
            self.objects.add_hook(&methods);
            self.makes.push(None);
            self.selves.push(self.first_objects(&hooked));
            self.reach(hooked.function);
            self.hooks.push(hooked);
        }
        if self.ends {
            self.objects.end_anywhere();
        }
    }

    /// The number that stands for the module's own code, after all functions.
    pub fn module(&self) -> u32 {
        self.tree.functions.len() as u32
    }

    /// Whether all objects of a class and those below it are files of the library.
    fn is_file(&self, class: u16) -> bool {
        self.checked.known.family(class).all(|class| u32::from(class) < self.tree.prelude.classes)
    }

    /// Roughly how much code there is, in expressions.
    pub fn size(&self) -> usize {
        self.tree.exprs.len()
    }

    /// How many functions there are with the module, those that only the runtime calls, and those
    /// that go on with a generator.
    pub fn count(&self) -> u32 {
        self.module() + 1 + (self.hooks.len() + self.steps.len()) as u32
    }

    /// The functions that only the runtime calls, and what each of them answers.
    pub fn hook_functions(&self) -> Vec<(Hook, u32)> {
        self.hooks.iter().map(|hooked| (hooked.hook, hooked.function)).collect()
    }

    /// The functions that the runtime can call for a routine that gets values of these types.
    pub fn hooks_of(
        &self,
        routine: typhon_ir::Routine,
        types: impl Iterator<Item = Type> + Clone,
    ) -> impl Iterator<Item = &Hooked> {
        let hooks = self.hooks.iter().filter(move |hooked| routine.hooks().contains(&hooked.hook));
        hooks.filter(move |hooked| hooked.hook == Hook::Signal || types.clone().any(|ty| self.can_reach(hooked, ty)))
    }

    /// The functions that can run, and the module.
    pub fn reachable(&self) -> &[u32] {
        &self.reachable
    }

    /// Whether a function can run.
    pub(crate) fn can_run(&self, function: u32) -> bool {
        self.can_run.has(function)
    }

    /// Notes that a function can run, after all that it calls.
    fn reach(&mut self, function: u32) {
        self.reachable.push(function);
        self.can_run.insert(function);
    }

    /// What tracebacks show for a function. Nobody wrote those of the library or a hook.
    pub(crate) fn shown(&self, function: u32) -> u32 {
        let is_written = match self.tree.functions.get(function as usize) {
            Some(code) => !typhon_base::Source::is_library(code.file as usize) && !code.remarks.is_hidden,
            None => function == self.module(),
        };
        if is_written { function } else { HOOK }
    }

    /// The name of a function, as tracebacks show it.
    pub fn name(&self, function: u32) -> &'a str {
        let function = self.written(function);
        match self.tree.functions.get(function as usize) {
            Some(function) if function.remarks.is_set_up => "setUp",
            Some(function) => self.tree.name(function.name),
            None => match function {
                GENERATOR => "<genexpr>",
                LAMBDA => "<lambda>",
                _ if function == self.module() => "<module>",
                _ => "<hook>",
            },
        }
    }

    /// The name with the class and the functions around it.
    pub fn full_name(&self, function: u32) -> String {
        let function = self.written(function);
        let (name, code) = (self.name(function), self.tree.functions.get(function as usize));
        if let Some(outer) = code.and_then(|code| code.inner).and_then(|inner| inner.outer) {
            return format!("{}.<locals>.{name}", self.full_name(outer));
        }
        match code.and_then(|code| code.class) {
            Some(class) => format!("{}.{name}", self.tree.name_of_class(self.tree.classes[class as usize].name)),
            None => name.into(),
        }
    }

    /// Keeps a function for the next one who asks for it, because making it takes a while.
    pub fn keep(&self, function: u32, made: Function) {
        *self.kept[function as usize].lock().expect("nobody panics with it") = Some(made);
    }

    pub fn function(&self, function: u32, locals: &mut Locals) -> Function {
        let kept = self.kept[function as usize].lock().expect("nobody panics with it").take();
        if let Some(made) = kept {
            return made;
        }
        let mut parts = match self.step_index(function) {
            Some(index) => self.cuts[index].clone(),
            None => split(build::Builder::new(self, locals, function).finish(), self.layouts(), &self.whole.first),
        };
        parts.ends = self.last.clone();
        vanish(&mut parts);
        write_out(&mut parts);
        own_objects(parts, &self.shapes)
    }

    /// The variable of the module that each one in compiled code belongs to. One that holds
    /// several values, such as a tuple, takes several.
    pub fn owners(&self) -> Vec<u32> {
        let count = |ty: &Type| split_types([*ty].into_iter(), self.layouts()).len();
        let all = self.whole.globals.iter().enumerate();
        all.flat_map(|(number, ty)| std::iter::repeat_n(number as u32, count(ty))).collect()
    }

    /// How the objects of the program look, by the number of their shape.
    pub fn layouts(&self) -> &[Layout] {
        &self.forms.layouts
    }

    /// The same for the runtime, which doesn't need to know if there are no objects.
    pub fn packed_layouts(&self) -> Vec<u8> {
        let is_text = |id: ExprId| matches!(self.tree[id], Expr::Str(_));
        // Texts that are only written need no objects.
        let written = |expr: &Expr| match *expr {
            Expr::Call { callee, args } if callee.builtin() == Some(Builtin::Print) => {
                self.tree.args[args.range()].iter().filter(|a| is_text(a.value)).count()
            }
            _ => 0,
        };
        let ignored = |stmt: &StmtKind| match *stmt {
            StmtKind::Expr(id) | StmtKind::Assert { message: Some(id), .. } => is_text(id) as usize,
            _ => 0,
        };
        let plain: usize = self.tree.exprs.iter().map(written).sum::<usize>()
            + self.tree.stmts.iter().map(|s| ignored(&s.kind)).sum::<usize>();
        let texts = self.checked.types.iter().filter(|ty| **ty == Ty::Str).count();
        let has_objects = self.layouts().len() > 1 || texts > plain;
        if !has_objects {
            return vec![];
        }
        let mut all = self.layouts().to_vec();
        if !self.checked.types.iter().any(|ty| matches!(ty, Ty::ClassOf(_))) {
            // Nobody will ever see the names of exceptions that can't happen.
            for class in (0..self.tree.prelude.classes as u16).filter(|&class| !self.is_made(class)) {
                if let Layout::Class { name, fields, .. } = &mut all[self.shape_of_class(class).0 as usize] {
                    *name = String::new();
                    // The first class tells the runtime what more all of them have. A plain value has a
                    // place in other objects, even if there never is one.
                    let is_inside = matches!(self.machine(Some(Ty::Class(class))), Type::Value(_));
                    if !is_inside && (class != Types::EXCEPTION || fields.len() == exception::COUNT) {
                        *fields = vec![];
                    }
                }
            }
        }
        Layout::pack(&all)
    }

    /// The type of an expression, before a member of an enum becomes its value, or an `Any` what
    /// its place wants.
    fn own_type(&self, id: ExprId) -> Ty {
        let plain = self.checked.plain.get(&id).map(|plain| plain.1);
        let own = plain.or_else(|| self.checked.casts.get(&id).map(|cast| cast.found));
        let own = own.or_else(|| self.checked.held.get(&id).copied());
        match own.unwrap_or(self.checked.ty(id)) {
            each @ Ty::Each(_) => self.checked.kept.get(&id).map_or(each, |&class| Ty::Class(class)),
            own => own,
        }
    }

    fn ty(&self, id: ExprId) -> Type {
        self.machine(Some(self.own_type(id)))
    }

    fn machine(&self, ty: Option<Ty>) -> Type {
        self.forms.machine(self.checked, ty)
    }

    /// The classes with a form in JSON, as the runtime reads them.
    fn classes_in_json(&self) -> String {
        let mut all = String::new();
        for (class, code) in self.tree.classes.iter().enumerate() {
            let form = match code.like {
                Like::Tuple => 't',
                Like::Int { .. } | Like::Text { .. } | Like::Float => {
                    match self.checked.known.classes[class].method(Sym::LT) {
                        Some(method) if self.tree.functions[method as usize].remarks.is_hidden => 'e',
                        _ => 'o',
                    }
                }
                Like::Nothing if self.checked.known.classes[class].is_dictionary => 'w',
                Like::Nothing if self.checked.known.based(class as u16).is_some() => {
                    match self.checked.has_own_items(self.tree, class as u16) {
                        true => '?',
                        false => 'b',
                    }
                }
                Like::Nothing | Like::Dict => continue,
            };
            all += &format!(" {}{form}", self.shape_of_class(class as u16).0);
        }
        all
    }

    /// The classes whose objects `pprint` writes in several lines, as the runtime reads them.
    fn classes_in_print(&self) -> String {
        const OTHERS: [&str; 5] = ["Counter", "OrderedDict", "defaultdict", "deque", "frozenset"];
        // These have their items in a dictionary, and so do the classes below them.
        const FORMS: [(&str, char); 2] = [("SimpleNamespace", 's'), ("mappingproxy", 'm')];
        let repr = |class: usize| self.checked.known.classes[class].method(Sym::REPR);
        let form_of = |(class, code): (usize, &typhon_syntax::Class)| {
            let is_library = typhon_base::Source::is_library(code.file as usize);
            let form = FORMS.iter().find(|form| is_library && form.0 == self.tree.name(code.name))?;
            Some((repr(class)?, form.1))
        };
        let forms: Vec<(u32, char)> = self.tree.classes.iter().enumerate().filter_map(form_of).collect();
        let mut all = String::new();
        for (class, code) in self.tree.classes.iter().enumerate() {
            let method = repr(class);
            let form = match code.data {
                _ if let Some(form) = forms.iter().find(|form| method == Some(form.0)) => form.1,
                Some(_) if method.is_none() => 'd',
                // One that leaves out some attributes.
                Some(_) if method.is_some_and(|m| self.tree.functions[m as usize].remarks.is_hidden) => '?',
                None if typhon_base::Source::is_library(code.file as usize)
                    && OTHERS.contains(&self.tree.name(code.name)) =>
                {
                    '?'
                }
                _ => continue,
            };
            all += &format!(" {}{form}", self.shape_of_class(class as u16).0);
        }
        all
    }

    /// The types of the numbers, texts and tuples that objects of a type are. What an object has
    /// inside can be an object like that too.
    fn plain_types(&self, ty: Type) -> Vec<Type> {
        let (mut all, mut found) = (self.types_inside(ty), vec![]);
        let mut next = 0;
        while let Some(&plain) = all.get(next) {
            let inside = self.types_inside(plain);
            if inside.is_empty() {
                found.push(plain);
            }
            for ty in inside {
                if !all.contains(&ty) {
                    all.push(ty);
                }
            }
            next += 1;
        }
        found
    }

    /// The class of the library with an `__eq__` of its own that has a method for its plain value.
    fn own_equality(&self, plain: u32) -> Option<u16> {
        let known = &self.checked.known;
        let class = self.tree.functions[plain as usize].class? as u16;
        let equal = known.classes[class as usize].method(Sym::EQ)?;
        let is_library = typhon_base::Source::is_library(self.tree.classes[class as usize].file as usize);
        let is_object = matches!(self.checked.signatures[plain as usize].returns, Some(Ty::Class(_)));
        let is_same = |class: u16| known.classes[class as usize].method(Sym::EQ) == Some(equal);
        (is_library && !is_object && known.family(class).all(is_same)).then_some(class)
    }

    fn types_inside(&self, ty: Type) -> Vec<Type> {
        let (Type::Ref(shape) | Type::Value(shape)) = ty else { return vec![] };
        let (known, class) = (&self.checked.known, self.class_with(shape));
        let plain =
            |c: u16| Some(self.machine(self.checked.signatures[known.classes[c as usize].plain()? as usize].returns));
        class.into_iter().flat_map(|class| known.family(class)).filter_map(plain).collect()
    }

    /// Whether the `__eq__` of a class has a test for something that isn't an object, or no test.
    fn asks_about_others(&self, class: u16) -> bool {
        self.answer_for_others(class).is_some()
    }

    /// Whether an `__eq__` can get `None` in place of something that isn't an object. Then it does
    /// the same with both.
    fn takes_none_for_others(&self, method: u32) -> bool {
        let takes = self.checked.signatures[method as usize].params.get(1);
        !self.checked.told_from_none.contains(&method) && matches!(takes, Some(Ty::Maybe(_)))
    }

    /// Whether an object of a class can be equal to something that isn't an object, if its `__eq__`
    /// has a say in that. `None` leaves it to what the object stands for.
    fn answer_for_others(&self, class: u16) -> Option<bool> {
        let (known, checked) = (&self.checked.known, self.checked);
        let is_other = |ty: &Ty| !matches!(ty, Ty::Class(_));
        let has_plain = known.classes[class as usize].plain().is_some();
        let method = known.classes[class as usize].method(Sym::EQ)?;
        let can_be = {
            let takes_other = |&method: &u32| {
                let takes = checked.signatures[method as usize].params.get(1);
                takes.is_some_and(|&ty| known.alternatives(ty).iter().any(is_other))
            };
            // A class with a plain value can have one from the library, which only takes that.
            let versions = checked.equalities.get(&method).into_iter().flatten();
            let is_open = checked.unsure.contains(&method);
            is_open || [&method].into_iter().chain(versions).any(takes_other)
        };
        match has_plain {
            true if !self.is_written(method) => None,
            // Its own class is all that it is equal to.
            true if !can_be && !checked.declines.contains_key(&method) => Some(false),
            _ => can_be.then_some(true),
        }
    }

    /// Whether something of this type can be equal to something of another type.
    fn has_equals(&self, ty: Type) -> bool {
        !self.plain_types(ty).is_empty() || self.has_own_equals(ty)
    }

    /// Whether a method belongs to a class of the program, and somebody wrote it there.
    fn is_written(&self, method: u32) -> bool {
        let code = &self.tree.functions[method as usize];
        let is_library = |of: u32| typhon_base::Source::is_library(self.tree.classes[of as usize].file as usize);
        !code.remarks.is_hidden && !code.class.is_some_and(is_library)
    }

    /// Whether an `__eq__` of the program decides that.
    fn has_own_equals(&self, ty: Type) -> bool {
        let (Type::Ref(shape) | Type::Value(shape)) = ty else { return false };
        let class = self.class_with(shape);
        class.is_some_and(|class| self.checked.known.family(class).any(|c| self.asks_about_others(c)))
    }

    /// Whether an `__eq__` of the program can say that an object of this type is equal to `None`.
    fn can_say_none(&self, ty: Type) -> bool {
        let Type::Ref(shape) = ty else { return self.has_own_equals(ty) };
        let checked = self.checked;
        let takes_none = |method: u32| {
            let versions = checked.equalities.get(&method).into_iter().flatten();
            let takes = |&version: &u32| checked.signatures[version as usize].params.get(1);
            [&method].into_iter().chain(versions).any(|version| matches!(takes(version), Some(Ty::Maybe(_))))
        };
        let method = |c: u16| checked.known.classes[c as usize].method(Sym::EQ);
        let class = self.class_with(shape).filter(|_| self.answers_whether_equal(ty));
        self.has_own_equals(ty)
            || class.is_some_and(|class| checked.known.family(class).filter_map(method).any(takes_none))
    }

    /// The shape of the objects of a class.
    fn shape_of_class(&self, class: u16) -> Shape {
        Shape(self.checked.known.shape(Ty::Class(class)).expect("every class has one"))
    }

    /// Whether any object of a class itself will ever exist.
    fn is_made(&self, class: u16) -> bool {
        self.errors.made.has(class.into())
    }

    /// The class that has a shape, if it is one of a class at all.
    fn class_with(&self, shape: Shape) -> Option<u16> {
        shape.0.checked_sub(1).filter(|&class| (class as usize) < self.checked.known.classes.len())
    }

    /// The class that has a shape.
    fn class_of_shape(&self, shape: u16) -> u16 {
        shape - self.shape_of_class(0).0
    }

    /// The module's own statements, without the insides of functions.
    fn module_statements(&self) -> impl Iterator<Item = StmtId> {
        self.own_statements(StmtId(0), StmtId(self.tree.stmts.len() as u32))
    }

    /// The same for any stretch of statements.
    fn own_statements(&self, first: StmtId, end: StmtId) -> impl Iterator<Item = StmtId> {
        let (tree, mut at) = (self.tree, first);
        std::iter::from_fn(move || {
            let here = at;
            (here < end).then(|| {
                let is_apart = matches!(tree[here].kind, StmtKind::Def(_));
                at = if is_apart { tree[here].end } else { StmtId(here.0 + 1) };
                here
            })
        })
    }

    fn find_constants(&self) -> Vec<Option<Constant>> {
        let mut constants = vec![None; self.whole.globals.len()];
        let mut seen = vec![false; self.whole.globals.len()];
        for id in self.module_statements() {
            let Some((target, value)) = self.tree[id].kind.sets() else { continue };
            let Use::Global(number) = self.checked.scope.get(target.sym) else { continue };
            let variable = &self.checked.module[number as usize];
            let is_outer = variable.outer || variable.loose.is_some();
            let first = !std::mem::replace(&mut seen[number as usize], true) && !is_outer;
            constants[number as usize] = value.filter(|_| first).and_then(|v| self.constant(v));
        }
        constants
    }

    fn find_fixed(&self) -> Vec<bool> {
        let (tree, mut looping) = (self.tree, 0);
        let mut sets = vec![0; self.whole.globals.len()];
        for id in self.module_statements() {
            if let StmtKind::For { .. } | StmtKind::While { .. } = tree[id].kind {
                looping = looping.max(tree[id].end.0);
            }
            let Some((target, _)) = tree[id].kind.sets() else { continue };
            let Use::Global(number) = self.checked.scope.get(target.sym) else { continue };
            sets[number as usize] += if id.0 < looping { 2 } else { 1 };
        }
        let variables = self.checked.module.iter().zip(sets);
        variables
            .map(|(variable, sets)| sets == 1 && !variable.outer && !variable.hidden && variable.loose.is_none())
            .collect()
    }

    fn constant(&self, id: ExprId) -> Option<Constant> {
        match self.tree[id] {
            Expr::Float(value) => Some(Constant::Float(value)),
            Expr::Bool(value) => Some(Constant::Bool(value)),
            // One that is a regular expression becomes an object.
            Expr::Str(text) => (!self.checked.patterns.contains_key(&id)).then_some(Constant::Text(text)),
            // `float("inf")` and `float("nan")`
            Expr::Call { callee, args } if callee.builtin() == Some(Builtin::Float) && args.len == 1 => {
                let Expr::Str(text) = self.tree[self.tree.args[args.range()][0].value] else { return None };
                typhon_abi::reading::float(&self.tree.texts[text as usize]).map(Constant::Float)
            }
            _ => self.tree.literal_int(id).map(Constant::Int),
        }
    }
}

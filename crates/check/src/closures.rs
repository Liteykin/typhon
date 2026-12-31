//! Functions as values. Every function that is used as one has a class of its own, whose
//! objects have what it takes along, and whose method it is. So a call of `helper` is as direct
//! as that of any method. Only something of the type `Callable[...]` can be one of several.

use crate::classes::Building;
use crate::flow::{Flow, ModuleCall, not_always_set};
use crate::lessons::Lesson;
use crate::narrow::Guarded;
use crate::walk::Checker;
use crate::{Field, Ty, Types, Use, Variable};
use typhon_base::{Diagnostic, Graph, Set, Span, listed};
use typhon_syntax::{
    Arg, Builtin, ClassKind, Detail, Expr, ExprId, Given, Item, LeftOut, List, Name, Param, Side, StmtId, StmtKind, Sym,
};

/// What a function takes and returns, as far as somebody can tell who only has its object.
#[derive(Clone, Debug)]
pub struct Callee {
    pub function: u32,
    /// Its parameters by place, without the object itself.
    pub(crate) params: Vec<Ty>,
    /// How many of them have no default.
    pub(crate) least: usize,
    /// What `*args` takes.
    pub(crate) rest: Option<Ty>,
    pub returns: Ty,
    /// The function whose parameters it has, which is itself for almost all of them.
    pub(crate) like: Option<Model>,
}

/// `Callable[[A, B], R]`
#[derive(Clone, PartialEq, Debug)]
pub struct Signed {
    pub params: Vec<Ty>,
    pub returns: Ty,
    /// For `Callable[P, R]`, the function that `P` comes from. A call can use the names and the
    /// defaults of its parameters. Then `params` has one type for each of them, whatever it is.
    pub like: Option<Model>,
}

/// The function that a `P` comes from, and what `Concatenate` did to its parameters.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Model {
    pub function: u32,
    /// How many of its first parameters aren't there.
    pub left_out: usize,
    /// How many come before them.
    pub more: usize,
}

/// Calls of something with a type stand for calls of all functions that can be there. Until
/// those are known, the number of the type plus this one takes their place.
const ANY_OF: u32 = 1 << 31;

/// The same for the objects of a class that a call of an `Any` can get to. The number of the
/// class plus this one takes the place of the number of a type.
pub(crate) const UNCLEAR: u32 = 1 << 16;

/// What the checker has to remember while it looks at a function inside of another one.
struct Around {
    current: Option<u32>,
    returned: Option<Ty>,
    variables: Vec<Variable>,
    flow: Flow,
    building: Option<Building>,
    outer: Vec<Sym>,
    at: StmtId,
    place: Point,
    tries: u32,
    calls: Edges,
}

/// Where the walk over the expressions is, and what holds there for a while.
type Point = (usize, Vec<Guarded>);

/// The calls and reads in a `lambda`, until it is its turn in the graphs.
pub(crate) type Edges = [Vec<u32>; 3];

impl Model {
    pub(crate) fn of(function: u32) -> Model {
        Model { function, left_out: 0, more: 0 }
    }

    /// What it is without its first parameters.
    pub(crate) fn without(self, count: usize) -> Model {
        let more = self.more.saturating_sub(count);
        Model { left_out: self.left_out + count - (self.more - more), more, ..self }
    }

    /// What it is with others before its own.
    pub(crate) fn with(self, count: usize) -> Model {
        Model { more: self.more + count, ..self }
    }

    /// Whether the same parameters of the function are at the same places in both.
    fn is_in_line_with(self, other: Model) -> bool {
        self.function == other.function && self.more + other.left_out == other.more + self.left_out
    }

    /// Whether there is one place for each parameter of this function.
    pub fn is_whole(self, function: u32) -> bool {
        self.function == function && self.left_out == self.more
    }
}

impl Callee {
    /// What it takes, as far as it can be given by place.
    pub(crate) fn params(&self) -> Vec<Ty> {
        self.params.clone()
    }

    /// One that takes what another function takes.
    pub(crate) fn passing(function: u32, params: Vec<Ty>, returns: Ty, like: Option<Model>) -> Callee {
        Callee { function, least: params.len(), params, rest: None, returns, like }
    }
}

impl Types {
    pub(crate) fn function_of(&mut self, params: Vec<Ty>, returns: Ty) -> Ty {
        self.function_like(params, returns, None)
    }

    pub(crate) fn function_like(&mut self, params: Vec<Ty>, returns: Ty, like: Option<Model>) -> Ty {
        if params.contains(&Ty::Unknown) || returns == Ty::Unknown {
            return Ty::Unknown;
        }
        let signed = Signed { params, returns, like };
        let known = self.functions.iter().position(|f| *f == signed);
        Ty::Function(known.unwrap_or_else(|| {
            self.functions.push(signed);
            self.takers.push(vec![]);
            self.functions.len() - 1
        }) as u16)
    }

    /// What a value of this type takes and returns, if it is a function.
    pub fn signed(&self, ty: Ty) -> Option<&Signed> {
        if let Ty::Function(number) = ty { Some(&self.functions[number as usize]) } else { None }
    }

    /// The function that all objects of a class stand for.
    pub fn callee(&self, class: u16) -> Option<&Callee> {
        self.classes[class as usize].callee.as_ref()
    }

    pub fn is_function(&self, ty: Ty) -> bool {
        match self.sure(ty) {
            Ty::Function(_) | Ty::Lambda(_) => true,
            Ty::Class(class) => self.classes[class as usize].kind == ClassKind::Function,
            _ => false,
        }
    }

    /// Whether `value(...)` makes sense, apart from `None`.
    pub(crate) fn can_be_called(&self, ty: Ty) -> bool {
        matches!(self.sure(ty), Ty::Function(_) | Ty::Lambda(_) | Ty::ClassOf(_))
            || self.special(ty, Sym::CALL).is_some()
            || self.is_held(ty)
    }

    /// How many arguments a function takes at most.
    pub(crate) fn taken_count(&self, ty: Ty) -> usize {
        match ty {
            Ty::Class(class) => self.callee(class).map_or(0, |callee| callee.params.len()),
            Ty::Function(number) => self.functions[number as usize].params.len(),
            _ => 0,
        }
    }

    /// The type for anything that can be called with so many arguments, like an object of this
    /// class.
    pub(crate) fn as_function(&mut self, ty: Ty, count: usize) -> Option<Ty> {
        let Ty::Class(class) = ty else { return Some(ty) };
        let Callee { mut params, returns, least, .. } = self.callee(class)?.clone();
        if (least..params.len()).contains(&count) {
            params.truncate(count);
            return Some(self.function_of(params, returns));
        }
        let all = self.function_of(params, returns);
        Some(if self.fits(ty, all) { all } else { ty })
    }

    /// The type of something that can also hold other functions like this one.
    pub(crate) fn widened(&mut self, ty: Ty) -> Ty {
        match ty {
            ty if self.together.is_some() => ty,
            Ty::Class(_) if self.is_function(ty) => self.as_function(ty, usize::MAX).unwrap_or(ty),
            Ty::Maybe(_) => {
                let sure = self.widened(self.sure(ty));
                self.maybe(sure)
            }
            ty => ty,
        }
    }

    /// Whether types are being found, and these are functions. They have to be the same then.
    pub(crate) fn can_meet(&self, a: u16, b: u16) -> bool {
        self.together.is_some() && [a, b].iter().all(|&class| self.is_function(Ty::Class(class)))
    }

    /// Whether the objects of a class can be called like this. Notes that they are, because
    /// then they can be behind every value of the type.
    pub(crate) fn function_fits(&self, class: u16, wanted: u16) -> bool {
        let Some(callee) = self.callee(class) else { return false };
        let signed = &self.functions[wanted as usize];
        let count = signed.params.len();
        let fits_first = |count: usize| {
            count <= signed.params.len().min(callee.params.len())
                && (0..count).all(|i| self.fits(signed.params[i], callee.params[i]))
        };
        if let (Some(like), Some(own)) = (signed.like, callee.like)
            && like.is_in_line_with(own)
            && fits_first(like.more.max(own.more))
            && self.fits(callee.returns, signed.returns)
        {
            self.flows.lock().expect("nothing fails in here").insert((Ty::Class(class), wanted));
            return true;
        }
        let fits = !self.is_odd(signed.like)
            && count >= callee.least
            && (count <= callee.params.len() || callee.rest.is_some())
            && signed.params.iter().enumerate().all(|(i, &ty)| {
                callee.params.get(i).copied().or(callee.rest).is_some_and(|param| self.fits(ty, param))
            })
            && self.fits(callee.returns, signed.returns);
        if fits {
            self.flows.lock().expect("nothing fails in here").insert((Ty::Class(class), wanted));
        }
        fits
    }

    /// The same for a value that has such a type already.
    pub(crate) fn functions_fit(&self, found: u16, wanted: u16) -> bool {
        let (from, to) = (&self.functions[found as usize], &self.functions[wanted as usize]);
        let fits = (from.like == to.like || !self.is_odd(from.like) && !self.is_odd(to.like))
            && from.params.len() == to.params.len()
            && to.params.iter().zip(&from.params).all(|(&given, &param)| self.fits(given, param))
            && self.fits(from.returns, to.returns);
        if fits {
            self.flows.lock().expect("nothing fails in here").insert((Ty::Function(found), wanted));
        }
        fits
    }

    /// Finds out which functions can be behind each type.
    fn find_takers(&mut self) {
        if self.together.is_some() {
            // Nothing runs yet, and whoever looks for types still wants to know what went where.
            return;
        }
        let mut flows: Vec<(Ty, u16)> = std::mem::take(&mut self.flows).into_inner().into_iter().flatten().collect();
        flows.sort_unstable_by_key(|flow| match flow.0 {
            Ty::Class(class) => (0, class, flow.1),
            Ty::Function(other) => (1, other, flow.1),
            _ => (2, 0, flow.1),
        });
        let mut known = vec![Set::default(); self.takers.len()];
        loop {
            let mut is_done = true;
            for &(from, to) in &flows {
                let more = match from {
                    Ty::Function(from) => self.takers[from as usize].clone(),
                    // Others can be made from a class with a `__call__`.
                    Ty::Class(class) => self.family(class).collect(),
                    _ => vec![],
                };
                for class in more {
                    if !known[to as usize].has(class.into()) {
                        known[to as usize].insert(class.into());
                        self.takers[to as usize].push(class);
                        is_done = false;
                    }
                }
            }
            if is_done {
                return;
            }
        }
    }
}

impl<'t> Checker<'t, '_> {
    /// The class of a function or of a cell, which nobody has written.
    pub(crate) fn hidden_class(&mut self, index: usize) {
        let tree = self.tree;
        let class = &tree.classes[index];
        if !self.enter_types(Item::Class(index as u32)) {
            return;
        }
        let fields = tree.params[class.fields.range()].iter();
        let fields =
            fields.map(|param| Field { name: param.name, ty: None, declared: None, default: None, lack: None });
        let fields = fields.collect();
        let known = &mut self.out.known.classes[index];
        (known.fields, known.kind) = (fields, class.kind);
        if class.kind == ClassKind::Function {
            known.methods = vec![(Sym::CALL, class.methods.0)];
            // So there is at least one type for them, and their objects have a shape in common.
            self.out.known.function_of(vec![], Ty::None);
            let code = &tree.functions[class.methods.0 as usize];
            if self.clues.is_some() || code.inner.is_none_or(|inner| !inner.is_lambda) {
                self.note_callee(index as u16, class.methods.0);
            }
        }
    }

    /// How many parameters of a function nobody writes as arguments.
    pub(crate) fn hidden_params(&self, function: u32) -> usize {
        self.tree.functions[function as usize].class.is_some() as usize
    }

    pub(crate) fn note_callee(&mut self, class: u16, function: u32) {
        let (tree, skip) = (self.tree, self.hidden_params(function));
        let written = &tree.params(&tree.functions[function as usize])[skip..];
        let signature = &self.out.signatures[function as usize];
        let types = &signature.params[skip..];
        let by_place = written.iter().take_while(|p| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace)).count();
        let rest = written.iter().position(|p| p.given == Given::Rest);
        let rest = rest.map(|index| self.out.known.item(types[index]).unwrap_or(Ty::Unknown));
        let mut params = types[..by_place].to_vec();
        if written.get(by_place).is_some_and(|param| param.given == Given::Parts) {
            params.extend_from_slice(self.out.known.parts(types[by_place]).unwrap_or(&[Ty::Unknown]));
        }
        if written.last().is_some_and(|param| param.given == Given::All) {
            return self.note_passing(class, function, skip);
        }
        // Nobody can give a parameter that needs its name.
        let needs_name = written.iter().any(|p| p.given == Given::ByName && p.default.is_none());
        let least = written.iter().filter(|p| is_needed(p)).count();
        let callee = Callee {
            function,
            least: if needs_name { usize::MAX } else { least + params.len() - by_place },
            params,
            rest,
            returns: signature.returns.unwrap_or(Ty::Unknown),
            like: Some(Model::of(function)),
        };
        self.set_callee(class, callee);
    }

    pub(crate) fn set_callee(&mut self, class: u16, callee: Callee) {
        let params: Vec<String> = callee.params.iter().map(|&ty| self.out.known.name(ty)).collect();
        let text = format!("Callable[[{}], {}]", params.join(", "), self.out.known.name(callee.returns));
        let known = &mut self.out.known.classes[class as usize];
        known.callee = Some(callee);
        if known.kind == ClassKind::Function {
            known.text = text;
        }
    }

    /// A function that takes an `Any` or an `object` can stand where one goes that takes something
    /// else, and one that returns something where the result can be anything. Notes that such
    /// values get there. Returns whether that is news, so that the next look has to decide.
    pub(crate) fn opens_function(&mut self, found: Ty, wanted: Ty) -> bool {
        let known = &self.out.known;
        let Some(callee) = (if let Ty::Class(class) = found { known.callee(class) } else { None }) else {
            return false;
        };
        let mut wanted = known.choices(known.sure(wanted)).into_iter().filter_map(|ty| known.signed(ty));
        let (Some(signed), None) = (wanted.next(), wanted.next()) else { return false };
        let takes = |index: usize| callee.params.get(index).copied().or(callee.rest);
        let mut pairs: Vec<(Ty, Ty)> = vec![(callee.returns, signed.returns)];
        pairs.extend(signed.params.iter().enumerate().filter_map(|(index, &ty)| Some((ty, takes(index)?))));
        let is_open = |&(from, to): &(Ty, Ty)| !known.fits(from, to) && known.anything(to).is_some();
        pairs.retain(is_open);
        let was_new = std::mem::take(&mut self.lessons.is_new);
        for (from, to) in pairs {
            let name = self.out.known.anything(to).expect("the others are gone");
            for ty in self.out.known.alternatives(from) {
                self.learn_anything(name, ty);
            }
        }
        let is_news = self.lessons.is_new;
        self.lessons.is_new |= was_new;
        is_news
    }

    /// The name of a function of the module, as a value.
    pub(crate) fn function_as_value(&mut self, name: Name, function: u32) -> Ty {
        self.need_helper(function);
        let code = &self.tree.functions[function as usize];
        let Some(class) = code.object.filter(|_| !code.yields) else {
            let what = if code.yields { "generator" } else { "function" };
            let what = format!("using the {what} `{}` as a value is", self.tree.name(name));
            self.report(Diagnostic::unsupported(&what, self.tree.name_span(name)));
            return Ty::Unknown;
        };
        self.check_defined(name, function);
        // Whoever has it can call it.
        if self.current.is_some() {
            self.out.calls.call(function);
        }
        self.out.made.insert(class);
        Ty::Class(class as u16)
    }

    /// Makes sure that a function is there when somebody uses its name.
    pub(crate) fn check_defined(&mut self, name: Name, function: u32) {
        if self.is_timed(function) {
            self.defined[function as usize] = self.current.map_or(self.at.0, |outer| self.defined[outer as usize]);
        }
        if self.current.is_none() && self.flow.reachable && self.defined[function as usize] == u32::MAX {
            let title = format!("`{}` is used before it is defined", self.tree.name(name));
            let problem = Diagnostic::new("E0303", title, self.tree.name_span(name), "");
            self.report(problem.also(self.tree.name_span(self.code_of(function).name), "defined here"));
        }
    }

    pub(crate) fn is_generic_function(&self, name: Sym) -> bool {
        let Use::Function(function) = self.locals.resolve(&self.out.scope, name) else { return false };
        self.tree.functions[function as usize].generic.is_some()
    }

    /// Whether a function of the program can take and return what its place wants once an `Any` is
    /// converted. Then `lambda x: name(x)` goes there, which does that.
    pub(crate) fn can_be_converted(&self, name: Sym, found: Ty, wanted: Ty) -> bool {
        let known = &self.out.known;
        let (Use::Function(_), Ty::Class(class), Ty::Function(wanted)) =
            (self.locals.resolve(&self.out.scope, name), found, wanted)
        else {
            return false;
        };
        let Some(callee) = known.callee(class) else { return false };
        let signed = &known.functions[wanted as usize];
        let can_go = |from: Ty, to: Ty| {
            known.anything(from) == Some(Sym::ANY) || known.anything(to).is_some() || known.fits(from, to)
        };
        let param = |index: usize| callee.params.get(index).copied().or(callee.rest);
        signed.like.is_none()
            && signed.params.len() >= callee.least
            && signed.params.iter().enumerate().all(|(i, &ty)| param(i).is_some_and(|param| can_go(ty, param)))
            && can_go(callee.returns, signed.returns)
    }

    /// `def` inside of other code, or a `lambda`, where it is defined.
    pub(crate) fn closure(&mut self, id: ExprId, function: u32, defaults: List) -> Ty {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        // Without a class, something else is wrong, which was already reported.
        let (Some(inner), Some(class)) = (code.inner, code.object) else { return Ty::Unknown };
        // Nobody has a function from code that never runs.
        if self.current.is_some() || self.flow.reachable {
            // Nothing can call it before the function around it. The code of one that was made for
            // some types is far away from where it is defined.
            self.defined[function as usize] = self.current.map_or(self.at.0, |outer| self.defined[outer as usize]);
        }
        if self.current.is_none() {
            for set in tree.named_in(self.start, id.index()) {
                if let Expr::SetName { target, .. } = tree[set]
                    && let Use::Global(variable) = self.out.scope.get(target.sym)
                    && self.flow.has(variable)
                {
                    self.set_before.insert((function, variable));
                }
            }
        }
        self.out.made.insert(class);
        if self.is_timed(function) {
            // The function around it only exists to run this one.
            self.out.calls.call(function);
        }
        if code.yields && !inner.is_alone {
            let what = "a generator with a name that something else around it has is";
            let problem = Diagnostic::unsupported(what, tree.name_span(code.name));
            self.report(problem.help("give it a name of its own"));
        }
        let (place, start) = (self.leave_place(), self.start);
        for value in tree.items[defaults.range()].chunks(2).filter(|value| value[0] != ExprId::PLACEHOLDER) {
            self.skip_to(value[0].index());
            // The defaults are in front of the code of the function, and that is in front of `id`.
            self.start = self.start.min(value[0].index());
            self.expr(value[1]);
        }
        self.start = start;
        self.return_to(place);
        for (index, taken) in inner.taken.range().zip(&tree.taken[inner.taken.range()]) {
            let ty = self.take(taken.name, taken.cell);
            self.note_taken(function, taken.name.sym);
            self.out.taken[index] = ty;
            let field = index - inner.taken.start as usize;
            self.out.known.classes[class as usize].fields[field].ty = ty;
        }
        if inner.is_lambda && self.clues.is_some() {
            return self.untyped_lambda(id, class as u16, function, defaults);
        }
        if inner.is_lambda {
            self.lambdas.push((id, function));
            self.out.types[id.index()] = Ty::Lambda(class as u16);
            if let Some(lesson) = self.lessons.lambdas.get(&(class as u16)).cloned() {
                self.look_into(id, class as u16, &lesson);
            }
            return self.out.types[id.index()];
        }
        self.fit_defaults(function, defaults, inner.taken.len as usize);
        let ty = Ty::Class(class as u16);
        match (inner.is_alone, code.yields) {
            (true, _) => ty,
            (false, true) => Ty::Unknown,
            (false, false) => self.out.known.widened(ty),
        }
    }

    /// Whether the only call of a kept generator expression gives it something else than in the look
    /// before. Then the next look starts with that.
    fn has_other_values(&mut self, class: u16, function: u32, args: &[Arg]) -> bool {
        let code = &self.tree.functions[function as usize];
        if !code.yields || !code.inner.is_some_and(|inner| inner.is_lambda) {
            return false;
        }
        let is_other = args.iter().zip(&self.out.signatures[function as usize].params[1..]).any(|(arg, &param)| {
            let ty = self.out.known.widened(self.out.types[arg.value.index()]);
            self.out.known.is_complete(ty) && ty != param
        });
        if is_other {
            self.lessons.lambdas.remove(&class);
            self.lessons.is_new = true;
        }
        is_other
    }

    /// What a variable is that a function takes along. If it has a cell, that can change.
    fn take(&mut self, name: Name, cell: Option<u32>) -> Option<Ty> {
        let Use::Local(number) = self.locals.resolve(&self.out.scope, name.sym) else { return None };
        let variable = &self.variables[number as usize];
        let (declared, first) = (variable.ty, variable.first);
        if let Some(cell) = cell {
            self.out.made.insert(cell);
            if !self.flow.has(number) || self.caught.has(name.sym.0) {
                self.out.late.insert(cell);
            }
            return Some(Ty::Class(cell as u16));
        }
        if number == 0 && self.building.is_some() {
            self.let_out(self.tree.name_span(name));
        }
        if !self.flow.has(number) {
            self.report(not_always_set(self.tree, name, first));
        }
        Some(self.narrowed_name(name.sym, declared?))
    }

    /// Whether the default of a parameter is something that the function takes along.
    pub(crate) fn is_taken(&self, class: usize, default: ExprId) -> bool {
        let fields = &self.out.known.classes[class].fields;
        matches!(self.tree[default], Expr::Name(sym) if fields.iter().any(|field| field.name.sym == sym))
    }

    /// Checks the defaults that a function takes along against the types of its parameters.
    fn fit_defaults(&mut self, function: u32, defaults: List, before: usize) {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let class = code.object.expect("it is a value") as usize;
        let params = tree.params(code).iter().zip(self.out.signatures[function as usize].params.clone());
        let taken = params.filter(|(param, _)| param.default.is_some_and(|id| self.is_taken(class, id)));
        for (index, (param, ty)) in taken.collect::<Vec<_>>().into_iter().enumerate() {
            let value = tree.items[defaults.range()][2 * index + 1];
            let found = self.value(value);
            self.note_default(param, found, tree.span(value));
            self.same(value, found, ty, || (param.ty, "declared here"));
            self.out.known.classes[class].fields[before + index].ty = Some(ty);
        }
        // What `@wraps` gives it comes last.
        let text = self.out.known.maybe(Ty::Str);
        let given = Detail::ALL.into_iter().zip(code.remarks.renamed).rev().filter(|given| given.1.is_some());
        for ((what, _), field) in given.zip(self.out.known.classes[class].fields.iter_mut().rev()) {
            field.ty = Some(if what == Detail::Doc { text } else { Ty::Str });
        }
    }

    /// The type of a value that has found its place. Before that, the first one stands for all of
    /// several functions, as in `a if test else b`, and a `[1]` doesn't know yet that it is a
    /// `list[Any]`.
    pub(crate) fn in_its_place(&self, value: ExprId, found: Ty) -> Ty {
        let (known, now) = (&self.out.known, self.out.types[value.index()]);
        if known.is_function(found) {
            return now;
        }
        if known.kind(found).is_none() && !known.is_tuple(found) {
            return found;
        }
        // `a if test else []` only has the type of its place, but both sides can say more.
        let Expr::IfElse { then, other, .. } = self.tree[value] else { return now };
        let [one, two] = [then, other].map(|side| self.in_its_place(side, self.out.types[side.index()]));
        if one == two { one } else { now }
    }

    /// Gives a `lambda` the types that its place has for it. Returns whether that works.
    pub(crate) fn adopt_lambda(&mut self, id: ExprId, wanted: Ty) -> bool {
        let Ty::Lambda(class) = self.out.types[id.index()] else { return true };
        let mut functions = self.out.known.choices(self.out.known.sure(wanted));
        // Where an `int | Callable[[int], int]` goes, it is clear what the function takes.
        if functions.len() > 1 {
            functions.retain(|ty| matches!(ty, Ty::Function(_)));
        }
        if let ([Ty::Function(first), others @ ..], Expr::Closure { .. }) = (&functions[..], self.tree[id])
            && !others.is_empty()
        {
            // All of them can want the same, and only return something else.
            let params = &self.out.known.functions[*first as usize].params;
            let is_same = |&ty: &Ty| self.out.known.signed(ty).is_some_and(|signed| signed.params == *params);
            let lesson = Lesson { params: params.iter().copied().map(Some).collect(), returns: None };
            return others.iter().all(is_same) && self.look_into(id, class, &lesson);
        }
        let &[sure] = &functions[..] else { return false };
        let lesson = match (self.out.known.widened(sure), self.tree[id]) {
            (Ty::Function(number), Expr::Closure { .. }) => self.lesson_of(class, number),
            (Ty::Unknown, Expr::Closure { .. }) => Lesson::default(),
            (Ty::Unknown, _) => return true,
            (wide, _) => return self.learn_from_place(Ty::Lambda(class), wide),
        };
        self.look_into(id, class, &lesson)
    }

    /// In an `Any`, a `lambda` takes whatever a call gives it.
    pub(crate) fn adopt_unclear_lambda(&mut self, id: ExprId, whatever: Ty) {
        let (Ty::Lambda(class), Expr::Closure { .. }) = (self.out.types[id.index()], self.tree[id]) else { return };
        if self.lessons.lambdas.contains_key(&class) {
            // Something says already what it takes.
            return;
        }
        let params = self.params_of(class).map_or(0, <[Param]>::len);
        self.look_into(id, class, &Lesson { params: vec![Some(whatever); params], returns: None });
    }

    /// Looks at the code of a `lambda` with these types. Without a type for each of its
    /// parameters, that has to wait.
    fn look_into(&mut self, id: ExprId, class: u16, lesson: &Lesson) -> bool {
        let Expr::Closure { function, defaults } = self.tree[id] else { unreachable!("it is a `lambda`") };
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let mut types = vec![Ty::Class(class)];
        let mut given = defaults.range().skip(1).step_by(2);
        let mut is_known = true;
        for (index, param) in tree.params(code)[1..].iter().enumerate() {
            let default = param.default.map(|value| match self.is_taken(class.into(), value) {
                true => tree.items[given.next().expect("each has a value")],
                false => value,
            });
            let ty = match (lesson.params.get(index).copied().flatten(), default) {
                (Some(ty), _) => ty,
                (None, Some(default)) => match self.out.types[default.index()] {
                    Ty::Unknown => self.constant_in(default),
                    ty => ty,
                },
                // There is nothing in it.
                (None, None) if param.takes_many() => Ty::Int,
                (None, None) => {
                    is_known = false;
                    Ty::Unknown
                }
            };
            let ty = self.out.known.widened(ty);
            types.push(self.out.known.kept_by(param.given, ty));
        }
        if !is_known && lesson.params.is_empty() {
            return false;
        }
        self.out.signatures[function as usize].params = types;
        self.fit_defaults(function, defaults, code.inner.expect("it is inside").taken.len as usize);
        let returns = self.lambda_body(function, lesson.returns);
        self.out.signatures[function as usize].returns = Some(returns);
        self.note_callee(class, function);
        self.out.types[id.index()] = Ty::Class(class);
        is_known
    }

    pub(crate) fn constant_in(&mut self, id: ExprId) -> Ty {
        let place = self.leave_place();
        let ty = self.constant(id);
        self.return_to(place);
        ty
    }

    #[cold]
    fn no_types(&mut self, function: u32) {
        let tree = self.tree;
        let params = &tree.params(&tree.functions[function as usize])[1..];
        let Some(first) = params.iter().find(|p| p.default.is_none()) else { return };
        let title = format!("the type of `{}` isn't clear here", tree.name(first.name));
        let problem = Diagnostic::new("E0204", title, tree.name_span(first.name), "");
        let types = vec!["int"; params.len()].join(", ");
        let help =
            format!("write down what the function takes, for example `name: Callable[[{types}], int] = lambda ...`");
        let problem = problem.help(format!("{help}, or make it a `def`"));
        self.report(problem);
    }

    /// Finds the types in a `lambda`, right where it is written: what surrounds it says what
    /// they are. Returns the type of its value.
    pub(crate) fn lambda_body(&mut self, function: u32, wanted: Option<Ty>) -> Ty {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        let is_module = self.current.is_none();
        let around = self.leave(function);
        let mut shadows = vec![];
        self.enter_params(function, |checker, sym, number| {
            shadows.push(checker.locals.shadow(sym, number));
        });
        let (first, last) = if code.yields { code.body } else { self.statements_of(function) };
        for id in (first.0..last.0).map(StmtId).filter(|_| code.yields) {
            // Something around it can have the same names.
            if let StmtKind::For { target, .. } | StmtKind::Assign { target, .. } = tree[id].kind
                && !shadows.iter().any(|shadow| shadow.is_for(target.sym))
            {
                shadows.push(self.locals.shadow(target.sym, self.variables.len() as u32));
                self.variables.push(Variable::new(target));
            }
        }
        for id in tree.block(first, last).filter(|_| !code.yields) {
            if let StmtKind::Assign { target, .. } = tree[id].kind {
                self.variable(target);
            }
        }
        let given = if code.yields {
            code.params.len as usize + code.inner.expect("it is inside").taken.len as usize
        } else {
            self.variables.len()
        };
        self.flow.start(self.variables.len(), false);
        (0..given as u32).for_each(|number| self.flow.set(number, code.body.0));
        self.mark_cells(function);
        self.note_given_match(function);
        self.skip_to(code.exprs.0 as usize);
        self.block(first, last);
        let mut returns = self.returned.unwrap_or(Ty::Unknown);
        if !code.yields {
            self.skip_to(tree.first_expression(last));
            let StmtKind::Return(Some(value)) = tree[last].kind else { unreachable!("it has a value") };
            self.expr(value);
            returns = self.value(value);
            if let Some(wanted) = wanted.filter(|&wanted| wanted != returns) {
                returns = if self.fit(value, wanted, None) { wanted } else { Ty::Unknown };
            } else if !self.out.known.is_complete(returns) && returns != Ty::None {
                returns = self.settle(value);
            }
        }
        self.check_types();
        self.note_cells(function);
        self.out.functions[function as usize] = std::mem::take(&mut self.variables);
        shadows.into_iter().rev().for_each(|shadow| self.locals.restore(shadow));
        let edges = self.come_back(around, is_module);
        self.edges.insert(function, edges);
        returns
    }

    /// Where a function that is a value starts, and its `return`. Only those of `operator` do more
    /// than that. `iadd(a, b)` has one for what `+=` changes, and another one for everything else.
    fn statements_of(&mut self, function: u32) -> (StmtId, StmtId) {
        let tree = self.tree;
        let (first, end) = tree.functions[function as usize].body;
        let returns = |id: &StmtId| matches!(tree[*id].kind, StmtKind::Return(_));
        let mut returns = tree.block(first, end).filter(returns);
        let last = returns.next().expect("it has a value");
        let Some(other) = returns.next() else { return (first, last) };
        let StmtKind::Update { op, .. } = tree[StmtId(last.0 - 1)].kind else {
            unreachable!("only a change has another way")
        };
        let known = &self.out.known;
        let stays = match self.variables[1].ty.map(|ty| known.sure(ty)) {
            Some(ty @ Ty::Class(_)) => known.special(ty, Sym::binary(op, Side::Both)).is_none(),
            Some(ty) => ty.is_number() || matches!(ty, Ty::Bool | Ty::Str | Ty::Tuple(_)),
            None => false,
        };
        let (kept, left_out) = if stays { ((other, other), (first, other)) } else { ((first, last), (other, end)) };
        if self.clues.is_none() && !matches!(self.variables[1].ty, None | Some(Ty::Unknown)) {
            self.leave_out(LeftOut::Stmts(left_out.0, left_out.1));
        }
        kept
    }

    /// Adds the parameters of a function and what it takes along.
    pub(crate) fn enter_params(&mut self, function: u32, mut enter: impl FnMut(&mut Self, Sym, u32)) {
        let tree = self.tree;
        let code = &tree.functions[function as usize];
        for (index, param) in tree.params(code).iter().enumerate() {
            let ty = self.out.signatures[function as usize].params[index];
            self.enter_variable(param.name, Some(ty), None, &mut enter);
            self.variables.last_mut().expect("it was just added").written = param.ty;
        }
        let Some(inner) = code.inner else { return };
        for (index, taken) in inner.taken.range().zip(&tree.taken[inner.taken.range()]) {
            let ty = match taken.cell {
                Some(cell) => self.out.known.classes[cell as usize].fields[0].ty,
                None => self.out.taken[index],
            };
            // Without a type, the function around this one never gets here.
            self.enter_variable(taken.name, Some(ty.unwrap_or(Ty::Unknown)), taken.cell, &mut enter);
        }
    }

    fn enter_variable(
        &mut self,
        name: Name,
        ty: Option<Ty>,
        cell: Option<u32>,
        enter: &mut impl FnMut(&mut Self, Sym, u32),
    ) {
        let number = self.variables.len() as u32;
        self.variables.push(Variable { ty, declared: true, cell, outer: cell.is_some(), ..Variable::new(name) });
        enter(self, name.sym, number);
    }

    /// The variables of the current function that others share with it.
    pub(crate) fn mark_cells(&mut self, function: u32) {
        let tree = self.tree;
        for cell in &tree.taken[tree.functions[function as usize].cells.range()] {
            if let Some(number) = self.locals.get(cell.name.sym) {
                let variable = &mut self.variables[number as usize];
                (variable.cell, variable.outer) = (cell.cell, true);
            }
        }
        self.note_cells(function);
    }

    /// Tells the functions inside of this one what is in the variables that they share.
    pub(crate) fn note_cells(&mut self, function: u32) {
        let tree = self.tree;
        for cell in &tree.taken[tree.functions[function as usize].cells.range()] {
            if let (Some(class), Some(number)) = (cell.cell, self.locals.get(cell.name.sym)) {
                let ty = self.variables[number as usize].ty;
                self.out.known.classes[class as usize].fields[0].ty = ty;
            }
        }
    }

    fn leave_place(&mut self) -> Point {
        (self.next, std::mem::take(&mut self.guards))
    }

    fn return_to(&mut self, (next, guards): Point) {
        self.skip_to(next + 1);
        (self.next, self.guards) = (next, guards);
    }

    fn leave(&mut self, function: u32) -> Around {
        if let Some(current) = self.current {
            // What the variables around it hold is known as far as this point.
            self.note_cells(current);
        }
        let place = self.leave_place();
        let around = Around {
            current: self.current.replace(function),
            returned: self.returned.take(),
            variables: std::mem::take(&mut self.variables),
            flow: std::mem::take(&mut self.flow),
            building: self.building.take(),
            outer: std::mem::take(&mut self.outer),
            at: std::mem::replace(&mut self.at, self.tree.functions[function as usize].body.0),
            place,
            tries: std::mem::take(&mut self.tries),
            calls: [&mut self.out.calls, &mut self.out.tried, &mut self.out.reads].map(Graph::take_open),
        };
        if around.current.is_none() {
            // The variables of the module are still being found.
            self.out.module = around.variables.clone();
            self.seen_reads.resize(self.out.module.len(), 0);
        }
        around
    }

    fn come_back(&mut self, around: Around, is_module: bool) -> Edges {
        self.current = around.current;
        self.returned = around.returned;
        self.variables = around.variables;
        self.flow = around.flow;
        self.building = around.building;
        self.outer = around.outer;
        self.at = around.at;
        self.tries = around.tries;
        self.return_to(around.place);
        if is_module {
            for (variable, seen) in self.variables.iter_mut().zip(std::mem::take(&mut self.out.module)) {
                (variable.shared, variable.outer) = (seen.shared, seen.outer);
            }
        }
        let mut edges = Edges::default();
        let graphs = [&mut self.out.calls, &mut self.out.tried, &mut self.out.reads];
        for ((graph, mine), old) in graphs.into_iter().zip(&mut edges).zip(around.calls) {
            *mine = graph.take_open();
            old.into_iter().for_each(|callee| graph.call(callee));
        }
        edges
    }

    /// Reports the `lambda`s that nobody gave a type.
    pub(crate) fn check_lambdas(&mut self) {
        for class in self.out.known.classes.iter_mut().zip(0..).filter(|(_, n)| self.out.late.has(*n)).map(|c| c.0) {
            let is_set = Field { ty: Some(Ty::Bool), ..class.fields[0].clone() };
            class.fields.push(is_set);
        }
        self.lessons.share(&std::mem::take(&mut self.out.known.links));
        // What another look finds out may be what they return.
        let is_done = !self.needs_another_look();
        for (id, function) in std::mem::take(&mut self.lambdas).into_iter().filter(|_| is_done) {
            let Ty::Lambda(class) = self.out.types[id.index()] else { continue };
            if !self.lessons.lambdas.contains_key(&class) && !self.learn_nothing(class) {
                self.no_types(function);
            }
        }
        self.check_callables();
    }

    /// A call of something that a variable, an attribute or any other expression gives.
    /// `what` is where that stands.
    pub(crate) fn call_value(&mut self, id: ExprId, ty: Ty, args: &[Arg], what: Span) -> Ty {
        self.out.called.insert(id, ty);
        let ty = if self.clues.is_some() { self.out.known.sure(ty) } else { ty };
        let title = match ty {
            _ if self.out.known.is_any(ty) || self.out.known.is_held(ty) => {
                return self.call_unclear(id, ty, args, what);
            }
            Ty::Unknown => String::new(),
            Ty::Lambda(class) => {
                self.learn_from_call(class, args);
                return Ty::Unknown;
            }
            Ty::Function(number) => {
                let returns = self.call_function(id, number, args);
                if let Ty::Each(_) = returns {
                    let what = "calling a function that gives an iterator, without knowing which it is,";
                    let problem = Diagnostic::unsupported(&format!("{what} is"), self.tree.span(id));
                    self.report(problem.help("let it return a list"));
                }
                return returns;
            }
            Ty::ClassOf(class) => return self.construct_any(id, class, args),
            Ty::Union(_) if let Some(classes) = self.out.known.classes_of(ty) => {
                let made: Vec<Ty> = classes.into_iter().map(|class| self.construct_any(id, class, args)).collect();
                return self.union_of(&made);
            }
            Ty::Union(_) if self.out.known.alternatives(ty).into_iter().all(|ty| self.out.known.can_be_called(ty)) => {
                return self.call_unclear(id, ty, args, what);
            }
            Ty::Class(_)
                if let Some((_, function)) = self.out.known.special(ty, Sym::CALL)
                    && self.tree.functions[function as usize].generic.is_some() =>
            {
                return self.call_generic(id, args, what);
            }
            Ty::Class(_) if let Some((class, function)) = self.out.known.special(ty, Sym::CALL) => {
                if self.has_other_values(class, function, args) {
                    return Ty::Unknown;
                }
                self.note_calls(id, class, Sym::CALL, function);
                self.needs_one_generator(id, class, Sym::CALL);
                let is_function = self.out.known.callee(class).is_some();
                self.note_value_call(class, args, self.tree.span(id));
                let skip = if is_function { self.hidden_params(function) } else { 1 };
                self.arguments(id, function, args, skip);
                return self.out.signatures[function as usize].returns.unwrap_or(Ty::Unknown);
            }
            Ty::Maybe(_) | Ty::None => format!("`{}` might be `None` here", self.source.snippet(what)),
            _ => format!("{} can't be called", self.a(ty)),
        };
        let known = &self.out.known;
        let mut others = known.alternatives(ty);
        let count = others.len();
        others.retain(|&ty| !known.is_built_in(ty, Builtin::Callable));
        if (1..count).contains(&others.len()) {
            let names: Vec<String> = others.iter().map(|&ty| known.a(ty)).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            let text = self.source.snippet(what);
            let title = format!("`{text}` might be {} here", listed(&names, "or"));
            let problem = Diagnostic::new("E0206", title, what, "");
            self.report(problem.help(format!("find out first, for example with `if callable({text}):`")));
            return Ty::Unknown;
        }
        args.iter().for_each(|arg| _ = self.out.types[arg.value.index()] == Ty::Unknown || self.value(arg.value) == ty);
        if let Ty::Maybe(_) | Ty::None = ty {
            self.report(Diagnostic::new("E0206", title, what, ""));
        } else if ty != Ty::Unknown {
            self.report(Diagnostic::new("E0205", title, what, ""));
        }
        Ty::Unknown
    }

    /// A call of an object whose `__call__` has type parameters.
    fn call_generic(&mut self, id: ExprId, args: &[Arg], what: Span) -> Ty {
        args.iter().for_each(|arg| _ = self.value(arg.value));
        if let Expr::Apply(_) = self.tree[id] {
            self.lessons.by_method.push(id);
            self.lessons.is_new = true;
        } else {
            let text = self.source.snippet(what);
            let problem = "calling an object by its name whose `__call__` has type parameters is";
            let problem = Diagnostic::unsupported(problem, self.tree.span(id));
            self.report(problem.help(format!("`{text}.__call__(...)` does the same")));
        }
        Ty::Unknown
    }

    /// A call of a `Callable[...]`.
    fn call_function(&mut self, id: ExprId, number: u16, args: &[Arg]) -> Ty {
        let Signed { params, returns, like } = self.out.known.functions[number as usize].clone();
        self.note_any(id, number.into());
        if let Some(like) = like
            && !self.tree.passes_all(args)
        {
            self.arguments_like(id, like, &params, args);
            return returns;
        }
        self.arguments_by_place(id, &params, args);
        returns
    }

    /// The arguments for a function that nobody knows more about than these types.
    pub(crate) fn arguments_by_place(&mut self, id: ExprId, params: &[Ty], args: &[Arg]) {
        let tree = self.tree;
        let mut types: Vec<(ExprId, Option<Ty>)> = vec![];
        for arg in args {
            if let Some(name) = arg.name {
                let title = format!("nobody knows here if the function has a parameter named `{}`", tree.name(name));
                let problem = Diagnostic::new("E0205", title, tree.name_span(name), "");
                self.report(problem.help("a `Callable[...]` only takes its arguments by their place"));
                self.value(arg.value);
                return;
            }
            match tree[arg.value] {
                Expr::Spread(items) => {
                    let Some(parts) = self.spread_parts(arg.value, items) else { return };
                    types.extend(parts.into_iter().map(|ty| (arg.value, Some(ty))));
                }
                _ => types.push((arg.value, None)),
            }
        }
        if types.len() != params.len() {
            args.iter().filter(|a| !matches!(tree[a.value], Expr::Spread(_))).for_each(|a| _ = self.value(a.value));
            let count = match params.len() {
                0 => "no arguments".into(),
                1 => "1 argument".into(),
                count => format!("{count} arguments"),
            };
            let title = format!("this function takes {count}, not {}", types.len());
            self.report(Diagnostic::new("E0205", title, tree.span(id), ""));
            return;
        }
        for ((value, part), &wanted) in types.into_iter().zip(params) {
            match part {
                Some(part) if !self.out.known.fits(part, wanted) => {
                    let title = format!("the function takes {} here", self.a(wanted));
                    let label = format!("this gives {}", self.a(part));
                    self.report(Diagnostic::new("E0201", title, tree.span(value), label));
                }
                Some(_) => {}
                None => {
                    let found = self.value(value);
                    self.same(value, found, wanted, || (None, ""));
                }
            }
        }
    }

    pub(crate) fn note_any(&mut self, id: ExprId, number: u32) {
        let callee = ANY_OF + number;
        if self.current.is_none() {
            if self.flow.reachable {
                let is_tried = self.tries > 0;
                self.module_calls.push(ModuleCall { callee, at: self.at, expr: id, is_tried, by_value: false });
            }
            return;
        }
        self.out.calls.call(callee);
        if self.tries > 0 {
            self.out.tried.call(callee);
        }
    }

    /// Puts all functions that can be behind a type in the place of calls that go to any.
    pub(crate) fn resolve_functions(&mut self) {
        if self.out.known.functions.is_empty() && self.unclear.is_empty() {
            return;
        }
        self.find_taken_out();
        self.out.known.find_takers();
        let known = &self.out.known;
        let functions = |class: &u16| known.callee(*class).map(|callee| callee.function);
        let takers: Vec<Vec<u32>> = known.takers.iter().map(|t| t.iter().filter_map(functions).collect()).collect();
        let unclear = std::mem::take(&mut self.unclear);
        let all = |callee: u32| {
            let number = callee.checked_sub(ANY_OF)?;
            Some(match number.checked_sub(UNCLEAR) {
                Some(class) => &unclear[&(class as u16)][..],
                None => &takers[number as usize],
            })
        };
        for caller in 0..self.tree.functions.len() as u32 {
            let calls = self.out.calls.calls(caller);
            let by_value: Vec<u32> = calls.iter().filter_map(|&callee| all(callee)).flatten().copied().collect();
            let indirect = by_value.into_iter().filter(|callee| !calls.contains(callee));
            self.by_value.extend(indirect.map(|callee| (caller, callee)));
        }
        self.out.calls.expand(all);
        self.out.tried.expand(all);
        let calls = std::mem::take(&mut self.module_calls).into_iter();
        self.module_calls = calls
            .flat_map(|call| match all(call.callee) {
                Some(all) => all.iter().map(|&callee| ModuleCall { callee, by_value: true, ..call }).collect(),
                None => vec![call],
            })
            .collect();
    }

    /// The last statement that can have run when the module comes to this one, because of a loop.
    pub(crate) fn last_before(&self, at: StmtId, tops: &mut Vec<StmtId>) -> u32 {
        if tops.is_empty() {
            tops.extend(self.tree.block(StmtId(0), StmtId(self.tree.stmts.len() as u32)));
        }
        let around = tops[tops.partition_point(|&top| top <= at) - 1];
        at.0.max(self.tree[around].end.0 - 1)
    }
}

fn is_needed(param: &Param) -> bool {
    param.default.is_none() && matches!(param.given, Given::ByPlaceOrName | Given::ByPlace)
}

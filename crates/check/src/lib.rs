//! Types, and what is set where. If a program passes, it compiles.
//!
//! Every signature is annotated, so each function is checked alone. One walk over the
//! code finds both the types and the variables that might not be set yet.

#![forbid(unsafe_code)]

mod about;
mod above;
mod anything;
mod arguments;
mod asked;
mod attributes;
mod based;
mod by_class;
mod by_name;
mod bytes;
mod calls;
mod casts;
mod changes;
mod classes;
mod closures;
mod clues;
mod converted;
mod copied;
mod copies;
mod descriptors;
mod dynamic;
mod errors;
mod explain;
mod extras;
mod flags;
mod flow;
mod formats;
mod forms;
mod generators;
mod generics;
mod groups;
mod guards;
mod held;
mod hooks;
mod infer;
mod inside;
mod instead;
mod json;
mod kept;
mod lacks;
mod later;
mod left_out;
mod lessons;
mod limits;
mod listed;
mod literals;
mod managers;
mod maps;
mod meetings;
mod members;
mod mixins;
mod narrow;
mod near;
mod nesting;
mod new;
mod objects;
mod once;
mod order;
mod own_dict;
mod passed;
mod paths;
mod patterns;
mod per_class;
mod picked;
mod pickled;
mod protocols;
mod records;
mod scope;
mod several;
mod slots;
mod special;
mod spelled;
mod split;
mod spread;
mod stops;
mod strangers;
mod subclass;
mod text;
mod types;
mod unclear;
mod unions;
mod versions;
mod viewed;
mod views;
mod waiting;
mod walk;
mod weak;
mod wider;
mod written;
mod zeros;

pub use about::Origin;
pub use by_class::ByClass;
pub use closures::{Callee, Model, Signed};
pub use clues::{Answer, Call, Found, FoundTuple, Mixing, TypedPart, Varied, What, types};
pub use dynamic::{About, Cast, Helper};
pub use flow::not_always_set;
pub use formats::{Amount, Format};
pub use generators::{Iteration, Start};
pub use guards::Guard;
pub use held::HeldClass;
pub use inside::Asked;
pub use limits::Depth;
pub use managers::Managed;
pub use maps::{DictMethod, SetMethod};
pub use near::{AllNear, Near};
pub use scope::{Locals, Scope, Use, Variable};
pub use special::{Place, Special};
pub use strangers::Stranger;
pub use text::{Gives, Takes, TextMethod};
pub use types::{Class, Field, Kind, ListMethod, Member, Ty, Types};
pub use unclear::{Supply, supplies};
pub use viewed::Viewed;
pub use waiting::{Waiting, Waits};
pub use wider::too_narrow;

use std::collections::{HashMap, HashSet};
use typhon_base::{Diagnostic, Graph, Set, Source, Span};
use typhon_syntax::{Expr, ExprId, Name, Sym, Tree};
use walk::Outcome;

#[derive(Default)]
pub struct Signature {
    pub params: Vec<Ty>,
    pub returns: Option<Ty>,
    /// The function whose parameters `*args: P.args, **kwargs: P.kwargs` stand for.
    pub like: Option<Model>,
}

/// What makes something plain of an object.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plain {
    /// This function.
    By(u32),
    /// The one that each class has for that.
    ByClass,
    /// The special method with this name.
    Asked(Sym),
    /// This function, which doesn't take the object.
    Instead(u32),
}

/// Everything later stages need to know about a program that passed.
pub struct Checked {
    /// The type of each expression.
    pub types: Vec<Ty>,
    /// The classes, and what lists contain.
    pub known: Types,
    pub signatures: Vec<Signature>,
    /// What each name means outside of functions.
    pub scope: Scope,
    /// The place of code that nobody wrote, see [`typhon_base::Source::nowhere`].
    pub nowhere: Span,
    pub module: Vec<Variable>,
    /// The variables of each function. The parameters come first.
    pub functions: Vec<Vec<Variable>>,
    /// Which function calls which. The module's own code comes after the functions.
    pub calls: Graph,
    /// The same for the calls inside of a `try`, where an exception doesn't end the program.
    pub tried: Graph,
    /// Which module variables each function reads.
    pub reads: Graph,
    /// The variable of each comprehension, by its [`typhon_syntax::Expr::Each`].
    pub each: HashMap<ExprId, u32>,
    /// The places in an `__init__` that certainly get their first value there.
    pub first_sets: HashSet<ExprId>,
    /// The functions that set attributes for a class with `__setattr__`, by the place.
    pub sets: HashMap<ExprId, u32>,
    /// The functions that give the old value for `object.name op= value`, if the class has a say.
    pub gets: HashMap<ExprId, u32>,
    /// The functions that note in which order an object gets its attributes, by the place that is set.
    pub notes: HashMap<ExprId, u32>,
    /// The classes that the program makes objects of.
    pub made: Set,
    /// Whether something handles a `RecursionError`, so that the program has to count its calls.
    pub counts_calls: bool,
    /// How deep the program is where it sets the limit for that.
    pub depth: Depth,
    /// The `__new__` methods that always give back a new object of the class that they get.
    pub gives_new: HashSet<u32>,
    /// Calls that can find an object of a class whose `__init__` doesn't take the arguments.
    pub no_init: HashSet<(ExprId, u16)>,
    /// The `__init__` that a call runs for a class, where that depends on the arguments.
    pub inits: HashMap<(ExprId, u16), u32>,
    /// What gives a new object the list or the like that its class has as its base, before its own
    /// `__init__` runs. It can get the first argument for that.
    pub starts: HashMap<(ExprId, u16), (u32, bool)>,
    /// Each `super().__init__(...)` that only gets to see the group of exceptions.
    pub sees_group: Set,
    /// What each group of exceptions was made of, for `_form` in the library.
    pub forms: HashMap<ExprId, i64>,
    /// For a class and a generic method above it, the version of that which its objects have.
    pub alike: HashMap<(u16, u32), u32>,
    /// The classes whose `__del__` looks at no attribute, so it can run if `__init__` failed.
    pub ends_early: Set,
    /// The types whose objects the program asks for their `id`.
    pub told_apart: Vec<Ty>,
    /// Operators that call a method.
    pub specials: HashMap<Place, Special>,
    /// The functions that can return `NotImplemented`, and the type of what they return or
    /// `None` for that.
    pub declines: HashMap<u32, Ty>,
    /// Each `__eq__` that has to be asked about something that isn't an object, because nothing
    /// says before that it answers no.
    pub unsure: HashSet<u32>,
    /// What each `__eq__` does with something that it has no version for.
    pub strangers: HashMap<u32, Stranger>,
    /// The other versions of each `__eq__` that somebody asks without knowing about what.
    pub equalities: HashMap<u32, Vec<u32>>,
    /// The types of `f.__doc__` and the others by what stands before the dot, and what that is if
    /// it doesn't have to be a value.
    pub details: HashMap<ExprId, (Option<Origin>, Ty)>,
    /// The calls of functions with `TypeIs` or `TypeGuard` whose answers have to be right.
    pub guards: HashMap<ExprId, Guard>,
    /// The classes that stand where something takes anything, by their types.
    pub held: HashMap<ExprId, Ty>,
    /// The functions that call the class behind an `Any`, by the calls of that.
    pub makes: HashMap<ExprId, u32>,
    /// What an example uses as if it couldn't be `None`.
    pub presumed: HashSet<ExprId>,
    /// Where a variable is needed that not every path sets, and where that happens first.
    pub unset: HashMap<u32, (Name, u32)>,
    /// Where `object.method` stands in a call, if the object could be missing.
    pub members: HashMap<ExprId, Span>,
    /// The keys that every `TypedDict` of their type has.
    pub sure_keys: HashSet<ExprId>,
    /// The keys that can be missing and look different by the time somebody looks at the
    /// `KeyError`.
    pub open_keys: HashSet<ExprId>,
    /// The variables of `name: ClassVar[...]` in a class that leaves it to the ones below.
    pub never_set: HashSet<u32>,
    pub near: AllNear,
    pub per_class: per_class::PerClass,
    /// Calls of `get` that something needs a value from, as in `max(counts, key=counts.get)`.
    pub wanted: HashSet<ExprId>,
    /// Where a test has told the type of a value, for one of the types that belong to a `Literal`
    /// and for an item of a union, and the type of its place. Compiled code makes sure of that.
    pub of_a_kind: HashMap<ExprId, Ty>,
    /// Whether there is a `next(object, default)`.
    pub has_default: bool,
    /// The hidden variables for what manages a `with`, if that is a generator.
    pub managers: HashMap<Sym, Managed>,
    /// Expressions that a loop goes over by asking an object for one item after the other.
    pub iterators: HashMap<ExprId, Iteration>,
    /// Calls of generators that make an object, and the class of that.
    pub kept: HashMap<ExprId, u16>,
    /// The same for all that such a call can reach.
    pub kept_generators: Vec<(u32, u16)>,
    /// The generators and coroutines whose code can let a `StopIteration` out.
    pub stops: Set,
    /// What the runtime asks objects inside of lists and other values.
    pub asked: Vec<Asked>,
    /// Arguments that are paths where a text is wanted, so that `__fspath__` gives it.
    pub as_texts: HashSet<ExprId>,
    /// Arguments that are buffers where this type with bytes in it is wanted, and the function
    /// that makes some of the view that `__buffer__` gives.
    pub as_bytes: HashMap<ExprId, (Ty, u32)>,
    /// Arguments that become a list right where they are passed, and the type of that list.
    pub as_lists: HashMap<ExprId, Ty>,
    /// What `a, b = value` takes apart by going over it, and the type of a list of its items.
    pub apart: HashMap<ExprId, Ty>,
    /// Arguments that a generator goes over while a loop goes over it.
    pub sources: HashSet<ExprId>,
    /// Sums of floats that can be `0.0` where Python has the int 0, because nobody can tell.
    pub any_zero: HashSet<ExprId>,
    /// Functions of the library with type parameters that nobody uses. Nothing is known there.
    pub unused: Set,
    /// The types of what functions take along, where they were made. See [`Tree::taken`].
    pub taken: Vec<Option<Ty>>,
    /// The cells that can still be empty when a function gets them. A second attribute says so.
    pub late: Set,
    /// The tests of `if` that always hold, because of the types and the tests before them.
    pub certain: HashSet<ExprId>,
    /// The tests that ask for all that is left of the values that a `Literal` type names.
    pub asks_for_rest: HashSet<ExprId>,
    /// Variables that are always `None` in a function with `@overload`, where they are read.
    pub nothings: HashSet<ExprId>,
    /// The tests of `if` that never hold for the types that a function was made for.
    pub never: HashSet<ExprId>,
    /// Members of an enum that are only a number or a text here, which their types say already, and
    /// objects that say which number they are. With each comes the type before that.
    pub plain: HashMap<ExprId, (Plain, Ty)>,
    /// Values that somebody takes for another type than they have.
    pub casts: HashMap<ExprId, Cast>,
    /// Classes whose objects in an `Any` are taken for the text or the tuple that they are.
    pub taken_plain: HashSet<u16>,
    /// What a function of the library does, because the types aren't known before.
    pub helpers: HashMap<Place, Helper>,
    /// How a program with `memoryview` treats its views.
    pub viewed: Option<Viewed>,
    /// The classes with objects of which Python only shows the address.
    pub addresses: HashSet<u16>,
    /// Names of attributes and methods that each class has for itself.
    pub by_class: HashMap<ExprId, ByClass>,
    /// What `join` goes over, if these are members that stand for what such a function gives.
    pub plain_items: HashMap<ExprId, u32>,
    /// The classes that `isinstance` asks for too, by what it asks for: those that Python has below
    /// a class of the library, and here only have one of its objects inside.
    pub asked_too: HashMap<ExprId, Vec<Ty>>,
    /// Calls of a class that a value is, and classes that don't take these arguments.
    pub unmade: HashSet<(ExprId, u16)>,
    /// Which type of a union the variable has that `name op= value` changes, by the value.
    pub updated: HashMap<ExprId, Ty>,
    /// Calls that only an exception gets out of.
    pub endless: HashSet<ExprId>,
    /// The type of what is called, for each call of a value.
    pub called: HashMap<ExprId, Ty>,
    /// The regular expressions that are written out.
    pub patterns: HashMap<ExprId, patterns::Written>,
    /// Which version of a function of the library a call means.
    versions: HashMap<ExprId, Sym>,
    /// The methods of built-in types that are functions of the library.
    outside: HashMap<ExprId, bytes::Outside>,
    /// The same for `object[index]`, by the index.
    item_versions: HashMap<(ExprId, Sym), Sym>,
}

impl Checked {
    /// Whether `object[index]` is a part of the object and not an item: the index is `1:3` or a
    /// `slice`.
    pub fn is_slice(&self, tree: &Tree, index: ExprId) -> bool {
        let is_value = |ty: Ty| matches!(ty, Ty::Class(class) if self.known.slice == Some(class));
        matches!(tree[index], Expr::Slice(_)) || is_value(self.ty(index))
    }

    pub fn ty(&self, id: ExprId) -> Ty {
        self.types[id.index()]
    }

    /// The classes whose objects are taken for the number, the text or the tuple that they are,
    /// because what an `Any` was found to be has to become one of the wanted types.
    pub fn stand_ins(&self, found: Ty, wanted: Ty) -> Vec<u16> {
        if found == wanted {
            return vec![];
        }
        let (found, wanted) = (self.known.alternatives(found), self.known.alternatives(wanted));
        let same: HashSet<Ty> = wanted.iter().copied().collect();
        let family = |ty: Ty| match ty {
            Ty::Class(class) => self.known.family(class).collect(),
            _ => vec![],
        };
        let is_one = |&class: &u16| {
            let plain = self.known.classes[class as usize].plain();
            let plain = plain.and_then(|plain| self.signatures[plain as usize].returns);
            plain.is_some_and(|plain| wanted.iter().any(|&ty| self.known.fits(plain, ty)))
        };
        let mut all: Vec<u16> = found.into_iter().filter(|ty| !same.contains(ty)).flat_map(family).collect();
        all.sort_unstable();
        all.dedup();
        all.retain(is_one);
        all
    }
}

pub fn check(source: &Source, tree: &mut Tree) -> Result<Checked, Vec<Diagnostic>> {
    let (mut known, mut lessons): (Types, lessons::Lessons) = Default::default();
    let (checked, mut problems, instances) = loop {
        let mut checker = walk::Checker::new(source, tree);
        checker.has_hooks |= !lessons.extras.is_empty();
        (checker.out.known, checker.lessons) = (known, lessons);
        let Outcome { checked, problems, lessons: mut learned, keeps, .. } = checker.run();
        if checked.known.is_too_large() {
            let start = source.range(Source::MAIN).start as u32;
            let problem = Diagnostic::unsupported("a program with more than 65,000 types is", Span::new(start, start));
            return Err(vec![problem.help("give the parts of it types in common, or make several programs of it")]);
        }
        // The statements change now.
        tree.set_once.take();
        if !learned.is_new {
            keeps.into_iter().for_each(|part| source.keep(part));
            learned.instances.apply(tree);
            break (checked, problems, learned.instances);
        }
        learned.apply(tree);
        (known, lessons) = (checked.known.again(), learned);
    };
    if problems.is_empty() {
        // The one that was made for the types of a call has its name already.
        for (id, &version) in checked.versions.iter().filter(|(id, _)| !instances.meant.contains_key(id)) {
            let expr = &mut tree.exprs[id.index()];
            *expr = match *expr {
                Expr::Call { callee, args } if callee.builtin().is_some() => Expr::Method { name: version, args },
                Expr::Call { args, .. } => Expr::Call { callee: version, args },
                Expr::Method { args, .. } => Expr::Method { name: version, args },
                other => other,
            }
        }
        for (id, &bytes::Outside { function, is_static }) in &checked.outside {
            let expr = &mut tree.exprs[id.index()];
            let (Expr::Method { mut args, .. } | Expr::Call { mut args, .. }) = *expr else { continue };
            (args.start, args.len) = (args.start + is_static as u32, args.len - is_static as u32);
            *expr = Expr::Call { callee: function, args };
        }
        return Ok(checked);
    }
    problems.sort_by_key(|p| p.main.span.lo);
    Err(problems)
}

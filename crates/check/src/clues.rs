//! Types for Python that has none.
//!
//! The checker finds them itself. A parameter, a result, an attribute or a variable without a
//! type is a place in the text that collects *facts*: the types of all values that get there.
//! The checker goes over the program in rounds, each with what the one before found, until
//! nothing changes. A function that nobody calls has no facts. What its code does with a value
//! gives *hints* then, and the likeliest type is a guess.

mod answer;
mod docs;
mod functions;
mod hints;
mod mixes;
mod names;
mod notes;
mod opens;
mod own;
mod rounds;
mod uses;
mod varied;

use crate::changes::Calls;
use crate::lessons::Lessons;
use crate::walk::{Checker, Outcome};
use crate::{Kind, Ty, Types, Use, Variable};
use functions::slot_for;
use hints::Origin;
pub(crate) use mixes::Mixes;
pub use mixes::Mixing;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use typhon_base::{Diagnostic, QuickMap as HashMap, QuickSet as HashSet, Source, Span};
use typhon_syntax::{Builtin, Expr, ExprId, Function, Given, MethodKind, Name, Param, StmtKind, Sym, Tree, Untyped};
use uses::Uses;
pub use varied::{Call, Varied};

/// A type that belongs into the text.
pub struct Found {
    pub what: What,
    /// The name that gets the type.
    pub name: Span,
    /// Where the type goes, and whether a default follows it.
    pub at: Span,
    /// Whether that is the place of a type that says too little, such as `list`.
    pub is_there: bool,
    pub ty: String,
    /// The classes in the type: the name of each, and the file that it is in.
    pub classes: Vec<(String, usize)>,
    /// Whether it only is the likeliest of several.
    pub is_guess: bool,
    /// The whole line, if the type needs one of its own.
    pub line: Option<String>,
    /// The first place that says so. For a guess that only goes by the name, that is the name.
    pub because: Option<Span>,
    /// For a union: what it is made of, each with the first place that says so.
    pub sides: Vec<(String, Span)>,
}

/// A class that `namedtuple` made, with a type for each of its parts.
pub struct FoundTuple {
    pub of: Untyped,
    /// Where its name is.
    pub class: Span,
    pub parts: Vec<TypedPart>,
}

pub struct TypedPart {
    pub found: Found,
    pub default: Option<Span>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Parameter,
    Result,
    Attribute,
    Variable,
}

impl What {
    fn verb(self) -> &'static str {
        match self {
            What::Parameter => "gets",
            What::Result => "returns",
            What::Attribute | What::Variable => "is",
        }
    }

    fn way_out(self) -> &'static str {
        match self {
            What::Parameter => "pass the same kind of value everywhere, or make a function for each",
            What::Result => "return the same kind of value everywhere",
            What::Attribute | What::Variable => "give each of them a name of its own",
        }
    }
}

/// The place of a name, which stands for everything that this name is.
type Slot = u32;

/// Marks variables that the parser made up. Their place is that of something else.
const MADE_UP: Slot = 1 << 31;
/// Marks what has no name in the text, such as the result of a `lambda`. The rest is its symbol.
const NAMELESS: Slot = 1 << 30;

#[derive(Clone, Default)]
struct Evidence {
    /// The types that were seen, each with the first place.
    seen: Vec<(Ty, Span)>,
    /// Whether there was a value that nobody knows the type of.
    is_open: bool,
    /// What all values can do, if they are several kinds of things with items.
    view: View,
}

/// What a function may expect of a parameter that gets lists, tuples, sets and so on. The
/// later ones promise less.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
enum View {
    #[default]
    Sequence,
    Collection,
    Iterable,
}

impl View {
    fn name(self) -> &'static str {
        match self {
            View::Sequence => "Sequence",
            View::Collection => "Collection",
            View::Iterable => "Iterable",
        }
    }
}

impl Evidence {
    /// The type for everything that was seen, if there is one.
    fn all(&self, types: &mut Types) -> Option<Ty> {
        self.seen.iter().try_fold(Ty::Unknown, |all, &(ty, _)| Some(types.blend(all, ty)?.0))
    }

    fn add(&mut self, ty: Ty, at: Span) {
        if matches!(ty, Ty::Unknown | Ty::Mixed) {
            self.is_open = true;
        } else if self.seen.iter().all(|&(seen, _)| seen != ty) {
            self.seen.push((ty, at));
        }
    }
}

/// What each type parameter stands for.
pub(crate) type TypesGiven = Vec<(Sym, Ty)>;

/// The type of something in generic code.
struct Generic {
    ty: Ty,
    /// That with the names of type parameters, if it always is the same then.
    text: Option<String>,
    /// Whether there is only one call, so an `int` can be a `T` or always an `int`.
    is_guess: bool,
    /// Whether its first value says it already.
    is_plain: bool,
}

#[derive(Default)]
pub struct Clues {
    /// What the rounds before found.
    known: HashMap<Slot, Ty>,
    guesses: HashMap<Slot, (Ty, Span)>,
    /// The parameters that a function uses as if they were never `None`. If one can be, the
    /// call is wrong and not the function.
    needed: HashSet<Slot>,
    /// What would have to contain itself.
    endless: HashSet<Slot>,
    /// The parameters and results of methods that replace others have to be the same.
    links: HashMap<Slot, Slot>,
    /// Those with a type in the text already. The ones that are linked to them have to take it.
    written: HashMap<Slot, (Ty, Span)>,
    /// The parameters. They can take several kinds of things with items.
    params: HashSet<Slot>,
    /// Those of `*args` and `**options`, whose types are those of one argument.
    many: HashMap<Slot, Given>,
    /// What this round finds.
    facts: BTreeMap<Slot, Evidence>,
    hints: BTreeMap<Slot, Evidence>,
    /// Hints that only count if there is no other.
    weak: BTreeMap<Slot, Evidence>,
    /// The attributes whose types the checker finds by itself.
    plain: HashMap<Slot, Ty>,
    /// The parameters of functions that somebody calls.
    called: HashSet<Slot>,
    /// The parameters that only have a type because of where their function was passed to. That
    /// place can't take its own type from them.
    passed: HashSet<Slot>,
    /// The defaults of parameters. They only prove something along with calls.
    defaults: HashMap<Slot, (Ty, Span)>,
    /// What can have a wider type than its values, because of what it is compared with. That
    /// holds for all rounds, or the reason for it would be gone in the next one.
    widened: BTreeMap<Slot, Evidence>,
    /// What is tested for being in something without a type.
    looked_for: HashSet<(Slot, Sym)>,
    /// What docstrings and comments say, once somebody has asked.
    docs: Option<BTreeMap<Slot, Evidence>>,
    /// Where values come from, if nobody knows their type.
    origins: Vec<Origin>,
    /// What was seen in generic code, by the types that it was looked at with.
    given: HashMap<Slot, Vec<(TypesGiven, Evidence)>>,
    /// What type parameters stand for in the function that is being called, if there is one.
    callee: Option<TypesGiven>,
    /// What was known after the last round for each of these.
    known_sets: HashMap<Slot, Vec<(TypesGiven, Ty)>>,
    /// Where generic code is in the text, in its order. These don't overlap.
    generics: Vec<Span>,
    /// The types in generic code, by the root.
    generic: HashMap<Slot, Generic>,
    /// Every call of something with a name, and where that name is defined.
    sites: Vec<(ExprId, Slot)>,
    /// The types of all expressions in the last round.
    values: Vec<Ty>,
    /// The slots with facts or a default, by what stands for them. Only for the answer.
    same: HashMap<Slot, Vec<Slot>>,
    /// Whether something without a name has parts that no single type fits.
    clashes: bool,
    /// Whether an `int | float` or the like becomes a text.
    pub(crate) shows_numbers: bool,
    /// The lists and the like that have numbers of different types in them, and what has one of
    /// those. The check needs to be told that this is meant.
    number_mixes: Vec<Span>,
    /// The lists and the like that have values of several types in them: each value, and what
    /// has it.
    mixed_values: Vec<Vec<(Ty, Span)>>,
    mixed_in: HashMap<Slot, usize>,
    meant: HashSet<Slot>,
    /// What `isinstance` asks about.
    asked: HashSet<Slot>,
    /// The methods whose result is `Self`, once somebody has asked.
    own: Option<HashSet<u32>>,
    /// The functions that only make a default.
    makers: HashSet<Slot>,
    /// The functions that can be in the same place, two by two.
    pairs: BTreeSet<(u16, u16)>,
    /// The methods that one call can mean because the object has one of several classes.
    methods: BTreeSet<(u32, u32)>,
    /// What functions inside of others take along, by the variable that it is there.
    taken: HashMap<(u32, Sym), Slot>,
    /// The names of all functions. As a variable, such a name stands for something else than for
    /// what the function returns.
    names: HashSet<u32>,
    /// The variables that have the default of an attribute.
    shared: HashSet<Sym>,
    /// With how many arguments functions are called by whoever only has their object.
    counts: BTreeMap<u16, Vec<(usize, Span)>>,
    /// What a function does with a parameter that it only looks at.
    uses: HashMap<Slot, Uses>,
    /// The parameters that get an object with an `__iter__`, and that a function only goes over.
    loops: HashSet<Slot>,
    /// The variables that first get a value from a `for`.
    passing: HashSet<Slot>,
    /// Where an `__eq__` uses its parameter before a test has shown which class that has.
    untested: HashSet<ExprId>,
    /// The parameters of those that work with any object.
    objects: HashSet<Slot>,
    /// The types in the text that say too little, by what has them.
    vague: HashMap<Slot, Span>,
    /// What has a function in it that a `@cache` or a `partial` was put around, and the parameters
    /// that it still takes.
    wrapped: HashMap<Slot, Vec<Param>>,
    /// Objects like `defaultdict(list)`, which don't say what is in them.
    opens: opens::Opens,
    types: Types,
    lessons: Lessons,
    /// How often the lessons gave the program other parts.
    version: usize,
    /// Who calls whom in the program as it is, once somebody has asked.
    pub(crate) calls: OnceCell<Rc<Calls>>,
}

/// Enough for calls that pass a value on through this many functions.
const MOST_ROUNDS: usize = 100;
/// After these, types only get wider, so that they can't change back and forth.
const FREE_ROUNDS: usize = 12;
/// How many types can be inside of each other.
const MOST_NESTING: usize = 8;
/// How many parts a type can have. If each level has some unions of the one below, they soon are
/// millions.
const MOST_PARTS: usize = 1000;

/// What there is to say about a program without types.
pub struct Answer {
    /// All types that are missing, in the order of the text.
    pub found: Vec<Found>,
    /// The classes from calls of `namedtuple` that can have a line for each part.
    pub tuples: Vec<FoundTuple>,
    /// The places where no type fits, or nothing says which.
    pub problems: Vec<Diagnostic>,
    /// The functions whose result only is a problem because one of their parameters is.
    pub implied: Vec<Span>,
    pub calls: Vec<Call>,
    /// The name and the type of each attribute, also of those that don't need one in the text.
    pub attributes: Vec<(Span, String)>,
    /// What a loop over an object of a class gives, by the name of the class.
    pub in_loops: std::collections::HashMap<String, String>,
    /// What a type parameter might help.
    pub varied: Vec<Varied>,
    /// The types that meet at one place although none fits all of them.
    pub mixed: Vec<Vec<String>>,
    /// Whether that also happens where nothing has a name, such as inside of a list.
    pub clashes: bool,
    /// Whether something gets numbers of different types.
    pub has_met_numbers: bool,
    /// Whether the program shows an `int | float` or the like as a text, which tells what it is.
    pub shows_numbers: bool,
    /// The least of the wider ways to mix types that could give another answer.
    pub other: Mixing,
}

/// Finds the types that are missing. Some of what no single type fits can become a union.
pub fn types(source: &Source, tree: &mut Tree, mixing: Mixing) -> Answer {
    let vague = without_vague(tree);
    let makers = tree.functions.iter().filter(|function| is_maker(source, function));
    let makers = makers.map(|function| slot_for(source, tree, function.name)).collect();
    let names = tree.functions.iter().map(|function| function.name.at).collect();
    let generics = apart(tree.generics.iter().map(|generic| tree.span_of(generic)).collect());
    let mut clues = Box::new(Clues { vague, makers, names, generics, ..Clues::default() });
    let mut last = None;
    'guesses: for _ in 0..MOST_ROUNDS {
        let mut starts = vec![];
        let mut round = 0;
        loop {
            let mut start = clues.start();
            if round == 0 && last.as_ref() == Some(&start) {
                // The last round started with the same, and guesses only count after a round.
                clues.leave_out(1);
                if !clues.learn(false) {
                    break;
                }
                starts.push(start);
                round += 1;
                continue;
            }
            if round < FREE_ROUNDS
                && let Some(later) = rounds::after_circles(&starts, &start)
            {
                start = later;
                clues.start_with(start.clone(), tree);
                clues.leave_out(FREE_ROUNDS - round);
                round = FREE_ROUNDS;
            }
            let params = tree.params.iter().filter(|param| !tree.is_untyped(param.name));
            clues.params = params.map(|param| slot_for(source, tree, param.name)).collect();
            let many = tree.params.iter().filter(|param| param.takes_many());
            clues.many = many.map(|param| (slot_for(source, tree, param.name), param.given)).collect();
            let mut is_new;
            clues.start_mixing(tree, mixing);
            (clues, is_new) = Checker::new(source, tree).find(clues);
            clues.apply_lessons(&start, tree);
            starts.push(start);
            is_new |= clues.lessons.is_new;
            if !clues.learn(round >= FREE_ROUNDS) && !is_new {
                break;
            }
            if round >= MOST_ROUNDS {
                break 'guesses;
            }
            round += 1;
        }
        last = starts.pop();
        if !clues.guess(source, tree) {
            break;
        }
    }
    let slots: BTreeSet<Slot> =
        clues.facts.keys().chain(clues.defaults.keys()).chain(clues.guesses.keys()).copied().collect();
    for slot in slots {
        clues.same.entry(clues.root(slot)).or_default().push(slot);
    }
    let mut checker = Checker::new(source, tree);
    checker.out.known = std::mem::take(&mut clues.types);
    clues.generic = checker.generic_types(&clues);
    checker.found(&clues)
}

/// Takes away the types that say too little, such as `list` or `Any`.
fn without_vague(tree: &mut Tree) -> HashMap<Slot, Span> {
    const VAGUE: &[Sym] =
        &[Sym::of(Builtin::List), Sym::of(Builtin::Dict), Sym::of(Builtin::Set), Sym::of(Builtin::Tuple), Sym::ANY];
    let mut all = HashMap::default();
    let mut params = std::mem::take(&mut tree.params);
    let mut functions = std::mem::take(&mut tree.functions);
    let mut stmts = std::mem::take(&mut tree.stmts);
    let mut is_vague = |name: Name, ty: ExprId| {
        let is_vague = match tree[ty] {
            Expr::Name(ty) => VAGUE.contains(&ty),
            // `list[Any]`
            Expr::Item { index, .. } => match tree[index] {
                Expr::Tuple(parts) => {
                    tree.items[parts.range()].iter().any(|&p| matches!(tree[p], Expr::Name(Sym::ANY)))
                }
                part => matches!(part, Expr::Name(Sym::ANY)),
            },
            _ => false,
        };
        is_vague && all.insert(name.at, tree.span(ty)).is_none()
    };
    for param in &mut params {
        param.ty = param.ty.filter(|&ty| !is_vague(param.name, ty));
    }
    for function in &mut functions[tree.prelude.functions as usize..] {
        function.returns = function.returns.filter(|&ty| !is_vague(function.name, ty));
    }
    for stmt in &mut stmts {
        match stmt.kind {
            StmtKind::Declare { target, ty, value: Some(value) } if is_vague(target, ty) => {
                stmt.kind = StmtKind::Assign { target, value };
            }
            StmtKind::PutTyped { place, ty, value: Some(value) } => {
                if let Expr::Attribute { name, .. } = tree[place]
                    && is_vague(Name { sym: name, at: tree.span(place).hi - tree.symbols.name(name).len() as u32 }, ty)
                {
                    stmt.kind = StmtKind::Put { place, value };
                }
            }
            _ => {}
        }
    }
    (tree.params, tree.functions, tree.stmts) = (params, functions, stmts);
    all
}

impl Types {
    /// The type for values of both types, and whether it takes both as they are. An `int` has
    /// to be turned into a `float` first.
    fn blend(&mut self, a: Ty, b: Ty) -> Option<(Ty, bool)> {
        let sure = |ty| (ty, true);
        Some(match (a, b) {
            _ if a == b => sure(a),
            (Ty::Unknown, ty) | (ty, Ty::Unknown) => sure(ty),
            (Ty::None, ty) | (ty, Ty::None) => sure(self.maybe(ty)),
            (Ty::Maybe(_), _) | (_, Ty::Maybe(_)) => {
                let (both, fits) = self.blend(self.sure(a), self.sure(b))?;
                (self.maybe(both), fits)
            }
            (a, b) if a.is_number() && b.is_number() => (self.both_numbers(a, b), false),
            (Ty::Empty(kind), all) | (all, Ty::Empty(kind)) if self.kind(all) == Some(kind) => sure(all),
            // An object that is a generator is one of many things to go over.
            (Ty::Class(class), other) | (other, Ty::Class(class)) if self.gives_items.contains_key(&class) => {
                let (item, found) = (self.gives_items[&class], self.item(other)?);
                let (both, fits) = self.blend(item, found)?;
                if both == item && matches!(other, Ty::Each(_)) {
                    return Some((Ty::Class(class), fits));
                }
                (self.each_of(both), fits)
            }
            (Ty::Each(_), _) | (_, Ty::Each(_)) => {
                let (both, fits) = self.blend(self.item(a)?, self.item(b)?)?;
                (self.each_of(both), fits)
            }
            (Ty::List(_), Ty::List(_)) if self.kind(a) == self.kind(b) => {
                let (both, fits) = self.blend(self.item(a)?, self.item(b)?)?;
                (self.sequence_of(both, self.kind(a)?), fits)
            }
            (Ty::Set(_), Ty::Set(_)) => {
                let (both, fits) = self.blend(self.item(a)?, self.item(b)?)?;
                (self.set_of(both), fits)
            }
            (Ty::Dict(_), Ty::Dict(_)) => {
                let (a, b) = (self.entry(a)?, self.entry(b)?);
                let (key, value) = (self.blend(a.0, b.0)?, self.blend(a.1, b.1)?);
                (self.dict_of(key.0, value.0), key.1 && value.1)
            }
            (Ty::Tuple(_), Ty::Tuple(_)) if self.parts(a)?.len() == self.parts(b)?.len() => {
                let (a, b) = (self.parts(a)?.to_vec(), self.parts(b)?.to_vec());
                let both: Option<Vec<_>> = a.into_iter().zip(b).map(|(a, b)| self.blend(a, b)).collect();
                let both = both?;
                (self.tuple_of(both.iter().map(|part| part.0).collect()), both.iter().all(|part| part.1))
            }
            _ => sure(self.join(a, b).or_else(|| self.mix(a, b))?),
        })
    }

    /// What `whole += more` says about `whole`. A tuple that grows can have any length.
    fn added(&mut self, whole: Ty, more: Ty) -> Option<Ty> {
        if self.is_tuple(whole) && self.is_tuple(more) {
            let item = |of: &Types, ty| of.item(ty).or_else(|| of.same_parts(ty)).unwrap_or(Ty::Unknown);
            let (all, _) = self.blend(item(self, whole), item(self, more))?;
            return Some(self.row_of(all));
        }
        (self.kind(whole).is_some() && self.kind(whole) == self.kind(more)).then_some(more)
    }

    /// The type for a parameter that gets values of both types, and that `isinstance` may be
    /// asked about. Whoever does that wants to know all types.
    fn blend_given(&mut self, a: Ty, b: Ty, is_asked: bool, is_loop: bool) -> Option<Ty> {
        // Whoever only goes over a `range` can also go over something else.
        let range = self.range.filter(|_| is_loop && !is_asked).map(Ty::Class);
        let [a, b] = [a, b].map(|ty| if Some(ty) == range { self.each_of(Ty::Int) } else { ty });
        let both = if is_asked { self.blend(a, b) } else { None };
        both.map(|both| both.0).or_else(|| self.blend_views(a, b, is_loop))
    }

    /// The type for a parameter that gets values of both types. If those only have in common
    /// that they contain the same, the function can go over them. For the program's own classes,
    /// that only counts if it does nothing else.
    fn blend_views(&mut self, a: Ty, b: Ty, is_loop: bool) -> Option<Ty> {
        let is_simple = self.are_alike(a, b) || self.sure(a).is_number() && self.sure(b).is_number();
        let both = if is_simple { self.blend(a, b) } else { self.unmixed(|types| types.blend(a, b)) };
        if let Some((both, _)) = both {
            return Some(both);
        }
        self.unmixed(|types| types.blend_items(a, b, is_loop)).or_else(|| Some(self.blend(a, b)?.0))
    }

    fn blend_items(&mut self, a: Ty, b: Ty, is_loop: bool) -> Option<Ty> {
        // An `int` is only a small step away from a `float`, and the check says which.
        let is_same = |&(both, fits): &(Ty, bool)| fits || both == Ty::Float;
        let items = [a, b].map(|ty| match self.sure(ty) {
            Ty::Str => Some(Ty::Str),
            Ty::Empty(_) => Some(Ty::Unknown),
            Ty::Class(class) if self.range == Some(class) => Some(Ty::Int),
            Ty::Class(class) if is_loop => self.in_loops.get(&class).copied(),
            tuple @ Ty::Tuple(_) => {
                let parts = self.parts(tuple).unwrap_or_default().to_vec();
                parts
                    .into_iter()
                    .try_fold(Ty::Unknown, |all, part| self.blend(all, part).filter(is_same).map(|both| both.0))
            }
            whole => self.item(whole),
        });
        let (item, _) = self.blend(items[0]?, items[1]?).filter(is_same)?;
        let each = self.each_of(item);
        let is_maybe = [a, b].iter().any(|&ty| self.sure(ty) != ty);
        Some(if is_maybe { self.maybe(each) } else { each })
    }

    /// What such a parameter is inside of the function.
    fn as_list(&mut self, ty: Ty) -> Ty {
        match self.sure(ty) {
            each @ Ty::Each(_) => {
                let list = self.list_of(self.item(each).unwrap_or(Ty::Unknown));
                if ty == each { list } else { self.maybe(list) }
            }
            _ => ty,
        }
    }

    /// The likeliest type for something that nothing is ever put into.
    fn likely(&mut self, ty: Ty) -> Ty {
        match self.sure(ty) {
            Ty::Empty(Kind::Dict) => {
                // Most dictionaries go from a text to something.
                let dict = self.dict_of(Ty::Str, Ty::Int);
                if self.sure(ty) == ty { dict } else { self.maybe(dict) }
            }
            _ => self.settled(ty),
        }
    }

    /// Whether a type seems to have no end, such as that of a list in itself. Too many types are
    /// inside of each other then, or it has too many parts.
    pub(crate) fn seems_endless(&self, ty: Ty) -> bool {
        let mut open = vec![(ty, 1)];
        let mut count = 0;
        while let Some((ty, depth)) = open.pop() {
            count += 1;
            if depth > MOST_NESTING || count > MOST_PARTS {
                return true;
            }
            let mut add = |inner: &[Ty]| open.extend(inner.iter().map(|&ty| (ty, depth + 1)));
            match ty {
                Ty::Maybe(_) => add(&[self.sure(ty)]),
                Ty::Union(_) if self.is_recursive(ty) => {}
                Ty::Dict(_) if self.is_record(ty) => {}
                Ty::Union(_) => add(&self.choices(ty)),
                Ty::Dict(_) => add(self.entry(ty).map(<[Ty; 2]>::from).as_ref().map_or(&[], |both| both)),
                Ty::Tuple(_) => add(self.parts(ty).unwrap_or_default()),
                _ => add(self.item(ty).as_slice()),
            }
        }
        false
    }

    /// The classes that a type names somewhere.
    pub(crate) fn classes_in(&self, ty: Ty, all: &mut Vec<u16>) {
        let (mut open, mut unions) = (vec![ty], vec![]);
        while let Some(ty) = open.pop() {
            match ty {
                Ty::Class(class) if self.is_union(ty) => {
                    open.extend(self.classes[class as usize].of.iter().map(|&class| Ty::Class(class)));
                }
                Ty::Class(class) => all.push(class),
                Ty::Function(_) => {
                    let signed = self.signed(ty).expect("it is one");
                    open.extend(signed.params.iter().chain([&signed.returns]));
                }
                Ty::Maybe(_) => open.push(self.sure(ty)),
                Ty::Union(_) => self.open_union(ty, &mut unions, &mut open),
                Ty::Dict(_) => open.extend(self.entry(ty).into_iter().flat_map(<[Ty; 2]>::from)),
                Ty::Tuple(_) => open.extend(self.parts(ty).unwrap_or_default()),
                _ => open.extend(self.item(ty)),
            }
        }
    }
}

impl Clues {
    /// The slot that stands for this one and for all that have to be the same.
    fn root(&self, mut slot: Slot) -> Slot {
        while let Some(&other) = self.links.get(&slot) {
            slot = other;
        }
        slot
    }

    pub(crate) fn known(&self, slot: Slot) -> Option<Ty> {
        self.known.get(&self.root(slot)).copied()
    }

    /// The same in generic code, where type parameters stand for these types.
    fn known_with(&self, slot: Slot, given: &TypesGiven) -> Option<Ty> {
        let sets = self.known_sets.get(&self.root(slot)).filter(|_| !given.is_empty());
        let own = sets.and_then(|sets| sets.iter().find(|set| set.0 == *given));
        own.map(|own| own.1).or_else(|| self.known(slot))
    }

    /// The type for values of both types at a slot.
    fn both(&mut self, slot: Slot, a: Ty, b: Ty) -> Option<Ty> {
        match self.params.contains(&slot) {
            true => self.types.blend_given(a, b, self.asked.contains(&slot), self.loops.contains(&slot)),
            false => self.types.blend(a, b).map(|both| both.0),
        }
    }

    /// Finds out what is known after a round, on top of what was if that `stays`. Returns
    /// whether there is something new.
    fn learn(&mut self, stays: bool) -> bool {
        let facts = self.facts.iter().flat_map(|(&slot, facts)| facts.seen.iter().map(move |&(ty, _)| (slot, ty)));
        let others = self.defaults.iter().chain(&self.guesses).map(|(&slot, &(ty, _))| (slot, ty));
        let mut known = if stays { self.known.clone() } else { HashMap::default() };
        for (slot, ty) in facts.chain(others).collect::<Vec<_>>() {
            let root = self.root(slot);
            let before = known.get(&root).copied().unwrap_or(Ty::Unknown);
            if self.endless.contains(&root) {
                continue;
            }
            match self.both(slot, before, ty) {
                Some(ty) if self.types.seems_endless(ty) => {
                    self.endless.insert(root);
                    known.remove(&root);
                }
                Some(Ty::Unknown) | None => {}
                Some(ty) => _ = known.insert(root, ty),
            }
        }
        for (&slot, &(ty, _)) in &self.written {
            known.insert(self.root(slot), ty);
        }
        // Functions that met here have the same type from now on.
        let is_new = self
            .types
            .together
            .as_ref()
            .is_some_and(|met| met.iter().any(|&(a, b)| !self.pairs.contains(&(a.min(b), a.max(b)))));
        self.pairs.extend(self.types.together.iter_mut().flat_map(std::mem::take).map(|(a, b)| (a.min(b), a.max(b))));
        for slot in self.needed.clone().into_iter().filter(|&slot| self.is_needed(slot)) {
            known.entry(self.root(slot)).and_modify(|ty| *ty = self.types.sure(*ty));
        }
        let known_sets = self.learn_generic();
        let is_new = self.order_unions() || is_new || known != self.known || known_sets != self.known_sets;
        (self.known, self.known_sets) = (known, known_sets);
        is_new
    }

    /// The same for generic code, once for each set of types.
    fn learn_generic(&mut self) -> HashMap<Slot, Vec<(TypesGiven, Ty)>> {
        let mut all: HashMap<Slot, Vec<(TypesGiven, Ty)>> = HashMap::default();
        let sets = std::mem::take(&mut self.given);
        for (&slot, sets) in &sets {
            if !self.is_generic(slot) {
                continue;
            }
            for (given, evidence) in sets.iter().filter(|(given, _)| !given.is_empty()) {
                let known = all.entry(self.root(slot)).or_default();
                let place = known.iter().position(|known| known.0 == *given).unwrap_or(known.len());
                if place == known.len() {
                    known.push((given.clone(), Ty::Unknown));
                }
                let before = known[place].1;
                let both = evidence.seen.iter().try_fold(before, |all, seen| Some(self.types.blend(all, seen.0)?.0));
                known[place].1 = both.unwrap_or(Ty::Unknown);
            }
        }
        self.given = sets;
        all.values_mut().for_each(|known| known.retain(|known| known.1 != Ty::Unknown));
        all
    }

    fn is_generic(&self, slot: Slot) -> bool {
        let after = self.generics.partition_point(|place| place.lo < slot);
        after > 0 && slot < self.generics[after - 1].hi
    }

    /// Whether a parameter always has to have a value. Not if the function has a test for `None`.
    fn is_needed(&self, slot: Slot) -> bool {
        let is_tested = self.hints.get(&slot).is_some_and(|hints| hints.seen.iter().any(|seen| seen.0 == Ty::None));
        self.needed.contains(&slot)
            && !is_tested
            && self.defaults.get(&slot).is_none_or(|default| default.0 != Ty::None)
    }

    /// Picks the likeliest type where the facts don't say enough. Returns whether there was one.
    fn guess(&mut self, source: &Source, tree: &Tree) -> bool {
        // How something is used says too little for a union.
        let mixes = self.types.mixes.take();
        let found = (self.hints.clone(), self.weak.clone(), self.origins.clone());
        let is_new = self.guess_unmixed(source, tree);
        self.types.mixes = mixes;
        (self.hints, self.weak, self.origins) = found;
        is_new
    }

    fn guess_unmixed(&mut self, source: &Source, tree: &Tree) -> bool {
        self.trace_hints();
        if self.docs.is_none() {
            self.read_docs(source, tree);
        }
        self.guess_from(|clues| clues.docs.as_ref().expect("they are read above"))
            || self.guess_from(|clues| &clues.hints)
            || self.guess_by_name(source, tree)
            || self.guess_from(|clues| &clues.weak)
            || self.guess_empty()
    }

    /// What nothing is ever put into can contain anything.
    fn guess_empty(&mut self) -> bool {
        let mut open = vec![];
        for (&slot, &ty) in &self.known {
            // A default like `[]` is whatever the calls give instead of it.
            if slot < MADE_UP
                && !self.makers.contains(&slot)
                && self.types.kind(self.types.sure(ty)).is_some()
                && !self.types.is_complete(ty)
                && !self.guesses.contains_key(&slot)
            {
                open.push((slot, ty));
            }
        }
        // What a function takes or returns comes from some variable, which may be one of them.
        let is_passed = |slot: Slot| self.params.contains(&slot) || self.names.contains(&slot);
        if open.iter().any(|open| !is_passed(open.0)) {
            open.retain(|open| !is_passed(open.0));
        }
        if open.is_empty() {
            // Any type goes along with `None`, if there never is anything else.
            let is_none = |(slot, evidence): &(&Slot, &Evidence)| {
                let is_result = self.names.contains(slot) || self.makers.contains(slot);
                // `for _ in steps()` needs no type.
                let is_loop = self.passing.contains(slot);
                let is_open = is_result || is_loop || evidence.is_open || self.guesses.contains_key(slot);
                **slot < NAMELESS && !is_open && self.known(**slot) == Some(Ty::None)
            };
            open.extend(self.facts.iter().filter(is_none).map(|(&slot, _)| (slot, Ty::None)));
        }
        for &(slot, ty) in &open {
            let ty = self.types.likely(ty);
            self.guesses.insert(slot, (ty, Span::new(slot, slot)));
        }
        !open.is_empty()
    }

    fn guess_from(&mut self, hints: impl Fn(&Clues) -> &BTreeMap<Slot, Evidence>) -> bool {
        let mut found = vec![];
        for (&slot, hints) in hints(self) {
            found.push((slot, hints.seen.clone()));
        }
        let mut is_new = false;
        for (slot, seen) in found {
            let known = self.known(slot).unwrap_or(Ty::Unknown);
            // Whoever only gets `None` is ready for something else. What only returns that isn't.
            let is_known = self.types.is_complete(known) || known == Ty::None && self.names.contains(&slot);
            // Nobody can write a type for the parameter of a method that isn't in the text.
            let is_hidden = slot >= NAMELESS && self.params.contains(&slot);
            if is_known || is_hidden || self.guesses.contains_key(&slot) || self.is_opened(slot) {
                continue;
            }
            let Some(&(_, at)) = seen.iter().find(|seen| seen.0 != Ty::None).or(seen.first()) else { continue };
            if let Some(ty) = (Evidence { seen, ..Evidence::default() }).all(&mut self.types)
                && let Some((both, _)) = self.types.blend(known, ty)
                && self.types.is_complete(both)
            {
                self.guesses.insert(slot, (both, at));
                is_new = true;
            }
        }
        is_new
    }
}

impl Checker<'_, '_> {
    /// One round over the whole program.
    fn find(mut self, mut clues: Box<Clues>) -> (Box<Clues>, bool) {
        let (source, tree) = (self.source, self.tree);
        self.out.known = std::mem::take(&mut clues.types).again();
        self.out.known.together = Some(vec![]);
        (clues.facts, clues.hints, clues.weak) = Default::default();
        (clues.defaults, clues.origins, clues.called, clues.counts) = Default::default();
        (clues.clashes, clues.shows_numbers) = (false, false);
        clues.number_mixes.clear();
        clues.mixed_values.clear();
        clues.mixed_in.clear();
        clues.untested.clear();
        clues.sites.clear();
        clues.given.clear();
        clues.opens.start_round();
        clues.shared = tree.shared.iter().filter(|shared| shared.is_default).map(|shared| shared.target.sym).collect();
        self.lessons = std::mem::take(&mut clues.lessons);
        self.clues = Some(clues);
        let Outcome { mut checked, lessons, clues, .. } = self.run();
        let mut clues = clues.expect("set above");
        for (&slot, evidence) in &clues.widened {
            let facts = clues.facts.entry(slot).or_default();
            evidence.seen.iter().for_each(|&(ty, at)| facts.add(ty, at));
        }
        let is_new = clues.meet(source, tree, &mut checked) | clues.opens.is_new;
        clues.lessons = lessons;
        clues.types = checked.known;
        clues.values = checked.types;
        (clues, is_new)
    }
}

/// Whether a function only makes a default, such as that of `field(default_factory=list)`.
fn is_maker(source: &Source, function: &Function) -> bool {
    !["def", "async"].iter().any(|word| source.snippet(function.header).starts_with(word))
}

/// Whether nothing is known yet about a value. `None` is mostly followed by something else.
pub(crate) fn is_open(ty: Ty) -> bool {
    matches!(ty, Ty::Unknown | Ty::None)
}

/// Whether somebody wrote down the type of a variable.
fn variable_is_typed(tree: &Tree, current: Option<u32>, is_declared: bool, number: u32) -> bool {
    let params = current.map_or(&[][..], |function| tree.params(&tree.functions[function as usize]));
    match params.get(number as usize) {
        Some(param) => {
            param.ty.is_some() || number == 0 && tree.functions[current.unwrap_or(0) as usize].class.is_some()
        }
        None => is_declared,
    }
}

/// The same places, each of them once and in the order of the text.
fn apart(mut places: Vec<Span>) -> Vec<Span> {
    places.sort_unstable_by_key(|place| place.lo);
    let mut all: Vec<Span> = vec![];
    for place in places {
        match all.last_mut().filter(|last| place.lo < last.hi) {
            Some(last) => last.hi = last.hi.max(place.hi),
            None => all.push(place),
        }
    }
    all
}

fn is_in_name(letter: char) -> bool {
    letter == '_' || letter.is_alphanumeric()
}

/// Whether the whole name that starts at a slot is this one.
fn is_name_at(source: &Source, slot: Slot, name: &str) -> bool {
    let rest = source.padded()[slot as usize..].strip_prefix(name);
    rest.is_some_and(|rest| !rest.starts_with(is_in_name)) && name.chars().all(is_in_name)
}

/// The whole name that starts at a slot.
fn name_at(source: &Source, slot: Slot) -> Span {
    if slot & NAMELESS != 0 {
        return Span::new(0, 0);
    }
    let slot = slot & !MADE_UP;
    let text = &source.padded()[slot as usize..];
    let size = text.find(|letter| !is_in_name(letter)).unwrap_or(text.len());
    Span::new(slot, slot + size as u32)
}

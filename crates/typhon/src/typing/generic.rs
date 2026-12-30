//! Finds type parameters for functions and classes that no single type fits.
//!
//! In a draft of the text, each kind of call gets a copy of the function or class, and the checker
//! finds the types of all copies. Where those differ in the same way, there is a `T`. The result
//! doesn't have to be trusted: it only stays if it leaves fewer problems.

mod draft;
mod shape;

use super::Project;
pub use draft::around;
use draft::{Draft, Look};
use shape::{Shape, Vars};
use std::collections::{BTreeMap, HashMap, HashSet};
use typhon_base::{Source, Span};
use typhon_check::{Call, Found, What};

/// With more type parameters than this, the types only show that nothing fits together.
const MOST_VARS: usize = 3;
/// The most types that are written one by one, if a type parameter says little.
const MOST_WRITTEN: usize = 3;
/// The most rounds for a class that makes objects of its own kind.
const MOST_TURNS: usize = 4;

/// A function or class that needs type parameters, and everything to write for them.
pub struct Plan {
    /// Its number among all functions and classes in the text.
    pub number: usize,
    /// The numbers of the others with type parameters that its types need.
    needs: HashSet<usize>,
    /// Whether each type parameter is used only once, for a few types. Then it links nothing, and a
    /// union says more about what the function accepts.
    pub says_little: bool,
    pub found: Vec<Found>,
    pub edits: Vec<(Span, String)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Kind {
    Value,
    Attribute,
    Result,
}

/// A place in the text that gets a type.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Place {
    Type(usize, Kind),
    /// The name in a call of a class.
    Site(usize),
}

/// The type parameters and types of one function or class.
#[derive(Default)]
struct Solved {
    vars: Vars,
    /// The type parameters of the class itself. The others belong to its methods.
    own: Vec<usize>,
    /// The type parameters of each method, in the order of the text.
    methods: BTreeMap<usize, Vec<usize>>,
    types: BTreeMap<Place, Shape>,
}

struct Solver<'a> {
    draft: &'a Draft,
    look: &'a Look,
    /// The copies of each function and class, always in the same order.
    copies: BTreeMap<usize, Vec<u32>>,
    /// The type at each place in each copy.
    seen: HashMap<(Place, u32), Shape>,
    /// For each place, the index of one of the types that the checker found there.
    samples: HashMap<Place, usize>,
    sites: Vec<Site<'a>>,
    done: HashMap<usize, Option<Solved>>,
}

/// Finds everything that type parameters could improve.
pub fn plans(project: &Project, group: &super::Group, source: &Source) -> Option<Vec<Plan>> {
    let mut whole = HashSet::new();
    loop {
        let mut draft = Draft::new(source, group, &whole)?;
        let look = draft.settle(project, group)?;
        let solver = Solver::new(&draft, &look);
        // If only the methods of a class need them, the class itself doesn't get copies.
        let is_whole = |of: &&usize| draft.defs[of].is_class && solver.solved(**of).is_some_and(|s| s.own.is_empty());
        let before = whole.len();
        whole.extend(solver.copies.keys().filter(is_whole).map(|of| draft.defs[of].number));
        if whole.len() == before {
            return Some(solver.plans());
        }
    }
}

impl<'a> Solver<'a> {
    fn new(draft: &'a Draft, look: &'a Look) -> Solver<'a> {
        let mut copies: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
        for call in &look.answer.calls {
            let of = look.word_at(call.of.lo).map(|word| &draft.words[word]);
            if let Some(copy) = of.map(|word| word.copy).filter(|&copy| copy != 0) {
                let all = copies.entry(draft.made[&copy]).or_default();
                if !all.contains(&copy) {
                    all.push(copy);
                }
            }
        }
        copies.values_mut().for_each(|all| all.sort_unstable());
        let place = |name: Span, kind: Kind| {
            let word = &draft.words[look.word_at(name.lo)?];
            (word.copy != 0).then_some((Place::Type(word.origin?, kind), word.copy))
        };
        let (mut seen, mut samples) = (HashMap::new(), HashMap::new());
        for (name, ty) in &look.answer.attributes {
            seen.extend(place(*name, Kind::Attribute).map(|key| (key, Shape::new(ty))));
        }
        // The types that one call passes are certain, even if nothing is known about another one.
        let passed =
            look.answer.calls.iter().filter_map(|call| Some((look.word_at(call.of.lo)?, call.types.as_ref()?)));
        let passed: HashSet<(u32, &String)> =
            passed.flat_map(|(of, types)| types.iter().map(move |ty| (draft.words[of].copy, ty))).collect();
        let is_passed = |found: &Found| {
            let copy = look.word_at(found.name.lo).map(|word| draft.words[word].copy);
            found.what == What::Parameter && copy.is_some_and(|copy| passed.contains(&(copy, &found.ty)))
        };
        let is_sure = |found: &Found| !found.is_guess || is_passed(found);
        for (index, found) in look.answer.found.iter().enumerate().filter(|(_, found)| is_sure(found)) {
            let kind = match found.what {
                What::Result => Kind::Result,
                What::Attribute => Kind::Attribute,
                What::Parameter | What::Variable => Kind::Value,
            };
            if let Some(key) = place(found.name, kind) {
                seen.insert(key, Shape::new(&found.ty));
                samples.entry(key.0).or_insert(index);
            }
        }
        let sites = sites(draft, look);
        for site in sites.iter().filter(|site| site.copy != 0) {
            seen.insert((Place::Site(site.origin), site.copy), Shape::Name(draft.name_of(site.of), vec![]));
        }
        let mut solver = Solver { draft, look, copies, seen, samples, sites, done: HashMap::new() };
        for of in solver.copies.keys().copied().collect::<Vec<_>>() {
            solver.solve(of);
        }
        solver
    }

    fn plans(&self) -> Vec<Plan> {
        self.copies.keys().filter_map(|&of| self.plan(of)).collect()
    }

    /// Finds the type parameters of a function or a class, after those that its types need.
    fn solve(&mut self, of: usize) {
        if self.done.contains_key(&of) {
            return;
        }
        // Two that need each other can't be put in order.
        self.done.insert(of, None);
        let copies = self.copies[&of].clone();
        let mut places: Vec<Place> =
            self.seen.keys().filter(|(_, copy)| copies.contains(copy)).map(|(place, _)| *place).collect();
        places.sort_unstable();
        places.dedup();
        let (mut vars, mut own, mut types) = (Vars::default(), vec![], BTreeMap::new());
        // The types of the class's own objects depend on the type parameters that were found for
        // it.
        for _ in 0..MOST_TURNS {
            let mut rows: Vec<(Place, Vec<Shape>)> = vec![];
            for &place in &places {
                let row = copies.iter().map(|&copy| match self.seen.get(&(place, copy)).cloned() {
                    Some(shape) => self.with_types(shape, of, copy, (&vars, &own)),
                    None => Shape::Hole,
                });
                let mut row: Vec<Shape> = row.collect();
                if self.is_param(place) {
                    let in_loops = copies.iter().map(|&copy| {
                        let class = self.seen.get(&(place, copy))?.text(&[], &[]);
                        let item = Shape::new(self.look.answer.in_loops.get(&class)?);
                        Some(self.with_types(item, of, copy, (&vars, &own)))
                    });
                    shape::widen(&mut row, &in_loops.collect::<Vec<_>>());
                }
                rows.push((place, row));
            }
            let (new, new_types) = common(&rows);
            let is_same = new_types == types;
            own = self.own_vars(of, &new_types, new.all.len());
            (vars, types) = (new, new_types);
            if is_same {
                break;
            }
        }
        let mut methods: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (&place, shape) in types.iter().filter(|(place, _)| self.is_param(**place)) {
            let Place::Type(origin, _) = place else { continue };
            shape.vars(&mut |var| {
                if let Some(method) = self.draft.method_around(of, origin).filter(|_| !own.contains(&var)) {
                    let all = methods.entry(method).or_default();
                    all.extend((!all.contains(&var)).then_some(var));
                }
            });
        }
        self.done.insert(of, Some(Solved { vars, own, methods, types }));
    }

    /// The type parameters that belong to the class: those of its attributes, and those that the
    /// arguments of a method don't determine.
    fn own_vars(&self, of: usize, types: &BTreeMap<Place, Shape>, count: usize) -> Vec<usize> {
        if !self.draft.defs[&of].is_class {
            return (0..count).collect();
        }
        let mut is_own = vec![false; count];
        let mut said: HashSet<(Option<usize>, usize)> = HashSet::new();
        let method = |origin: usize| self.draft.method_around(of, origin);
        for (&place, shape) in types {
            match place {
                Place::Type(_, Kind::Attribute) => shape.vars(&mut |var| is_own[var] = true),
                Place::Type(origin, Kind::Value) if self.is_param(place) => {
                    shape.vars(&mut |var| _ = said.insert((method(origin), var)));
                }
                _ => {}
            }
        }
        for (&place, shape) in types {
            let (Place::Type(origin, _) | Place::Site(origin)) = place;
            shape.vars(&mut |var| is_own[var] |= !said.contains(&(method(origin), var)));
        }
        (0..count).filter(|&var| is_own[var]).collect()
    }

    fn is_param(&self, place: Place) -> bool {
        self.samples.get(&place).is_some_and(|&sample| self.look.answer.found[sample].what == What::Parameter)
    }

    /// The same type, but with `Stack[int]` for a copy of `Stack`.
    fn with_types(&mut self, shape: Shape, of: usize, copy: u32, known: (&Vars, &[usize])) -> Shape {
        shape.map(&mut |name| {
            let Some(other) = self.draft.copy_named(name) else { return Shape::Name(name.to_string(), vec![]) };
            let class = self.draft.made[&other];
            let text = self.draft.defs[&class].name.clone();
            if class == of {
                if known.1.is_empty() {
                    return if other == copy { Shape::Own(text) } else { Shape::Hole };
                }
                let Some(at) = self.copies[&of].iter().position(|&one| one == other) else { return Shape::Hole };
                return Shape::Name(text, known.1.iter().map(|&var| known.0.all[var][at].clone()).collect());
            }
            self.solve(class);
            let types = match self.done.get(&class) {
                Some(Some(solved)) => {
                    let Some(at) = self.copies[&class].iter().position(|&one| one == other) else { return Shape::Hole };
                    solved.own.iter().map(|&var| solved.vars.all[var][at].clone()).collect()
                }
                _ => return Shape::Hole,
            };
            Shape::Name(text, types)
        })
    }

    fn solved(&self, of: usize) -> Option<&Solved> {
        let is_short = |vars: &Vec<usize>| vars.len() <= MOST_VARS;
        let solved = self.done.get(&of)?.as_ref().filter(|solved| !solved.vars.all.is_empty())?;
        (is_short(&solved.own) && solved.methods.values().all(is_short)).then_some(solved)
    }

    /// The names of the type parameters. Two methods can use the same name for different types.
    fn names(&self, of: usize) -> Vec<String> {
        let Some(solved) = self.solved(of) else { return vec![] };
        let mut names = vec![String::new(); solved.vars.all.len()];
        for &var in solved.own.iter().chain(solved.methods.values().flatten()) {
            let near = solved.methods.values().filter(|vars| vars.contains(&var)).flatten().chain(&solved.own);
            let taken: Vec<&String> = near.map(|&other| &names[other]).collect();
            let name = self.draft.free.iter().find(|name| taken.iter().all(|other| other != *name));
            if names[var].is_empty() {
                names[var] = name.map_or("_T", |name| name).to_string();
            }
        }
        names
    }

    fn plan(&self, of: usize) -> Option<Plan> {
        let solved = self.solved(of)?;
        let def = &self.draft.defs[&of];
        let names = self.names(of);
        let look = self.look;
        let says_little = !def.is_class && (0..names.len()).all(|var| self.says_little(solved, var));
        let mut plan = Plan { number: def.number, needs: HashSet::new(), says_little, found: vec![], edits: vec![] };
        let mut is_said = vec![def.is_class; names.len()];
        for (&place, shape) in &solved.types {
            let Some(&sample) = self.samples.get(&place) else { continue };
            if shape.holes() > 0 {
                continue;
            }
            let found = &look.answer.found[sample];
            if found.what == What::Parameter {
                shape.vars(&mut |var| is_said[var] = true);
            }
            let ty = shape.text(&names, &solved.own);
            let old = |(name, file): &(String, usize)| {
                let copy = self.draft.copy_named(name);
                let name = copy.map_or(name.clone(), |copy| self.draft.defs[&self.draft.made[&copy]].name.clone());
                (name, *file)
            };
            let mut classes: Vec<_> = found.classes.iter().map(old).filter(|class| shape.has(&class.0)).collect();
            classes.dedup();
            plan.needs.extend(classes.iter().filter_map(|class| self.number_of(&class.0)));
            let line = found.line.as_ref().map(|line| line.replacen(&found.ty, &ty, 1));
            let name = self.draft.back(look, found.name)?;
            plan.found.push(Found {
                what: found.what,
                name,
                at: self.draft.back(look, found.at)?,
                is_there: found.is_there,
                ty,
                classes,
                is_guess: false,
                line,
                because: found.because.and_then(|span| self.draft.back(look, span)),
                sides: vec![],
            });
        }
        // A call has to determine each of them.
        if !is_said.iter().all(|&is_said| is_said) {
            return None;
        }
        plan.needs.remove(&def.number);
        plan.found.sort_by_key(|found| found.at.lo);
        plan.edits.extend(self.parameters(of, &solved.own, &names));
        plan.edits.extend(solved.methods.iter().filter_map(|(&method, vars)| self.parameters(method, vars, &names)));
        if def.is_class {
            for site in self.sites.iter().filter(|site| self.draft.made[&site.of] == of) {
                plan.edits.extend(self.types_of_site(of, site));
            }
            plan.edits.sort_by_key(|edit| edit.0.lo);
            plan.edits.dedup_by_key(|edit| edit.0.lo);
        }
        Some(plan)
    }

    fn says_little(&self, solved: &Solved, var: usize) -> bool {
        let mut count = 0;
        let is_seen = |place: &Place| self.is_param(*place) || matches!(place, Place::Type(_, Kind::Result));
        let is_class = |name: &str| self.draft.defs.values().any(|def| def.is_class && def.name == name);
        let mut is_in_class = false;
        for (_, shape) in solved.types.iter().filter(|(place, _)| is_seen(place)) {
            shape.vars(&mut |other| count += (other == var) as usize);
            is_in_class |= shape.is_in(var, &is_class);
        }
        let types = &solved.vars.all[var];
        // `Stack[T]` says more than `Stack[int] | Stack[str]`.
        count == 1
            && !is_in_class
            && (types.len() <= MOST_WRITTEN
                || types.iter().all(|ty| matches!(ty, Shape::Name(name, _) if is_class(name))))
    }

    /// The type parameters to insert after a name, like `[T]`.
    fn parameters(&self, name: usize, vars: &[usize], names: &[String]) -> Option<(Span, String)> {
        let end = self.draft.original[name].hi;
        // `class Stack[T](object)` is an error in Python.
        let last = self.draft.object_after(name).map_or(end, |last| self.draft.original[last].hi);
        let names: Vec<&str> = vars.iter().map(|&var| &names[var][..]).collect();
        (!names.is_empty()).then(|| (Span::new(end, last), format!("[{}]", names.join(", "))))
    }

    fn number_of(&self, class: &str) -> Option<usize> {
        let of = self.copies.keys().find(|of| self.draft.defs[of].name == class && self.solved(**of).is_some())?;
        Some(self.draft.defs[of].number)
    }

    /// The type arguments to insert after the name in `Stack()`, like `[int]`, if the arguments of
    /// the call don't determine them.
    fn types_of_site(&self, of: usize, site: &Site) -> Option<(Span, String)> {
        // Less is known about the calls in an unused copy.
        let mut same = self.sites.iter().filter(|other| other.origin == site.origin);
        if same.any(|other| self.says_all(of, other)) {
            return None;
        }
        let at = self.copies[&of].iter().position(|&copy| copy == site.of)?;
        let name = &self.draft.defs[&of].name;
        let (shape, names, own) = match site.copy {
            0 => {
                // If copies replace this code, the original says nothing about its types.
                if self.draft.is_replaced(site.origin) {
                    return None;
                }
                let solved = self.solved(of)?;
                let types = solved.own.iter().map(|&var| solved.vars.all[var][at].clone()).collect();
                (Shape::Name(name.clone(), types), vec![], vec![])
            }
            copy => {
                let around = self.draft.made[&copy];
                let solved = self.solved(around)?;
                let shape = solved.types.get(&Place::Site(site.origin))?.clone();
                (shape, self.names(around), solved.own.clone())
            }
        };
        let text = shape.text(&names, &own);
        let types = text.strip_prefix(&name[..]).filter(|_| shape.holes() == 0 && !text.is_empty())?;
        // Python evaluates these names when it reaches the call, so all of them must exist by then.
        let mut is_there = true;
        shape.names(&mut |name| {
            is_there &= names.iter().any(|own| own == name) || self.draft.is_known(name, site.origin);
        });
        let end = self.draft.original[site.origin].hi;
        is_there.then(|| (Span::new(end, end), types.to_string()))
    }

    /// Whether the arguments of a call determine all type parameters of the class.
    fn says_all(&self, of: usize, site: &Site) -> bool {
        let Some(solved) = self.solved(of) else { return false };
        if site.call.types.is_none() {
            return false;
        }
        let mut is_said = vec![true; solved.vars.all.len()];
        solved.own.iter().for_each(|&var| is_said[var] = false);
        let params = self.draft.params_of_init(of);
        for (param, says) in params.iter().zip(&site.call.says) {
            if let Some(shape) = solved.types.get(&Place::Type(*param, Kind::Value)).filter(|_| *says) {
                shape.vars(&mut |var| is_said[var] = true);
            }
        }
        is_said.iter().all(|&is_said| is_said)
    }
}

/// A call of a copy of a class.
struct Site<'a> {
    call: &'a Call,
    origin: usize,
    /// The copy that the call is in, and the one that it calls.
    copy: u32,
    of: u32,
}

fn sites<'a>(draft: &Draft, look: &'a Look) -> Vec<Site<'a>> {
    let site = |call: &'a Call| {
        let of = &draft.words[look.word_at(call.of.lo)?];
        let word = &draft.words[draft.name_in(look, call)?];
        let is_class =
            of.copy != 0 && of.origin == Some(draft.made[&of.copy]) && draft.defs[&draft.made[&of.copy]].is_class;
        is_class.then_some(Site { call, origin: word.origin?, copy: word.copy, of: of.copy })
    };
    look.answer.calls.iter().filter_map(site).collect()
}

/// What the copies have in common at each place. The type parameters are numbered in the order of
/// the text.
fn common(rows: &[(Place, Vec<Shape>)]) -> (Vars, BTreeMap<Place, Shape>) {
    // The most complete types come first, so that the others can follow them.
    let mut vars = Vars::default();
    let mut order: Vec<&(Place, Vec<Shape>)> = rows.iter().collect();
    order.sort_by_key(|(_, row)| row.iter().map(Shape::holes).sum::<usize>());
    for (_, row) in order {
        vars.common(row);
    }
    let mut types: BTreeMap<Place, Shape> = rows.iter().map(|(place, row)| (*place, vars.common(row))).collect();
    let mut order: Vec<usize> = vec![];
    let (results, others): (Vec<_>, Vec<_>) =
        types.iter().partition(|(place, _)| matches!(place, Place::Type(_, Kind::Result)));
    for (_, shape) in others.into_iter().chain(results) {
        shape.vars(&mut |var| order.extend((!order.contains(&var)).then_some(var)));
    }
    types.values_mut().for_each(|shape| {
        *shape = shape.clone().renumber(&|var| order.iter().position(|&other| other == var).unwrap_or(var));
    });
    vars.all = order.iter().map(|&var| vars.all[var].clone()).collect();
    (vars, types)
}

/// The plans that can stay without those in `without` and without everything that needs those.
pub fn choose<'a>(plans: &'a [Plan], without: &HashSet<usize>) -> Vec<&'a Plan> {
    let mut without = without.clone();
    loop {
        let chosen: Vec<&Plan> =
            plans.iter().filter(|plan| !without.contains(&plan.number) && plan.needs.is_disjoint(&without)).collect();
        let open = plans.iter().filter(|plan| !without.contains(&plan.number) && !plan.needs.is_disjoint(&without));
        let more: Vec<usize> = open.map(|plan| plan.number).collect();
        if more.is_empty() {
            return chosen;
        }
        without.extend(more);
    }
}

//! A copy of the text for experiments, which can contain several copies of a function or a class.

use super::shape::Shape;
use crate::typing::{Group, Project};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use typhon_base::{Source, Span};
use typhon_check::{Answer, Call, Mixing};
use typhon_syntax::Kind;

/// The most rounds of the checker for one draft.
const MOST_LOOKS: usize = 16;
/// The most copies of one function or class.
const MOST_COPIES: usize = 24;
/// The most levels of objects that create objects of the same class with other types.
const DEEPEST: u32 = 3;

/// The usual names of type parameters.
const NAMES: [&str; 6] = ["T", "U", "V", "W", "X", "Y"];

/// A word, and the place of everything between it and the word before.
#[derive(Clone)]
pub struct Word {
    file: usize,
    kind: Kind,
    before: Span,
    pub text: String,
    /// The index of the same word in the original text.
    pub origin: Option<usize>,
    /// The copy that it is in, or 0.
    pub copy: u32,
}

/// The types that a call passes, if all of them are known, and the index of the word with the
/// callee's name.
type Site<'a> = (Option<&'a Vec<String>>, usize);

/// A function or a class of the original text.
pub struct Def {
    pub name: String,
    pub is_class: bool,
    /// The number of functions and classes before it.
    pub number: usize,
    file: usize,
    /// The index of its first word, and the one after its last.
    words: (usize, usize),
    /// The class that it is a method of.
    class: Option<usize>,
    /// Whether it is inside of a function.
    is_inner: bool,
    /// Whether it can be copied, because nothing depends on it being unique.
    can_split: bool,
}

pub struct Draft {
    files: Vec<PathBuf>,
    source: String,
    pub words: Vec<Word>,
    /// Where each word is in the original text.
    pub original: Vec<Span>,
    /// The index after the last word of each file.
    ends: Vec<usize>,
    /// By the index of the word with the name.
    pub defs: BTreeMap<usize, Def>,
    /// The function or class that each copy was made from.
    pub made: HashMap<u32, usize>,
    names: HashMap<String, u32>,
    /// Pairs of calls whose objects have reached the same place.
    met: HashSet<(usize, usize)>,
    /// How deeply each copy is nested in others of the same class, see `DEEPEST`.
    depths: HashMap<u32, u32>,
    /// The number of the newest copy.
    newest: u32,
    /// The names of the parameters that create objects of a class, by the class.
    params: HashMap<usize, Vec<usize>>,
    /// The classes with an `(object)`.
    objects: HashSet<usize>,
    /// The names for type parameters that the text doesn't use for anything else.
    pub free: Vec<&'static str>,
    /// The last word of each name in a `from … import`, by the file and that name.
    imports: HashMap<(usize, String), usize>,
}

/// What the checker has found in a draft.
pub struct Look {
    pub answer: Rc<Answer>,
    /// The place of each word in the draft, and its index.
    places: Vec<(Span, usize)>,
}

impl Look {
    /// The index of the word at a place in the draft.
    pub fn word_at(&self, at: u32) -> Option<usize> {
        let index = self.places.partition_point(|place| place.0.hi <= at);
        self.places.get(index).filter(|place| place.0.lo <= at).map(|place| place.1)
    }
}

impl Draft {
    /// Makes the draft. The classes in `whole` don't get copies.
    pub fn new(source: &Source, group: &Group, whole: &HashSet<usize>) -> Option<Draft> {
        let mut draft = Draft {
            files: group.own_files(source),
            source: source.padded().to_string(),
            words: vec![],
            original: vec![],
            ends: vec![],
            defs: BTreeMap::new(),
            made: HashMap::new(),
            names: HashMap::new(),
            met: HashSet::new(),
            depths: HashMap::new(),
            newest: 0,
            params: HashMap::new(),
            objects: HashSet::new(),
            free: vec![],
            imports: HashMap::new(),
        };
        for file in 0..draft.files.len() {
            let path = draft.files[file].to_string_lossy();
            let number = source.files().iter().position(|other| other.path == path)?;
            draft.read(source, number, file)?;
        }
        let bases: HashSet<String> = (draft.defs.iter())
            .filter(|(_, def)| def.is_class)
            .flat_map(|(&name, _)| draft.bases(name))
            .map(|word| draft.words[word].text.clone())
            .collect();
        let taken: HashSet<&str> = draft.words.iter().map(|word| &word.text[..]).collect();
        draft.free = NAMES.into_iter().filter(|name| !taken.contains(name)).collect();
        let classes = draft.defs.iter().filter(|(_, def)| def.is_class).map(|(&name, _)| name);
        draft.objects =
            classes.filter(|name| draft.bases(*name).any(|word| draft.words[word].text == "object")).collect();
        let mut count: HashMap<String, usize> = HashMap::new();
        draft.defs.values().for_each(|def| *count.entry(def.name.clone()).or_default() += 1);
        let alone: HashSet<usize> = (draft.defs.iter())
            .filter(|(_, def)| def.is_class && count[&def.name] == 1 && !bases.contains(&def.name))
            .filter(|(name, _)| draft.bases(**name).all(|word| draft.words[word].text == "object"))
            .map(|(name, _)| *name)
            .collect();
        let inits = draft.defs.iter().filter(|(_, def)| def.name == "__init__");
        draft.params = inits.filter_map(|(&name, def)| Some((def.class?, draft.params_of(name)))).collect();
        for (name, def) in &mut draft.defs {
            let is_special = def.name.starts_with("__") && def.name.ends_with("__");
            def.can_split = match def.class {
                _ if def.is_class => alone.contains(name) && !whole.contains(&def.number),
                Some(class) => alone.contains(&class) && !is_special,
                None => count[&def.name] == 1,
            };
        }
        Some(draft)
    }

    /// Adds the words of a file, and finds the functions and classes in it.
    fn read(&mut self, source: &Source, number: usize, file: usize) -> Option<()> {
        let range = source.range(number);
        let mut end = range.start as u32;
        // The first word of the current statement, and the functions and classes that are still
        // open.
        let mut start = self.words.len();
        let mut marked = None;
        let mut open: Vec<(usize, usize, bool)> = vec![];
        let (mut depth, mut is_new) = (0, true);
        for word in typhon_syntax::words(source, number)? {
            let at = self.words.len();
            match word.kind {
                Kind::Indent => {
                    depth += 1;
                    continue;
                }
                Kind::Dedent => {
                    depth -= 1;
                    continue;
                }
                _ => {}
            }
            if is_new {
                while let Some((name, _, _)) = open.pop_if(|(_, around, _)| depth <= *around) {
                    self.defs.get_mut(&name)?.words.1 = at;
                }
                start = at;
                // Decorators belong to the function or class below them.
                if word.kind == Kind::At {
                    marked = marked.or(Some(at));
                } else if !matches!(word.kind, Kind::Def | Kind::Class | Kind::Async) {
                    marked = None;
                }
            }
            if matches!(word.kind, Kind::Def | Kind::Class) {
                let class = open.last().filter(|(_, _, is_class)| *is_class).map(|(name, _, _)| *name);
                let def = Def {
                    name: String::new(),
                    is_class: word.kind == Kind::Class,
                    number: self.defs.len(),
                    file,
                    words: (marked.take().unwrap_or(start), 0),
                    class,
                    is_inner: open.iter().any(|(_, _, is_class)| !is_class),
                    can_split: false,
                };
                open.push((at + 1, depth, def.is_class));
                self.defs.insert(at + 1, def);
            }
            let span = Span::new(word.lo, word.hi);
            is_new = word.kind == Kind::Newline;
            let text = source.snippet(span);
            if let Some(def) = self.defs.get_mut(&at) {
                def.name = text.to_string();
            }
            self.push(file, word.kind, Span::new(end, word.lo), text, span);
            end = word.hi;
        }
        let at = self.words.len();
        for (name, _, _) in open {
            self.defs.get_mut(&name)?.words.1 = at;
        }
        let rest = range.end as u32;
        self.push(file, Kind::End, Span::new(end.min(rest), rest), "", Span::new(rest, rest));
        self.ends.push(self.words.len());
        self.find_imports(file);
        Some(())
    }

    fn push(&mut self, file: usize, kind: Kind, before: Span, text: &str, span: Span) {
        let origin = Some(self.words.len());
        self.words.push(Word { file, kind, before, text: text.to_string(), origin, copy: 0 });
        self.original.push(span);
    }

    fn find_imports(&mut self, file: usize) {
        let mut is_from = false;
        let mut is_names = false;
        for at in 0..self.words.len() {
            let word = &self.words[at];
            if word.file != file {
                continue;
            }
            match word.kind {
                Kind::From if at == 0 || matches!(self.words[at - 1].kind, Kind::Newline | Kind::End) => is_from = true,
                Kind::Import => is_names = is_from,
                Kind::Newline => (is_from, is_names) = (false, false),
                Kind::Name if is_names && self.words[at - 1].kind != Kind::As => {
                    let last = if self.words[at + 1].kind == Kind::As { at + 2 } else { at };
                    self.imports.insert((file, word.text.clone()), last);
                }
                _ => {}
            }
        }
    }

    /// The words between the brackets after the name of a class or a function.
    fn header(&self, name: usize) -> impl Iterator<Item = (usize, usize)> {
        let mut depth = 0;
        let words = (name + 1..self.original.len()).map_while(move |at| {
            let kind = self.words[at].kind;
            depth += matches!(kind, Kind::OpenParen | Kind::OpenBracket | Kind::OpenBrace) as usize;
            depth -= (matches!(kind, Kind::CloseParen | Kind::CloseBracket | Kind::CloseBrace) && depth > 0) as usize;
            (depth > 0).then_some((at, depth))
        });
        words.skip(1)
    }

    fn bases(&self, name: usize) -> impl Iterator<Item = usize> {
        self.header(name).map(|(at, _)| at).filter(|&at| self.words[at].kind != Kind::Comma)
    }

    /// The names of a function's parameters without `self`. This only works before anything is
    /// copied.
    fn params_of(&self, function: usize) -> Vec<usize> {
        let starts = |at: usize| matches!(self.words[at - 1].kind, Kind::OpenParen | Kind::Comma);
        let names = self.header(function).filter(|&(at, depth)| depth == 1 && starts(at));
        names.map(|(at, _)| at).filter(|&at| self.words[at].kind == Kind::Name).skip(1).collect()
    }

    pub fn params_of_init(&self, class: usize) -> &[usize] {
        self.params.get(&class).map_or(&[], |params| params)
    }

    /// The word that names the callee, which is the last one of `shapes.Point`.
    pub fn name_in(&self, look: &Look, call: &Call) -> Option<usize> {
        let mut at = look.word_at(call.at.lo)?;
        let name = &self.words[look.word_at(call.of.lo)?].text;
        while self.words[at].text != *name && self.words.get(at + 1)?.kind == Kind::Dot {
            at += 2;
        }
        Some(at)
    }

    /// The end of the `(object)` after the name of a class.
    pub fn object_after(&self, name: usize) -> Option<usize> {
        self.objects.contains(&name).then_some(name + 3)
    }

    /// The method of a class that a word is in.
    pub fn method_around(&self, class: usize, origin: usize) -> Option<usize> {
        let is_around = |def: &Def| def.class == Some(class) && (def.words.0..def.words.1).contains(&origin);
        self.defs.iter().find(|(_, def)| is_around(def)).map(|(&name, _)| name)
    }

    pub fn copy_named(&self, name: &str) -> Option<u32> {
        self.names.get(name).copied()
    }

    pub fn name_of(&self, copy: u32) -> String {
        format!("{}__{copy}", self.defs[&self.made[&copy]].name)
    }

    /// Whether copies replace this word of the original text.
    pub fn is_replaced(&self, origin: usize) -> bool {
        self.made.values().any(|name| (self.defs[name].words.0..self.defs[name].words.1).contains(&origin))
    }

    /// Whether a class exists when Python reaches a place.
    pub fn is_known(&self, name: &str, at: usize) -> bool {
        const BUILT_IN: [&str; 11] =
            ["int", "float", "str", "bool", "bytes", "list", "dict", "set", "tuple", "None", "object"];
        // The code of a function runs later than the code around it.
        let is_later = self.defs.values().any(|def| (def.words.0..def.words.1).contains(&at) && !def.is_class);
        let file = self.ends.partition_point(|&end| end <= at);
        let is_there = |(&word, def): (&usize, &Def)| {
            def.is_class && def.file == file && def.name == name && !def.is_inner && (is_later || word < at)
        };
        BUILT_IN.contains(&name)
            || self.imports.contains_key(&(file, name.to_string()))
            || self.defs.iter().any(is_there)
    }

    /// The same place in the original text.
    pub fn back(&self, look: &Look, span: Span) -> Option<Span> {
        let place = |at: u32| {
            let index = look.places.partition_point(|place| place.0.hi < at);
            let (there, word) = look.places.get(index)?;
            let here = self.original[self.words[*word].origin?];
            Some(match at {
                _ if at <= there.lo => here.lo.checked_sub(there.lo - at)?,
                _ if at == there.hi => here.hi,
                _ => here.lo + (at - there.lo),
            })
        };
        let (lo, hi) = (place(span.lo)?, place(span.hi)?);
        (lo <= hi).then(|| Span::new(lo, hi))
    }

    fn look(&self, project: &Project, group: &Group) -> Option<Look> {
        let mut texts = vec![String::new(); self.files.len()];
        let mut places = vec![];
        for (index, word) in self.words.iter().enumerate() {
            let text = &mut texts[word.file];
            text.push_str(&self.source[word.before.lo as usize..word.before.hi as usize]);
            let start = text.len();
            text.push_str(&word.text);
            if !matches!(word.kind, Kind::Newline | Kind::End) {
                places.push((word.file, start, text.len(), index));
            }
        }
        let mut other = project.copy();
        other.texts.extend(self.files.iter().cloned().zip(texts));
        let source = other.source(group).ok()?;
        let starts: Vec<usize> = (self.files.iter())
            .map(|path| source.files().iter().position(|file| file.path == path.to_string_lossy()))
            .map(|number| number.map(|number| source.range(number).start))
            .collect::<Option<_>>()?;
        let span =
            |file: usize, lo: usize, hi: usize| Span::new((starts[file] + lo) as u32, (starts[file] + hi) as u32);
        let mut places: Vec<(Span, usize)> =
            places.into_iter().map(|(file, lo, hi, index)| (span(file, lo, hi), index)).collect();
        places.sort_by_key(|place| place.0.lo);
        Some(Look { answer: project.answers.types(&source, Mixing::Nothing), places })
    }

    /// Makes copies until no more are needed. Returns `None` if nothing was copied.
    pub fn settle(&mut self, project: &Project, group: &Group) -> Option<Look> {
        for _ in 0..MOST_LOOKS {
            let look = self.look(project, group)?;
            if !self.split(&look) && !self.join(&look) {
                return (!self.made.is_empty()).then_some(look);
            }
        }
        None
    }

    /// Gives each kind of call a copy of its own.
    fn split(&mut self, look: &Look) -> bool {
        let mut sites: HashMap<usize, Vec<Site>> = HashMap::new();
        let is_name = |word: &Word| word.origin.is_some_and(|origin| self.defs.contains_key(&origin));
        let names = self.words.iter().enumerate().filter(|(_, word)| is_name(word));
        let names: HashMap<(Option<usize>, u32), usize> =
            names.map(|(at, word)| ((word.origin, word.copy), at)).collect();
        for call in &look.answer.calls {
            let (Some(at), Some(of)) = (self.name_in(look, call), look.word_at(call.of.lo)) else { continue };
            let word = &self.words[at];
            let is_old = word.copy == 0 && word.origin.is_none_or(|origin| self.is_replaced(origin));
            // `Bag.of(...)` creates an object just as `Bag(...)` does.
            let class = self.words[of].origin.and_then(|name| self.defs.get(&name)?.class);
            let class = class.and_then(|class| names.get(&(Some(class), self.words[of].copy)));
            if let Some(&class) = class.filter(|_| !is_old && at > 1 && self.words[at - 1].kind == Kind::Dot)
                && self.words[at - 2].text == self.words[class].text
            {
                sites.entry(class).or_default().push((call.types.as_ref(), at - 2));
            }
            if !is_old && word.text == self.words[of].text {
                sites.entry(of).or_default().push((call.types.as_ref(), at));
            }
        }
        let mut jobs: Vec<(usize, u32, u32)> = vec![];
        for varied in &look.answer.varied {
            let Some(at) = look.word_at(varied.name.lo) else { continue };
            let (origin, copy) = (self.words[at].origin, self.words[at].copy);
            let Some((name, def)) = origin.and_then(|origin| Some((origin, self.defs.get(&origin)?))) else { continue };
            let is_split = |name: &usize| self.made.values().any(|other| other == name);
            let is_inside = if copy == 0 { self.is_replaced(name) } else { self.made[&copy] != name };
            let is_taken = def.class.is_some_and(|class| is_split(&class))
                || def.is_class && self.defs.iter().any(|(name, other)| other.class == origin && is_split(name));
            if !def.can_split || is_inside || is_taken {
                continue;
            }
            // A function that calls itself passes on the same types. A class can create objects of
            // its own with other types, as `map` does, but only up to a certain depth.
            let is_own = |site: &&Site| {
                let word = &self.words[site.1];
                word.copy == copy && word.origin.is_some_and(|origin| (def.words.0..def.words.1).contains(&origin))
            };
            let depth = self.depths.get(&copy).copied().unwrap_or(0);
            let (inside, outside): (Vec<&Site>, Vec<&Site>) = sites.get(&at).into_iter().flatten().partition(is_own);
            let is_deeper = def.is_class && copy != 0 && depth < DEEPEST && !inside.is_empty();
            let mut groups: Vec<(Option<&Vec<String>>, Vec<usize>)> = vec![];
            for &&(types, site) in &outside {
                let types = types.filter(|_| varied.by_arguments);
                let word = &self.words[site];
                let has_met = |other: &usize| {
                    let other = &self.words[*other];
                    let pair = other.origin.zip(word.origin);
                    other.copy == word.copy && pair.is_some_and(|pair| self.met.contains(&pair))
                };
                let is_same = |group: &(Option<&Vec<String>>, Vec<usize>)| {
                    types.is_some() && group.0 == types || group.1.iter().any(has_met)
                };
                match groups.iter_mut().find(|group| is_same(group)) {
                    Some(group) => group.1.push(site),
                    None => groups.push((types, vec![site])),
                }
            }
            // The calls from outside are split first. Once they are all of one kind, the calls
            // inside of the copy can differ from it.
            let is_deeper = is_deeper && groups.len() == 1;
            if groups.len() < 2 && !is_deeper {
                continue;
            }
            let inside = is_deeper.then(|| (None, inside.iter().map(|site| site.1).collect()));
            for (_, sites) in groups.into_iter().skip((copy != 0) as usize).chain(inside) {
                if self.made.values().filter(|other| **other == name).count() >= MOST_COPIES {
                    break;
                }
                self.newest += 1;
                let new = self.newest;
                self.made.insert(new, name);
                self.depths.insert(new, depth + is_deeper as u32);
                let text = self.name_of(new);
                sites.iter().for_each(|&site| self.words[site].text = text.clone());
                self.names.insert(text, new);
                jobs.push((name, copy, new));
            }
        }
        let copies: Vec<(usize, Vec<Word>)> = jobs.iter().flat_map(|&job| self.copy(job)).collect();
        self.insert(copies);
        !jobs.is_empty()
    }

    /// Inserts words, each list after the word with this index.
    fn insert(&mut self, mut all: Vec<(usize, Vec<Word>)>) {
        all.sort_by_key(|(after, _)| *after);
        let mut all = all.into_iter().peekable();
        for (index, word) in std::mem::take(&mut self.words).into_iter().enumerate() {
            self.words.push(word);
            while let Some((_, words)) = all.next_if(|(after, _)| *after == index) {
                self.words.extend(words);
            }
        }
    }

    /// The words of a new copy, with the indexes of the words after which they and its name belong.
    fn copy(&self, (name, copy, new): (usize, u32, u32)) -> Vec<(usize, Vec<Word>)> {
        let def = &self.defs[&name];
        let range = def.words.0..def.words.1;
        let is_part = |word: &Word| word.copy == copy && word.origin.is_some_and(|origin| range.contains(&origin));
        let parts: Vec<usize> = (0..self.words.len()).filter(|&at| is_part(&self.words[at])).collect();
        let mut words: Vec<Word> = parts.iter().map(|&at| self.words[at].clone()).collect();
        let old = if copy == 0 { def.name.clone() } else { self.name_of(copy) };
        let text = self.name_of(new);
        for at in 0..words.len() {
            let kind = |back: usize| at.checked_sub(back).map(|at| words[at].kind);
            let is_member = kind(1) == Some(Kind::Dot);
            let is_own = match def.class {
                Some(_) if !def.is_class => is_member && at > 1 && matches!(&words[at - 2].text[..], "self" | "cls"),
                _ => !is_member,
            };
            // The name in `f(name=…)` belongs to `f`.
            let is_argument = matches!(kind(1), Some(Kind::OpenParen | Kind::Comma))
                && words.get(at + 1).is_some_and(|next| next.kind == Kind::Assign);
            if words[at].text == old && (words[at].origin == Some(name) || is_own && !is_argument) {
                words[at].text = text.clone();
            }
        }
        words.iter_mut().for_each(|word| word.copy = new);
        let mut all = vec![];
        for (at, word) in self.words.iter().enumerate().filter(|(_, word)| word.copy == 0) {
            let is_import = |((_, name), last): (&(usize, String), &usize)| {
                word.origin == Some(*last) && *name == def.name && word.file != def.file
            };
            if self.imports.iter().any(is_import) {
                let text = format!(", {text}");
                let kind = Kind::Comma;
                all.push((
                    at,
                    vec![Word { file: word.file, kind, before: Span::new(0, 0), text, origin: None, copy: 0 }],
                ));
            }
        }
        // The first line of a file has no line end before it that could be copied.
        if let Some(first) = words.first()
            && !self.source[first.before.lo as usize..first.before.hi as usize].contains('\n')
        {
            let end = Word { kind: Kind::Newline, text: "\n".into(), origin: None, copy: new, ..first.clone() };
            words.insert(0, Word { before: Span::new(0, 0), ..end });
        }
        if let Some(&last) = parts.last() {
            all.push((last, words));
        }
        all
    }

    /// Merges two copies whose objects reach the same place.
    fn join(&mut self, look: &Look) -> bool {
        let mut same: Vec<(u32, u32)> = vec![];
        for types in &look.answer.mixed {
            let shapes: Vec<Shape> = types.iter().map(|ty| Shape::new(ty)).collect();
            for (at, one) in shapes.iter().enumerate() {
                for other in &shapes[at + 1..] {
                    one.pairs(other, &mut |a, b| {
                        if let (Some(a), Some(b)) = (self.copy_named(a), self.copy_named(b))
                            && a != b
                            && self.made[&a] == self.made[&b]
                        {
                            same.push((a.min(b), a.max(b)));
                        }
                    });
                }
            }
        }
        let is_new = !same.is_empty();
        while let Some((stays, goes)) = same.pop() {
            let (old, new) = (self.name_of(goes), self.name_of(stays));
            let sites = |name: &str| {
                let sites = self.words.iter().filter(|word| word.text == name).filter_map(|word| word.origin);
                sites.collect::<Vec<usize>>()
            };
            for (a, b) in sites(&old).into_iter().flat_map(|a| sites(&new).into_iter().map(move |b| (a, b))) {
                self.met.extend([(a, b), (b, a)]);
            }
            self.words.retain(|word| word.copy != goes);
            self.words.iter_mut().filter(|word| word.text == old).for_each(|word| word.text = new.clone());
            self.names.remove(&old);
            self.made.remove(&goes);
            for pair in &mut same {
                let now = |copy: u32| if copy == goes { stays } else { copy };
                *pair = (now(pair.0).min(now(pair.1)), now(pair.0).max(now(pair.1)));
            }
            same.retain(|pair| pair.0 != pair.1);
        }
        is_new
    }
}

/// The numbers of the functions and classes around each of these places, including the outer ones.
pub fn around(source: &Source, group: &Group, places: &[Span]) -> HashSet<usize> {
    let Some(draft) = Draft::new(source, group, &HashSet::new()) else { return HashSet::new() };
    let place = |word: usize| draft.original.get(word).map_or(u32::MAX, |span| span.lo);
    let is_inside = |def: &Def, span: &Span| place(def.words.0) <= span.lo && span.lo < place(def.words.1);
    let is_named = |def: &Def, span: &Span| {
        let text = source.snippet(*span);
        text.split(|c: char| c != '_' && !c.is_alphanumeric()).any(|word| word == def.name)
    };
    let is_there = |def: &&Def| places.iter().any(|span| is_inside(def, span) || is_named(def, span));
    draft.defs.values().filter(is_there).map(|def| def.number).collect()
}

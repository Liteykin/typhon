//! `typhon check --fix` writes types into Python that has none.
//!
//! The checker finds the types, and this module writes them into the text. It only adds something,
//! except for the calls of `namedtuple`, which become classes. Neither annotations nor type
//! arguments, such as the `[int]` in `Stack[int]()`, change what the program does in Python.

mod answers;
mod fixing;
mod generic;
mod header;
mod passing;
mod tuples;

use crate::{again, modules};
use answers::Answers;
pub use fixing::completed;
use header::Header;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use typhon_base::diff::{Step, steps};
use typhon_base::{Diagnostic, Json, Source, Span, Text};
use typhon_check::{Found, Mixing, What};

/// Files that can import each other. A single file without a module name is a program.
struct Group {
    files: Vec<(PathBuf, String)>,
    /// The folders where imports start.
    roots: Vec<PathBuf>,
}

impl Group {
    /// The files that can get types. For a program, that includes the files that it imports.
    fn own_files(&self, source: &Source) -> Vec<PathBuf> {
        match &self.files[..] {
            [(path, module)] if module.is_empty() => {
                let is_own = |&file: &usize| !Source::is_library(file) && !source.is_made(file);
                let files =
                    (0..source.files().len()).filter(is_own).map(|file| PathBuf::from(&*source.files()[file].path));
                files.filter(|file| file == path || file.starts_with(&self.roots[0])).collect()
            }
            files => files.iter().map(|file| file.0.clone()).collect(),
        }
    }
}

/// The files to check or fix.
pub struct Project {
    groups: Vec<Group>,
    /// Folders of `PYTHONPATH` outside of the current one. Their files belong to other projects.
    foreign: Vec<PathBuf>,
    /// The new text of each changed file.
    texts: BTreeMap<PathBuf, String>,
    /// Whether the texts are only used for running the program, and never shown.
    is_hidden: bool,
    /// Whether values that can be `None` need no test, because the source doesn't declare that they
    /// can.
    presumes: bool,
    pub notes: Vec<Note>,
    /// What is wrong with the files that can't be read.
    pub skipped: Vec<String>,
    answers: Rc<Answers>,
}

/// A type that was written into a file.
#[derive(Clone)]
pub struct Note {
    pub path: String,
    pub line: usize,
    pub what: What,
    pub name: String,
    pub ty: String,
    pub is_guess: bool,
    /// Whether the name is the only reason for the type.
    pub is_by_name: bool,
    /// The file and the line of the reason.
    pub because: Option<(String, usize)>,
    /// For a union: its members, each with the first place that needs it.
    pub sides: Vec<(String, (String, usize))>,
}

/// What is left to do in one group of files.
pub type Left = (Source, Vec<Diagnostic>);

/// The state of a program once no more types can be found.
struct Settled {
    left: Left,
    /// The number of missing types, including those that another problem hides.
    open: usize,
    /// Whether something gets values that no single type fits.
    is_varied: bool,
    /// Whether something gets numbers of different types.
    has_met_numbers: bool,
    /// Whether the output of the program shows which type a number has.
    shows_numbers: bool,
}

impl Settled {
    fn is_better(&self, other: &Settled, mixing: Mixing) -> bool {
        let count = |of: &Settled, which: fn(&Diagnostic) -> bool| of.left.1.iter().filter(|one| which(one)).count();
        // A union doesn't help if Typhon can't compile the result.
        let ends = |of| count(of, |problem| problem.code == "E0901");
        // Turning an `int` into a `float` is easier than a problem without a suggested fix.
        let stuck = |of| count(of, |problem| problem.help.as_ref().is_none_or(|help| help.edits.is_empty()));
        (self.left.1.len(), self.open) < (other.left.1.len(), other.open)
            && (mixing == Mixing::Nothing || ends(self) <= ends(other))
            && (mixing != Mixing::Numbers || self.shows_numbers && stuck(self) <= stuck(other))
    }
}

/// One way to write all types.
struct Attempt {
    settled: Settled,
    texts: BTreeMap<PathBuf, String>,
    notes: Vec<Note>,
}

/// The most rounds in which new types can show that further ones are missing.
const MOST_ROUNDS: usize = 20;
/// The most tries with type parameters, each without those that turned out wrong.
const MOST_TRIES: usize = 4;
/// Marks lines with guesses.
const GUESSED: &str = "  # typhon guessed: ";

impl Project {
    pub fn new(path: &Path) -> Result<Project, String> {
        let more = modules::more_folders();
        let foreign = more.iter().filter(|folder| !is_below_here(folder)).cloned().collect();
        let (texts, answers) = Default::default();
        let (groups, notes, skipped) = Default::default();
        let mut project =
            Project { groups, foreign, texts, is_hidden: false, presumes: false, notes, skipped, answers };
        if !path.is_dir() {
            let roots = path.parent().map(Path::to_path_buf).into_iter().chain(more).collect();
            project.groups.push(Group { files: vec![(path.to_path_buf(), String::new())], roots });
            return Ok(project);
        }
        let mut files = vec![];
        find_files(path, &mut files).map_err(|problem| format!("can't read `{}`: {problem}", path.display()))?;
        if files.is_empty() {
            return Err(format!("there is no Python in `{}`", path.display()));
        }
        if path == Path::new(".") {
            files.iter_mut().for_each(|file| *file = file.strip_prefix(".").unwrap_or(file).to_path_buf());
        }
        files.sort();
        files.retain(|file| match std::fs::read_to_string(file) {
            Ok(_) => true,
            Err(problem) => {
                project.skipped.push(modules::unreadable(file, &problem));
                false
            }
        });
        let mut roots: Vec<(PathBuf, Vec<(PathBuf, String)>)> = vec![];
        for file in files {
            let (root, module) = module_of(&file);
            match roots.iter_mut().find(|other| other.0 == root) {
                Some((_, files)) => files.push((file, module)),
                None => roots.push((root, vec![(file, module)])),
            }
        }
        // Imports look in the folder of the program first, and then in the others.
        let folders: Vec<PathBuf> = roots.iter().map(|(root, _)| root.clone()).collect();
        let mut names = HashSet::new();
        let is_clear = roots.iter().flat_map(|(_, files)| files).all(|(_, module)| names.insert(module.clone()));
        if is_clear {
            let files = roots.into_iter().flat_map(|(_, files)| files).collect();
            project.groups.push(Group { files, roots: folders.into_iter().chain(more).collect() });
        } else {
            for (root, files) in roots {
                let others = folders.iter().filter(|other| **other != root).cloned();
                project.groups.push(Group {
                    files,
                    roots: [root.clone()].into_iter().chain(others).chain(more.clone()).collect(),
                });
            }
        }
        Ok(project)
    }

    fn read(&self, path: &Path) -> io::Result<Text> {
        let Some(text) = self.texts.get(path) else { return std::fs::read_to_string(path).map(Text::from) };
        let written = if self.is_hidden { Some(std::fs::read_to_string(path)?) } else { None };
        Ok(Text { text: text.clone(), written })
    }

    /// Everything in a group as a single program, because the checker only knows programs.
    fn source(&self, group: &Group) -> Result<Source, String> {
        let source = self.load(group)?;
        // Examples that can't work say nothing about the types that a function is for.
        source.rule_out_all();
        Ok(source)
    }

    fn load(&self, group: &Group) -> Result<Source, String> {
        let text = |path: &Path| self.read(path).map_err(|problem| modules::unreadable(path, &problem));
        let load = |mut source: Source| {
            if self.presumes {
                source.presume();
            }
            modules::load_from(&mut source, &group.roots, &|path| self.read(path))?;
            Ok(source)
        };
        if let [(path, module)] = &group.files[..]
            && module.is_empty()
        {
            return load(Source::new(path.to_string_lossy(), text(path)?));
        }
        let mut texts = vec![];
        for (path, _) in &group.files {
            texts.push(text(path)?);
        }
        let all = |order: &[usize]| {
            let imports: String = order.iter().map(|&at| format!("import {}\n", group.files[at].1)).collect();
            let mut source = Source::new("", imports);
            for ((path, module), text) in group.files.iter().zip(&texts) {
                source.add(path.to_string_lossy(), module.as_str(), path.ends_with("__init__.py"), text);
            }
            load(source)
        };
        // The program starts with a file that no other one imports.
        let mut order: Vec<usize> = (0..group.files.len()).collect();
        let imported = modules::imported(&all(&order)?);
        order.sort_by_key(|&at| imported.contains(&(Source::IMPORTED + at)));
        all(&order)
    }

    /// The same files for another attempt.
    fn copy(&self) -> Project {
        let (foreign, texts, answers) = (self.foreign.clone(), self.texts.clone(), self.answers.clone());
        let (notes, is_hidden, presumes) = (self.notes.clone(), self.is_hidden, self.presumes);
        Project { groups: vec![], foreign, texts, is_hidden, presumes, notes, skipped: vec![], answers }
    }

    pub fn is_done(&self, left: &[Left]) -> bool {
        left.iter().all(|(_, problems)| problems.is_empty()) && self.skipped.is_empty()
    }

    pub fn count(&self) -> usize {
        self.groups.iter().map(|group| group.files.len()).sum()
    }

    /// Finds the types in a group. Where no single type fits, type parameters or a union may help.
    fn work_on(&mut self, group: &Group) -> Result<Left, String> {
        let start = self.source(group)?;
        if again(&start, |_, _| ()).is_ok() {
            return Ok((start, vec![]));
        }
        let blank = self.copy();
        let typed = match passing::typed(&blank, group, &start)? {
            Some(typed) => Some(typed.best(group, &typed.source(group)?)?),
            None => None,
        };
        let mut best = match typed {
            Some(typed) if typed.settled.left.1.is_empty() => typed,
            Some(typed) => {
                let other = blank.best(group, &start)?;
                if other.settled.is_better(&typed.settled, Mixing::Nothing) { other } else { typed }
            }
            None => blank.best(group, &start)?,
        };
        if let Some(wider) = blank.widened(group, &best)? {
            best = wider;
        }
        self.texts = best.texts;
        self.notes = best.notes;
        let (source, mut left) = best.settled.left;
        let in_examples =
            |source: &Source, problem: &Diagnostic| Some(source.file_of(problem.main.span.lo)) == source.examples();
        if !left.iter().any(|problem| in_examples(&source, problem)) {
            return Ok((source, left));
        }
        // The types for examples aren't written into the file, because the compiler finds them each
        // time.
        left.retain(|problem| !in_examples(&source, problem));
        let source = with_typed_examples(source);
        let mut others = again(&source, |_, _| ()).err().unwrap_or_default();
        others.retain(|problem| in_examples(&source, problem));
        left.append(&mut others);
        Ok((source, left))
    }

    /// The same with `int | float` for each `float` that gets an `int`, if that leaves less to do.
    fn widened(&self, group: &Group, best: &Attempt) -> Result<Option<Attempt>, String> {
        let mut new = Project { texts: best.texts.clone(), notes: best.notes.clone(), ..self.copy() };
        let mut left = best.settled.left.1.len();
        let mut found = None;
        // A wider type can be too wide for the next place, which then has to become wider as well.
        for _ in 0..MOST_ROUNDS {
            if left == 0 {
                break;
            }
            let source = new.source(group)?;
            let narrow = loop {
                let before = source.found();
                let Ok(mut tree) = typhon_syntax::parse(&source) else { break vec![] };
                let narrow = typhon_check::too_narrow(&source, &mut tree);
                if source.found() == before {
                    break narrow;
                }
            };
            if narrow.is_empty() {
                break;
            }
            new.write(&source, &narrow, vec![]);
            let settled = new.settle(group, Mixing::Nothing)?;
            let count = settled.left.1.len();
            if count < left {
                left = count;
                found = Some(Attempt { settled, texts: new.texts.clone(), notes: new.notes.clone() });
            }
        }
        Ok(found)
    }

    /// The way to write all types that leaves the least to do.
    fn best(&self, group: &Group, start: &Source) -> Result<Attempt, String> {
        let mut best = self.attempt(group, start, &[], Mixing::Nothing)?;
        let is_varied = best.settled.is_varied;
        let plans = if is_varied { generic::plans(self, group, start).unwrap_or_default() } else { vec![] };
        let mut mixing = Mixing::Nothing;
        for (what, is_picky) in [
            (Mixing::Nothing, true),
            (Mixing::Classes, true),
            (Mixing::Everything, true),
            // Type parameters that say little are better than nothing.
            (Mixing::Nothing, false),
            (Mixing::Numbers, true),
        ] {
            let can_help = match what {
                Mixing::Numbers => best.settled.has_met_numbers,
                _ => is_varied && (is_picky || plans.iter().any(|plan| plan.says_little)),
            };
            if best.settled.left.1.is_empty() || !can_help {
                continue;
            }
            let little = plans.iter().filter(|plan| is_picky && plan.says_little).map(|plan| plan.number);
            let what = if is_picky { what } else { mixing };
            if self.improve(group, start, &plans, little.collect(), what, &mut best)? {
                mixing = what;
            }
        }
        Ok(best)
    }

    /// Tries type parameters and unions, each time without those that turned out wrong. Returns
    /// whether that leaves less to do.
    fn improve(
        &self,
        group: &Group,
        start: &Source,
        plans: &[generic::Plan],
        mut without: HashSet<usize>,
        mixing: Mixing,
        best: &mut Attempt,
    ) -> Result<bool, String> {
        let mut is_better = false;
        for _ in 0..MOST_TRIES {
            let chosen = generic::choose(plans, &without);
            if chosen.is_empty() && mixing == Mixing::Nothing {
                break;
            }
            let mut new = self.attempt(group, start, &chosen, mixing)?;
            let (source, problems) = &new.settled.left;
            let places: Vec<Span> = problems.iter().map(|problem| problem.main.span).collect();
            let wrong = generic::around(source, group, &places);
            let more: Vec<usize> = chosen.iter().map(|plan| plan.number).filter(|at| wrong.contains(at)).collect();
            // A type parameter can hide that numbers of different types meet.
            let has_met_numbers = new.settled.has_met_numbers || best.settled.has_met_numbers;
            (new.settled.has_met_numbers, best.settled.has_met_numbers) = (has_met_numbers, has_met_numbers);
            if new.settled.is_better(&best.settled, mixing) {
                (*best, is_better) = (new, true);
            }
            if more.is_empty() {
                break;
            }
            without.extend(more);
        }
        Ok(is_better)
    }

    /// The result of writing some type parameters before anything else.
    fn attempt(
        &self,
        group: &Group,
        start: &Source,
        plans: &[&generic::Plan],
        mixing: Mixing,
    ) -> Result<Attempt, String> {
        let mut new = self.copy();
        if !plans.is_empty() {
            let edits = plans.iter().flat_map(|plan| plan.edits.iter().cloned()).collect();
            new.write(start, plans.iter().flat_map(|plan| &plan.found), edits);
        }
        let settled = new.settle(group, mixing)?;
        Ok(Attempt { settled, texts: new.texts, notes: new.notes })
    }

    /// Finds missing types until there are no new ones.
    fn settle(&mut self, group: &Group, mixing: Mixing) -> Result<Settled, String> {
        let (mut is_varied, mut has_met_numbers, mut shows_numbers) = (false, false, false);
        for round in 0.. {
            let (mut unknown, mut implied) = (vec![], vec![]);
            for _ in 0..MOST_ROUNDS {
                let source = self.source(group)?;
                let answer = self.answers.types(&source, mixing);
                (unknown, implied) = (answer.problems.clone(), answer.implied.clone());
                is_varied |= !answer.varied.is_empty() || answer.clashes;
                has_met_numbers |= answer.has_met_numbers;
                shows_numbers |= answer.shows_numbers;
                if self.write_tuples(&source, &answer.tuples) {
                    continue;
                }
                // If the texts stay the same, so does the answer.
                if !self.write(&source, &answer.found, vec![]) {
                    break;
                }
            }
            let source = self.source(group)?;
            let mut problems = crate::checked(&source).err().unwrap_or_default();
            problems.retain(|problem| problem.code != "E0204" || !implied.contains(&problem.main.span));
            // The search through the whole program knows more about what is missing.
            let is_open = |problem: &&Diagnostic| {
                let span = problem.main.span;
                // Examples don't get types in the file.
                !source.is_made(source.file_of(span.lo)) && unknown.iter().all(|o| o.main.span != span)
            };
            let fixes = problems.iter().filter(is_open).filter_map(|problem| Some((problem, only_type(problem)?)));
            let fixes: Vec<_> = fixes.collect();
            if !fixes.is_empty() && round < MOST_ROUNDS {
                let edits = fixes.iter().map(|(_, (span, text))| (*span, text.clone())).collect();
                let notes: Vec<Note> = fixes.iter().map(|(problem, (_, text))| note(&source, problem, text)).collect();
                self.edit(&source, edits);
                self.notes.extend(notes);
                continue;
            }
            let open = unknown.len();
            for problem in problems.iter_mut().filter(|problem| problem.code == "E0204") {
                // The missing type for a call of `namedtuple` belongs to one of its parts.
                let is_it = |other: &Diagnostic| {
                    let (one, all) = (other.main.span, problem.main.span);
                    all.lo <= one.lo && one.hi <= all.hi
                };
                if let Some(at) = unknown.iter().position(is_it) {
                    *problem = unknown.swap_remove(at);
                }
            }
            return Ok(Settled { left: (source, problems), open, is_varied, has_met_numbers, shows_numbers });
        }
        unreachable!("the last round returns")
    }

    /// Writes types into the texts. Returns whether anything in them is new.
    fn write<'a>(
        &mut self,
        source: &Source,
        found: impl IntoIterator<Item = &'a Found>,
        mut edits: Vec<(Span, String)>,
    ) -> bool {
        let mut notes = vec![];
        let mut headers: BTreeMap<usize, Header> = BTreeMap::new();
        // Where the lines of each file end.
        let mut lines: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        let mut place = |span: Span| {
            let span = source.written(span);
            let file = source.file_of(span.lo);
            let start = source.range(file).start;
            let ends = || source.text_of(file).match_indices('\n').map(|(at, _)| start + at).collect();
            let ends = lines.entry(file).or_insert_with(ends);
            (source.path_of(span).to_string(), ends.partition_point(|&end| end < span.lo as usize) + 1)
        };
        for found in found {
            let file = source.file_of(found.name.lo);
            if !self.can_write(source, file) {
                continue;
            }
            let ty = headers.entry(file).or_insert_with(|| Header::new(source, file)).name(source, found);
            // Some types stay as vague as they are.
            if found.is_there && source.snippet(found.at) == ty {
                continue;
            }
            edits.push((found.at, text_for(found, &ty)));
            let (path, line) = place(found.name);
            notes.push(Note {
                path,
                line,
                what: found.what,
                name: source.snippet(found.name).to_string(),
                ty,
                is_guess: found.is_guess,
                is_by_name: found.is_guess && found.because == Some(found.name),
                because: found.because.map(&mut place),
                sides: found.sides.iter().map(|(ty, span)| (ty.clone(), place(*span))).collect(),
            });
        }
        for (file, header) in headers {
            let start = source.range(file).start;
            let at = |at: usize| Span::new((start + at) as u32, (start + at) as u32);
            edits.extend(header.edits().into_iter().map(|(place, text)| (at(place), text)));
        }
        let is_new = !edits.is_empty();
        self.notes.extend(notes);
        self.edit(source, edits);
        is_new
    }

    /// Whether this file belongs to the project. Files of the library, of another project, and
    /// those made from code in texts don't.
    fn can_write(&self, source: &Source, file: usize) -> bool {
        let path = Path::new(&*source.files()[file].path);
        let is_foreign = || self.foreign.iter().any(|folder| path.starts_with(folder));
        (self.is_hidden || !is_foreign()) && !source.is_made(file) && !Source::is_library(file)
    }

    fn edit(&mut self, source: &Source, mut edits: Vec<(Span, String)>) {
        edits.retain(|(span, _)| self.can_write(source, source.file_of(span.lo)));
        edits.sort_by_key(|(span, _)| (span.lo, span.hi));
        edits.dedup();
        // The new text of each file, and how much of the old one is in it.
        let mut texts: BTreeMap<usize, (String, usize)> = BTreeMap::new();
        for (span, text) in &edits {
            let file = source.file_of(span.lo);
            let start = source.range(file).start;
            let (all, done) = texts.entry(file).or_default();
            all.push_str(&source.text_of(file)[*done..span.lo as usize - start]);
            all.push_str(text);
            *done = span.hi as usize - start;
        }
        for (span, text) in edits.into_iter().rev() {
            let more = tuples::added_lines(source, span, &text);
            if more != 0 {
                let (line, start) = source.line_at(span.lo);
                // Text that comes before the edit in the same line stays where it is.
                let line = if start < span.lo as usize { line + 1 } else { line };
                let path = &source.files()[source.file_of(span.lo)].path;
                let places = self.notes.iter_mut().flat_map(|note| {
                    let sides = note.sides.iter_mut().map(|(_, place)| place);
                    let because = note.because.iter_mut().chain(sides).map(|(path, line)| (&*path, line));
                    because.chain([(&note.path, &mut note.line)])
                });
                let below = places.filter(|(other, at)| *other == path && **at >= line);
                below.for_each(|(_, at)| *at = at.saturating_add_signed(more));
            }
        }
        for (file, (mut text, done)) in texts {
            text.push_str(&source.text_of(file)[done..]);
            self.texts.insert(PathBuf::from(&*source.files()[file].path), text);
        }
    }

    /// Marks each line with a guess with a comment, so that it can be found later.
    fn mark_guesses(&mut self) {
        let mut lines: BTreeMap<&str, BTreeMap<usize, Vec<&str>>> = BTreeMap::new();
        for note in self.notes.iter().filter(|note| note.is_guess) {
            let name = if note.what == What::Result { "return" } else { &note.name };
            lines.entry(&note.path).or_default().entry(note.line).or_default().push(name);
        }
        for (path, lines) in lines {
            let Some(text) = self.texts.get_mut(Path::new(path)) else { continue };
            let mut all: Vec<String> = text.split('\n').map(String::from).collect();
            for (line, names) in lines {
                // A line that continues in the next one may end inside of a text.
                let ends = |code: &&mut String| !["\"\"\"", "'''"].iter().any(|text| code.contains(text));
                let Some(code) = all.get_mut(line - 1).filter(ends).filter(|code| !code.ends_with('\\')) else {
                    continue;
                };
                let end = code.trim_end().len();
                code.insert_str(end, &format!("{GUESSED}{}", names.join(", ")));
            }
            *text = all.join("\n");
        }
    }

    /// The files that got types, with their text from before.
    pub fn changes(&self) -> impl Iterator<Item = (&Path, String, &str)> {
        self.texts.iter().map(|(path, text)| {
            let before = std::fs::read_to_string(path).unwrap_or_default();
            (path.as_path(), before, text.as_str())
        })
    }

    pub fn save(&self) -> Result<(), String> {
        for (path, text) in &self.texts {
            std::fs::write(path, text).map_err(|problem| format!("can't write `{}`: {problem}", path.display()))?;
        }
        Ok(())
    }
}

/// The lines of a file that are still marked as guesses, and what was guessed there.
pub fn guesses(source: &Source, file: usize) -> impl Iterator<Item = (usize, &str)> {
    let text = source.text_of(file);
    let (mut line, mut seen) = (1, 0);
    text.match_indices(GUESSED).map(move |(at, comment)| {
        line += text[seen..at].matches('\n').count();
        seen = at;
        (line, text[at + comment.len()..].lines().next().unwrap_or_default().trim_end())
    })
}

/// The text to write at the place for a type.
fn text_for(found: &Found, ty: &str) -> String {
    match found.what {
        _ if found.is_there => ty.to_string(),
        // The header may have found another way to write the type.
        _ if let Some(line) = &found.line => line.replacen(&found.ty, ty, 1),
        What::Result => format!(" -> {ty}"),
        _ if found.at.lo == found.at.hi => format!(": {ty}"),
        _ => format!(": {ty} = "),
    }
}

/// The same program with types in the examples of its docstrings. Examples have no place for types,
/// so they get those that `typhon check --fix` would write. Examples that can't work are ruled out.
pub fn with_typed_examples(source: Source) -> Source {
    if source.examples().is_none() {
        return source;
    }
    // The number of problems left in the examples, and whether types might help.
    let left = |source: &Source| {
        let problems = again(source, |_, _| ()).err().unwrap_or_default();
        let is_here = |problem: &&Diagnostic| Some(source.file_of(problem.main.span.lo)) == source.examples();
        let here: Vec<&Diagnostic> = problems.iter().filter(is_here).collect();
        (here.len(), here.iter().any(|problem| problem.code == "E0204"))
    };
    let (mut fewest, is_untyped) = left(&source);
    let mut best = None;
    for mixing in [Mixing::Nothing, Mixing::Everything] {
        if fewest == 0 || !is_untyped {
            break;
        }
        let typed = typed_with(source.clone(), mixing);
        let count = left(&typed).0;
        if count < fewest {
            (fewest, best) = (count, Some(typed));
        }
    }
    best.unwrap_or(source)
}

/// Writes types into the examples until there are no new ones.
fn typed_with(mut source: Source, mixing: Mixing) -> Source {
    for _ in 0..MOST_ROUNDS {
        let (mut tree, _) = typhon_syntax::parse_partly(&source);
        let answer = typhon_check::types(&source, &mut tree, mixing);
        let mut header = Header::new(&source, Source::MAIN);
        let is_here = |found: &&Found| Some(source.file_of(found.name.lo)) == source.examples() && !found.is_there;
        let edit = |found: &Found| {
            let text = text_for(found, &header.name(&source, found));
            // The `=` of `x=1` is still there.
            let is_before = found.at.lo < found.at.hi;
            (found.at.lo, if is_before { text.trim_end_matches("= ").to_string() } else { text })
        };
        let mut edits: Vec<(u32, String)> = answer.found.iter().filter(is_here).map(edit).collect();
        if edits.is_empty() {
            break;
        }
        edits.push((source.range(source.examples().expect("it has some")).start as u32, header.lines()));
        edits.sort();
        source.insert_in_examples(&edits);
    }
    source
}

/// The edit of a fix that does nothing but write a type.
fn only_type(problem: &Diagnostic) -> Option<&(Span, String)> {
    let [edit] = &problem.help.as_ref().filter(|_| problem.code == "E0204")?.edits[..] else { return None };
    (edit.0.lo == edit.0.hi && (edit.1.starts_with([':', ' ']) || edit.1.ends_with('\n'))).then_some(edit)
}

fn note(source: &Source, problem: &Diagnostic, text: &str) -> Note {
    let span = problem.main.span;
    let (what, ty) = match text.strip_prefix(" -> ") {
        Some(ty) => (What::Result, ty),
        None => (What::Variable, text.split_once(": ").map_or(text, |(_, ty)| ty.trim_end())),
    };
    Note {
        path: source.path_of(span).to_string(),
        line: source.line_at(span.lo).0,
        what,
        name: source.snippet(span).to_string(),
        ty: ty.to_string(),
        is_guess: false,
        is_by_name: false,
        because: None,
        sides: vec![],
    }
}

/// Compares the lines of two texts. Each line of the result has a sign for whether it is gone, new
/// or neither, the number of old lines before it, and its text.
fn changed_lines<'t>(before: &'t str, after: &'t str) -> Vec<(char, usize, &'t str)> {
    let [old, new] = [before, after].map(|text| text.split_inclusive('\n').collect::<Vec<_>>());
    let line = |step: &Step| match *step {
        Step::Same(at, _) => (' ', at, old[at]),
        Step::Gone(at, _) => ('-', at, old[at]),
        Step::New(at, there) => ('+', at, new[there]),
    };
    steps(&old, &new).iter().map(line).collect()
}

/// The changes in the format that `git apply` reads.
pub fn difference(path: &Path, before: &str, after: &str) -> String {
    let lines = changed_lines(before, after);
    const AROUND: usize = 3;
    let name = path.display().to_string();
    let mut out = format!("--- a/{0}\n+++ b/{0}\n", name.trim_start_matches('/'));
    let is_near = |index: usize| {
        lines[index.saturating_sub(AROUND)..lines.len().min(index + AROUND + 1)].iter().any(|line| line.0 != ' ')
    };
    let mut index = 0;
    let mut added = 0isize;
    while index < lines.len() {
        if !is_near(index) {
            index += 1;
            continue;
        }
        let end = (index..lines.len()).find(|&index| !is_near(index)).unwrap_or(lines.len());
        let part = &lines[index..end];
        let count = |sign: char| part.iter().filter(|line| line.0 == ' ' || line.0 == sign).count();
        let (removed, new) = (count('-'), count('+'));
        let first = part[0].1 + 1;
        out += &format!("@@ -{first},{removed} +{},{new} @@\n", first.saturating_add_signed(added));
        // New lines come after all lines that they replace.
        for group in part.chunk_by(|a, b| (a.0 == ' ') == (b.0 == ' ')) {
            for sign in [' ', '-', '+'] {
                for (_, _, text) in group.iter().filter(|line| line.0 == sign) {
                    out.push(sign);
                    out += text;
                    if !text.ends_with('\n') {
                        out += "\n\\ No newline at end of file\n";
                    }
                }
            }
        }
        added += new as isize - removed as isize;
        index = end;
    }
    out
}

/// Everything about the types that were found, for other programs.
pub fn notes_json(notes: &[Note]) -> Json {
    let place = |path: &str, line: usize| Json::Object(vec![("file", path.into()), ("line", line.into())]);
    Json::list(notes.iter().map(|note| {
        Json::Object(vec![
            ("at", place(&note.path, note.line)),
            (
                "kind",
                match note.what {
                    What::Parameter => "parameter",
                    What::Result => "result",
                    What::Attribute => "attribute",
                    What::Variable => "variable",
                }
                .into(),
            ),
            ("name", note.name.as_str().into()),
            ("type", note.ty.as_str().into()),
            ("is_guess", note.is_guess.into()),
            ("is_by_name", note.is_by_name.into()),
            ("because", note.because.as_ref().map(|(path, line)| place(path, *line)).into()),
            (
                "sides",
                Json::list(note.sides.iter().map(|(ty, (path, line))| {
                    Json::Object(vec![("type", ty.as_str().into()), ("at", place(path, *line))])
                })),
            ),
        ])
    }))
}

/// Whether a folder is the current one, or somewhere in it.
fn is_below_here(folder: &Path) -> bool {
    let real = |path: &Path| std::fs::canonicalize(path).ok();
    let (Some(folder), Some(here)) = (real(folder), real(Path::new("."))) else { return false };
    let is_own = |path: &Path| path.iter().all(|name| !is_left_out(&name.to_string_lossy()));
    folder.strip_prefix(here).is_ok_and(is_own)
}

/// Folders of tools, which don't contain code of the project.
fn is_left_out(name: &str) -> bool {
    name.starts_with('.') || ["__pycache__", "node_modules", "site-packages"].contains(&name)
}

/// Adds all Python files in a folder, without those in folders of tools.
fn find_files(folder: &Path, all: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if is_left_out(&name) {
            continue;
        }
        if path.is_symlink() {
            // A link can lead anywhere, even back to a folder above.
            continue;
        }
        if path.is_dir() {
            if !path.join("pyvenv.cfg").exists() {
                find_files(&path, all)?;
            }
        } else if name.ends_with(".py") {
            all.push(path);
        }
    }
    Ok(())
}

/// The folder where the import of a file starts, and the name of the module there.
fn module_of(file: &Path) -> (PathBuf, String) {
    let text = |path: &Path| path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut folder = file.parent().unwrap_or(Path::new(""));
    let mut parts = vec![];
    if !file.ends_with("__init__.py") {
        // A script can have a name that an import can't contain.
        let name = text(file).trim_end_matches(".py").replace(|c: char| !c.is_alphanumeric(), "_");
        let is_taken = |name: &str| modules::KNOWN.contains(&name) || typhon_base::is_standard(name);
        let is_alone = !folder.join("__init__.py").exists();
        parts.push(if is_alone && is_taken(&name) { name + "_" } else { name });
    }
    while folder.join("__init__.py").exists() {
        parts.insert(0, text(folder));
        folder = folder.parent().unwrap_or(Path::new(""));
    }
    (folder.to_path_buf(), parts.join("."))
}

/// The files that changed, and the number of types that each of them got.
pub fn counts(notes: &[Note]) -> BTreeMap<&str, usize> {
    let files: BTreeSet<&str> = notes.iter().map(|note| &note.path[..]).collect();
    files.into_iter().map(|file| (file, notes.iter().filter(|note| note.path == file).count())).collect()
}

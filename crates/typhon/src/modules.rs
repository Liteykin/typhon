//! Finds the files that a program imports.
//!
//! This only looks for lines with an `import`, so it can also find one inside of a text. An
//! unneeded file only costs a little time, because the parser reads only what is really imported.

use crate::folders;
use std::collections::HashSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{MAIN_SEPARATOR_STR, Path, PathBuf};
use typhon_base::{Source, Text, is_standard};

/// Modules that only the compiler knows. For any other name, a file next to the program comes
/// before Python's own module, as in Python.
pub const KNOWN: &[&str] = &["dataclasses", "__future__", "typing", "types", "abc", "collections.abc"];

/// Modules of the library that are built into Python, or that Python has loaded before it runs a
/// program. A file next to the program can't replace them.
const FIRST: &[&str] = &["builtins", "sys", "io", "os", "time", "math", "errno", "itertools"];

/// Reads one file.
pub type Read<'a> = &'a dyn Fn(&Path) -> io::Result<Text>;

/// Where imports look at some point of the program.
struct Search<'a> {
    read: Read<'a>,
    /// In the order of `sys.path`: the folders before the library, and those after it.
    before: Vec<Folder>,
    after: Vec<Folder>,
    /// Folders that the program only adds in a block that is over. Nobody knows whether that
    /// happens before another import does.
    unsure: Vec<Folder>,
    /// The files whose imports were followed.
    done: HashSet<usize>,
}

#[derive(Clone)]
struct Folder {
    path: PathBuf,
    /// Whether the program adds it itself.
    is_added: bool,
}

/// Adds all files that the program needs, and those that they need. Fails for a file that exists
/// but can't be read.
pub fn load(source: &mut Source) -> Result<(), String> {
    let root = Path::new(source.path()).parent().unwrap_or(Path::new("")).to_path_buf();
    // The same order as in Python.
    let roots: Vec<PathBuf> = [root].into_iter().chain(more_folders()).collect();
    load_from(source, &roots, &|path| fs::read_to_string(path).map(Text::from))
}

/// Why a file can't be read.
pub fn unreadable(path: &Path, problem: &io::Error) -> String {
    match problem.kind() {
        ErrorKind::InvalidData => format!("`{}` isn't UTF-8 text", path.display()),
        _ => format!("can't read `{}`: {problem}", path.display()),
    }
}

/// The folders where imports look after the folder of the program.
pub fn more_folders() -> Vec<PathBuf> {
    let all = std::env::var_os("PYTHONPATH").filter(|all| !all.is_empty());
    all.iter().flat_map(std::env::split_paths).collect()
}

/// The folder above a program that contains a module, although imports don't look there.
pub fn above(program: &str, module: &str) -> Option<PathBuf> {
    let program = std::path::absolute(program).ok()?;
    let has_it = |folder: &&Path| {
        let file = folder.join(module.replace('.', MAIN_SEPARATOR_STR));
        file.with_extension("py").is_file() || file.join("__init__.py").is_file()
    };
    program.ancestors().skip(2).find(has_it).map(Path::to_path_buf)
}

/// Like [`load`], for imports that start in one of these folders.
pub fn load_from(source: &mut Source, roots: &[PathBuf], read: Read) -> Result<(), String> {
    let is_about = |source: &Source, file: usize| source.text_of(file).contains("doctest");
    if is_about(source, Source::MAIN) {
        add_examples(source);
    }
    let before = roots.iter().map(|path| Folder { path: path.clone(), is_added: false }).collect();
    let mut search = Search { read, before, after: vec![], unsure: vec![], done: HashSet::new() };
    search.follow(source, Source::MAIN)?;
    // `testmod` always means the file that is run, even if another file calls it.
    if source.examples().is_none() && (Source::IMPORTED..source.files().len()).any(|file| is_about(source, file)) {
        add_examples(source);
    }
    for found in typhon_syntax::evaluated(source) {
        source.add_evaluated(&found.text, found.call, found.pieces);
        search.follow(source, source.files().len() - 1)?;
    }
    if let Some(found) = typhon_syntax::packed(source) {
        source.add_packed(&found.text, found.calls);
    }
    if let Some(found) = typhon_syntax::timed(source) {
        source.add_timed(&found.text, found.all, found.pieces);
        return search.follow(source, source.files().len() - 1);
    }
    Ok(())
}

fn same_file(path: &Path, other: &Path) -> Result<(), String> {
    if fs::canonicalize(path).ok() == fs::canonicalize(other).ok() {
        return Ok(());
    }
    let (path, other) = (path.display(), other.display());
    Err(format!("only the running program knows whether an import means `{path}` or `{other}`"))
}

fn add_examples(source: &mut Source) {
    let found = typhon_syntax::examples(source);
    source.add_examples(&found.text, found.all);
}

/// The files that another file imports.
pub fn imported(source: &Source) -> HashSet<usize> {
    let files = Source::IMPORTED..source.files().len();
    files.flat_map(|file| imports(source, file)).filter_map(|(_, name)| source.module(&name)).collect()
}

impl Search<'_> {
    /// Adds what a file imports, and what all files after it import.
    fn follow(&mut self, source: &mut Source, first: usize) -> Result<(), String> {
        let mut file = first;
        while file < source.files().len() {
            self.visit(source, file)?;
            file = if file == Source::MAIN { Source::IMPORTED } else { file + 1 };
        }
        Ok(())
    }

    /// Adds what one file imports, in the order in which that happens. An imported file runs right
    /// there, and it can change where the imports after it look.
    fn visit(&mut self, source: &mut Source, file: usize) -> Result<(), String> {
        if !self.done.insert(file) {
            return Ok(());
        }
        let mut changes = folders::changes(source, file).into_iter().peekable();
        // Where the blocks end that have changes, and what was there before.
        let mut blocks: Vec<(usize, Vec<Folder>, Vec<Folder>)> = vec![];
        for (at, name) in imports(source, file) {
            while let Some(change) = changes.next_if(|change| change.lo < at) {
                self.leave(&mut blocks, change.lo);
                self.change(source, change, &mut blocks)?;
            }
            self.leave(&mut blocks, at);
            // `a.b.c` also needs `a` and `a.b`.
            let ends = name.match_indices('.').map(|(at, _)| at).chain([name.len()]);
            for end in ends {
                let count = source.files().len();
                self.add(source, &name[..end])?;
                for new in count..source.files().len() {
                    self.visit(source, new)?;
                }
            }
        }
        for change in changes {
            self.leave(&mut blocks, change.lo);
            self.change(source, change, &mut blocks)?;
        }
        self.leave(&mut blocks, usize::MAX);
        Ok(())
    }

    /// Forgets the changes in blocks that end before this place.
    fn leave(&mut self, blocks: &mut Vec<(usize, Vec<Folder>, Vec<Folder>)>, at: usize) {
        while let Some((_, before, after)) = blocks.pop_if(|(hi, ..)| *hi <= at) {
            let now = [std::mem::replace(&mut self.before, before), std::mem::replace(&mut self.after, after)];
            self.unsure.extend(now.into_iter().flatten().filter(|folder| folder.is_added));
        }
    }

    fn change(
        &mut self,
        source: &mut Source,
        change: folders::Change,
        blocks: &mut Vec<(usize, Vec<Folder>, Vec<Folder>)>,
    ) -> Result<(), String> {
        if let Some(hi) = change.hi {
            blocks.push((hi, self.before.clone(), self.after.clone()));
        }
        source.add_folder(&change.folder);
        let folder = Folder { path: change.folder.into(), is_added: true };
        match change.index {
            None => self.after.push(folder),
            Some(index) if index <= self.before.len() => self.before.insert(index, folder),
            Some(index) => {
                let folder = folder.path.display();
                return Err(format!(
                    "the place {index} for `{folder}` in `sys.path` is between folders of Python itself"
                ));
            }
        }
        Ok(())
    }

    /// Adds the file or the folder with this name from the first of these places that has one.
    fn add(&self, source: &mut Source, name: &str) -> Result<(), String> {
        let first = name.split('.').next().unwrap_or(name);
        if first == "__main__" {
            // The file that is run was added already.
            return Ok(());
        }
        let known = source.module(name);
        if let Some(file) = known {
            source.want(file);
        }
        let is_own = |file: usize| !Source::is_library(file);
        if let Some(file) = known.filter(|&file| is_own(file)) {
            return self.check_same(source, name, file);
        }
        let is_in_library = name != first && source.module(first).is_some_and(|file| !is_own(file));
        if is_in_library || FIRST.contains(&first) || KNOWN.contains(&first) {
            return Ok(());
        }
        // A module of a package is only looked for in the folder of the package.
        let package = name.rsplit_once('.').and_then(|(package, own)| {
            let file = &source.files()[source.module(package)?];
            let path = Path::new(&*file.path);
            path.ends_with("__init__.py").then(|| path.with_file_name(own))
        });
        let own_name = name.replace('.', MAIN_SEPARATOR_STR);
        let after = self.after.iter().filter(|_| known.is_none() && !is_standard(first));
        let folders: Vec<&Folder> = self.before.iter().chain(after).collect();
        let places = match &package {
            Some(place) => vec![place.clone()],
            None => folders.iter().map(|folder| folder.path.join(&own_name)).collect(),
        };
        for (at, place) in places.iter().enumerate() {
            let Some((path, is_package, text)) = self.found(place)? else { continue };
            if package.is_none() {
                if folders[at].is_added && is_standard(first) {
                    let path = path.display();
                    return Err(format!(
                        "`{path}` has the name of a module of Python, which can be there before its folder"
                    ));
                }
                self.check_unsure(&own_name, &path)?;
            }
            let shown = path.to_string_lossy();
            match source.files().iter().position(|file| file.path == shown) {
                Some(file) => source.name(name, file),
                None => source.add(shown, name, is_package, &text),
            }
            return Ok(());
        }
        if let Some(folder) = places.iter().find(|place| place.is_dir()) {
            // A folder without an `__init__.py` is a package too, if there is nothing else.
            source.add(folder.to_string_lossy(), name, true, &String::new().into());
        }
        Ok(())
    }

    /// The file of a module or a package at a place, and whether it is one of a package.
    fn found(&self, place: &Path) -> Result<Option<(PathBuf, bool, Text)>, String> {
        for (path, is_package) in [(place.join("__init__.py"), true), (place.with_extension("py"), false)] {
            match (self.read)(&path) {
                Ok(text) => return Ok(Some((path, is_package, text))),
                Err(problem) if matches!(problem.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
                Err(problem) => return Err(unreadable(&path, &problem)),
            }
        }
        Ok(None)
    }

    /// Fails if a folder that could have been added by then has another module with this name.
    fn check_unsure(&self, name: &str, path: &Path) -> Result<(), String> {
        for folder in &self.unsure {
            if let Some((other, ..)) = self.found(&folder.path.join(name))? {
                same_file(path, &other)?;
            }
        }
        Ok(())
    }

    /// Fails if another import of a module, which could run before this one, found another file.
    fn check_same(&self, source: &Source, name: &str, file: usize) -> Result<(), String> {
        if self.unsure.is_empty() && !self.before.iter().chain(&self.after).any(|folder| folder.is_added) {
            return Ok(());
        }
        for folder in self.before.iter().chain(&self.after).filter(|_| !name.contains('.')) {
            if let Some((other, ..)) = self.found(&folder.path.join(name))? {
                return same_file(Path::new(&*source.files()[file].path), &other);
            }
        }
        Ok(())
    }
}

/// The full names of everything in a file that could be an imported module, and where.
fn imports(source: &Source, file: usize) -> Vec<(usize, String)> {
    let text = source.text_of(file);
    let around = &source.files()[file];
    let mut found = vec![];
    let mut lines = text.split(['\n', ';']);
    while let Some(line) = lines.next() {
        let at = line.as_ptr() as usize - text.as_ptr() as usize;
        let line = line.split('#').next().unwrap_or(line).trim();
        let line = line.strip_prefix("lazy ").map_or(line, str::trim_start);
        let (is_whole, rest) = match (line.strip_prefix("import"), line.strip_prefix("from")) {
            (Some(rest), _) => (true, rest),
            (_, Some(rest)) => (false, rest),
            _ => continue,
        };
        let is_word = |rest: &str| rest.starts_with([' ', '\t', '.']);
        if !is_word(rest) {
            continue;
        }
        // A name after `as` isn't a module.
        let name = |part: &str| part.split_whitespace().next().unwrap_or("").to_string();
        if is_whole {
            found.extend(rest.split(',').map(|part| (at, name(part))));
            continue;
        }
        let Some((from, names)) = rest.split_once("import") else { continue };
        let path = from.trim().trim_start_matches('.');
        let dots = from.trim().len() - path.len();
        let Some(path) = around.resolve(dots, path) else { continue };
        let mut names = names.to_string();
        while names.contains('(') && !names.contains(')') {
            let Some(more) = lines.next() else { break };
            names.push(' ');
            names += more.split('#').next().unwrap_or(more);
        }
        // Each of the names can be a file, too.
        found.extend(
            names
                .split([',', '(', ')'])
                .map(name)
                .filter(|name| !name.is_empty() && name != "*")
                .map(|name| (at, format!("{path}.{name}"))),
        );
        found.push((at, path));
    }
    // The same as an expression.
    let written = text.split("__import__(").skip(1).filter_map(|rest| {
        let name = rest.trim_start_matches(['"', '\'']);
        let at = rest.as_ptr() as usize - text.as_ptr() as usize;
        Some((at, name[..name.find(['"', '\''])?].to_string()))
    });
    found.extend(written);
    found.sort_by_key(|(at, _)| *at);
    // In a text, anything can come after the word `import`.
    let is_name = |part: &str| !part.is_empty() && part.chars().all(|c| c == '_' || c.is_alphanumeric());
    found.retain(|(_, name)| name.split('.').all(is_name));
    found
}

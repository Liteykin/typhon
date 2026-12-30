//! Finds the files that a program imports.
//!
//! This only looks for lines with an `import`, so it can also find one inside of a text. An
//! unneeded file only costs a little time, because the parser reads only what is really imported.

use std::collections::HashSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use typhon_base::{Source, Text};

/// Modules that only the compiler knows. For any other name, a file next to the program comes
/// before Python's own module, as in Python.
pub const KNOWN: &[&str] = &["dataclasses", "__future__", "typing", "types", "abc", "collections.abc"];

/// Modules of the library that are built into Python, or that Python has loaded before it runs a
/// program. A file next to the program can't replace them.
const FIRST: &[&str] = &["builtins", "sys", "io", "os", "time", "math", "errno", "itertools"];

/// Reads one file.
pub type Read<'a> = &'a dyn Fn(&Path) -> io::Result<Text>;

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
    let program = fs::canonicalize(program).ok()?;
    let has_it = |folder: &&Path| {
        let file = folder.join(module.replace('.', "/"));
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
    follow(source, roots, read, Source::MAIN)?;
    // `testmod` always means the file that is run, even if another file calls it.
    if source.examples().is_none() && (Source::IMPORTED..source.files().len()).any(|file| is_about(source, file)) {
        add_examples(source);
    }
    for found in typhon_syntax::evaluated(source) {
        source.add_evaluated(&found.text, found.call, found.pieces);
        follow(source, roots, read, source.files().len() - 1)?;
    }
    if let Some(found) = typhon_syntax::packed(source) {
        source.add_packed(&found.text, found.calls);
    }
    if let Some(found) = typhon_syntax::timed(source) {
        source.add_timed(&found.text, found.all, found.pieces);
        return follow(source, roots, read, source.files().len() - 1);
    }
    Ok(())
}

/// Adds what a file imports, and what all files after it import.
fn follow(source: &mut Source, roots: &[PathBuf], read: Read, first: usize) -> Result<(), String> {
    let mut file = first;
    while file < source.files().len() {
        for name in imports(source, file) {
            // `a.b.c` also needs `a` and `a.b`.
            let ends = name.match_indices('.').map(|(at, _)| at).chain([name.len()]);
            for end in ends {
                add(source, roots, &name[..end], read)?;
            }
        }
        file = if file == Source::MAIN { Source::IMPORTED } else { file + 1 };
    }
    Ok(())
}

fn add_examples(source: &mut Source) {
    let found = typhon_syntax::examples(source);
    source.add_examples(&found.text, found.all);
}

/// The files that another file imports.
pub fn imported(source: &Source) -> HashSet<usize> {
    let files = Source::IMPORTED..source.files().len();
    files.flat_map(|file| imports(source, file)).filter_map(|name| source.module(&name)).collect()
}

/// Adds the file or the folder with this name from the first of these places that has one.
fn add(source: &mut Source, roots: &[PathBuf], name: &str, read: Read) -> Result<(), String> {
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
    let is_in_library = name != first && source.module(first).is_some_and(|file| !is_own(file));
    if known.is_some_and(is_own) || is_in_library || FIRST.contains(&first) || KNOWN.contains(&first) {
        return Ok(());
    }
    // A module of a package is only looked for in the folder of the package.
    let package = name.rsplit_once('.').and_then(|(package, own)| {
        let file = &source.files()[source.module(package)?];
        let path = Path::new(&file.path);
        path.ends_with("__init__.py").then(|| path.with_file_name(own))
    });
    let places = match package {
        Some(place) => vec![place],
        None => roots.iter().map(|root| root.join(name.replace('.', "/"))).collect(),
    };
    let files =
        places.iter().flat_map(|place| [(place.join("__init__.py"), true), (place.with_extension("py"), false)]);
    for (path, is_package) in files {
        let shown = path.to_string_lossy();
        if let Some(file) = source.files().iter().position(|file| file.path == shown) {
            source.name(name, file);
            return Ok(());
        }
        match read(&path) {
            Ok(text) => {
                source.add(shown, name, is_package, &text);
                return Ok(());
            }
            Err(problem) if matches!(problem.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
            Err(problem) => return Err(unreadable(&path, &problem)),
        }
    }
    if let Some(folder) = places.iter().find(|place| place.is_dir()) {
        // A folder without an `__init__.py` is a package too, if there is nothing else.
        source.add(folder.to_string_lossy(), name, true, &String::new().into());
    }
    Ok(())
}

/// The full names of everything in a file that could be an imported module.
fn imports(source: &Source, file: usize) -> Vec<String> {
    let text = source.text_of(file);
    let around = &source.files()[file];
    let mut found = vec![];
    let mut lines = text.split(['\n', ';']);
    while let Some(line) = lines.next() {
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
            found.extend(rest.split(',').map(name));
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
                .map(|name| format!("{path}.{name}")),
        );
        found.push(path);
    }
    // The same as an expression.
    let written = text.split("__import__(").skip(1).filter_map(|rest| {
        let name = rest.trim_start_matches(['"', '\'']);
        Some(name[..name.find(['"', '\''])?].to_string())
    });
    found.extend(written);
    // In a text, anything can come after the word `import`.
    let is_name = |part: &str| !part.is_empty() && part.chars().all(|c| c == '_' || c.is_alphanumeric());
    found.retain(|name| name.split('.').all(is_name));
    found
}

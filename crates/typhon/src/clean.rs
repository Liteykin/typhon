//! `typhon clean`: deletes what Typhon has kept for later runs.

use crate::{cache, folders, modules, usage};
use std::path::Path;
use std::process::ExitCode;

/// Cleans up the project around a path, and with `all` also what belongs to no project.
pub fn clean(path: &str, all: bool) -> ExitCode {
    let own = match std::fs::canonicalize(path) {
        Ok(path) => cache::own(&folders::usual(path)),
        Err(problem) => return usage(&modules::unreadable(Path::new(path), &problem)),
    };
    if own.is_none() && !all {
        return usage(&format!(
            "no project around `{path}` keeps results; `typhon clean --all` removes those outside of projects"
        ));
    }
    let here = std::fs::canonicalize(".").map(folders::usual).unwrap_or_default();
    let mut status = None;
    // The folder of the user can be inside of the one in the project, so it goes first.
    for folder in cache::global().filter(|_| all).into_iter().chain(own) {
        let shown = folder.strip_prefix(&here).unwrap_or(&folder).display();
        match cache::empty(&folder) {
            Ok(0) => {}
            Ok(size) => {
                say!("Removed {} from {shown}\n", in_words(size));
                status = status.or(Some(ExitCode::SUCCESS));
            }
            Err(problem) => status = Some(usage(&format!("can't empty `{shown}`: {problem}"))),
        }
    }
    status.unwrap_or_else(|| {
        let more = if all { "" } else { " in this project. `typhon clean --all` also looks outside of it" };
        say!("There is nothing to remove{more}\n");
        ExitCode::SUCCESS
    })
}

fn in_words(bytes: u64) -> String {
    if bytes < 1_000_000 { format!("{} KB", bytes.div_ceil(1000)) } else { format!("{:.1} MB", bytes as f64 / 1e6) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_short() {
        assert_eq!([0, 1, 340_000, 12_440_000].map(in_words), ["0 KB", "1 KB", "340 KB", "12.4 MB"]);
    }
}

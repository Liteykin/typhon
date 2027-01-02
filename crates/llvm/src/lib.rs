//! Turns a program into a file that runs on its own, as fast as LLVM can make it.
//!
//! The program goes to `clang` as text. So LLVM isn't a dependency, any version since `OLDEST`
//! works, and the text is easy to inspect.

#![forbid(unsafe_code)]

mod chosen;
mod fresh;
mod function;
mod growing;
mod here;
mod index;
mod known;
mod late;
mod maps;
mod module;
mod parts;
mod sums;
mod text;
mod trial;

use std::ffi::OsStr;
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use typhon_base::Source;

/// The runtime, compiled by `build.rs`.
#[cfg(not(windows))]
const RUNTIME: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/runtime.o"));
#[cfg(windows)]
const RUNTIME: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/runtime.lib"));

/// What the linker has to know: to leave out everything that isn't needed, such as notes about where
/// the parts of a program come from, and where to find the functions of the system.
const LINKING: &[&str] = if cfg!(target_os = "macos") {
    &["-Wl,-dead_strip", "-Wl,-x", "-Wl,-S"]
} else if cfg!(windows) {
    // The runtime names all functions of the system that it uses. So neither the libraries nor the
    // linker of Visual Studio have to be there.
    &["-nostdlib", "-fuse-ld=lld", "-Wl,/OPT:REF,/OPT:ICF,/ENTRY:main,/SUBSYSTEM:CONSOLE"]
} else {
    &["-Wl,--gc-sections", "-s", "-lgcc_s", "-lm"]
};

/// How to get `clang`.
const MISSING: &str = if cfg!(target_os = "macos") {
    "`typhon build` needs `clang`; `xcode-select --install` brings it"
} else if cfg!(windows) {
    "`typhon build` needs `clang`; `winget install LLVM.LLVM` brings it"
} else {
    "`typhon build` needs `clang`; your system's packages have it"
};

/// The first version of `clang` that understands the text. Apple numbers its versions differently.
const OLDEST: u32 = 18;
const OLDEST_OF_APPLE: u32 = 17;

/// The program as LLVM's text.
pub fn text(program: &typhon_lower::Program, source: &Source) -> String {
    module::text(program, source)
}

/// Compiles the program to `output`. If that fails, the error says why.
pub fn build(program: &typhon_lower::Program, source: &Source, output: &Path) -> Result<(), String> {
    let text = text(program, source);
    let runtime = output.with_extension(format!("{}.o", std::process::id()));
    let written = std::fs::write(&runtime, RUNTIME);
    let result = written.map_err(|problem| format!("can't write next to `{}`: {problem}", output.display()));
    let args = [OsStr::new("-o"), output.as_os_str(), runtime.as_os_str()].into_iter();
    let result = result.and_then(|()| clang(&text, args.chain(LINKING.iter().map(OsStr::new))));
    let _ = std::fs::remove_file(&runtime);
    result.map(|_| ())
}

/// The machine code of [`build`], as readable text.
pub fn assembly(program: &typhon_lower::Program, source: &Source) -> Result<String, String> {
    clang(&text(program, source), ["-S", "-o", "-"].map(OsStr::new).into_iter())
}

/// The command for `clang`, if there is one. On Windows, its installer doesn't add it to the search
/// path. Folders without a full path don't count there, because they depend on the current one, whose
/// programs can be anybody's.
fn compiler() -> Option<Command> {
    if !cfg!(windows) {
        return Some(Command::new("clang"));
    }
    let [path, programs] = ["PATH", "ProgramFiles"].map(|name| std::env::var_os(name).unwrap_or_default());
    let installed = Path::new(&programs).join("LLVM").join("bin");
    let folders = std::env::split_paths(&path).chain([installed]).filter(|folder| folder.is_absolute());
    folders.map(|folder| folder.join("clang.exe")).find(|file| file.is_file()).map(Command::new)
}

fn clang<'a>(text: &str, args: impl Iterator<Item = &'a OsStr>) -> Result<String, String> {
    let mut clang = compiler().ok_or(MISSING)?;
    if cfg!(windows) {
        // Some versions of `clang` make programs for other libraries unless they are told.
        clang.arg(format!("--target={}-pc-windows-msvc", std::env::consts::ARCH));
    }
    // Python rounds after every operation, so none may be merged into one.
    clang.args(["-O3", "-ffp-contract=off", "-Wno-override-module"]);
    clang.args(["-x", "ir", "-", "-x", "none"]).args(args);
    clang.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = clang.spawn().map_err(|problem| match problem.kind() {
        ErrorKind::NotFound => MISSING.to_string(),
        _ => format!("can't start `clang`: {problem}"),
    })?;
    // If `clang` stops early, its own message is the one that matters.
    let _ = child.stdin.take().expect("it was just set up").write_all(text.as_bytes());
    let result = child.wait_with_output().map_err(|problem| format!("lost `clang`: {problem}"))?;
    if result.status.success() {
        return Ok(String::from_utf8_lossy(&result.stdout).into_owned());
    }
    let version = compiler().and_then(|mut clang| clang.arg("--version").output().ok());
    if let Some(problem) = version.and_then(|version| too_old(&String::from_utf8_lossy(&version.stdout))) {
        return Err(problem);
    }
    Err(format!("`clang` couldn't compile the program:\n{}", String::from_utf8_lossy(&result.stderr).trim_end()))
}

/// The message for a `clang` that is too old, from the output of `clang --version`.
fn too_old(version: &str) -> Option<String> {
    let (name, numbers) = version.lines().next()?.split_once("version ")?;
    let found: u32 = numbers.split('.').next()?.parse().ok()?;
    let oldest = if name.contains("Apple") { OLDEST_OF_APPLE } else { OLDEST };
    (found < oldest).then(|| format!("`typhon build` needs `clang` {oldest} or newer, and this one is {found}"))
}

#[cfg(test)]
mod tests {
    use super::too_old;

    #[test]
    fn old_versions_are_named() {
        let says = |text| too_old(text).unwrap_or_default();
        assert_eq!(
            says("Ubuntu clang version 14.0.0-1ubuntu1.1\nTarget: x86_64-pc-linux-gnu"),
            "`typhon build` needs `clang` 18 or newer, and this one is 14"
        );
        assert_eq!(
            says("Apple clang version 16.0.0 (clang-1600.0.26.6)"),
            "`typhon build` needs `clang` 17 or newer, and this one is 16"
        );
        for good in [
            "Debian clang version 19.1.7 (3+b1)",
            "Apple clang version 17.0.0 (clang-1700.0.13.5)",
            "clang version 18.1.3",
            "",
            "clang",
        ] {
            assert_eq!(too_old(good), None, "{good}");
        }
    }
}

//! `typhon update`: replaces this program with another version of it.

use crate::{BAD_INPUT, folders, usage};
use std::env::{self, consts::EXE_SUFFIX};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{fs, io};

/// What installs Typhon also updates it. The script finds the version, and checks and tries what it
/// downloads before it replaces anything.
#[cfg(not(windows))]
const SCRIPT: &str = include_str!("../../../scripts/install.sh");
#[cfg(windows)]
const SCRIPT: &str = include_str!("../../../scripts/install.ps1");

/// What runs the script. PowerShell has a fixed place in Windows, so no program in another folder can
/// take its part.
fn shell() -> Command {
    if !cfg!(windows) {
        let mut shell = Command::new("sh");
        shell.arg("-c");
        return shell;
    }
    let system = env::var_os("SystemRoot").map(PathBuf::from).filter(|folder| folder.is_absolute());
    let system = system.unwrap_or_else(|| r"C:\Windows".into());
    let mut shell = Command::new(system.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    shell.args(["-NoProfile", "-NonInteractive", "-Command"]);
    shell
}

/// Goes to the newest version, or to a certain one.
pub fn update(version: Option<String>) -> ExitCode {
    replace(version).unwrap_or_else(|problem| usage(&format!("can't update Typhon: {problem}")))
}

fn replace(version: Option<String>) -> io::Result<ExitCode> {
    // The shell may have found a link to it.
    let program = folders::usual(env::current_exe()?.canonicalize()?);
    if let Some(reason) = obstacle(&program) {
        return Err(io::Error::other(format!("`{}` {reason}", program.display())));
    }
    let permissions = program.metadata()?.permissions();
    let mut shell = shell();
    shell.arg(SCRIPT).env("TYPHON_INSTALL_DIR", program.parent().unwrap_or(&program));
    shell.env("TYPHON_INSTALLED", env!("CARGO_PKG_VERSION")).env("TYPHON_VERSION", version.unwrap_or_default());
    // A newer PowerShell names its own modules there, which this one can't use.
    shell.env_remove("PSModulePath");
    let status = shell
        .status()
        .map_err(|problem| io::Error::other(format!("`{}`: {problem}", Path::new(shell.get_program()).display())))?;
    if !status.success() {
        // The script has said why.
        return Ok(ExitCode::from(BAD_INPUT));
    }
    // This only fails for somebody else's file, and then it is still the old one.
    let _ = fs::set_permissions(&program, permissions);
    Ok(ExitCode::SUCCESS)
}

/// Says why the script must not replace this file, and what to do instead.
fn obstacle(program: &Path) -> Option<&'static str> {
    let folder = program.parent()?;
    // Cargo has the first file next to what it builds, and the second one above what it installs.
    let is_built = folder.join(".cargo-lock").exists()
        || fs::read_to_string(folder.with_file_name(".crates.toml")).is_ok_and(|list| list.contains("\n\"typhon "));
    let is_packaged = ["/usr/bin", "/nix/store"].iter().any(|place| program.starts_with(place))
        || program.iter().any(|part| part == "Cellar");
    if is_built {
        Some("was built with `cargo`, so get the newest source and build it again")
    } else if is_packaged {
        Some("belongs to a package manager, so update it with that")
    } else if !program.ends_with(format!("typhon{EXE_SUFFIX}")) {
        Some("has another name than `typhon`, so rename it first")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_managers_keep_their_files() {
        let reason = |program: &str| obstacle(Path::new(program)).unwrap_or_default();
        for program in [
            "/usr/bin/typhon",
            "/nix/store/0c1p-typhon-0.1.1/bin/typhon",
            "/opt/homebrew/Cellar/typhon/0.1.1/bin/typhon",
        ] {
            assert!(reason(program).contains("package manager"), "{program}");
        }
        assert_eq!(reason(&format!("/usr/local/bin/typhon{EXE_SUFFIX}")), "");
    }
}

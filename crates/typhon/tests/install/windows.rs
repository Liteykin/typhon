//! `scripts/install.ps1` and `typhon update` on Windows. Programs of the system stand for those of a
//! release.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;

use crate::{Place, ROOT, VERSION, target};

/// A program of the system. `curl.exe` knows `--version`, like Typhon.
fn system(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").expect("Windows sets it")).join("System32").join(name)
}

impl Place {
    /// Puts this Typhon where the script installs it. Returns its path.
    fn keep_this(&self) -> PathBuf {
        fs::create_dir_all(self.typhon().parent().expect("it has one")).expect("it can be made");
        fs::copy(env!("CARGO_BIN_EXE_typhon"), self.typhon()).expect("it can be copied");
        self.typhon()
    }

    /// Makes a release that has a program of the system as its Typhon. Returns its archive.
    fn publish(&self, version: &str) -> PathBuf {
        self.publish_file(version, &system("curl.exe"), &target())
    }

    /// Whether Typhon is the program from such a release.
    fn has_new(&self) -> bool {
        fs::read(self.typhon()).ok() == fs::read(system("curl.exe")).ok()
    }

    /// Runs commands that have the script in `$script`. Returns their status and their output.
    fn shell(&self, commands: &str, variables: &[(&str, &str)]) -> (Option<i32>, String) {
        let mut shell = Command::new("powershell");
        let script = format!("$script = Get-Content -Raw '{ROOT}/scripts/install.ps1'; {commands}");
        shell.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
        self.finish(shell, variables)
    }

    /// Runs the script like `irm … | iex` does.
    fn run(&self, variables: &[(&str, &str)]) -> (Option<i32>, String) {
        self.shell("Invoke-Expression $script; exit $LASTEXITCODE", variables)
    }

    /// Runs `typhon update` of the Typhon in a file. Returns its status and its output.
    fn update(&self, typhon: &Path, args: &[&str], variables: &[(&str, &str)]) -> (Option<i32>, String) {
        let mut command = Command::new(typhon);
        command.arg("update").args(args);
        self.finish(command, variables)
    }

    fn finish(&self, mut command: Command, variables: &[(&str, &str)]) -> (Option<i32>, String) {
        command.current_dir(&self.folder).env("USERPROFILE", self.folder.join("home"));
        for name in ["TYPHON_VERSION", "TYPHON_INSTALL_DIR", "TYPHON_INSTALLED"] {
            command.env_remove(name);
        }
        command.env("TYPHON_RELEASES", &self.address).envs(variables.iter().copied());
        let result = command.output().expect("it starts");
        (result.status.code(), String::from_utf8_lossy(&[result.stdout, result.stderr].concat()).into_owned())
    }

    fn installs(&self, variables: &[(&str, &str)]) -> String {
        let (code, text) = self.run(variables);
        assert_eq!(code, Some(0), "{text}");
        assert_eq!(self.files(), [self.typhon()], "{text}");
        text
    }

    /// Expects that the script fails and leaves everything as it was.
    fn refuses(&self, variables: &[(&str, &str)], reason: &str) {
        self.fails(1, reason, || self.run(variables));
    }
}

#[test]
fn installs_the_program() {
    let place = Place::new("fresh");
    place.publish_file(VERSION, env!("CARGO_BIN_EXE_typhon").as_ref(), &target());
    let text = place.installs(&[]);
    assert!(text.contains(r"home\.local\bin;' + "), "{text}");
    assert!(text.ends_with("typhon run hello.py\r\n"), "{text}");
    let version = Command::new(place.typhon()).arg("--version").output().expect("it starts");
    assert_eq!(version.stdout, concat!("typhon ", env!("CARGO_PKG_VERSION"), "\n").as_bytes());

    // The folder for temporary files can have a short name, and the script names the whole one.
    let installed = text.lines().find_map(|line| line.strip_prefix("Installed "));
    let folder = installed.and_then(|path| path.strip_suffix(r"\typhon.exe")).expect("it says where");
    let path = |start: &str| format!("{start}{folder};{}", std::env::var("PATH").expect("there is one"));
    let text = place.installs(&[("PATH", &path(""))]);
    assert!(!text.contains("Environment") && !text.contains("another one"), "{text}");
}

#[test]
fn takes_the_place_of_one_that_runs() {
    let place = Place::new("update");
    place.publish(VERSION);
    fs::create_dir_all(place.typhon().parent().expect("it has one")).expect("it can be made");
    fs::copy(system("ping.exe"), place.typhon()).expect("it can be copied");
    let mut old = Command::new(place.typhon());
    let mut old = old.args(["-n", "300", "127.0.0.1"]).stdout(Stdio::null()).spawn().expect("it starts");
    let (code, text) = place.run(&[]);
    old.kill().expect("it is ours");
    old.wait().expect("it ends");
    assert_eq!((code, place.files().len()), (Some(0), 2), "{text}");
    place.installs(&[]);
    assert!(place.has_new());
}

#[test]
fn takes_a_version_and_a_folder() {
    let place = Place::new("choice");
    place.publish(VERSION);
    let folder = place.folder.join("somebody's folder [1]");
    let version = concat!("v", env!("CARGO_PKG_VERSION"));
    let chosen = [("TYPHON_VERSION", version), ("TYPHON_INSTALL_DIR", folder.to_str().expect("it is text"))];
    let (code, text) = place.run(&chosen);
    assert_eq!((code, place.files()), (Some(0), vec![]), "{text}");
    assert!(folder.join("typhon.exe").exists(), "{text}");
    place.refuses(&[("TYPHON_VERSION", "9.9.9")], "there is no Typhon 9.9.9");

    // The line that it shows for the search path, with another place for that.
    let line = text.lines().find(|line| line.contains("Set-ItemProperty")).expect("it shows one");
    let key = format!(r"HKCU:\Software\typhon-test-{}", std::process::id());
    let line = line.replace(r"HKCU:\Environment", &key);
    let (_, text) = place.shell(
        &format!(
            r"$null = New-Item {key}; Set-ItemProperty {key} Path '%USERPROFILE%\bin' -Type ExpandString; {line}
              $entry = Get-Item {key}; $entry.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
              $entry.GetValueKind('Path'); Remove-Item {key}"
        ),
        &[],
    );
    let start = text.strip_suffix(";%USERPROFILE%\\bin\r\nExpandString\r\n").expect(&text);
    assert!(start.ends_with(r"\somebody's folder [1]"), "{text}");
}

#[test]
fn refuses_what_is_damaged() {
    let place = Place::new("damaged");
    let archive = place.publish(VERSION);
    place.installs(&[]);
    let mut bytes = fs::read(&archive).expect("it is there");
    *bytes.last_mut().expect("it isn't empty") ^= 1;
    fs::write(&archive, bytes).expect("it can be written");
    place.refuses(&[], "the download is damaged");

    let text = place.folder.join("text.exe");
    fs::write(&text, "no program").expect("it can be written");
    place.publish_file(VERSION, &text, &target());
    place.refuses(&[], "Typhon doesn't start on this system");
}

/// Another program can look at the new file in the moment when it should take the place of the old one.
#[test]
fn keeps_the_old_one_until_the_new_one_is_there() {
    let place = Place::new("taken");
    place.publish(VERSION);
    place.keep_this();
    for failing in [1, 2] {
        let commands = format!(
            r"$global:moves = 0
              function Move-Item {{
                  $global:moves++
                  if ($global:moves -eq {failing}) {{ throw 'it is in use' }}
                  Microsoft.PowerShell.Management\Move-Item @args
              }}
              Invoke-Expression $script; exit $LASTEXITCODE"
        );
        place.fails(1, "it is in use", || place.shell(&commands, &[]));
    }
}

#[test]
fn says_what_is_missing() {
    let place = Place::new("missing");
    place.refuses(&[], "there is no release of Typhon yet");
    place.refuses(&[("TYPHON_RELEASES", "http://127.0.0.1:1")], "can't download http://127.0.0.1:1/");
    place.publish_file(VERSION, &system("curl.exe"), "another-system");
    place.refuses(&[], "this release has nothing for");
}

#[test]
fn does_nothing_when_cut_off() {
    let place = Place::new("cut");
    place.publish(VERSION);
    let (code, text) = place.shell(
        "$lines = $script.TrimEnd() -split \"`n\"; foreach ($count in 1..($lines.Length - 1)) {
            try { Invoke-Expression ($lines[0..($count - 1)] -join \"`n\") } catch {}
        }; exit 5",
        &[],
    );
    assert_eq!((code, place.asked.load(Ordering::Relaxed), place.files()), (Some(5), 0, vec![]), "{text}");
}

#[test]
fn updates_itself() {
    let place = Place::new("itself");
    let typhon = place.keep_this();
    place.publish("99.0.0");
    // A newer PowerShell leaves its modules here for the programs that it starts.
    let modules = [("PSModulePath", r"C:\Program Files\PowerShell\7\Modules")];
    let (code, text) = place.update(&typhon, &[], &modules);
    let lines = format!("Downloading Typhon 99.0.0 for {}\r\nUpdated Typhon {VERSION} to 99.0.0\r\n", target());
    assert_eq!((code, text), (Some(0), lines));
    assert!(place.has_new());
    // The old one was still running, so only the next run can delete it.
    assert_eq!(place.files().len(), 2);
    place.installs(&[]);
}

#[test]
fn updates_to_a_version() {
    let place = Place::new("version");
    let typhon = place.keep_this();
    place.publish("0.0.1");
    place.publish(VERSION);
    place.fails(2, "there is no Typhon 9.9.9", || place.update(&typhon, &["9.9.9"], &[]));
    for wrong in ["../v0.0.1", "0.0.1 ", "{0,1}", "$(1)", "\"1\""] {
        place.fails(2, "is no version", || place.update(&typhon, &[wrong], &[]));
    }
    let (code, text) = place.update(&typhon, &[VERSION], &[]);
    assert_eq!((code, text), (Some(0), format!("Typhon {VERSION} is installed already\r\n")));

    let (code, text) = place.update(&typhon, &["v0.0.1"], &[]);
    assert_eq!((code, place.has_new()), (Some(0), true), "{text}");
}

#[test]
fn updates_only_to_a_newer_version() {
    let place = Place::new("newer");
    let typhon = place.keep_this();
    place.publish(VERSION);
    // A version in the environment is for the installer.
    let (code, text) = place.update(&typhon, &[], &[("TYPHON_VERSION", "0.0.1")]);
    assert_eq!((code, text), (Some(0), format!("Typhon {VERSION} is the newest version\r\n")));
    place.publish("0.0.1");
    let (code, text) = place.update(&typhon, &[], &[]);
    assert_eq!((code, text), (Some(0), format!("Typhon {VERSION} stays, because the newest release is 0.0.1\r\n")));
    // Both only looked at the checksums.
    assert_eq!(place.asked.load(Ordering::Relaxed), 2);

    place.publish("0.10.0");
    for (installed, answer) in [
        ("0.9.0", "Updated Typhon 0.9.0 to 0.10.0"),
        ("0.11.0", "Typhon 0.11.0 stays"),
        ("0.10.0-rc.1", "Updated Typhon 0.10.0-rc.1 to 0.10.0"),
        ("0.11.0-rc.1", "Typhon 0.11.0-rc.1 stays"),
    ] {
        let text = place.installs(&[("TYPHON_INSTALLED", installed)]);
        assert!(text.contains(answer), "{text}");
    }
}

#[test]
fn keeps_itself_if_an_update_fails() {
    let place = Place::new("fails");
    let typhon = place.keep_this();
    let archive = place.publish("99.0.0");
    let mut bytes = fs::read(&archive).expect("it is there");
    *bytes.last_mut().expect("it isn't empty") ^= 1;
    fs::write(&archive, bytes).expect("it can be written");
    place.fails(2, "the download is damaged", || place.update(&typhon, &[], &[]));

    let nowhere = [("TYPHON_RELEASES", "http://127.0.0.1:1")];
    place.fails(2, "can't download http://127.0.0.1:1/", || place.update(&typhon, &[], &nowhere));
    let commands = place.folder.join("commands");
    let path = [("PATH", commands.to_str().expect("it is text"))];
    place.fails(2, "can't update Typhon: `powershell`: ", || place.update(&typhon, &[], &path));
}

#[test]
fn updates_only_what_is_its_own() {
    let place = Place::new("own");
    // Without a release, a mistake in here can't replace the program that all tests use.
    let built = Path::new(env!("CARGO_BIN_EXE_typhon"));
    place.fails(2, "was built with `cargo`", || place.update(built, &[], &[]));

    let typhon = place.keep_this();
    let other = typhon.with_file_name("typhon-old.exe");
    fs::rename(typhon, &other).expect("it is there");
    place.fails(2, "has another name than `typhon`", || place.update(&other, &[], &[]));
}

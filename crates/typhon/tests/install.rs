//! Runs `scripts/install.sh` and `typhon update` against releases on a local server.
//!
//! The archive of the release comes from `scripts/package.sh`, like that of a real one. Each test
//! has a server, a home folder, and commands that replace those of the system.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The root folder of the project.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SCRIPT: &str = include_str!("../../../scripts/install.sh");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const SYSTEM_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

/// Stands for an installed Typhon.
const OLD: &str = "#!/bin/sh\necho typhon 0.0.1\n";
/// Stands for a Typhon from a release.
const NEW: &str = concat!("#!/bin/sh\necho typhon ", env!("CARGO_PKG_VERSION"), "\n");

struct Place {
    folder: PathBuf,
    address: String,
    /// The number of files that were requested.
    asked: Arc<AtomicUsize>,
}

impl Place {
    fn new(name: &str) -> Place {
        let folder = std::env::temp_dir().join(format!("typhon-install-{}-{name}", std::process::id()));
        for part in ["home", "releases", "commands", "project/docs"] {
            fs::create_dir_all(folder.join(part)).expect("it can be made");
        }
        for file in ["Cargo.lock", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "docs/third-party.md"] {
            fs::copy(Path::new(ROOT).join(file), folder.join("project").join(file)).expect("it can be copied");
        }
        let folder = folder.canonicalize().expect("it exists");
        let (address, asked) = serve(folder.join("releases"));
        Place { folder, address, asked }
    }

    /// Where the script installs the program by default.
    fn typhon(&self) -> PathBuf {
        self.folder.join("home/.local/bin/typhon")
    }

    fn keep_old(&self) {
        fs::create_dir_all(self.typhon().parent().expect("it has one")).expect("it can be made");
        write_program(&self.typhon(), OLD);
    }

    /// Puts this Typhon where the script installs it. Returns its path.
    fn keep_this(&self) -> PathBuf {
        self.keep_old();
        // Another program writes it, for the reason in `write_program`.
        let mut copy = Command::new("cp");
        copy.arg(env!("CARGO_BIN_EXE_typhon")).arg(self.typhon());
        assert!(copy.status().expect("it starts").success());
        self.typhon()
    }

    /// Replaces a command of the system. `$1` is its first argument.
    fn command(&self, name: &str, script: &str) {
        write_program(&self.folder.join("commands").join(name), &format!("#!/bin/sh\n{script}\n"));
    }

    /// Makes a release from a program in a text. Returns its archive.
    fn publish(&self, program: &str, target: &str) -> PathBuf {
        self.publish_version(VERSION, program, target)
    }

    fn publish_version(&self, version: &str, program: &str, target: &str) -> PathBuf {
        let file = self.folder.join("program");
        write_program(&file, program);
        self.publish_file(version, &file, target)
    }

    /// The release that is made last counts as the newest.
    fn publish_file(&self, version: &str, program: &Path, target: &str) -> PathBuf {
        let folder = self.folder.join("releases/download").join(format!("v{version}"));
        let project = self.folder.join("project");
        let manifest = include_str!("../../../Cargo.toml").replacen(VERSION, version, 1);
        fs::write(project.join("Cargo.toml"), manifest).expect("it can be written");
        let mut package = Command::new(Path::new(ROOT).join("scripts/package.sh"));
        let made = package.arg(program).arg(target).arg(&folder).current_dir(project).output().expect("it starts");
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        let mut sum = Command::new("sh");
        sum.args([
            "-c",
            "shasum -a 256 *.tar.gz > SHA256SUMS && mkdir -p ../../latest && cp -R . ../../latest/download",
        ]);
        assert!(sum.current_dir(&folder).status().expect("it starts").success());
        PathBuf::from(String::from_utf8(made.stdout).expect("a path is text").trim_end())
    }

    /// Runs a script like `curl … | sh` does. Returns its status and its output.
    fn run(&self, script: &str, variables: &[(&str, &str)]) -> (Option<i32>, String) {
        self.finish(Command::new("sh"), script, variables)
    }

    /// Runs `typhon update` of the Typhon in a file. Returns its status and its output.
    fn update(&self, typhon: &Path, args: &[&str], variables: &[(&str, &str)]) -> (Option<i32>, String) {
        let mut command = Command::new(typhon);
        command.arg("update").args(args);
        self.finish(command, "", variables)
    }

    fn finish(&self, mut command: Command, input: &str, variables: &[(&str, &str)]) -> (Option<i32>, String) {
        // Measuring the coverage needs this one.
        let counters = std::env::vars_os().filter(|(name, _)| name == "LLVM_PROFILE_FILE");
        command.env_clear().envs(counters).env("HOME", self.folder.join("home")).env("SHELL", "/bin/zsh");
        command.env("PATH", format!("{}/commands:{SYSTEM_PATH}", self.folder.display()));
        command.env("TYPHON_RELEASES", &self.address).envs(variables.iter().copied());
        command.current_dir(&self.folder).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut process = command.spawn().expect("it is there");
        // A shell that stops early doesn't read the rest.
        let _ = process.stdin.take().expect("it was just set up").write_all(input.as_bytes());
        let result = process.wait_with_output().expect("it ends");
        (result.status.code(), String::from_utf8([result.stdout, result.stderr].concat()).expect("it is text"))
    }

    fn installs(&self, variables: &[(&str, &str)]) -> String {
        let (code, text) = self.run(SCRIPT, variables);
        assert_eq!(code, Some(0), "{text}");
        assert_eq!(self.files(), [self.typhon()], "{text}");
        text
    }

    /// Expects that the script fails and leaves everything as it was.
    fn refuses(&self, variables: &[(&str, &str)], reason: &str) {
        self.fails(1, reason, || self.run(SCRIPT, variables));
    }

    /// Expects a failure that leaves everything as it was.
    fn fails(&self, status: i32, reason: &str, run: impl FnOnce() -> (Option<i32>, String)) {
        let before = (self.files(), fs::read(self.typhon()).ok());
        let (code, text) = run();
        assert_eq!(code, Some(status), "{text}");
        assert!(text.contains("error: ") && text.contains(reason), "{text}");
        assert!(before == (self.files(), fs::read(self.typhon()).ok()), "{text}");
    }

    /// All files in the home folder.
    fn files(&self) -> Vec<PathBuf> {
        let (mut files, mut folders) = (vec![], vec![self.folder.join("home")]);
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).expect("it exists") {
                let path = entry.expect("it is readable").path();
                if path.is_dir() { folders.push(path) } else { files.push(path) }
            }
        }
        files
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

/// Linux doesn't start a program while a process has it open for writing, and that includes the processes that other
/// tests start at this moment. So another program writes it.
fn write_program(file: &Path, text: &str) {
    let mut shell = Command::new("sh");
    shell.args(["-c", r#"printf %s "$1" >"$0" && chmod 755 "$0""#]).arg(file).arg(text);
    assert!(shell.status().expect("it starts").success());
}

/// Serves a folder until the tests end.
fn serve(folder: PathBuf) -> (String, Arc<AtomicUsize>) {
    let server = TcpListener::bind("127.0.0.1:0").expect("a port is free");
    let address = format!("http://{}", server.local_addr().expect("it has one"));
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    std::thread::spawn(move || {
        for mut stream in server.incoming().flatten() {
            count.fetch_add(1, Ordering::Relaxed);
            let lines = BufReader::new(&stream).lines().map_while(Result::ok);
            let request: Vec<String> = lines.take_while(|line| !line.is_empty()).collect();
            let path = request.first().and_then(|line| line.split(' ').nth(1)).unwrap_or("/");
            let file = fs::read(folder.join(&path[1..]));
            let status = if file.is_ok() { "200 OK" } else { "404 Not Found" };
            let body = file.unwrap_or_default();
            let head = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = stream.write_all(&[head.as_bytes(), &body].concat());
        }
    });
    (address, asked)
}

fn target() -> String {
    let system = if cfg!(target_os = "macos") { "apple-darwin" } else { "unknown-linux-gnu" };
    format!("{}-{system}", std::env::consts::ARCH)
}

#[test]
fn installs_the_program() {
    let place = Place::new("fresh");
    place.publish_file(VERSION, Path::new(env!("CARGO_BIN_EXE_typhon")), &target());
    let text = place.installs(&[]);
    assert!(text.contains("/.local/bin:$PATH\"' >> ~/.zshrc"), "{text}");
    assert!(text.ends_with("typhon run hello.py\n"), "{text}");
    let version = Command::new(place.typhon()).arg("--version").output().expect("it starts");
    assert_eq!(version.stdout, concat!("typhon ", env!("CARGO_PKG_VERSION"), "\n").as_bytes());
}

#[test]
fn takes_the_place_of_an_old_one() {
    let place = Place::new("update");
    place.publish(NEW, &target());
    place.keep_old();
    for _ in 0..2 {
        place.installs(&[]);
        assert_eq!(fs::read_to_string(place.typhon()).expect("it is there"), NEW);
    }
}

#[test]
fn takes_a_version_and_a_folder() {
    let place = Place::new("choice");
    place.publish(NEW, &target());
    let folder = place.folder.join("a folder");
    let version = concat!("v", env!("CARGO_PKG_VERSION"));
    let chosen = [("TYPHON_VERSION", version), ("TYPHON_INSTALL_DIR", folder.to_str().expect("it is text"))];
    let (code, text) = place.run(SCRIPT, &chosen);
    assert_eq!((code, place.files()), (Some(0), vec![]), "{text}");
    assert!(folder.join("typhon").exists(), "{text}");
    place.refuses(&[("TYPHON_VERSION", "9.9.9")], "there is no Typhon 9.9.9");
}

#[test]
fn knows_the_path() {
    let place = Place::new("path");
    place.publish(NEW, &target());
    for (shell, line) in [("/bin/bash", "~/.bash"), ("/usr/bin/fish", "fish_add_path "), ("", "~/.profile")] {
        let text = place.installs(&[("SHELL", shell)]);
        assert!(text.contains(line), "{text}");
    }
    let path = format!("{}/home/.local/bin:{SYSTEM_PATH}", place.folder.display());
    let text = place.installs(&[("PATH", &path)]);
    assert!(!text.contains("PATH") && !text.contains("another one"), "{text}");

    place.command("typhon", "echo typhon 0.0.1");
    let commands = place.folder.join("commands");
    let text = place.installs(&[("PATH", &format!("{}:{path}", commands.display()))]);
    assert!(text.contains(&format!("another one at {}/typhon", commands.display())), "{text}");
}

#[test]
fn refuses_what_is_damaged() {
    let place = Place::new("damaged");
    let archive = place.publish(NEW, &target());
    place.keep_old();
    let mut bytes = fs::read(&archive).expect("it is there");
    *bytes.last_mut().expect("it isn't empty") ^= 1;
    fs::write(&archive, bytes).expect("it can be written");
    place.refuses(&[], "the download is damaged");

    place.publish("#!/bin/sh\necho 'GLIBC_9.9 not found' >&2\nexit 1\n", &target());
    place.refuses(&[], "GLIBC_9.9 not found");
}

#[test]
fn says_what_is_missing() {
    let place = Place::new("missing");
    place.refuses(&[], "there is no release of Typhon yet");
    place.refuses(&[("TYPHON_RELEASES", "http://127.0.0.1:1")], "can't download http://127.0.0.1:1/");
    place.publish(NEW, "another-system");
    place.refuses(&[], "this release has nothing for");
}

#[test]
fn knows_other_systems() {
    let place = Place::new("systems");
    place.publish(NEW, "aarch64-apple-darwin");
    let pretend = |system: &str, processor: &str| {
        place.command("uname", &format!("[ $1 = -s ] && echo {system} || echo {processor}"));
    };
    place.command("sysctl", "exit 1");
    let others = [
        ("Darwin", "x86_64", "an Intel processor"),
        ("MINGW64_NT-10.0", "x86_64", "doesn't run on Windows"),
        ("Linux", "riscv64", "doesn't run on Linux with a processor of the kind riscv64"),
    ];
    for (system, processor, reason) in others {
        pretend(system, processor);
        place.refuses(&[], reason);
    }
    pretend("Linux", "x86_64");
    place.command("ldd", "echo 'musl libc (x86_64)' >&2; exit 1");
    place.refuses(&[], "This one has musl");

    pretend("Darwin", "x86_64");
    place.command("sysctl", "echo 1");
    place.installs(&[]);
}

#[test]
fn does_nothing_when_cut_off() {
    let place = Place::new("cut");
    place.publish(NEW, &target());
    let ends = SCRIPT.match_indices('\n').map(|(at, _)| at);
    for end in ends.filter(|end| end + 1 < SCRIPT.len()) {
        place.run(&SCRIPT[..end], &[]);
    }
    assert_eq!((place.asked.load(Ordering::Relaxed), place.files()), (0, vec![]));
}

#[test]
fn updates_itself() {
    let place = Place::new("itself");
    let typhon = place.keep_this();
    fs::set_permissions(&typhon, fs::Permissions::from_mode(0o700)).expect("it is ours");
    let link = place.folder.join("link");
    symlink(&typhon, &link).expect("it is new");
    place.publish_version("99.0.0", NEW, &target());

    let (code, text) = place.update(&link, &[], &[]);
    let lines = format!("Downloading Typhon 99.0.0 for {}\nUpdated Typhon {VERSION} to 99.0.0\n", target());
    assert_eq!((code, text), (Some(0), lines));
    assert_eq!(fs::read_to_string(&typhon).expect("it is there"), NEW);
    assert_eq!(fs::metadata(&typhon).expect("it is there").permissions().mode() & 0o777, 0o700);
    assert_eq!((fs::read_link(link).ok(), place.files()), (Some(typhon.clone()), vec![typhon]));
}

#[test]
fn updates_to_a_version() {
    let place = Place::new("version");
    let typhon = place.keep_this();
    place.publish_version("0.0.1", OLD, &target());
    place.publish(NEW, &target());
    place.fails(2, "there is no Typhon 9.9.9", || place.update(&typhon, &["9.9.9"], &[]));
    for wrong in ["../v0.0.1", "0.0.1 ", "{0,1}", "$(id)"] {
        place.fails(2, "is no version", || place.update(&typhon, &[wrong], &[]));
    }
    let (code, text) = place.update(&typhon, &[VERSION], &[]);
    assert_eq!((code, text), (Some(0), format!("Typhon {VERSION} is installed already\n")));

    let (code, text) = place.update(&typhon, &["v0.0.1"], &[]);
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(fs::read_to_string(&typhon).expect("it is there"), OLD);
}

#[test]
fn updates_only_to_a_newer_version() {
    let place = Place::new("newer");
    let typhon = place.keep_this();
    place.publish(NEW, &target());
    // A version in the environment is for the installer.
    let (code, text) = place.update(&typhon, &[], &[("TYPHON_VERSION", "0.0.1")]);
    assert_eq!((code, text), (Some(0), format!("Typhon {VERSION} is the newest version\n")));
    place.publish_version("0.0.1", OLD, &target());
    let (code, text) = place.update(&typhon, &[], &[]);
    assert_eq!((code, text), (Some(0), format!("Typhon {VERSION} stays, because the newest release is 0.0.1\n")));
    // Both only looked at the checksums.
    assert_eq!(place.asked.load(Ordering::Relaxed), 2);

    place.publish_version("0.10.0", OLD, &target());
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
fn settings_and_other_archives_change_nothing() {
    let place = Place::new("settings");
    let typhon = place.keep_this();
    let archive = place.publish_version("99.0.0", NEW, &target());
    let latest = place.folder.join("releases/latest/download/SHA256SUMS");
    let sums = fs::read_to_string(&latest).expect("it is there");
    let name = archive.file_name().and_then(|name| name.to_str()).expect("it is text");
    // Another program of the same release comes after it.
    let other = sums.replace(name, &name.replacen("typhon-", "typhon-tool-", 1));
    fs::write(latest, sums + &other).expect("it can be written");
    // This would write the headers of the answer into the file.
    fs::write(place.folder.join(".curlrc"), "include\n").expect("it can be written");
    let settings = [("CURL_HOME", place.folder.to_str().expect("it is text"))];
    let (code, text) = place.update(&typhon, &[], &settings);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.ends_with(&format!("Updated Typhon {VERSION} to 99.0.0\n")), "{text}");
}

#[test]
fn keeps_itself_if_an_update_fails() {
    let place = Place::new("fails");
    let typhon = place.keep_this();
    let archive = place.publish_version("99.0.0", NEW, &target());
    let folder = typhon.parent().expect("it has one");
    let allow = |mode| fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("it is ours");
    allow(0o555);
    // An administrator may write there all the same.
    if fs::write(folder.join("try"), "").is_err() {
        place.fails(2, "can't write into", || place.update(&typhon, &[], &[]));
    }
    allow(0o755);

    let mut bytes = fs::read(&archive).expect("it is there");
    *bytes.last_mut().expect("it isn't empty") ^= 1;
    fs::write(&archive, bytes).expect("it can be written");
    place.fails(2, "the download is damaged", || place.update(&typhon, &[], &[]));

    let nowhere = [("TYPHON_RELEASES", "http://127.0.0.1:1")];
    place.fails(2, "can't download http://127.0.0.1:1/", || place.update(&typhon, &[], &nowhere));
    let commands = place.folder.join("commands");
    let path = [("PATH", commands.to_str().expect("it is text"))];
    place.fails(2, "can't update Typhon: `sh`: ", || place.update(&typhon, &[], &path));
    symlink("/bin/sh", commands.join("sh")).expect("it is new");
    place.fails(2, "`curl` is missing", || place.update(&typhon, &[], &path));
}

#[test]
fn updates_only_what_is_its_own() {
    let place = Place::new("own");
    // Without a release, a mistake in here can't replace the program that all tests use.
    let built = Path::new(env!("CARGO_BIN_EXE_typhon"));
    place.fails(2, "was built with `cargo`", || place.update(built, &[], &[]));

    let typhon = place.keep_this();
    let list = place.folder.join("home/.local/.crates.toml");
    let entry = |name: &str| format!("[v1]\n\"{name} 0.1.1 (path+file:///code)\" = [\"{name}\"]\n");
    fs::write(&list, entry("typhon")).expect("it can be written");
    place.fails(2, "was built with `cargo`", || place.update(&typhon, &[], &[]));
    fs::write(&list, entry("typhoon")).expect("it can be written");
    place.fails(2, "there is no release", || place.update(&typhon, &[], &[]));

    let other = typhon.with_file_name("typhon-old");
    fs::rename(typhon, &other).expect("it is there");
    place.fails(2, "has another name than `typhon`", || place.update(&other, &[], &[]));
    place.fails(2, "`typhon update` has no `--now`", || place.update(&other, &["--now"], &[]));
}

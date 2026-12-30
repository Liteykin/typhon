//! Runs `scripts/install.sh` against a release on a local server.
//!
//! The archive of the release comes from `scripts/package.sh`, like that of a real one. Each test
//! has a server, a home folder, and commands that replace those of the system.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The root folder of the project.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SCRIPT: &str = include_str!("../../../scripts/install.sh");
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
        for part in ["home", "releases", "commands"] {
            fs::create_dir_all(folder.join(part)).expect("it can be made");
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

    /// Replaces a command of the system. `$1` is its first argument.
    fn command(&self, name: &str, script: &str) {
        write_program(&self.folder.join("commands").join(name), &format!("#!/bin/sh\n{script}\n"));
    }

    /// Makes a release from a program in a text. Returns its archive.
    fn publish(&self, program: &str, target: &str) -> PathBuf {
        let file = self.folder.join("program");
        write_program(&file, program);
        self.publish_file(&file, target)
    }

    fn publish_file(&self, program: &Path, target: &str) -> PathBuf {
        let folder = self.folder.join("releases/download").join(concat!("v", env!("CARGO_PKG_VERSION")));
        let mut package = Command::new("scripts/package.sh");
        let made = package.arg(program).arg(target).arg(&folder).current_dir(ROOT).output().expect("it starts");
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
        let mut shell = Command::new("sh");
        shell.env_clear().env("HOME", self.folder.join("home")).env("SHELL", "/bin/zsh");
        shell.env("PATH", format!("{}/commands:{SYSTEM_PATH}", self.folder.display()));
        shell.env("TYPHON_RELEASES", &self.address).envs(variables.iter().copied());
        shell.current_dir(&self.folder).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut shell = shell.spawn().expect("there is a shell");
        // A shell that stops early doesn't read the rest.
        let _ = shell.stdin.take().expect("it was just set up").write_all(script.as_bytes());
        let result = shell.wait_with_output().expect("it ends");
        (result.status.code(), String::from_utf8([result.stdout, result.stderr].concat()).expect("it is text"))
    }

    fn installs(&self, variables: &[(&str, &str)]) -> String {
        let (code, text) = self.run(SCRIPT, variables);
        assert_eq!(code, Some(0), "{text}");
        assert_eq!(self.files(), [self.typhon()], "{text}");
        text
    }

    /// Expects a failure that leaves everything as it was.
    fn refuses(&self, variables: &[(&str, &str)], reason: &str) {
        let before = (self.files(), fs::read(self.typhon()).ok());
        let (code, text) = self.run(SCRIPT, variables);
        assert_eq!(code, Some(1), "{text}");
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

fn write_program(file: &Path, text: &str) {
    fs::write(file, text).expect("it can be written");
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).expect("it is ours");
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
    place.publish_file(Path::new(env!("CARGO_BIN_EXE_typhon")), &target());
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

//! Tests where Typhon keeps compiled programs, which of them it runs again, and `typhon clean`.

use super::*;
use std::ffi::OsStr;
use std::fs;
use std::io::Read;
#[cfg(unix)]
use std::os::unix::fs::{PermissionsExt, symlink};
use std::process::Stdio;
use std::time::UNIX_EPOCH;

/// A folder with the home of a user in `home`, and a program in `project/src`.
struct Places(Temporary);

impl Places {
    fn new(name: &str) -> Places {
        let places = Places(Temporary::new(name));
        for folder in ["home", "project/src"] {
            fs::create_dir_all(places.path(folder)).expect("the folder can be made");
        }
        let functions = (0..40).map(|n| format!("def f{n}(x: int) -> int:\n    return x // {}\n\n\n", n + 5));
        places.write("project/src/main.py", &(functions.collect::<String>() + "print(f1(100) + f2(7))\n"));
        places
    }

    /// The same with a project around the program.
    fn with_project(name: &str) -> Places {
        let places = Places::new(name);
        places.write("project/pyproject.toml", "");
        places
    }

    fn path(&self, path: &str) -> PathBuf {
        self.0.0.join(path)
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.path(path)).expect("the file can be read")
    }

    fn write(&self, path: &str, text: &str) {
        fs::write(self.path(path), text).expect("the file can be written");
    }

    /// Changes the program, but not what it does.
    fn change(&self) {
        self.write("project/src/main.py", &(self.read("project/src/main.py") + "\n"));
    }

    /// The names in a folder, sorted. A result is `*`, because its name depends on the path of the program.
    fn names(&self, folder: &str) -> Vec<String> {
        let entries = fs::read_dir(self.path(folder)).into_iter().flatten();
        let names = entries.map(|entry| entry.expect("readable").file_name().into_string().expect("a text"));
        let mut names: Vec<_> = names.map(|name| if name.ends_with(".typhon") { "*".into() } else { name }).collect();
        names.sort();
        names
    }

    /// The only result in a folder.
    fn result(&self, folder: &str) -> PathBuf {
        let mut paths =
            fs::read_dir(self.path(folder)).expect("it exists").map(|entry| entry.expect("readable").path());
        paths.find(|path| path.extension().is_some_and(|ending| ending == "typhon")).expect("there is a result")
    }

    /// Puts a pipe there, which nobody ever writes into.
    #[cfg(unix)]
    fn pipe(&self, path: &Path) {
        fs::remove_file(path).expect("it exists");
        assert!(Command::new("mkfifo").arg(path).status().expect("it starts").success());
    }

    fn typhon(&self, folder: &str, args: &[&str]) -> Outcome {
        run_in(&self.path(folder), &mut self.command(env!("CARGO_BIN_EXE_typhon"), args))
    }

    /// Runs a copy of Typhon with its cache.
    fn command(&self, typhon: impl AsRef<OsStr>, args: &[&str]) -> Command {
        let mut command = Command::new(typhon);
        command.args(args).env("HOME", self.path("home")).env("TYPHON_CACHE_DIR", "").env("XDG_CACHE_HOME", "");
        command.env("LOCALAPPDATA", self.path("home/.cache"));
        command
    }

    /// Runs the program, which always has to work and to say nothing about the cache.
    fn run(&self) {
        let ours = self.typhon("project", &["run", "src/main.py"]);
        assert_eq!((&ours.out[..], &ours.err[..], ours.code), (ANSWER, "", Some(0)));
    }

    /// Whether a run uses the result in this folder. Otherwise, it makes a new one.
    fn uses(&self, folder: &str) -> bool {
        let result = self.result(folder);
        make_old(&result);
        self.run();
        is_old(&result)
    }
}

/// Gives a file a time that no new one has. Something else than a file stays as it is.
fn make_old(path: &Path) {
    if path.is_file() {
        let file = fs::File::options().write(true).open(path).expect("the file can be written");
        file.set_modified(UNIX_EPOCH).expect("it can be older");
    }
}

fn is_old(path: &Path) -> bool {
    fs::metadata(path).and_then(|about| about.modified()).expect("it exists") == UNIX_EPOCH
}

/// What the program prints.
const ANSWER: &str = if cfg!(windows) { "17\r\n" } else { "17\n" };

/// Where results are without a project.
const GLOBAL: &str = "home/.cache/typhon";
/// Where they are in a project.
const OWN: &str = "project/.typhon_cache";

#[test]
fn the_cache_changes_nothing_but_time() {
    let (file, folder) = (Temporary::new("cache.py"), Temporary::new("cache"));
    let ours = || run(typhon().arg("run").arg(&file.0).env("TYPHON_CACHE_DIR", &folder.0));
    let program = |change: &str| {
        let functions = (0..40).map(|n| format!("def f{n}(x: int) -> int:\n    return x // {}\n\n", n % 41 + 5));
        functions.collect::<String>()
            + &format!("print(f1(100) + f2(7) {change})\nfor n in [1, 82]:\n    print([7][f36(n)])\n")
    };
    for change in ["", "+ f3(1000)", "", "- f4(-3)"] {
        file.write(&program(change));
        let theirs = run_python(&file.0);
        // The first run compiles, and the second one finds everything in the cache, including
        // tracebacks.
        for _ in 0..2 {
            let ours = ours();
            assert_eq!((&ours.out, ours.code), (&theirs.out, theirs.code), "{}", ours.err);
            assert_eq!(traceback(&ours.err).last(), traceback(&theirs.err).last());
        }
    }
    let kept = fs::read_dir(folder.0.join("typhon")).expect("it was made").map(|entry| entry.expect("readable").path());
    assert_eq!(kept.filter(|path| path.extension().is_some_and(|ending| ending == "typhon")).count(), 1);
}

#[test]
fn results_go_into_the_nearest_project() {
    let places = Places::new("places");
    places.run();
    assert_eq!(places.names(GLOBAL), ["*", ".gitignore", "CACHEDIR.TAG", "typhon.key"]);
    assert!(places.uses(GLOBAL));
    for (folder, sign) in [("", ".git"), ("project/", "pyproject.toml"), ("project/src/", ".git")] {
        places.write(&format!("{folder}{sign}"), "");
        let folder = format!("{folder}.typhon_cache");
        // The result in the other place is as good, until the program changes.
        places.run();
        assert!(!places.path(&folder).exists());
        places.change();
        places.run();
        assert_eq!(places.names(&folder), ["*", ".gitignore", "CACHEDIR.TAG"]);
        assert!(places.uses(&folder));
    }
    assert_eq!(places.read(".typhon_cache/.gitignore"), "*\n");
    let tag = places.read(".typhon_cache/CACHEDIR.TAG");
    assert!(tag.starts_with("Signature: 8a477f597d28d172789f06886806bc55\n"), "{tag}");
}

#[test]
fn variables_say_where_results_go() {
    let places = Places::with_project("variables");
    let run = |variable: &str, value: PathBuf| {
        let mut command = places.command(env!("CARGO_BIN_EXE_typhon"), &["run", "src/main.py"]);
        let ours = run_in(&places.path("project"), command.env(variable, value));
        assert_eq!((&ours.out[..], &ours.err[..], ours.code), (ANSWER, "", Some(0)));
    };
    // Without a place for the key, there is no result either.
    let (usual, other) = if cfg!(windows) { ("LOCALAPPDATA", "LOCALAPPDATA") } else { ("HOME", "XDG_CACHE_HOME") };
    run(usual, PathBuf::new());
    run("TYPHON_CACHE_DIR", places.path("chosen"));
    assert!(!places.path(OWN).exists());
    let with_key = [".gitignore", "CACHEDIR.TAG", "typhon.key"];
    let (chosen, key) = if cfg!(windows) { (&with_key[..2], GLOBAL) } else { (&with_key[..], "chosen/typhon") };
    assert_eq!(places.names("chosen/typhon"), [&["*"], chosen].concat());
    assert!(places.path(key).join("typhon.key").exists());
    run(other, places.path("caches"));
    assert_eq!(places.names("caches/typhon"), with_key);
    assert_eq!(places.names(OWN), ["*", ".gitignore", "CACHEDIR.TAG"]);
    // A relative folder could have come with the project, and the key in it too.
    let relative = ["relative", r"\relative", "C:relative"];
    for folder in &relative[..if cfg!(windows) { 3 } else { 1 }] {
        for variable in [usual, "TYPHON_CACHE_DIR", other] {
            run(variable, folder.into());
        }
        assert!(!places.path("project").join(folder).exists());
    }
}

/// The same module can be in two places, while the program and the path to look for imports are the same.
#[test]
fn a_result_knows_where_its_modules_are() {
    let places = Places::new("modules");
    places.write(
        "project/src/main.py",
        &(places.read("project/src/main.py") + "import helper\nprint(helper.__file__)\n"),
    );
    let program = places.path("project/src/main.py");
    for folder in ["a", "b", "a"] {
        fs::create_dir_all(places.path(folder).join("lib")).expect("the folder can be made");
        places.write(&format!("{folder}/lib/helper.py"), "");
        let ours = run_in(
            &places.path(folder),
            places.command(typhon().get_program(), &["run"]).arg(&program).env("PYTHONPATH", "lib"),
        );
        let theirs = run_in(&places.path(folder), python().arg(&program).env("PYTHONPATH", "lib"));
        assert_eq!((ours.out, ours.code), (theirs.out, theirs.code), "{}", ours.err);
    }
}

/// Somebody can choose a folder where other files are, even with names that look like those of Typhon.
#[test]
fn files_of_others_stay() {
    let places = Places::with_project("others");
    let digits = "d41d8cd98f00b204e9800998ecf8427e";
    let others =
        ["key", "key.pem", "typhon.key.pem", ".gitignore", digits, &format!("{digits}.jpg"), &format!("{digits}.iso")];
    for folder in ["chosen", "chosen/typhon"] {
        fs::create_dir(places.path(folder)).expect("the folder can be made");
        for name in others {
            places.write(&format!("{folder}/{name}"), "*\n!.gitignore\n");
        }
        // Large enough that a result would have to make room.
        let large = fs::File::options().write(true).open(places.path(folder).join(others[6]));
        large.and_then(|file| file.set_len(200_000_000)).expect("it can grow");
    }
    let chosen = places.path("chosen");
    let typhon = |args: &[&str]| {
        let mut command = places.command(env!("CARGO_BIN_EXE_typhon"), args);
        let ours = run_in(&places.path("project"), command.env("TYPHON_CACHE_DIR", &chosen));
        assert_eq!((&ours.err[..], ours.code), ("", Some(0)));
        ours.out
    };
    assert_eq!(typhon(&["run", "src/main.py"]), ANSWER);
    assert_eq!(
        typhon(&["clean"]),
        "There is nothing to remove in this project. `typhon clean --all` also looks outside of it\n"
    );
    assert!(typhon(&["clean", "--all"]).starts_with("Removed "));
    let mut expected = others.map(String::from).to_vec();
    for (folder, new) in [("chosen", "typhon"), ("chosen/typhon", "CACHEDIR.TAG")] {
        expected.push(new.into());
        expected.sort();
        assert_eq!(places.names(folder), expected);
        expected.retain(|name| name != new);
        assert!(others[..6].iter().all(|name| places.read(&format!("{folder}/{name}")) == "*\n!.gitignore\n"));
    }
}

#[test]
fn a_project_without_room_for_results_works_too() {
    let places = Places::with_project("no-room");
    let elsewhere = places.path("elsewhere");
    fs::create_dir(&elsewhere).expect("the folder can be made");
    // A file, a link to another folder, a folder that can't be changed, and one where the result should be.
    let ways: &[&dyn Fn(&Path)] = &[
        &|own| fs::write(own, "").expect("the file can be written"),
        #[cfg(unix)]
        &|own| symlink(&elsewhere, own).expect("the link can be made"),
        #[cfg(unix)]
        &|own| {
            fs::create_dir(own).expect("the folder can be made");
            fs::set_permissions(own, fs::Permissions::from_mode(0o500)).expect("it is ours");
        },
        &|own| {
            let name = places.result(GLOBAL).file_name().expect("it has a name").to_os_string();
            fs::create_dir_all(own.join(name)).expect("the folder can be made");
        },
    ];
    for way in ways {
        let own = places.path(OWN);
        let _ = fs::remove_file(&own).or_else(|_| fs::remove_dir(&own));
        way(&own);
        places.change();
        places.run();
        assert!(places.uses(GLOBAL));
    }
    assert!(places.names("elsewhere").is_empty());
    // Nothing is left of the attempt.
    assert_eq!(places.names(OWN), ["*", ".gitignore", "CACHEDIR.TAG"]);
    // Nothing can be kept anywhere.
    fs::remove_dir_all(places.path("home")).expect("it exists");
    places.write("home", "");
    places.run();
}

/// What is kept gets run, so it has to be from this user and unchanged.
#[test]
fn only_own_results_are_run() {
    let places = Places::with_project("own");
    let key = places.path(GLOBAL).join("typhon.key");
    type Way<'a> = (&'a str, &'a dyn Fn(&Path));
    let ways: &[Way] = &[
        ("it came with the project", &|_| fs::remove_file(&key).expect("it exists")),
        #[cfg(unix)]
        ("others can read the key", &|_| {
            fs::set_permissions(&key, fs::Permissions::from_mode(0o644)).expect("it can be changed");
        }),
        ("it is short", &|result| fs::write(result, "short").expect("it can be written")),
        ("half of it is missing", &|result| {
            let bytes = fs::read(result).expect("it can be read");
            fs::write(result, &bytes[..bytes.len() / 2]).expect("it can be written");
        }),
        #[cfg(unix)]
        ("it is a pipe", &|result| places.pipe(result)),
        ("it was changed", &|result| {
            let mut bytes = fs::read(result).expect("it can be read");
            let middle = bytes.len() / 2;
            bytes[middle] ^= 1;
            fs::write(result, bytes).expect("it can be written");
        }),
    ];
    places.run();
    for (what, way) in ways {
        assert!(places.uses(OWN), "{what}");
        way(&places.result(OWN));
        assert!(!places.uses(OWN), "{what}");
    }
}

/// With `sudo`, the home folder can be the one of another user, whose results need the key that is there.
#[cfg(unix)]
#[test]
fn a_key_of_somebody_else_stays() {
    let places = Places::with_project("sudo");
    places.run();
    let key = places.path(GLOBAL).join("typhon.key");
    fs::remove_file(&key).expect("it exists");
    // Everywhere, this file belongs to the administrator.
    symlink("/bin/sh", &key).expect("the link can be made");
    assert!(places.uses(OWN));
    assert!(key.is_symlink());
}

/// An update can replace Typhon while a program runs. What is kept after that still belongs to the build
/// that made it, and not to the one that is there now.
#[test]
fn a_result_belongs_to_its_build() {
    let places = Places::with_project("replaced");
    // The number outgrows 64 bits, so Typhon writes the result again when the program has ended.
    let grows = "import sys\n\nsys.stdout.flush()\nsys.stdin.readline()\nnumber = 1\nfor n in range(50):\n    \
                 number *= 3\nif number < 0:\n    print(number)\n";
    places.write("project/src/main.py", &(places.read("project/src/main.py") + grows));
    let replaced = places.path(&format!("typhon{EXE_SUFFIX}"));
    let typhon = env!("CARGO_BIN_EXE_typhon");
    // Linux starts no file that is open for writing. If the test copied it itself, a program that another test
    // starts at that moment would have it open for a short time.
    let is_copied = if cfg!(windows) {
        fs::copy(typhon, &replaced).is_ok()
    } else {
        Command::new("cp").arg(typhon).arg(&replaced).status().expect("it starts").success()
    };
    assert!(is_copied);
    let mut command = places.command(&replaced, &["run", "src/main.py"]);
    command.current_dir(places.path("project")).stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut running = command.spawn().expect("Typhon starts");
    // The program runs as soon as it prints something.
    running.stdout.take().expect("it is a pipe").read_exact(&mut [0; ANSWER.len()]).expect("it prints a number");
    make_old(&places.result(OWN));
    // Windows doesn't delete a program while it runs, but gives it another name.
    fs::rename(&replaced, places.path("old")).expect("it exists");
    fs::write(&replaced, "another build").expect("the file can be written");
    assert!(running.wait().expect("it ends").success());
    assert!(!is_old(&places.result(OWN)));
    assert!(places.uses(OWN));
}

#[test]
fn clean_deletes_what_typhon_wrote() {
    let places = Places::with_project("clean");
    let clean = |folder: &str, args: &[&str]| places.typhon(folder, &[&["clean"], args].concat());
    let nothing = |outcome: Outcome| {
        assert!(outcome.out.starts_with("There is nothing to remove"), "{}", outcome.out);
        assert_eq!((&outcome.err[..], outcome.code), ("", Some(0)));
    };
    let refused = |outcome: Outcome, why: &str| {
        assert_eq!((&outcome.out[..], outcome.code), ("", Some(2)));
        assert!(outcome.err.contains(why), "{}", outcome.err);
    };
    nothing(clean("project", &[]));
    places.run();
    let size = |path: PathBuf| fs::metadata(path).expect("it exists").len();
    let expected = format!("Removed {} KB from .typhon_cache\n", size(places.result(OWN)).div_ceil(1000));
    assert_eq!(clean("project", &[]).out, expected);
    assert!(!places.path(OWN).exists());
    // Nothing can be deleted from a folder that can't be changed or read.
    places.run();
    #[cfg(unix)]
    for mode in [0o500, 0o000, 0o700] {
        fs::set_permissions(places.path(OWN), fs::Permissions::from_mode(mode)).expect("it is ours");
        if mode != 0o700 {
            refused(clean("project", &[]), "can't empty `.typhon_cache`: Permission denied");
        }
    }
    // From a file in the project, and also what belongs to no project.
    places.run();
    let cleaned = clean("project/src", &["main.py", "--all"]);
    let removed: Vec<_> =
        cleaned.out.lines().map(|line| line.rsplit_once(['/', '\\', ' ']).expect("it has a path").1).collect();
    assert_eq!((removed, cleaned.code), (vec!["typhon", ".typhon_cache"], Some(0)));
    assert!(!places.path(OWN).exists() && !places.path(GLOBAL).exists());
    nothing(clean("project", &["--all"]));
    // Files of others stay.
    places.run();
    places.write(&format!("{OWN}/notes.txt"), "");
    assert_eq!(clean("project", &[]).code, Some(0));
    assert_eq!(places.names(OWN), [".gitignore", "CACHEDIR.TAG", "notes.txt"]);
    refused(clean("project", &["missing"]), "can't read `missing`");
    refused(clean("home", &[]), "no project around `.` keeps results");
}

/// An archive can bring a pipe, and a computer can lose its power in the middle of a file.
#[test]
fn clean_needs_no_tag() {
    let places = Places::with_project("tag");
    let tag = places.path(OWN).join("CACHEDIR.TAG");
    let ways: &[&dyn Fn()] = &[
        #[cfg(unix)]
        &|| places.pipe(&tag),
        &|| fs::write(&tag, "Signature: 8a4").expect("it can be written"),
    ];
    for way in ways {
        places.run();
        way();
        assert!(places.uses(OWN));
        let cleaned = places.typhon("project", &["clean"]);
        assert_eq!((&cleaned.err[..], cleaned.code), ("", Some(0)));
        // What Typhon hasn't written like this isn't from Typhon.
        assert_eq!(places.names(OWN), [".gitignore", "CACHEDIR.TAG"]);
        fs::remove_file(&tag).expect("it exists");
    }
}

/// One folder can be meant twice.
#[test]
fn the_folder_of_the_user_can_be_in_the_project() {
    let places = Places::with_project("twice");
    places.run();
    for args in [&["run", "src/main.py"][..], &["clean", "--all"]] {
        let mut command = places.command(env!("CARGO_BIN_EXE_typhon"), args);
        let ours = run_in(&places.path("project"), command.env("TYPHON_CACHE_DIR", places.path(OWN)));
        assert_eq!((&ours.err[..], ours.code), ("", Some(0)));
    }
    assert!(!places.path(OWN).exists());
}

/// Typhon 0.1 named its files with 32 digits and nothing else, but each has a checksum of its content.
#[test]
fn clean_deletes_programs_of_typhon_0_1() {
    let places = Places::new("before");
    let (kept, other) = (format!("{:032x}", 1), format!("{:032x}", 2));
    fs::create_dir_all(places.path(GLOBAL)).expect("the folder can be made");
    // 0.1.1 has computed this checksum.
    let sum = 0x134D_7CDF_A6BA_59BF_2F0B_FA9A_83A2_5A01_u128.to_le_bytes();
    let old = |program: &[u8]| [&[7; 32], &sum[..], program].concat();
    fs::write(places.path(GLOBAL).join(&kept), old(b"a program")).expect("it can be written");
    assert_eq!(places.typhon("home", &["clean", "--all"]).code, Some(0));
    assert!(!places.path(GLOBAL).exists());
    fs::create_dir(places.path(GLOBAL)).expect("the folder can be made");
    fs::write(places.path(GLOBAL).join(&other), old(b"a picture")).expect("it can be written");
    assert_eq!(places.typhon("home", &["clean", "--all"]).code, Some(0));
    assert_eq!(places.names(GLOBAL), [other]);
}

#[test]
fn several_processes_share_a_folder() {
    let places = &Places::with_project("several");
    std::thread::scope(|scope| {
        for number in 0..3 {
            let name = format!("src/{number}.py");
            places.write(&format!("project/{name}"), &places.read("project/src/main.py"));
            scope.spawn(move || {
                for _ in 0..20 {
                    let ours = places.typhon("project", &["run", &name]);
                    assert_eq!((&ours.out[..], &ours.err[..], ours.code), (ANSWER, "", Some(0)));
                }
            });
            scope.spawn(|| {
                for _ in 0..20 {
                    let cleaned = places.typhon("project", &["clean", "--all"]);
                    assert_eq!((&cleaned.err[..], cleaned.code), ("", Some(0)));
                }
            });
        }
    });
}

#[test]
fn check_leaves_results_out() {
    let places = Places::with_project("left-out");
    places.run();
    places.write(&format!("{OWN}/wrong.py"), "x: int = ''\n");
    let checked = places.typhon("project", &["check", "."]);
    assert_eq!(checked.out, ".: no problems in 1 file\n");
}

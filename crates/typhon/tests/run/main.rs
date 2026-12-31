//! Runs the tests in `tests/` on Typhon, and on CPython where its behavior is the reference.
//!
//! - `programs/`  must behave the same and succeed
//! - `failures/`  must raise the same exception at the same place
//! - `files/`     must behave the same with arguments and the input in the `.in` file, and leave
//!   the same files behind
//! - `console/`   must behave the same at a console of Windows, with the keys in the `.in` file
//! - `unittest/`  must report the same
//! - `options/`   must do the same with a variable for Python
//! - `folders/`   must find the same modules in `PYTHONPATH`
//! - `errors/`    must be rejected with exactly the message in the `.txt` file
//! - `strict/`    must be accepted in strict mode, or rejected with the message in the `.txt` file
//! - `typing/`    has no types, and must get exactly those in the `.txt` file
//! - `fixing/`    must be changed as the `.txt` file says
//! - `answers/`   must be explained by `why` and `show` with exactly the `.txt` file
//! - `growth/`    must not need more work for each part when there are many of them
//!
//! A test is a file, or a folder with several files around its `main.py`. All other folders only
//! sort the tests by topic. A test with a line that starts with `# Only on Unix:` is left out on
//! Windows, and the line says why.
//!
//! `BLESS=1 cargo test` rewrites the expected texts. Read the changes before keeping them.

mod building;
mod caching;
#[cfg(windows)]
mod consoles;
mod growth;
mod messages;
mod optimized;
mod programs;
mod stops;
mod typing;

use std::env::consts::EXE_SUFFIX;
use std::ffi::OsStr;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The root folder of the project. All paths start here.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

struct Outcome {
    out: String,
    err: String,
    code: Option<i32>,
}

const TYPHON: &str = env!("CARGO_BIN_EXE_typhon");

/// A program that can't open a page in the browser of whoever runs the tests.
fn program(path: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(path);
    command.env("BROWSER", "true");
    command
}

/// Typhon without its cache, which has a test of its own.
fn typhon() -> Command {
    let mut command = program(TYPHON);
    // This is a file, so nothing can be kept in it.
    command.env("TYPHON_CACHE_DIR", TYPHON);
    command
}

fn python() -> Command {
    program(std::env::var("TYPHON_PYTHON").unwrap_or("python3".into()))
}

fn run(command: &mut Command) -> Outcome {
    run_in(Path::new(ROOT), command)
}

fn run_in(folder: &Path, command: &mut Command) -> Outcome {
    let result = command.current_dir(folder).output().expect("the program starts");
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).expect("output is UTF-8");
    Outcome { out: text(result.stdout), err: text(result.stderr), code: result.status.code() }
}

/// The text that `clang` gets for a program. What stands in for `clang` here is a script, which
/// Windows doesn't start.
#[cfg(unix)]
fn text_for_clang(file: &Path) -> String {
    let path = std::env::var("PATH").expect("there is one");
    let mut build = typhon();
    build.env("PATH", format!("{ROOT}/tests/support/echo:{path}")).args(["build", "--emit", "asm"]);
    let done = run(build.arg(file));
    assert_eq!(done.code, Some(0), "{}", done.err);
    assert!(done.out.contains("unnamed_addr"), "this isn't the text for `clang`");
    done.out
}

fn run_typhon(command: &str, file: &Path) -> Outcome {
    run(typhon().arg(command).arg(file))
}

fn run_python(file: &Path) -> Outcome {
    run(python().arg(file))
}

/// The full path of a file in the project.
fn full(file: &Path) -> PathBuf {
    let path = std::fs::canonicalize(Path::new(ROOT).join(file)).expect("it exists");
    // Windows starts it with characters that nobody writes.
    path.to_str().and_then(|path| path.strip_prefix(r"\\?\")).map(PathBuf::from).unwrap_or(path)
}

fn build(file: &Path, output: &Path) {
    let built = run(typhon().arg("build").arg(file).arg("-o").arg(output));
    assert_eq!(built.code, Some(0), "{}: {}", file.display(), built.err);
}

fn build_and_run(file: &Path, output: &Path) -> Outcome {
    build(file, output);
    run(&mut program(output))
}

/// All tests in a folder, sorted.
fn all_files(folder: &str) -> Vec<PathBuf> {
    let mut found = vec![];
    add_files(folder, &mut found);
    assert!(!found.is_empty(), "no tests in {folder}");
    // The first line of a file can say that the others don't have what it uses, and why.
    let others = if cfg!(windows) { "# Only on Unix: " } else { "# Only on Windows: " };
    found.retain(|file| !std::fs::read_to_string(full(file)).expect("tests are text").starts_with(others));
    found.sort();
    found
}

/// The tests in a folder that have to run here. These are all of them, unless the environment has one of these:
///
/// - `ONLY="tests/typing tests/programs/lists"` has the folders to test
/// - `PART=2/3` is for the second of three computers that share the work
fn files(folder: &str) -> Vec<PathBuf> {
    let mut found = all_files(folder);
    if let Some(only) = std::env::var("ONLY").ok().filter(|only| !only.is_empty()) {
        let only: Vec<&str> = only.split(' ').collect();
        assert!(only.iter().all(|folder| Path::new(ROOT).join(folder).is_dir()), "not all of these exist: {only:?}");
        found.retain(|file| only.iter().any(|folder| file.starts_with(folder)));
    }
    if let Ok(part) = std::env::var("PART") {
        let numbers = part.split_once('/').and_then(|(part, all)| Some((part.parse().ok()?, all.parse().ok()?)));
        let Some((part @ 1.., all)) = numbers.filter(|(part, all): &(u64, u64)| part <= all) else {
            panic!("`PART` has to be like 2/3, and this is {part}")
        };
        // Only the name decides, so a new test doesn't move the others to another computer.
        let hasher = BuildHasherDefault::<DefaultHasher>::default();
        found.retain(|file| hasher.hash_one(file.to_str()) % all == part - 1);
    }
    found
}

fn add_files(folder: &str, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(Path::new(ROOT).join(folder)).expect("the folder exists") {
        let entry = entry.expect("the entry is readable");
        // The messages have the paths as they are written here, so they look the same everywhere.
        let (path, full) = (format!("{folder}/{}", entry.file_name().display()), entry.path());
        if full.join("main.py").is_file() {
            found.push(format!("{path}/main.py").into());
        } else if full.is_dir() && !full.ends_with("__pycache__") {
            add_files(&path, found);
        } else if path.ends_with(".py") {
            found.push(path.into());
        }
    }
}

/// Calls `check` with every file, several at a time. The environment variable `JOBS` says how many.
/// A file that fails doesn't keep the others from being checked.
fn each(files: Vec<PathBuf>, check: impl Fn(&Path) + Sync) {
    let jobs = std::env::var("JOBS").ok().and_then(|jobs| jobs.parse().ok()).unwrap_or(4);
    let (check, next, failed) = (&check, &AtomicUsize::new(0), &AtomicUsize::new(0));
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if catch_unwind(AssertUnwindSafe(|| check(file))).is_err() {
                        failed.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    let failed = failed.load(Ordering::Relaxed);
    assert_eq!(failed, 0, "{failed} of {} tests failed", files.len());
}

/// A file or folder outside of the project that is deleted after the test.
struct Temporary(PathBuf);

impl Temporary {
    fn new(name: &str) -> Temporary {
        Temporary(std::env::temp_dir().join(format!("typhon-test-{}-{name}", std::process::id())))
    }

    /// A path for a program that a test builds.
    fn program(name: &str) -> Temporary {
        Temporary::new(&format!("{name}{EXE_SUFFIX}"))
    }

    /// A path for one test. The kind is part of its name because tests in several folders can have
    /// the same name.
    fn of(kind: &str, file: &Path) -> Temporary {
        Temporary::new(&format!("{kind}-{}", file.to_string_lossy().replace(['/', '\\', ':'], "-")))
    }

    fn write(&self, text: &str) {
        std::fs::write(&self.0, text).expect("the file can be written");
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copy_all(from: &Path, to: &Path) {
    if !from.is_dir() {
        std::fs::copy(from, to).expect("the file can be copied");
        return;
    }
    std::fs::create_dir_all(to).expect("the folder can be made");
    for entry in std::fs::read_dir(from).expect("the folder exists") {
        let path = entry.expect("the entry is readable").path();
        if !path.ends_with("__pycache__") {
            copy_all(&path, &to.join(path.file_name().expect("it has a name")));
        }
    }
}

/// Compares a text with the expected one in the `.txt` file.
fn matches_file(file: &Path, text: &str) {
    let text = &with_slashes(text, &file.parent().expect("it is in a folder").to_string_lossy());
    let expected = Path::new(ROOT).join(file.with_extension("txt"));
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&expected, text).expect("the file can be written");
    }
    let expected = std::fs::read_to_string(&expected).unwrap_or_default();
    // Other processors have machine code of other sizes.
    let same = |text: &str| if cfg!(target_arch = "aarch64") { text.to_string() } else { without_size(text) };
    assert_eq!(same(text), same(&expected), "{} is explained differently", file.display());
}

/// A message with `/` in the paths of files in this folder, as the expected texts have it.
fn with_slashes(text: &str, folder: &str) -> String {
    let (start, others) = text.split_once(folder).unwrap_or((text, ""));
    let slashes = |rest: &str| {
        let (path, after) = rest.split_at(rest.find(".py").unwrap_or(0));
        [folder, &path.replace('\\', "/"), after].concat()
    };
    if others.is_empty() {
        text.into()
    } else {
        start.to_string() + &others.split(folder).map(slashes).collect::<String>()
    }
}

/// A message without the sizes of machine code, which come right before the word "bytes".
fn without_size(text: &str) -> String {
    let parts: Vec<&str> = text.split(" bytes").collect();
    let parts: Vec<&str> = parts.iter().map(|part| part.trim_end_matches(|c: char| c.is_ascii_digit())).collect();
    parts.join(" bytes")
}

/// A traceback without the frames in Python's own files and without addresses, which Typhon's
/// tracebacks don't have.
fn traceback(err: &str) -> Vec<&str> {
    let mut is_own = false;
    let is_theirs = |line: &str| {
        let line = line.replace('\\', "/");
        ["/contextlib.py", "/enum.py", "/functools.py", "/timeit.py", "/asyncio/"]
            .iter()
            .any(|file| line.contains(file))
    };
    let is_ours = |line: &&str| {
        let inside = line.trim_start_matches([' ', '|']);
        let is_code = line.strip_prefix("  | ").unwrap_or(line).starts_with("    ") && !inside.starts_with("File ");
        is_own = is_own && is_code || is_theirs(line);
        !is_own
    };
    let without_address = |line: &'_ str| line.split_once(" at 0x").map_or(line, |(start, _)| start).len();
    err.lines().filter(is_ours).map(|line| line[..without_address(line)].trim_end_matches(">:")).collect()
}

#[test]
fn reference_is_python_3_15() {
    let version = run(python().arg("--version")).out;
    assert!(version.starts_with("Python 3.15"), "Typhon is defined by CPython 3.15, but this is {version}");
}

//! `typhon check --fix` changes programs without changing what they do.

use super::*;

/// Fixes a test. The `.txt` file has the changes, and the program still does the same on Python. If
/// nothing is left to do, it also does the same on Typhon.
fn check_changes(file: &Path) {
    let name = file.display();
    // `main.py` stands for the whole folder.
    let is_folder = file.ends_with("main.py");
    let what = if is_folder { file.parent().expect("it is in one") } else { file };
    let shown = run(typhon().args(["check", "--diff"]).arg(what));
    matches_file(file, &format!("{}\n{}", shown.out, shown.err));
    let copy = Temporary::of("fixed", file);
    copy_all(&Path::new(ROOT).join(what), &copy.0);
    let first = if is_folder { copy.0.join("main.py") } else { copy.0.clone() };
    let change = || {
        let code = run(typhon().args(["check", "--fix"]).arg(&copy.0)).code;
        (code, std::fs::read_to_string(&first).expect("it is still there"))
    };
    let before = run_python(&first);
    let changed = change();
    let after = run_python(&first);
    assert_eq!((&before.out, before.code), (&after.out, after.code), "{name} does something else");
    if changed.0 == Some(0) {
        let ours = run_typhon("run", &first);
        assert_eq!((&ours.out, ours.code), (&after.out, after.code), "{name}: {}", ours.err);
    }
    assert_eq!(change(), changed, "{name} changes a second time");
}

#[test]
fn types_are_found() {
    for file in files("tests/typing") {
        check_changes(&file);
    }
}

/// `typhon check --fix` makes all changes that can't break a program, and no other ones.
#[test]
fn safe_changes_are_made() {
    for file in files("tests/fixing") {
        check_changes(&file);
    }
}

/// A program without types runs as it is, or is rejected if some of them can't be found.
#[test]
fn programs_run_without_types() {
    let refused = AtomicUsize::new(0);
    each(files("tests/typing"), |file| {
        let ours = run_typhon("run", file);
        if ours.code == Some(2) && ours.err.contains("error[E") {
            // A program that works with the types in the file also works without them.
            let is_left = std::fs::read_to_string(Path::new(ROOT).join(file.with_extension("txt")));
            assert!(is_left.is_ok_and(|text| text.contains("error[E")), "{}: {}", file.display(), ours.err);
            refused.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let python = run_python(file);
        assert_eq!((&ours.out, ours.code), (&python.out, python.code), "{}: {}", file.display(), ours.err);
        assert_eq!(traceback(&ours.err), traceback(&python.err), "{}", file.display());
    });
    assert!(refused.into_inner() <= files("tests/typing").len() / 3, "most of them work");
}

/// Finished programs stay as they are, and no mistake in a program makes the search for types fail.
#[test]
fn types_fit_any_program() {
    let types = |file: &Path| run(typhon().args(["check", "--diff"]).arg(file));
    each(files("tests/programs"), |file| {
        let shown = types(file);
        assert_eq!(shown.code, Some(0), "{}: {}", file.display(), shown.err);
        assert!(!shown.out.contains("+++"), "{} changes:\n{}", file.display(), shown.out);
    });
    each(files("tests/errors"), |file| {
        let shown = types(file);
        assert!(matches!(shown.code, Some(0 | 2)), "{}: {}", file.display(), shown.err);
    });
}

/// Here a round makes functions although no other one is needed for that.
#[test]
fn types_fit_a_folder_that_is_not_finished() {
    let folder = Temporary::new("unfinished");
    let package = folder.0.join("parts");
    std::fs::create_dir_all(&package).expect("the folder can be made");
    let files = [
        (
            "table.py",
            "class Table:
    def __init__(self) -> None:
        self.size = size
        self.values = [None] * self.size

    def put(self, key, data) -> None:
        for value in [value for value in self.values if value is not None]:
            self.insert(value)

    def insert(self, data) -> None:
        if self.values[key] is None:
            self.put(key, data)
",
        ),
        (
            "linked.py",
            "from collections import deque
from .table import Table

class LinkedTable(Table):
    def put(self, key, data) -> None:
        self.values[key] = deque() if self.values[key] is None else self.values[key]
        self.values[key].appendleft(data)
",
        ),
        ("__init__.py", ""),
        ("sums.py", "from hashlib import md5, sha256\n"),
        (
            "try_it.py",
            "def run(obj, fun, *args):
    try:
@mark.parametrize(
    [
    ],
)
def try_all(operations) -> None:
    mine = HashMap(size=4)
    other = {}
    for _, (fun, *args) in enumerate(operations):
        a, b = run(mine, fun, *args)
        c, d = run(other, fun, *args)
",
        ),
    ];
    for (name, text) in files {
        std::fs::write(package.join(name), text).expect("the file can be written");
    }
    let shown = run(typhon().args(["check", "--diff"]).arg(&package));
    assert_eq!(shown.code, Some(2), "{}", shown.err);
    assert!(shown.out.contains("deque["), "{}", shown.out);
}

/// A tuple with an `Any` in it reaches an `Any` here, so its type could grow in each round.
#[test]
fn types_that_grow_come_to_an_end() {
    let file = Temporary::new("growing.py");
    file.write(
        r#"import hashlib
import json
def digest(path):
    return hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
def normalize(parameters, reference, options):
    output = {}
    for parameter in parameters:
                raise ValueError(f"{name} is outside its choices")
    return output
    fingerprint = {
        "analysis_sha256": digest(analysis_path),
    }
    aliases, artifacts = [], []
    for source in sources:
        records = json.loads(source.read_text())
        labels = {(record.get("method"), record.get("start")) for record in records}
        method, start = labels.pop()
        if method not in methods or start not in starts or (method, start) in seen:
            options = normalize(parameters, reference, record["options"])
            aliases.append({
                "method": method, "start": start, "checkpoint": checkpoint,
                "configuration": identifier(options), "options": options,
                "benchmark_protocol": fingerprint,
            })
    aliases.sort(key=lambda record: (record["method"], record["start"], record["checkpoint"]))
"#,
    );
    let shown = run(typhon().args(["check", "--diff"]).arg(&file.0));
    assert_eq!(shown.code, Some(2), "{}", shown.err);
    assert!(shown.out.contains("aliases: list[dict[str, "), "{}", shown.out);
}

/// What `--json` says is enough for a tool to repair most programs, and they still do the same.
#[test]
fn clashes_can_be_repaired() {
    // One file has all answers, so this can't be shared.
    if files("tests/typing").is_empty() {
        return;
    }
    let mut all = String::new();
    for file in all_files("tests/typing").iter().filter(|file| !file.ends_with("main.py")) {
        let name = file.strip_prefix("tests/typing").expect("it is in there").with_extension("");
        let name = name.display();
        let copy = Temporary::of("repaired", file);
        copy_all(&Path::new(ROOT).join(file), &copy.0);
        let before = run_python(&copy.0);
        let done = run(python().arg("tests/tools/repair.py").arg(env!("CARGO_BIN_EXE_typhon")).arg(&copy.0));
        all += &format!("{name}: {}", done.out.replace("\r\n", "\n"));
        if done.code == Some(0) {
            let ours = run_typhon("run", &copy.0);
            assert_eq!((&ours.out, ours.code), (&before.out, before.code), "{name}: {}", ours.err);
        }
    }
    matches_file(Path::new("tests/typing/repaired"), &all);
}

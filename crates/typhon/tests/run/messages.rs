//! Tests the messages about programs, as text and as JSON.

use super::*;

#[test]
fn errors_explain_themselves() {
    each(files("tests/errors"), |file| {
        let ours = run_typhon("check", file);
        matches_file(file, &ours.err);
        assert_eq!(ours.code, Some(2), "{}", file.display());
    });
}

#[test]
fn strict_mode_wants_proof() {
    // The programs that `tests/speed.py --strict` measures must be proven, too.
    each(["tests/strict", "tests/speed/strict"].into_iter().flat_map(files).collect(), |file| {
        let found = run(typhon().args(["check", "--strict"]).arg(file));
        let is_accepted = found.code == Some(0);
        assert!(is_accepted || found.code == Some(2), "{}: {}", file.display(), found.err);
        if !is_accepted || Path::new(ROOT).join(file.with_extension("txt")).exists() {
            matches_file(file, &found.err);
        }
    });
}

/// `:name` for each function outside of classes, and for the code outside of functions.
fn functions_of(file: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(Path::new(ROOT).join(file)).expect("it is there");
    let names = text.lines().filter_map(|line| line.strip_prefix("def ")?.split('(').next());
    names.chain(["<module>"]).map(|name| format!(":{name}")).collect()
}

#[test]
fn answers_stay_the_same() {
    for file in files("tests/answers") {
        let mut text = String::new();
        for question in std::iter::once(String::new()).chain(functions_of(&file)) {
            let answer = run(typhon().arg("why").arg(format!("{}{question}", file.display())));
            assert_eq!(answer.code, Some(0), "{}{question}: {}", file.display(), answer.err);
            text += &answer.out;
            text.push('\n');
        }
        matches_file(&file, &text);
    }
}

#[test]
fn json_is_json() {
    let parse = "import json, sys\nfor line in sys.stdin: json.loads(line)";
    let mut asked = vec![];
    for file in files("tests/errors") {
        asked.push(("check", file));
    }
    for command in ["check", "why"] {
        asked.extend(files("tests/answers").into_iter().map(|file| (command, file)));
    }
    asked.push(("why", "E0201".into()));
    asked.push(("why", "tests/answers/costs.py:25".into()));
    asked.push(("why", "tests/answers/costs.py:fib".into()));
    let mut all = String::new();
    for (command, what) in asked {
        let answer = run(typhon().arg(command).arg(&what).arg("--json"));
        assert_eq!(answer.out.lines().count(), 1, "{command} {}", what.display());
        all += &answer.out;
    }
    let file = Temporary::new("json");
    file.write(&all);
    let input = std::fs::File::open(&file.0).expect("it was just written");
    let result = run(Command::new("python3").args(["-c", parse]).stdin(input));
    assert_eq!(result.code, Some(0), "{}", result.err);
}

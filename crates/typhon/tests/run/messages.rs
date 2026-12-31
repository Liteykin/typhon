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
    let result = run(python().args(["-c", parse]).stdin(input));
    assert_eq!(result.code, Some(0), "{}", result.err);
}

/// The page about Typhon only calls something missing that a program really can't use, and has each
/// module once.
#[test]
fn the_page_about_typhon_is_true() {
    let page = run(typhon().arg("why"));
    assert_eq!(page.code, Some(0), "{}", page.err);
    let (there, rest) = page.out.split_once("- Not yet: ").expect("it says what is missing");
    let missing = rest.split_once("\n\n").expect("something follows").0;
    assert!(there.contains("- Classes with several bases"));
    let missing = missing.split_once('.').expect("it is a sentence").0.replace(" and ", ", ");
    let awaits =
        |call: &str| format!("import asyncio\nasync def main() -> None:\n    await {call}\nasyncio.run(main())\n");
    let programs = [
        ("threads", awaits("asyncio.to_thread(print)")),
        ("networks", awaits("asyncio.open_connection('localhost', 1)")),
        ("processes in `asyncio`", awaits("asyncio.create_subprocess_exec('true')")),
        ("metaclasses", "class Kind(type):\n    pass\nclass Thing(metaclass=Kind):\n    pass\n".into()),
        ("all other modules", "import tkinter\n".into()),
    ];
    let named: Vec<&str> = missing.split(',').map(str::trim).filter(|name| !name.is_empty()).collect();
    assert_eq!(named, programs.each_ref().map(|program| program.0));
    for (name, text) in programs {
        let file = Temporary::new("missing.py");
        file.write(&text);
        let found = run(typhon().arg("check").arg(&file.0));
        assert!(found.code == Some(2) && found.err.contains("error[E0901]"), "{name}: {}", found.err);
    }
    let modules = there.split_once("rarely used parts:").expect("it lists them").1;
    let mut modules: Vec<&str> = modules.split([',', '\n']).map(str::trim).filter(|name| !name.is_empty()).collect();
    let all = modules.len();
    modules.dedup();
    assert_eq!(modules.len(), all, "a module is there twice");
}

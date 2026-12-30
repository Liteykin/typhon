//! Compares the behavior of programs with CPython.

use std::fs::File;
use std::process::Stdio;

use super::*;

#[test]
fn programs_match_python() {
    // Python can be built without its fast `decimal`. The slow one says some things in other words.
    let has_decimal = run(python().args(["-c", "import _decimal"])).code == Some(0);
    let mut files = files("tests/programs");
    files.retain(|file| has_decimal || !file.ends_with("library/decimals.py"));
    each(files, |file| {
        let (ours, theirs) = (run_typhon("run", file), run_python(file));
        assert_eq!(theirs.code, Some(0), "{} fails on Python: {}", file.display(), theirs.err);
        assert_eq!(ours.out, theirs.out, "{} prints something else\n{}", file.display(), ours.err);
        assert_eq!(ours.code, theirs.code, "{}: {}", file.display(), ours.err);
    });
}

#[test]
fn failures_match_python() {
    each(files("tests/failures"), |file| {
        let (ours, theirs) = (run_typhon("run", file), run_python(file));
        assert_eq!(ours.out, theirs.out, "{} prints something else\n{}", file.display(), ours.err);
        assert_eq!((ours.code, theirs.code), (Some(1), Some(1)), "{}: {}", file.display(), ours.err);
        if file.to_string_lossy().contains("recursion") {
            // The depth of the stack is one of the allowed differences.
            assert_eq!(ours.err.lines().last(), theirs.err.lines().last(), "{}", file.display());
        } else {
            // Two of them mark another part of the same line.
            let has_other_marks =
                ["map_unpacked", "anything_without_attribute"].iter().any(|name| file.ends_with(format!("{name}.py")));
            let lines = |err| {
                let is_shown = |line: &&str| !has_other_marks || line.contains(char::is_alphabetic);
                traceback(err).into_iter().filter(is_shown).collect::<Vec<&str>>()
            };
            assert_eq!(lines(&ours.err), lines(&theirs.err), "{}", file.display());
        }
    });
}

#[test]
fn files_match_python() {
    // Runs a program in an empty folder. Returns what it did, and the files that it made.
    let outcome = |file: &Path, mode: &str| {
        let (file, folder) = (full(file), Temporary::new(mode));
        let built = Temporary::program(&format!("{mode}-program"));
        std::fs::create_dir(&folder.0).expect("it is new");
        let (mut python, mut typhon) = (python(), typhon());
        let command = match mode {
            "python" => python.arg(&file),
            "run" => typhon.arg("run").arg(&file),
            _ => {
                build(&file, &built.0);
                &mut Command::new(&built.0)
            }
        };
        let input = File::open(file.with_extension("in")).map_or_else(|_| Stdio::null(), Stdio::from);
        command.arg(full("tests/files/data".as_ref())).args(["b c", "--json"]).stdin(input);
        let result = command.current_dir(&folder.0).output().expect("the program starts");
        let mut made: Vec<(PathBuf, Vec<u8>)> = std::fs::read_dir(&folder.0)
            .expect("the folder exists")
            .map(|entry| entry.expect("the entry is readable").path())
            .map(|path| (path.file_name().expect("it has one").into(), std::fs::read(path).expect("it is a file")))
            .collect();
        made.sort();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        ((text(&result.stdout), text(&result.stderr), result.status.code()), made)
    };
    for file in files("tests/files") {
        let theirs = outcome(&file, "python");
        for mode in ["run", "build"] {
            let ours = outcome(&file, mode);
            assert_eq!(ours.0, theirs.0, "{} does something else after `{mode}`", file.display());
            assert!(ours.1 == theirs.1, "{} leaves other files after `{mode}`", file.display());
        }
    }
}

#[test]
fn tests_report_like_python() {
    let ways: [&[&str]; 5] = [&[], &["-v"], &["-q", "-k", "s"], &["-f"], &["-v", "-k", "*_li*"]];
    // The time that it took is the only difference.
    let report = |found: Outcome| {
        let without_time = |line: &str| match line.split_once(" in ") {
            Some((tests, _)) if tests.starts_with("Ran ") => tests.to_string(),
            _ => line.to_string(),
        };
        let lines = found.err.lines().map(without_time);
        (found.out, lines.collect::<Vec<String>>(), found.code)
    };
    each(files("tests/unittest"), |file| {
        // A program that was built only knows the full paths of its files.
        let file = &full(file);
        let built = Temporary::of("unittest", file);
        build(file, &built.0);
        for way in ways {
            let ours = report(run(typhon().arg("run").arg(file).args(way)));
            assert_eq!(ours, report(run(python().arg(file).args(way))), "{} {way:?}", file.display());
            assert_eq!(ours, report(run(Command::new(&built.0).args(way))), "{} {way:?} built", file.display());
        }
    });
}

#[test]
fn options_for_warnings_match_python() {
    let file = "tests/options/warned.py";
    let options = [
        "ignore",
        "error",
        "e::DeprecationWarning,always::ResourceWarning",
        "error,ignore::UserWarning, once::ResourceWarning",
        "ignore:SOME",
        "error:some text:UserWarning:__main__:10",
        "error:some text:UserWarning:__main__:11",
        "error:::deep.file, error::FutureWarning:main",
        "error:::file:8,error:::named:8,nothing,ignore::Nothing,ignore:::a:-3,ignore:::a:x,a:b:c:d:e:f,,",
        "error::UserWarning:__main__,i::UserWarning",
        "module",
        "all",
    ];
    for option in options {
        let outcome = |program: &mut Command| run(program.arg(file).env("PYTHONWARNINGS", option));
        let (ours, theirs) = (outcome(typhon().arg("run")), outcome(&mut python()));
        assert_eq!((ours.out, ours.err, ours.code), (theirs.out, theirs.err, theirs.code), "{option}");
    }
}

#[test]
fn other_folders_have_modules() {
    let file = "tests/folders/app/tools/main.py";
    let outcome = |folders: &[&str], program: &mut Command| {
        run(program.arg(file).env("PYTHONPATH", std::env::join_paths(folders).expect("they are usual names")))
    };
    let folders = ["tests/folders", "tests/folders/other", "tests/folders/shared"];
    for folders in [&folders[..], &folders[..2]] {
        let ours = outcome(folders, typhon().arg("run"));
        let theirs = outcome(folders, &mut python());
        assert_eq!((&ours.out, ours.code == Some(0)), (&theirs.out, theirs.code == Some(0)), "{file}: {}", ours.err);
    }
    let found = outcome(&[], typhon().arg("check"));
    let hint =
        format!("{}`, where Python and Typhon look if `PYTHONPATH` has that", full(folders[0].as_ref()).display());
    assert!(found.err.contains(&hint), "{}", found.err);
}

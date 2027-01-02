//! Tests `typhon build`, and how much code a program becomes.

use super::*;
use std::env::consts::EXE_EXTENSION;
use std::ffi::OsStr;

#[test]
fn both_modes_do_the_same() {
    let all = ["tests/programs", "tests/failures", "tests/answers", "tests/strict"];
    each(all.into_iter().flat_map(files).collect(), |file| {
        let output = Temporary::of("built", &file.with_extension(EXE_EXTENSION));
        // Tracebacks contain the path as it was given.
        let file = &full(file);
        let (quick, best) = (run_typhon("run", file), build_and_run(file, &output.0));
        assert_eq!((&best.out, best.code), (&quick.out, quick.code), "{}\n{}", file.display(), best.err);
        if !file.to_string_lossy().contains("recursion") {
            assert_eq!(best.err, quick.err, "{}", file.display());
        }
    });
}

#[test]
fn a_small_program_is_a_small_file() {
    let built = Temporary::program("hello");
    build(Path::new("tests/speed/small/hello.py"), &built.0);
    let size = std::fs::metadata(&built.0).expect("it was built").len();
    assert!(size < 100_000, "{size} bytes");
}

/// A program goes to others, who needn't know the folders and the name of the one who built it.
#[test]
fn a_program_says_nothing_about_where_it_was_built() {
    let [one, two] = ["somebody", "somebody-else"].map(|name| {
        let folder = Temporary::new(name);
        std::fs::create_dir_all(&folder.0).expect("the folder can be made");
        let built = folder.0.join("hello").with_extension(EXE_EXTENSION);
        build(Path::new("tests/speed/small/hello.py"), &built);
        std::fs::read(built).expect("it was built")
    });
    let has_name = |all: &[u8]| all.windows(8).any(|part| part == b"somebody");
    assert!(!has_name(&one) && !has_name(&two));
    // The linker for Windows writes down when it ran.
    assert!(cfg!(windows) || one == two);
}

/// Types that are learnt from places all over a program need an order that doesn't change.
#[test]
fn a_program_becomes_the_same_code_every_time() {
    each(files("tests/programs/special_methods"), |file| {
        let code = || run(typhon().args(["build", "--emit", "ir"]).arg(file)).out;
        let first = code();
        assert!(!first.is_empty() && first == code(), "{}", file.display());
    });
}

/// Windows only starts programs with an ending.
#[test]
fn a_program_gets_the_ending_that_the_system_wants() {
    let built = Temporary::program("ending");
    for name in [&built.0.with_extension(""), &built.0] {
        let said = run(typhon().args(["build", "tests/speed/small/hello.py", "-o"]).arg(name));
        assert_eq!(said.out, format!("{}\n", built.0.display()), "{}", said.err);
        std::fs::remove_file(&built.0).expect("it was built");
    }
}

/// The folder of a project can have a `clang.exe` of somebody else in it.
#[test]
fn nothing_in_the_current_folder_runs() {
    let folder = Temporary::new("strangers");
    for place in [folder.0.clone(), folder.0.join("LLVM/bin")] {
        std::fs::create_dir_all(&place).expect("the folder can be made");
        // As a `clang`, this one would complain about its arguments.
        std::fs::copy(env!("CARGO_BIN_EXE_typhon"), place.join("clang.exe")).expect("it can be copied");
    }
    let file = full(Path::new("tests/speed/small/hello.py"));
    let build = |path: &OsStr| {
        let mut command = typhon();
        command.args(["build", "--emit", "asm"]).arg(&file).env("PATH", path);
        command
    };
    let usual = std::env::var_os("PATH").expect("there is one");
    let folders = [PathBuf::new()].into_iter().chain(std::env::split_paths(&usual));
    let found = run_in(&folder.0, &mut build(&std::env::join_paths(folders).expect("they were joined before")));
    assert_eq!((found.code, &*found.err), (Some(0), ""));
    for path in ["", "."] {
        // Windows always tells a program where others are installed, so there can be a real one.
        let done = run_in(&folder.0, &mut build(path.as_ref()));
        let is_missing = done.code == Some(2) && done.err.contains("`typhon build` needs `clang`; ");
        assert!(is_missing || (done.code, &*done.err) == (Some(0), ""), "{}", done.err);
    }
}

/// Small functions are inlined. If each calls several others that aren't known at compile time, the
/// code must not multiply.
#[test]
fn code_grows_with_the_program() {
    let decorators = "from collections.abc import Callable\n\n\
        def twice(f: Callable[[int], int]) -> Callable[[int], int]:\n    \
        def inner(x: int) -> int:\n        return f(f(x) % 1000)\n    return inner\n\n\
        def once(f: Callable[[int], int]) -> Callable[[int], int]:\n    \
        def inner(x: int) -> int:\n        return f(x)\n    return inner\n";
    let mut families = String::new();
    for level in (1..=5).rev() {
        families += &format!("class B{level}:\n    def go(self, x: int) -> int:\n        return x\n\n");
        for each in 1..=4 {
            families += &format!("class C{level}{each}(B{level}):\n");
            let last = level == 5;
            if !last {
                let next = level + 1;
                families += &format!("    def __init__(self) -> None:\n        self.a: B{next} = C{next}{each}()\n");
                families += &format!("        self.b: B{next} = C{next}{}()\n", each % 4 + 1);
            }
            let body = if last { format!("x + {each}") } else { format!("self.a.go(x + {each}) + self.b.go(x)") };
            families += &format!("    def go(self, x: int) -> int:\n        return {body}\n\n");
        }
    }
    families += "for each in [C11(), C12(), C13(), C14()]:\n    print(each.go(1))\n";
    for (name, text, limit) in [("decorators", decorators, 1500), ("families", &families, 25_000)] {
        let file = Temporary::new(name);
        file.write(text);
        let size = run(typhon().args(["build", "--emit", "ir"]).arg(&file.0)).out.lines().count();
        assert!((10..limit).contains(&size), "{name}: {size} lines");
    }
}

/// A program only gets the parts of the library that it uses, however much more the modules have
/// that it imports. Half a limit more than there is now means that something leads to other parts.
#[test]
fn unused_parts_of_the_library_cost_nothing() {
    for (name, text, limit) in [
        ("imports", "import base64, csv, hashlib, hmac, json, re, string, textwrap\nprint(1)\n", 20),
        ("capwords", "import string\nprint(string.capwords(\"a b\"))\n", 200),
        ("flag", "import re\nprint(re.I == re.M)\n", 1600),
        ("md5", "import hashlib\nprint(hashlib.md5(b\"a\").hexdigest())\n", 3000),
        ("b64encode", "import base64\nprint(base64.b64encode(b\"a\"))\n", 3000),
        ("token_hex", "import secrets\nprint(len(secrets.token_hex(4)))\n", 3200),
    ] {
        let file = Temporary::new(name);
        file.write(text);
        let size = run(typhon().args(["build", "--emit", "ir"]).arg(&file.0)).out.lines().count();
        assert!((1..limit).contains(&size), "{name}: {size} lines");
    }
}

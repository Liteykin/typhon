//! Tests `typhon build`, and how much code a program becomes.

use super::*;

#[test]
fn both_modes_do_the_same() {
    let all = ["tests/programs", "tests/failures", "tests/answers", "tests/strict"];
    each(all.into_iter().flat_map(files).collect(), |file| {
        let output = Temporary::of("built", &file.with_extension(""));
        // Tracebacks contain the path as it was given.
        let file = &std::fs::canonicalize(Path::new(ROOT).join(file)).expect("it exists");
        let (quick, best) = (run_typhon("run", file), build_and_run(file, &output.0));
        assert_eq!((&best.out, best.code), (&quick.out, quick.code), "{}\n{}", file.display(), best.err);
        if !file.to_string_lossy().contains("recursion") {
            assert_eq!(best.err, quick.err, "{}", file.display());
        }
    });
}

#[test]
fn a_small_program_is_a_small_file() {
    let built = Temporary::new("hello");
    build(Path::new("tests/speed/small/hello.py"), &built.0);
    let size = std::fs::metadata(&built.0).expect("it was built").len();
    assert!(size < 100_000, "{size} bytes");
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

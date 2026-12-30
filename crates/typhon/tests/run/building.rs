//! Tests `typhon build`, the cache, and how much code a program becomes.

use super::*;
use std::env::consts::EXE_EXTENSION;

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
    let kept: Vec<PathBuf> =
        std::fs::read_dir(&folder.0).expect("it was made").map(|e| e.expect("readable").path()).collect();
    assert_eq!(kept.len(), 1, "{kept:?}");
    let good = std::fs::read(&kept[0]).expect("readable");
    // Half a file, and one with a damaged byte at the end.
    let mut damaged = good.clone();
    *damaged.last_mut().expect("it isn't empty") ^= 1;
    for bad in [&good[..good.len() / 2], &good[..7], &[], &damaged] {
        std::fs::write(&kept[0], bad).expect("writable");
        assert_eq!(ours().out, run_python(&file.0).out);
    }
}

#[test]
fn a_small_program_is_a_small_file() {
    let built = Temporary::program("hello");
    build(Path::new("tests/speed/small/hello.py"), &built.0);
    let size = std::fs::metadata(&built.0).expect("it was built").len();
    assert!(size < 100_000, "{size} bytes");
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

//! Tests that a program of four times the size needs about four times the work, and not sixteen.
//! They count instructions and bytes, so it doesn't matter how fast the computer is.

use super::*;
use std::io::Write;

/// How many times the program has its repeated parts.
const TIMES: [usize; 3] = [50, 200, 800];

/// So much more can a part cost in the largest program than in the smaller ones. Sorting and
/// searching aren't free.
const MOST: f64 = 1.25;

/// A program with everything between `# Repeated:` and `# Once:` so many times. Each time, a `0`
/// at the end of a name or after a space becomes another number.
fn repeated(text: &str, times: usize) -> String {
    let (mut out, mut part) = (String::new(), None);
    for line in text.split_inclusive('\n') {
        match (line.trim(), &mut part) {
            ("# Repeated:", _) => part = Some(String::new()),
            ("# Once:", _) => {
                let part = part.take().expect("something is repeated before that");
                let again = |n| part.replace("_0", &format!("_{n}")).replace(" 0", &format!(" {n}"));
                out.extend((0..times).map(again));
            }
            (_, Some(part)) => *part += line,
            _ => out += line,
        }
    }
    out
}

/// What one more part costs in a large program, compared with a smaller one.
fn growth(costs: [u64; 3]) -> f64 {
    assert!(costs.is_sorted_by(|less, more| less < more), "more parts don't cost more: {costs:?}");
    let each = |from: usize| (costs[from + 1] - costs[from]) as f64 / (TIMES[from + 1] - TIMES[from]) as f64;
    each(1) / each(0)
}

/// Prints the fewest instructions that a command needs in a few runs, or 0 if nothing counts them.
/// The first run of a new program costs more, and so does one while the computer has a lot to do.
const COUNT: &str = "
import sys
sys.path.insert(0, 'tests/bench')
from measure import measure
print(int(measure(sys.argv[1:])[1].get('ran', 0)))
";

fn instructions(command: &Command) -> u64 {
    if cfg!(windows) {
        return 0;
    }
    let mut counted = python();
    counted.args(["-c", COUNT]).arg(command.get_program()).args(command.get_args());
    let done = run(counted.env("TYPHON_CACHE_DIR", "/dev/null"));
    assert_eq!(done.code, Some(0), "{}{}", done.out, done.err);
    done.out.trim().parse().unwrap_or_else(|_| panic!("this isn't a number: {}", done.out))
}

/// Virtual computers often don't count instructions. With `COUNTS` in the environment, this fails
/// there, and otherwise it says so.
#[test]
fn checking_grows_with_the_program() {
    if instructions(typhon().arg("--version")) == 0 {
        assert!(std::env::var_os("COUNTS").is_none(), "nothing counts instructions here");
        // Cargo hides what a test prints if it passes, but not what it writes itself.
        let skipped = "checking_grows_with_the_program is skipped, because nothing counts instructions here";
        return writeln!(std::io::stderr(), "{skipped}").expect("there is a place for messages");
    }
    each(files("tests/growth"), |file| {
        let text = std::fs::read_to_string(Path::new(ROOT).join(file)).expect("it is readable");
        let program = Temporary::of("growth", file);
        let costs = TIMES.map(|times| {
            program.write(&repeated(&text, times));
            instructions(typhon().arg("check").arg(&program.0))
        });
        let growth = growth(costs);
        assert!(growth < MOST, "{}: a part costs {growth:.2} times as much in a large program", file.display());
    });
}

#[test]
fn repeated_programs_run() {
    each(files("tests/growth"), |file| {
        let text = std::fs::read_to_string(Path::new(ROOT).join(file)).expect("it is readable");
        let program = Temporary::of("grown", file);
        program.write(&repeated(&text, 3));
        let (ours, theirs) = (run_typhon("run", &program.0), run_python(&program.0));
        assert_eq!((&ours.out, ours.code), (&theirs.out, Some(0)), "{}\n{}{}", file.display(), ours.err, theirs.err);
    });
}

/// Whatever fails releases all objects that were made before it. The code for that is there once.
#[test]
fn failures_share_what_they_release() {
    let program = Temporary::new("rows.py");
    let sizes = TIMES.map(|times| {
        let rows: String = (0..times).map(|n| format!("    row_{n} = Row(start, {n})\n")).collect();
        let names: Vec<String> = (0..times).map(|n| format!("row_{n}.name")).collect();
        let class = "class Row:\n    def __init__(self, name: str, number: int) -> None:\n        \
                     if number < 0:\n            raise ValueError(name)\n        self.name = name + str(number)\n";
        let function = format!("def names(start: str) -> int:\n{rows}    return len([{}])\n", names.join(", "));
        program.write(&format!("{class}\n\n{function}\n\nprint(names('row '))\n"));
        let done = run(typhon().args(["build", "--emit", "ir"]).arg(&program.0));
        assert_eq!(done.code, Some(0), "{}", done.err);
        done.out.len() as u64
    });
    let growth = growth(sizes);
    assert!(growth < MOST, "an object takes {growth:.2} times as much in a large function: {sizes:?}");
}

/// Every call can be a line of a traceback, and all of these are in the same line of the source. A
/// finished program doesn't show whether its text is there once, because `clang` merges equal ones.
/// What stands in for `clang` here is a script, which Windows doesn't start.
#[cfg(unix)]
#[test]
fn calls_in_a_long_line_share_it() {
    let program = Temporary::new("long.py");
    let path = std::env::var("PATH").expect("there is one");
    let sizes = TIMES.map(|times| {
        let calls: Vec<String> = (0..times).map(|n| format!("Row({n})")).collect();
        let class = "class Row:\n    def __init__(self, number: int) -> None:\n        if number < 0:\n            \
                     raise ValueError(number)\n        self.number = number\n";
        program.write(&format!("{class}\n\nrows = [{}]\nprint(len(rows))\n", calls.join(", ")));
        let mut build = typhon();
        build.env("PATH", format!("{ROOT}/tests/support/echo:{path}")).args(["build", "--emit", "asm"]);
        let done = run(build.arg(&program.0));
        assert_eq!(done.code, Some(0), "{}", done.err);
        assert!(done.out.contains("unnamed_addr"), "this isn't the text for `clang`");
        done.out.len() as u64
    });
    let growth = growth(sizes);
    assert!(growth < MOST, "a call takes {growth:.2} times as much in a large program: {sizes:?}");
}

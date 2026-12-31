# Testing

CPython 3.15 decides what is right: nearly every test runs there, too, and has to do the same.

| `tests/` | What is checked |
|---|---|
| `programs/` | Prints the same and succeeds, with `typhon run` and `typhon build` |
| `failures/` | Ends with the same exception and traceback |
| `files/`, `folders/`, `unittest/` | The same with files and input, with `PYTHONPATH`, and as a report of `unittest` |
| `console/` | The same at a console of Windows, where Ctrl+C stops what waits |
| `errors/` | `typhon check` refuses it with the message in the `.txt` file |
| `strict/` | What strict mode accepts, and what it refuses |
| `typing/`, `fixing/` | The changes of `typhon check --fix` are those in the `.txt` file |
| `answers/` | `typhon why` says what is in the `.txt` file |
| `growth/` | Checking a program with 800 such parts needs four times the instructions of one with 200, and not sixteen times. Only computers that count instructions can test that |
| `speed/`, `bench/` | The same programs in Python and in Rust: realistic ones in `large/`, single things in `small/`. And the scripts that measure them |
| `fuzz/`, `tools/` | Scripts that write random programs, and other helpers |

## Running

```sh
cargo test                                        # everything
cargo test -p typhon --test run programs_match    # one kind; `-- --list` has all names
cargo run -- run tests/programs/lists/sorting.py  # one test, to compare with `python3`
BLESS=1 cargo test -p typhon --test run errors    # accepts new texts: read `git diff` before a commit
```

These variables change what a run of the suite does:

| Variable | |
|---|---|
| `JOBS` | How many programs run at the same time |
| `TYPHON_PYTHON` | The CPython to compare with |
| `ONLY="tests/typing tests/programs/lists"` | Only the test programs in these folders |
| `PART=2/3` | The second of three parts, for computers that share the work |
| `COUNTS=1` | The test of `growth/` fails where nothing counts instructions. Otherwise it only says so |

Some builds of CPython have only the slow `decimal`, which words its errors in other ways. GitHub's for Linux are among
them. With such a build, `library/decimals.py` isn't compared.

## On GitHub

The pipeline in `.github/workflows/ci.yml` runs everything on every commit of `main`. For a pull request,
`tests/support/affected.py` works out what the change can affect:

| Change | What runs |
|---|---|
| Documentation and the website only | A test of the website |
| Test programs only | The unit tests, and the suite with the folders that changed |
| Crates | Their unit tests and those of all crates that depend on them, and the whole suite |
| Anything else, or a file that is gone | Everything |

Most time of the suite goes into `clang`. There, `tests/support/clang.rs` stands in for it and keeps the machine code of
each program. As long as Typhon makes the same text of a program, `clang` doesn't have to compile it again for a pull
request. Every program is still linked, and runs. `main` takes no machine code from other runs and compiles every program,
because a release relies on its result.

Linux runs all test programs on x86-64, with the oldest `clang` and with the newest one, and on ARM64. Windows runs all
of them on both processors too. GitHub has few computers with macOS. So for a pull request, macOS 26 runs a third of the
programs and macOS 27 the others. On `main`, macOS 26 runs all of them, and macOS 27 two thirds.

## Numbers

A merge into `main` is measured afterwards by `.github/workflows/metrics.yml`: how much of Python works, how good the
code is, and [how fast Typhon is](#speed). If merges follow each other quickly, only the newest one waits for its turn.
The results are on the branch `metrics`, which has no history: the pictures of the README, tables, and the last results
as JSON. Then the website is published again with them. The summary of each run says what has changed since the one
before. The same on your computer, after `cargo build`:

```sh
python3 tests/support/metrics.py target/metrics   # measures, and draws the pictures
python3 tests/support/website.py target/metrics   # writes them into the website, together with those of `speed.py`
python3 tests/support/count.py --missing          # lists the parts of Python that don't work yet
```

## Adding a test

Put a file into the folder of its kind and topic, such as `programs/dicts_and_sets/`. It is found there, and nothing
else has to know it. Its first line is a docstring that says what it is about. A test of several files is a folder
with a `main.py`. Don't name it like a module of Python: `random.py` would hide `random` from its neighbours.

A program that only one kind of system can run says so in its first line, before the docstring: `# Only on Unix:` or
`# Only on Windows:`, and then the reason. The others skip it.

## What the tests reach

```sh
python3 tests/support/coverage.py                 # runs everything, and lists the code that no test reaches
python3 tests/support/coverage.py --show check    # the last run again, only for one crate or file
python3 tests/support/coverage.py --add errors    # adds one kind of test to the last run
python3 tests/support/coverage.py --show --json   # only the covered lines and all lines, of each crate and in total
```

This needs `rustup component add llvm-tools`, or LLVM from Homebrew. It builds a Typhon of its own in `target/coverage`.

## Random programs

These need `cargo build --release` first. A run that finds a difference shows the program and its seed. No program
gets more than a gigabyte of memory, or more than a few minutes. A new kind of random program should still keep each number
small that says how large something gets.

```sh
python3 tests/fuzz/fuzz.py 60                     # random programs for 60 seconds
python3 tests/fuzz/fuzz_files.py 60               # the same with files; more scripts are next to it
python3 tests/tools/untyped.py                    # takes the types out of all tests, and finds them again
```

With `TYPHON_DOUBTS=1`, a debug build of Typhon makes programs that test everything that `typhon build` has proven about
their numbers, and stop where that is wrong.

## Speed

The goal is to need no more than Rust, in every program and for every number: cycles, instructions, memory, the size of
the program, and the time to compile it. `tests/speed.py` shows how far that is, with the largest gaps first.

```sh
python3 tests/speed.py                            # all programs next to their Rust versions
python3 tests/speed.py --strict fib sort          # two of them in strict mode
python3 tests/speed.py --projects ~/code/app      # what the compiler itself needs for a project
python3 tests/speed.py --fail                     # ends with 1 if something got worse
python3 tests/speed.py --write docs/performance.md
```

Every result goes into `tests/speed/history.jsonl`, together with the compiler that it belongs to. So each run also lists
what got better and worse since the last version of Typhon, and only measures what can have changed. The file stays on
your computer, because numbers of different computers have nothing to do with each other.

The last command writes [the page about speed](performance.md). The computer should have nothing else to do then.

GitHub measures what gets merged, too, on a computer that others use as well. The time says nothing there, but the
instructions of a program are nearly the same in every run. A program has changed if it differs by more than its runs
do: its instructions, its size and the instructions for compiling it by 1 % more, and its memory by 2 % more. Cycles
only count against those of the Rust program, which runs in turns with Typhon's. GitHub has several processors, so they
are only compared on the same one, and have to differ by 15 % more. Each result is only compared with the one before, so
many small steps in the same direction are never called a change, but the history shows them.

[`speed.md`](https://github.com/Liteykin/typhon/blob/metrics/speed.md) on the branch `metrics` shows the results: what
the last merge changed, every program, and the means of the last 20 results. A comment tells the pull request if a
program got better or worse. Where Linux may count, this does the same:

```sh
sudo sysctl kernel.perf_event_paranoid=2          # lets programs count their own instructions and cycles
python3 tests/speed.py --live target/metrics      # adds this commit to the history in the folder
```

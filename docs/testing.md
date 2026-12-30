# Testing

CPython 3.15 decides what is right: nearly every test runs there, too, and has to do the same.

| `tests/` | What is checked |
|---|---|
| `programs/` | Prints the same and succeeds, with `typhon run` and `typhon build` |
| `failures/` | Ends with the same exception and traceback |
| `files/`, `folders/`, `unittest/` | The same with files and input, with `PYTHONPATH`, and as a report of `unittest` |
| `errors/` | `typhon check` refuses it with the message in the `.txt` file |
| `strict/` | What strict mode accepts, and what it refuses |
| `typing/`, `fixing/` | The changes of `typhon check --fix` are those in the `.txt` file |
| `answers/` | `typhon why` says what is in the `.txt` file |
| `speed/`, `bench/` | The same programs in Python and in Rust: realistic ones in `large/`, single things in `small/`. And the scripts that measure them |
| `fuzz/`, `tools/` | Scripts that write random programs, and other helpers |

## Running

```sh
cargo test                                        # everything
cargo test -p typhon --test run programs_match    # one kind; `-- --list` has all names
cargo run -- run tests/programs/lists/sorting.py  # one test, to compare with `python3`
BLESS=1 cargo test -p typhon --test run errors    # accepts new texts: read `git diff` before a commit
```

`JOBS` is the number of programs that run at the same time, `TYPHON_PYTHON` the CPython to compare with. With `PART=2/3`,
only every third test program runs, from the second one on: that is how the computers of the pipeline share the work.

Some builds of CPython have only the slow `decimal`, which words its errors in other ways. GitHub's for Linux are among
them. With such a build, `library/decimals.py` isn't compared.

## Adding a test

Put a file into the folder of its kind and topic, such as `programs/dicts_and_sets/`. It is found there, and nothing
else has to know it. Its first line is a docstring that says what it is about. A test of several files is a folder
with a `main.py`. Don't name it like a module of Python: `random.py` would hide `random` from its neighbours.

## What the tests reach

```sh
python3 tests/support/coverage.py                 # runs everything, and lists the code that no test reaches
python3 tests/support/coverage.py --show check    # the last run again, only for one crate or file
python3 tests/support/coverage.py --add errors    # adds one kind of test to the last run
python3 tests/support/coverage.py --show --json   # only the covered lines and all lines, of each crate and in total
```

This needs `rustup component add llvm-tools`, or LLVM from Homebrew. It builds a Typhon of its own in `target/coverage`.

## Random programs

These need `cargo build --release` first. A run that finds a difference shows the program and its seed.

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

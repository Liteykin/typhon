# Working on Typhon

Typhon is a native compiler for typed Python, written in Rust. Typhon code is Python code with types: every program also
runs on CPython 3.15 and gives the same answers there. This file is for everyone who changes the project, above all for
AI agents. People find the short version in [CONTRIBUTING.md](CONTRIBUTING.md).

## What decides

When two goals collide, the one further up wins.

1. **Exact.** A program gives CPython's answer or stops with an error. It is never quietly wrong.
2. **Early.** Whatever can be proven at compile time is an error at compile time. If `typhon check` passes, the program
   compiles, and nothing unexpected happens when it runs.
3. **Fast and small.** Cycles, instructions, memory, the size of the program and the time to compile match or beat Rust,
   in every program and not only on average.
4. **Simple.** One tool, few commands, no dependencies apart from the system's `clang` and LLVM. The least code that does
   the job, in the place where everybody would look for it.

Nothing is hardcoded for a benchmark or a test. An optimization holds for every program that has the same shape, and real
projects show whether it works.

## The map

Crates only use those above them in this list.

| Crate | What it does |
|---|---|
| `abi` | How values and objects look, and which functions compiled code can call |
| `runtime` | What compiled code calls: objects, text, files. No standard library of Rust |
| `base` | Places in the source, messages, sets, graphs. `src/library/*.py` is Python's standard library, in typed Python |
| `syntax` | From text to a syntax tree |
| `check` | Types, what is set where, and strict mode |
| `ir` | The intermediate representation, and what can be proven about a program in it |
| `lower` | From the checked tree to the IR |
| `native` | Machine code in memory, for `typhon run` |
| `llvm` | A file that runs on its own, for `typhon build` |
| `insight` | What a line costs and why, for `typhon why` |
| `typhon` | The command. All tests that run programs start in `tests/run` |

A new function of the runtime needs three lines: the `pub fn`, one in `runtime/src/exports.rs`, one in
`abi/src/routines.rs`.

## Commands

Common workflows are also wrapped in `justfile` (`just doctor`, `just check`, `just format`, `just test`, `just test-part 1/3`, `just install`, `just measure`, `just coverage`).

```sh
cargo build                                       # the compiler
cargo run -- run program.py                       # compile in memory and run
cargo run -- check --strict program.py            # only look for problems
cargo test                                        # everything
cargo test -p typhon --test run programs_match    # one kind of test
BLESS=1 cargo test -p typhon --test run errors    # accept new texts, then read `git diff`
python3 tests/support/coverage.py                 # which code no test reaches
cargo fmt --all && cargo clippy --workspace --all-targets
```

Exit codes of Typhon and its programs: 1 for an exception of Python, 2 for errors in the code or the command, 3 for a loud
stop. A program can also choose its own with `sys.exit`.

## Code

- **Rust 2024, the newest stable version,** and its newest features where they make the code shorter or clearer.
- **No new dependency.** What is missing gets written here, or the need for it goes away.
- **`unsafe` is close to zero.** It stands only where the system or compiled code forces it, in the smallest block, with
  a `SAFETY` comment that says why it holds. A change doesn't raise the number without a reason in its text.
- **Names say what something is.** Comments say why, in whole sentences, and only where the code can't. No comment
  describes a change, a plan or a conversation.
- **One place for each fact.** Look for what exists before you write something like it. Split a file when it does two
  things, and restructure without mercy when a feature doesn't fit.
- **Unsupported means E0901,** with the place and a way out. No half feature, no silent fallback, no `todo!`.
- **The library is typed Python** and follows CPython's behaviour, not its source. Texts of errors are the same.

## Speed and memory

- **Count before and after.** `python3 tests/speed.py` compares every program with its Rust version. Report cycles,
  instructions, memory and size, and work on the largest gap first. The computer must have nothing else to do.
- **No instruction and no byte without a use.** Whoever owns an object last frees it or hands it on. A change of owner
  costs nothing, a count that nobody can see goes away, and memory is reused before new memory is asked for.
- **Prove instead of testing.** A check that the types or the ranges make certain doesn't get into the program. Strict
  mode refuses what can't be proven, so that nothing has to be tested while the program runs.
- **General first.** Prefer one rule in `ir` that helps all programs to a special case in `lower`.

## Messages

Messages of the compiler are signal and nothing else: what is wrong, where, and what to do, in plain words and as short as
possible. A place that explains the problem is marked too. A fix that is certain is offered as a change that
`typhon check --fix` can make.

## Tests

- Every change has one, and coverage doesn't fall. The goal is 100 %.
- CPython decides. Nearly every test is a program that runs on both, and prints the same.
- A test goes into the folder of its kind and topic, starts with a docstring that says what it is about, and needs no
  entry anywhere else.
- No test depends on the time of day, the speed of the computer, the network, or the version of a library of the system.
- A failing test is a finding. Never change its expected answer to make it pass, unless the new answer is the right one.

## Git

- **Trunk-based.** Short branches from `main`, small pull requests, rebase instead of merge. Everything goes through a
  pull request, and the checks `ci` and `message` have to pass.
- **[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/)** for titles: `fix(runtime): give back the
  memory of a text that grows`.
- **Everyone is named once.** The text of the pull request names the person, and the commits name the exact AI model
  (never only a family name like `Gemini`, `Claude`, or `Codex`) with its provider or verified GitHub bot address, e.g.
  `Co-authored-by: Claude Opus 5.6 <noreply@anthropic.com>`,
  `Co-authored-by: GPT-6.3 Astra <noreply@openai.com>`, or
  `Co-authored-by: Gemini Neon <176961590+gemini-code-assist[bot]@users.noreply.github.com>`.
- **Merged means gone.** Its branch, its worktree and its build folder go away right after the merge.
- **Releases** list every pull request since the last one, each with one line about what it did.

## Documentation

Everything written lives in `docs/`, apart from the README, the contributing guide and this file. Code and comments never
point there. Numbers come from a command that anyone can run again, and what doesn't work yet is said openly.

## Ask first

Some things need a clear yes from the maintainer each time: rewriting history that is pushed, publishing a package or a
release, changing the licence or the rules of the repository, downloading anything, and a new dependency.

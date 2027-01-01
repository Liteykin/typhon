# The design of Typhon

Typhon turns typed Python into native code. This page says what it promises, which Python it accepts, and how it works
inside. What comes next is in the [roadmap](roadmap.md), and what it achieves today is on the
[page about speed](performance.md).

## 1. Three commitments

When something doesn't serve one of them, it is cut.

1. **Exact.** A program gives CPython's answer, or it stops with an error. It is never quietly wrong.
2. **Small.** No library from outside, one tool, and small programs that need nothing installed.
3. **Open about cost.** Anyone, human or agent, can ask what a line costs and why, and can lock the answer in.

**Why Python, and not a new language?** Python is what people and AI models already write. It doesn't need new syntax to
be fast and safe. It needs a compiler that holds it to its types.

## 2. The language

Every Typhon program is a valid Python 3.15 program. This one is:

```python
from dataclasses import dataclass
from math import sqrt


@dataclass(frozen=True)
class Vec3:
    x: float
    y: float
    z: float


def dot(a: Vec3, b: Vec3) -> float:
    return a.x * b.x + a.y * b.y + a.z * b.z


def longest(points: list[Vec3]) -> float:
    return max((sqrt(dot(p, p)) for p in points), default=0.0)


print(longest([Vec3(1.0, 2.0, 2.0), Vec3(0.0, 3.0, 4.0)]))
```

### What works

| | |
|---|---|
| **Values** | `int` of any size, `float`, `complex`, `bool`, `str`, `bytes`, `bytearray`, `memoryview`, `None`, `list`, `dict`, `frozendict`, `set`, `frozenset`, `tuple`, `range`, `slice`, sentinels, named tuples, `TypedDict` |
| **Types** | Unions such as `int \| str \| None`, `Any` and `object`, generics with `TypeVarTuple` and `ParamSpec`, protocols that built-in values fit too, `Literal`, `Final`, `NewType`, `Self`, `TypeIs`, `Annotated`, aliases |
| **Functions** | Defaults, `*args`, `**kwargs`, `/` and `*`, functions inside of functions, `lambda`, functions as values, decorators, `@overload`, and `Iterable`, `Sequence` and `Mapping` parameters that take anything that fits |
| **Control** | `if`, `while`, `for`, `match`, `:=`, comprehensions, `with`, slices, `del`, `global`, `nonlocal` |
| **Generators** | `yield`, `yield from`, `send`, `throw` and `close`, recursive ones, and iterators of every kind as values |
| **Async** | `async` and `await`, async generators and comprehensions, and `asyncio` with its tasks, groups, locks and queues |
| **Classes** | Several bases, also built-in ones, `super`, properties, descriptors, class, static and abstract methods, `@dataclass`, enums and flags, attributes by name, abstract collections, and all special methods |
| **Exceptions** | `try` with `except`, `except*`, `else` and `finally`, Python's classes and your own, groups, causes, notes, and CPython's tracebacks |
| **Text** | f-strings, t-strings, `%` and `.format`, and all methods, with the Unicode rules of CPython 3.15 |
| **Programs** | Several files and folders, `PYTHONPATH`, arguments and exit codes, files with text or bytes |
| **Library** | More than 80 whole modules and parts of others, among them `argparse`, `collections`, `csv`, `datetime`, `functools`, `itertools`, `json`, `math`, `os`, `pathlib`, `random`, `re`, `statistics`, `time` and `unittest` |

`python3 tests/support/count.py --missing` runs a small program for each part of Python and lists those that don't work
yet. Using one is an error before the program starts (E0901), and never a surprise while it runs. The page about
[Python in Typhon](language.md) has the details of each part.

### The rules

1. Every parameter and every result has a type. Local variables and most attributes don't need one.
2. An `Any` or an `object` can hold everything. Where it is used as something else, the program tests it, and a wrong
   `cast` is a loud stop. Python would go on.
3. A variable keeps one type. It can be a union, and then a test says which part it is. A class has the attributes that
   `__init__` and its body give it.
4. An `int` is not a `float` when it is passed to a function, because Python keeps it as an `int` and prints it like
   one. `typhon check` reports it. `typhon run` and `typhon build` take the parameter for an `int | float` instead.
   Mixing them in arithmetic is fine.
5. A value that can be `None` is tested before it is used.
6. Imports are fixed before the program runs, and so are the texts for `eval` and `exec`.
7. Compare values with `==`. Use `is` only for `None` and ordinary objects.

**If `typhon check` passes, the program compiles.** Anything else is a bug in Typhon.

### Scripts without types

Existing Python doesn't need typing by hand. `typhon run` and `typhon build` look at how the whole program uses each
value, work out the types that nobody wrote, and start if they find all of them. The file stays as it is.
`typhon check --fix` writes them into it:

```diff
 class Account:
-    def __init__(self, owner, balance=0):
+    def __init__(self, owner: str, balance: int = 0) -> None:
         self.owner = owner
         self.balance = balance
-        self.log = []
+        self.log: list[tuple[int, int]] = []
```

- **It only adds types,** which Python ignores when it runs, and changes that can't break anything. The program does the
  same as before.
- **A guess says that it is one.** Where nothing in the program proves a type, there is a comment to confirm it.
- **Vague types get replaced.** `list`, `dict` and `Any` become what they really hold.
- **What it can't decide, it asks.** The rest are errors with a line and a reason.
- **A value that might be `None`** may be used in such a script. If it is `None`, the program raises Python's exception or
  stops. Once the types are written down, `typhon check` asks for a test.

Strict mode needs written types.

## 3. The same answer, or a loud stop

**The same output, the same exceptions and the same order of effects as CPython 3.15.** That covers details such as
negative floor division, `round` going to the nearest even number, and `sum()` of floats, which CPython computes more
accurately than a plain loop.

These are the only differences:

1. The order of a `set` with text in it, which changes with every run of CPython as well. Sets of numbers have
   CPython's order.
2. The depth at which `RecursionError` is raised, where Python's library or its faster calls count in another way. Without
   an `except RecursionError`, that is the end of the stack, some million calls deep. The program ends with the error
   then, also where Python would catch it with `except Exception`. Running out of memory stops the program.
3. The values that `id()` returns.
4. A parameter of type `Iterable` or `Sequence` is a list inside of the function, whatever was passed. Only the text of
   an `IndexError` shows it. Where more could show it, that is an error before the program starts.
5. An iterator that raised "changed size during iteration" ends after that. Python raises the same error again.
6. What nobody sees unless they print it: how often `__eq__` and `__hash__` are asked while something is searched, that
   Python asks for `x.__len__()` before `list(x)` and the like go over an object, and when a circle of objects that nobody
   has any more goes away.
7. On Linux with an ARM processor, the last digit of `math.gamma`, `math.lgamma` and `NormalDist.inv_cdf` depends on how
   CPython was built. Typhon does it like the CPython in Docker's official image. Just as open is which zero
   `math.fmin(-0.0, 0.0)` returns on Intel.
8. When a program stops, in one case. If a loop only calculates and has a single check, on floats, `typhon build` tests
   it once after the loop, so that several rounds can run at the same time. The error is the same, but it comes when the
   loop has ended. `typhon run` stops at once.
9. The folder `.typhon_cache`, which `typhon run` makes at the top of a project. A program that lists the files there
   sees it, like the `__pycache__` of Python.

**A loud stop is not an exception.** An exception is Python's own answer, and the program exits with 1. Where Typhon
can't go on although Python would, it says so and exits with 3. Errors in the code or the command exit with 2.
`typhon why` lists all of these cases. The ones to know:

- `a ** b` for two `int`s with a negative `b`, because Python would switch to a `float` there.
- A few places where CPython's answer depends on which objects happen to be the same, mostly with NaN.
- Text files in another encoding than UTF-8.
- A `cast`, a `TypeIs` or a `TypeGuard` that says something wrong about a value.
- Giving up a generator inside of a `with` or a `try`, unless only a loop had it.
- Changing the size of a `bytearray` before a `memoryview` of it is released, by `with` or `.release()`. Python only
  raises a `BufferError` while the view still exists.

## 4. What is found before the program runs

Types are only the start. Typhon follows the values through the program, also into the functions that are called:

```text
error[E0402]: this always raises `IndexError`
  --> certain.py:2:12
   |
 2 |     return xs[len(xs)]
   |            ^^^^^^^^^^^ this is always outside of the list
```

There are three answers to anything that can go wrong:

- **It always fails.** Then it is an error, in every mode.
- **It never fails.** Then there is no check, and no cost.
- **It depends.** Then the program keeps Python's check. `typhon why` shows those that cost something, and strict mode
  doesn't accept them.

### Strict mode

`--strict`, for `typhon check` and `typhon build`, accepts nothing that could go wrong unseen:

| Rule | What it asks for |
|---|---|
| E0401 | Every number fits in 64 bits, every divisor isn't zero, every index and key exists. Each function is judged by itself, whoever calls it |
| E0403 | Every exception that can come from input, files or lookups is caught somewhere on its way up |
| E0404 | No list, dictionary or object as a default, because all calls would share it |

The message has the proof that is missing:

```text
error[E0401]: this could need more than 64 bits
  --> squares.py:4:9
   |
 4 |         total += i * i
   |         ^^^^^^^^^^^^^^ `total` is at least 0, without an upper limit and `i * i` is at least 0, without an upper limit
   |
help: with these limits, everything in this function is proven
   |
 2 +     assert n <= 1_000_000
 3 |     total = 0
```

- **The limit isn't a guess.** Typhon searches for the widest round number that proves the whole function.
- **What passes has no hidden checks.** Only the `assert`s that you can see are left, usually before the loop.
- **What it doesn't cover:** running out of memory, recursion that needs more than the stack, and Ctrl-C. An `assert`
  and `sys.exit` are decisions, so they may end the program.

Some things can't be proven by anyone. Whether every Collatz sequence stays below 64 bits is an open question in
mathematics, so there the limit has to be an `assert` inside the loop.

## 5. How values are stored

| Python type | Native form |
|---|---|
| `int` | One 64-bit register. A function whose numbers outgrow it goes on in a second version of itself, with numbers of any size. `typhon build` compiles both, unless it can prove that the second one is never needed |
| `int` in a list or an object | 64 bits. A larger one is the address of a number next to the object. While there is one, functions that work with ints in objects run in their second versions, which are slower |
| `float`, `bool` | A 64-bit float, one byte |
| `tuple`, and small classes that never change | Their parts in registers, with no allocation. Typhon finds out by itself whether anybody changes one, or asks which one it is |
| Other classes | A pointer to a fixed layout |
| `list[T]`, `dict[K, V]`, `set[T]` | The values themselves in one block, not pointers to them. Dictionaries keep their order |
| `str` | UTF-8, with its size and its number of characters |
| `T \| None` | A null pointer, or a flag next to the value |

## 6. How it works

```text
 source ──▶ parser ──▶ checker ──▶ typed IR ──▶ proofs ──┬──▶ machine code ──▶ our linker ──▶ runs in memory
                                                         │                                    typhon run
                                                         └──▶ LLVM text ──▶ clang ──▶ one file to ship
                                                                                              typhon build
```

**Two modes, one meaning.** Both start from the same IR, so they can't disagree about what a program means, and every
test compares them.

| | `typhon run` | `typhon build` |
|---|---|---|
| For | Writing and testing | Shipping |
| Optimizes for | The time until your program has finished | The speed of your program, whatever it takes |
| Backend | Our own, on several threads | LLVM at its highest level, runtime included |
| Looks at | One function at a time | The whole program: what all callers pass, what is stored and what is returned |
| Reuses | The machine code of every function that didn't change | Nothing |
| Result | Code in memory | One file that needs nothing installed |

Five ideas carry the design.

1. **The checker trusts nobody.** Signatures have types, so each function is checked alone, using only the signatures
   that it mentions. A test of a variable holds until the variable changes. A test of an attribute holds until something
   could have changed the object, and from then on the program tests it again.
2. **Signatures are firewalls.** Editing the body of a function can't change how another one with written types is
   checked. There is one exception: what an `Any` or an `object` can be comes from the whole program. The incremental
   system is one fingerprint per function, taken from its IR with everything inlined. If the fingerprint is known, the
   machine code is reused. Code contains no addresses, so it can be stored on disk and linked again as it is. Everything
   before the machine code runs again after each change: parsing, checking and proving.
3. **One IR.** Typed operations in blocks, 16 bytes each, in one flat array. It has a readable form
   (`typhon build --emit ir`), and debug builds verify it after every step.
4. **A test is part of the program.** The IR has one operation for "stop here unless this holds". So the length of a
   list, the limits of a loop and the size of a number are all facts for the same proof, and both backends only see the
   tests that are left.
5. **Backends stay behind one door.** Each one only translates the final IR, and could be replaced without touching
   anything else.

**The machine code of `typhon run` comes from Typhon itself,** in three steps for each function. The first one chooses
instructions, backwards through each block, so that whatever nobody asks for is left out and a comparison or an address
becomes part of the instruction that uses it. The second one gives every value a register, in one pass. What has to go to
memory goes there once, where it was made. The third one writes the bytes. What almost never happens comes after the rest
of the code. A processor is one file, with its registers and its instructions: one for ARM64, one for x86-64. In debug
builds, a checker follows every value through the registers and stops where a wrong one would be read.

**A program that fails costs nothing until it does.** Every check that can fail jumps to code kept far away from the
loop. The places for the traceback aren't recorded while the program runs. They are found afterwards, from the return
addresses on the stack. Inside of a `try`, only calls that can raise something are tested.

**Memory follows one rule.** A value is freed right after its last use. Only objects with a `__del__` stay for as long as
in CPython, because somebody could see the difference. Objects count their owners, but passing one to a function, or
reading it out of a list, only lends it. Objects that own each other in a circle are found by a collector that only looks
at classes where that is possible.

### The passes

Typhon only does what LLVM can't, because it needs to know Python's rules.

| Pass | What it does |
|---|---|
| **Inline** | Merges small functions into their callers, and unrolls short recursive ones |
| **Values** | Finds tuples and small classes that don't have to be objects, also if a function inside of another one uses them |
| **Ranges** | Proves that numbers fit, indexes exist, and divisors aren't zero, for ints and floats |
| **Loans** | Finds out who owns each object. Most uses only borrow, so they count nothing, as long as nothing can take the object from the place that owns it. For `tree.root.name` those are the attributes `root` and `name` and whatever has the tree |
| **Objects** | Gives a new object the memory of one that went away, and takes it back later. A few instructions do that, and nobody has to be called |
| **Trial loops** | Tests all limits of a loop once before it, and runs a version without tests if they hold |
| **Sums** | Adds up many items at once. Overflows and failed tests of items only leave a mark, and then the loop runs again with all of its tests |
| **Vanish** | Turns objects and exceptions that nobody else sees into plain values |
| **Tables** | Puts lists and tuples that are written out and only read into the program itself |
| **Growing** | Keeps the size of a text or a list in registers while a loop adds to it |
| **Effects** | Works out what each function can do: fail, print, read or change variables |

**Ranges do the most work.** A check that is proven away costs nothing, and it no longer keeps the backend from
optimizing the rest. There are three sources of proof:

1. Arithmetic on known ranges gives known ranges.
2. A test tells both of its branches something. After `if n > 0` or `assert n > 0`, `n` can't be 0. After `d * d <= n`,
   `d` can't be larger than the root of `n`.
3. Loops take time. A counter that starts at zero and goes up by one needs decades to leave 64 bits.

The third one needs care. LLVM can replace a loop with a formula, and be done with any number of rounds at once. So
`typhon build` uses that proof only for loops that it makes LLVM really run, and keeps the check everywhere else.

## 7. The tool

`typhon help` lists the commands:

| Command | What it does |
|---|---|
| `typhon run app.py` | Compiles in memory and runs |
| `typhon build app.py` | Makes the fastest program it can, in one file. `--emit ir` and `--emit asm` show what becomes of it |
| `typhon check app/` | Types and rules, for files and folders. `--fix` writes missing types and changes that can't break anything, `--diff` only shows them |
| `typhon why app.py:12` | What a line costs, what is proven and why the rest isn't. It also takes a function (`app.py:area`) or an error (`E0201`), and without a question it prints all rules on one page |
| `typhon clean` | Deletes what was kept for the project, and with `--all` also what belongs to no project |
| `typhon update` | Replaces Typhon with the newest version, or with the one that is named. The script that installs Typhon is a part of the program, and does this too |

**Errors come in two lengths.** People get the short version above. `--json` has the whole chain of reasoning, with
edits that a program can apply.

**What an `Any` hides matters.** So an `Any` isn't a way around the checker: the program tests it wherever it is used, and
`typhon check --fix` replaces it by what is really in there.

**What is kept belongs to the project.** Compiled programs are in `.typhon_cache` at its top, and go away with it. They
are machine code that gets run, and a project can come from anywhere. So each file ends with a seal, a SipHash of a
random key, the build of Typhon, the name of the file and everything in it. The key is in the folder of the user, where
nobody else can read it. A file without the right seal is as good as none.

**The rules come from the compiler.** `typhon why` prints the same error codes and examples everywhere, and a test
compiles every example.

Typhon doesn't rebuild what is already good. uv manages packages, Ruff formats and lints, and ty or Pyrefly work in the
editor with the same code.

## 8. Dependencies

| | What | Why it earns its place |
|---|---|---|
| **Libraries** | None | |
| **Tool** | `clang` 18 or newer, for `typhon build` only | It is LLVM's optimizer and a linker in one |
| **Script** | `sh` with `curl` and `tar`, for `typhon update` only | It installs Typhon anyway, and Typhon needs no HTTPS of its own |

Everything is Typhon's own, written with Rust's standard library: parser, checker, error messages, JSON, hashing, the
code generator and the linker for `typhon run`, big numbers, printing and reading floats, Unicode, files. Compiled programs don't even
contain Rust's standard library. They need nothing but the system's C library.

**The rule for adding one:** it must save more than 5,000 lines, have a license that suits code linked into users'
programs, and stay behind a single file so that it can be removed.

LLVM gets its programs as text. So there is no binding and no LLVM to build, any version from the last years will do,
and what Typhon hands over can be read.

## 9. How we know that it is right

1. **CPython is the specification.** It is exact, executable, and already installed.
2. **Three-way comparison.** Every test runs on CPython, with `typhon run` and with `typhon build`, and compares output,
   exit code and traceback. Any disagreement is a bug.
3. **Random programs** go through the same comparison. A new feature isn't done until one of the generators uses it.
4. **Memory is watched.** Debug builds overwrite what was freed, and complain if anything is left at the end. The runtime
   only allows unsafe Rust in the modules that its root marks, and each of them hides one kind of it.
5. **Proofs are watched.** On request, a debug build makes programs that test everything it has proven.
6. **The parser gets every file of Python's own library, and thousands of damaged programs.** It must never crash, and
   never accept what Python rejects.
7. **Types come out and go in again.** A script takes them out of all tests, and lets Typhon find them.

[Testing](testing.md) says how to run all of this.

The random programs keep earning their place. They found that LLVM on ARM compiled `x if x < 0.0 else 0.0` to an
instruction that gives `-0.0` where Python gives `0.0`, for C programs as well.

## 10. Layout

Each crate is one step, does one thing, and only knows the ones before it. Cargo enforces that. A new language would need
its own `syntax` and `check`, and get the rest for free.

```text
crates/
  abi/         what compiled code and the runtime agree on
  runtime/     memory, text, dictionaries, big numbers, files
  base/        errors, JSON, and the part of Python's library that is written in Python, with tables of what it needs
  syntax/      lexer, parser, syntax tree
  check/       types and rules, and finding types
  ir/          the IR and the proofs on it
  lower/       from syntax tree to IR, inlining
  native/      typhon run: machine code, the linker, reuse
  llvm/        typhon build
  insight/     why, strict mode, certain failures
  typhon/      the command line, the cache, and all tests that run programs
tests/         programs, failures, errors, answers, speed, generators
```

Slices by feature, with one folder for `if` and one for `for`, work well in an application. In a compiler, every feature
passes through every step, so slices would tie all steps together, and none could be tested or reused alone.

## 11. Where the ideas come from

| From | Typhon takes | It leaves |
|---|---|---|
| **[Mojo](https://docs.modular.com/mojo/)** | Values that are freed right after their last use, and speed that you opt into step by step | New syntax |
| **[Rattle](https://github.com/anthropics/rattle)** | One internal language with an exact meaning that everything else is checked against | Writing proofs |
| **[Blood](https://github.com/anomalyco/blood)** | LLVM as text, and commands that let an agent ask about the code | Ownership words in every signature |
| **[Zig](https://ziglang.org)** | Traces recorded only when something fails | Manual memory management |
| **[Rust](https://www.rust-lang.org)** | Errors that teach | Lifetimes |

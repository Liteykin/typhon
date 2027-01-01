# Typhon

**Ty**ped Pyt**hon**, compiled to native code.

Typhon code is Python code with types, and nothing else: no new language, no new syntax. This compiler turns it into one
small and fast program. [The website](https://liteykin.github.io/typhon/) shows what it does.

```python
from dataclasses import dataclass


@dataclass(frozen=True)
class Point:
    x: float
    y: float


def farthest(points: list[Point]) -> float:
    return max((p.x * p.x + p.y * p.y) ** 0.5 for p in points)


print(farthest([Point(3.0, 4.0), Point(1.0, 2.0)]))
```

```console
$ typhon run points.py
5.0
```

- **Still Python.** Every program also runs on CPython 3.15 and gives the same answers there. What Typhon can't do yet
  should be an error with a message. Another answer is a bug.
- **Fast.** Realistic programs run about 16 times as fast as on CPython. [Compared with Rust](#speed), they need about
  a third more processor cycles.
- **Errors before the start.** `typhon check` finds wrong types, and also calls, indexes and keys that are certain to
  fail.
- **Types for free.** Scripts without types run too: Typhon works the types out, and starts if it finds all of them.
  `typhon check --fix` writes them into the file.
- **No external dependencies.** Not a single crate from outside: everything from the parser to the code generator is
  Typhon's own. Only `typhon build` and `typhon update` call tools of your system: `clang` with its LLVM, and `curl`,
  `tar` and the like.
- **Small.** One file to install and no runtime. A finished "hello" takes 34 KB.

> Typhon is young. The language is there, but much of the standard library isn't yet, and it doesn't use packages from
> PyPI.

## Install

On a Mac with Apple silicon, or on Linux with x86-64 or ARM64:

```sh
curl -fsSL https://raw.githubusercontent.com/Liteykin/typhon/main/scripts/install.sh | sh
```

On Windows with x86-64 or ARM64, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/Liteykin/typhon/main/scripts/install.ps1 | iex
```

It is one file, and needs neither Python nor Rust. Only `typhon build` needs something else, a `clang` on your computer.
[More about installing](docs/install.md), also from source.

## Use

| | |
|---|---|
| `typhon run app.py` | Compiles in an instant and runs |
| `typhon build app.py` | Makes the fastest program that LLVM can, as one file to ship |
| `typhon check app.py` | Finds problems. `--fix` also writes types and safe changes, `--diff` only shows them |
| `typhon why app.py:12` | What a line, a function or an error code means, and what it costs |
| `typhon clean` | Deletes what was kept in the project to start faster |
| `typhon update` | Replaces itself with the newest version |

`typhon check --strict` and `typhon build --strict` accept nothing that could go wrong unseen: every number has to fit,
every index has to exist, and every exception has to be caught.

## Where it stands

<p>
  <a href="https://github.com/Liteykin/typhon/tree/metrics"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Liteykin/typhon/metrics/progress-dark.svg">
    <img width="414" src="https://raw.githubusercontent.com/Liteykin/typhon/metrics/progress-light.svg" alt="How much of Python works: its syntax, built-ins, methods, exceptions and library, as bars. The link has the numbers as text.">
  </picture></a>
  <a href="https://github.com/Liteykin/typhon/tree/metrics"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Liteykin/typhon/metrics/quality-dark.svg">
    <img width="414" src="https://raw.githubusercontent.com/Liteykin/typhon/metrics/quality-light.svg" alt="Numbers about quality, such as the test coverage, and how they have changed. The link has them as text.">
  </picture></a>
</p>

A merge into `main` measures this again. [The same numbers as text](https://github.com/Liteykin/typhon/tree/metrics)
also say what changed since the time before, and the thin lines show the last 50 times. The instructions are the mean of
the realistic programs below that stayed the same in that time, because a shared computer can't tell how long something
takes.

Each part of the language has a small program. It counts if Typhon prints exactly what CPython prints, so this measures
breadth and not every detail. A name of the library counts if a program can import it. Completing the library is what
happens right now, and `python3 tests/support/count.py --missing` lists what is left.

## Speed

The same programs with Typhon, in Rust and on CPython, on an Apple M2 Pro. Rust is 1, and less is better:

| | Time | Cycles | Memory | File size |
|---|--:|--:|--:|--:|
| **12 realistic programs** | | | | |
| `typhon build` | 1.37 | 1.32 | 1.16 | 0.91 |
| `typhon run`, with compiling | 1.55 | 1.65 | 3.70 | – |
| CPython | 22.0 | 19.3 | 3.30 | – |
| **65 small programs** | | | | |
| `typhon build` | 0.84 | 0.80 | 1.01 | 0.34 |
| `typhon run`, with compiling | 1.34 | 1.30 | 4.00 | – |
| CPython | 22.4 | 19.6 | 3.86 | – |

The realistic programs each do a whole job. They were written for this comparison: [`chess`](tests/speed/large/chess.py)
counts moves, [`documents`](tests/speed/large/documents.py) reads and writes JSON,
[`interpreter`](tests/speed/large/interpreter.py) runs a small language, [`learning`](tests/speed/large/learning.py)
trains a neural network, [`logs`](tests/speed/large/logs.py) sums up a web server's log,
[`markdown`](tests/speed/large/markdown.py) makes HTML, [`orders`](tests/speed/large/orders.py) runs a shop,
[`packing`](tests/speed/large/packing.py) compresses data, [`patterns`](tests/speed/large/patterns.py) matches regular
expressions, [`rays`](tests/speed/large/rays.py) draws a scene, [`routes`](tests/speed/large/routes.py) finds ways on a
map, and [`sheet`](tests/speed/large/sheet.py) is a spreadsheet. The small programs try one thing each.

These numbers are geometric means, and they hide the worst cases: `documents` needs 3 times the cycles of Rust, and
`sheet` 2.4 times. `typhon check` takes 7 ms for a typical program of these, `typhon build` 105 ms, and `rustc -O`
186 ms. [All programs, and how they are measured](docs/performance.md)

A merge into `main` measures each program again, and [this table shows what has
changed](https://github.com/Liteykin/typhon/blob/metrics/speed.md).

## Documentation

- [Installing](docs/install.md)
- [Python in Typhon](docs/language.md): what works, and where it differs
- [The design](docs/spec.md), and the [roadmap](docs/roadmap.md)
- [Speed](docs/performance.md), measured against CPython and Rust
- [Testing](docs/testing.md), [contributing](CONTRIBUTING.md), and [security](SECURITY.md)
- `typhon why` without a file prints all rules on one page, for people and AI models

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option. Parts that come
from others are listed in [docs/third-party.md](docs/third-party.md).

Unless you state otherwise, any contribution that you submit for inclusion in Typhon, as defined in the Apache 2.0
license, is licensed as above, without any additional terms.

"""Writes `docs/performance.md`, the page with all numbers."""

import math
import os
import platform
import statistics
from collections.abc import Iterable
from datetime import date
from pathlib import Path

from bench.measure import KINDS, ROOT, RUST, SMALLEST, TYPHON, Case, Numbers, computer, output
from bench.report import mean, short

type All = dict[Case, dict[str, Numbers]]

FOLDERS = {
    "large": (
        "Realistic programs",
        """Each one does a whole job, and mixes classes, texts, dictionaries and recursion as everyday code does. They were
written for this comparison, once in Python and once in Rust, and none is taken from an existing project.""",
    ),
    "small": ("Small programs", "Each one is about a single thing, so they show what is fast and what isn't."),
}
MEASURES = {"time": "Time", "cycles": "Cycles", "ran": "Instructions", "memory": "Memory", "size": "File size"}
SHOWN = ("rust", "checked", "build", "strict", "run", "python")


def row(cells: Iterable[str]) -> str:
    return f"| {' | '.join(cells)} |\n"


def seconds(value: float) -> str:
    if value >= 10:
        return f"{value:.0f} s"
    return f"{value:.2f} s" if value >= 1 else f"{value * 1000:.{0 if value >= 0.1 else 1}f} ms"


def times(ratio: float) -> str:
    return "–" if math.isnan(ratio) else f"{ratio:.{0 if ratio >= 100 else 1 if ratio >= 10 else 2}f}"


def ratio(numbers: dict[str, Numbers], kind: str, measure: str) -> float:
    """How many times as much as Rust a program needs."""
    return numbers[kind].get(measure, math.nan) / numbers["rust"].get(measure, math.nan)


def summary(found: All) -> str:
    text = row(["", *MEASURES.values()]) + row(["---", *["--:"] * len(MEASURES)])
    for kind in SHOWN:
        if all(kind in numbers for numbers in found.values()):
            means = (mean(ratio(numbers, kind, measure) for numbers in found.values()) for measure in MEASURES)
            text += row([KINDS[kind].title, *map(times, means)])
    return text


def against_rust(measure: str, numbers: dict[str, Numbers]) -> str:
    ours, rust = (numbers[kind].get(measure, math.nan) for kind in ("build", "rust"))
    if math.isnan(ours):
        return "–"
    show = seconds if measure == "time" else short
    return f"{show(ours)} / {show(rust)} = **{times(ours / rust)}**"


def tables(found: All) -> str:
    text = "What each program does, and how long it takes:\n\n"
    kinds = ["rust", "build", "run", "python"]
    text += row(["Program", "", *(KINDS[kind].title for kind in kinds), "CPython / `typhon build`"])
    text += row(["---", "---", *["--:"] * (len(kinds) + 1)])
    for case, numbers in found.items():
        name = f"`{case.name}` [py](../{case.python.relative_to(ROOT)}) [rs](../{case.rust.relative_to(ROOT)})"
        factor = numbers["python"]["time"] / numbers["build"]["time"]
        text += row([name, case.about, *(seconds(numbers[kind]["time"]) for kind in kinds), f"**{times(factor)}**"])
    text += "\n`typhon build` / Rust:\n\n"
    text += row(["Program", *MEASURES.values()]) + row(["---", *["--:"] * len(MEASURES)])
    for case, numbers in found.items():
        text += row([f"`{case.name}`", *(against_rust(measure, numbers) for measure in MEASURES)])
    return text


def names(found: All) -> str:
    """The programs of a folder in one line, or a link to them where they are too many."""
    if len(found) > 20:
        return "one thing each, [all listed below](#small-programs)"
    return ", ".join(f"[`{case.name}`](../{case.python.relative_to(ROOT)})" for case in found)


def compiling(found: All) -> str:
    ways = {
        "`typhon check`": ("check", "time"),
        "`typhon build`": ("build", "wait"),
        "`rustc -O`": ("rust", "quick"),
        "`rustc` with the options above": ("rust", "wait"),
    }
    text = "| | |\n|---|--:|\n"
    for way, (kind, name) in ways.items():
        text += row([way, seconds(statistics.median(numbers[kind][name] for numbers in found.values()))])
    return text


def page(found: All) -> str:
    work = "cycles" if all("cycles" in numbers["build"] for numbers in found.values()) else "time"
    ratios = sorted(((ratio(numbers, "build", work), case.name) for case, numbers in found.items()), reverse=True)
    slower = [f"`{name}` ({times(more)})" for more, name in ratios if more > 1.05]
    text = f"""# Performance

The same programs with Typhon, in Rust and on CPython. A script measures all of this and writes this page. Every
program it knows is on it, also those where Typhon loses. The computer has nothing else to do then. GitHub measures
what gets merged on a computer that others use too, so [its
table](https://github.com/Liteykin/typhon/blob/metrics/speed.md) shows what a change did, and this page how fast
Typhon is.

| | |
|---|---|
| Computer | {computer()} |
| Date | {date.today()}, with a load of {os.getloadavg()[0]:.1f} |
| Typhon | {output([TYPHON, "version"]).split()[1]}, with {output(["clang", "--version"]).splitlines()[0]} |
| Rust | {output(["rustc", "--version"]).split()[1]}, `{" ".join([*RUST[1:], *SMALLEST])}` |
| CPython | {platform.python_version()} |

## In short

Rust is 1, and less is better. These are geometric means.

"""
    folders = {folder: {case: all for case, all in found.items() if case.folder == folder} for folder in FOLDERS}
    for folder, (title, _) in FOLDERS.items():
        if folders[folder]:
            text += f"**{title}** ({len(folders[folder])}): {names(folders[folder])}\n\n{summary(folders[folder])}\n"
    text += f"""`typhon build` needs over 5 % more {work} than Rust in {len(slower)} of {len(found)} programs, most in
{", ".join(slower[:8])}.

Compiling one program, the median of all:

{compiling(found)}"""
    for folder, (title, about) in FOLDERS.items():
        if folders[folder]:
            text += f"\n## {title}\n\n{about}\n\n{tables(folders[folder])}"
    return text + """
## How it is measured

- Both versions of a program print the same, use the same algorithm and the same kind of data structures. The Python
  is ordinary code with types. The Rust is safe code with nothing but the standard library, so its `HashMap` has the
  default hash function; faster ones exist outside of it.
- Where the standard tools of both languages differ, each keeps its own. Python's dictionaries remember the order of
  their keys, its `sum` of floats corrects rounding errors, and its texts count letters instead of bytes. Rust doesn't
  do that work.
- A normal build in Rust doesn't notice when a number gets too large. Typhon always does, because Python's numbers have
  any size. The Rust that checks for overflow stops there instead.
- Everything includes the start of the program. `typhon run` begins with an empty cache; without a change in the
  program, the next run doesn't compile again.
- Each value is the lowest of up to 7 runs, and of at least 2 for programs that take long. Memory is the most that the
  program had at one time.
- Strict mode takes only programs that can't fail unseen. Some small programs needed an `assert` or two for that, and
  are in `tests/speed/strict`.

## Measuring it again

This needs `rustc`, `clang` and Python 3.15. It takes about ten minutes, and the computer should have nothing else to
do. On Linux, there are only cycles and instructions if the processor isn't hidden, as on most virtual computers, and
after `sudo sysctl kernel.perf_event_paranoid=2`.

```sh
cargo build --release
python3 tests/speed.py --write docs/performance.md
python3 tests/speed.py fib sort   # a quick look at two of them
```
"""


def write(found: All, path: Path) -> None:
    path.write_text(page(found))

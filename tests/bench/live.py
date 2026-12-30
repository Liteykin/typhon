"""Measures every program next to its Rust version, and tells what a commit has changed.

This also works where others use the computer too. It is fast now and slow then, so a time says little there. But the
instructions of a program are nearly the same in every run, and on every processor of the same kind. Cycles count as a
ratio: the program of Typhon and the one in Rust take turns, so that both have the same luck.
"""

import statistics
import sys
from collections.abc import Iterable, Iterator
from pathlib import Path

from bench.measure import CASES, OUT, ROOT, RUST, SMALLEST, TYPHON, Case, Numbers, computer, memory, once, version
from bench.page import FOLDERS, row, times
from bench.report import mean, short
from support import commits
from support.commits import Entry

HOME = "https://github.com/Liteykin/typhon"
ABOUT = """The same programs with Typhon and in Rust, measured after changes of Typhon. Rust is 1, and less is better:
at 0.5, Typhon needs half as much. Compiling counts instructions too."""
MEASURES = {
    "ran": "Instructions",
    "cycles": "Cycles",
    "memory": "Memory",
    "size": "File size",
    "building": "Compiling",
}
# How often a program runs for its instructions and cycles, and how often for its memory.
RUNS, MEMORY_RUNS = 7, 5
# By so much more than its runs a number has to differ to be a change. The same commit on several computers of GitHub
# differed by up to 1.1 % in instructions, 0.1 % in those for compiling, 1.8 % in memory, and 13 % in cycles, even on
# the same processor.
LEAST = {"ran": 0.01, "cycles": 0.15, "memory": 0.02, "size": 0.01, "building": 0.01}
# So many commits stay in the history, and so many of them are in its table.
KEPT, SHOWN = 100, 20

type Value = list[float]  # Typhon's number, Rust's, and how far apart the runs are, as a part of the number
type Values = dict[str, dict[str, Value]]  # for each program and each measure
type Moves = dict[str, dict[str, float]]  # how much it moved, 0.1 for 10 % more
# An entry has `commit`, `date`, `computer`, `tools`, `start` and `programs` with their values. And since the entry
# before, which can be more than one commit `later`: which programs were `edited`, and what has `changed` in the others.


def in_turns(ours: list[str], rust: list[str], rounds: int) -> list[tuple[Numbers, Numbers]]:
    found = []
    for _ in range(rounds):
        (text, one), (other, two) = once(ours), once(rust)
        if text != other:
            sys.exit(f"{ours[-1]} prints something else than {rust[-1]}")
        found.append((one, two))
    return found


def apart(values: list[float]) -> float:
    """How wide the middle half of the runs is. One unlucky run doesn't change that."""
    low, middle, high = statistics.quantiles(values, method="inclusive")
    return (high - low) / middle


def medians(pairs: list[tuple[Numbers, Numbers]], measure: str) -> Value:
    """A number that hardly differs between two runs."""
    ours, rust = ([numbers[measure] for numbers in one] for one in zip(*pairs, strict=True))
    return [statistics.median(ours), statistics.median(rust), apart(ours)]


def compared(pairs: list[tuple[Numbers, Numbers]]) -> Value:
    """The cycles against those of Rust, which are 1."""
    ratios = [ours["cycles"] / rust["cycles"] for ours, rust in pairs]
    return [statistics.median(ratios), 1, apart(ratios)]


def measured(case: Case) -> dict[str, Value]:
    ours, rust = (str(OUT / f"{case.name}-{who}") for who in ("typhon", "rust"))
    building = [
        once(command)[1]["ran"]
        for command in ([TYPHON, "build", str(case.python), "-o", ours], [*RUST, *SMALLEST, str(case.rust), "-o", rust])
    ]
    running = in_turns([ours], [rust], RUNS)
    most = [(memory([ours]), memory([rust])) for _ in range(MEMORY_RUNS)]
    sizes = [float(Path(file).stat().st_size) for file in (ours, rust)]
    return {
        "ran": medians(running, "ran"),
        "cycles": compared(running),
        "memory": medians(most, "memory"),
        "size": [*sizes, 0],
        "building": [*building, 0],
    }


def entry_of(cases: list[Case]) -> Entry:
    """Measures these programs now."""
    # What Typhon needs to compile and run the smallest program.
    start = once([TYPHON, "run", str(CASES / "small" / "hello.py")], cache="/dev/null")[1].get("ran")
    if not start:
        sys.exit("the processor doesn't count here; on Linux, `sudo sysctl kernel.perf_event_paranoid=2` may help")
    if not memory(["true"]):
        sys.exit("on Linux, measuring the memory needs the program `time`, which isn't here")
    values = {}
    for number, case in enumerate(cases, 1):
        print(f"\r{number} of {len(cases)}: {case.name:20}", end="", file=sys.stderr, flush=True)
        values[case.name] = {
            name: [float(f"{ours:.6g}"), float(f"{rust:.6g}"), float(f"{apart:.2g}")]
            for name, (ours, rust, apart) in measured(case).items()
        }
    print(file=sys.stderr)
    commit, day = commits.newest()
    return {
        "commit": commit,
        "date": day,
        "computer": computer(),
        "tools": tools(),
        "start": start,
        "programs": values,
    }


def tools() -> str:
    clang = version("clang").splitlines()[0]
    return f"{clang} and Rust {version('rustc').split()[1]}"


def moves(before: Values, now: Values, skipped: str = "") -> Moves:
    """What is different for sure: by `LEAST` more than the runs were apart, both times. One measure can be left out."""
    found: Moves = {}
    for name, values in now.items():
        for measure, (ours, _, spread) in values.items():
            old = before.get(name, {}).get(measure)
            if old and measure != skipped:
                change = ours / old[0] - 1
                if abs(change) >= LEAST[measure] + spread + old[2]:
                    found.setdefault(name, {})[measure] = round(change, 4)
    return found


def shown(measure: str, value: Value) -> str:
    """Typhon's number, or how many times as much as Rust where only that is known."""
    ours, rust, _ = value
    if rust == 1:
        return f"{times(ours)} × Rust"
    return short(ours) if measure in ("ran", "building") else f"{short(ours)}B"


def lines(entries: list[Entry]) -> Iterator[tuple[float, str]]:
    """Each change with its line in a table."""
    *_, before, now = entries
    for name, moved in now["changed"].items():
        for measure, change in moved.items():
            numbers = (shown(measure, entry["programs"][name][measure]) for entry in (before, now))
            yield change, row([f"`{name}`", MEASURES[measure], *numbers, f"**{100 * change:+.1f} %**"])


def changed(entries: list[Entry], most: int) -> str:
    """What got better and what got worse, in two tables, with the largest changes first."""
    now, text = entries[-1], ""
    if len(entries) == 1:
        return text
    if not now["changed"]:
        return "No program changed by more than the runs differ.\n"
    found = list(lines(entries))
    for title, sign in ("Worse", -1), ("Better", 1):
        if part := [line for _, line in sorted((sign * change, line) for change, line in found if sign * change < 0)]:
            more = f"\nAnd {len(part) - most} more.\n" if len(part) > most else ""
            head = row([title, "", "Before", "Now", "Change"]) + row(["---", "---", "--:", "--:", "--:"])
            text += f"{head}{''.join(part[:most])}{more}\n"
    return text


def link(entry: Entry) -> str:
    return f"[`{entry['commit']}`]({HOME}/commit/{entry['commit']})"


def compared_with(entries: list[Entry]) -> str:
    """Which commits are compared, and what else is different."""
    now = entries[-1]
    text = f"{link(now)}, {now['date']}"
    if len(entries) == 1:
        return f"{text}, the first one measured.\n"
    before = entries[-2]
    text += f", compared with {link(before)}"
    text += f", {now['later']} changes earlier. All of them did this together.\n" if now["later"] > 1 else ".\n"
    if around(before) != around(now):
        text += f"\nTyphon isn't all that changed. The time before, it was {around(before)}.\n"
    if processor(before) != processor(now):
        both = f"{processor(before)} then and is a {processor(now)} now"
        text += f"\nThe processor was a {both}, so cycles are left out.\n"
    if now["edited"]:
        text += f"\nEdited since then, so left out: {', '.join(f'`{name}`' for name in now['edited'])}.\n"
    return text


def processor(entry: Entry) -> str:
    """GitHub has several, and which one a run gets is luck."""
    return entry["computer"].split(", ")[0]


def around(entry: Entry) -> str:
    """What else can change a number, apart from the processor."""
    return f"{entry['computer'].partition(', ')[2]} with {entry['tools']}"


def everything(now: Entry, cases: list[Case]) -> str:
    """All programs in a table: how many times as much as Rust each one needs."""
    text = row(["Program", *MEASURES.values()]) + row(["---", *["--:"] * len(MEASURES)])
    for case in cases:
        if values := now["programs"].get(case.name):
            source = f"{HOME}/blob/{now['commit']}/{case.python.relative_to(ROOT).with_suffix('')}"
            ratios = (times(ours / rust) for ours, rust, _ in values.values())
            text += row([f"`{case.name}` [py]({source}.py) [rs]({source}.rs)", *ratios])
    for folder in dict.fromkeys(case.folder for case in cases):
        names = (case.name for case in cases if case.folder == folder)
        means = map(times, means_of(now, [name for name in names if name in now["programs"]]))
        text += row([f"**{part}**" for part in (f"Mean of the {FOLDERS[folder][0].lower()}", *means)])
    return text


def means_of(entry: Entry, names: Iterable[str]) -> list[float]:
    """How many times as much as Rust these programs need, for each measure."""
    programs = [entry["programs"][name] for name in names]
    return [mean(values[measure][0] / values[measure][1] for values in programs) for measure in MEASURES]


def history(entries: list[Entry]) -> str:
    """The means of the newest commits in a table. Many small steps in the same direction only show there."""
    newest = entries[-SHOWN:]
    names = commits.steady(newest)
    if not names:
        return "No program is the same in all of these commits.\n"
    text = row(["Commit", "Date", "Processor", *MEASURES.values()]) + row(["---"] * 3 + ["--:"] * len(MEASURES))
    for entry in reversed(newest):
        means = (f"{value:.3f}" for value in means_of(entry, names))
        text += row([link(entry), entry["date"], processor(entry), *means])
    about = f"The means of the programs that are the same in all of these commits, which are {len(names)}."
    return f"{about} Cycles only compare on the same processor.\n\n{text}"


def write(folder: Path, now: Entry, cases: list[Case]) -> str:
    """Adds a commit to the history in this folder, and writes all that shows it. Returns a summary."""
    known = folder / "speed.json"
    entries = commits.earlier(commits.read(known), now["commit"])
    now |= {"later": 0, "edited": [], "changed": {}}
    if entries:
        before = entries[-1]
        now["later"] = commits.later(before["commit"], now["commit"])
        # Another program has other numbers, but not because of Typhon.
        between = commits.git("diff", "--name-only", f"{before['commit']}..{now['commit']}", "--", CASES)
        files = {(ROOT / name).with_suffix("") for name in between.splitlines()}
        edited = [case.name for case in cases if case.python.with_suffix("") in files]
        now["edited"] = [name for name in edited if name in before["programs"]]
        same = {name: values for name, values in now["programs"].items() if name not in edited}
        other_processor = processor(before) != processor(now)
        now["changed"] = moves(before["programs"], same, skipped="cycles" if other_processor else "")
    entries = [*entries, now][-KEPT:]
    folder.mkdir(parents=True, exist_ok=True)
    commits.save(known, entries)
    head, every = compared_with(entries), everything(now, cases)
    (folder / "speed.md").write_text(
        f"# How fast Typhon is\n\n{ABOUT}\n\n{head}\n{changed(entries, 1000)}\n## All programs\n\n{every}\n"
        f"Measured on {now['computer']} with {now['tools']}.\n\n## History\n\n{history(entries)}"
    )
    # A comment for the pull request, if Typhon did something and not another compiler or system.
    if now["changed"] and around(entries[-2]) == around(now):
        (folder / "comment.md").write_text(f"{head}\n{changed(entries, 10)}")
    details = f"<details><summary>All programs, against Rust</summary>\n\n{every}\n</details>\n"
    return f"## Speed\n\n{head}\n{changed(entries, 1000)}\n{details}"

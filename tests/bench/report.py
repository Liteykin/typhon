"""What the numbers mean: how far from Rust each program is, and what changed since the last time."""

import math
import statistics
from collections.abc import Iterable, Sequence

from bench.measure import History, Numbers, Result

# What is compared, and from which change on it is worth a line. The number of instructions hardly
# depends on what else the computer does, but the time and the cycles do.
MEASURES = {
    "cycles": ("cycles", 0.04),
    "ran": ("instructions", 0.01),
    "memory": ("memory", 0.05),
    "size": ("size", 0.01),
    "generated": ("code", 0.01),
    "building": ("compiling", 0.15),
}


def mean(ratios: Iterable[float]) -> float:
    """The geometric mean, in which a ratio of 2 and one of 0.5 cancel out."""
    known = [math.log(ratio) for ratio in ratios if not math.isnan(ratio)]
    return math.exp(statistics.fmean(known)) if known else math.nan


def ratio(ours: Numbers, theirs: Numbers, measure: str) -> float:
    return ours.get(measure, math.nan) / theirs.get(measure, math.nan)


def short(value: float) -> str:
    for size, unit in ((1e9, "G"), (1e6, "M"), (1e3, "k")):
        if value >= size:
            return f"{value / size:.{0 if value >= 100 * size else 1}f}{unit}"
    return f"{value:.0f}" if value >= 10 else f"{value:.2f}"


def compare(pairs: Sequence[tuple[Result, Result]], history: History, top: int) -> bool:
    """Prints each program next to its Rust version. Returns whether something got worse."""
    print(f"{'':20}" + "".join(f"{title:>22}" for title, _ in MEASURES.values()))
    print(f"{'':20}" + "".join(f"{'Typhon  Rust  ratio':>22}" for _ in MEASURES))
    for ours, theirs in pairs:
        cells = ""
        for name in MEASURES:
            both = f"{short(ours.numbers.get(name, math.nan)):>9}{short(theirs.numbers.get(name, math.nan)):>7}"
            cells += f"{both}{ratio(ours.numbers, theirs.numbers, name):>6.2f}"
        print(f"{ours.program:20}{cells}" + ("" if ours.answer == theirs.answer else "  prints something else!"))
    print(f"{'mean':20}" + "".join(f"{mean(ratio(o.numbers, t.numbers, m) for o, t in pairs):>22.3f}" for m in MEASURES))

    gaps = [(ratio(o.numbers, t.numbers, name), name, o) for o, t in pairs for name in MEASURES]
    gaps = sorted((gap for gap in gaps if gap[0] > 1.02), key=lambda gap: gap[0], reverse=True)
    print(f"\nFarthest from Rust, {min(top, len(gaps))} of {len(gaps)}:")
    for factor, name, result in gaps[:top]:
        old = history.before(result)
        was = f"  was {factor * ratio(old.numbers, result.numbers, name):.2f}" if old else ""
        print(f"  {factor:6.2f} x  {MEASURES[name][0]:13}{result.program}{was}")
    return changes([ours for ours, _ in pairs], history)


def changes(results: Iterable[Result], history: History) -> bool:
    """Prints what is different from the last version of Typhon. Returns whether something got worse."""
    lines: list[tuple[float, str]] = []
    since = ""
    for result in results:
        old = history.before(result)
        if not old:
            continue
        since = max(since, f"{old.at} {old.commit}")
        for name, (title, least) in MEASURES.items():
            change = ratio(result.numbers, old.numbers, name) - 1
            if abs(change) >= least:
                numbers = f"{short(old.numbers[name])} -> {short(result.numbers[name])}"
                lines.append((change, f"  {change:+7.1%}  {title:13}{result.program}  ({numbers})"))
    if since:
        worse, better = sorted((l for l in lines if l[0] > 0), reverse=True), sorted(l for l in lines if l[0] < 0)
        print(f"\nSince {since.strip()}: {len(better)} better, {len(worse)} worse")
        for _, line in worse + better[:20]:
            print(line)
    return any(change > 0 for change, _ in lines)


def projects(results: Sequence[Result], history: History) -> bool:
    """Prints what the compiler itself needs. Returns whether something got worse."""
    print(f"{'':44}{'files':>7}{'lines':>9}{'time':>9}{'cycles':>9}{'per line':>10}{'memory':>9}")
    for result in results:
        numbers = result.numbers
        cycles, lines = numbers.get("cycles", math.nan), numbers["lines"]
        cells = f"{numbers['files']:>7.0f}{lines:>9.0f}{numbers['time'] * 1000:>7.0f}ms{short(cycles):>9}"
        name = result.program if len(result.program) < 44 else f"...{result.program[-40:]}"
        print(f"{name:44}{cells}{short(cycles / max(lines, 1)):>10}{short(numbers['memory']):>9}")
    return changes(results, history)

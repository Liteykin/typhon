"""Puts the newest numbers into the website:

    python3 tests/support/website.py FOLDER

The folder has the `metrics.json` and `speed.json` of the branch `metrics`. A number belongs where the page has its name
as `data-number`, and a bar is as long as `--bar` says, where 1 is the whole width. The tables with the programs are
between two comments, and are written anew. What the metrics don't have is the work of `website_examples.py`.
"""

import ast
import re
import sys
import tomllib
from datetime import date
from html import escape
from math import ceil, log2
from pathlib import Path
from statistics import geometric_mean

import commits
from commits import Entry

ROOT = commits.ROOT
PAGE = ROOT / "website/index.html"
SOURCE = "https://github.com/Liteykin/typhon/blob/main"
PLACE = re.compile(r'data-number="([^"]+)"( style="--bar: [\d.]+")?>[^<]*<')
TABLES = re.compile(r"(<!-- programs -->\n).*?( *<!-- end of the programs -->)", re.DOTALL)
# The folders in `tests/speed` that the page shows, with a title and what is in them.
GROUPS = {
    "known": (
        "Programs that others chose",
        f"""They come from <a href="{SOURCE}/docs/benchmarks.md">well-known collections</a>, such as pyperformance and the
        Computer Language Benchmarks Game.""",
    ),
    "large": ("Programs that do a whole job", "They were written for this comparison, once in Python and once in Rust."),
}


def last(file: Path) -> Entry:
    return (commits.read(file) or sys.exit(f"{file} has no numbers"))[-1]


def times(value: float) -> str:
    return f"{value:.{0 if value >= 9.95 else 1 if value >= 0.95 else 2}f}"


def against_rust(programs: Entry) -> dict[str, float]:
    """How many times the cycles of Rust each program takes, if there is one in Rust."""
    return {name: values["cycles"][0] / values["cycles"][1] for name, values in programs.items() if "cycles" in values}


def against_python(programs: Entry) -> dict[str, float]:
    """How many times as fast as on CPython each program is, by its cycles."""
    return {name: values["python"][1] / values["python"][0] for name, values in programs.items() if "python" in values}


def before_python_was_measured() -> dict[str, str]:
    """The same for metrics that don't have it. Once all have it, this can go."""
    text = (ROOT / "docs/performance.md").read_text()
    large = text[text.index("## Realistic programs") : text.index("## Small programs")]
    found = [float(each) for each in re.findall(r"\| \*\*([\d.]+)\*\* \|$", large, re.MULTILINE)]
    [computer] = re.findall(r"^\| Computer \| (.*?),", text, re.MULTILINE)
    return {"python": f"{geometric_mean(found):.0f}", "compared": f"{len(found)}", "where": f"an {computer}"}


def tables(speed: Entry) -> str:
    """A figure for each group, all with the same scale."""
    groups = {}
    for folder in GROUPS:
        here = {path.stem for path in (ROOT / "tests/speed" / folder).glob("*.py")}
        programs = {name: values for name, values in speed["programs"].items() if name in here}
        if against_rust(programs):
            groups[folder] = programs, {name: why for name, why in speed.get("problems", {}).items() if name in here}
    if not groups:
        sys.exit("speed.json has none of the programs that the page shows")
    marks = [mark for programs, _ in groups.values() for steps in on_the_scale(programs).values() for mark in steps.values()]
    # There is room for the slowest and the fastest mark, and at least for 8 times.
    after, before = max(3, ceil(max(marks))), max(0, -min(marks))
    return "".join(table(folder, *group, after, before) for folder, group in groups.items())


def on_the_scale(programs: Entry) -> dict[str, dict[str, float]]:
    """How far to the right of the line each program is, where every step doubles what it takes."""
    rust, python = against_rust(programs), against_python(programs)
    return {
        name: {"typhon": log2(ratio)} | ({"cpython": log2(ratio * python[name])} if name in python else {})
        for name, ratio in sorted(rust.items(), key=lambda each: each[1])
    }


def table(folder: str, programs: Entry, problems: dict[str, str], after: int, before: float) -> str:
    """The programs of a folder with the fastest first, and below them those that have no place on the scale."""
    title, about = GROUPS[folder]
    rust, python = against_rust(programs), against_python(programs)
    words = f"""{about}</p>
      <p>On average, Typhon takes {times(geometric_mean(rust.values()))} times as long as Rust, and
        {times(max(rust.values()))} times in the worst case."""
    who = {"typhon": "Typhon"}
    if python:
        who["cpython"] = "CPython"
        worst = min(python.values())
        words += f"""
        It is {times(geometric_mean(python.values()))} times as fast as CPython, {"but slower" if worst < 1 else "and still faster"}
        in the worst case, at {times(worst)} times its speed."""
    key = " ".join(f'<span class="key {mark}">{label}</span>' for mark, label in who.items())
    scale = "".join(f'<i style="--at: {at}">{f"{2**at} ×" if at else "Rust"}</i>' for at in range(after + 1))
    heads = "".join(f'<th scope="col" class="hidden">{label} / Rust</th>' for label in who.values())

    rows = ""
    for name, steps in on_the_scale(programs).items():
        program = ROOT / f"tests/speed/{folder}/{name}.py"
        does = re.split(r"[,:.]\s", ast.get_docstring(ast.parse(program.read_text())) or "")[0].removesuffix(".").replace("`", "")
        style = "; ".join(f"--{mark}: {step:.3f}" for mark, step in steps.items())
        cells = "".join(f'<td class="{mark}"><b>{times(2**step)}</b></td>' for mark, step in steps.items())
        rows += f"""\
          <tr style="{style}">
            <th scope="row"><a href="{SOURCE}/tests/speed/{folder}/{name}.py">{name.replace("_", " ")}</a></th>
            <td>{escape(does)}</td>{cells}
          </tr>
"""
    notes = ""
    if alone := sorted(programs.keys() - rust.keys(), key=lambda name: (-python.get(name, 0), name)):
        each = [name.replace("_", " ") + (f" {times(python[name])} ×" if name in python else "") for name in alone]
        than = ", and so many times as fast as on CPython" if python else ""
        notes += f'    <p class="note">Without a version in Rust{than}: {", ".join(each)}.</p>\n'
    if problems:
        each = [f"{name.replace('_', ' ')} ({escape(re.sub(r"`| \(E\d+\)", "", why), quote=False)})" for name, why in problems.items()]
        notes += f'    <p class="note">These don’t run yet: {", ".join(each)}.</p>\n'
    return f"""\
    <div class="words group">
      <h3>{title}</h3>
      <p>{words}</p>
    </div>
    <table class="speed" style="--after: {after}; --before: {before:.3f}">
      <caption>{key} <span class="scale" aria-hidden="true">{scale}</span></caption>
      <thead><tr><th scope="col">Program</th><th scope="col">What it does</th>{heads}</tr></thead>
      <tbody>
{rows}      </tbody>
    </table>
{notes}"""


def newest(folder: Path) -> tuple[dict[str, str], dict[str, float], str]:
    """What the page says, how long its bars are, and its figures."""
    metrics, speed = last(folder / "metrics.json"), last(folder / "speed.json")
    if metrics["commit"] != speed["commit"]:
        sys.exit(f"metrics.json is about {metrics['commit']}, and speed.json about {speed['commit']}")
    progress, day = metrics["progress"], date.fromisoformat(metrics["date"])
    texts = {
        **{name: f"{works:,} of {all_of_it:,}" for name, (works, all_of_it) in progress.items()},
        "commit": metrics["commit"],
        "date": f"{day.day} {day:%B %Y}",
        "system": metrics["system"],
        "version": tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"],
    }
    if python := against_python(speed["programs"]):
        average = times(geometric_mean(python.values()))
        texts |= {"python": average, "compared": f"{len(python)}", "where": metrics["system"]}
    else:
        texts |= before_python_was_measured()
    return texts, {name: works / all_of_it for name, (works, all_of_it) in progress.items()}, tables(speed)


def filled(page: str, texts: dict[str, str], bars: dict[str, float], figures: str) -> str:
    places = {name for name, _ in PLACE.findall(page)}
    if homeless := texts.keys() - places:
        sys.exit(f"the page has no place for: {', '.join(sorted(homeless))}")
    if missing := places - texts.keys():
        sys.exit(f"there is no number for: {', '.join(sorted(missing))}")
    if len(TABLES.findall(page)) != 1:
        sys.exit("the page has no place for the programs, which is between two comments")

    def put(place: re.Match[str]) -> str:
        name, bar = place.groups()
        style = f' style="--bar: {bars[name]:.3f}"' if bar else ""
        return f'data-number="{name}"{style}>{escape(texts[name])}<'

    return TABLES.sub(lambda ends: ends[1] + figures + ends[2], PLACE.sub(put, page))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    PAGE.write_text(filled(PAGE.read_text(), *newest(Path(sys.argv[1]))))

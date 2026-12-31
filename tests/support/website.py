"""Puts the newest numbers into the website:

    python3 tests/support/website.py FOLDER

The folder has the `metrics.json` and `speed.json` of the branch `metrics`. A number belongs where the page has its name
as `data-number`, and a bar is as long as `--bar` says, where 1 is the whole width. The tables with the programs are
between two comments, and are written anew.
"""

import re
import sys
from datetime import date
from html import escape
from pathlib import Path
from statistics import geometric_mean

import commits
from commits import Entry

ROOT = commits.ROOT
PAGE = ROOT / "website/index.html"
SOURCE = "https://github.com/Liteykin/typhon/blob/main"
PLACE = re.compile(r'data-number="([^"]+)"( style="--bar: [\d.]+")?>[^<]*<')
TABLES = re.compile(r"(<!-- programs -->\n).*?( *<!-- end of the programs -->)", re.DOTALL)
QUALITY = {"size": "{:.0f} KB", "programs": "{:,}"}
# The folders in `tests/speed` that the page shows, with a title and what is in them.
GROUPS = {
    "known": (
        "Programs that others chose",
        f"""The benchmarks of pyperformance that need no package, those of the Computer Language Benchmarks Game, and
        ten from somebody who tried Typhon. <a href="{SOURCE}/docs/benchmarks.md">How they were chosen</a>""",
    ),
    "large": (
        "Programs written for this comparison",
        "Each does a whole job, such as playing chess, reading JSON or training a neural network.",
    ),
}
# A bar that is so many times as long as the average is cut, so that the others can still be told apart.
TOO_LONG = 3


def last(file: Path) -> Entry:
    return (commits.read(file) or sys.exit(f"{file} has no numbers"))[-1]


def times(value: float) -> str:
    return f"{value:.{0 if value >= 9.95 else 1 if value >= 0.095 else 2}f}"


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


def table(folder: str, speed: Entry) -> str:
    """The programs of a folder with the slowest first, then those without a version in Rust, then what doesn't run."""
    here = {path.stem for path in (ROOT / "tests/speed" / folder).glob("*.py")}
    programs = {name: values for name, values in speed["programs"].items() if name in here}
    problems = {name: why for name, why in speed.get("problems", {}).items() if name in here}
    rust, python = against_rust(programs), against_python(programs)
    if not rust:
        return ""
    average = geometric_mean(rust.values())
    longest = max(1, *(each for each in rust.values() if each <= TOO_LONG * average))
    is_cut = max(rust.values()) > longest
    whole = longest / 0.9 if is_cut else longest

    title, about = GROUPS[folder]
    about += f"""</p>
      <p>On average, Typhon takes {times(average)} times as many cycles as Rust, and {times(max(rust.values()))} times
        in the worst case."""
    heads = '<th scope="col">Program</th><th scope="col"><span>Rust</span></th>'
    if python:
        worst = min(python.values())
        about += f"""
        It is {times(geometric_mean(python.values()))} times as fast as CPython,
        {"but slower" if worst < 1 else "and still faster"} in the worst case, at {times(worst)} times its speed."""
        heads += '<th scope="col">Times as fast <br>as CPython</th>'
    notes = ["A bar with a gap is too long to draw, so go by its number."] if is_cut else []
    if problems:
        notes.append(f"Typhon can’t run {len(problems)} of these programs yet.")
    if notes:
        about += f"</p>\n      <p>{' '.join(notes)}"

    rows = ""
    for name in sorted(programs, key=lambda name: (name not in rust, -rust.get(name, 0), python.get(name, 0))):
        cell = "<td>no Rust version</td>"
        if name in rust:
            cut = ' class="cut"' if rust[name] > longest else ""
            cell = f'<td{cut} style="--bar: {min(1, rust[name] / whole):.3f}">{times(rust[name])}</td>'
        if python:
            cell += f"<td>{times(python[name]) if name in python else ''}</td>"
        rows += row(folder, name, cell)
    for name, why in problems.items():
        reason = escape(why.replace("`", ""))
        rows += row(folder, name, f'<td colspan="{2 if python else 1}">doesn’t run: {reason}</td>')
    return f"""\
      <h3>{title}</h3>
      <p>{about}</p>
      <table style="--rust: {1 / whole:.3f}">
        <thead><tr>{heads}</tr></thead>
        <tbody>
{rows}        </tbody>
      </table>
"""


def row(folder: str, name: str, cells: str) -> str:
    link = f'<a href="{SOURCE}/tests/speed/{folder}/{name}.py">{name.replace("_", " ")}</a>'
    return f'          <tr><th scope="row">{link}</th>{cells}</tr>\n'


def newest(folder: Path) -> tuple[dict[str, str], dict[str, float], str]:
    """What the page says, how long its bars are, and its tables."""
    metrics, speed = last(folder / "metrics.json"), last(folder / "speed.json")
    if metrics["commit"] != speed["commit"]:
        sys.exit(f"metrics.json is about {metrics['commit']}, and speed.json about {speed['commit']}")
    progress, quality, day = metrics["progress"], metrics["quality"], date.fromisoformat(metrics["date"])
    texts = {
        **{name: f"{works:,} of {all_of_it:,}" for name, (works, all_of_it) in progress.items()},
        **{name: form.format(quality[name]) for name, form in QUALITY.items() if quality.get(name)},
        "commit": metrics["commit"],
        "date": f"{day.day} {day:%B %Y}",
        "system": metrics["system"],
    }
    if python := against_python(speed["programs"]):
        average = times(geometric_mean(python.values()))
        texts |= {"python": average, "compared": f"{len(python)}", "where": metrics["system"]}
    else:
        texts |= before_python_was_measured()
    tables = "\n".join(filter(None, (table(folder, speed) for folder in GROUPS)))
    return texts, {name: works / all_of_it for name, (works, all_of_it) in progress.items()}, tables


def filled(page: str, texts: dict[str, str], bars: dict[str, float], tables: str) -> str:
    places = {name for name, _ in PLACE.findall(page)}
    if homeless := texts.keys() - places:
        sys.exit(f"the page has no place for: {', '.join(sorted(homeless))}")
    if missing := places - texts.keys():
        sys.exit(f"there is no number for: {', '.join(sorted(missing))}")
    if not tables:
        sys.exit("speed.json has none of the programs that the page shows")
    if len(TABLES.findall(page)) != 1:
        sys.exit("the page has no place for the programs, which is between two comments")

    def put(place: re.Match[str]) -> str:
        name, bar = place.groups()
        style = f' style="--bar: {bars[name]:.3f}"' if bar else ""
        return f'data-number="{name}"{style}>{escape(texts[name])}<'

    return TABLES.sub(lambda ends: ends[1] + tables + ends[2], PLACE.sub(put, page))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    PAGE.write_text(filled(PAGE.read_text(), *newest(Path(sys.argv[1]))))

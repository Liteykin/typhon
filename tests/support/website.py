"""Runs everything again that the website shows as a result, and says where the page differs:

    TYPHON=~/.local/bin/typhon python3 tests/support/website.py

`--write` puts the new results into the page. It times `eye.py`, so the computer must have nothing else to do then. A
person has marked the messages, so one that changed is only reported. The speeds are those of `docs/performance.md`,
which `tests/speed.py` writes, and the share of the library is on the branch `metrics`. All of this needs a Mac, because
the page shows the bytes of a program for macOS.
"""

import difflib
import gzip
import html
import json
import math
import os
import platform
import re
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import count

ROOT = Path(__file__).resolve().parent.parent.parent
SITE = ROOT / "website"
PAGE, HELLO = SITE / "index.html", SITE / "hello.gz"
RUNS = 7

# How the page got its messages, in the order in which they stand there.
MESSAGES = [["check", "average.py"], ["check", "wind.py"], ["check", "--diff", "untyped.py"]]


def typhon(*arguments: str) -> str:
    environment = os.environ | {"TYPHON_CACHE_DIR": "/dev/null"}
    command = [count.TYPHON, *arguments]
    done = subprocess.run(command, cwd=SITE / "examples", env=environment, capture_output=True, text=True)
    return done.stdout + done.stderr


def git(*arguments: str) -> str:
    return subprocess.check_output(["git", *arguments], cwd=ROOT, text=True).strip()


def put(page: str, pattern: str, *values: object) -> str:
    """The page with the values in the places of the pattern's groups. The pattern has to fit exactly once."""
    found = list(re.finditer(pattern, page, re.DOTALL))
    if len(found) != 1:
        sys.exit(f"the page has {len(found)} places like this, and not one: {pattern}")
    for group in range(len(values), 0, -1):
        start, end = found[0].span(group)
        page = page[:start] + str(values[group - 1]) + page[end:]
    return page


def lines(text: str) -> list[str]:
    return [line.rstrip() for line in text.splitlines() if line.strip()]


def messages(page: str) -> list[str]:
    """What the page lets Typhon say, and it doesn't."""
    found = []
    shown = re.findall(r"<pre[^>]*>(.*?)</pre>", page, re.DOTALL)
    for arguments, message in zip(MESSAGES, shown, strict=True):
        said = lines(typhon(*arguments))
        message = html.unescape(re.sub(r"<[^>]+>", "", message))
        found += [f"typhon {' '.join(arguments)} doesn't say: {line}" for line in lines(message) if line not in said]
    return found


def costs(page: str) -> str:
    rows = []
    for number, code in enumerate((SITE / "examples/report.py").read_text().splitlines(), 1):
        cost = "<td></td>"
        for line in json.loads(typhon("why", "--json", f"report.py:{number}"))["lines"]:
            notes = [f"{reason['kind']}: {reason['because']}" for reason in line["reasons"]]
            if line["loops"] == 2 and not notes:
                notes = ["nothing here is checked or slow"]
            spans = "".join(f"<span>{html.escape(note)}</span>" for note in notes)
            cost = f'<td style="--bytes: {line["bytes"]}"><b>{line["bytes"]}</b>{spans}</td>'
        code = html.escape(code, quote=False)
        rows.append(f'          <tr><th scope="row">{number}</th><td><code>{code}</code></td>{cost}</tr>\n')
    page = put(page, r'<table class="cost">.*?<tbody>\n(.*?) *</tbody>', "".join(rows))
    for name in ["load", "strongest"]:
        [function] = json.loads(typhon("why", "--json", f"report.py:{name}"))["functions"]
        fails = [
            f"{way['exception']}, lines {', '.join(str(place['line']) for place in way['places'])}"
            for way in function["can_fail"]
        ]
        page = put(page, rf"<code>{name}</code> can fail</dt>\s*<dd>(.*?)</dd>", "<br>".join(fails) or "never, and that is proven")
    return page


def areas(program: bytes) -> list[int]:
    """Where the parts of a program for macOS begin that `bytes.js` names, from its header to the names at its end."""
    code, ends, at = (0, 0), {}, 32
    for _ in range(struct.unpack_from("<I", program, 16)[0]):
        command, length = struct.unpack_from("<2I", program, at)
        if command == 0x19:  # a segment, with its sections behind it
            start, size = struct.unpack_from("<2Q", program, at + 40)
            sections = [struct.unpack_from("<QI", program, section + 40) for section in range(at + 72, at + length, 80)]
            if size:
                name = program[at + 8 : at + 24].rstrip(b"\0").decode()
                ends[name] = start, max((offset + size for size, offset in sections), default=start + size)
                if name == "__TEXT":
                    code = sections[0][1], sum(sections[0])
        at += length
    if list(ends) != ["__TEXT", "__DATA_CONST", "__LINKEDIT"]:
        sys.exit(f"bytes.js has no names for the parts of this program: {', '.join(ends)}")
    return [0, *code, ends["__TEXT"][1], *ends["__DATA_CONST"], ends["__LINKEDIT"][0]]


def program(page: str, built: bytes) -> str:
    parts = areas(built)
    [rust] = re.findall(r"^\| `hello` \|.* / (\d+)k = ", (ROOT / "docs/performance.md").read_text(), re.MULTILINE)
    page = put(page, r"all ([\d,]+) bytes of <code>print", f"{len(built):,}")
    page = put(page, r"machine code, ([\d,]+) bytes", f"{parts[2] - parts[1]:,}")
    page = put(page, r"in Rust, with (\d+) KB", rust)
    style = f"--size: {len(built)}; --code: {parts[1]}; --end: {parts[2]}; --rust: {rust}000"
    return put(page, r'class="bytes" style="(.*?)" data-parts="(.*?)"', style, " ".join(map(str, parts)))


def milliseconds(text: str) -> float:
    number, unit = text.split()
    return float(number) * {"ms": 1, "s": 1000}[unit]


def speeds(page: str) -> str:
    text = (ROOT / "docs/performance.md").read_text()
    large = text[text.index("## Realistic programs") : text.index("## Small programs")]
    programs = re.findall(r"^\| `(\w+)` \[py\].*? \|.*? \| (.*?) \| (.*?) \| .*? \| (.*?) \|", large, re.MULTILINE)
    rows, ratios = [], []
    for name, rust, compiled, python in programs:
        one = milliseconds(rust)
        ours, theirs = milliseconds(compiled) / one, milliseconds(python) / one
        ratios.append((ours, theirs))
        rows.append((ours, f"""\
          <tr style="--typhon: {math.log2(ours):.3f}; --cpython: {math.log2(theirs):.3f}">
            <th scope="row"><a href="https://github.com/Liteykin/typhon/blob/main/tests/speed/large/{name}.py">{name}</a></th>
            <td>{compiled}</td><td>{rust}</td><td>{python}</td><td class="typhon"><b>{ours:.2f}</b></td><td class="cpython"><b>{theirs:.{1 if theirs < 9.95 else 0}f}</b></td>
          </tr>
"""))
    page = put(page, r'<table class="speed">.*?<tbody>\n(.*?) *</tbody>', "".join(row for _, row in sorted(rows)))
    ours, theirs = (math.prod(ratio) ** (1 / len(ratios)) for ratio in zip(*ratios))
    page = put(page, r"about (\d+) times\s+as\s+fast as on CPython", round(theirs / ours))
    page = put(
        page,
        r"Typhon\s+takes ([\d.]+) times as long on average, and CPython (\d+) times, which is (\d+) times as long as Typhon."
        r"\s+In the worst\s+case, Typhon takes ([\d.]+) times",
        f"{ours:.2f}", round(theirs), round(theirs / ours), f"{max(ratios)[0]:.2f}",
    )
    every = len(re.findall(r"^\| `\w+` \[py\]", text, re.MULTILINE))
    page = put(page, r"All\s+(\d+) programs, and how", every)
    [computer], [version] = re.findall(r"\| Computer \| (.*?),", text), re.findall(r"\| Typhon \| (.*?),", text)
    return put(page, r"Measured with Typhon ([\d.]+) on an (.*?)\. ", version, computer)


def library(page: str) -> str:
    """How much of Python this version has, as GitHub has counted it. A Python for a Mac can lack `tkinter`, whose names
    would be missing in the count. The page says that everything outside of the library is there."""
    version = typhon("--version").split()[1]
    commit, counted = git("rev-parse", f"v{version}^{{commit}}"), json.loads(git("show", "origin/metrics:metrics.json"))
    [parts] = [each["progress"] for each in counted if commit.startswith(each["commit"])]
    names, every = parts.pop("Names in modules")
    del parts["Modules with all of their names"]
    if missing := [name for name, (works, all_of_it) in parts.items() if works != all_of_it]:
        sys.exit(f"the page says that all of these work: {', '.join(missing)}")
    page = put(page, r"Version ([\d.]+), for", version)
    page = put(page, r"Works in ([\d.]+)<", version)
    page = put(page, r'releases/tag/v([\d.]+)">the notes of ([\d.]+)<', version, version)
    return put(page, r"(\d+) % of the names", names * 100 // every)


def there_already(page: str, folder: str) -> list[str]:
    """The modules that work, although the page says that they are missing."""
    [state] = re.findall(r'<section id="state">.*?</section>', page, re.DOTALL)
    found = []
    for name in re.findall(r"<code>(\w+)</code>", state):
        Path(folder, "uses.py").write_text(f"import {name}\n")
        if "E0901" not in typhon("check", f"{folder}/uses.py"):
            found.append(f"{name} isn't missing any more")
    return found


def lowest(*command: str) -> tuple[float, bytes]:
    """The lowest time of a few runs in seconds, and what the program printed."""
    times, printed = [], b""
    for _ in range(RUNS):
        start = time.perf_counter()
        printed = subprocess.run(command, check=True, capture_output=True).stdout
        times.append(time.perf_counter() - start)
    return min(times), printed


def timed(page: str, seconds: list[float]) -> str:
    for name, value in zip(["compiled with Typhon", "on CPython"], seconds, strict=True):
        pattern = rf'<figure data-seconds="([\d.]+)">(?:(?!</figure>).)*<span class="time">([\d.]+)</span> s</strong> {name}'
        page = put(page, pattern, f"{value:.2f}", f"{value:.2f}")
    computer = subprocess.check_output(["sysctl", "-n", "machdep.cpu.brand_string"], text=True).strip()
    return put(page, r"Timed on an (.*?)\.<", computer)


def main() -> int:
    write = sys.argv[1:] == ["--write"]
    page = PAGE.read_text()
    with tempfile.TemporaryDirectory() as folder:
        eye, hello = f"{folder}/eye", f"{folder}/hello"
        typhon("build", str(SITE / "eye.py"), "-o", eye)
        typhon("build", str(ROOT / "tests/speed/small/hello.py"), "-o", hello)
        built, kept = Path(hello).read_bytes(), gzip.decompress(HELLO.read_bytes())
        found = messages(page) + there_already(page, folder)
        compiled, first = lowest(eye)
        interpreted, second = lowest(sys.executable, str(SITE / "eye.py"))
    if not first == second == (SITE / "eye.svg").read_bytes():
        found.append("eye.py doesn't print eye.svg")
    new = library(speeds(program(costs(page), built)))
    new = put(new, r"prints the same ([\d,]+) bytes", f"{len(first):,}")
    new = put(new, r"it has\s+(\d+) lines", len((SITE / "eye.py").read_text().splitlines()))
    if write:
        new = timed(new, [compiled, interpreted])
        PAGE.write_text(new)
    differs = [line for line in difflib.unified_diff(page.splitlines(), new.splitlines(), n=0, lineterm="") if line[:2] != "@@"][2:]
    # Each linker gives a program a number of its own, and the signature depends on that.
    if len(built) != len(kept) or sum(a != b for a, b in zip(built, kept)) > 64:
        differs.append(f"hello.gz is another program than this one with {len(built):,} bytes")
        if write:
            HELLO.write_bytes(gzip.compress(built, 9, mtime=0))
    print(typhon("--version").strip(), "and Python", platform.python_version(), "on", platform.platform())
    print(f"eye.py: {compiled:.3f} s compiled, {interpreted:.3f} s on CPython, the lowest of {RUNS} runs")
    print(*(differs or ["The page shows the same."]), *found, sep="\n")
    return 1 if found or (differs and not write) else 0


if __name__ == "__main__":
    sys.exit(main())

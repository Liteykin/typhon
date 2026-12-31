"""Runs everything again that the website shows and the metrics don't have, and says where the page differs:

    TYPHON=~/.local/bin/typhon python3 tests/support/website_examples.py

These are the program and its output, the messages, the costs of the lines, the file and the race of the two eyes.
`--write` puts the new numbers into the page. It times `eye.py`, so the computer must have nothing else to do then. A
person has marked the messages, so one that changed is only reported. All of this needs a Mac, because the page shows
the bytes of a program for macOS.
"""

import difflib
import gzip
import html
import json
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

ROOT = count.ROOT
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


def put(page: str, pattern: str, *values: object) -> str:
    """The page with the values in the places of the pattern's groups. The pattern has to fit exactly once."""
    found = list(re.finditer(pattern, page, re.DOTALL))
    if len(found) != 1:
        sys.exit(f"the page has {len(found)} places like this, and not one: {pattern}")
    for group in range(len(values), 0, -1):
        start, end = found[0].span(group)
        page = page[:start] + str(values[group - 1]) + page[end:]
    return page


def shown(page: str, kind: str) -> list[str]:
    """The texts of all `<pre>` that have this in their tag."""
    found = re.findall(rf"<pre[^>]*{kind}[^>]*>(.*?)</pre>", page, re.DOTALL)
    return [html.unescape(re.sub(r"<[^>]+>", "", text)) for text in found]


def lines(text: str) -> list[str]:
    return [line.rstrip() for line in text.splitlines() if line.strip()]


def said(page: str, folder: str) -> list[str]:
    """What the page lets Typhon or a program say, and they don't."""
    [program], [output] = shown(page, 'id="program"'), shown(page, 'id="output"')
    app = Path(folder, "app.py")
    app.write_text(program)
    typhon("build", str(app), "-o", f"{folder}/app")
    printed = subprocess.check_output([f"{folder}/app"], text=True)
    found = [] if output.endswith(f"./app\n{printed.strip()}") else [f"app.py prints: {printed}"]
    for arguments, message in zip(MESSAGES, shown(page, 'aria-label="What Typhon says'), strict=True):
        says = lines(typhon(*arguments))
        found += [f"typhon {' '.join(arguments)} doesn't say: {line}" for line in lines(message) if line not in says]
    return found


def costs(page: str) -> str:
    """The costs of those lines of `report.py` that the page shows."""
    code, rows = (SITE / "examples/report.py").read_text().splitlines(), []
    for number in map(int, re.findall(r'<tr><th scope="row">(\d+)</th>', page)):
        cost = "<td></td>"
        for line in json.loads(typhon("why", "--json", f"report.py:{number}"))["lines"]:
            notes = [f"{reason['kind']}: {reason['because']}" for reason in line["reasons"]]
            if line["loops"] == 2 and not notes:
                notes = ["nothing here is checked or slow"]
            spans = "".join(f"<span>{html.escape(note)}</span>" for note in notes)
            cost = f'<td style="--bytes: {line["bytes"]}"><b>{line["bytes"]}</b>{spans}</td>'
        text = html.escape(code[number - 1], quote=False)
        rows.append(f'          <tr><th scope="row">{number}</th><td><code>{text}</code></td>{cost}</tr>\n')
    return put(page, r'<table class="cost">.*?<tbody>\n(.*?) *</tbody>', "".join(rows))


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


def file(page: str, built: bytes) -> str:
    parts = areas(built)
    [rust] = re.findall(r"^\| `hello` \|.* / (\d+)k = ", (ROOT / "docs/performance.md").read_text(), re.MULTILINE)
    page = put(page, r"becomes a file of (\d+) KB", f"{len(built) / 1000:.0f}")
    page = put(page, r"in Rust, with (\d+) KB", rust)
    style = f"--size: {len(built)}; --code: {parts[1]}; --end: {parts[2]}; --rust: {rust}000"
    return put(page, r'class="bytes" style="(.*?)" data-parts="(.*?)"', style, " ".join(map(str, parts)))


def there_already(page: str, folder: str) -> list[str]:
    """The modules that work, although the page says that they are missing."""
    [state] = re.findall(r'<section id="state">.*?</section>', page, re.DOTALL)
    found = []
    for name in re.findall(r"<code>([\w.]+)</code>", state):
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
        found = said(page, folder) + there_already(page, folder)
        compiled, first = lowest(eye)
        interpreted, second = lowest(sys.executable, str(SITE / "eye.py"))
    if not first == second == (SITE / "eye.svg").read_bytes():
        found.append("eye.py doesn't print eye.svg")
    new = file(costs(page), built)
    if write:
        new = timed(new, [compiled, interpreted])
        PAGE.write_text(new)
    differs = [line for line in difflib.unified_diff(page.splitlines(), new.splitlines(), n=0, lineterm="") if line[:2] != "@@"][2:]
    # Each linker gives a program a number of its own, and the signature depends on that. The file also has the path of the
    # folder where it was made, so it is some bytes larger if `TMPDIR` is longer than usual.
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

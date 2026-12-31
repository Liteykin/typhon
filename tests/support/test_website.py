"""Tests that the website is whole and needs no other server, and how it gets its numbers:

    python3 tests/support/test_website.py
"""

import json
import re
import subprocess
import sys
import tempfile
import unittest
from html import unescape
from html.parser import HTMLParser
from pathlib import Path
from typing import Any
from unittest.mock import patch
from urllib.parse import urlsplit

import website

ROOT = Path(__file__).resolve().parent.parent.parent
SITE = ROOT / "website"
ADDRESS = "https://liteykin.github.io/typhon/"
SOURCE = "https://github.com/Liteykin/typhon/blob/main/"
RAW = "https://raw.githubusercontent.com/Liteykin/typhon/main/"


class Page(HTMLParser):
    def __init__(self, path: Path) -> None:
        super().__init__()
        self.names: set[str] = set()
        self.links: list[str] = []  # what a reader can follow
        self.parts: list[str] = []  # what the browser loads by itself
        self.base = ""
        self.feed(path.read_text())

    def handle_starttag(self, tag: str, attributes: list[tuple[str, str | None]]) -> None:
        has = {name: value or "" for name, value in attributes}
        if "id" in has:
            self.names.add(has["id"])
        if tag == "a" or has.get("rel") == "canonical":
            self.links.append(has["href"])
        elif tag == "meta" and has.get("content", "").startswith("https:"):
            self.links.append(has["content"])
        elif tag == "base":
            self.base = has["href"]
        else:
            self.parts += [has[name] for name in ("href", "src") if name in has]


PAGES = {path.name: Page(path) for path in SITE.glob("*.html")}


class Website(unittest.TestCase):
    def test_links_lead_somewhere(self) -> None:
        for name, page in PAGES.items():
            for link in page.links:
                with self.subTest(page=name, link=link):
                    if link.startswith(SOURCE):
                        self.assertTrue((ROOT / link.removeprefix(SOURCE)).is_file())
                        continue
                    path, _, place = link.removeprefix(ADDRESS).partition("#")
                    if urlsplit(path).scheme:
                        continue
                    target = name if link.startswith("#") else path.removeprefix("./") or "index.html"
                    self.assertTrue((SITE / target).is_file())
                    if place:
                        self.assertIn(place, PAGES[target].names)

    def test_page_for_wrong_addresses_works_at_any_depth(self) -> None:
        self.assertEqual(PAGES["404.html"].base, urlsplit(ADDRESS).path)

    def test_commands_name_files_that_exist(self) -> None:
        for path in re.findall(re.escape(RAW) + r"([\w./-]+)", (SITE / "index.html").read_text()):
            with self.subTest(path=path):
                self.assertTrue((ROOT / path).is_file())

    def test_pages_load_only_their_own_files(self) -> None:
        for name, page in PAGES.items():
            for part in page.parts:
                with self.subTest(page=name, part=part):
                    self.assertTrue((SITE / part).is_file())

    def test_scripts_and_styles_load_only_their_own_files(self) -> None:
        for path in [*SITE.glob("scripts/*.js"), *SITE.glob("styles/*.css")]:
            text = path.read_text()
            with self.subTest(file=path.name):
                self.assertNotRegex(text, r"https?:|[\"'(]//")
            for part in re.findall(r"from \"(.+?)\"|url\(\"?(.+?)\"?\)", text):
                with self.subTest(file=path.name, part=part):
                    self.assertTrue((path.parent / "".join(part)).is_file())
            for part in re.findall(r"fetch\(\"(.+?)\"", text):
                # An address in a script starts at the page.
                with self.subTest(file=path.name, part=part):
                    self.assertTrue((SITE / part).is_file())

    def test_example_prints_what_the_page_says(self) -> None:
        page = (SITE / "index.html").read_text()
        shown = {
            name: unescape(re.sub("<.*?>", "", text))
            for name, text in re.findall(r'<pre [^>]*id="(\w+)">(.*?)</pre>', page, re.DOTALL)
        }
        ran = subprocess.run([sys.executable, "-c", shown["program"]], check=True, capture_output=True, text=True)
        self.assertEqual(shown["output"].partition("$ ./app\n")[2], ran.stdout.rstrip())


# A page that has a place for everything.
PLACES = """<p data-number="python">0</p> <p data-number="compared">0</p> <p data-number="where">?</p>
<p data-number="version">0</p> <p data-number="Syntax" style="--bar: 0.1">0</p>
<p data-number="commit">0</p> <p data-number="date">0</p> <p data-number="system">?</p>
<!-- programs -->
old
<!-- end of the programs -->
"""
DOCUMENT = """| Computer | Apple M2 Pro, macOS |
## Realistic programs
| `chess` | 1 ms | **10.0** |
| `sheet` | 1 ms | **40.0** |
## Small programs
| `fib` | 1 ms | **999** |
"""


def measured(programs: dict[str, Any], **more: Any) -> tuple[dict[str, Any], dict[str, Any]]:
    """What the branch `metrics` has about a commit with these programs."""
    now = {"commit": "abcdef01", "date": "2026-12-03", "system": "ARM64 Linux"}
    return now | {"progress": {"Syntax": [1500, 2000]}}, now | {"programs": programs} | more


class Numbers(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        for group, names in {"known": ["go", "mdp", "regex_dna", "sqlite"], "large": ["chess", "sheet"]}.items():
            programs = self.root / "tests/speed" / group
            programs.mkdir(parents=True)
            for name in names:
                (programs / f"{name}.py").write_text(f'"""Tries `{name}`, and more."""\n')
        (self.root / "docs").mkdir()
        (self.root / "docs/performance.md").write_text(DOCUMENT)
        (self.root / "Cargo.toml").write_text('[workspace.package]\nversion = "1.2.3"\n')
        self.enterContext(patch.object(website, "ROOT", self.root))

    def filled(self, metrics: dict[str, Any], speed: dict[str, Any], page: str = PLACES) -> str:
        for name, now in {"metrics.json": metrics, "speed.json": speed}.items():
            (self.root / name).write_text(json.dumps([now | {"commit": "00000000"}, now]))
        return website.filled(page, *website.newest(self.root))

    def test_the_newest_numbers_replace_the_old_ones(self) -> None:
        cycles = {"chess": 2.0, "sheet": 0.5, "fib": 9.0}
        now = measured({name: {"cycles": [ratio, 1, 0]} for name, ratio in cycles.items()})
        page = self.filled(*now)
        for text in [
            '"Syntax" style="--bar: 0.750">1,500 of 2,000<', '"version">1.2.3<', '"system">ARM64 Linux<',
            '"commit">abcdef01<', '"date">3 December 2026<',
        ]:  # fmt: skip
            with self.subTest(text):
                self.assertIn(text, page)
        self.assertRegex(page, r"takes 1\.0 times as long as Rust, and\s+2\.0 times")
        self.assertNotIn("old", page)
        self.assertNotIn("fib", page)
        self.assertNotIn("Programs that others chose", page)
        self.assertEqual(self.filled(*now, page), page)

    def test_without_cpython_its_numbers_come_from_the_documentation(self) -> None:
        page = self.filled(*measured({"chess": {"cycles": [2.0, 1, 0]}}))
        for text in ['"python">20<', '"compared">2<', '"where">an Apple M2 Pro<']:
            self.assertIn(text, page)
        self.assertNotIn("as CPython", page)

    def test_the_headline_is_about_all_programs_that_cpython_ran(self) -> None:
        page = self.filled(*measured({
            "chess": {"cycles": [2.0, 1, 0], "python": [0.05, 1, 0]},
            "sheet": {"cycles": [2.0, 1, 0]},
            "go": {"cycles": [3.0, 1, 0], "python": [1.25, 1, 0]},
        }))  # fmt: skip
        for text in ['"python">4.0<', '"compared">2<', '"where">ARM64 Linux<']:
            self.assertIn(text, page)
        known, _, large = page.partition("Programs that do a whole job")
        self.assertRegex(known, r"0\.80 times as fast as CPython,\s+but slower\s+in the worst case, at 0\.80 times")
        self.assertRegex(large, r"20 times as fast as CPython,\s+and still faster\s+in the worst case, at 20 times")

    def rows(self, page: str) -> list[tuple[str, str]]:
        """How far from the line the marks of each program are, and its name with what follows."""
        rows = re.findall(r'<tr style="(.*?)">(.*?)</tr>', page, re.DOTALL)
        return [(style, " ".join(re.sub(r"<.*?>", " ", cells).split())) for style, cells in rows]

    def test_a_step_from_the_line_doubles_what_a_program_takes(self) -> None:
        page = self.filled(*measured({
            "mdp": {"cycles": [64.0, 1, 0], "python": [0.25, 1, 0]},
            "go": {"cycles": [0.5, 1, 0]},
            "chess": {"cycles": [2.0, 1, 0], "python": [4.0, 1, 0]},
        }))  # fmt: skip
        self.assertEqual(self.rows(page), [
            ("--typhon: -1.000", "go Tries go 0.50"),
            ("--typhon: 6.000; --cpython: 8.000", "mdp Tries mdp 64 256"),
            ("--typhon: 1.000; --cpython: -1.000", "chess Tries chess 2.0 0.50"),
        ])  # fmt: skip
        self.assertEqual(page.count('style="--after: 8; --before: 1.000"'), 2)
        self.assertEqual(page.count("256 ×</i></span>"), 2)

    def test_without_cpython_the_figure_has_no_rings(self) -> None:
        page = self.filled(*measured({"chess": {"cycles": [2.0, 1, 0]}}))
        self.assertEqual(self.rows(page), [("--typhon: 1.000", "chess Tries chess 2.0")])
        self.assertIn('style="--after: 3; --before: 0.000"', page)
        self.assertNotIn("CPython", page)

    def test_programs_without_a_place_on_the_scale_are_named(self) -> None:
        programs = {"go": {"cycles": [1.0, 1, 0]}, "regex_dna": {"python": [0.5, 1, 0]}}
        page = self.filled(*measured(programs, problems={"sqlite": "`sqlite3` & more (E0901)", "small": "no"}))
        self.assertIn("so many times as fast as on CPython: regex dna 2.0 ×.</p>", page)
        self.assertIn("These don’t run yet: sqlite (sqlite3 &amp; more).</p>", page)

    def test_it_stops_if_page_and_numbers_do_not_fit(self) -> None:
        metrics, speed = measured({"chess": {"cycles": [2.0, 1, 0]}})
        for reason, *files in [
            ("no place for: version", metrics, speed, PLACES.replace('"version"', '"commit"')),
            ("no number for: speed", metrics, speed, PLACES + '<p data-number="speed">0</p>'),
            ("no place for the programs", metrics, speed, PLACES.replace("<!-- programs -->", "")),
            ("none of the programs", metrics, speed | {"programs": {"fib": {"cycles": [1, 1, 0]}}}),
            ("abcdef01, and speed.json about 1234", metrics, speed | {"commit": "12345678"}),
        ]:
            with self.subTest(reason), self.assertRaisesRegex(SystemExit, reason):
                self.filled(*files)
        with self.assertRaisesRegex(SystemExit, "metrics.json has no numbers"):
            website.newest(self.root / "docs")


if __name__ == "__main__":
    unittest.main()

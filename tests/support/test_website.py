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

    def test_script_and_style_load_nothing(self) -> None:
        for name in ["script.js", "style.css"]:
            with self.subTest(file=name):
                self.assertNotRegex((SITE / name).read_text(), r"https?:|[\"'(]//|url\(|(?<!!)import|fetch")

    def test_example_prints_what_the_page_says(self) -> None:
        page = (SITE / "index.html").read_text()
        shown = {
            name: unescape(re.sub("<.*?>", "", text))
            for name, text in re.findall(r'<pre id="(\w+)">(.*?)</pre>', page, re.DOTALL)
        }
        ran = subprocess.run([sys.executable, "-c", shown["program"]], check=True, capture_output=True, text=True)
        self.assertEqual(shown["output"].partition("$ ./app\n")[2], ran.stdout.rstrip())


# A page that has a place for everything.
PLACES = """<p data-number="python">0</p> <p data-number="compared">0</p> <p data-number="where">?</p>
<p data-number="size">0</p> <p data-number="programs">0</p> <p data-number="Syntax" style="--bar: 0.1">0</p>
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
    quality = {"size": 67.8, "programs": 1720, "coverage": 96.4}
    now = {"commit": "abcdef01", "date": "2026-12-03", "system": "ARM64 Linux"}
    return now | {"progress": {"Syntax": [1500, 2000]}, "quality": quality}, now | {"programs": programs} | more


class Numbers(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        for group, names in {"known": ["go", "mdp", "regex_dna", "sqlite"], "large": ["chess", "sheet"]}.items():
            programs = self.root / "tests/speed" / group
            programs.mkdir(parents=True)
            for name in names:
                (programs / f"{name}.py").touch()
        (self.root / "docs").mkdir()
        (self.root / "docs/performance.md").write_text(DOCUMENT)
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
            '"Syntax" style="--bar: 0.750">1,500 of 2,000<', '"size">68 KB<', '"programs">1,720<',
            '"commit">abcdef01<', '"date">3 December 2026<', '"system">ARM64 Linux<',
            "takes 1.0 times as many cycles as Rust, and 2.0 times",
            'style="--rust: 0.500"', 'style="--bar: 1.000">2.0<', 'style="--bar: 0.250">0.5<',
        ]:  # fmt: skip
            with self.subTest(text):
                self.assertIn(text, page)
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
        known, _, large = page.partition("Programs written for this comparison")
        self.assertRegex(known, r"0\.8 times as fast as CPython,\s+but slower in the worst case, at 0\.8 times")
        self.assertRegex(large, r"20 times as fast as CPython,\s+and still faster in the worst case, at 20 times")
        self.assertIn("2.0</td><td></td>", large)

    def test_each_program_has_a_row_with_the_slowest_first(self) -> None:
        rust = {"go": {"cycles": [1.0, 1, 0]}, "mdp": {"cycles": [64.0, 1, 0]}}
        programs = {"regex_dna": {"python": [0.5, 1, 0]}, **rust}
        page = self.filled(*measured(programs, problems={"sqlite": "`sqlite3` & more", "small": "no"}))
        rows = re.findall(r'<tr><th scope="row"><a .*?>(.*?)</a></th>(.*?)</tr>', page)
        self.assertEqual(rows, [
            ("mdp", '<td class="cut" style="--bar: 1.000">64</td><td></td>'),
            ("go", '<td style="--bar: 0.900">1.0</td><td></td>'),
            ("regex dna", "<td>no Rust version</td><td>2.0</td>"),
            ("sqlite", '<td colspan="2">doesn’t run: sqlite3 &amp; more</td>'),
        ])  # fmt: skip
        self.assertIn("A bar with a gap is too long", page)
        self.assertIn("can’t run 1 of these", page)

    def test_it_stops_if_page_and_numbers_do_not_fit(self) -> None:
        metrics, speed = measured({"chess": {"cycles": [2.0, 1, 0]}})
        for reason, *files in [
            ("no place for: size", metrics, speed, PLACES.replace('"size"', '"commit"')),
            ("no number for: speed", metrics, speed, PLACES + '<p data-number="speed">0</p>'),
            ("no number for: size", metrics | {"quality": {"size": None, "programs": 1}}, speed),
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

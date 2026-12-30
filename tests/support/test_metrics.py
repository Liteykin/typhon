"""Tests `metrics.py`: `python3 tests/support/test_metrics.py`."""

import re
import tempfile
import unittest
from pathlib import Path
from typing import Any
from unittest.mock import patch
from xml.etree import ElementTree

import commits
import metrics


def entry(commit: str = "12345678", **quality: float | None) -> metrics.Entry:
    known: dict[str, Any] = {"coverage": 96.4, "programs": 1298, "unsafe": 283, "largest": 3606}
    known |= {"compared": 12, "ran": 1.77, "start": 6.53, "size": 34.0}
    progress = {"Syntax": [105, 105], "Names in modules": [3466, 5941]}
    now = {"commit": commit, "date": "2026-12-03", "system": "ARM64 Linux"}
    return now | {"progress": progress, "quality": known | quality}


def drawn(*entries: metrics.Entry) -> dict[str, str]:
    """The files for these numbers."""
    with tempfile.TemporaryDirectory() as folder:
        metrics.write(Path(folder), list(entries))
        return {path.name: path.read_text() for path in Path(folder).iterdir()}


class Measuring(unittest.TestCase):
    def test_a_folder_with_a_main_file_is_one_program(self) -> None:
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            for path in ["lists/a.py", "lists/b.py", "lists/b.txt", "imports/shop/main.py", "imports/shop/parts/c.py"]:
                (folder / path).parent.mkdir(parents=True, exist_ok=True)
                (folder / path).touch()
            self.assertEqual(metrics.tests(folder), 3)

    def test_only_blocks_of_unsafe_code_count(self) -> None:
        code = "// unsafe { }\na = unsafe { b() }; // unsafe {\nunsafe fn c() {\n    unsafe {\n#[allow(unsafe_code)]"
        self.assertEqual(metrics.unsafe(code), 2)

    def test_only_all_lines_are_100_percent(self) -> None:
        self.assertEqual(metrics.reached('{"total": {"covered": 99999, "lines": 100000}, "crates": {}}'), 99.9)
        self.assertEqual(metrics.reached('{"total": {"covered": 1000, "lines": 1000}, "crates": {}}'), 100)


class History(unittest.TestCase):
    def test_it_only_has_what_can_be_compared(self) -> None:
        old, again, now = entry(), entry("abcdef01"), entry("abcdef01", unsafe=1)
        with patch.object(commits, "git", return_value="1\n"):
            self.assertEqual(metrics.joined([old, again], now), [old, now])
            self.assertEqual(metrics.joined([old | {"system": "ARM64 macOS"}], now), [now])
            self.assertEqual(len(metrics.joined([entry(str(number)) for number in range(90)], now)), metrics.KEPT)

    def test_an_older_commit_does_not_become_the_newest(self) -> None:
        with patch.object(commits, "git", return_value="0\n"):
            with self.assertRaisesRegex(SystemExit, "12345678 is older than abcdef01"):
                metrics.joined([entry(), entry("abcdef01")], entry())

    def test_the_instructions_are_those_of_the_same_programs(self) -> None:
        def speed(commit: str, *edited: str, **ran: float) -> metrics.Entry:
            programs = {name: {"ran": [ours, 100, 0]} for name, ours in ran.items()}
            return {"commit": commit, "start": 6.534e6, "edited": edited, "programs": programs}

        # A commit that has no other numbers any more, one without `sheet`, and one that only edits a program.
        speeds = [
            speed("00000000", orders=1),
            speed("12345678", "orders", chess=200, orders=800, fib=1),
            speed("abcdef01", chess=200, orders=800, sheet=900, fib=1),
            speed("abcdef02", "chess", chess=900, orders=800, sheet=900, fib=1),
        ]
        entries = [entry(), entry("abcdef01"), entry("99999999")]
        metrics.add_speed(entries, speeds[:3])
        found = [[each["quality"][name] for name in ("compared", "ran", "start")] for each in entries]
        self.assertEqual(found, [[2, 4.0, 6.53], [2, 4.0, 6.53], [2, None, None]])
        metrics.add_speed(entries, speeds)
        self.assertEqual([each["quality"]["ran"] for each in entries], [8.0, 8.0, None])
        metrics.add_speed(entries, [])
        self.assertEqual([each["quality"]["ran"] for each in entries], [None, None, None])


class Text(unittest.TestCase):
    def test_what_changed_is_next_to_it(self) -> None:
        now = entry("abcdef01", coverage=96.5, programs=2500, unsafe=280, ran=1.7)
        text = metrics.as_text([entry(), now])
        self.assertIn("Typhon at abcdef01, 2026-12-03, on ARM64 Linux, compared with 12345678", text)
        self.assertIn("| Names in modules | 3,466 of 5,941 |  |", text)
        self.assertIn("| Instructions of 12 programs | 1.70 × Rust | -0.07 |", text)
        for row in ["96.5 % | +0.1 |", "2,500 | +1,202 |", "280 | -3 |", "34.0 KB |  |"]:
            self.assertIn(row, text)

    def test_what_was_not_measured_has_no_number(self) -> None:
        text = metrics.as_text([entry(), entry(coverage=None)])
        self.assertIn("| Rust code that tests reach | – |  |", text)
        self.assertNotIn("compared", metrics.as_text([entry(coverage=None)]))


class Pictures(unittest.TestCase):
    def test_they_have_all_numbers(self) -> None:
        files = drawn(entry(), entry(coverage=None))
        for mode in metrics.COLORS:
            progress, quality = (
                [text.text for text in ElementTree.fromstring(files[f"{name}-{mode}.svg"]).iter() if text.text]
                for name in ("progress", "quality")
            )
            self.assertLessEqual({"Syntax", "100 %", "Names in modules", "3,466 of 5,941", "58 %"}, {*progress})
            self.assertLessEqual({"Blocks of unsafe code", "–", "3,606 lines", "34.0 KB"}, {*quality})
            self.assertIn("Measured on ARM64 Linux at 12345678, 3 Dec 2026", quality)

    def test_the_table_leads_to_the_programs(self) -> None:
        self.assertNotIn("speed.md", drawn(entry())["README.md"])
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "speed.md").touch()
            metrics.write(Path(folder), [entry()])
            self.assertIn("[How fast each program is](speed.md)", (Path(folder) / "README.md").read_text())

    def test_light_and_dark_differ_only_in_colors(self) -> None:
        files = drawn(entry())
        for name in ("progress", "quality"):
            light, dark = (files[f"{name}-{mode}.svg"] for mode in metrics.COLORS)
            self.assertNotEqual(light, dark)
            self.assertEqual(re.sub(r"#\w{6}", "", light), re.sub(r"#\w{6}", "", dark))

    def test_a_line_needs_two_numbers(self) -> None:
        def lines(*entries: metrics.Entry) -> int:
            return drawn(*entries)["quality-light.svg"].count("<polyline points")

        self.assertEqual(lines(entry()), 0)
        self.assertEqual(lines(entry(coverage=None), entry()), 6)
        self.assertEqual(lines(entry(), entry()), 7)

    def test_a_small_change_looks_small(self) -> None:
        def heights(*values: float) -> list[float]:
            line = re.findall(r'points="(.*?)"', metrics.trend(list(values), 50))[0]
            return [float(point.split(",")[1]) for point in line.split()]

        self.assertEqual(heights(0, 0, 0), [50, 50, 50])
        self.assertEqual(heights(1, 2), [57, 43])
        flat = heights(100, 101)
        self.assertLess(flat[0] - flat[1], 3)


if __name__ == "__main__":
    unittest.main()

"""Tests what `speed.py --live` makes of its numbers: `python3 tests/test_speed.py`."""

import json
import re
import tempfile
import unittest
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path
from unittest.mock import patch

from bench import live
from bench.measure import Case
from support import commits

CASES = [Case("fib", "small"), Case("orders", "large")]


def values(ran: float = 1000, cycles: float = 1.5, apart: float = 0.01) -> dict[str, live.Value]:
    known: dict[str, live.Value] = {"ran": [ran, 2000, 0], "cycles": [cycles, 1, apart], "memory": [2e6, 1e6, 0]}
    return known | {"size": [34000, 340000, 0], "building": [25e7, 1e9, 0]}


def entry(commit: str = "12345678", **programs: dict[str, live.Value]) -> live.Entry:
    programs = {"fib": values(), "orders": values()} | programs
    return {
        "commit": commit, "date": "2026-12-03", "computer": "Neoverse-N2, 15 GB, Ubuntu 26.04", "tools": "Rust 1.101.0",
        "start": 6.53e6, "programs": programs,
    }  # fmt: skip


@contextmanager
def folder(later: int | str = 1, edited: str = "") -> Iterator[Path]:
    """A folder for the results, and so many commits between two of them, which edit a file."""
    answers = {"rev-list": f"{later}\n", "diff": edited}
    git = patch.object(commits, "git", side_effect=lambda command, *_: answers[command])
    with tempfile.TemporaryDirectory() as name, git:
        yield Path(name)


class Measuring(unittest.TestCase):
    def test_counted_numbers_are_those_in_the_middle(self) -> None:
        pairs = [({"ran": ours}, {"ran": rust}) for ours, rust in [(100, 50), (104, 70), (96, 60)]]
        self.assertEqual(live.medians(pairs, "ran"), [100, 60, 0.04])

    def test_one_unlucky_run_does_not_count(self) -> None:
        self.assertEqual(live.apart([100, 100, 100, 100, 180]), 0)

    def test_cycles_only_count_against_the_neighbour(self) -> None:
        # The computer gets slower and slower, for both.
        pairs = [({"cycles": 150.0 * slow}, {"cycles": 100.0 * slow}) for slow in (1, 2, 5)]
        self.assertEqual(live.compared(pairs), [1.5, 1, 0])

    def test_both_programs_have_to_print_the_same(self) -> None:
        with patch.object(live, "once", side_effect=lambda command: (command[0], {})):
            self.assertEqual(live.in_turns(["a"], ["a"], 2), [({}, {}), ({}, {})])
            with self.assertRaisesRegex(SystemExit, "a prints something else than b"):
                live.in_turns(["a"], ["b"], 2)

    def test_what_cannot_be_measured_is_said_first(self) -> None:
        for counts, needs, text in [({}, {"memory": 1}, "the processor doesn't count"), ({"ran": 1}, {}, "`time`")]:
            answers = {"once": lambda *_, **__: ("", counts), "memory": lambda _: needs}
            with patch.multiple(live, **answers), self.assertRaisesRegex(SystemExit, text):
                live.entry_of(CASES)


class Comparing(unittest.TestCase):
    def moves(self, before: dict[str, live.Value], now: dict[str, live.Value]) -> dict[str, float]:
        return live.moves({"fib": before}, {"fib": now}).get("fib", {})

    def test_a_change_is_larger_than_what_runs_differ(self) -> None:
        self.assertEqual(self.moves(values(cycles=1.5), values(cycles=1.8)), {"cycles": 0.2})
        self.assertEqual(self.moves(values(cycles=1.5, apart=0.12), values(cycles=1.8, apart=0.12)), {})

    def test_a_program_with_two_usual_values_did_not_change(self) -> None:
        # Its runs needed 1.49 or 1.62 MB before, and all of them need one page of 4 KB more than the latter now.
        before, now = {"memory": [1486848, 1e6, 0.088]}, {"memory": [1622016, 1e6, 0]}
        self.assertEqual(self.moves(before, now), {})

    def test_a_tiny_change_is_none(self) -> None:
        self.assertEqual(self.moves(values(ran=1000), values(ran=1009)), {})
        self.assertEqual(self.moves(values(ran=1000), values(ran=900)), {"ran": -0.1})
        self.assertEqual(self.moves(values(cycles=1.5), values(cycles=1.7)), {})

    def test_a_new_program_has_no_change(self) -> None:
        self.assertEqual(live.moves({}, {"fib": values()}), {})


class Steady(unittest.TestCase):
    def test_only_programs_that_all_commits_have_make_the_mean(self) -> None:
        first = entry(old=values(), gone=values()) | {"edited": ["fib"]}
        later = entry(old=values(), new=values()) | {"edited": []}
        self.assertEqual(commits.steady([first, later]), {"fib", "orders", "old"})
        self.assertEqual(commits.steady([first, later, later | {"edited": ["old"]}]), {"fib", "orders"})
        self.assertEqual(commits.steady([]), set())


class Writing(unittest.TestCase):
    def test_the_first_commit_has_nothing_to_compare_with(self) -> None:
        with folder() as results:
            text = live.write(results, entry(), CASES)
            self.assertIn("the first one measured", text)
            self.assertNotIn("No program changed", text)
            self.assertIn("| 0.50 | 1.50 | 2.00 | 0.10 | 0.25 |", text)
            self.assertFalse((results / "comment.md").exists())

    def test_what_changed_is_in_the_summary_and_in_a_comment(self) -> None:
        with folder() as results:
            live.write(results, entry(), CASES)
            text = live.write(results, entry("abcdef01", fib=values(ran=900), orders=values(cycles=1.8)), CASES)
            comment = (results / "comment.md").read_text()
        for each in (text, comment):
            self.assertIn("| `fib` | Instructions | 1.0k | 900 | **-10.0 %** |", each)
            self.assertIn("| `orders` | Cycles | 1.50 × Rust | 1.80 × Rust | **+20.0 %** |", each)
            self.assertLess(each.index("Worse"), each.index("Better"))
        self.assertNotIn("All programs", comment)

    def test_without_a_change_there_is_no_comment(self) -> None:
        with folder() as results:
            live.write(results, entry(), CASES)
            self.assertIn("No program changed", live.write(results, entry("abcdef01"), CASES))
            self.assertFalse((results / "comment.md").exists())

    def test_other_tools_are_said_and_make_no_comment(self) -> None:
        with folder() as results:
            live.write(results, entry(), CASES)
            text = live.write(results, entry("abcdef01", fib=values(ran=900)) | {"tools": "Rust 1.102.0"}, CASES)
            self.assertIn("The time before, it was 15 GB, Ubuntu 26.04 with Rust 1.101.0.", text)
            self.assertFalse((results / "comment.md").exists())

    def test_cycles_of_another_processor_are_not_compared(self) -> None:
        with folder() as results:
            live.write(results, entry(), CASES)
            now = entry("abcdef01", fib=values(ran=900, cycles=3))
            text = live.write(results, now | {"computer": "Neoverse-V3, 15 GB, Ubuntu 26.04"}, CASES)
            self.assertIn("a Neoverse-N2 then and is a Neoverse-V3 now", text)
            self.assertIn("| `fib` | Instructions |", (results / "comment.md").read_text())
            self.assertNotIn("| `fib` | Cycles |", text)

    def test_several_commits_together_are_said(self) -> None:
        with folder(later=3) as results:
            live.write(results, entry(), CASES)
            self.assertIn("3 changes earlier", live.write(results, entry("abcdef01"), CASES))

    def test_a_program_that_was_edited_is_no_change_of_typhon(self) -> None:
        with folder(edited="tests/speed/small/fib.rs\n") as results:
            live.write(results, entry(), CASES)
            slower = values(ran=2000)
            text = live.write(results, entry("abcdef01", fib=slower, orders=slower), CASES)
        self.assertIn("| `orders` | Instructions |", text)
        self.assertNotIn("| `fib` | Instructions |", text)
        self.assertIn("Edited since then, and left out too: `fib`.", text)

    def test_the_strict_version_of_a_program_is_another_one(self) -> None:
        with folder(edited="tests/speed/strict/fib.py\n") as results:
            live.write(results, entry(), CASES)
            text = live.write(results, entry("abcdef01", fib=values(ran=2000)), CASES)
        self.assertIn("| `fib` | Instructions |", text)
        self.assertNotIn("Edited", text)

    def test_a_new_program_was_not_edited(self) -> None:
        with folder(edited="tests/speed/small/fib.py\n") as results:
            before = entry()
            del before["programs"]["fib"]
            live.write(results, before, CASES)
            self.assertNotIn("Edited", live.write(results, entry("abcdef01"), CASES))

    def test_a_commit_that_is_measured_again_replaces_itself(self) -> None:
        with folder() as results:
            for commit in ("12345678", "abcdef01", "abcdef01"):
                live.write(results, entry(commit), CASES)
            known = json.loads((results / "speed.json").read_text())
        self.assertEqual([each["commit"] for each in known], ["12345678", "abcdef01"])

    def test_an_older_commit_does_not_become_the_newest(self) -> None:
        with folder() as results:
            for commit in ("12345678", "abcdef01"):
                live.write(results, entry(commit), CASES)
            before = {path: path.read_text() for path in results.rglob("*.*")}
            with folder(later=0), self.assertRaisesRegex(SystemExit, "12345678 is older than abcdef01"):
                live.write(results, entry(fib=values(ran=900)), CASES)
            self.assertEqual({path: path.read_text() for path in results.rglob("*.*")}, before)

    def test_old_commits_go(self) -> None:
        with folder() as results, patch.object(live, "KEPT", 3):
            for number in range(5):
                live.write(results, entry(f"{number:08}"), CASES)
            known = json.loads((results / "speed.json").read_text())
        self.assertEqual([each["commit"] for each in known], ["00000002", "00000003", "00000004"])

    def test_the_page_has_all_it_needs(self) -> None:
        with folder() as results:
            live.write(results, entry(), CASES)
            page = (results / "site" / "index.html").read_text()
        data = json.loads(re.findall(r'<script type="application/json".*?>(.*?)</script>', page)[0])
        self.assertEqual(data["programs"]["fib"], {"kind": "small", "about": CASES[0].about})
        self.assertEqual(data["steady"], ["fib", "orders"])
        self.assertEqual(data["entries"][0]["programs"]["fib"]["ran"], [1000, 2000, 0])
        # Nothing comes from another place, not even a font.
        self.assertIn("default-src 'none'", page)
        self.assertEqual(re.findall(r"<link|<img|@import|url\(|\bsrc=|\bfetch\(", page), [])

    def test_no_description_ends_the_data_too_early(self) -> None:
        about = "<!-- <script> </script>"
        with patch.object(Case, "about", about):
            page = live.page([entry()], CASES)
        text = re.findall(r'id="data">([^<]*)</script>', page)[0]
        self.assertEqual(json.loads(text)["programs"]["fib"]["about"], about)


if __name__ == "__main__":
    unittest.main()

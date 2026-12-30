"""Tests the steps of `metrics.yml` that write: `python3 tests/test_publish.py`. They are taken out of the workflow, and
run here with a repository in a folder and a `gh` that only remembers what it was asked. This needs `bash` and `jq`."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import textwrap
import unittest
from collections.abc import Callable
from itertools import takewhile
from pathlib import Path

from bench import live
from test_speed import CASES, entry, folder, values

ROOT = Path(__file__).resolve().parent.parent
sys.path.append(str(ROOT / "tests" / "support"))

import metrics
import test_metrics

WORKFLOW = (ROOT / ".github" / "workflows" / "metrics.yml").read_text()
OTHER = {"computer": "Neoverse-V3, 15 GB, Ubuntu 26.04"}
MARK = "<!-- speed -->"
# Answers like GitHub, from the files that the test has written, and refuses what the test wants it to.
GH = """#!/bin/bash
echo "$*" >> "$LOG"
if [[ "$*" == *"$REFUSED"* ]]; then exit 1; fi
case "$*" in
  *commits/*/pulls*) jq --raw-output "${@: -1}" pulls.json;;
  *--paginate*) jq --raw-output "${@: -1}" comments.json;;
esac
"""
# Another run is faster: it writes the branch between the look at it and the push.
GIT = """#!/bin/bash
if [ "$1" = push ]; then "$GIT" -C "$FASTER" push --quiet --force "$HERE" metrics; fi
exec "$GIT" "$@"
"""


def script(name: str) -> str:
    """What a step of the workflow runs."""
    lines = WORKFLOW.partition(f"- name: {name}\n")[2].partition("run: |\n")[2].splitlines()
    return textwrap.dedent("\n".join(takewhile(lambda line: not line or line.startswith(" " * 10), lines)))


def program(path: Path, code: str) -> None:
    path.parent.mkdir(exist_ok=True)
    path.write_text(code)
    path.chmod(0o755)


class Step(unittest.TestCase):
    """A step, in a folder of its own that has the same places as on GitHub."""

    name: str

    def setUp(self) -> None:
        self.enterContext(folder())
        place = tempfile.TemporaryDirectory()
        self.addCleanup(place.cleanup)
        self.place = Path(place.name).resolve()
        self.temp = self.place / "temp"
        self.temp.mkdir()

    def run_in(self, where: Path, **environment: str) -> subprocess.CompletedProcess[str]:
        """GitHub runs `shell: bash` with these options."""
        known = {"PATH": f"{self.place / 'bin'}:{os.environ['PATH']}", "HOME": str(self.place), "LC_ALL": "C.UTF-8"}
        known |= {"RUNNER_TEMP": str(self.temp), "HERE": live.HOME, "GITHUB_SHA": "abcdef01"}
        command = ["bash", "--noprofile", "--norc", "-eo", "pipefail", "-c", script(self.name)]
        return subprocess.run(command, cwd=where, env=known | environment, capture_output=True, text=True)

    def results(self, name: str, *entries: live.Entry) -> Path:
        """What the job that measures hands over after these commits."""
        where = self.place / name
        for each in entries:
            (where / "comment.md").unlink(missing_ok=True)
            live.write(where, json.loads(json.dumps(each)), CASES)
        metrics.write(where, [test_metrics.entry(each["commit"]) for each in entries])
        return where


class Checking(Step):
    name = "Check the results"

    def setUp(self) -> None:
        super().setUp()
        (self.place / "main" / "tests" / "bench").mkdir(parents=True)
        shutil.copy(live.PAGE, self.place / "main" / "tests" / "bench")

    def check(self, *entries: live.Entry, change: Callable[[Path], None] = lambda _: None) -> tuple[bool, str]:
        """Whether these results are good enough, and the comment that goes on from here."""
        results, comment = self.results("metrics", *entries), self.temp / "comment.md"
        change(results)
        done = self.run_in(results)
        text = comment.read_text() if comment.exists() else ""
        for each in (results, self.temp):
            shutil.rmtree(each)
        self.temp.mkdir()
        return not done.returncode, text

    def test_all_that_can_be_measured_passes(self) -> None:
        faster, names = values(ran=900), [f"program_{number}" for number in range(12)]
        for text, now in {
            "": entry("abcdef01"),
            "| `orders` | Cycles |": entry("abcdef01", fib=faster, orders=values(cycles=1.8)),
            "so cycles are left out": entry("abcdef01", fib=faster) | OTHER,
            "| `sha256` | Instructions |": entry("abcdef01", sha256=faster),
            "And 2 more.": entry("abcdef01", **dict.fromkeys(names, faster)),
        }.items():
            with self.subTest(text):
                before = entry(sha256=values(), **dict.fromkeys(names, values()))
                is_good, comment = self.check(before, now)
                self.assertTrue(is_good)
                self.assertIn(text, comment)

    def test_several_commits_that_edit_a_program_pass(self) -> None:
        now = entry("abcdef01", fib=values(ran=900), orders=values(ran=900))
        with folder(later=12, edited="tests/speed/large/orders.py\n"):
            is_good, comment = self.check(entry(), now)
        self.assertTrue(is_good)
        self.assertIn("12 changes earlier", comment)
        self.assertIn("left out too: `orders`", comment)

    def test_all_else_is_refused(self) -> None:
        def written(name: str, text: str) -> Callable[[Path], None]:
            def change(results: Path) -> None:
                with (results / name).open("a") as file:
                    file.write(text)

            return change

        def replaced(name: str, old: str, new: str) -> Callable[[Path], None]:
            def change(results: Path) -> None:
                text = (results / name).read_text()
                self.assertIn(old, text)
                (results / name).write_text(text.replace(old, new))

            return change

        entries = entry(), entry("abcdef01", fib=values(ran=900.0))
        self.assertTrue(self.check(*entries)[0])
        for name, change in {
            "another file": written("more.txt", "more"),
            "a missing file": lambda results: (results / "speed.md").unlink(),
            "a link in the file system": lambda results: (results / "more").symlink_to("/etc"),
            "a script in the page": written("site/index.html", "<script src=//evil.example/x.js></script>"),
            "another page": replaced("site/index.html", "Find a program", "Pay here"),
            "a script in the data": replaced("site/index.html", '"about":"', '"about":"</script><script>'),
            "other numbers in the page": replaced("site/index.html", '"ran":[900.0', '"ran":[90.0'),
            "links to somewhere else in the page": replaced("site/index.html", live.HOME, "https://evil.example"),
            "text as a number": replaced("speed.json", '"ran":[900.0', '"ran":["a"'),
            "text as a commit": replaced("speed.json", "abcdef01", "abcdefgh"),
            "a strange name": replaced("speed.json", '"orders"', '"or/ders"'),
            "text as a number of the quality": replaced("metrics.json", "283", '"a"'),
            "a comment with a name": written("comment.md", "@somebody"),
            "a comment with HTML": written("comment.md", "<b>"),
            "a long comment": written("comment.md", "long " * 1000),
            **{f"a comment with {link}": written("comment.md", link) for link in (
                "https://evil.example", "HTTPS://evil.example", "www.evil.example", "WWW.evil.example",
                "[a](//evil.example/x)", "[a](/evil)", f"[a]({live.HOME}/issues)",
                "[a](https://githubXcom/Liteykin/typhon/commit/abcdef01)",
            )},
        }.items():  # fmt: skip
            with self.subTest(name):
                self.assertFalse(self.check(*entries, change=change)[0])


class Writing(Step):
    name = "Write the branch"

    def setUp(self) -> None:
        super().setUp()
        self.origin = self.place / "origin.git"
        self.git("init", "--quiet", "--bare", self.origin)

    def git(self, *args: str | Path) -> str:
        return subprocess.run(["git", *args], check=True, capture_output=True, text=True).stdout

    def push(self, results: Path, **environment: str) -> subprocess.CompletedProcess[str]:
        """Each run starts with the results only, without what git has made of them."""
        where = self.place / f"push of {results.name}"
        shutil.rmtree(where, ignore_errors=True)
        shutil.copytree(results, where)
        return self.run_in(where, HERE=str(self.origin), **environment)

    def newest(self) -> str:
        return json.loads(self.git("-C", self.origin, "show", "metrics:speed.json"))[-1]["commit"]

    def test_the_branch_has_one_commit_with_the_newest_state(self) -> None:
        for name, entries in {"one": [entry()], "two": [entry(), entry("abcdef01")]}.items():
            done = self.push(self.results(name, *entries))
            self.assertEqual(done.returncode, 0, done.stderr)
            self.assertEqual(self.newest(), entries[-1]["commit"])
        self.assertEqual(self.git("-C", self.origin, "rev-list", "--count", "metrics").strip(), "1")

    def test_the_newest_results_can_be_written_again(self) -> None:
        results = self.results("one", entry())
        for _ in range(2):
            self.assertEqual(self.push(results).returncode, 0)

    def test_older_results_do_not_replace_newer_ones(self) -> None:
        old, new = self.results("one", entry()), self.results("two", entry(), entry("abcdef01"))
        self.push(old)
        self.push(new)
        done = self.push(old)
        self.assertEqual(done.returncode, 1)
        self.assertIn("The branch already has abcdef01", done.stdout)
        self.assertEqual(self.newest(), "abcdef01")

    def test_a_branch_without_speed_gets_it(self) -> None:
        results = self.results("one", entry())
        before = self.place / "before"
        shutil.copytree(results, before)
        (before / "speed.json").unlink()
        self.assertEqual(self.push(before).returncode, 0)
        self.assertEqual(self.push(results).returncode, 0)
        self.assertEqual(self.newest(), "12345678")

    def test_what_another_run_writes_meanwhile_stays(self) -> None:
        self.push(self.results("one", entry()))
        self.push(self.results("faster", entry(), entry("fa57e400")))
        faster = self.place / "push of faster"
        self.git("-C", self.origin, "update-ref", "-d", "refs/heads/metrics")
        self.push(self.place / "one")
        program(self.place / "bin" / "git", GIT)
        real = shutil.which("git") or ""
        done = self.push(self.results("two", entry(), entry("abcdef01")), GIT=real, FASTER=str(faster))
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("stale info", done.stderr)
        self.assertEqual(self.newest(), "fa57e400")

    def test_a_repository_that_does_not_answer_stops_it(self) -> None:
        results = self.results("one", entry())
        shutil.rmtree(self.origin)
        self.assertNotEqual(self.push(results).returncode, 0)


class Telling(Step):
    name = "Tell the pull request"

    def setUp(self) -> None:
        super().setUp()
        program(self.place / "bin" / "gh", GH)

    def asked(
        self, *comments: tuple[str, str], text: str = "", merged: bool = True, refused: str = "nothing"
    ) -> list[str]:
        """What GitHub is asked to do, apart from the questions."""
        pulls = [{"number": 7, "merged_at": "2026-12-30" if merged else None}]
        written = [{"id": place, "user": {"login": who}, "body": body} for place, (who, body) in enumerate(comments, 1)]
        (self.temp / "pulls.json").write_text(json.dumps(pulls))
        (self.temp / "comments.json").write_text(json.dumps(written))
        (self.temp / "comment.md").unlink(missing_ok=True)
        if text:
            (self.temp / "comment.md").write_text(text)
        log = self.place / "log"
        log.write_text("")
        known = {"GITHUB_REPOSITORY": "a/b", "PAGE": "https://a.example/b/", "LOG": str(log), "REFUSED": refused}
        done = self.run_in(self.temp, **known)
        self.assertEqual(done.returncode, refused != "nothing", done.stderr)
        return [line for line in log.read_text().splitlines() if "--silent" in line]

    def test_a_change_makes_one_comment(self) -> None:
        self.assertEqual(self.asked(text="Faster."), ["api --silent repos/a/b/issues/7/comments --field body=@body.md"])
        body = (self.temp / "body.md").read_text()
        self.assertEqual(body, f"{MARK}\nFaster.\n\n[The history of every program](https://a.example/b/)\n")

    def test_the_same_commit_again_changes_the_comment(self) -> None:
        comments = [("somebody", MARK), ("github-actions[bot]", "Hello"), ("github-actions[bot]", MARK)]
        self.assertEqual(
            self.asked(*comments, *comments, text="Faster."),
            ["api --silent --method PATCH repos/a/b/issues/comments/3 --field body=@body.md"],
        )

    def test_without_a_change_there_is_no_comment(self) -> None:
        self.assertEqual(self.asked(("somebody", MARK)), [])
        self.assertEqual(
            self.asked(("github-actions[bot]", MARK)), ["api --silent --method DELETE repos/a/b/issues/comments/1"]
        )

    def test_a_commit_without_a_pull_request_has_no_place_for_it(self) -> None:
        self.assertEqual(self.asked(text="Faster.", merged=False), [])

    def test_there_is_no_second_comment_if_the_first_cannot_be_found(self) -> None:
        self.assertEqual(self.asked(text="Faster.", refused="--paginate"), [])


if __name__ == "__main__":
    unittest.main()

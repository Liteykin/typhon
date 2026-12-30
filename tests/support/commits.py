"""The lists of commits with their numbers, `metrics.json` and `speed.json`. The newest is the last one."""

import json
import subprocess
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent.parent

type Entry = dict[str, Any]  # what was measured of a `commit`


def git(*args: str | Path) -> str:
    return subprocess.run(["git", "-C", ROOT, *args], check=True, capture_output=True, text=True).stdout


def newest() -> tuple[str, str]:
    """The commit that is here now, and its day."""
    commit, day = git("log", "-1", "--abbrev=8", "--format=%h %cs").split()
    return commit, day


def later(before: str, commit: str) -> int:
    """How many commits came since the one before."""
    return int(git("rev-list", "--count", f"{before}..{commit}"))


def read(file: Path) -> list[Entry]:
    return json.loads(file.read_text()) if file.exists() else []


def save(file: Path, entries: list[Entry]) -> None:
    lines = (json.dumps(entry, separators=(",", ":")) for entry in entries)
    file.write_text("[\n" + ",\n".join(lines) + "\n]\n")


def earlier(entries: list[Entry], commit: str) -> list[Entry]:
    """What was measured before this commit. The same commit again replaces its numbers. An older one would count as the
    newest from then on, so there is no way to add it."""
    if not entries:
        return entries
    last = entries[-1]["commit"]
    if last == commit:
        return entries[:-1]
    if not later(last, commit):
        sys.exit(f"{commit} is older than {last}, which was measured already")
    return entries


def steady(entries: list[Entry]) -> set[str]:
    """The programs that all of these commits have, and none has edited since the first one. Only their mean says what
    Typhon did: with another program, it would change too."""
    if not entries:
        return set()
    known = set.intersection(*(set(entry["programs"]) for entry in entries))
    return known.difference(*(entry["edited"] for entry in entries[1:]))

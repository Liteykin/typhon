"""Repairs a program with only the output of `typhon check --fix --json`.

    python3 tests/tools/repair.py <typhon> <file.py>

It applies one suggestion at a time to the file, and prints the problems that are left and have no
suggested edit.
"""

import json
import subprocess
import sys


def ask(typhon, path):
    done = subprocess.run([typhon, "check", "--fix", "--json", path], capture_output=True, text=True, timeout=60)
    return json.loads(done.stdout)["problems"]


def place(lines, line, column):
    return sum(map(len, lines[: line - 1])) + column - 1


def apply(path, edits):
    with open(path, encoding="utf-8", newline="") as file:
        text = file.read()
    lines = text.splitlines(keepends=True)
    for edit in sorted(edits, key=lambda e: (e["at"]["line"], e["at"]["column"]), reverse=True):
        at = edit["at"]
        first, last = place(lines, at["line"], at["column"]), place(lines, at["end_line"], at["end_column"])
        assert text[first:last] == at["text"], (text[first:last], at)
        text = text[:first] + edit["replace_with"] + text[last:]
    with open(path, "w", encoding="utf-8", newline="") as file:
        file.write(text)


def repair(typhon, path):
    steps, seen = 0, set()
    while problems := ask(typhon, path):
        usable = [p for p in problems if p["fix"] and p["fix"]["edits"] and str(p["at"]) + p["says"] not in seen]
        if not usable:
            return steps, problems
        seen.add(str(usable[0]["at"]) + usable[0]["says"])
        apply(usable[0]["at"]["file"], usable[0]["fix"]["edits"])
        steps += 1
    return steps, []


if __name__ == "__main__":
    steps, left = repair(sys.argv[1], sys.argv[2])
    print(f"{steps} repaired, {len(left)} left")
    for problem in left:
        choice = problem["fix"]["says"] if problem["fix"] else "no suggestion"
        print(f"  line {problem['at']['line']}: {problem['says']} ({choice})")
    sys.exit(bool(left))

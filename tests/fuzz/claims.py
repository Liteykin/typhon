"""Tests with Python whether `typhon check` is right about code that always fails.

Code that is reported to fail every time must never work. So each such place is watched while
Python runs the program.

    python3 tests/fuzz/claims.py <file> ...
"""

import ast
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

TYPHON = os.environ.get("TYPHON", str(Path(__file__).resolve().parent.parent.parent / "target/release/typhon"))
WORKED = 99
# This defines `worked`, which a place calls if it works after all.
WATCH = f"import builtins, os\nbuiltins.worked = lambda value=None: os._exit({WORKED})\n"
RUN = WATCH + "import sys, runpy\nrunpy.run_path(sys.argv[1], run_name='__main__')\n"


def watched(code: str, at: dict) -> str | None:
    """The program with a call of `worked` for the value at this place, or after this statement."""
    lines = code.split("\n")
    start, end = (at["line"], at["column"] - 1), (at["end_line"], at["end_column"] - 1)
    for node in ast.walk(ast.parse(code)):
        if isinstance(node, ast.expr) and isinstance(getattr(node, "ctx", ast.Load()), ast.Load):
            # Python counts these columns in bytes.
            first, last = lines[node.lineno - 1].encode(), lines[node.end_lineno - 1].encode()
            columns = len(first[: node.col_offset].decode()), len(last[: node.end_col_offset].decode())
            if (node.lineno, columns[0]) == start and (node.end_lineno, columns[1]) == end:
                last = lines[end[0] - 1]
                lines[end[0] - 1] = last[: end[1]] + ")" + last[end[1] :]
                first = lines[start[0] - 1]
                lines[start[0] - 1] = first[: start[1]] + "worked(" + first[start[1] :]
                return "\n".join(lines)
    for node in ast.walk(ast.parse(code)):
        if isinstance(node, ast.Assign | ast.AugAssign | ast.Delete | ast.AnnAssign) and node.lineno == start[0]:
            lines.insert(node.end_lineno, " " * node.col_offset + "worked()")
            return "\n".join(lines)
    return None


def judge(file: Path) -> tuple[int, list[str]]:
    """The number of such reports about a program, and those that are wrong."""
    answer = subprocess.run([TYPHON, "check", "--json", file], capture_output=True, text=True, timeout=60)
    claims = [problem for problem in json.loads(answer.stdout)["problems"] if problem["code"] == "E0402"]
    wrong = []
    for claim in claims:
        code = watched(file.read_text(), claim["at"])
        where = f"{file}:{claim['at']['line']}: `{claim['at']['text']}` {claim['label']}"
        if code is None:
            wrong.append(f"nothing to watch at {where}")
            continue
        with tempfile.NamedTemporaryFile("w", suffix=".py") as copy:
            copy.write(code)
            copy.flush()
            try:
                result = subprocess.run(
                    [sys.executable, "-W", "ignore", "-c", RUN, copy.name],
                    capture_output=True,
                    stdin=subprocess.DEVNULL,
                    timeout=20,
                )
            except subprocess.TimeoutExpired:
                continue
        if result.returncode == WORKED:
            wrong.append(f"this works: {where}")
    return len(claims), wrong


if __name__ == "__main__":
    count = 0
    for name in sys.argv[1:]:
        claims, wrong = judge(Path(name))
        count += claims
        print(*wrong, sep="\n", end="\n" if wrong else "")
    print(f"{count} claims")

"""Runs every `print` of the test programs as a separate program.

A program only gets the parts of the library that it mentions. In a program that uses many
features, a part that is missing for one of them can be there because of another one. So this
takes each `print` at the top level of a program, with only the definitions that it needs, and
compares the result with CPython.

    python3 tests/tools/alone.py [part of parts] [name ...]
"""

import ast
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
TYPHON = str(Path(os.environ.get("TYPHON", ROOT / "target" / "release" / "typhon")).resolve())
JOBS = int(os.environ.get("JOBS", "4"))


def names(node: ast.AST, kind: type[ast.expr_context]) -> set[str]:
    return {n.id for n in ast.walk(node) if isinstance(n, ast.Name) and isinstance(n.ctx, kind)}


def sets(statement: ast.stmt) -> set[str]:
    """The names that a statement at the top level defines or changes."""
    match statement:
        case ast.FunctionDef() | ast.ClassDef() | ast.TypeAlias(name=ast.Name()):
            return {statement.name if isinstance(statement.name, str) else statement.name.id}
        case ast.Import() | ast.ImportFrom():
            return {(alias.asname or alias.name).split(".")[0] for alias in statement.names}
        case ast.Expr(ast.Call(ast.Attribute(ast.Name(name)))):
            return {name}
        case _:
            return names(statement, ast.Store)


def alone(text: str) -> list[str]:
    """One program for each `print`, unless it needs something that this can't trace."""
    body = ast.parse(text).body
    lines = text.split("\n")
    found = []
    for at, statement in enumerate(body):
        if not isinstance(statement, ast.Expr) or not ast.unparse(statement).startswith("print("):
            continue
        needed, wanted = [statement], names(statement, ast.Load)
        # Statements that change a name also count, so this always starts from the top.
        while more := [s for s in body[:at] if s not in needed and sets(s) & wanted]:
            needed += more
            for each in more:
                wanted |= names(each, ast.Load) | names(each, ast.Store)
                wanted |= {n.value for n in ast.walk(each) if isinstance(n, ast.Constant) and isinstance(n.value, str)}
        needed.sort(key=lambda s: s.lineno)
        parts = []
        for each in needed:
            first = min([each.lineno, *(d.lineno for d in getattr(each, "decorator_list", []))])
            parts.append("\n".join(lines[first - 1 : each.end_lineno]))
        found.append("\n".join(parts) + "\n")
    return found


def run(command: list[str], folder: str) -> tuple[int, str]:
    try:
        done = subprocess.run(command, capture_output=True, text=True, cwd=folder, timeout=60, stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired:
        return -1, ""
    return done.returncode, done.stdout


def compare(job: tuple[str, int, str]) -> str | None:
    name, number, text = job
    with tempfile.TemporaryDirectory() as folder:
        file = Path(folder, "alone.py")
        file.write_text(text)
        theirs = run(["python3", "alone.py"], folder)
        ours = run([TYPHON, "run", "alone.py"], folder)
        # Without the `seed` of its program, a random number is different in each run.
        is_random = ours != theirs and run(["python3", "alone.py"], folder) != theirs
    if theirs[0] != 0 or ours == theirs or ours[0] in (2, 3) or is_random:
        # An error of the checker can only come from what is missing around the `print`.
        return f"refused {name} {number}" if theirs[0] == 0 and ours[0] == 2 else None
    return f"DIFFERENT {name} {number}: {ours[0]}\n{text}--- Python\n{theirs[1]}--- Typhon\n{ours[1]}"


def main() -> None:
    args = sys.argv[1:]
    part, parts = (int(args.pop(0)), int(args.pop(0))) if len(args) > 1 and args[0].isdigit() else (0, 1)
    # A folder with a `main.py` is one program, which this can't split.
    files = sorted((ROOT / "tests" / "programs").rglob("*.py"))
    files = [f for f in files if not any((folder / "main.py").exists() for folder in f.parents)]
    files = [f for i, f in enumerate(files) if i % parts == part and (not args or f.stem in args)]
    jobs = [(f.stem, i, text) for f in files for i, text in enumerate(alone(f.read_text()))]
    refused = different = 0
    with ThreadPoolExecutor(JOBS) as pool:
        for found in pool.map(compare, jobs):
            if found and found.startswith("refused"):
                refused += 1
                if "-v" in sys.argv or os.environ.get("SHOW"):
                    print(found)
            elif found:
                different += 1
                print(found)
    print(f"{len(jobs)} programs, {refused} refused, {different} different")
    sys.exit(different > 0)


if __name__ == "__main__":
    main()

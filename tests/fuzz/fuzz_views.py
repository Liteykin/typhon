"""Passes all kinds of values to functions that only read them, on Typhon and on CPython.

    python3 tests/fuzz/fuzz_views.py <programs> [first seed] [--build]

`Iterable[T]`, `Collection[T]` and `Sequence[T]` take lists, tuples, sets, ranges, dictionaries
and texts, with items of `T` or of a narrower type. Typhon passes some of them unchanged, and
others as a list with the same items. That must never be visible: not when the items have another
layout in memory, and not when the function changes the same list through another name.
"""

import collections
import os
import random
import re
import subprocess
import sys
import tempfile
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from typing import Any

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TYPHON = os.environ.get("TYPHON", os.path.join(ROOT, "target/debug/typhon"))
START = '''import sys
from collections.abc import Callable, Collection, Iterable, Sequence


class Shape:
    def __init__(self, size: int) -> None:
        self.size = size

    def name(self) -> str:
        return f"s{self.size}"


class Box(Shape):
    def name(self) -> str:
        return f"b{self.size}"


class Plus:
    def __init__(self, by: int) -> None:
        self.by = by

    def __call__(self, x: int) -> int:
        return x + self.by


def twice(x: int) -> int:
    return x * 2


n = len(sys.argv)
'''
STEP = "Callable[[int], int]"
# The types that fit where an item of a type is expected, and how to print such an item.
FITS = {
    "int": ["int"],
    "float": ["float"],
    "str": ["str"],
    "Shape": ["Shape", "Box", "Box"],
    STEP: [STEP, "Plus", "Plus"],
    "int | None": ["int | None", "int", "int"],
    "str | None": ["str | None", "str", "str"],
    "float | None": ["float | None", "float"],
    "Shape | None": ["Shape | None", "Shape", "Box"],
    "int | str": ["int | str", "int", "str"],
    "Shape | str": ["Shape | str", "Shape", "Box", "str"],
    "Shape | int": ["Shape | int", "Shape", "Box", "int"],
    "int | str | None": ["int | str | None", "int", "str", "int | str", "str | None"],
    "tuple[int, str]": ["tuple[int, str]"],
    "tuple[int | None, str]": ["tuple[int | None, str]", "tuple[int, str]"],
    "tuple[Shape, int]": ["tuple[Shape, int]", "tuple[Box, int]"],
    "list[int]": ["list[int]"],
    "list[int] | None": ["list[int] | None", "list[int]"],
}
SHOWN = {
    "int": "str({0} + 1)",
    "float": "str({0} / 2)",
    "str": "{0}.upper()",
    "Shape": "{0}.name()",
    STEP: "str({0}(3))",
    "int | None": "('-' if {0} is None else str({0} + 1))",
    "str | None": "('-' if {0} is None else {0} + '!')",
    "float | None": "('-' if {0} is None else str({0} / 2))",
    "Shape | None": "('-' if {0} is None else {0}.name())",
    "int | str": "({0} + '!' if isinstance({0}, str) else str({0} + 1))",
    "Shape | str": "({0} if isinstance({0}, str) else {0}.name())",
    "Shape | int": "({0}.name() if isinstance({0}, Shape) else str({0} + 1))",
    "int | str | None": "('-' if {0} is None else {0} if isinstance({0}, str) else str({0} + 1))",
    "tuple[int, str]": "f'{{{0}[0]}}{{{0}[1]}}'",
    "tuple[int | None, str]": "f'{{{0}[0]}}{{{0}[1]}}'",
    "tuple[Shape, int]": "f'{{{0}[0].name()}}{{{0}[1]}}'",
    "list[int]": "str({0})",
    "list[int] | None": "str({0})",
}
CAN_BE_KEYS = ["int", "str", "float", "tuple[int, str]"]


class Writer:
    def __init__(self, seed: int) -> None:
        self.r = random.Random(seed)
        self.lines: list[str] = []
        # The name of each function, the view and the type of the items that it takes, and the type
        # of the items in the list that it changes.
        self.functions: list[tuple[str, str, str, str | None]] = []

    def item(self, ty: str) -> str:
        r = self.r
        if ty.startswith("Callable"):
            return r.choice(["twice", f"Plus({r.randrange(9)})", f"lambda x: x - {r.randrange(9)}"])
        if ty.startswith("tuple["):
            return "(" + ", ".join(self.item(part.strip()) for part in ty[6:-1].split(",")) + ")"
        kind = r.choice(ty.split(" | "))
        return {
            "None": "None",
            "int": r.choice(["n", str(r.randrange(12)), f"n + {r.randrange(9)}", f"-{r.randrange(1, 5)}"]),
            "float": r.choice(["0.5", "n / 4", "2.0", "-1.25"]),
            "str": r.choice(["'a'", "'é!'", "''", "str(n)", "'xyz'"]),
            "Shape": r.choice([f"Shape({r.randrange(9)})", f"Box({r.randrange(9)})", "Shape(n)"]),
            "Box": f"Box({r.randrange(9)})",
            "Plus": f"Plus({r.randrange(9)})",
            "list[int]": r.choice(["[]", "[n]", "[1, n, 3]"]),
        }[kind]

    def items(self, ty: str, fewest: int = 0) -> str:
        return ", ".join(self.item(ty) for _ in range(self.r.randint(fewest, 5)))

    def body(self, view: str, ty: str, own: str | None) -> None:
        r, shown = self.r, SHOWN[ty]
        ways = [
            [f"for x in xs:", f"    out += {shown.format('x')}"],
            [f"for i, x in enumerate(xs):", f"    out += str(i) + {shown.format('x')}"],
            [f"out += ' '.join({shown.format('x')} for x in xs)"],
            [f"out += str(len([x for x in xs]))"],
            [f"more = list(xs)", f"out += str(len(more)) + ''.join({shown.format('m')} for m in more)"],
            [f"more = [*xs]", "more.reverse()", f"out += ''.join({shown.format('m')} for m in more[:2])"],
            [f"for x, y in zip(xs, xs):", f"    out += {shown.format('x')} + {shown.format('y')}"],
        ]
        if view != "Iterable":
            ways += [
                [f"out += str(len(xs))"],
                [f"if xs:", "    out += 'some'"],
                [f"out += 'none' if not xs else str(len(xs) * 2)"],
            ]
            if ty in CAN_BE_KEYS or ty in ("int | None", "int | str", "str | None"):
                ways.append([f"out += str({self.item(ty)} in xs)"])
        if view == "Sequence":
            place = r.choice(["0", "-1", "n", "1", "len(xs) - 1", "2"])
            ways += [
                [f"y = xs[{place}]", f"out += {shown.format('y')}"],
                [f"for i in range(len(xs)):", "    z = xs[i]", f"    out += {shown.format('z')}"],
                [f"for x in reversed(xs):", f"    out += {shown.format('x')}"],
                [f"if len(xs) > {place}:", "    CHANGE", f"    y = xs[{place}]", f"    out += {shown.format('y')}"],
                [f"for x in xs[{r.choice(['1:', ':2', '::-1', 'n:'])}]:", f"    out += {shown.format('x')}"],
            ]
        for name, other, wanted, changes in self.functions:
            if changes is None and wanted == ty and (other == view or other == "Iterable" or view == "Sequence"):
                ways += [[f"out += {name}(xs, 0)"]] * 2
        changes = ["pass"]
        if own is not None:
            changes = [
                "own.pop()",
                "own.clear()",
                f"own.append({self.item(own)})",
                f"own[0] = {self.item(own)}",
                f"own.insert(0, {self.item(own)})",
            ]
            ways += [[change] for change in changes]
            ways.append(
                [
                    "for i in range(3):",
                    f"    {r.choice(changes)}",
                    "    out += ''.join(" + shown.format("x") + " for x in xs)",
                ]
            )
        for _ in range(r.choice([1, 1, 2, 3, 6])):
            self.lines += ["    " + line.replace("CHANGE", r.choice(changes)) for line in r.choice(ways)]

    def function(self, name: str) -> None:
        r = self.r
        view, ty = r.choice(["Iterable", "Collection", "Sequence", "Sequence"]), r.choice(list(FITS))
        own = r.choice(FITS[ty]) if r.random() < 0.35 else None
        more = f", own: list[{own}]" if own else ""
        self.lines.append(f"def {name}(xs: {view}[{ty}]{more}, depth: int) -> str:")
        if r.random() < 0.6:
            # A recursive function can't be inlined.
            self.lines += ["    if depth > 0:", f"        return {name}(xs{', own' if own else ''}, depth - 1)"]
        self.lines.append("    out = ''")
        self.body(view, ty, own)
        self.lines += ["    return out", "", ""]
        self.functions.append((name, view, ty, own))

    def call(self, number: int) -> None:
        r = self.r
        name, view, ty, own = r.choice(self.functions)
        given = own or r.choice(FITS[ty])
        items = self.items(given)
        setup = [f"v{number}: list[{given}] = [{items}]"]
        value, second = f"v{number}", f"v{number}"
        way = r.choice(["same", "same", "same", "display", "tuple", "row", "keys", "set", "range", "text", "copy"])
        if own and way != "same":
            setup = [f"v{number}: list[{given}] = [{items}]"]
        if way == "display" and items:
            value = f"[{items}]"
        elif way == "tuple" and items:
            value = f"({items},)"
        elif way == "row":
            value = f"tuple(v{number})"
        elif way == "copy":
            value = f"v{number}[:]"
        elif way == "keys" and given in CAN_BE_KEYS and view != "Sequence":
            value = f"{{k: 1 for k in v{number}}}"
        elif way == "set" and given == "int" and view != "Sequence":
            value = f"{{{self.item('int')}}}"
        elif way == "range" and given == "int":
            value = f"range({r.choice(['n', '3', '1, 5', '5, n, -1'])})"
        elif way == "text" and given == "str":
            value = r.choice(["'abc'", "str(n)", "'é'"])
        depth = r.choice(["0", "n", "2"])
        args = f"{value}, {second}, {depth}" if own else f"{value}, {depth}"
        call = [f"print({name}({args}), len(v{number}))"]
        # In a loop, more calls are inlined than at the top level of the file.
        pad = ""
        if r.random() < 0.3:
            self.lines.append(f"for turn{number} in range(2):")
            pad = "    "
        self.lines += [
            pad + line for line in [*setup, "try:", "    " + call[0], "except IndexError as error:", "    print(error)"]
        ]

    def program(self) -> str:
        for number in range(self.r.randint(1, 5)):
            self.function(f"f{number}")
        for number in range(self.r.randint(2, 9)):
            self.call(number)
        return START + "\n\n" + "\n".join(self.lines) + "\n"


def run(command: list[str]) -> tuple[int, str, str]:
    done = subprocess.run(command, capture_output=True, text=True, timeout=60)
    # Such a parameter is a list for Typhon, whatever the program passes.
    out = re.sub(r"\b(?:tuple|string|range object) index out of range", "list index out of range", done.stdout)
    return done.returncode, out, (done.stderr.strip().splitlines() or [""])[-1]


def compare(text: str, seed: int, build: bool) -> tuple[str, str]:
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "program.py")
        with open(path, "w") as file:
            file.write(text)
        python = run([sys.executable, path])
        typhon = run([TYPHON, "run", path])
        if typhon[0] == 2:
            errors = subprocess.run([TYPHON, "check", path], capture_output=True, text=True).stderr
            titles = [line for line in errors.splitlines() if line.startswith("error[")]
            return "refused", titles[0] if titles else errors
        if build and typhon == python:
            out = os.path.join(folder, "program")
            subprocess.run([TYPHON, "build", path, "-o", out], capture_output=True)
            typhon = run([out])
    if typhon == python:
        return "same", ""
    if typhon[0] == 3:
        return "stopped", typhon[2]
    return "different", f"seed {seed}\n{text}\n--- Python {python[0]}\n{python[1]}{python[2]}\n--- Typhon {typhon[0]}\n{typhon[1]}{typhon[2]}"


def main(writer: Callable[[int], Any]) -> None:
    args = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    count, first = int(args[0]) if args else 100, int(args[1]) if len(args) > 1 else 0
    kinds, titles = collections.Counter(), collections.Counter()
    one = lambda seed: compare(writer(seed).program(), seed, "--build" in sys.argv)
    with ThreadPoolExecutor(int(os.environ.get("JOBS", "4"))) as pool:
        for kind, what in pool.map(one, range(first, first + count)):
            kinds[kind] += 1
            if kind == "different":
                print(what, "\n", flush=True)
            elif what:
                titles[what] += 1
    for title, times in titles.most_common(12):
        print(f"{times:5} × {title}")
    print(", ".join(f"{times} {kind}" for kind, times in kinds.most_common()))
    sys.exit(kinds["different"] > 0)


if __name__ == "__main__":
    main(Writer)

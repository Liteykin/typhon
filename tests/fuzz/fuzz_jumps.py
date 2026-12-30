"""Writes programs that jump out of nested loops, `try` and `with`, and runs them on Typhon and on CPython.

    python3 tests/fuzz/fuzz_jumps.py <programs> [first seed] [--build]

`break`, `continue`, `return`, `raise` and `yield` stand in every part of a `try` with `except`, `else` and `finally`, and
in a `with` whose manager may hide the exception. Only `raise` leaves a `finally`, because Typhon refuses the others.
The programs print where they are, what their variables hold, and which exceptions belong to another. Loops have few
turns, and a function only calls those before it.
"""

import random

from fuzz_views import main

START = '''import sys
from collections.abc import Iterator


class Low(Exception):
    pass


class Lower(Low):
    pass


class Gate:
    def __init__(self, name: str, hides: bool) -> None:
        self.name = name
        self.hides = hides

    def __enter__(self) -> int:
        print("in", self.name)
        return len(self.name)

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> bool:
        print("out", self.name, repr(error))
        return self.hides


def show(error: BaseException | None) -> str:
    names: list[str] = []
    while error is not None and len(names) < 6:
        names.append(f"{error!r}{'!' if error.__suppress_context__ else ''}")
        error = error.__cause__ or error.__context__
    return " < ".join(names)


n = len(sys.argv)
'''

ERRORS = ["Low", "Lower", "ValueError", "KeyError", "ZeroDivisionError"]
# Each comes before those that catch more.
CAUGHT = ["Lower", "Low", "KeyError", "LookupError", "ArithmeticError", "ValueError", "(Low, ValueError)", "Exception"]


class Writer:
    def __init__(self, seed: int):
        self.r = random.Random(seed)
        self.lines: list[str] = []
        self.count = 0
        self.functions: list[tuple[str, bool]] = []
        self.yields = False
        self.ends = False

    def mark(self) -> int:
        self.count += 1
        return self.count

    def raising(self) -> str:
        error = self.r.choice(ERRORS)
        return f"{error}({self.mark()})"

    def test(self) -> str:
        return self.r.choice(["a > 1", "a % 2 == 0", "b < a", "n > 0", "a + b > 4", "n > 5", "b % 3 == 1", "a == b"])

    def jump(self, loops: int, caught: str | None) -> str:
        """Something that leaves the place where it is."""
        ways = [f"raise {self.raising()}"] * 3 + [f"return {self.r.choice(['a', 'b', 'a + b', 'a * 10 + b'])}"] * 2
        if self.yields:
            ways = ways[:3] + ["return"]
        if self.ends:
            ways = ways[:3]
        if loops:
            ways += ["break", "continue"] * 2
        if caught:
            ways += ["raise", f"raise {self.raising()} from {caught}", f"raise {self.raising()} from None"]
        return self.r.choice(ways)

    def simple(self, loops: int, caught: str | None) -> list[str]:
        r = self.r
        ways = [
            [f"print({self.mark()}, a, b)"], [f"a += {r.randint(1, 3)}"], ["b = a - b"], [f"b += a * {r.randint(1, 3)}"],
            ["print(1 // (a - b))"], [f"if {self.test()}:", f"    {self.jump(loops, caught)}"],
            [f"if {self.test()}:", f"    {self.jump(loops, caught)}"],
        ]
        if caught:
            ways.append([f"print({self.mark()}, show({caught}))"])
        if self.yields:
            ways += [[f"yield a * 100 + {self.mark()}"]] * 3
        ways += [[f"a = {name}(a % 4, b % 3)"] for name, gives in self.functions if not gives]
        ways += [[f"for x in {name}(a % 4, b % 3):", "    b += x"] for name, gives in self.functions if gives]
        return r.choice(ways)

    def block(self, depth: int, loops: int, caught: str | None) -> list[str]:
        r, lines = self.r, []
        for _ in range(r.randint(1, 3)):
            kind = r.random() if depth < 4 else 1
            inner = lambda loops=loops, caught=caught: ["    " + line for line in self.block(depth + 1, loops, caught)]
            if kind < 0.3:
                lines += self.attempt(depth, loops, caught)
            elif kind < 0.42:
                gates = [f'Gate("g{self.mark()}", {self.test()})' for _ in range(r.choice([1, 1, 2]))]
                name = r.choice(["", " as b"])
                lines += [f"with {', '.join(gate + name for gate in gates)}:", *inner()]
            elif kind < 0.55:
                name = f"i{self.mark()}"
                ways = [f"for {name} in range({r.randint(0, 3)}):", f"for {name} in [a, b, 3][{r.randint(0, 2)}:]:"]
                lines += [r.choice(ways), f"    b += {name}", *inner(1)]
                if r.random() < 0.4:
                    lines += ["else:", *inner()]
            elif kind < 0.6:
                name = f"w{self.mark()}"
                lines += [f"{name} = {r.randint(1, 3)}", f"while {name} > 0:", f"    {name} -= 1", *inner(1)]
                if r.random() < 0.4:
                    lines += ["else:", *inner()]
            else:
                lines += self.simple(loops, caught)
        return lines

    def attempt(self, depth: int, loops: int, caught: str | None) -> list[str]:
        r = self.r
        inner = lambda caught=caught: ["    " + line for line in self.block(depth + 1, loops, caught)]
        lines = ["try:", *inner()]
        handlers = sorted(r.sample(range(len(CAUGHT)), r.choice([0, 1, 1, 2])))
        for kind in handlers:
            name = f"e{self.mark()}"
            lines += [f"except {CAUGHT[kind]} as {name}:", *inner(name)]
        if handlers and r.random() < 0.3:
            lines += ["else:", *inner()]
        if not handlers or r.random() < 0.4:
            outside, self.ends = self.ends, True
            lines += ["finally:", *("    " + line for line in self.block(depth + 1, 0, caught))]
            self.ends = outside
        return lines

    def function(self, name: str) -> None:
        self.yields = self.r.random() < 0.35
        returns = "Iterator[int]" if self.yields else "int"
        body = self.block(0, 0, None) + self.block(0, 0, None)
        end = ["yield b"] if self.yields else ["return a - b"]
        self.lines += ["", "", f"def {name}(a: int, b: int) -> {returns}:", *("    " + line for line in body + end)]
        self.functions.append((name, self.yields))

    def program(self) -> str:
        for number in range(self.r.randint(1, 3)):
            self.function(f"f{number}")
        self.lines += ["", ""]
        for name, gives in self.functions:
            for a, b in ((0, 0), (1, 2), (3, 1), (2, 2)):
                call = f"[*{name}({a}, {b})]" if gives else f"{name}({a}, {b})"
                self.lines += ["try:", f'    print("{name}", {call})', "except Exception as error:", "    print(show(error))"]
        return START + "\n".join(self.lines) + "\n"


if __name__ == "__main__":
    main(Writer)

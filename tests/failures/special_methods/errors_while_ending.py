# Only on Unix: Python collects garbage at other moments on Windows.
"""Exceptions in a `__del__` are only shown, and the program goes on until one that nobody handles."""

import sys
from collections import deque


class A:
    def __init__(self, name: str) -> None:
        self.name = name
        self.other: A | None = None

    def __del__(self) -> None:
        print("  -", self.name)


class Early:
    """Its `__del__` needs nothing, so it also runs if `__init__` fails."""

    def __init__(self, n: int) -> None:
        self.n = 10 // n

    def __del__(self) -> None:
        print("  early")


class Again:
    kept: list["Again"] = []

    def __init__(self, n: int) -> None:
        self.n = n

    def __del__(self) -> None:
        print("  again", self.n)
        self.n += 1
        Again.kept.append(self)


class Uses:
    def __init__(self, log: list[str]) -> None:
        self.log = log

    def close(self) -> None:
        self.log.append("closed")

    def __del__(self) -> None:
        self.close()
        raise RuntimeError("nobody sees this but stderr")


def fail(n: int) -> None:
    a = A("kept by the exception")
    Early(n)
    print(a.name)


def lose() -> None:
    x = Again(1)
    print("lose", x.n)


n = len(sys.argv) - 1
module = A("module")
other = {"x": A("x"), "y": A("y")}
nested = [[A("n0")], [A("n1"), A("n2")]]
q = deque([A("q0"), A("q1")])
t = (A("t0"), A("t1"), 5)
try:
    fail(n)
except ZeroDivisionError as e:
    print("caught", e)
print("after")
lose()
print(len(Again.kept), Again.kept[0].n)
Again.kept.clear()
print("cleared", len(Again.kept))
log: list[str] = []
u = Uses(log)
print(log)
u = Uses(log)
print(log)
del u
print(log)
for i in range(2):
    loop = A(f"loop{i}")
    loop.other = A(f"other{i}")
print("end")


def outer(depth: int) -> None:
    held = A(f"held{depth}")
    if depth:
        outer(depth - 1)
    raise ValueError(held.name)


outer(2)

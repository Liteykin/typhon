"""`isinstance(value, type)` tells classes from objects, and a sentinel has a few names of its own."""
import sys
from typing import Any

MISSING = sentinel("MISSING")


class Point:
    x = 3


def show(anything: Any, some: object, kind: type[Point], number: int | None, any_kind: type) -> None:
    print(isinstance(anything, type), isinstance(some, type), isinstance(kind, type), isinstance(number, type))
    print(isinstance(Point, type), isinstance(any_kind, type))
    if not isinstance(anything, type):
        print("no class", getattr(anything, "x" * len(sys.argv), "nothing"))


values: list[Any] = [Point(), 3, None, "a", MISSING]
for value in values:
    show(value, value, Point, None, Point)
print(dir(MISSING))

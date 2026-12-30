"""Calls with nothing but an empty list, where the attribute that gets the result says what could be in it."""

import copy
from typing import Any


def same[T](items: list[T]) -> list[T]:
    return items


def reset(line: "Line") -> None:
    line.names = same([])


class Line:
    def __init__(self) -> None:
        self.names = same(["a"])
        self.sorted = sorted(["b"])
        self.copied = copy.copy(["c"])
        self.made = made("d")
        self.anything: Any = None
        self.thing: object = None
        self.maybe: list[int] | None = None

    def clear(self) -> None:
        self.names = same([])


def made[T](item: T) -> list[T]:
    return [item]


def taken(line: Line) -> list[str]:
    if len(line.made) > 5:
        return same([])
    line.made = same([])
    return line.made


line = Line()
reset(line)
line.names.append("e")
print(line.names)
line.clear()
line.names.append("f")
line.sorted = same([])
line.sorted.append("g")
line.copied = copy.copy([])
line.copied.append("h")
print(line.names, line.sorted, line.copied, taken(line))

# Whatever is in these, nobody can tell the difference.
line.anything = same([])
line.thing = same([])
line.maybe = same([])
rows: list[object] = [1]
rows[0] = same([])
print(line.anything, line.thing, line.maybe, rows, len(same([])))

"""Variables that not every path sets, and the `UnboundLocalError` where none has."""

from __future__ import annotations

import sys
from collections.abc import Callable


class Point:
    def __init__(self, x: int) -> None:
        self.x = x


def number(kind: str) -> int:
    if kind == "a":
        value = 1
    elif kind == "b":
        value = 2
    return value


def text(kind: str) -> str:
    if kind == "a":
        value = "x" * 3
    elif kind == "b":
        value = kind + "y"
    return value + "!"


def maybe(kind: str) -> str | None:
    if kind == "a":
        value: str | None = None
    elif kind == "b":
        value = "there"
    return value


def several(kind: str) -> tuple[int, str, float]:
    if kind == "a":
        value = (1, "one", 1.5)
    elif kind == "b":
        value = (2, "two" + kind, 2.5)
    return value


def thing(kind: str) -> Point:
    for x in range(3):
        if kind == "ab"[x % 2]:
            point = Point(x)
    return point


def last(items: list[int]) -> int:
    for item in items:
        pass
    return item


def total(items: list[int]) -> int:
    for item in items:
        if item == items[0]:
            count = 0
        count += item
    return count


def tried(kind: str) -> int:
    try:
        value = int(kind)
    except ValueError as error:
        print("no number:", error)
    return value


def inside(kind: str) -> int:
    if kind == "a":
        value = 10

    def change() -> None:
        nonlocal value
        value = value + 1

    if kind != "c":
        change()
    return value


def items(kind: str) -> list[int]:
    if kind == "a":
        found = [1, 2]
    elif kind == "b":
        found = []
    found.append(3)
    return found


def rounds(kind: str) -> int:
    while True:
        if kind == "a":
            step = 1
        elif kind == "b":
            step = 2
        if step > 0:
            break
    return step


def show(function: Callable[[str], object]) -> None:
    for kind in ["a", "b", "c", "7"]:
        try:
            print(kind, function(kind), end=" ")
        except NameError as error:
            print(kind, type(error).__name__, error, end=" ")
    print()


show(number)
show(lambda kind: text(kind))
show(lambda kind: maybe(kind))
show(lambda kind: several(kind))
show(lambda kind: thing(kind).x)
show(lambda kind: last([1, 2, 3] if kind == "a" else []))
show(lambda kind: total([4, 5] if kind == "a" else []))
show(tried)
show(inside)
show(lambda kind: items(kind))
show(rounds)

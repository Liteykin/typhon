"""A `lambda` that nobody calls and an attribute that nobody fills, in a program with a protocol."""

from collections import deque
from typing import Protocol


class Named(Protocol):
    def name(self) -> str: ...


class Line:
    def __init__(self) -> None:
        self.waiting = deque()

    def name(self) -> str:
        return "line"


def show(thing: Named) -> None:
    print(thing.name())


line = Line()
show(line)
print(len(line.waiting))
twice = lambda number: number * 2

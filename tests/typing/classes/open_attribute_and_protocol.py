"""An attribute that starts as an empty `deque`, in a program with a protocol."""

from collections import deque
from typing import Protocol


class Named(Protocol):
    def name(self) -> str: ...


class Line:
    def __init__(self) -> None:
        self.waiting = deque()

    def name(self) -> str:
        return "line"

    def add(self, word: str) -> None:
        self.waiting.append(word)


def show(thing: Named) -> None:
    print(thing.name())


line = Line()
line.add("abba")
show(line)
print(line.waiting.popleft().upper(), len(line.waiting))

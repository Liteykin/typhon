"""Attributes that start as something empty, and nothing in the program says what could be in it."""

from collections import Counter, deque


class Line:
    def __init__(self, name: str) -> None:
        self.name = name
        self.waiting = deque()
        self.letters = Counter()


class Pair[T]:
    def __init__(self, item: T) -> None:
        self.item = item
        self.others = deque()


class Early:
    def __init__(self) -> None:
        self.count = 1
        return
        self.rest = deque()


print(Line("a").name, Pair(1).item, Early().count)

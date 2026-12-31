"""Attributes that start as an empty object of the library, where nothing says what is in it."""

from collections import Counter, defaultdict, deque


class Line:
    def __init__(self) -> None:
        self.waiting = deque()
        self.counts = defaultdict(int)
        self.letters = Counter()


line = Line()
print(len(line.waiting), len(line.counts), len(line.letters))

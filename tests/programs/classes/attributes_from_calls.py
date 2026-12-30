"""Attributes without a type in `__init__` get it from calls, methods and other attributes."""

from dataclasses import dataclass


def load(name: str) -> dict[str, list[int]]:
    return {name: [1, 2, 3]}


class Config:
    def __init__(self, text: str) -> None:
        self.parts = text.split(",")
        self.table = load(text)
        self.first = self.parts[0]
        self.count = len(self.parts)
        self.pairs = [(p, len(p)) for p in self.parts]
        self.biggest = max(self.pairs, key=lambda pair: pair[1])
        self.lookup = {p: n for p, n in self.pairs}
        self.other = Other(3)

    def total(self) -> int:
        return sum(self.lookup.values()) + self.count


class Other:
    def __init__(self, config: "Config | int") -> None:
        self.text = "x".upper()
        self.n = 3 if self.text else 4


class Stack[T]:
    def __init__(self, items: list[T]) -> None:
        self.items = items.copy()
        self.last = self.items[-1]

    def pop(self) -> T:
        self.last = self.items.pop()
        return self.last


class Child(Config):
    def __init__(self, text: str) -> None:
        super().__init__(text.strip())
        self.shout = self.first.upper()


@dataclass
class Row:
    text: str

    def __post_init__(self) -> None:
        self.text = self.text.strip()


c = Child(" ab,cde ")
print(c.parts, c.table, c.first, c.count, c.pairs, c.biggest, c.lookup, c.shout, c.total(), c.other.n)
s = Stack([1, 2])
print(s.pop(), s.last, Stack(["a"]).last, Row(" a "))

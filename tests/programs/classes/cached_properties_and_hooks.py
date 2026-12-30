"""`cached_property` in classes with `__getattr__` and `__setattr__`, and in recursive ones."""

import functools as ft
import sys
from functools import cached_property as lazy
from typing import Any


class Log:
    @lazy
    def lines(self) -> list[str]:
        print("new lines")
        return []

    def add(self, text: str) -> None:
        self.lines.append(text)


class Named:
    @ft.cached_property
    def title(self) -> str:
        return type(self).__name__.lower()


class Both(Named, Log):
    def __init__(self) -> None:
        self.n = 0

    @lazy
    def deep(self) -> dict[str, list[int]]:
        def inner() -> int:
            return len(self.title)

        return {self.title: [inner() + k for k in range(2)]}


b = Both()
b.add("x")
b.add("y")
print(b.lines, b.title, b.deep, vars(b))


class Magic:
    def __init__(self) -> None:
        self.asked: list[str] = []

    def __getattr__(self, name: str) -> int:
        self.asked.append(name)
        return len(name)

    @lazy
    def good(self) -> int:
        return self.other + 1

    @lazy
    def bad(self) -> int:
        raise AttributeError("in there")


m = Magic()
print(m.good, m.good, m.asked, m.bad, m.asked, m.nothing)
print(getattr(m, "bad"), hasattr(m, "bad"), vars(m))


class Careful:
    def __init__(self) -> None:
        self.n = 1

    def __setattr__(self, name: str, value: Any) -> None:
        print("set", name, value)
        super().__setattr__(name, value)

    def __delattr__(self, name: str) -> None:
        print("del", name)
        super().__delattr__(name)

    @lazy
    def size(self) -> int:
        return self.n * 5


c = Careful()
print(c.size, c.size)
c.size = 7
print(c.size)
del c.size
print(c.size, vars(c))


def look(x: Any) -> None:
    print(x.size, getattr(x, "size", "none"), hasattr(x, "nope"))


look(c)


class Tree:
    def __init__(self, left: "Tree | None", right: "Tree | None") -> None:
        self.left = left
        self.right = right

    @lazy
    def depth(self) -> int:
        return 1 + max(t.depth if t else 0 for t in (self.left, self.right))

    @lazy
    def least(self) -> "Tree":
        if self.left is None:
            return self
        return self.left.least


t = Tree(Tree(None, Tree(None, None)), None)
print(t.depth, t.least is t.left, t.least.right.depth if t.least.right else 0)
match t:
    case Tree(depth=3):
        print("three")
    case _:
        print("other")
for name in ["size", *sys.argv[1:]]:
    setattr(c, name, 9)
    print(getattr(c, name), vars(c))
    delattr(c, name)
    print(getattr(c, name))

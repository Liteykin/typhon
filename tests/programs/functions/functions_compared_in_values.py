"""Built-in functions, methods below a class and functions inside of other values, compared."""

import math
import operator
from collections import deque
from collections.abc import Callable
from dataclasses import dataclass
from functools import partial
from typing import Any


class Base:
    def go(self) -> int:
        return 1

    def stay(self) -> int:
        return 2

    @staticmethod
    def twice(x: int) -> int:
        return 2 * x

    @classmethod
    def make(cls) -> int:
        return 3


class Sub(Base):
    def go(self) -> int:
        return 10


@dataclass
class Point:
    x: int

    def size(self) -> int:
        return self.x


def same(a: Callable[[], int], b: Callable[[], int]) -> bool:
    return a == b


def plus(a: int, b: int) -> int:
    return a + b


def name_of(function: Callable[[int, int], int]) -> str:
    if function is operator.add:
        return "add"
    if function is operator.mul:
        return "mul"
    if function == plus:
        return "plus"
    return "other"


def number(function: Callable[[float], float]) -> str:
    names = {math.sin: "sin", math.cos: "cos", abs: "abs"}
    return names.get(function, "?")


def main() -> None:
    sub = Sub()
    base: Base = sub
    other = Sub()
    print(same(base.go, sub.go), same(base.go, base.stay), same(sub.go, other.go), same(sub.stay, base.stay))
    print(same(Base.make, Base.make))
    p, q = Point(1), Point(1)
    print(p == q, same(p.size, q.size), same(p.size, p.size))
    print(name_of(operator.add), name_of(operator.mul), name_of(plus), name_of(operator.sub), name_of(lambda a, b: a))
    print(number(math.sin), number(math.cos), number(abs), number(math.tan))
    pairs = [("go", sub.go), ("stay", sub.stay)]
    print(pairs == [("go", sub.go), ("stay", sub.stay)], pairs.index(("stay", base.stay)))
    queue: deque[Callable[[], int]] = deque([sub.go, sub.stay, other.go])
    print(sub.stay in queue, other.stay in queue, queue.count(sub.go), queue.index(other.go))
    queue.remove(sub.stay)
    print(len(queue), len({sub.go, sub.go, other.go, base.go}), hash(sub.go) == hash(base.go), hash(plus) == hash(plus))
    things: list[Any] = [plus, sub.go, 3, "a"]
    print(plus in things, sub.go in things, other.go in things, things.index("a"))
    half = partial(plus, 1)
    print(half == half, partial(plus, 1) == partial(plus, 1))
    calls: dict[Callable[[], int], int] = {}
    for function in (sub.go, sub.stay, base.go, other.go):
        calls[function] = calls.get(function, 0) + 1
    print(sorted(calls.values()))
    functions = [lambda i=i: i for i in range(3)]
    print(functions[0] == functions[0], functions[0] == functions[1], len(set(functions)))


main()

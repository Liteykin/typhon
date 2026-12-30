"""Lists that are sorted by every kind of item, both ways, and with keys that change their mind."""

import pprint
import sys
from collections import OrderedDict, defaultdict, deque
from dataclasses import dataclass, field
from types import SimpleNamespace
from typing import Any, NamedTuple

few = len(sys.argv)
large = 2 ** (70 * few)


def both(items: list[Any]) -> None:
    print(sorted(items), sorted(items, reverse=True))


flags = [few == 1, few == 2, True, False]
flags.sort()
print(flags, sorted(flags, reverse=True), sorted(bytearray(b"hello")), sorted(b"hello", reverse=True))
data = list(b"some bytes")
data.sort(reverse=True)
print(data, sorted([0.0, -0.0, 1.5, -1.5, -0.0]), sorted([0.0, -0.0, 1.5, -1.5, -0.0], reverse=True))
print(sorted([large, 1, -large, 0]), sorted([large, 1, -large, 0], reverse=True))
mixed: list[int | float] = [1, 2.5, large, -0.5]
print(sorted(mixed), sorted(mixed, reverse=True))
print(sorted([(1, "b"), (1, "a"), (0, "c")]), sorted([[2, 1], [2], []], reverse=True), sorted(["b", "", "a\0", "a"]))
print(sorted([(1.5, large), (1.5, 1), (0.5, 2)]), sorted([(True, b"b"), (True, b"a"), (False, b"")]))
print(sorted(["é", "z", "a", "日", "😀"], reverse=True), sorted([b"b", b"", b"a\0", b"a"]))


class Odd:
    def __init__(self, number: int) -> None:
        self.number = number

    def __lt__(self, other: Odd) -> bool:
        return self.number % 5 < other.number % 5

    def __repr__(self) -> str:
        return str(self.number)


print(sorted([Odd(n) for n in range(30)]), sorted([Odd(n) for n in (9, 8, 7, 6, 5, 4)], reverse=True))


class Point(NamedTuple):
    x: int
    y: float = 0.5


@dataclass
class Node:
    name: str
    items: list[int] = field(default_factory=list)


words = [f"word{number}" for number in range(12)]
nodes = [Node("one", list(range(30))), Node("two")]
pprint.pprint({"points": (Point(1),), "nodes": nodes, "none": None, "words": words})
pprint.pprint({None: 1, "a": 2, 3: large, 2.5: 1, b"b": 2, (1, 2): 3, (1,): 4}, width=20)
pprint.pprint({large, 1, 2.5, -large}, width=20)
pprint.pprint([(few,), ((few, 2),), [(1,)], {(1,): {1}}, {few: ()}], width=10, depth=2)
pprint.pprint([deque([1, 2], 3), OrderedDict(a=1), defaultdict[str, int](int), frozenset({1})])
pprint.pprint(SimpleNamespace(name="a" * 30, words=words[:6]), width=50)
long: list[object] = ["some words\nin several lines\r\n and more of them", "", b"bytes " * 12, bytearray(b"more " * 14)]
pprint.pprint(long, width=30)
pprint.pprint("one\x1ctwo\u2028three \x0b four " * 3, width=20)
pprint.pp({"b": 1, "a": 2, "list": words}, width=30, indent=3)
pprint.pprint({"b": 1, "a": 2, "list": words}, width=30, indent=3, compact=True, sort_dicts=False)
print(pprint.pformat([1] * 5, width=5), pprint.pformat({3: 1, 1: 2}))
both([3, 1, 2])

"""`reprlib` writes only a part of a value, and `pprint` says what it is about."""
import pprint
import reprlib
from collections import deque
from dataclasses import dataclass
from enum import IntEnum
from reprlib import Repr, aRepr, recursive_repr
from typing import Any, NamedTuple


@dataclass
class Point:
    x: int
    y: int


class Pair(NamedTuple):
    left: list[int]
    right: int


class Color(IntEnum):
    RED = 1


class Node:
    def __init__(self, name: str) -> None:
        self.name = name
        self.others: list[Node] = []

    @recursive_repr()
    def __repr__(self) -> str:
        return f"Node({self.name!r}, {self.others!r})"


class Tight:
    def __init__(self) -> None:
        self.inside: Tight | None = None

    @recursive_repr("<again>")
    def __repr__(self) -> str:
        return f"Tight({self.inside!r})"


print(reprlib.repr(list(range(100))), reprlib.repr(set("abcdefghij")), reprlib.repr("x" * 100))
print(reprlib.repr({i: str(i) for i in range(10)}), reprlib.repr(10**100), reprlib.repr((1,)), reprlib.repr(()))
print(reprlib.repr(frozenset(range(20))), reprlib.repr(frozenset[int]()), reprlib.repr(set[int]()), reprlib.repr({}))
print(reprlib.repr(deque(range(9))), reprlib.repr(deque[int]()), aRepr.repr(None), aRepr.repr(True), aRepr.repr(1.5))
print(reprlib.repr([[[[[[[[1]]]]]]]]), reprlib.repr({1: {2: {3: {4: {5: {6: {7: 8}}}}}}}))
print(reprlib.repr(b"y" * 50), reprlib.repr(Point(1, 2)), reprlib.repr(Point(10**20, 10**20)), reprlib.repr("ä" * 50))
print(reprlib.repr("a\n" * 14), reprlib.repr("'" * 29 + '"'), reprlib.repr({3: 1, 1: 2, 2: 3, 9: 9, 0: 0}))
print(reprlib.repr([1, "a", None, 2.5]), reprlib.repr({"b": 1, "a": [1, 2, 3, 4, 5, 6, 7]}),
      reprlib.repr({1, 2.5, 0.5}))
print(reprlib.repr([Color.RED]), reprlib.repr(Pair([1, 2, 3, 4, 5, 6, 7, 8], 2)), reprlib.repr([Pair([1], 2)]))

short = Repr(maxlevel=2, maxtuple=2, maxlist=3, maxdict=1, maxset=1, maxstring=5, maxlong=4, maxother=10,
             fillvalue="--")
print(short.repr([1, [2, [3, [4]]], 12345678, 9, 10]), short.repr((1, 2, 3)), short.repr("abcdefgh"),
      short.repr(1e100 / 3))
print(short.repr({1: 1, 2: 2}), short.repr({5, 4}), short.repr1([[1]], 1), short.repr(deque([1, 2])))
short.maxstring = 2
short.maxlist = 0
print(short.repr("abcdefgh"), short.repr([1, 2]), short.maxlevel, short.fillvalue)
for indent in (2, 0, "--", "", None):
    spread = Repr(indent=indent, maxlist=2)
    print(spread.repr([1, [2, 3, 4], (5,), {6: {7}}]), spread.repr([]), spread.repr((1,)))
try:
    print(Repr(indent=-1).repr([1]))
except ValueError as error:
    print(error)

node = Node("a")
node.others.append(Node("b"))
node.others.append(node)
print(node, Node("c"))
tight = Tight()
tight.inside = tight
print(tight)

print(pprint.saferepr({"b": [1, 2], "a": (3,)}), pprint.saferepr("x" * 90), pprint.saferepr({3, 1}))
print(pprint.isreadable([1, "a", {2: 3}]), pprint.isrecursive([1]))

print(pprint.isreadable({1, 2}), pprint.isrecursive({1: 2}))

tree: list[Any] = [1, 2]
tree.append(tree)
print(pprint.isreadable(tree), pprint.isrecursive(tree), pprint.PrettyPrinter().isrecursive(tree))
print(pprint.pformat(tree) == f"[1, 2, <Recursion on list with id={id(tree)}>]")
print(pprint.pformat([tree, "a" * 40, "b" * 40]).replace(str(id(tree)), "ID"))
long: list[Any] = [10**9 + i for i in range(9)]
long.append(long)
print(pprint.pformat(long).replace(str(id(long)), "ID"))
pprint.pprint({"a": 1234567, "b": [-1234567, 999, 1000, -999, 10**30]}, underscore_numbers=True)
print(pprint.PrettyPrinter(underscore_numbers=True, width=20).pformat([123456, 1234567, True]))

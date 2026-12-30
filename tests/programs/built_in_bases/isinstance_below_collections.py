"""Asking for classes above those of the program."""

import sys
from collections import Counter, OrderedDict, defaultdict, deque
from typing import Any


class Cache(OrderedDict[str, int]):
    pass


class Deep(Cache):
    pass


class Ring(deque[int]):
    pass


class Words(Counter[str]):
    pass


class Groups(defaultdict[str, int]):
    pass


class Box[K, V](OrderedDict[K, V]):
    pass


def size(x: Any) -> int:
    if isinstance(x, dict):
        return len(x)
    if isinstance(x, deque):
        return len(x)
    return -1


def one(x: Cache | dict[str, int] | int) -> str:
    if isinstance(x, OrderedDict):
        return "ordered"
    if isinstance(x, dict):
        return "dict"
    return "int"


def two(x: OrderedDict[str, int] | None) -> str:
    match x:
        case OrderedDict():
            return "ordered"
        case _:
            return "none"


def three(x: object) -> str:
    match x:
        case {"a": 1}:
            return "a is 1"
        case dict():
            return "dict"
        case deque() | list():
            return "row"
    return "?"


n = len(sys.argv)
cache = Cache({"a": n})
deep = Deep({"a": n, "bc": 2})
plain = OrderedDict({"a": n})
ring = Ring([n, 2])
words = Words("aab")
groups = Groups(int)
groups["x"] += 1
box: Box[str, int] = Box({"k": n})
other: Box[int, str] = Box({1: "k"})
things: list[object] = [cache, deep, plain, ring, words, groups, box, {"a": 1}, [1], 3, "x", deque([1])]
print([isinstance(x, dict) for x in things])
print([isinstance(x, (deque, Cache)) for x in things])
print([isinstance(x, Counter) for x in things], [isinstance(x, defaultdict) for x in things])
print([three(x) for x in things])
print([size(x) for x in things])
print(one(cache), one({"a": 1}), one(3), one(deep), two(plain), two(None))
print(cache == plain, plain == cache, things[0] == things[2], things[2] == things[0])
print(things.index(plain), things.index(deque([n, 2])), deque([1]) in things)
print(isinstance(box, OrderedDict), isinstance(other, OrderedDict), isinstance(box, dict), isinstance(cache, Deep), not isinstance(cache, dict))

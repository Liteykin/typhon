"""Patterns of dictionaries for objects that are like one."""

import sys
from collections import Counter, OrderedDict, UserDict, defaultdict
from typing import Any


class Cache(OrderedDict[str, int]):
    pass


class Table(UserDict[str, int]):
    pass


class Plain(dict[str, int]):
    pass


class Other:
    pass


def kind(x: object) -> str:
    match x:
        case {"a": 1, "b": 2}:
            return "both"
        case {"a": 1}:
            return "a is 1"
        case {}:
            return "dictionary"
        case _:
            return "other"


def known(x: OrderedDict[str, int]) -> int:
    match x:
        case {"a": value}:
            return value
        case _:
            return -1


def some(x: Cache | dict[str, int] | None) -> int:
    match x:
        case {"a": value}:
            return value
        case {}:
            return 0
        case _:
            return -1


def anything(x: Any) -> str:
    match x:
        case {"a": value}:
            return f"a={value}"
        case dict():
            return "dict"
        case _:
            return "other"


def missing(x: defaultdict[str, int]) -> int:
    match x:
        case {"z": value}:
            return value
        case {"a": value}:
            return value * 10
    return -1


n = len(sys.argv)
values: list[object] = [
    OrderedDict({"a": n}), Cache({"a": n, "b": 2}), Table({"a": n}), Plain({"a": n}), {"a": n}, {"b": 1},
    defaultdict(int, {"a": n}), Counter("ab"), Other(), n, "a", None, [1], (1, 2),
]
print([kind(x) for x in values])
print([anything(x) for x in values])
print(known(OrderedDict({"a": 5})), known(Cache({"a": 6})), known(OrderedDict({"b": 5})))
print(some(Cache({"a": 7})), some({"a": 8}), some({}), some(None), some(Cache()))
d = defaultdict(int, {"a": n})
print(missing(d), d)

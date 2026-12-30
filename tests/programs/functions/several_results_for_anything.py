"""Functions with different results that all take an `Any`."""

from collections import OrderedDict
from typing import Any


class Cache(OrderedDict[str, int]):
    pass


def a(x: Any) -> int:
    if isinstance(x, dict):
        return len(x)
    return 0


def b(x: Any) -> str:
    if isinstance(x, dict):
        return ",".join(f"{k}={v}" for k, v in x.items())
    return "?"


def c(x: Any) -> list[Any]:
    if isinstance(x, dict):
        return [x.get("a"), "a" in x, x["a"], list(x), list(x.values())]
    return []


def d(x: Any) -> int:
    if isinstance(x, dict):
        return sum(len(key) for key in x)
    return 0


for f in (a, b, c, d):
    print(f({"a": 1, "b": 2}), f(3))

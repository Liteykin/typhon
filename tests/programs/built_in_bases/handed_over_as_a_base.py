"""An object of a class below `OrderedDict` where one of those is wanted."""

from collections import OrderedDict


class Cache(OrderedDict[str, int]):
    pass


def f(x: OrderedDict[str, int]) -> int:
    return len(x)


def g(x: Cache | OrderedDict[str, int]) -> int:
    return f(x)


def h(x: object) -> int:
    if isinstance(x, OrderedDict):
        return f(x)
    return 0


print(g(Cache({"a": 1})), h(Cache({"a": 1})), h(OrderedDict({"a": 1})))

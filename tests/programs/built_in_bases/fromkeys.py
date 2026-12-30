"""`fromkeys` of `OrderedDict` and of classes below `dict`."""

import collections
import sys
from collections import OrderedDict
from collections import OrderedDict as OD


class Cache(OrderedDict[str, int]):
    pass


class Deep(Cache):
    pass


class Own(dict[str, int]):
    pass


class Named(OrderedDict[str, int]):
    @classmethod
    def fromkeys(cls, keys: str) -> str:
        return "own " + keys


class Loud(OrderedDict[str, int]):
    def __setitem__(self, key: str, value: int) -> None:
        print("set", key)
        super().__setitem__(key, value)


n = len(sys.argv)
print(OrderedDict.fromkeys(["b", "a", "b"], n), list(OrderedDict.fromkeys("hello")), OD.fromkeys(range(n + 1)))
print(Cache.fromkeys(["a", "b"], n), type(Deep.fromkeys("xy", 0)).__name__, Own.fromkeys("ab", 1), type(Own.fromkeys("a", 1)).__name__)
print(Named.fromkeys("x"), Loud.fromkeys("ab", 1))
print(collections.OrderedDict.fromkeys("ab", 1))

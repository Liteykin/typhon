"""An `Any` that is an object of a class below a built-in one."""

import sys
from collections import Counter, OrderedDict, UserList, defaultdict, deque
from typing import Any


class Stack(list[int]):
    pass


class Cache(OrderedDict[str, int]):
    pass


class Own(dict[str, int]):
    pass


class Name(str):
    pass


n = len(sys.argv)


def show(x: Any) -> None:
    print(type(x).__name__, x, len(x), bool(x), x == x)
    for item in x:
        print("item", item)
    if isinstance(x, dict):
        print("dict", len(x))
    if isinstance(x, list):
        print("list", x[0])
    if isinstance(x, str):
        print("str")


show(Stack([n, 2]))
show(Cache({"a": n}))
show(Own({"a": n}))
show(Name("ab"))
show(OrderedDict({"a": n}))
show({"a": 1})
show([1])
a: Any = Cache({"a": n})
print(a["a"], "a" in a)
b: Any = Stack([n, 5])
print(b[1], 5 in b)
b[0] = 7
a["b"] = 8
del a["a"]
print(a, b)
c: Any = OrderedDict({"a": n})
print(c["a"], "a" in c, c)

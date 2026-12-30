"""What works for the classes of `collections`, and not yet for those below them."""

from collections import Counter, OrderedDict, defaultdict, deque
from typing import Any


class LRU(OrderedDict[str, int]):
    def __getitem__(self, key: str) -> int:
        self.move_to_end(key)
        return super().__getitem__(key)


class D(deque[int]):
    pass


class DD(defaultdict[str, int]):
    pass


def f(o: OrderedDict[str, int]) -> int:
    return len(o)


def g(q: deque[int]) -> int:
    q.append(1)
    return len(q)


def show(x: Any) -> str:
    return f"{isinstance(x, LRU)}"


a = LRU()
a["x"] = 1
print(isinstance(a, OrderedDict), isinstance(a, dict))
print(show(a))
b = a.copy()
c = a | a
d = D([1])
e = d + d
h = d.copy()
print(g(d), d, dict(a), f(a))
d2 = DD(int)
i = d2.copy()
j = d2 | d2

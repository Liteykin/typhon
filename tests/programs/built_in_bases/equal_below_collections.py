"""Which objects below the classes of `collections` are equal."""

import sys
from collections import Counter, OrderedDict, UserDict, UserList, defaultdict, deque


class Cache(OrderedDict[str, int]):
    pass


class Ring(deque[int]):
    pass


class Words(Counter[str]):
    pass


class Groups(defaultdict[str, int]):
    pass


class Own(dict[str, int]):
    pass


class Stack(list[int]):
    pass


n = len(sys.argv)


def fill(d: OrderedDict[str, int]) -> OrderedDict[str, int]:
    d["b"] = 2
    d["a"] = n
    return d


c1 = Cache({"a": n, "b": 2})
c2 = Cache()
c2["b"] = 2
c2["a"] = n
g = Groups(int)
g["a"] = n
g["b"] = 2
things: list[object] = [c1, c2, OrderedDict({"a": n, "b": 2}), fill(OrderedDict()), {"a": n, "b": 2}, {"b": 2, "a": n},
    Words({"a": n, "b": 2}), Counter({"a": n, "b": 2}), g, defaultdict(int, {"b": 2, "a": n}), Own({"a": n, "b": 2}),
    Ring([n, 2]), deque([n, 2]), [n, 2], Stack([n, 2]), (n, 2), n, "a", None]
for x in things:
    print("".join("=" if x == y else "." for y in things), type(x).__name__)
for x in things:
    print(things.index(x), things.count(x), end=" ")
print()
print([c1] == [c2], [c1] == [OrderedDict({"a": n, "b": 2})], (c1, 1) == (Cache({"a": n, "b": 2}), 1), c1 in things[1:], g in things[:3])

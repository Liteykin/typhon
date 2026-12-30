"""`copy` of objects below the classes of `collections`."""

import sys
from collections import Counter, OrderedDict, UserDict, UserList, defaultdict, deque
from collections.abc import Iterable


class Cache(OrderedDict[str, int]):
    def __init__(self, name: str = "new") -> None:
        super().__init__()
        self.name = name
        print("made", name)

    def __setitem__(self, key: str, value: int) -> None:
        print("set", key, value)
        super().__setitem__(key, value + 1)


class Deep(Cache):
    def __init__(self) -> None:
        super().__init__("deep")


class Named(OrderedDict[str, int]):
    label = "x"

    def copy(self) -> "Named":
        new = super().copy()
        new.label = self.label + "'"
        print(type(new).__name__)
        return new


class Below(Named):
    pass


class Box[K, V](OrderedDict[K, V]):
    def first(self) -> K:
        return next(iter(self))


class Ring(deque[int]):
    def __init__(self, items: Iterable[int], maxlen: int | None = None) -> None:
        super().__init__(items, maxlen)
        self.made = len(self)


class Table(UserDict[str, int]):
    def __init__(self, tag: str) -> None:
        super().__init__()
        self.tag = tag
        self.log: list[str] = []

    def __setitem__(self, key: str, value: int) -> None:
        self.log.append(key)
        super().__setitem__(key, value)


class Names(UserList[str]):
    def __init__(self, items: Iterable[str] = ()) -> None:
        super().__init__(items)
        self.extra = "e"


class Groups(defaultdict[str, list[int]]):
    def total(self) -> int:
        return sum(len(v) for v in self.values())


class Words(Counter[str]):
    def most(self) -> str:
        return self.most_common(1)[0][0]


n = len(sys.argv)
cache = Cache("one")
cache["a"] = n
other = cache.copy()
print(other, other.name, cache, type(other).__name__)
both: list[Cache] = [cache, Deep()]
both[1]["d"] = 5
for one in both:
    twin = one.copy()
    print(type(twin).__name__, twin, twin.name, twin == one)
named = Named({"a": n})
named.label = "y"
print(named.copy().label, named.copy().copy().label, Below({"b": 1}).copy())
box: Box[str, int] = Box({"k": n})
box2: Box[int, str] = Box({n: "k"})
print(box.copy().first(), box2.copy().first() + 1, box.copy())
ring = Ring([1, 2, 3], 2)
print(ring, ring.copy(), ring.copy().made, ring.made, ring.copy().maxlen, Ring([1]).copy().maxlen)
table = Table("t")
table["a"] = 1
table["b"] = 2
copied = table.copy()
copied["c"] = 3
print(copied, table, copied.tag, copied.log, table.log, copied.log is table.log)
names = Names(["a"])
more = names.copy()
more.append("b")
print(more, names, more.extra)
groups = Groups(list)
groups["a"].append(1)
same = groups.copy()
same["a"].append(2)
same["b"].append(2)
print(same.total(), groups.total(), groups, same)
words = Words("hello")
w = words.copy()
w["x"] += 5
print(w.most(), words.most(), w, words)
print({"a": 1}.copy(), OrderedDict({"a": 1}).copy(), Counter("ab").copy(), UserDict({"a": 1}).copy(), deque([1], 3).copy())

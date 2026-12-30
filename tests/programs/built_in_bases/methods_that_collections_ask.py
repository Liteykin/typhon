"""Which methods the ones of `collections` ask in a class below them."""
import sys
from collections import Counter, OrderedDict, defaultdict, deque


class Loud(OrderedDict[str, int]):
    def __setitem__(self, key: str, value: int) -> None:
        print("set", key, value)
        super().__setitem__(key, value * 10)

    def __delitem__(self, key: str) -> None:
        print("del", key)
        super().__delitem__(key)

    def __contains__(self, key: str) -> bool:
        print("in", key)
        return super().__contains__(key)

    def __missing__(self, key: str) -> int:
        return -1


class Tally(Counter[str]):
    def __setitem__(self, key: str, value: int) -> None:
        print("tally", key, value)
        super().__setitem__(key.upper(), value)

    def __missing__(self, key: str) -> int:
        return 100


class Made(defaultdict[str, list[int]]):
    def __setitem__(self, key: str, value: list[int]) -> None:
        print("made", key)
        super().__setitem__(key, value)


class Bounded(deque[str]):
    def append(self, item: str) -> None:
        print("append", item)
        super().append(item)

    def __len__(self) -> int:
        return super().__len__() + 100


n = len(sys.argv)
a = Loud({"x": n, "y": 2})
print(a)
a.update([("z", 3)])
a.update(q=4)
print(a.setdefault("x", 5), a.setdefault("w", 6), a["zz"], a.pop("x"), a.popitem(), a.popitem(last=False))
del a["z"]
a.clear()
a["k"] = 1
a["k"] += 1
print(a, len(a))
b = Loud(m=1)
b.move_to_end("m")
print(b, b == a, list(reversed(b)))
t = Tally("ab")
t.update("b")
t.update({"c": 2})
print(t, t["nope"])
t["a"] += 1
t.subtract("a")
print(t, t.get("a"), t.get("nope"))
m = Made(list)
m["a"].append(n)
m["a"].append(2)
m.update({"b": [5]})
print(m, m.setdefault("c", []), m)
d = Bounded(["a"])
d.append("b")
d.extend(["c"])
d.appendleft("z")
d += ["e"]
print(d, len(d), list(d))

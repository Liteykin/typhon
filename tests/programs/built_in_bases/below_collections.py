"""An LRU cache and other classes below those of `collections`."""
import sys
from collections import Counter, OrderedDict, defaultdict, deque


class LRU(OrderedDict[str, int]):
    def __init__(self, capacity: int) -> None:
        super().__init__()
        self.capacity = capacity

    def __getitem__(self, key: str) -> int:
        value = super().__getitem__(key)
        self.move_to_end(key)
        return value

    def __setitem__(self, key: str, value: int) -> None:
        if key in self:
            self.move_to_end(key)
        super().__setitem__(key, value)
        if len(self) > self.capacity:
            self.popitem(last=False)


class Keyed(defaultdict[str, int]):
    def __missing__(self, key: str) -> int:
        self[key] = len(key)
        return self[key]


class Lists(defaultdict[str, list[int]]):
    def total(self) -> int:
        return sum(len(v) for v in self.values())


class Words(Counter[str]):
    def top(self) -> str:
        return self.most_common(1)[0][0]


class Recent(deque[int]):
    def average(self) -> float:
        return sum(self) / len(self)


n = len(sys.argv)
cache = LRU(2 * n)
cache["a"] = 1
cache["b"] = 2
print(cache["a"], cache)
cache["c"] = 3
print(cache, list(cache), "b" in cache, len(cache), list(cache.items()), list(cache.keys()), list(cache.values()))
cache.update({"d": 4, "e": 5})
print(cache, cache.get("d"), cache.get("zz"), cache.setdefault("e", 9), cache.setdefault("f", 6), cache)
try:
    print(cache["nope"])
except KeyError as e:
    print("missing", e)
k = Keyed()
print(k["hello"], k, k["hello"], len(k), "x" in k)
ls = Lists(list)
ls["a"].append(1)
ls["a"].append(2)
ls["b"].append(3)
print(ls, ls.total(), sorted(ls), ls["c"], dict(ls) == {"a": [1, 2], "b": [3], "c": []})
w = Words("a b a c a b".split())
print(w, w.top(), w["a"], w["zz"], w.most_common(2), w + Counter(["a"]), type(w + w).__name__, sorted(w.elements()), w.total())
w.update(["c", "c", "c"])
w.update({"a": 5})
w["q"] += 2
print(w, w.top())
r = Recent(maxlen=3)
for i in range(5):
    r.append(i * n)
print(r, r.average(), r.maxlen, r[0], r[-1], list(r), len(r), r == deque([2, 3, 4], 3))
r += [10]
r.rotate(1)
print(r, r.popleft(), r.pop(), r, 10 in r, bool(r))

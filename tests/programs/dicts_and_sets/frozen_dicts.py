"""`frozendict`: a dictionary that never changes, so it can be a key."""

import sys
from collections import Counter, OrderedDict
from collections.abc import Mapping

n = len(sys.argv)
plain = {"b": 2, "a": n}
f = frozendict(plain)
g = frozendict(a=n, b=2)
print(f, repr(g), str(frozendict(zip("xy", [1.5, 2.5]))), len(f), bool(f), bool(frozendict({1: 2})))
empty: frozendict[str, int] = frozendict()
print(empty, hash(f) == hash(g), f == g, f == plain, plain == f, f != g)
print(hash(frozendict({3: 4, 1: 2})), hash(frozendict({1: 2.5})), hash(empty))
print(f["a"], f.get("z"), f.get("z", 7), "a" in f, "z" not in f)
for key in f:
    print(key)
for key, value in f.items():
    print(key, value)
print(f.items(), f.keys(), f.values())
print(sorted(f), list(f.values()), list(reversed(f)), dict(f), max(f.values()), sorted(f.items()))
print(f | {"c": 3}, f | g, {"c": 3} | f, f.copy() is f, frozendict(f) is f)
seen = {f: "yes", empty: "no"}
print(seen[g], g in {f}, {f, g})
print(frozendict.fromkeys("ab", 1), frozendict.fromkeys([1, 2], [0]))
f |= {"z": n}
print({**Counter("aab"), "z": 5}, {**OrderedDict(x=1)})
print(f, {**f, "q": 1}, frozendict(plain, y=3), frozendict([("k", [1])], j=[2]))


def total(numbers: Mapping[str, int]) -> int:
    return sum(numbers.values())


print(total(f), total(plain))


class Settings:
    def __init__(self, values: frozendict[str, str]) -> None:
        self.values = values


print(Settings(frozendict(a="b")).values["a"])
try:
    f["nothing"]
except KeyError as error:
    print("no", error)
rows = [frozendict(a=[1]), frozendict(a=[2, 3])]
print(rows, rows[1]["a"], {"x": 1} == frozendict(x=1))
print({"tea", "a"} & f.keys(), sorted({"tea", "x"} - f.keys()))


def count(what: frozendict[str, int] | None = None) -> int:
    return 0 if what is None else len(what)


print(count(), count(f), isinstance(f, frozendict), type(f).__name__)

"""`ChainMap`: several dictionaries that are read as one."""
from collections import ChainMap

base = {"a": 1, "b": 2}
over = {"b": 3, "c": 4}
c = ChainMap(over, base)
print(c, c["a"], c["b"], len(c), list(c), "a" in c, c.get("z"), c.get("z", 5), c.get("a", 7), bool(c))
print(list(c.items()), list(c.keys()), list(c.values()), dict(c))
d = c.new_child({"q": 9})
d["b"] = 10
print(d, d.parents, c.maps, d.new_child(), d == dict(d), c == ChainMap(base, over), sorted(c))
for f in (lambda: d.pop("a"), lambda: c["nope"], lambda: ChainMap[str, int]().popitem()):
    try:
        f()
    except KeyError as error:
        print(type(error).__name__, error)
print(d.pop("q"), d.pop("zz", 3), d.popitem(), d)
c |= {"w": 1}
print(c, c | {"a": 100}, {"t": 0} | c, c.setdefault("a", 5), c.setdefault("n", 5), over)
c.update({"b": 0})
c.update(x=1) if False else None
print(c.copy(), ChainMap.fromkeys("ab", 0), ChainMap[int, int](), list(c))
del c["b"]
print(c["b"])
try:
    del c["b"]
except KeyError as error:
    print(error)

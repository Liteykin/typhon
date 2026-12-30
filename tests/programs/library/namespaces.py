"""`types.SimpleNamespace`: its attributes, copies, and classes below it."""

import copy
import types
from types import SimpleNamespace
class Options(SimpleNamespace):
    kind = "own"
    def doubled(self) -> int:
        return self.size * 2
o = Options(size=4, name="n")
print(o, o.kind, o.doubled(), o.name, vars(o))
o.size = 5
print(o.doubled(), o == Options(size=5, name="n"), o == SimpleNamespace(size=5, name="n"))
n = SimpleNamespace(a=1, b=[2])
print(vars(n), n.__dict__, sorted(vars(n)), dir(n)[-2:], dir(o)[-4:])
vars(n)["z"] = 5
print(n.z, n)
n.__dict__.update({"q": 1})
print(n.q, "a" in vars(n), hasattr(n, "__dict__"), n.__dict__["a"], n.__dict__.get("b"))
m = copy.copy(n)
m.a = 7
m.b.append(3)
print(n, m, copy.deepcopy(n))
print(copy.replace(n, a=9, new=1), n.a)
f = SimpleNamespace(run=lambda x: x + 1, wait=lambda: 0, inner=SimpleNamespace(deep=1))
print(f.run(2), f.wait(), f.inner.deep)
inner = f.inner
assert inner is not None
inner.deep = 2
print(f.inner)
def make(**kwargs: object) -> types.SimpleNamespace:
    return types.SimpleNamespace(**kwargs)
print(make(x=1, y=None))
print(type(n).__name__, isinstance(n, SimpleNamespace), n != m, bool(SimpleNamespace()))
items: list[SimpleNamespace] = [SimpleNamespace(k=i) for i in range(3)]
print([i.k for i in items], sum(i.k for i in items), max(items, key=lambda i: i.k))
n.n = n
print(n)
for key, value in vars(m).items():
    print(key, value)
first = SimpleNamespace(a=1, b="x")
print(first, first.a + 1, first.b.upper())
first.c = [1, 2]
print(first.c[0], first.a, first)
def total(n: types.SimpleNamespace) -> int:
    return n.a * 2 + len(n.c)
print(total(first), first == SimpleNamespace(a=6, b="x", c=[1, 2]), first == SimpleNamespace())
del first.b
print(hasattr(first, "b"), getattr(first, "b", None), getattr(first, "a"))
try:
    print(first.b)
except AttributeError as e:
    print(e)
try:
    del first.zz
except AttributeError as e:
    print(e)
setattr(first, "x y", 3)
for name in ("x y", "a"):
    print(getattr(first, name))
print(first, SimpleNamespace({"a": 1}, b=3), SimpleNamespace([("a", 1)], a=5))

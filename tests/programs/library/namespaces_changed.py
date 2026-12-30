"""Changes of a `SimpleNamespace` in place, and one with its own `__init__`."""

import sys
from types import SimpleNamespace
n = SimpleNamespace(a=1, b=[2], c="x", d=2.5)
b = n.b
n.a += 5
n.b += [3]
n.c += "y"
n.d *= 2
print(n, b is n.b, b)
def counter() -> SimpleNamespace:
    state = SimpleNamespace(count=0)
    def step() -> int:
        state.count += 1
        return state.count
    step()
    step()
    return state
print(counter())
try:
    n.zz += 1
except AttributeError as e:
    print(e)
try:
    n.a += "s"
except TypeError as e:
    print(e)
class S(SimpleNamespace):
    limit = 5
    def up(self) -> None:
        self.level += 1
s = S(level=len(sys.argv))
s.up()
s.level -= 5
print(s, s.limit)
s.level **= 2
s.level //= 3
print(s)
m = SimpleNamespace(inner=SimpleNamespace(k=1))
i = m.inner
assert i is not None
i.k += 1
print(m)


class Own(SimpleNamespace):
    def __init__(self, a: int) -> None:
        super().__init__(a=a, b=2)
        self.c = a * 2
    def total(self) -> int:
        return self.a + self.b + self.c
o = Own(len(sys.argv) + 2)
print(o, o.a, o.total())
del o.b
try:
    print(o.b)
except AttributeError as e:
    print(e)
try:
    del o.b
except AttributeError as e:
    print(e)
try:
    print(o.total())
except AttributeError as e:
    print(e)
print(getattr(o, "a"), getattr(o, "zz", 5), hasattr(o, "c"), hasattr(o, "b"))
setattr(o, "k", "v")
print(o.k, o)
import json
print(json.dumps(vars(o)), json.dumps(o.__dict__))
print(SimpleNamespace({"a": 1, "b": 2}), SimpleNamespace([("a", 1)], b=3), SimpleNamespace({}) == SimpleNamespace())
print(SimpleNamespace(a=1) == SimpleNamespace(a=1.0))

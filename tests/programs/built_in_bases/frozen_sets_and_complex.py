"""Classes below `frozenset` and `complex`."""

import copy
import sys
from typing import Any


class Tags(frozenset[str]):
    def text(self) -> str:
        return ",".join(sorted(self))

    def has_all(self, *names: str) -> bool:
        return all(name in self for name in names)


class Loud(frozenset[int]):
    def __contains__(self, item: object) -> bool:
        print("asked", item)
        return isinstance(item, int) and super().__contains__(item)

    def __repr__(self) -> str:
        return f"Loud{sorted(self)}"


class Wave(complex):
    def size(self) -> float:
        return abs(self)

    @property
    def angle(self) -> str:
        return f"{self.imag:.1f}/{self.real:.1f}"


class Signal(complex):
    def __add__(self, other: complex | int) -> "Signal":
        return Signal(super().__add__(other))

    def __str__(self) -> str:
        return f"<{self.real} {self.imag}>"


n = len(sys.argv)
t = Tags(["b", "a", "b"])
print(Tags(["x"]), repr(Tags()), t.text(), len(t), "a" in t, t.has_all("a", "b"), type(t).__name__, bool(t))
print(t == {"a", "b"}, {"a", "b"} == t, t == frozenset("ab"), t == Tags("ab"), hash(t) == hash(frozenset("ab")), {t: 1}[Tags("ba")])
print(sorted(t | {"c"}), sorted(t & {"a"}), sorted(t - {"a"}), sorted(t ^ {"a", "z"}), type(t | t).__name__, sorted({"c"} | t))
print(t <= {"a", "b", "c"}, t < Tags("ab"), t.issubset("abc"), t.isdisjoint("xyz"), sorted(t.union("q")), sorted(t.copy()))
print(isinstance(t, frozenset), isinstance(t, Tags), sorted(set(t)), sorted(list(t)), min(t), [x.upper() for x in sorted(t)])
q = Loud([3, n])
print(q, 3 in q, 4 in q, len(q), sum(q))
any: Any = t
print(len(any), type(any).__name__)
w = Wave(3, 4)
print(w, repr(w), w.size(), w.angle, w.real, w.imag, w + n, 1 + w, w * 2j, w - w, -w, w / 2, w ** 2, abs(w), type(w).__name__)
print(w == 3 + 4j, 3 + 4j == w, hash(w) == hash(3 + 4j), {w: 1}[w], bool(w), bool(Wave()), Wave(1.5), Wave(2j), Wave(real=1, imag=n), w.conjugate())
print(isinstance(w, complex), isinstance(w, Wave), complex(w), f"{w}", f"{w:.1f}", [w], w != Wave(3, 4))
s = Signal(1, 2)
print(s, repr(s), s + 1, s + 1j, repr(s + 1), type(s + s).__name__, s + s, str(s), f"{s}")


def double(z: complex) -> complex:
    return z * 2


print(double(w), sum([w, w], 0j))

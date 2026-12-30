"""Classes below `str` with an `__eq__` of their own, in lists and next to other types."""

import sys
from typing import NamedTuple


class Fold(str):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, str) and self.lower() == other.lower()

    def __hash__(self) -> int:
        return hash(self.lower())


class P(NamedTuple):
    x: int
    y: int


n = len(sys.argv)
a = [Fold("Ab"), Fold("cd")]
print(Fold("AB") in a, a.index(Fold("CD")), Fold("x") in a, a == [Fold("aB"), Fold("CD")], Fold("A") == "a", "a" == Fold("A"))
d: dict[Fold, int] = {Fold("Key"): 1}
d[Fold("KEY")] = 2
print(d, Fold("key") in d, len({Fold("a"), Fold("A")}))
ps = [P(1, 2), P(3, 4)]
print(P(1, 2) in ps, P(1, 2) == P(1, 3), ps.index(P(3, 4)), P(1, 2) == (1, 2), ps == [P(1, 0), P(3, 0)])


class Sub(Fold):
    pass


m: list[Fold] = [Sub("Q"), Fold("r")]
print(Fold("q") in m, Sub("R") in m, m.index(Sub("r")), Sub("a") == Fold("A"))


class Loose(str):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, int) or isinstance(other, str) and len(other) == len(self)

    def __hash__(self) -> int:
        return 1


n = len(sys.argv)
xs: list[Loose | int] = [Loose("a"), 5]
x = xs[n - 1]
y = xs[n]
print(x == y, y == x, x == 7, 7 == x)
t: tuple[Loose | int, int] = (x, 1)
u: tuple[Loose | int, int] = (y, 1)
print(t == u, u == t)

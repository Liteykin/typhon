"""Members of enums that are numbers, in sums, slices and as places in a list."""

import sys
from enum import Enum, IntEnum, IntFlag, StrEnum


class Size(IntEnum):
    S = 1
    M = 2
    L = 3


class Real(float, Enum):
    A = 1.5
    B = 2.25


class P(IntFlag):
    R = 4
    W = 2


class Kind(StrEnum):
    A = "a"
    B = "b"


n = len(sys.argv)
ms = [Size.S, Size.L, Size(n + 1)]
xs = [10, 20, 30, 40, 50]
print(sum(ms), sum(ms, 1), sum(Size), sum(m for m in ms), sum([m.value for m in Size]), sum([m for m in Size if m > 1], 10))
print(sum([Size.S]) + 1, sum({Size.S: 1}), sum((Size.S, Size.M)), sum({Size.S, Size.M}))
print(sum(Real), sum([Real.A, Real.B], 1.0), sum([P.R, P.W]), sum(P))
print(xs[Size.S:], xs[:Size.L], xs[Size.S:Size.L], xs[Size.L:Size.S:-1], "hello"[Size.S:Size.L], xs[::Size(n + 1)], (1, 2, 3)[Size.S:], b"abc"[: Size.M])
xs[Size.S] = 3
print(xs)
xs[Size.S:Size.L] = [7]
print(xs)
del xs[Size.S : Size.M]
print(xs, xs[P.W :], xs[slice(Size.S, None)])
xs.insert(Size.S, 5)
print(xs, xs.pop(Size.S), xs.index(40, Size.S))
print("".join([Kind.A, Kind.B]), "".join(Kind))


class Num(int):
    pass


class Txt(str):
    pass


print(sum([Num(3), Num(n)]), "-".join([Txt("a"), Txt("b")]), xs[Num(1):])

"""`_missing_` of a flag gets each value that Python has not seen before."""

import sys
from enum import CONFORM, Flag, IntFlag, auto


class Perm(Flag):
    R = auto()
    W = auto()
    X = auto()
    RW = R | W

    @classmethod
    def _missing_(cls, value: object) -> "Perm":
        print("missing", value)
        if isinstance(value, str):
            result = cls(0)
            for name in value.split("|"):
                result |= cls[name.strip().upper()]
            return result
        return super()._missing_(value)


print(Perm("r | x"), Perm("r|w"), Perm(3), Perm(1), Perm(1.0), Perm(True))
print(Perm.R | Perm.X, Perm.R | Perm.X, Perm(5), ~Perm.R, ~Perm.R, ~Perm.RW, Perm(-1), Perm(-1), Perm(-2))
print(Perm.R & Perm.W, Perm.X ^ Perm.R, list(Perm(7)), Perm.R in Perm(5))
values: list[object] = [8, "q", None, 2.5, -9, 100]
for value in values:
    try:
        print(Perm(value))
    except (ValueError, KeyError) as error:
        print(type(error).__name__, error)


class M(IntFlag):
    A = 1
    B = 2

    @classmethod
    def _missing_(cls, value: int) -> "M":
        print("missing", value)
        return cls.A


print(M(1), M(3), M.A | M.B, M.A | 2, ~M.A, ~M.A, ~M.B, ~M.A, M.A | 8, M(-3))


class N(IntFlag):
    A = 1
    B = 2

    @classmethod
    def _missing_(cls, value: object) -> N:
        print("missing", value)
        return super()._missing_(value)


n = len(sys.argv)
print(N(1), N(3), N.A | N.B, N.A | 8, ~N.A, ~N.A, N(n * 8 + 1), N(-3), N(-3), N(-100), N(-100), N.A | n * 64, N(1 << 70))


class C(Flag, boundary=CONFORM):
    A = 1
    B = 4

    @classmethod
    def _missing_(cls, value: object) -> C:
        print("missing", value)
        return super()._missing_(value)


print(C(7), C(7), C(5), C(-1), C(-1), C(-3), C(-3), C(-100), C(-100), ~C.A)


class D(Flag):
    A = 1
    B = 2

    @classmethod
    def _missing_(cls, value: object) -> "D | None":
        return None


for f in (lambda: D(1), lambda: D(3), lambda: D.A | D.B, lambda: D.A & D.B):
    try:
        print(f())
    except ValueError as error:
        print(error)


class E(Flag):
    A = n
    B = n * 2

    @classmethod
    def _missing_(cls, value: object) -> "E":
        return super()._missing_(4 if value == "four" else 3 if value == "all" else value)


print(E("all"), E.A | E.B, E(3), ~E.A)
try:
    print(E("four"))
except ValueError as error:
    print(error)

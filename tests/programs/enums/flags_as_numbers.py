"""An `IntFlag` is a number too. Only `|`, `&`, `^` and `~` make another flag of it."""

import sys
from enum import CONFORM, KEEP, STRICT, Flag, IntEnum, IntFlag, auto


class Perm(IntFlag):
    R = 4
    W = 2
    X = 1


class Other(IntFlag):
    A = 1
    B = 2


class Color(IntEnum):
    RED = 1


class Far(IntFlag):
    A = auto()
    HIGH = 1 << 20
    LAST = 1 << 62
    BOTH = A | HIGH


one = len(sys.argv)
print(repr(Perm.R | one), repr(one | Perm.R), repr((one > 0) | Perm.R), repr(Perm.R | Perm.W), repr(~Perm.R))
print(repr(Perm.R | Other.A), repr(Other.A | Perm.R), repr(Color.RED | Perm.R), repr(Perm.R | Color.RED))
print(repr(Perm.R | 8), repr(Perm.R | 16 | 8), repr(~(Perm.R | 8)), repr(Perm.R ^ 5), repr(-one & Perm.R))
for value in (-1, -8, -9, 8, 0, 3, -100, 12, 7):
    flag = Perm(value * one)
    print(repr(flag), repr(~flag), flag, flag.name, len(flag), [repr(part) for part in flag])
print(Perm.R + 1, Perm.R << 1, Perm.R | Perm.W, f"{Perm.R | Perm.W:>5}|{Perm.R}|{Perm.R:03b}", -Perm.R)
print(Perm.R < Perm.W, Perm.R == 4, Perm.R == 5, Perm.R / 3, Perm.R // 3, 10 - Perm.R, max(Perm.R, Perm.W))

flag = Perm.R
flag |= Perm.W
flag |= one
print(repr(flag), hex(flag), bin(flag), int(flag), flag.value + 1, Perm.W in flag, isinstance(flag, int))
flag &= ~Perm.R
flag ^= Perm.X
print(repr(flag), "yes" if flag & Perm.X else "no", "yes" if flag & 2 else "no", ["a", "b", "c"][flag])
number = 3
number += Perm.R
print(number, list(Perm), list(Far), repr(Far.BOTH), repr(Far.LAST | Far.A), repr(~Far.LAST), repr(Far(-1)))
print(repr(Far.LAST | Far.LAST << 1), repr(Far(1 << 70)), Far(1 << 70) | Far.A, repr(Far(-(1 << 70))))


class Keeps(Flag, boundary=KEEP):
    A = 1
    B = 6


class Conforms(Flag, boundary=CONFORM):
    A = 1
    B = 6
    C = 16


class Strict(IntFlag, boundary=STRICT):
    A = 1
    B = 2


class Joined(Flag):
    """The bits of `B` are nothing on their own."""

    A = 1
    B = 6


def joined(value: int) -> str:
    try:
        return repr(Joined(value))
    except ValueError as problem:
        return str(problem)


for value in (8, 9, 3, 7, 6, 2, 0, -1, -2, -7, -8, -9, -100):
    keeps, conforms = Keeps(value * one), Conforms(value * one)
    print(value, repr(keeps), ~keeps, repr(conforms), ~conforms)
    if value in (0, 2, 3, 5, 6, 7, 1):
        print(joined(value))
print(repr(Joined.A | Joined.B), ~Joined.A, ~Joined.B, list(Joined), Joined(2).name, Joined(2), list(Joined.A))
for number in (2, 4, 6):
    try:
        print(repr(Strict.A | number * one))
    except ValueError as problem:
        print(problem)
print(repr(Strict.A & 6 * one), repr(~Strict.A))

"""Real numbers and members in the same list or dictionary."""

import sys
from enum import Enum


class F(float, Enum):
    X = 0.5
    Y = 1.5
    Z = float("inf")
    W = 1e22 / 3


def f(a: list[F | float], x: float) -> bool:
    return x in a


print(f([F.X, F.Y, 2.5], 1.5), f([F.X], 7.0), f([F.W], 1e22 / 3), f([F.Z], float("inf")))
d: dict[F | float, int] = {F.X: 1}
d[0.5] = 2
d[1.5] = 3
d[F.Y] = 4
d[1e22 / 3] = 7
d[F.W] += 1
print(d, F.X == 0.5, 0.5 == F.X, F.X != 0.5)
a: list[F | float] = [F.X, 2.5]
b: list[F | float] = [0.5, F.Y] if len(sys.argv) < 9 else []
print(a == b, a == [0.5, 2.5], hash((F.X, 1)) == hash((0.5, 1)), hash(tuple(F)) == hash((0.5, 1.5, float("inf"), 1e22 / 3)))
print(f"{f([F.X], 0.5)} {a == b} {d[0.5]} {str(a)}")

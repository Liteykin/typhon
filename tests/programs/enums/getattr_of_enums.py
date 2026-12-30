"""`getattr` finds a member by a name that is only known while running."""

import sys
from enum import Enum


class D(Enum):
    red = 5
    blue = 6


n = "red" if len(sys.argv) == 1 else "x"
a = getattr(D, n + "z", None)
print(a)
b = a or D.red
print(b.value)
c = getattr(D, n, None) or D.blue
print(c, c.value)


def f(name: str) -> D:
    return getattr(D, name.lower(), None) or D.blue


print(f("RED"), f("x").value)

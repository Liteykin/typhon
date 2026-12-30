"""A value with a bit that no member has can't be a `Flag`."""

import sys
from enum import Flag, auto


class Perm(Flag):
    R = auto()
    W = auto()
    X = 16


def read(value: int) -> Perm:
    return Perm(value)


print(read(17), read(-1 - 12 - 0 * len(sys.argv)) if len(sys.argv) > 3 else read(3))
print(read(8 * len(sys.argv)))

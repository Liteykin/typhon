"""The same inside of a tuple, for a set."""

import sys


class C:
    pass


class D(C):
    __hash__ = None


def put(d: set[tuple[C, int]], x: C) -> None:
    print((x, 1) in d)


put(set(), D() if len(sys.argv) < 5 else C())

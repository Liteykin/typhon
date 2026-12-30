"""A key without a hash, which nobody catches."""

import sys


class C:
    pass


class D(C):
    __hash__ = None


def put(d: dict[C, int], x: C) -> None:
    d[x] = 1


def main() -> None:
    d: dict[C, int] = {}
    put(d, C())
    print(len(d))
    put(d, D() if len(sys.argv) < 5 else C())


main()

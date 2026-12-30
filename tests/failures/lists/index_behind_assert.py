"""An `assert` stops a loop before its index leaves the list."""

import sys


def fill(xs: list[int], count: int) -> None:
    for i in range(count):
        assert i < len(xs), "no room"
        xs[i] = i


fill([0] * (9 + len(sys.argv)), 2_000_000_000)

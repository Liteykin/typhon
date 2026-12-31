"""Limits that functions raise and put back, also in those that only the library or an operation calls."""

import sys
from collections.abc import Iterator
from contextlib import contextmanager
from functools import cache

HIGH = 10**5


def steps(count: int) -> int:
    return 0 if count == 0 else 1 + steps(count - 1)


def solve(count: int) -> int:
    before = sys.getrecursionlimit()
    sys.setrecursionlimit(HIGH)
    try:
        return steps(count)
    finally:
        sys.setrecursionlimit(before)


class Tree:
    def __init__(self, size: int) -> None:
        self.size = size

    def __len__(self) -> int:
        return solve(self.size)


@contextmanager
def deeper(limit: int) -> Iterator[int]:
    before = sys.getrecursionlimit()
    sys.setrecursionlimit(limit)
    yield before
    sys.setrecursionlimit(before)


@cache
def lowered(limit: int) -> int:
    sys.setrecursionlimit(limit)
    return sys.getrecursionlimit()


print(sum(solve(count) for count in [10, 1500]), max([10, 1500], key=lambda count: solve(count)))
print(len(Tree(1500)), sorted([Tree(3), Tree(2)], key=len)[0].size)
with deeper(3000) as before:
    print(before, sys.getrecursionlimit(), steps(1500))
print(lowered(5000), lowered(2000), sys.getrecursionlimit())

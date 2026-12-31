"""Limits that are never lower than the last one."""

import sys


def steps(count: int) -> int:
    return 0 if count == 0 else 1 + steps(count - 1)


def raised(least: int) -> int:
    sys.setrecursionlimit(max(sys.getrecursionlimit(), least))
    sys.setrecursionlimit(max(12, sys.getrecursionlimit()))
    return sys.getrecursionlimit()


print(raised(5000), raised(2000), steps(1500))

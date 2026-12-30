"""A function is the same object everywhere, also in code that was compiled on its own."""

import sys
from collections.abc import Callable


def work(n: int) -> int:
    return n + 1


def other(n: int) -> int:
    return n - 1


def get(n: int) -> Callable[[int], int]:
    if n > 5:
        return get(n - 2) if n % 3 else get(n - 1)
    return work if n == len(sys.argv) + 3 else other


def either(n: int) -> Callable[[int], int] | int | None:
    if n > 5:
        return either(n - 2) if n % 3 else either(n - 1)
    return work if n == len(sys.argv) + 3 else n


print(get(4) is work, get(4) == work, get(1) is other, get(3) is get(2), get(4) in [other, work])
print([work, other].index(get(1)), [work, other].count(get(4)))
print(either(4) is work, either(4) == work, either(4) == either(4), either(3) is work)

"""A `lambda` sees the value that its own statement sets, if it is called after that."""

import sys
from collections.abc import Callable


def itself(p: Callable[[int], int], n: int) -> int:
    p = lambda a: a if a <= 0 else p(a - 1)
    return p(n)


def in_condition(p: Callable[[int], int], n: int) -> int:
    if n > 0:
        p = lambda a: a if a <= 0 else p(a - 1)
    return p(n)


def in_list(n: int) -> list[int]:
    x = n
    calls = [lambda: x, lambda: x + 1]
    x = len([call() for call in calls]) + 5
    return [call() for call in calls]


def keep(call: Callable[[], int], kept: list[Callable[[], int]]) -> int:
    kept.append(call)
    return call() * 10


def given_away(n: int) -> list[int]:
    kept: list[Callable[[], int]] = []
    x = n
    x = keep(lambda: x, kept)
    x += keep(lambda: x + 1, kept)
    return [x] + [call() for call in kept]


def at_once(points: list[int], here: int) -> int:
    for _ in range(4):
        here = min(points, key=lambda p: (p == here, abs(p - here)))
    return here


def in_condition_of_loop(n: int) -> int:
    f: Callable[[], int] = lambda: n
    while (n := f() - 1) > 3:
        f = lambda: n
    return f() + n


one = len(sys.argv)
print(itself(lambda a: a + 1000, one + 3), in_condition(lambda a: a + 1000, one + 3))
print(in_condition(lambda a: a + 1000, one - 3), in_list(one), given_away(one))
print(at_once([5, 9, 14, 2], one), in_condition_of_loop(one + 9))

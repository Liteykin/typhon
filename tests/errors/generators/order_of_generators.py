"""Functions that are called in another order than Python would, where that can be seen."""

from functools import reduce
from heapq import nlargest, nsmallest


def doubled(a: int) -> int:
    print("doubled", a)
    return a * 2


def half(a: int) -> int:
    return 10 // a


def some(count: int, texts: list[str]) -> None:
    print(reduce(lambda a, b: a + doubled(b), map(doubled, [1, 2])))
    print(reduce(lambda a, b: a // b, (int(text) for text in texts), 100))
    print(nsmallest(2, map(half, [1, 2, 3]), key=lambda x: 10 % x))
    print(nlargest(count, map(doubled, [1, 2])))
    # Nobody notices the order of these.
    print(reduce(lambda a, b: a + b, map(doubled, [1, 2])), nlargest(1, map(doubled, [1, 2])))
    print(reduce(lambda a, b: a + doubled(b), (x * 2 for x in [1, 2])), nsmallest(count, (x + 1 for x in [1, 2])))
    print(reduce(lambda a, b: a + doubled(b), list(map(doubled, [1, 2]))))


some(1, ["1"])

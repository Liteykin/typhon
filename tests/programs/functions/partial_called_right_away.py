"""`partial(f, a)(b)` in one go, with calls as arguments that have arguments of their own."""

from collections import Counter
from functools import partial


def add(a: int, b: int) -> int:
    return a * 100 + b


def place(xs: list[int], x: int) -> int:
    return partial(add, 1)(xs.index(x))


def kinds() -> int:
    return len(Counter([7, 7, 8]))


def later() -> int:
    global count
    count += 10
    return count


count = 1
print(partial(add, count)(later()), partial(add, b=2)(later()), partial(add, b=count)(count))
print(partial(add, 1)(abs(-7)))
print(partial(add, 3)(b=max(5, 9)), partial(add, 2)(add(4, 5)))
print(partial(add, 1)(partial(add, 2)(abs(-3))), partial(add, b=4)(abs(-1)))
print(place([4, 5], 5), kinds())

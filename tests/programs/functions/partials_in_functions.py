"""Functions made by `partial` inside of others, from arguments, twice for one name, and from `print`."""

from collections.abc import Callable
from functools import partial

print = partial(print, "->")


def subtract(a: int, b: int) -> int:
    return a - b


def with_own() -> int:
    def add(a: int, b: int) -> int:
        return a + b

    more = partial(add, 1)
    return more(5) + more(6)


def with_given(change: Callable[[int, int], int]) -> int:
    changed = partial(change, 3)
    return changed(5)


print(with_own(), with_given(subtract), with_given(lambda a, b: a * b))
less = partial(subtract, 1)
print(less(5))
less = partial(subtract, 2)
print(less(5), end="!\n")

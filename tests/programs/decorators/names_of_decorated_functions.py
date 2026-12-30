"""`__name__` of functions behind decorators with and without `wraps`."""

import functools
from collections.abc import Callable


def named[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    @functools.wraps(func)
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        return func(*args, **kwargs)

    return inner


def plain[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        return func(*args, **kwargs)

    return inner


@named
@named
def first(a: int) -> int:
    return a + 1


@named
@plain
def second(a: int) -> int:
    return a + 2


def third(a: int) -> int:
    return a + 3


table: dict[str, Callable[[int], int]] = {}
for function in [first, second, third, named(third)]:
    print(function.__name__, function(1))
    table[function.__name__] = function
print(list(table))
print(named(third).__name__, first.__name__)

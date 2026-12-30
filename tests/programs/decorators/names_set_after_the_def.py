"""Decorators from before `@functools.wraps`, which set `__name__` and the others themselves."""

import functools
import sys
from collections.abc import Callable


def logged(f: Callable[[int], int]) -> Callable[[int], int]:
    def wrapper(n: int) -> int:
        """Calls another one."""
        print("calling", f.__name__)
        return f(n)

    wrapper.__name__ = f.__name__
    wrapper.__doc__ = f.__doc__
    return wrapper


def twice(f: Callable[[int], int]) -> Callable[[int], int]:
    def wrapper(n: int) -> int:
        return f(f(n)) if n < 100 else wrapper(n - 100)

    wrapper.__name__ = f"{f.__name__}_twice"
    wrapper.__qualname__ = f.__qualname__ + "!"
    wrapper.__module__ = f.__module__
    return wrapper


def named(name: str) -> Callable[[Callable[[int], int]], Callable[[int], int]]:
    def decorate(f: Callable[[int], int]) -> Callable[[int], int]:
        @functools.wraps(f)
        def wrapper(n: int = 3) -> int:
            return f(n)

        wrapper.__name__ = name
        return wrapper

    return decorate


@logged
def one(n: int) -> int:
    """Adds one."""
    return n + 1


@logged
def bare(n: int) -> int:
    return n


@twice
def two(n: int) -> int:
    """Adds two."""
    return n + 2


@named(f"three{len(sys.argv)}")
def three(n: int) -> int:
    """Adds three."""
    return n + 3


def plain(n: int) -> int:
    return n


plain.__doc__ = f"Has {len(sys.argv)}."
plain.__name__ = "simple"

for f in [one, bare, two, three, plain]:
    print(f.__name__, f.__qualname__, f.__doc__, f.__module__, f(1))
print(two(205), plain.__name__, plain.__doc__, plain.__qualname__)

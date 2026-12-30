"""The decorators of `functools`, written with the name of the module."""

import functools
from collections.abc import Callable


@functools.total_ordering
class A:
    def __init__(self, x: int) -> None:
        self.x = x

    def __eq__(self, other: object) -> bool:
        return isinstance(other, A) and self.x == other.x

    def __gt__(self, other: "A") -> bool:
        return self.x > other.x


@functools.cache
def fib(n: int) -> int:
    return n if n < 2 else fib(n - 1) + fib(n - 2)


@functools.lru_cache(maxsize=None)
def fac(n: int) -> int:
    return 1 if n == 0 else n * fac(n - 1)


@functools.lru_cache
def add(a: int, b: int) -> int:
    print("add")
    return a + b


def twice(f: Callable[[int], int]) -> Callable[[int], int]:
    @functools.wraps(f)
    def inner(n: int) -> int:
        return f(f(n))

    return inner


@twice
def inc(n: int) -> int:
    return n + 1


print(A(1) < A(2), A(1) <= A(2), A(1) >= A(2))
print(fib(80), fib.cache_info(), fac(20), fac.cache_info(), add(1, 2), add(1, 2), inc(3))
print(functools.reduce(lambda a, b: a * b, [1, 2, 3]), functools.partial(add.__call__, 5)(6))

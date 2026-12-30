"""`partial`, `reduce` and `cmp_to_key` with cached functions and objects that can be called."""

import functools
from functools import cache, cmp_to_key, lru_cache, partial, reduce


class Add:
    def __init__(self, n: int) -> None:
        self.n = n

    def __call__(self, a: int, b: int) -> int:
        return a + b + self.n


@cache
def double(n: int) -> int:
    print("double", n)
    return n * 2


@lru_cache(maxsize=3)
def both(a: int, b: int) -> int:
    print("both", a, b)
    return a * b


def order(a: int, b: int) -> int:
    return b - a


print(partial(double, 4)(), partial(both, 4)(5), partial(Add(1), 2)(3))
print(reduce(Add(1), [1, 2, 3]), reduce(both, [1, 2, 3]), reduce(both, [1, 2, 3]))
print(sorted([1, 3, 2], key=cmp_to_key(order)), sorted([1, 3, 2], key=double), list(map(double, [1, 2, 5])))
print(functools.reduce(both, [2, 2], 2), max([1, 2], key=functools.cmp_to_key(order)))


@functools.wraps(double)
def other(n: int) -> int:
    return n


print(other(3), double.cache_info())
cached = functools.cache(Add(5))

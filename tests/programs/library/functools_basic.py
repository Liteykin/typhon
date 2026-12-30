"""Everything in `functools`: `reduce`, `cache`, `lru_cache`, `partial`, `cached_property` and more."""

import functools
from functools import cache, cmp_to_key, lru_cache, partial, reduce


def add(a: int, b: int) -> int:
    return a + b


print(reduce(add, [1, 2, 3, 4]), reduce(add, [1, 2], 10), reduce(add, [], 7), reduce(add, [5]))
print(reduce(lambda a, b: a * b, range(1, 6)), reduce(lambda text, n: text + str(n), [1, 2, 3], "n"))
print(functools.reduce(lambda a, b: a if a > b else b, (3, 9, 2)))
try:
    reduce(add, [])
except TypeError as error:
    print("TypeError", error)


@cache
def fib(n: int) -> int:
    return n if n < 2 else fib(n - 1) + fib(n - 2)


print(fib(80), fib.cache_info())
fib.cache_clear()
print(fib.cache_info(), fib(10), fib.cache_info())


@lru_cache(maxsize=2)
def square(n: int) -> int:
    print("square", n)
    return n * n


print(square(1), square(2), square(1), square(3), square(1), square(2), square.cache_info())


@lru_cache
def join(a: str, b: str) -> str:
    print("join", a, b)
    return a + b


print(join("a", "b"), join("a", "b"), join("b", "a"), join.cache_info())


@lru_cache(None)
def paths(x: int, y: int) -> int:
    return 1 if x == 0 or y == 0 else paths(x - 1, y) + paths(x, y - 1)


print(paths(16, 16), paths.cache_info())


@functools.lru_cache()
def grid(x: int, y: int, z: int) -> float:
    return x + y / 2 + z / 4


print(grid(1, 2, 3), grid(1, 2, 3), grid.cache_info())


@functools.cache
def settings() -> dict[str, int]:
    print("settings")
    return {"a": 1}


print(settings(), settings() is settings(), settings.cache_info())


@lru_cache(maxsize=0)
def never(n: int) -> int:
    return n


print(never(1), never(1), never.cache_info())

plus_one = partial(add, 1)
print(plus_one(5), list(map(plus_one, [1, 2])))


def area(a: int, b: int, c: str) -> str:
    return c * (a * b)


print(partial(area, 2)(2, "x"), partial(area, 2, 3)("y"), partial(area, 1, 1, "z")())


def compare(a: str, b: str) -> int:
    return len(a) - len(b)


by_length = cmp_to_key(compare)
print(sorted(["ccc", "a", "bb"], key=by_length), max(["a", "bb"], key=by_length))

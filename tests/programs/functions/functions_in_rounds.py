"""Lambdas in comprehensions and in other lambdas, and which variables they see."""

from collections.abc import Callable


def apply(f: Callable[[int], int], x: int) -> int:
    return f(x)


def own() -> list[int]:
    i = 10
    fs = [lambda: i for _ in range(2)]
    squares = [i * i for i in range(3)]
    return [f() for f in fs] + squares


print(own())
k = 5
print([apply(lambda x: x + k, y) for y in [1, 2]])
print(list(map(lambda n: apply(lambda x: x * n, 3), [1, 2])))
print((lambda xs: [x + k for x in xs] + [k])([1, 2]))


def deep(xs: list[int]) -> list[int]:
    return list(map(lambda n: sum(map(lambda m: apply(lambda x: x + n * m, 1), xs)), xs))


print(deep([1, 2, 3]))
print(sorted([3, 1, 2], key=lambda n: apply(lambda x: x - n, 0)))
later = list(map(lambda n: lambda: n, [1, 2, 3]))
print([f() for f in later])

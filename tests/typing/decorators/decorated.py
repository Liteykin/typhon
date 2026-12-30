"""Functions behind `@cache` and a decorator with types, and a `lambda` for `reduce`."""

from collections.abc import Callable
from functools import cache, reduce


def same[A, R](f: Callable[[A], R]) -> Callable[[A], R]:
    return f


@same
def last(n):
    return 0 if n < 1 else last(n - 1)


@cache
def fib(n):
    return n if n < 2 else fib(n - 1) + fib(n - 2)


def product(numbers):
    return reduce(lambda a, b: a * b, numbers, 1)


print(last(4), fib(30), product([2, 3]))

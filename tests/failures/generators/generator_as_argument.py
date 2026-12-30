"""A generator divides by zero while the function that got it goes over it."""

from collections.abc import Iterable


def risky(items: Iterable[int]) -> int:
    result = 0
    for item in items:
        result += 100 // item
    return result


def run(values: list[int]) -> None:
    print(risky(6 // n for n in values))


run([1, 0])

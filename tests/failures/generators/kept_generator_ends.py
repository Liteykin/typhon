"""`next` of a generator that has nothing left."""

from collections.abc import Iterator


def numbers(count: int) -> Iterator[int]:
    for number in range(count):
        yield number


def third(it: Iterator[int]) -> int:
    next(it)
    next(it)
    return next(it)


print(third(numbers(3)))
print(third(numbers(2)))

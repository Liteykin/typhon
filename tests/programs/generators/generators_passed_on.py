"""A generator that has to clean up, passed on to a function that takes all of it."""

from collections.abc import Iterable, Iterator


def lines(count: int) -> Iterator[int]:
    try:
        for i in range(count):
            yield i
    finally:
        print("closed")


def total(items: Iterable[int], more: Iterable[int]) -> int:
    return sum(items) + (1 if 5 in more else 0)


print(total(lines(3), lines(2)))

"""A division by zero below two `yield from`."""

from collections.abc import Iterator


def inner(n: int) -> Iterator[int]:
    yield 10 // n


def outer(n: int) -> Iterator[int]:
    yield from inner(n)


def both(n: int) -> Iterator[int]:
    x = 1; yield from outer(n)


print(list(both(1)))
import sys
print(list(both(len(sys.argv) - 1)))

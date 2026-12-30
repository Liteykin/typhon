"""Generators that feed each other, which only exist while the program is written."""

from collections.abc import Iterator


def numbers(limit: int) -> Iterator[int]:
    n = 0
    while n < limit:
        yield n
        n += 1


def odd_squares(limit: int) -> Iterator[int]:
    for n in numbers(limit):
        if n % 2 == 1:
            yield n * n


def pairs(limit: int) -> Iterator[tuple[int, int]]:
    before = 0
    for square in odd_squares(limit):
        yield before, square
        before = square


def total(limit: int) -> int:
    return sum((b - a) % 7 for a, b in pairs(limit) if b % 3 != 0)


print(total(30_000_000))

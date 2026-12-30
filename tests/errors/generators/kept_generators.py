"""Generators in variables that give nothing, or items of another type."""

from collections.abc import Iterator


def nothing(n: int) -> Iterator[None]:
    for _ in range(n):
        yield


def numbers(n: int) -> Iterator[int]:
    yield from range(n)


two = nothing(2)
for item in numbers(7):
    seven: Iterator[str] = numbers(item)

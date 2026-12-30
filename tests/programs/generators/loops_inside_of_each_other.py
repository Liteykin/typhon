"""Loops over generators inside of each other, too many to put the code of each generator there."""

from collections.abc import Iterable, Iterator
from contextlib import contextmanager


def numbers() -> Iterator[int]:
    yield 1
    yield 2
    yield 3
    yield 5
    yield 7


def double(xs: Iterable[int]) -> Iterator[int]:
    for x in xs:
        yield x
        yield x * 2


@contextmanager
def opened(name: str) -> Iterator[str]:
    print("open", name)
    yield name
    print("close", name)


def plain() -> int:
    total = 0
    for a in numbers():
        for b in numbers():
            for c in numbers():
                for d in numbers():
                    for e in numbers():
                        total += a * b * c * d * e
    return total


def of_others() -> int:
    total = 0
    for a in double(numbers()):
        for b in double(numbers()):
            for c in double(numbers()):
                for d in double(n + 1 for n in numbers()):
                    total += a * b * c * d
    return total


def with_a_manager() -> None:
    for a in numbers():
        for b in numbers():
            for c in numbers():
                for d in numbers():
                    if a == b == c == d == 1:
                        with opened("one") as name:
                            print(name, d)


print(plain(), of_others())
with_a_manager()

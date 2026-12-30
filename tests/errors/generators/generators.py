"""Generators with a wrong type, without one, and with a wrong `__iter__` or `yield`."""

from collections.abc import Iterator
from abc import ABC, abstractmethod


def count(n: int) -> list[int]:
    for i in range(n):
        yield i


def missing(n: int):
    yield n


def wrong(n: int) -> Iterator[int]:
    yield str(n)


def ends(n: int) -> Iterator[int]:
    yield n
    raise StopIteration


def walk(n: int) -> Iterator[int]:
    if n:
        yield n
        yield from walk(n - 1)


def cleans(n: int) -> Iterator[int]:
    try:
        yield n
    finally:
        yield n


def all_of(n: int) -> Iterator[int]:
    try:
        yield n
    except BaseException:
        pass


def gives(n: int) -> Iterator[int]:
    return ["a"]


class Plain:
    pass


class Bad:
    def __iter__(self) -> int:
        return 1


class Worse:
    def __iter__(self) -> Plain:
        return Plain()


def main() -> None:
    kept = wrong(3)
    for x in Plain():
        pass
    for x in Bad():
        pass
    for x in Worse():
        pass
    for a, b in zip((x for x in [1]), (x + 1 for x in [2])):
        print(a, b)
    print(next(5))
    print(len(gives(3)))
    print(gives(3)[0])


main()

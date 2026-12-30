"""Inner generators that call themselves, and that read variables which are set later."""

import sys
from collections.abc import Iterator


def itself(n: int) -> list[int]:
    def go(n: int) -> Iterator[int]:
        if n > 0:
            yield n
            yield from go(n - 1)

    return list(go(n))


def kept() -> None:
    def go() -> Iterator[int]:
        yield limit

    limit = 1
    items = go()
    limit += 1
    print(next(items))


def too_early(n: int) -> None:
    def go() -> Iterator[int]:
        yield 1
        yield limit

    for x in go():
        print(x)
        if n > 5:
            limit = 1
    limit = 1


print(itself(len(sys.argv) + 3))
kept()
try:
    too_early(len(sys.argv))
except NameError as error:
    print(type(error).__name__, error)
too_early(len(sys.argv) + 8)

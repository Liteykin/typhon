"""Inner generators that call themselves, are chosen by an `if`, or see variables too early."""

import sys
from collections.abc import Callable, Iterator


class Steps:
    def __call__(self) -> Iterator[int]:
        yield 1


def outside() -> Iterator[int]:
    yield 1


def run(f: Callable[[], Iterator[int]]) -> int:
    return sum(f())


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
    print(next(items))


def too_early() -> None:
    def go() -> Iterator[int]:
        yield limit

    for x in go():
        print(x)
    limit = 1


def one_of_two(flag: bool) -> None:
    if flag:

        def go() -> Iterator[int]:
            yield 1

    else:

        def go() -> Iterator[int]:
            yield 2

    print(list(go()))


print(sum(Steps()()), run(Steps()), run(outside))
print(itself(3))
kept()
too_early()
one_of_two(len(sys.argv) > 1)

"""A function with `@contextmanager` fails after its `yield`, with others around it."""

from collections.abc import Iterator
import sys
from contextlib import contextmanager

ZERO = len(sys.argv) - 1


def fail(n: int) -> int:
    return 10 // n


@contextmanager
def plain() -> Iterator[None]:
    yield
    fail(1)


@contextmanager
def cleaning() -> Iterator[None]:
    try:
        yield
        fail(ZERO)
    finally:
        print("clean")


@contextmanager
def deeper(n: int) -> Iterator[int]:
    fail(1)
    with cleaning():
        fail(1)
        yield n
        fail(1)


def work() -> int:
    with plain():
        with cleaning(), deeper(3) as n:
            fail(1)
            print("work", n)
    return n


def main() -> None:
    print(work())


main()

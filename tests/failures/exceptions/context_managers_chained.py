"""Functions with `@contextmanager` answer an exception with other ones, `from` the first."""

import sys
from collections.abc import Iterator
from contextlib import contextmanager

ZERO = len(sys.argv) - 1
MODE = ZERO + 1


@contextmanager
def outer() -> Iterator[None]:
    with inner():
        try:
            yield
            if MODE == 2:
                print(1 // ZERO)
        except ZeroDivisionError as error:
            if MODE == 3:
                raise error
            if MODE == 4:
                raise
            raise RuntimeError("outer") from error


@contextmanager
def inner() -> Iterator[None]:
    try:
        yield
    except RuntimeError as error:
        raise KeyError("inner") from error
    except ZeroDivisionError as error:
        print("inner saw", error)
        try:
            raise ValueError("other")
        except ValueError:
            pass
        raise


def work(n: int) -> None:
    with outer():
        if MODE != 2:
            print(n // ZERO)


def main() -> None:
    work(5)


main()

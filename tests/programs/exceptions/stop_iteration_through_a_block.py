"""`StopIteration` passes through the block of a manager made from a generator."""

import contextlib
from collections.abc import Iterator


@contextlib.contextmanager
def plain() -> Iterator[int]:
    yield 1


@contextlib.contextmanager
def watched() -> Iterator[int]:
    try:
        yield 1
    except StopIteration as error:
        print("inside", error)
        raise


try:
    with plain():
        raise StopIteration(5)
except StopIteration as error:
    print("outside", error)
try:
    with watched():
        raise StopIteration(6)
except StopIteration as error:
    print("outside", error)

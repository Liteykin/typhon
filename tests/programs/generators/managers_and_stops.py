"""A `StopIteration` that leaves a generator or a `with`, and one that comes from the block."""

from collections.abc import Iterator
from contextlib import contextmanager


@contextmanager
def quiet() -> Iterator[int]:
    print("in")
    yield 5
    print("out")


def numbers(xs: list[int]) -> Iterator[int]:
    it = iter(xs)
    with quiet() as five:
        yield five
        yield next(it)
        yield next(it)
    yield 9


g = numbers([1])
try:
    for x in g:
        print(x)
except RuntimeError as error:
    print(repr(error), repr(error.__cause__))


@contextmanager
def stops() -> Iterator[int]:
    it = iter([1])
    next(it)
    yield 5
    next(it)


try:
    with stops():
        print("inside")
except RuntimeError as error:
    print(repr(error))
try:
    with stops():
        raise StopIteration(5)
except StopIteration as error:
    print(repr(error))

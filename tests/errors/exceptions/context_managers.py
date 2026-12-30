"""Functions with `@contextmanager` that yield too often, never, or in the wrong place."""

from collections.abc import Iterator
from contextlib import contextmanager, suppress


def plain() -> Iterator[int]:
    yield 1


@contextmanager
def manager() -> Iterator[int]:
    yield 1


@contextmanager
def no_yield() -> int:
    return 1


@contextmanager
def quiet() -> Iterator[None]:
    yield


@contextmanager
def late() -> Iterator[int]:
    try:
        print("a")
    except ValueError:
        yield 1


def lines() -> Iterator[int]:
    with manager() as one:
        yield one


def nothing() -> Iterator[None]:
    yield


with plain() as x:
    print(x)
for y in manager():
    print(y)
kept = manager()
print(list(manager()))
with quiet() as z:
    print(z)
with no_yield() as w:
    print(w)
for line in lines():
    print(line)
print(no_yield())


def first(flag: bool) -> int:
    with quiet():
        return 1
    print("never")


def second(flag: bool) -> int:
    with suppress(ValueError):
        return int("x")


def third(flag: bool) -> int:
    with quiet():
        if flag:
            return 1
        x = 5


with suppress(print):
    pass
with late() as a, manager() as (b, c):
    print(a, b, c)

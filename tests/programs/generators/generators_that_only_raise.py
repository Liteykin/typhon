"""Generators that end with an exception, or never."""

from collections.abc import Iterator, Generator
from typing import Never


def stop(text: str) -> Never:
    raise ValueError(text)


def once() -> Iterator[int]:
    yield 1
    stop("a")


def none() -> Iterator[int]:
    stop("b")
    yield 1


def forever() -> Iterator[int]:
    n = 0
    while True:
        yield n
        n += 1


def outer() -> Iterator[int]:
    yield from once()
    print("never")


def give() -> Generator[int, None, str]:
    yield 2
    stop("c")


def user() -> Iterator[int]:
    x = yield from give()
    print(x)


try:
    for x in once():
        print(x)
except ValueError as e:
    print(e)
try:
    for x in none():
        print(x)
except ValueError as e:
    print(e)
try:
    for x in outer():
        print(x)
except ValueError as e:
    print(e)
try:
    for x in user():
        print(x)
except ValueError as e:
    print(e)
for x in forever():
    if x > 2:
        break
print(x, next(forever()), sum(x for x in [1, 2]))


def f() -> list[int]:
    return [stop_at(x) for x in forever()]


def stop_at(x: int) -> int:
    if x == 3:
        raise StopIteration
    return x


try:
    print(f())
except (StopIteration, RuntimeError) as e:
    print(type(e))

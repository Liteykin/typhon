"""`yield` without a value, in loops and for `contextmanager`."""

from collections.abc import Generator, Iterator, Iterable
from contextlib import contextmanager


def steps(n: int) -> Iterator[None]:
    for i in range(n):
        print("step", i)
        yield


def some(n: int) -> Iterator[int | None]:
    yield None
    yield n
    yield None


def pause() -> Generator[None, None, None]:
    print("before")
    yield None
    print("after")


@contextmanager
def around(name: str) -> Iterator[None]:
    print("in", name)
    yield
    print("out", name)


for _ in steps(2):
    print("after")
for x in some(3):
    print(x)
print([x for x in some(4)])
for y in pause():
    print(y, y is None)


def inner() -> None:
    for _ in steps(3):
        print("in a function")
        break
    for z in pause():
        print(f"{z}")
    print(sum(1 for _ in steps(2)))
    for i, _ in enumerate(steps(2)):
        print(i)


inner()
with around("x"):
    print("with")


def every(xs: list[int], each: int) -> Iterator[None]:
    for i, x in enumerate(xs):
        if i % each == 0:
            yield
            print("resumed", x)


count = 0
for _ in every([1, 2, 3, 4], 2):
    count += 1
print(count, any(True for _ in steps(1)))

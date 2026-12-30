"""Loops where each class has another kind of iterator, and calls of what might be a function."""

from collections.abc import Iterator


class Steps:
    def __init__(self, n: int) -> None:
        self.n = n

    def __iter__(self) -> "Steps":
        return self

    def __next__(self) -> int:
        if self.n == 0:
            raise StopIteration
        self.n -= 1
        return self.n


class Base:
    def __iter__(self) -> Iterator[int]:
        yield 10


class Other(Base):
    def __iter__(self) -> Iterator[int]:
        return iter([1, 2])


class Pair:
    def __init__(self) -> None:
        self.a = 1

    def __iter__(self) -> Iterator[int]:
        yield self.a
        yield self.a + 1


def show(x: Steps | Pair | Base | range | list[int]) -> None:
    print([y for y in x], end=" ")
    for y in x:
        print(y, end=" ")
    print(list(x))


for x in (Steps(3), Pair(), Base(), Other(), range(2), [7]):
    show(x)


def call(x: object) -> str:
    if callable(x):
        return "yes"
    return "no"


class A:
    pass


class B(A):
    def __call__(self) -> int:
        return 3


def run(x: A) -> int:
    if callable(x):
        return x()
    return -1


print(call(A()), call(B()), call(1), call(run), run(A()), run(B()))

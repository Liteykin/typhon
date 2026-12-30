"""`isinstance` with things that aren't classes, or that only the running program knows."""

from collections.abc import Iterator


class A:
    pass


class B(A):
    pass


def each() -> Iterator[int]:
    yield 1


def check(value: A, of: type[A], other: A | int) -> None:
    print(isinstance(value, of))
    print(isinstance(other, of))
    print(isinstance(value, 5))
    print(isinstance(value))
    print(isinstance(value, A, B))
    print(isinstance(value, "A"))
    print(isinstance(value, value))


check(B(), B, 5)
print(isinstance(each(), Iterator))

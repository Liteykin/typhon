"""`a, b = v` stops after the third item of an object with `__iter__`."""

from collections.abc import Iterator


class Vector:
    def __iter__(self) -> Iterator[int]:
        yield 1
        print("two")
        yield 2
        print("three")
        yield 3
        print("never")


def both(v: Vector) -> int:
    a, b = v
    return a + b


print(both(Vector()))

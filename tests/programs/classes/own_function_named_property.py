"""A function of the program with the name `property`."""

from collections.abc import Callable


def property(f: Callable[[int], int]) -> int:
    return f(5)


def double(n: int) -> int:
    return n * 2


class A:
    x = property(double)


print(A.x, A().x)

"""`+=` for an attribute that an `Any` can have in different ways."""

from typing import Any


class A:
    def __init__(self) -> None:
        self.k = 5


class B:
    def __init__(self) -> None:
        self.k = "x"


def f(i: Any, by: Any) -> None:
    i.k += by
    print(i.k)


f(A(), 1)
f(B(), "y")

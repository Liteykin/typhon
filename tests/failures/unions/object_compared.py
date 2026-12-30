"""An `object` that is compared with values of several types."""

import sys


def f(v: object) -> int:
    if v == 1:
        return 1
    if v == "two":
        return 2
    if v is None:
        return 3
    return 0


class A:
    pass


print(f(1), f("two"), f(None), f(2.5), f(1.0), f([1]), f(A()), f(True), f((1, 2)))


def g(v: object) -> None:
    raise ValueError(repr(v) + " is not")


g(2.5)

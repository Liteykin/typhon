"""Functions that run before a class is there whose properties they can use."""

import sys


class A:
    x = 1


def f(value: "int | A | B") -> int:
    return value if isinstance(value, int) else value.x


def g(value: object) -> int:
    return value.x if isinstance(value, B) else 0


print(f(len(sys.argv)), f(A()))


class B:
    @property
    def x(self) -> int:
        return LATER


LATER = 5
print(f(B()), g(B()))

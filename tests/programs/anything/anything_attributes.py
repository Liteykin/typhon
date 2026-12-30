"""Attributes and methods of an `Any` whose class is only known while the program runs."""

from typing import Any


class A:
    name = "a"

    def __init__(self) -> None:
        self.x = 1

    def show(self) -> str:
        return f"A{self.x}"


class B:
    def __init__(self) -> None:
        self.x = "two"

    def show(self) -> str:
        return f"B{self.x}"


def use(v: Any) -> None:
    print(v.x, v.show(), type(v).__name__, isinstance(v, A), isinstance(v, (A, B)))


use(A())
use(B())
p: Any = A()
a: A = p
print(a.x)
try:
    use(5)
except AttributeError as e:
    print(e)
try:
    q: list[Any] = [A(), B()]
    print(q[0].name)
    print(q[1].name)
except AttributeError as e:
    print(e)

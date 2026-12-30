"""`@final` and `@override` against the classes below and above."""

from dataclasses import dataclass, field
from typing import final, override


@final
class A:
    pass


class B(A):
    pass


class C:
    @final
    def f(self) -> None:
        pass

    def shown(self) -> None:
        pass


class D(C):
    def f(self) -> None:
        pass

    @override
    def show(self) -> None:
        pass


@dataclass
class E:
    a: list[int] = []
    b: dict[str, int] = {"a": 1}
    c: set[int] = set()
    d: list[int] = [1, 2]


def g(x: int = "a" + "b", y=1 + 1, z: int = nope) -> None:
    pass


x = int
print(x)
print(isinstance(3, 4))

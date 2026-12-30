"""Methods that don't fit the class above, and objects of abstract classes."""

from abc import ABC, abstractmethod
from dataclasses import dataclass
from typing import Final, final, override


class A(ABC):
    @abstractmethod
    def f(self, x: int) -> int: ...

    def g(self) -> int:
        return 1

    @property
    def p(self) -> int:
        return 1

    @final
    def z(self) -> None:
        pass


class B(A):
    def f(self, x: str) -> int:
        return 1


class C(A):
    def g(self, y: int) -> int:
        return 2

    @override
    def gg(self) -> int:
        return 2


class D(B):
    p = 3

    def z(self) -> None:
        pass


@dataclass(frozen=True)
class P:
    x: int


a = A()
c = C()
b = B()
b.q
b.p = 3
P(1).x = 2
isinstance(b, int)
isinstance(3, B)
super().f(1)


class E(E):
    pass


class F(bytes):
    pass


def k(b: B) -> None:
    a: A = b
    d: D = b
    a.f(1)
    a.f(x="s")
    if isinstance(a, D):
        d = a


@dataclass
class H(P):
    y: int = 0
    z: str


@dataclass
class I:
    a: list[int] = []

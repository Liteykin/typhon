"""Mixins with special methods next to an enum."""

import sys
from abc import ABC
from enum import Enum, IntEnum, StrEnum


class Shown:
    def __str__(self) -> str:
        return "shown"

    def hello(self) -> str:
        return "hello"


class A(Shown, Enum):
    X = 1


class B(Shown, str, Enum):
    X = "1"


class C(Shown, IntEnum):
    X = 1


class Rep:
    def __repr__(self) -> str:
        return "rep"


class D(Rep, Enum):
    X = 1


class E(Rep, StrEnum):
    X = "e"


print(A.X, repr(A.X), f"{A.X}", B.X, f"{B.X}", str(C.X), f"{C.X}", D.X, repr(D.X), [D.X], E.X, repr(E.X), A.X.hello())


class Base(Shown, Enum):
    def more(self) -> str:
        return self.hello() + str(self)


class F(Base):
    X = 1

    def hello(self) -> str:
        return super().hello() + "!"


print(F.X, F.X.more(), F.X.hello(), isinstance(F.X, Shown))


class Ordered(Enum):
    def __lt__(self, other: object) -> bool:
        if isinstance(other, Ordered):
            return self.name < other.name
        return NotImplemented


class G(Ordered):
    P = 2
    Q = 1


print(sorted(G), G.P < G.Q, min(G))


class H(IntEnum):
    @property
    def double(self) -> int:
        return self * 2


class I(H):
    X = 21


print(I.X.double, I.X + 1, I.X)

"""What isn't possible with a class in a variable, and `cls` that doesn't fit every class below."""

from dataclasses import dataclass
from typing import Self


class A:
    x = 1

    def __init__(self, n: int) -> None:
        self.n = n

    @classmethod
    def make(cls) -> "A":
        return cls(1)

    @classmethod
    def set(cls) -> None:
        cls.x = 5


class B(A):
    def __init__(self, n: int, m: int) -> None:
        super().__init__(n)
        self.m = m


@dataclass
class Holder:
    kind: type[A]


print(Holder(A))
kinds = [A, B]
print(kinds)
kinds[0].n
kinds[0].missing
kinds[0]("a")
k = type(3)
if type(A(1)) is 3:
    pass
t: type[int] = int
u: type[A] = Holder
type("X", (), {})
print(type(None))


def f(a: A | int | None, b: A | None) -> bool:
    return type(a) is type(b)


class Base:
    def again(self) -> Self:
        return Base()

    @classmethod
    def make(cls) -> Self | None:
        return Base()


class Below(Base):
    pass

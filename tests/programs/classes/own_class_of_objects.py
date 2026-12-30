"""`self.__class__` makes objects of the same class, and knows its name."""

from __future__ import annotations

from typing import Self


class Money:
    def __init__(self, amount: int) -> None:
        self.amount = amount

    def times(self, n: int) -> Self:
        return self.__class__(self.amount * n)

    def __repr__(self) -> str:
        return f"{self.__class__.__name__}({self.amount})"


class Euro(Money):
    def cents(self) -> int:
        return self.amount * 100


print(Euro(2).times(3).cents(), Money(1).times(4), Euro(1).times(2), Euro(1).__class__(5))

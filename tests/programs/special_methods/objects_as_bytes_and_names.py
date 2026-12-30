"""Objects that say which bytes, which number or which names they are."""

import sys
from operator import index, length_hint
from typing import Any


class Packet:
    def __init__(self, kind: int, body: str) -> None:
        self.kind, self.body = kind, body

    def __bytes__(self) -> bytes:
        return bytes([self.kind]) + self.body.encode()


class Signed(Packet):
    def __bytes__(self) -> bytes:
        return super().__bytes__() + b"!"


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __divmod__(self, other: "Money | int") -> "tuple[int, Money]":
        by = other.cents if isinstance(other, Money) else other
        times, rest = divmod(self.cents, by)
        return times, Money(rest)

    def __rdivmod__(self, other: int) -> "tuple[int, Money]":
        print("turned")
        return divmod(Money(other), self)

    def __repr__(self) -> str:
        return f"{self.cents / 100:.2f} €"


class Odd:
    def __divmod__(self, other: object) -> tuple[str, str]:
        if isinstance(other, int):
            return "odd", str(other)
        return NotImplemented

    def __rdivmod__(self, other: object) -> tuple[str, str]:
        return "turned", type(other).__name__


class Lazy:
    def __init__(self, n: int) -> None:
        self.n = n

    def __length_hint__(self) -> int:
        return self.n


class Listed:
    def __init__(self) -> None:
        self.names = {"b": 1, "a": 2}

    def __dir__(self) -> list[str]:
        return list(self.names) + ["zoo"]


class Below(Listed):
    def __dir__(self) -> list[str]:
        return [*super().__dir__(), "below"]


n = len(sys.argv)
for packet in (Packet(n, "ab"), Signed(n + 1, "é")):
    print(bytes(packet), len(bytes(packet)))
print(divmod(Money(1050), 100), divmod(Money(1050), Money(300)), divmod(2000, Money(150)))
print(divmod(Odd(), n), divmod(3.5, Odd()), divmod(7, 2), divmod(7.5, 2))
print(length_hint(Lazy(n)), length_hint(Lazy(3), 9), length_hint({1: 2}), length_hint(5, 9), length_hint(3.0))
print(dir(Listed()), dir(Below()))
try:
    print(divmod(Money(5), n - 1))
except ZeroDivisionError as error:
    print(error)

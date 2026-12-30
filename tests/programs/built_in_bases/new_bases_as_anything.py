"""Classes below tuples, bytes, frozen sets and complex numbers in an `Any`."""

import sys
from typing import Any


class P(tuple[int, int]):
    def total(self) -> int:
        return self[0] + self[1]


class R(tuple[str, ...]):
    pass


class B(bytes):
    pass


class A(bytearray):
    pass


class F(frozenset[str]):
    pass


class Z(complex):
    pass


n = len(sys.argv)
things: list[Any] = [P((n, 2)), R("ab"), B(b"x"), A(b"y"), F("a"), Z(1)]
for thing in things:
    print(thing, type(thing).__name__, isinstance(thing, tuple), isinstance(thing, (bytes, bytearray)), isinstance(thing, frozenset), isinstance(thing, complex), bool(thing))
print(things[0][0], len(things[1]), things[2] + b"y", things[5] * 2, things[0].total(), "a" in things[4])
print(things[0] == (n, 2), (n, 2) == things[0], things[2] == b"x", things[5] == 1, things[4] == {"a"})


def show(x: int | P | R | bytes) -> str:
    match x:
        case P():
            return "P" + str(x.total())
        case bytes():
            return "bytes"
        case _:
            return "int"


print(show(P((1, 2))), show(R("xy")), show(B(b"")), show(3))


class Bad(Exception):
    def __init__(self, at: P) -> None:
        super().__init__(at)
        self.at = at


try:
    raise Bad(P((1, 2)))
except Bad as error:
    print(error, repr(error), error.at.total())
try:
    P((1, 2)).index(7)
except ValueError as error:
    print(error)
try:
    B(b"ab").index(b"c")
except ValueError as error:
    print(error)
try:
    print(R("ab")[5])
except IndexError as error:
    print(error)

"""`int` and `float` of values that can be members of an enum or numbers."""

from enum import IntEnum, StrEnum, IntFlag
from typing import Any
class Level(IntEnum):
    LOW = 1
    TOP = 70
class Big(int): pass
class Own(int): pass
class Name(StrEnum):
    A = "12"
class Bits(IntFlag):
    A = 1
    B = 4
def f(x: int | Level) -> int: return int(x)
print(f(Level.LOW), f(4))
def g(x: int | Level | float | str | Name) -> int: return int(x)
print(g(Level.TOP), g(4), g("7"), g(Name.A), g(8.5))
def h(x: int | Level | float | str | Name | Big) -> float: return float(x)
print(h(Level.TOP), h(4), h("7"), h(Name.A), h(8.5), h(Big(4)))
def o(x: int | Own | Level) -> int: return int(x)
print(o(Own(4)), o(5), o(Level.LOW))
def b(x: Bits | int | None) -> int: return 0 if x is None else int(x)
print(b(Bits.A | Bits.B), b(8), b(None))
def f2(x: Any) -> int:
    if isinstance(x, int):
        return int(x)
    return 0
print(f2(Level.LOW), f2(4), f2(True), f2("a"), f2(Bits.B), f2(Big(7)), f2(Own(7)))

"""`is` between a union and one of its types."""

import enum
from dataclasses import dataclass


class Plain:
    def __init__(self, n: int) -> None:
        self.n = n


def same(a: Plain | dict[int, int], b: Plain) -> bool:
    return a is b


def other(a: Plain | dict[int, int], b: dict[int, int]) -> bool:
    return b is not a


p = Plain(1)
d = {1: 2}
print(same(p, p), same(p, Plain(1)), same(d, p), other(d, d), other(p, d))


class Color(enum.Enum):
    RED = 1
    BLUE = 2


@dataclass(frozen=True)
class Spot:
    x: int


def third(a: Color | str | None, b: Color | None, c: Spot | list[int], d: Spot) -> tuple[bool, bool, bool, bool]:
    return a is b, a is Color.RED, c is d, a is None


spot = Spot(1)
print(third(Color.RED, Color.RED, spot, spot), third("a", None, Spot(1), spot), third(None, None, [1], spot))


def both(a: Plain | dict[int, int] | None, b: dict[int, int] | Plain | str | None) -> bool:
    return a is b


print(both(p, p), both(None, None), both(d, d), both(p, d), both(d, "a"), both(d, None), both(None, "a"))

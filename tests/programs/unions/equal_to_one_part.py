"""`==` between a union and an object that can be equal to one of its parts, next to a class without `__eq__`."""

import enum
from fractions import Fraction


class Color(enum.Enum):
    RED = 1


class Plain:
    pass


class One:
    """Is equal to the number."""

    def __eq__(self, other: object) -> bool:
        return isinstance(other, int) and other == 1

    def __hash__(self) -> int:
        return 1


def color(n: int) -> Color | int:
    return Color.RED if n == 0 else n


def plain(n: int) -> Plain | float | None:
    return None if n == 0 else Plain() if n == 1 else n / 2


def half(n: int) -> Fraction | None:
    return None if n == 0 else Fraction(n, 2)


for n in range(4):
    print(n, One() == color(n), color(n) == One(), One() != color(n), color(n) != One())
    print(n, [half(m) == color(n) for m in range(5)], [color(n) != half(m) for m in range(5)])
    print(n, [half(m) == plain(n) for m in range(5)], [plain(n) == half(m) for m in range(5)])

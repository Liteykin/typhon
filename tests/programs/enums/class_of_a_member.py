"""`type(member)` and `member.__class__`."""

import sys
from enum import Enum, IntEnum, Flag


class Color(Enum):
    RED = 1
    BLUE = 2

    def others(self) -> list[Color]:
        return [c for c in type(self) if c is not self]

    def next(self) -> Color:
        return type(self)(self.value % 2 + 1)

    def kind(self) -> str:
        return self.__class__.__name__ + str(len(type(self)))


class Bits(Flag):
    A = 1
    B = 2

    def more(self) -> Bits:
        return self | type(self).B


print(Color.__name__, Color.RED.__class__ is Color, Color.RED.__class__.__name__)
print(Color.RED.others(), Color.RED.next(), Color.BLUE.next(), Color.BLUE.kind(), Bits.A.more())


def one(n: int) -> Color:
    print("one", n)
    return Color(n)


x = one(len(sys.argv))
print(type(x) is Color, type(one(2)) is Color, type(x) == type(one(1)), type(x) is type(Bits.A), type(x).__name__, type(x) is not Bits)
print(type(x), f"{type(x)}", str(type(x)), type(Bits.A), f"{Color} {Bits!r}", Color, [Color.RED])
print(isinstance(Color.RED, type(x)))

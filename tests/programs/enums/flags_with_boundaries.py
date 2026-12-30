"""What a flag does with bits that it has no name for, and values that are more than a number."""

import enum


class Color(enum.IntFlag, boundary=enum.FlagBoundary.KEEP):
    RED = 1
    BLUE = 2


class Shade(enum.Flag, boundary=enum.CONFORM):
    RED = 1
    BLUE = 2


class Odd(enum.IntFlag):
    A = 1
    B = -(-2)
    C = 5 - 1
    D = 16 >> 1
    E = +16


print(Color(9), Shade(5))
print(list(Odd), Odd.B.value, Odd(6))

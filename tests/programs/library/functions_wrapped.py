"""`bit_length`, `bit_count` and `is_integer`, `total_ordering`, and decorators with `wraps`."""

import sys
from collections.abc import Callable
from functools import total_ordering, wraps
from math import inf, nan

for n in [0, 1, 2, 3, 255, 256, -1, -8, 2**62, sys.maxsize, -sys.maxsize, -sys.maxsize - 1]:
    print(n.bit_length(), n.bit_count(), end="; ")
print()
wide = 1
for _ in range(70):
    wide *= 3
    print(wide.bit_length(), (-wide).bit_count(), (wide - 2**64).bit_length(), end="; ")
print((2**63).bit_length(), (10**30).bit_count(), (-(10**37)).bit_length(), wide.is_integer())
print(True.bit_length(), (5).bit_count(), [n.bit_length() for n in range(9)], (7).is_integer())
print([x.is_integer() for x in [1.0, 1.5, -2.0, 0.0, inf, -inf, nan, 1e300]])
print(int(), float(), bool(), str() == "", list(), dict(), tuple())


@total_ordering
class Version:
    def __init__(self, major: int, minor: int) -> None:
        self.major = major
        self.minor = minor

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Version) and (self.major, self.minor) == (other.major, other.minor)

    def __lt__(self, other: "Version") -> bool:
        return (self.major, self.minor) < (other.major, other.minor)

    def __repr__(self) -> str:
        return f"{self.major}.{self.minor}"


a, b = Version(1, 2), Version(1, 10)
print(a < b, a <= b, a > b, a >= b, a <= Version(1, 2), a >= Version(1, 2), a > Version(1, 2))
print(sorted([b, a, Version(0, 9)]), max(a, b), min(a, b))


@total_ordering
class Size:
    def __init__(self, size: int) -> None:
        self.size = size

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Size) and self.size == other.size

    def __ge__(self, other: "Size") -> bool:
        print("ge", end=" ")
        return self.size >= other.size


x, y = Size(1), Size(2)
print(x < y, x <= y, x > y, x >= y, x <= x, x < x)


def logged(function: Callable[[int], int]) -> Callable[[int], int]:
    @wraps(function)
    def wrapper(n: int) -> int:
        print("calls", function.__name__, n)
        return function(n)

    return wrapper


@logged
def double(n: int) -> int:
    return 2 * n


print(double(4))

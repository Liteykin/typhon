"""What an `__eq__` is compared with somewhere, and one whose code only works with its own class."""

import sys
from enum import Enum

n = len(sys.argv)


class Color(Enum):
    RED = 1
    BLUE = 2


class Hashed:
    def __init__(self, number: int) -> None:
        self.number = number

    def __hash__(self) -> int:
        return self.number

    def __eq__(self, other: object) -> bool:
        return hash(self) == hash(other)


class Trusting:
    def __init__(self, number: int) -> None:
        self.number = number

    def __eq__(self, other: object) -> bool:
        if other is None:
            return False
        return self.number == other.number


def hashed(left: Hashed | Color, right: Hashed | Color) -> None:
    print(left == right, left != right, left in [right], [left] == [right])


def trusting(left: Trusting | None, right: Trusting | None) -> None:
    print(left == right, left != right, left in [right], [left] == [right])


hashed(Hashed(n), Hashed(1))
hashed(Hashed(n), Hashed(2))
hashed(Hashed(n), Color.RED)
hashed(Color.RED, Hashed(n))
hashed(Color.RED, Color.BLUE)
trusting(Trusting(n), Trusting(1))
trusting(Trusting(n), Trusting(2))
trusting(Trusting(n), None)
trusting(None, Trusting(n))
trusting(None, None)

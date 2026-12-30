"""Members with their own operators in a union with numbers or texts."""

import sys
from enum import IntEnum
from enum import IntEnum, StrEnum, Enum


class Step(IntEnum):
    S = 2
    M = 3

    def __lt__(self, other: object) -> bool:
        return True

    def __radd__(self, other: int) -> int:
        return 1000 + other

    def __neg__(self) -> int:
        return 77


def f_step(value: object) -> bool:
    return isinstance(value, int) and 5 > value


def g_step(value: object) -> int:
    return 1 + value if isinstance(value, int) else 0


def h_step(value: object) -> int:
    return -value if isinstance(value, int) else 0


def i_step(value: int | Step) -> int:
    total = 0
    total += value
    return total


print(f_step(Step.S), f_step(9), f_step(len(sys.argv)))
print(g_step(Step.S), h_step(Step.M), i_step(Step.S), g_step(4), h_step(4), i_step(4))


class Size(IntEnum):
    S = 2
    M = 3

    def __mul__(self, other: int) -> int:
        return 50

    def __gt__(self, other: object) -> bool:
        return False

    def __call__(self) -> str:
        return "called"


class Other(IntEnum):
    O = 9

    def __mul__(self, other: int) -> int:
        return 60

    def __abs__(self) -> int:
        return 61


class Word(StrEnum):
    W = "word"

    def __len__(self) -> int:
        return 99

    def __add__(self, other: str) -> str:
        return "added"


class Pair(int, Enum):
    P = 4

    def __mul__(self, other: int) -> int:
        return 70


def f(value: int | Size | Other | Pair) -> str:
    return f"{value * 2} {abs(value) if not isinstance(value, Pair) else 0} {value > 1}"


def g(value: object) -> str:
    if isinstance(value, str):
        return f"{len(value)} {value + '!'}"
    if isinstance(value, int):
        return f"{value * 3} {value > 1}"
    return "?"


n = len(sys.argv) + 1
print([f(x) for x in list[int | Size | Other | Pair]([n, Size.M, Other.O, Pair.P])])
print([g(x) for x in list[object]([n, Size.M, Other.O, Pair.P, "text", Word.W, 1.5])])

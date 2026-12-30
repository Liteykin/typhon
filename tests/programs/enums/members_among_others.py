"""Members in a union with numbers or texts, in all that those can do."""

import sys
from enum import IntEnum, IntFlag, StrEnum


class Level(IntEnum):
    LOW = 1
    HIGH = 5


class Size(IntEnum):
    S = 2

    def __lt__(self, other: object) -> bool:
        return True

    def __radd__(self, other: int) -> int:
        return 1000

    def __eq__(self, other: object) -> bool:
        return True

    def __hash__(self) -> int:
        return 1


class Name(StrEnum):
    A = "a"


def total(values: list[int | Level]) -> int:
    result = 0
    for value in values:
        result += value
    return result


def f(value: object) -> str:
    if isinstance(value, int):
        parts = [str(value), repr(value), f"{value:03}", f"{value}", str(value * 2), str(-value), str(abs(value)), str(value / 2), str(value ** 2), str(1 + value), str(round(value)), str(float(value))]
        parts += [str(0 < value < 3), str(value == 1), str(value in [1, 2]), str(value and 7), str(bool(value)), str(value if value else "no"), str([10, 11, 12, 13, 14, 15][value % 3])]
        parts += [str(value & 1), str(value << 1), str(hash(value) == 1)]
        return " ".join(parts)
    if isinstance(value, str):
        return value + "!" + value.upper() + str(len(value)) + str(value == "a") + str(value < "b")
    return "?"


n = len(sys.argv)
print(total([Level.LOW, 3, Level(n)]))
values: list[object] = [n, Level.HIGH, True, Name.A, "bc", None]
for value in values:
    print(f(value))


def k(a: int | Size, b: int | Size) -> str:
    return f"{a == b}"


print(k(1, n + 1))

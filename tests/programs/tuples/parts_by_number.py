"""Parts of a tuple whose number is only known while running."""

from enum import Enum
from typing import NamedTuple

DAYS = ("Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun")


class Level(Enum):
    LOW = "low"
    HIGH = "high"


class Spot(NamedTuple):
    x: int
    y: int


def day(n: int) -> str:
    return DAYS[n % 7]


def ending(n: int) -> str:
    return ("th", "st", "nd", "rd")[n if n < 4 else 0]


def mixed(n: int) -> int | str | None:
    return (1, "two", None)[n]


def number(n: int) -> float:
    return (1.0, 2.5, 3.0)[n]


def level(is_high: bool) -> Level:
    return (Level.LOW, Level.HIGH)[is_high]


def side(spot: Spot, axis: int) -> int:
    return spot[axis]


def powers(n: int) -> int:
    return (1, 10, 100, 1_000, 10_000)[n]


def rows(n: int) -> list[int]:
    a, b = [1], [2]
    pair = (a, b)
    pair[n].append(5)
    return a + b


def nested(n: int, m: int) -> str:
    table = (("a", "b"), ("c", "d"), ("e", "f"))
    return table[n][m]


def last(parts: tuple[str, str, str], n: int) -> str:
    return parts[-n]


print([day(n) for n in range(9)], ending(1), ending(11))
print(mixed(0), mixed(1), mixed(2), number(0), number(1), level(True), level(False))
print(side(Spot(3, 4), 0), side(Spot(3, 4), -1), [powers(n) for n in range(5)])
print(rows(0), rows(1), nested(2, 1), nested(-1, 0), last(("x", "y", "z"), 2))
for n in (-5, -4, 3, 4):
    try:
        print(n, ending(n), powers(n))
    except IndexError as error:
        print(n, error)
try:
    print(ending(3 - 10**30))
except IndexError as error:
    print(error)
x = (5, 6)[len(DAYS) - 6]
x += 1
print(x, {k: ("a", "b")[k] for k in range(2)}, *[("no", "yes")[k > 1] for k in range(4)])

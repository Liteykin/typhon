"""`is` for objects, members of enums, lists, `None`, bools and values that are an `Any`."""

from dataclasses import dataclass
from enum import Enum, IntEnum
from typing import Any, NamedTuple


class Color(Enum):
    RED = 1
    BLUE = 2


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Base:
    pass


class Child(Base):
    pass


class Other:
    pass


@dataclass(frozen=True)
class Point:
    x: int


class Spot(NamedTuple):
    x: int


base, child, other, point = Base(), Child(), Other(), Point(1)
xs, ys = [1, 2], [1, 2]
names = {"a": 1}
seen = {1}


def show(x: object) -> str:
    answers = [
        x is base, x is child, x is other, x is point, x is xs, x is ys, x is names, x is seen,
        x is Color.RED, x is Color.BLUE, x is Level.LOW, x is True, x is False, x is None,
    ]
    return "".join("01"[each] for each in answers)


def both(a: object, b: object) -> bool:
    return a is b


everything: list[object] = [
    base, child, other, point, xs, ys, names, seen, Color.RED, Color.BLUE, Level.LOW, True, False, None, 1, 2.5, "a",
    (1, 2), Base(), Child(), Point(1), [1, 2], {"a": 1}, {1}, Spot(1),
]
for each in everything:
    print(show(each))
for i, a in enumerate(everything):
    row = ""
    for k, b in enumerate(everything):
        if i != k or a is None or isinstance(a, (bool, list, dict, Base, Color, Level)):
            row += "01"[both(a, b)] + "01"[a is not b]
    print(row)


def typed(x: Base | int | None, y: Child | str | None) -> tuple[bool, bool]:
    return x is y, x is not y


print(typed(child, child), typed(base, child), typed(None, None), typed(None, child), typed(3, "a"), typed(child, None))


def flags(a: bool | str, b: bool | int) -> bool:
    return a is b


print(flags(True, True), flags(True, False), flags("a", 1), flags(True, 1))


def anything(a: Any, b: Any) -> str:
    if a is b:
        return "same"
    return "other" if a is not xs else "xs"


print(anything(xs, ys), anything(xs, xs), anything(1, 1.5), anything(point, point), anything(ys, 1))
count = 0
while everything[count] is not Color.BLUE:
    count += 1
print(count)

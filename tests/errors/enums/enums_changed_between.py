"""A `match` or `if` over all members, whose value changes between two tests."""

from enum import Enum


class Way(Enum):
    NORTH = 1
    EAST = 2
    BOTH = 3


def f(way: Way) -> int:
    def change() -> None:
        nonlocal way
        way = Way.NORTH

    if way is Way.NORTH:
        return 0
    change()
    if way is Way.EAST:
        return 1
    elif way is Way.BOTH:
        return 2


print(f(Way.EAST))


class Holder:
    def __init__(self) -> None:
        self.way = Way.EAST

    def change(self) -> bool:
        self.way = Way.NORTH
        return False

    def f(self) -> int:
        if self.way is Way.NORTH:
            return 0
        elif self.change():
            return 5
        elif self.way is Way.EAST:
            return 1
        elif self.way is Way.BOTH:
            return 2


print(Holder().f())

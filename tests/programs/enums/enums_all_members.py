"""A `match` that names every member needs no `case _`."""

from enum import Enum


class Way(Enum):
    NORTH = 1
    EAST = 2
    BOTH = 3


def a(way: Way) -> int:
    match way:
        case Way.NORTH:
            return 1
        case Way.EAST | Way.BOTH:
            return 2


def b(way: Way) -> int:
    match way:
        case Way.NORTH | Way.EAST | Way.BOTH:
            x = 3
    return x


def c(way: Way | None) -> int:
    match way:
        case None | Way.NORTH:
            return 0
        case Way.EAST | Way.BOTH:
            return 2


def d(x: bool) -> int:
    match x:
        case True | False:
            return 0


def e(way: Way) -> int:
    if way == Way.NORTH or way is Way.EAST:
        return 0
    elif way in {Way.BOTH}:
        return 1


def f(way: Way) -> int:
    if way not in (Way.NORTH, Way.EAST):
        return 0
    if way in [Way.NORTH, Way.EAST]:
        return 1


def g(way: Way) -> int:
    match way:
        case Way.NORTH:
            return 1
        case Way.EAST as other:
            return other.value
        case (Way.BOTH):
            return 2


print([a(w) + b(w) + c(w) + e(w) + f(w) + g(w) for w in Way], d(True))


class Holder:
    def __init__(self) -> None:
        self.way = Way.EAST

    def f(self) -> int:
        if self.way is Way.NORTH:
            return 0
        elif self.way is Way.EAST:
            return 1
        elif self.way is Way.BOTH:
            return 2

    def g(self) -> int:
        match self.way:
            case Way.NORTH:
                return 0
            case Way.EAST if self.way is Way.EAST:
                return 1
            case Way.BOTH | Way.EAST:
                return 2


print(Holder().f(), Holder().g())

"""A pattern with more parts than fit, and classes that can't be in one."""

from collections.abc import Hashable


class Outer:
    inner = 5


def count(items: list[int]) -> int:
    match items:
        case [
        _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, 
        _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, 
        _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, 
        _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, 
        _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, 
        _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, 
        _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, 
        _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, 
        _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, 
        _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, 
        ]:
            return 260
        case _:
            return 0


def look(value: object) -> None:
    match value:
        case Hashable():
            print("a key")


def find(value: object) -> None:
    match value:
        case Outer.inner.Kind():
            print("inside")


class Point:
    __match_args__ = ("\x78", "y")

    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y


def side(point: Point) -> int:
    match point:
        case Point(0, y):
            return y
        case _:
            return 0

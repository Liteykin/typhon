"""Descriptors next to other things that say what an attribute is."""

import sys
from dataclasses import dataclass
from typing import Any, ClassVar


class Twice:
    def __init__(self, name: str) -> None:
        self.name = name

    def __get__(self, obj: Any, owner: type) -> int:
        if obj is None:
            return -1
        value: int = getattr(obj, self.name)
        return value * 2


class Whole:
    def __get__(self, obj: "Hooked", owner: type) -> int:
        if obj.number > 3:
            raise AttributeError("too large")
        return obj.number

    def __set__(self, obj: "Hooked", value: int) -> None:
        print("set in the descriptor", value)
        obj.number = value


class Hooked:
    whole = Whole()

    def __init__(self, number: int) -> None:
        self.number = number

    def __getattr__(self, name: str) -> int:
        print("asked for", name)
        return -1

    def __setattr__(self, name: str, value: Any) -> None:
        print("setting", name)
        super().__setattr__(name, value)


@dataclass
class Point:
    x: int
    double: ClassVar[Twice] = Twice("x")


class Box[T]:
    size = Twice("count")

    def __init__(self, item: T, count: int) -> None:
        self.item = item
        self.count = count


class Slotted:
    __slots__ = ("x",)
    double = Twice("x")

    def __init__(self) -> None:
        self.x = 5


hooked = Hooked(len(sys.argv))
print(hooked.whole)
hooked.whole = 7
print(hooked.whole, hooked.number)
print(Point(4).double, Point.double, Point(4), Point(4) == Point(4))
box, other = Box("a", 3), Box(2.5, 4)
print(box.size, other.size, Box("b", 2).size)
print(Slotted().double, Slotted.double)
maybe: Point | None = Point(9) if len(sys.argv) < 9 else None
if maybe is not None:
    print(maybe.double)
both: Point | Slotted = Point(1) if len(sys.argv) > 9 else Slotted()
print(both.double)
anything: Any = Point(3)
print(anything.double)

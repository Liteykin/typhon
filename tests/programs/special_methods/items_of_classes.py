"""`Name[index]` for classes that say what that is."""

import sys


class Unit:
    made: list[str] = []

    def __class_getitem__(cls, power: int) -> str:
        cls.made.append(cls.__name__)
        return f"{cls.__name__}^{power}"


class Meter(Unit):
    pass


class Box:
    def __init__(self, x: int) -> None:
        self.x = x

    def __class_getitem__(cls, names: tuple[str, int]) -> "Box":
        return cls(len(names[0]) + names[1])


def area(of: Box["x", 1], n: int) -> str:
    return Meter[n] + str(of.x)


print(Meter[2], Unit[len(sys.argv)], Unit.made)
print(Box["abc", 4].x, Box.__class_getitem__(("a", 1)).x)
print(area(Box["z", 1], 7))

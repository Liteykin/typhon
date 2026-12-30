"""Descriptors from another file, made by a function or put on a method."""

import sys

import fields
from fields import Bound, positive


def repeat(self: "Room", count: int) -> str:
    return self.name * count


class Room:
    width = fields.Positive()
    height = positive()
    again = Bound(repeat)

    def __init__(self, name: str, width: float, height: float) -> None:
        self.name = name
        self.width = width
        self.height = height

    @Bound
    def shout(self, count: int) -> str:
        return self.name.upper() + "!" * count

    def area(self) -> float:
        return self.width * self.height


room = Room("hall", len(sys.argv) + 1.5, 3.0)
print(room.area(), room.again(2), room.shout(3))
run = room.shout
print(run(1), vars(room))
for value in [4.0, -1.0]:
    try:
        room.height = value
        print(room.height)
    except ValueError as error:
        print(error)

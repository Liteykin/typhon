"""Properties that somebody can delete."""

import sys


class Room:
    def __init__(self, size: int) -> None:
        self._size: int | None = size
        self.log: list[str] = []

    @property
    def size(self) -> int:
        if self._size is None:
            raise AttributeError("no size")
        return self._size

    @size.setter
    def size(self, value: int) -> None:
        self.log.append(f"set {value}")
        self._size = value

    @size.deleter
    def size(self) -> None:
        self.log.append("deleted")
        self._size = None

    @property
    def fixed(self) -> str:
        return "fixed"

    @fixed.deleter
    def fixed(self) -> None:
        raise ValueError(f"never {len(self.log)}")


class Hall(Room):
    pass


class Loud(Room):
    @property
    def size(self) -> int:
        return 1

    @size.setter
    def size(self, value: int) -> None:
        print("loud", value)

    @size.deleter
    def size(self) -> None:
        print("loud")


def rooms(count: int) -> list[Room]:
    return [Room(count), Hall(count + 1), Loud(5)]


for room in rooms(len(sys.argv)):
    print(room.size)
    del room.size
    try:
        print(room.size)
    except AttributeError as problem:
        print("gone:", problem)
    try:
        room.size = 7
    except AttributeError as problem:
        print(problem)
    print(room.size, room.log)
    try:
        del room.fixed
    except ValueError as problem:
        print(problem)
    print(hasattr(room, "size"))
    delattr(room, "size")
    print(hasattr(room, "size"), room.log)

name = "size" if len(sys.argv) < 5 else "fixed"
r = Room(3)
delattr(r, name)
print(r._size, r.log)

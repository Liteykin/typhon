"""Decorators of methods that put a descriptor into the class."""

import sys
from collections.abc import Callable


class Once[O, T]:
    """Calls the method for the first object only, and keeps its result."""

    def __init__(self, function: Callable[[O], T]) -> None:
        self.function = function
        self.found: list[T] = []
        self.name = ""

    def __set_name__(self, owner: type, name: str) -> None:
        self.name = owner.__name__ + "." + name

    def __get__(self, obj: O, owner: type) -> T:
        if not self.found:
            print("computing", self.name)
            self.found.append(self.function(obj))
        return self.found[0]


class Repeated:
    def __init__(self, count: int, *texts: str) -> None:
        self.count = count
        self.texts = list(texts)

    def __get__(self, obj: object, owner: type) -> str:
        return " ".join(self.texts * self.count)


class Method[O]:
    def __init__(self, function: Callable[[O, int], str]) -> None:
        self.function = function

    def __get__(self, obj: O, owner: type) -> Callable[[int], str]:
        return lambda count: "<" + self.function(obj, count) + ">"


class Room:
    title = Repeated(2, "a", "room")

    def __init__(self, name: str, width: int) -> None:
        self.name = name
        self.width = width

    @Once
    def area(self) -> int:
        """The first room decides."""
        return self.width * 10

    @Once
    def words(self) -> list[str]:
        return [self.name, str(self.area)]

    @Method
    def shout(self, count: int) -> str:
        return self.name.upper() + "!" * count


class Hall(Room):
    @Once
    def area(self) -> int:
        return self.width * 1000


rooms = [Room("kitchen", len(sys.argv)), Room("cellar", 7), Hall("hall", 3), Hall("gym", 4)]
for room in rooms:
    print(room.area, room.words, room.shout(2))
print(rooms[0].title, Hall.title)
shout = rooms[3].shout
print(shout(len(sys.argv)))

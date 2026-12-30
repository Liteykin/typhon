"""What a class knows about itself: `__name__`, `__qualname__`, `__module__` and `__doc__`."""

import enum
import sys
from collections import OrderedDict
from dataclasses import dataclass
from typing import Any, NamedTuple


class Animal:
    """An animal.

    It has a name.
        And legs.
    """

    legs = 4

    def __init__(self, name: str) -> None:
        self.name = name

    def about(self) -> str:
        return f"{self.__class__.__module__}.{self.__class__.__qualname__}: {self.__doc__!r}"

    @classmethod
    def told(cls) -> str:
        return f"{cls.__name__} {cls.__qualname__} {cls.__module__} {cls.__doc__!r}"

    class Leg:
        "One of them."

        class Toe:
            pass


class Dog(Animal):
    pass


class Cat(Animal):
    """It """ "purrs."


class Told:
    __doc__ = "Not at the start."
    __module__ = "somewhere"


class Below(Told):
    pass


class Box[T]:
    """Holds something."""

    def __init__(self, inside: T) -> None:
        self.inside = inside


@dataclass
class Point:
    """A place."""

    x: int


class Pair(NamedTuple):
    a: int
    b: str


class Color(enum.Enum):
    RED = 1


class Wrong(ValueError):
    """Something is wrong."""


class Worse(Wrong):
    pass


size = len(sys.argv)
animals = [Animal("a"), Dog("b"), Cat("c")]
for animal in animals:
    print(animal.about(), animal.__module__)
    print(type(animal).__name__, type(animal).__doc__)
    text = animal.__doc__
    print("nothing" if text is None else text.splitlines()[0])
print(Animal.told(), Dog.told(), Cat.told())
print(repr(Animal.__doc__), Dog.__doc__, Cat.__doc__.upper())
print(Animal.Leg.__qualname__, Animal.Leg.__name__, Animal.Leg.__doc__, Animal.Leg.Toe.__qualname__)
print(type(Animal.Leg.Toe()).__qualname__, Animal.Leg.Toe().__doc__)
print(Told.__doc__, Told().__doc__, Below.__doc__, Below().__doc__)
print(Told.__module__, Told().__module__, Below.__module__, Below().__module__)
print(Box.__doc__, Box(size).__doc__, Box("a").__class__.__qualname__, Box(1.5).__module__)
print(Point.__doc__, Point(size).__doc__, Pair.__doc__, Pair(1, "b").__doc__, Color.__doc__, Color.RED.__doc__)
print(int.__name__, str.__qualname__, list.__module__, dict.__qualname__)
print(OrderedDict.__name__, OrderedDict.__module__, type(OrderedDict[int, int]()).__qualname__)

for kind in [Animal, Dog, Cat]:
    print(kind.__name__, kind.__qualname__, kind.__module__, kind.__doc__ is None)


def fail(number: int) -> None:
    if number == 0:
        raise Wrong("a")
    if number == 1:
        raise Worse("b")
    if number == 2:
        raise KeyError("c")
    print(1 // (number - 3))


for number in range(size + 3):
    try:
        fail(number)
    except Exception as error:
        kind = type(error)
        print(f"{kind.__module__}.{kind.__qualname__}: {error.__doc__} {kind.__doc__ == error.__doc__}")

anything: list[Any] = [size, "a", None, 2.5, animals[1], [1], (1, 2), {1: 2}, Wrong("x"), Animal.Leg()]
for each in anything:
    print(type(each).__name__, type(each).__qualname__, type(each).__module__, type(each))
either: int | Animal | None = animals[2] if size < 5 else size
print(type(either).__qualname__, type(either).__module__, type(either), repr(type(either)), str(type(either)))
either = None if size < 5 else 3
print(type(either).__qualname__, type(either).__module__, f"{type(either)}")

# A class is a value like any other one, also where a place takes everything.
import sys
from abc import ABC, abstractmethod
from collections import Counter, deque
from decimal import Decimal
from enum import Enum
from pathlib import Path
from typing import Any, NamedTuple


class Animal:
    legs = 4

    def __init__(self, name: str = "nobody") -> None:
        self.name = name


class Dog(Animal):
    class Collar:
        size = 3


class Color(Enum):
    RED = 1
    BLUE = 2


class Point(NamedTuple):
    x: int
    y: int = 0


class Shape(ABC):
    @abstractmethod
    def area(self) -> int: ...


class Unit(Shape):
    def area(self) -> int:
        return 1


count = len(sys.argv)
names: list[Any] = [int, str, type(None), list, Animal, Dog, Dog.Collar, Color, Point, Shape, ValueError]
for kind in names:
    print(kind, kind.__name__, kind.__qualname__, kind.__module__, type(kind).__name__)
library: list[Any] = [Path, Counter, deque, Decimal]
print([kind.__name__ for kind in library])

# There is one object for each class.
first: Any = Animal if count > 0 else 5
second: Any = Dog if count > 0 else None
print(first is Animal, first is Dog, first == Animal, first != Dog, first is second, second is not Dog)
print(first in names, Unit in names, names.index(Dog), names.count(int), bool(first), first and 3)
print(f"{first} {second!r}", str(first), repr(second), "%s" % first, "{}".format(second))
print(isinstance(first, type), isinstance(first, int), callable(first), isinstance("a", type))

# Asking for a class that is only known while running.
values: list[Any] = [Animal(), Dog(), 5, True, "a", None, 2.5, Color.RED, Point(1), Unit(), KeyError("k")]
for kind in names:
    print(kind.__name__, [isinstance(value, kind) for value in values])
asked: list[Any] = [int, bool, Animal, Dog, Unit, KeyError]
for one in asked:
    print(one.__name__, [issubclass(one, other) for other in asked], issubclass(one, (Animal, Exception)))
pair: Any = (Animal, int)
print([isinstance(value, pair) for value in values], isinstance(values[1], pair[0]))
print([type(value) is int for value in values], [type(value) for value in values])


# Calls make objects, with the arguments that the class takes.
def make(kind: Any, *args: Any) -> Any:
    return kind(args[0]) if args else kind()


print(make(Dog).name, make(Dog, "Rex").name, make(int, "12") + 1, make(str, 5) + "0", make(list, "ab"), make(float))
print(Color(1), make(ValueError, "wrong"), repr(make(KeyError, "key")), make(Unit).area())
point: Any = Point
print(point(3), point(3, 4).y, point(y=1, x=2), point(7).x)
animal: Any = Animal
print(animal(name="Tom").name, animal("Kim").legs)
for text in ("7", "x"):
    try:
        print(make(int, text))
    except ValueError as error:
        print(error)


# Inside of other values, and through functions.
def pick(number: int) -> Any:
    return Animal if number else int


table: dict[str, Any] = {"a": Animal, "b": [int, 1, None], "c": (str, Dog)}
table["d"] = pick(count)
table.update(e=float)
print(table, table.get("z", bool), pick(0)("4"), pick(1)("Pia").name)
nested: Any = [Animal, (str, None), {"kind": int}]
print(nested, nested[1][0]("5"), nested[2]["kind"]("5"))
converters: dict[str, Any] = {"n": int, "x": float, "f": lambda text: text + "!"}
print({key: converters[key](text) for key, text in [("n", "3"), ("x", "2"), ("f", "a")]})
print(sorted(asked, key=lambda kind: kind.__name__))
thing: object = Dog
print(thing, thing is Dog, thing == Animal, isinstance(thing, type), isinstance(thing, Animal))


def show(value: object) -> str:
    return f"<{value}>"


print(show(Dog), show(int), show(5))
back: type[Animal] = names[5]
print(back is Dog, back("Ben").name, back.legs)

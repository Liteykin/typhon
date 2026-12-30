"""Classes in variables, lists and parameters, `cls` in class methods, and `__name__`."""

from __future__ import annotations

from abc import ABC, abstractmethod
from dataclasses import dataclass
from typing import ClassVar, Self


class Shape(ABC):
    sides: ClassVar[int] = 0
    made = 0

    def __init__(self, size: float) -> None:
        self.size = size
        Shape.made += 1

    @abstractmethod
    def area(self) -> float: ...

    @classmethod
    def unit(cls) -> Self:
        return cls(1.0)

    @classmethod
    def many(cls, count: int) -> list[Shape]:
        return [cls(float(i)) for i in range(count)]

    @classmethod
    def describe(cls) -> str:
        return f"{cls.__name__} has {cls.sides} sides, like {cls.word()}"

    @staticmethod
    def word() -> str:
        return "nothing"

    def bigger(self) -> Self:
        return type(self)(self.size + 1)

    def same_kind(self, other: Shape) -> bool:
        return type(self) is type(other)

    def __repr__(self) -> str:
        return f"{type(self).__name__}({self.size})"


class Square(Shape):
    sides = 4

    def area(self) -> float:
        return self.size**2

    @staticmethod
    def word() -> str:
        return "a box"

    @classmethod
    def describe(cls) -> str:
        return "square: " + super().describe()

    def corner(self) -> str:
        return "corner"


class Tile(Square):
    def area(self) -> float:
        return super().area() / 2


class Circle(Shape):
    def area(self) -> float:
        return 3.0 * self.size * self.size


print(Square.unit(), Tile.unit().corner(), Circle.unit().bigger().bigger(), Square.many(3))
print(Square.describe(), "|", Tile.describe(), "|", Circle.describe(), "|", Tile(1.0).describe())
print(Square(1.0).same_kind(Tile(1.0)), Square(1.0).same_kind(Square(2.0)), Shape.made)
try:
    print(Shape.unit())
except TypeError as e:
    print("TypeError:", e)

kinds: dict[str, type[Shape]] = {"square": Square, "circle": Circle}
kinds["tile"] = Tile
for name in sorted(kinds):
    kind = kinds[name]
    shape = kind(2.0)
    print(
        name,
        kind,
        kind.__name__,
        kind.sides,
        shape.area(),
        kind is Square,
        kind == type(shape),
        isinstance(shape, kind),
    )
print([k.__name__ for k in kinds.values()], Square in kinds.values(), Circle in [Square, Tile])


def pick(name: str) -> type[Shape] | None:
    return kinds.get(name)


found = pick("circle")
if found is not None:
    print(found(3.0), found)
print(pick("nothing"), pick("nothing") is None)


def build(kind: type[Shape], sizes: list[float]) -> list[Shape]:
    return [kind(size) for size in sizes]


print(build(Tile, [1.0, 2.0]), build(kinds["circle"], [5.0]))


@dataclass
class Point:
    x: int
    y: int = 0

    @classmethod
    def origin(cls) -> Point:
        return cls(0)

    @classmethod
    def parse(cls, text: str) -> Self:
        x, y = text.split(",")
        return cls(int(x), y=int(y))


print(Point.origin(), Point.parse("3,4"), type(Point(1)) is Point, type(Point(1)) == Point, type(Point(1)))


class Counter:
    total = 0

    def __init__(self) -> None:
        type(self).total += 1

    @classmethod
    def reset(cls) -> int:
        before = cls.total
        cls.total = 0
        return before


Counter()
Counter()
print(Counter.total, Counter.reset(), Counter.total)


def kind_of(value: int | str | Shape | None) -> str:
    if type(value) is int:
        return f"int {value + 1}"
    if type(value) is str:
        return "str " + value.upper()
    if type(value) is Square:
        return "square " + value.corner()
    if value is None:
        return "none"
    return "other " + type(value).__name__ if isinstance(value, Shape) else "?"


print(kind_of(1), kind_of("a"), kind_of(Square(1.0)), kind_of(Tile(1.0)), kind_of(None))
print(type(1) is int, type("") is str, type(1.5) == float, type([1]) is list, type(1) is not int, type((1, 2)) is tuple)


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __eq__(self, other: object) -> bool:
        if type(other) is not type(self):
            return NotImplemented
        return self.cents == other.cents

    def __hash__(self) -> int:
        return hash((type(self).__name__, self.cents))


print(Money(1) == Money(1), Money(1) == Money(2), Money(1) != Money(1), len({Money(1), Money(1)}))

errors: list[type[Exception]] = [ValueError, KeyError, ZeroDivisionError]
for error in errors:
    try:
        raise error("boom")
    except (ValueError, KeyError) as e:
        print("known", type(e) is error, repr(e), error)
    except Exception as e:
        print("other", type(e).__name__, isinstance(e, error))

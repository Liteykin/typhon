"""Bases that hear about each class below them."""

import sys
from typing import Any, ClassVar


class Shape:
    kinds: "dict[str, type[Shape]]" = {}
    sides: int

    def __init_subclass__(cls, /, sides: int = 0, *, name: str | None = None, **rest: Any) -> None:
        super().__init_subclass__(**rest)
        cls.sides = sides
        Shape.kinds[name or cls.__name__.lower()] = cls
        print("a shape:", cls.__name__, cls.sides)

    def text(self) -> str:
        return f"{type(self).__name__} with {self.sides} sides"


class Circle(Shape):
    pass


class Square(Shape, sides=4, name="sq"):
    """It has sides."""


class Small(Square, sides=2 * len(sys.argv) + 2):
    @classmethod
    def again(cls) -> None:
        super(Small, cls).__init_subclass__(sides=7)


for name, kind in Shape.kinds.items():
    print(name, kind().text())
Small.again()
print(Small.sides, Square.sides)


class Loud:
    made: ClassVar[list[str]] = []

    @classmethod
    def __init_subclass__(cls) -> None:
        cls.made.append(cls.__name__)


class Louder(Loud):
    def __init_subclass__(cls) -> None:
        super().__init_subclass__()
        print("louder", cls.__name__)


class Loudest(Louder): ...


print(Loud.made)


class Old:
    def __init__(self, x: int) -> None:
        self.x = x

    def show(self) -> str:
        return f"Old {self.x}"


class Older(Old):
    def __init__(self, x: int) -> None:
        super(Older, self).__init__(x + 1)

    def show(self) -> str:
        return super(Older, self).show() + "er"


class Oldest(Older):
    def show(self) -> str:
        return super(Older, self).show() + "est"


print(Older(1).show(), Oldest(2).show(), super(Oldest, Oldest(5)).show())

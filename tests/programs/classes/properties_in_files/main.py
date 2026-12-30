"""Properties of a class from another file."""

import sys
from functools import cached_property
from typing import Any, Protocol

import shapes
from shapes import Shape


class Square(Shape):
    def __init__(self, side: float) -> None:
        super().__init__([side] * 4)

    @cached_property
    def label(self) -> str:
        return "Square, " + super().label


class HasLabel(Protocol):
    @property
    def label(self) -> str: ...


def show(thing: HasLabel) -> None:
    print(thing.label)


def look(thing: Any) -> None:
    print(thing.label, thing.how_many, getattr(thing, "around"))


def either(thing: Shape | Square | None) -> str:
    return thing.label if thing else "nothing"


square = Square(len(sys.argv) + 1.5)
shape = shapes.Shape([1.0, 2.0, 3.5])
show(square)
show(shape)
look(square)
look(shape)
print(either(square), either(None))
del shape.how_many
print(shape.how_many, shape.around)
del shape.around
print(shape.around, shape.label)
for name in ["label", "around", "how_many", *sys.argv[1:]]:
    print(name, getattr(square, name), hasattr(shape, name))

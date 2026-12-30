"""The class of a class as a value, which is no other class that is built in."""

import enum
from abc import ABC
from typing import Any


class Color(enum.Enum):
    RED = 1


class Shape(ABC): ...


class Plain: ...


color: Any = Color
shape: Any = Shape
plain: Any = Plain
of_color, of_shape, of_plain = type(color), type(shape), type(plain)
print(of_color, of_shape, of_plain)
anything: Any = object
nothing: Any = type(None)
data: Any = bytes
print(of_color is anything, of_shape is anything, of_color is nothing, of_shape is nothing, of_shape is data)
print(of_color == anything, of_shape == nothing)
print(isinstance(color, of_color), isinstance(color, of_shape), isinstance(plain, of_color), isinstance(color, of_plain))
print(isinstance(3, of_color), isinstance(plain, of_shape), isinstance(Plain(), of_color), isinstance(None, of_shape))
print(issubclass(Plain, of_plain), isinstance(None, nothing), isinstance(3, anything))

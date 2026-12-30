"""Classes of a union that a `Literal` tells apart, also as an attribute that all objects share."""

from typing import Literal


class Circle:
    kind: Literal["circle"] = "circle"

    def __init__(self, radius: float) -> None:
        self.radius = radius


class Square:
    kind: Literal["square"] = "square"

    def __init__(self, side: float) -> None:
        self.side = side


def area(shape: Circle | Square) -> float:
    if shape.kind == "circle":
        return shape.radius * shape.radius * 3
    return shape.side**2


def raw(value: str, as_number: Literal[True, False]) -> int | str:
    return int(value) if as_number else value


print(area(Circle(2.0)), area(Square(1.5)), raw("5", True), raw("5", False))

"""Why a class doesn't fit a protocol."""

from enum import Enum
from typing import Any, Protocol, runtime_checkable


class Shape(Protocol):
    name: str

    def area(self) -> float: ...

    def scaled(self, by: float) -> "Shape": ...


class NoArea:
    def __init__(self) -> None:
        self.name = "x"

    def scaled(self, by: float) -> "NoArea":
        return self


class IntArea:
    def __init__(self) -> None:
        self.name = "x"

    def area(self) -> int:
        return 1

    def scaled(self, by: float) -> "IntArea":
        return self


class OtherName:
    def __init__(self) -> None:
        self.name = 1

    def area(self) -> float:
        return 1.0

    def scaled(self, by: float) -> "OtherName":
        return self


class OtherParam:
    def __init__(self) -> None:
        self.name = ""

    def area(self) -> float:
        return 1.0

    def scaled(self, factor: str) -> "OtherParam":
        return self


class OtherWord:
    def __init__(self) -> None:
        self.name = ""

    def area(self) -> float:
        return 1.0

    def scaled(self, factor: float) -> "OtherWord":
        return self


def show(shape: Shape) -> None:
    print(shape.area(), shape.scaled(by=2.0), shape.corners)


show(NoArea())
show(IntArea())
show(OtherName())
show(OtherParam())
show(3)
show(None)
Shape()
shapes: list[Shape] = [NoArea(), IntArea()]


class Missing(Shape):
    def area(self) -> float:
        return 1.0


show(Missing())


def check(x: Shape) -> bool:
    return isinstance(x, Shape)


@runtime_checkable
class HasSize(Protocol):
    @property
    def size(self) -> int: ...


class TextSize:
    size = "large"


print(isinstance(TextSize(), HasSize))


class Comparable(Protocol):
    def __lt__(self, other: Any) -> bool: ...


def smallest[T: Comparable](items: list[T]) -> T:
    return min(items)


smallest([NoArea()])
smallest([{"a": 1}])
some: Comparable = 1


class Handler(Protocol):
    def __call__(self, text: str, count: int = 1) -> str: ...


def twice(text: str, count: int = 1) -> str:
    return text * 2 * count


handler: Handler = twice


class Color(Enum):
    RED = 1

    @property
    def size(self) -> int:
        return 1


size: HasSize = Color.RED

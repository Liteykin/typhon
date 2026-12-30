"""A `TypedDict` with defaults, methods or keys twice, and its form as a call."""

from typing import NamedTuple, TypedDict


class Default(TypedDict):
    x: int = 5


class Method(TypedDict):
    x: int

    def f(self) -> int:
        return 1


class Twice(TypedDict):
    x: int
    x: str


class Generic[T](TypedDict):
    x: T


class Total(TypedDict, total=1):
    y: int


Called = TypedDict("Called", {"x": int})
Point = NamedTuple("Point", [("x", int)])

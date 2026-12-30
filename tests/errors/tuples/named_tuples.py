"""Wrong arguments, attributes and types for named tuples."""

import typing
from typing import NamedTuple


class Token(NamedTuple):
    kind: str
    text: str
    pos: int = 0

    def where(self) -> str:
        return f"{self.text} at {self.pos}"

    @property
    def length(self) -> int:
        return len(self.text)


class Vec(typing.NamedTuple):
    """A point."""

    x: float
    y: float

    def __add__(self, other: "Vec") -> "Vec":  # type: ignore[override]
        return Vec(self.x + other.x, self.y + other.y)

    def __mul__(self, by: float) -> "Vec":  # type: ignore[override]
        return Vec(self.x * by, self.y * by)

    def __neg__(self) -> "Vec":
        return Vec(-self.x, -self.y)

    def __str__(self) -> str:
        return f"<{self.x} {self.y}>"

    @classmethod
    def zero(cls) -> "Vec":
        return Vec(0.0, 0.0)


class Pair[T](NamedTuple):
    first: T
    second: list[T]


class Node(NamedTuple):
    name: str
    next: "Node | None" = None


def takes(t: tuple[str, str, int]) -> str:
    return t[0] + str(t[2])


def gives(n: int) -> tuple[float, float]:
    return Vec(float(n), 2.0)


def total(xs: tuple[float, ...]) -> float:
    return sum(xs)


def area(width: float, height: float) -> float:
    return width * height


token = Token("name", "abc")
print(takes(token), gives(3), total(Vec(1.5, 2.5)))
a, b = token
x: tuple[int, int] = token
token.kind = "x"
print(token[3], token + 1, token.foo, token == 3)


class Odd(NamedTuple):
    x: int


class More(Token):
    y: int

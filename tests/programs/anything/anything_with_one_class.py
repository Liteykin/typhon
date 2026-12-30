"""`+` with an `Any` for numbers and for one class with `__add__`."""

from typing import Any


class Vec:
    def __init__(self, x: int) -> None:
        self.x = x

    def __add__(self, other: "Vec") -> "Vec":
        return Vec(self.x + other.x)

    def __repr__(self) -> str:
        return f"Vec({self.x})"


def add(a: Any, b: Any) -> Any:
    return a + b


print(add(Vec(1), Vec(2)))
print(add(1, 2))

"""A class with all kinds of properties."""

import functools
from functools import cached_property as kept


class Shape:
    def __init__(self, sides: list[float]) -> None:
        self.sides = sides

    @kept
    def around(self) -> float:
        print("adding up", len(self.sides), "sides")
        return sum(self.sides)

    @functools.cached_property
    def label(self) -> str:
        return f"{type(self).__name__} of {self.around}"

    def _get(self) -> int:
        return len(self.sides)

    def _delete(self) -> None:
        self.sides.pop()

    how_many = property(_get, None, _delete)

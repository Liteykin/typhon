"""Enums from another file, by their names and through the module."""

import shapes
from enum import Enum
from shapes import Box, Side, Size, Unit, flip


class Suit(Enum):
    CLUBS = "♣"
    HEARTS = "♥"

    @property
    def is_red(self) -> bool:
        return self is Suit.HEARTS

    def __str__(self) -> str:
        return self.value

    def __repr__(self) -> str:
        return f"Suit({self.name})"


print(Side.LEFT, shapes.Side.RIGHT, flip(), flip(Side.RIGHT, twice=True), Box(), Box(Side.RIGHT, Size.LARGE))
print(Size.LARGE > Size.SMALL, Size.LARGE.value, Size(20), Unit.CM.value, Unit.KM.value, [u.name for u in Unit])
print([s for s in shapes.Side], shapes.Side["LEFT"], len(shapes.Side), shapes.Side(2))
print(Suit.HEARTS, [Suit.CLUBS], Suit.HEARTS.is_red, f"{Suit.CLUBS}{Suit.HEARTS!r}")

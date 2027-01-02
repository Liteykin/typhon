"""Members of two enums, or objects of two data classes, that look alike but aren't equal."""

import sys
from dataclasses import dataclass
from enum import Enum

n = len(sys.argv)


class Suit(Enum):
    HEARTS = "h"


class Color(Enum):
    RED = "h"
    BLUE = "b"


@dataclass(frozen=True)
class Size:
    n: int


@dataclass(frozen=True)
class Weight:
    n: int


def suit(i: int) -> Suit | str:
    return Suit.HEARTS if i else "a"


def color(i: int) -> Color | str:
    return Color.RED if i else "a"


def size(i: int) -> Size | int:
    return Size(i) if i else 0


def weight(i: int) -> Weight | int:
    return Weight(i) if i else 0


colors: list[Color | str] = [Color.RED, "b"]
names: set[Color | str] = {Color.RED, "b"}
numbers: dict[Color | str, int] = {Color.RED: 1, "b": 2}
weights: list[Weight | int] = [Weight(n), 5]
for i in range(2):
    print(suit(i) in colors, color(i) in colors, suit(i) in names, color(i) in names, suit(i) in numbers)
    print(suit(i) == color(i), suit(i) != color(i), (suit(i), 1) == (color(i), 1), suit(i) in (color(i), 1))
    print(size(i) in weights, weight(i) in weights, weights.count(weight(i)), size(i) == weight(i))
    print(size(i) in {weight(1): 2}, weight(i) in {weight(1): 2}, size(i) in {weight(0), weight(1)})

looks: list[Color | Size] = [Color.RED, Size(n)]
print(Color.RED in looks, Color.BLUE in looks, Size(1) in looks, Size(0) in looks, looks.index(Size(1)))


def pick(i: int) -> Suit | Color | Size | Weight:
    return (Suit.HEARTS, Color.RED, Size(1), Weight(1))[i]


for i in range(4):
    print([pick(i) == pick(k) for k in range(4)], [pick(i) in [pick(k)] for k in range(4)])

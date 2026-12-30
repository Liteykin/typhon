"""Several members of a class on one line, with a `;` between them."""

import enum
from dataclasses import KW_ONLY, dataclass
from typing import ClassVar, NamedTuple, TypedDict

x = 5


@dataclass
class Point:
    x: int; y: int = 2
    _: KW_ONLY; name: str = "p"; unit: ClassVar[str] = "m";

    def __str__(self) -> str: text = f"{self.x}{self.unit}"; return text


class Color(enum.Enum):
    RED = 1; GREEN = 2
    BLUE = enum.auto()


class Size(enum.IntEnum): SMALL = 1; LARGE = 10


class Pair(NamedTuple):
    first: int; second: str = "b"


class Movie(TypedDict):
    name: str; year: int


class Box:
    """A box."""; x = 1; z: int = 3
    pass; w = "w"

    def __init__(self) -> None:
        self.items = [1]

    def size(self) -> int:
        return len(self.items)

    __len__ = size; count = size
    __hash__ = None; last = 9


class Small: x = 7; y = 8


class Idle: pass; ...;


print(Point(1), Point(1, 3, name="q"), Point.unit)
print(list(Color), Size.LARGE + 1, [size.name for size in Size])
print(Pair(1), Pair(1, "c").second)
movie: Movie = {"name": "Alien", "year": 1979}
print(movie)
print(Box.__doc__, Box.x, Box.z, Box.w, len(Box()), Box().count(), Box.last, x)
print(Small.x, Small.y, x, Idle.__doc__)

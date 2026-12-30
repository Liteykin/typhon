# A name can belong to a class in an `Any`, to an object, and to something of the library.
from dataclasses import dataclass, field
from datetime import date
from enum import Enum
from pathlib import Path
from typing import Any, NamedTuple


class Plugin:
    name = "plugin"

    def __init__(self, text: str = "") -> None:
        self.text = text


class Loud(Plugin):
    name = "loud"


class Point(NamedTuple):
    name: str
    total: int = 0

    def size(self) -> int:
        return len(self.name)


class Color(Enum):
    RED = 1
    BLUE = 2


@dataclass
class Item:
    price: float
    tags: list[str] = field(default_factory=list)


class Year:
    year = 1999


things: list[Any] = [Plugin, Loud("a"), Point("p"), Path("a/b.txt")]
print([thing.name for thing in things])
years: list[Any] = [Year, Year(), date(2020, 1, 2)]
print([thing.year for thing in years])
point: Any = Point
print(point("abc", 5).size(), point("ab").total, point("ab")[0], [point("q", 1), 2])
item: Any = Item
print(item(2.5), item(price=1.0, tags=["a"]).tags, item(3.5).price, item(1.0) == Item(1.0))
color: Any = Color
print(color.RED, color.BLUE.value, color(2).name, color.RED is Color.RED)

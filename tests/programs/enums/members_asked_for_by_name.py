"""`getattr` and `hasattr` know the members of an enum."""

from enum import Enum


class Color(Enum):
    RED = 1


def paint() -> None:
    Color = "blue"
    print(Color)


paint()
print(getattr(Color, "RED"), hasattr(Color, "BLUE"), getattr(Color.RED, "value"))
print(hasattr(Color.RED, "nam"), getattr(Color, "GREEN", None))

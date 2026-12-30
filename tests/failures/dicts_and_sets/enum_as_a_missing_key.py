"""An uncaught `KeyError` for a member of an enum."""

import enum


class Color(enum.Enum):
    RED = 1
    BLUE = 2


names = {Color.RED: "red"}
print(names[Color.RED])
print(names[Color.BLUE])

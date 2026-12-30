"""`super()._missing_` finds nothing."""

from enum import Enum


class Color(Enum):
    RED = 1

    @classmethod
    def _missing_(cls, value: object) -> "Color | None":
        print("missing", value)
        return super()._missing_(value)


print(Color(1))
try:
    Color(5)
except ValueError as e:
    print(e)

"""`_missing_` that returns something that isn't a member."""

import sys
from enum import Enum


class Color(Enum):
    RED = 1

    @classmethod
    def _missing_(cls, value: object) -> object:
        return "red" if value == 2 else None


class Other(Enum):
    A = 1

    @classmethod
    def _missing_(cls, value: object) -> object:
        return Color.RED


for n in (3, 2):
    try:
        print(Color(n))
    except (ValueError, TypeError) as e:
        print(type(e).__name__, e)
try:
    print(Other(2))
except (ValueError, TypeError) as e:
    print(type(e).__name__, e)

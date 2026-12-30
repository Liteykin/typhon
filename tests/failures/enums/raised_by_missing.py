"""`_missing_` raises something itself."""

import sys
from enum import Enum


class Color(Enum):
    RED = 1

    @classmethod
    def _missing_(cls, value: object) -> "Color":
        raise ValueError(f"no {value}")


print(Color(1))
print(Color(len(sys.argv) + 1))

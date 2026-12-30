"""A value without a flag, found by the usual `_missing_`."""

import sys
from enum import Flag


class Perm(Flag):
    R = 1
    W = 2

    @classmethod
    def _missing_(cls, value: object) -> "Perm":
        if value == "x":
            raise KeyError(value)
        return super()._missing_(value)


print(Perm(3))
print(Perm(7 + len(sys.argv)))

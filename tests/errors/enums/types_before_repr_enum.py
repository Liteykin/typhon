"""`ReprEnum` with a type before it that isn't supported, and with none."""

from enum import ReprEnum


class Weight(float, ReprEnum):
    LIGHT = 1.5


class Never(ReprEnum):
    pass


print(Weight.LIGHT)

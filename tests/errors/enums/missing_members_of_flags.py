"""`_missing_` of a flag also gets the numbers that `|` makes."""

from enum import Flag


class Perm(Flag):
    R = 1
    W = 2

    @classmethod
    def _missing_(cls, value: str) -> "Perm":
        return cls[value]


print(Perm("R"), Perm.R | Perm.W)

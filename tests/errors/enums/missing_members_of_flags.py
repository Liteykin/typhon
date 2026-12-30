"""`_missing_` of a flag."""

from enum import Flag


class Bits(Flag):
    A = 1

    @classmethod
    def _missing_(cls, value: object) -> "Bits":
        return cls.A


print(Bits(8))

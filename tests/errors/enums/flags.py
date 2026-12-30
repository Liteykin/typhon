"""What doesn't work with a flag, or not yet."""

import os
from enum import EJECT
from enum import Flag, IntFlag, auto, unique


@unique
class Twice(Flag):
    A = 1
    B = 2
    C = 1


@unique
class Later(Flag):
    A = os.O_CREAT


class Gives(Flag, boundary=EJECT):
    A = 1


class After(IntFlag):
    A = os.O_CREAT
    B = auto()


class Below(IntFlag):
    A = os.O_CREAT
    B = ~1


class Pairs(Flag):
    A = 1, "one"


class Whole(int, Flag):
    A = 1


class Missing(Flag):
    A = 1

    @classmethod
    def _missing_(cls, value: object) -> "Missing":
        return cls.A


class Other(Flag, limit=3):
    A = 1


class Big(IntFlag):
    A = 1 << 62
    B = auto()

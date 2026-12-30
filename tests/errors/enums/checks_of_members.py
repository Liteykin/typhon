"""What `verify` finds in the members of an enum, and what it isn't for."""

from enum import CONTINUOUS, NAMED_FLAGS, UNIQUE, Enum, Flag, verify


@verify(UNIQUE)
class Twice(Enum):
    A = 1
    B = 1


@verify(CONTINUOUS)
class Gap(Enum):
    A = 1
    B = 7


@verify(UNIQUE, CONTINUOUS)
class Bits(Flag):
    A = 1
    B = 8


@verify(NAMED_FLAGS)
class Named(Flag):
    A = 1
    B = 6


@verify(CONTINUOUS)
class Words(Enum):
    A = "a"
    B = "b"


@verify(1)
class Number(Enum):
    A = 1


@verify(UNIQUE)
class Plain:
    pass

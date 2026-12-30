"""Bases of enums that aren't supported yet."""

from enum import Enum, Flag, IntEnum


class Named:
    @property
    def name(self) -> str:
        return "x"


class Bits(Flag):
    def tell(self) -> str:
        return "bits"


class Color(Named, Enum):
    RED = 1

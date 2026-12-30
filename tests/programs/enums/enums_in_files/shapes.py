from __future__ import annotations

from dataclasses import dataclass, field
from enum import Enum, IntEnum, StrEnum, auto

BASE = 10


class Side(Enum):
    LEFT = auto()
    RIGHT = auto()

    def other(self) -> Side:
        return Side.LEFT if self is Side.RIGHT else Side.RIGHT


class Size(IntEnum):
    SMALL = BASE
    LARGE = BASE * 2


class Unit(Enum):
    _value_: float
    CM = 0.01
    M = 1.0
    KM = float(BASE * 100)


@dataclass
class Box:
    side: Side = Side.LEFT
    size: Size = Size.SMALL
    seen: list[Side] = field(default_factory=lambda: [Side.RIGHT])


def flip(side: Side = Side.LEFT, *, twice: bool = False) -> Side:
    return side if twice else side.other()

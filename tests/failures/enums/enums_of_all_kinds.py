"""Enums with much code of their own."""

import json
import sys
from enum import Enum, IntEnum, IntFlag, Flag, StrEnum, auto


class Level(IntEnum):
    LOW = 1
    HIGH = 5

    def __lt__(self, other: object) -> bool:
        return isinstance(other, Level) and self.value > other.value

    @classmethod
    def _missing_(cls, value: object) -> "Level | None":
        return cls.HIGH if isinstance(value, int) and value > 5 else None


class Planet(Enum):
    EARTH = (5.976e24, 6.37814e6)
    MARS = (6.421e23, 3.3972e6)

    def __init__(self, mass: float, radius: float) -> None:
        self.mass = mass
        self.radius = radius

    @property
    def gravity(self) -> float:
        return 6.67300e-11 * self.mass / (self.radius * self.radius)


class Perm(Flag):
    R = auto()
    W = auto()
    ALL = R | W

    def names(self) -> list[str]:
        return [p.name for p in self if p.name]

    @classmethod
    def _missing_(cls, value: object) -> "Perm":
        if isinstance(value, str):
            result = cls(0)
            for letter in value:
                result |= cls[letter]
            return result
        raise ValueError(f"no permission {value!r}")


Color = StrEnum("Color", "RED GREEN")
n = len(sys.argv)
print(sorted(Level), max(Level), Level(n + 9), Level.LOW < Level.HIGH)
print({p.name: round(p.gravity, 2) for p in Planet}, Planet.MARS.value)
print(Perm.ALL.names(), json.dumps({"level": Level.HIGH, "color": Color.RED, "all": list(Level)}))
for text in ["RW", "R"]:
    print(Perm(text))

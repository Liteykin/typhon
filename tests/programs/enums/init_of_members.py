"""The parts of a tuple go to the `__init__` of an enum."""

import math
from enum import Enum


class Planet(Enum):
    MERCURY = (3.303e+23, 2.4397e6)
    EARTH = (5.976e+24, 6.37814e6)

    def __init__(self, mass: float, radius: float) -> None:
        self.mass = mass
        self.radius = radius

    @property
    def surface_gravity(self) -> float:
        G = 6.67300E-11
        return G * self.mass / (self.radius * self.radius)


print(Planet.EARTH.value, Planet.EARTH.mass, Planet.EARTH.surface_gravity, Planet((3.303e+23, 2.4397e6)), repr(Planet.EARTH))
for p in Planet:
    print(p, p.radius, p.name)


class Status(Enum):
    OK = 200, "fine"
    BAD = 400, "bad"

    def __init__(self, code: int, text: str) -> None:
        self.code = code
        self.text = text

    @classmethod
    def of(cls, code: int) -> "Status":
        for s in cls:
            if s.code == code:
                return s
        raise ValueError(code)


print(Status.of(400).text, Status.OK is Status((200, "fine")))


class One(Enum):
    A = "a"

    def __init__(self, text: str) -> None:
        self.double = text * 2


print(One.A.double, One("a"))

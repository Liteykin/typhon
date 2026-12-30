"""A data class below a class whose own `__init__` sets something."""

from dataclasses import dataclass


class Base:
    def __init__(self) -> None:
        self.size = 1


@dataclass
class Below(Base):
    name: str


@dataclass
class First:
    x: int


class Second(First):
    def __init__(self) -> None:
        First.__init__(self, 5)
        self.y = 1


@dataclass
class Third(Second):
    z: int


print(Below("a").size, Third(1, 2).z)

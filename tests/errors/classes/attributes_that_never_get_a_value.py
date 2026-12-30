"""Attributes that a class declares, and that nothing sets."""

from dataclasses import dataclass


class Point:
    x: int
    y: int

    def __init__(self) -> None:
        self.x = 1


class Base:
    size: int


class Child(Base):
    def __init__(self) -> None:
        self.name = "a"


@dataclass
class Data(Base):
    color: str


print(Point().y)
print(Child().size)
print(Data("red").size)

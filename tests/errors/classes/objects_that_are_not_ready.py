"""Classes whose constructors don't fit to their bases or to their fields."""

from dataclasses import dataclass


class Base:
    def __init__(self, size: int) -> None:
        self.size = size


@dataclass
class Named(Base):
    name: str


class Strict:
    def __init__(self) -> None:
        super().__init__(5)


class Slots:
    x: int
    y: int
    __slots__ = ("x", "y")
    __match_args__ = ("x", "z")


class Text(str):
    def __init__(self, text: str, size: int) -> None:
        self.size = size


def look(slots: Slots) -> None:
    match slots:
        case Slots(1, 2):
            print("found")


named = Named(5)
print(named.name, named.size)
print(Text("a", 1))
Strict()

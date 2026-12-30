"""What an `__init__` sets can change, and belongs to one member."""

import sys
from enum import Enum, IntEnum, auto


class Shape(Enum):
    sides: int
    CIRCLE = "circle", 0
    SQUARE = "square", 4
    BOX = "square", 4

    def __init__(self, label: str, sides: int) -> None:
        self.label = label
        self.sides = sides
        self.seen: list[int] = []
        self.note = None if sides else "round"
        self._half = sides // 2

    def see(self, n: int) -> int:
        self.seen.append(n)
        self.sides += 1
        return len(self.seen)

    def __str__(self) -> str:
        return f"{self.label}/{self.sides}/{self._half}"

    @classmethod
    def with_sides(cls, n: int) -> "Shape":
        for shape in cls:
            if shape.sides == n:
                return shape
        raise ValueError(n)


n = len(sys.argv)
s = Shape.SQUARE if n else Shape.CIRCLE
print(s, s is Shape.BOX, Shape.BOX.name, Shape.CIRCLE.note, s.note)
print(s.see(3), s.see(4), Shape.SQUARE.seen, Shape.CIRCLE.seen, s.sides, Shape(("square", 4)))
Shape.CIRCLE.label = "ring"
print([str(shape) for shape in Shape], Shape.with_sides(6).name)


class Code(Enum):
    A = 1
    B = 2

    def __init__(self, number: int) -> None:
        super().__init__()
        self.text = f"{self.name}={self.value * number}"
        print("made", self.text)


print(Code.A.text, Code.B.text, Code(2).text, {c: c.text for c in Code})


class Level(IntEnum):
    LOW = 1
    HIGH = 5

    def __init__(self, value: int) -> None:
        self.double = value * 2


print(Level.LOW.double + Level.HIGH, max(Level).double)


class Auto(Enum):
    X = auto()
    Y = auto()

    def __init__(self, n: int) -> None:
        self.square = n * n


print([a.square for a in Auto])
match s:
    case Shape.SQUARE:
        print("square")
    case _:
        print("other")


class Later(Enum):
    _value_: tuple[int, str]
    P = (len(sys.argv), "p" * n)
    Q = (n + 7, "q")

    def __init__(self, count: int, text: str = "x", *rest: int) -> None:
        self.count, self.text = count, text
        self.rest = rest


print(Later.P.count, Later.Q.text, Later.P.value, Later.Q.rest)

"""All ways to give the members, and the options of such a call."""

import enum
import json
import sys
from enum import CONFORM, Enum, Flag, IntEnum, IntFlag, StrEnum


def paint(color: "Color") -> str:
    match color:
        case Color.RED:
            return "warm"
        case Color.BLUE | Color.GREEN:
            return "cold"


Color = enum.Enum("Color", """
    RED GREEN
    BLUE
""")
Unit = enum.IntEnum(value="Unit", names="CM M KM", module=__name__, qualname="Unit")
Animal = Enum(
    "Animal",
    {
        "CAT": ("cat", len(sys.argv)),
        "DOG": ("dog", 4),
    },
)
Alias = Enum("Alias", [("A", 1), ("B", 1), ["C", 2]])
Num = Enum("Num", ("ONE", "TWO"), type=int, start=10)
Text = Enum("Text", [("X", "x"), ("Y", "yy")], type=str)
Mode = IntFlag("Mode", "R W X", start=4)
Loose = Flag("Loose", "A B", boundary=CONFORM)
Mixed = Enum("Mixed", {"N": None, "S": "s", "F": 1.5, "T": (1, 2)})


class Holder:
    def __init__(self, color: Color) -> None:
        self.color = color

    def all(self) -> list[Color]:
        return [color for color in Color if color is not self.color]


n = len(sys.argv)
c = Color.GREEN if n else Color.RED
print([paint(x) for x in Color], paint(c), Holder(c).all(), Color["BLUE"], len(Color), Color.RED in Color)
print(Unit.KM * n, Unit(2), sorted(Unit, reverse=True), json.dumps({"u": Unit.M}), Unit.CM < 2)
print(Alias.B is Alias.A, list(Alias), Alias.B.name, Animal.DOG.value, Animal(("dog", 4)))
print(Num.ONE, Num.ONE + 1, Num.TWO == 11, isinstance(Num.ONE, int), Text.Y, Text.Y == "yy", Text.Y.upper(), len(Text.Y))
print(Mode.R | Mode.X, Mode.W.value, int(Mode.X), Mode.R in Mode.R | Mode.W, Loose(7), Loose.A | Loose.B)
print(list(Mixed), Mixed(None), Mixed(1.5).name)
print(isinstance(c, Color), isinstance(c, Enum), type(c) is Color, Color.__name__, {Color.RED: 1}, repr(Color), c == Color.GREEN)
print({name: member.value for name, member in Color.__members__.items()})
try:
    Color(9)
except ValueError as error:
    print(error)
try:
    Color["PINK"]
except KeyError as error:
    print(error)

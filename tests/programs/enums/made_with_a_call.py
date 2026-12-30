"""Enums that a call makes, instead of a class."""

from enum import Enum, IntEnum, StrEnum, Flag

Color = Enum("Color", "RED GREEN BLUE")
Size = IntEnum("Size", ["S", "M"])
Word = Enum("Word", {"A": "a", "B": "b"})
Pair = Enum("Pair", [("X", 1), ("Y", 2)])
Comma = Enum("Comma", "a, b,c")
Text = StrEnum("Text", ["Up", "DOWN"])
print(Color.RED, Color(2), list(Color), Size.M + 1, Word.A.value, Pair["Y"], list(Comma), list(Text))
Start = Enum("Start", "A B", start=5)
print(list(Start))
P = Flag("P", "R W X")
print(P.R | P.X)

"""What can't be in a call that makes an enum."""

import sys
from enum import Enum, Flag, IntEnum, unique

names = ["A", "B"]
A1 = Enum("A1", names)
A2 = Enum("Other", "A B")
A3 = Enum("A3", "A A")
A4 = Enum("A4", ["A", ("B", 2)])
A5 = Enum("A5", "a-b")
A6 = Enum("A6", "class")
A7 = Enum("A7", "")
A8 = Enum("A8")
A9 = Enum("A9", [(n, n) for n in names])
B1 = Enum("B1", "A B", module="m")
B2 = Enum("B2", "A B", start=len(sys.argv))
B3 = Enum("B3", "A", "B")
B4 = Enum("B4", "_a")
B5 = Enum("B5", ["A", "B"], type=bytes)


def f() -> None:
    C = Enum("C", "A B")


print(Enum("D", "A B"))
B6 = Enum("B6", f"A {names[0]}")
B7 = Enum("B7", ("A"))

"""`print` with `file=` asks `__str__`, which prints something by itself."""

import sys
from typing import TextIO


class Item:
    def __init__(self, name: str) -> None:
        self.name = name

    def __str__(self) -> str:
        return f"<{self.name}>"


class Loud:
    def __str__(self) -> str:
        print("asked")
        return f"loud {1 + 1}"


def show(out: TextIO) -> None:
    print(Item("a"), Item("b"), sep=str(Item("-")), file=out)
    print(Loud(), [Item("x").name], Loud(), end=".\n", file=out)


show(sys.stdout)
print(Item("a"), 1, Item("c"), file=sys.stdout)
print(Loud(), "and", Loud())

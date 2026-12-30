"""A member of a `StrEnum` and an own text say how a value is aligned."""
from enum import IntEnum, StrEnum


class Align(StrEnum):
    LEFT = "<"
    RIGHT = ">"


class Size(IntEnum):
    SMALL = 4
    LARGE = 8


def cell(text: str, align: Align, size: Size) -> str:
    return f"[{text:{align}{size}}]"


for align in Align:
    for size in Size:
        print(cell("ab", align, size), f"{1.5:{align}{size}.2f}", f"{7:*{align}{size}}", format("x", align + "3"))
maybe: Align | None = Align.RIGHT
if maybe:
    print(f"{'ab':{maybe}5}|", f"{'ab':{maybe.value}5}|", f"{'ab':{maybe!s}5}|")

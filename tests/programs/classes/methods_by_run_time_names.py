"""Methods and functions among the values that names from the command line find."""

import sys
from typing import Any


class Called:
    def __call__(self) -> int:
        return 1


def run() -> int:
    return 2


def has(thing: Any, name: str) -> bool:
    return hasattr(thing, name)


things: list[Any] = [Called(), run, 3]
name = "__name__" if len(sys.argv) < 9 else "x"
for thing in things:
    print(has(thing, name), has(thing, "__call__"), callable(thing))


class Room:
    def __init__(self) -> None:
        self.width = 1.5

    def area(self) -> float:
        return self.width * 2


def read(thing: Any, name: str) -> Any:
    return getattr(thing, name, "nothing")


for name in ["width", "area", "height"]:
    found = read(Room(), name if len(sys.argv) < 9 else "x")
    print(found() if callable(found) else found)

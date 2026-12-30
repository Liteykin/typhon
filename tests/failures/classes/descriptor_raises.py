"""An error in a descriptor that nobody catches."""

import sys
from typing import Any


class Checked:
    def __set_name__(self, owner: type, name: str) -> None:
        self.name = name

    def __get__(self, obj: Any, owner: type) -> int:
        value: int = obj.__dict__[self.name]
        return value

    def __set__(self, obj: Any, value: int) -> None:
        if value > 5:
            raise ValueError(f"{self.name} is too large: {value}")
        obj.__dict__[self.name] = value


class Thing:
    size = Checked()

    def __init__(self, size: int) -> None:
        self.size = size


thing = Thing(3)
print(thing.size)
thing.size = len(sys.argv) + 1
print(thing.size)
print(Thing(len(sys.argv) + 7).size)

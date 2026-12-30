"""`__setattr__` and `__delattr__` that refuse, or that look at the value."""

import sys
from typing import Any


class Frozen:
    def __init__(self, x: int, y: str) -> None:
        object.__setattr__(self, "x", x)
        object.__setattr__(self, "y", y)

    x: int
    y: str

    def __setattr__(self, name: str, value: object) -> None:
        raise AttributeError(f"can't set {name}")

    def __delattr__(self, name: str) -> None:
        raise AttributeError(f"can't delete {name}")

    def __repr__(self) -> str:
        return f"Frozen({self.x}, {self.y!r})"


f = Frozen(len(sys.argv), "a")
print(f)
try:
    f.x = 5
except AttributeError as error:
    print(error)
try:
    del f.y
except AttributeError as error:
    print(error)
try:
    setattr(f, "y", "b")
except AttributeError as error:
    print(error)
try:
    f.x += 1
except AttributeError as error:
    print(error)
print(f)


class Typed:
    def __init__(self, size: int, name: str) -> None:
        self.size = size
        self.name = name

    def __setattr__(self, name: str, value: Any) -> None:
        if name == "size" and isinstance(value, int) and value < 0:
            raise ValueError("negative")
        super().__setattr__(name, value)


t = Typed(3, "t")
t.size += 4
print(t.size, t.name)
try:
    t.size = -1
except ValueError as error:
    print(error, t.size)
for word in ["size", "name"]:
    setattr(t, word, 9 if word == "size" else "nine")
print(t.size, t.name)
t.size = 2**70
print(t.size)

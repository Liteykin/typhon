"""The members of an enum stay as they are."""

from enum import Enum


class Color(Enum):
    RED = 1


def change(name: str) -> None:
    setattr(Color.RED, name, 1)
    delattr(Color.RED, name)


change("a")

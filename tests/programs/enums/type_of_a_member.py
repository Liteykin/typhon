"""Finds a member by its value from the class of another one, and nothing else needs that."""

from enum import Enum


class Color(Enum):
    RED = 1
    GREEN = 2


class Shop:
    def __init__(self, color: Color) -> None:
        self.color = color

    def of(self, name: str) -> Color:
        return type(self.color)[name]

    def next(self) -> Color:
        return type(self.color)(self.color.value + 1)


print(Shop(Color.RED).of("GREEN"), Shop(Color.RED).next())

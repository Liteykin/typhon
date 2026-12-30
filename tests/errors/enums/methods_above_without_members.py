"""An enum without members gives its methods to the ones below."""

from enum import Enum


class Base(Enum):
    def show(self) -> str:
        return super().__str__()

    def __str__(self) -> str:
        return super().__str__() + "!"


class Color(Base):
    RED = 1

    def show(self) -> str:
        return "the color " + super().show()


print(Color.RED, Color.RED.show())

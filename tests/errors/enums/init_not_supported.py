"""What an `__init__` of an enum can't do yet."""

from enum import Enum, Flag, IntEnum


class Few(Enum):
    A = 1, 2
    B = 3

    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y


class Wrong(Enum):
    A = "a", 2

    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y


class Uses(Enum):
    A = 1

    def __init__(self, x: int) -> None:
        self.x = self.twice(x)

    def twice(self, x: int) -> int:
        return x * 2


class Sets(Enum):
    A = 1

    def __init__(self, x: int) -> None:
        self._value_ = x + 1


class Same(Enum):
    A = 1
    B = 1

    def __init__(self, x: int) -> None:
        self.text = self.name


class F(Flag):
    A = 1

    def __init__(self, x: int) -> None:
        self.x = x


class Open(Enum):
    def __init__(self, x: int) -> None:
        self.x = x


class Taken(Enum):
    A = 1

    def __init__(self, x: int) -> None:
        self.x = x

    def x(self) -> int:
        return 1


class Lazy(Enum):
    A = 1

    def __init__(self, x: int) -> None:
        self.show = lambda: self.name

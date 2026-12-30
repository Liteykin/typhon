"""`super().__init__` where it can't be called, or not like this."""

from dataclasses import dataclass


class Number(int):
    def __init__(self, x: int) -> None:
        super().__init__(x)


class Plain:
    def __init__(self) -> None:
        self.x = 1

    def again(self) -> None:
        self.x = 2


class Again(Plain):
    def again(self) -> None:
        super().__init__()


@dataclass
class Left:
    x: int


@dataclass
class Right:
    y: int


class Both(Left, Right):
    def __init__(self) -> None:
        super().__init__(5)
        self.y = 5


print(Number(5), Again().x, Both().x)

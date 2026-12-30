from enum import Enum, IntEnum, auto


class Color(Enum):
    RED = 1
    BLUE = (1, 2)
    GREEN = "g"

    def show(self) -> str:
        return self.name.lower()


class Level(IntEnum):
    LOW = auto()
    HIGH = auto()

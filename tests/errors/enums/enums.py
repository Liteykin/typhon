"""Members that don't exist or can't be changed, and comparisons that are always false."""

from enum import Enum, IntEnum, StrEnum, auto, unique


class Color(Enum):
    RED = 1
    GREEN = 2


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Status(StrEnum):
    ON = auto()


class More(Color):
    BLUE = 3


def takes(n: int) -> int:
    return n


def name(c: Color) -> str:
    if c is Color.RED:
        return "red"


takes(Level.LOW)
takes(Color.RED)
n: int = Level.LOW if n else Level.HIGH
s: str = Status.ON
print(Color.BLUE)
print(Color.RED + 1)
print(Color.RED < Color.GREEN)
print(Color.RED == 1)
print(Color("x"))
print(Color[1])
c = Color.RED
c.value = 5
print(Color.RED is Level.LOW)
xs: list[int] = [Level.LOW]


def f(Color: int) -> int:
    return Color + 1


def of(level: Level) -> str:
    match level:
        case Level.LOW:
            return "low"


print(Color.REDD, 5 == Color.GREEN)

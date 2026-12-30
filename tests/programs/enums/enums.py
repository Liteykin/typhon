"""What an `Enum` can do: `auto`, aliases, methods, properties, and members found by value and name."""

from enum import Enum, IntEnum, StrEnum, auto, unique


class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3
    CRIMSON = 1


@unique
class Shape(Enum):
    CIRCLE = auto()
    SQUARE = auto()
    TRIANGLE = auto()

    def corners(self) -> int:
        if self is Shape.CIRCLE:
            return 0
        if self == Shape.SQUARE:
            return 4
        return 3

    @property
    def is_round(self) -> bool:
        return self is Shape.CIRCLE

    @classmethod
    def first(cls) -> "Shape":
        return Shape.CIRCLE


class Level(Enum):
    LOW = "low"
    HIGH = "high"


class Planet(Enum):
    MERCURY = (3.3e23, 2.4e6)
    EARTH = (5.9e24, 6.3e6)

    def gravity(self) -> float:
        mass, radius = self.value
        return 6.67e-11 * mass / (radius * radius)


c = Color.RED
print(c, repr(c), c.name, c.value, f"{c}", [c, Color.GREEN], (c,), {c: 1})
print(Color.CRIMSON is Color.RED, Color.CRIMSON, Color.RED == Color.GREEN, c != Color.BLUE)
print(Shape.TRIANGLE.corners(), Shape.SQUARE.corners(), Shape.CIRCLE.is_round, Shape.first())
for s in Shape:
    print(s, s.value, s.corners())
print([x.name for x in Color], len(Color), list(Shape))
print(Color(2), Color["BLUE"], Level("low"), Level.HIGH.value.upper())
try:
    print(Color(7))
except ValueError as e:
    print(e)
try:
    print(Level("no"))
except ValueError as e:
    print(e)
try:
    print(Color["PINK"])
except KeyError as e:
    print(e)
print(round(Planet.EARTH.gravity(), 2), Planet.EARTH)
counts: dict[Color, int] = {}
for x in [Color.RED, Color.BLUE, Color.CRIMSON]:
    counts[x] = counts.get(x, 0) + 1
print(counts, Color.RED in counts, Color.GREEN in counts, {Color.RED, Color.CRIMSON} == {Color.RED})


def mix(a: Color, b: Color) -> str:
    match a, b:
        case Color.RED, Color.GREEN:
            return "brown"
        case Color.BLUE, _:
            return "blue-ish"
        case _:
            return "?"


print(mix(Color.RED, Color.GREEN), mix(Color.BLUE, Color.RED), mix(Color.GREEN, Color.GREEN))


def name(level: Level) -> str:
    match level:
        case Level.LOW:
            return "l"
        case Level.HIGH:
            return "h"


print(name(Level.LOW), name(Level.HIGH))
maybe: Color | None = None
print(maybe is None, maybe == Color.RED)
maybe = Color.GREEN
print(maybe, maybe is Color.GREEN)
print(sorted(Color, key=lambda c: -c.value), Color.RED in Color, max(Color, key=lambda c: c.value))

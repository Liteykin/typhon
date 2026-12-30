"""Which enum a value is a member of."""

from enum import Enum


class Base(Enum):
    pass


class Color(Base):
    RED = 1


class Planet(Base):
    EARTH = "earth"


class Access(Enum):
    READ = 1


def kind(value: object) -> str:
    if isinstance(value, Color):
        return "color"
    if isinstance(value, Base):
        return "base"
    if isinstance(value, Enum):
        return "enum"
    return "other"


print([kind(x) for x in [Color.RED, Planet.EARTH, Access.READ, 5]])
print(kind(Color.RED), kind(Planet.EARTH), kind(Access.READ), kind(5))
xs = [Color.RED, Planet.EARTH, Access.READ]
print([isinstance(x, Color) for x in xs], [isinstance(x, Base) for x in xs])
ys = [Color.RED, Planet.EARTH, Access.READ, 5]
print([isinstance(x, Color) for x in ys], [isinstance(x, Base) for x in ys])


def one(value: Color | Planet | int) -> str:
    return "color" if isinstance(value, Color) else "planet" if isinstance(value, Planet) else "int"


print(one(Color.RED), one(Planet.EARTH), one(3))


def two(value: Base | int) -> str:
    return "color" if isinstance(value, Color) else "planet" if isinstance(value, Planet) else "int"


print(two(Color.RED), two(Planet.EARTH), two(3))


def three(value: Color | Access | int) -> str:
    return "color" if isinstance(value, Color) else "acc" if isinstance(value, Access) else "int"


print(three(Color.RED), three(Access.READ), three(3))

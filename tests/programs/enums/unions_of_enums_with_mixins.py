"""Members of several enums that share a mixin."""

from enum import Enum, IntEnum


class Mixin:
    def hi(self) -> str:
        return "hi"


class Color(Mixin, Enum):
    RED = 1
    BLUE = 2


class Access(Mixin, Enum):
    READ = 1


class Num(Mixin, IntEnum):
    ONE = 1


def three(value: Color | Access | Num | int | None) -> str:
    if value is None:
        return "none"
    if isinstance(value, Color):
        return "color" + value.hi()
    if isinstance(value, Num):
        return "num" + str(value + 1)
    return "acc" if isinstance(value, Access) else "int"


print(three(Access.READ), three(Color.RED), three(3), three(None), three(Num.ONE))


def m(value: Color | Access) -> str:
    match value:
        case Color.RED:
            return "red"
        case Color.BLUE:
            return "blue"
        case Access.READ:
            return "read"
    return "?"


print(m(Color.RED), m(Color.BLUE), m(Access.READ))
xs: list[Color | Access | Num] = [Color.RED, Access.READ, Num.ONE]
print(xs, [x.name for x in xs], [x.value for x in xs], [x.hi() for x in xs], Color.RED in xs, Color.BLUE in xs)
print({Color.RED: 1, Access.READ: 2, Num.ONE: 3}, {x: 1 for x in xs}[Num.ONE])

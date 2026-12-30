"""A base that says which type the values have."""

from enum import Enum, Flag, auto


class Base(Enum):
    _value_: int

    def double(self) -> int:
        return self._value_ * 2


class Color(Base):
    RED = 1
    BLUE = 2


print(Color.RED.double(), Color.BLUE.value + 1)


def show(x: Flag) -> str:
    return f"{x} {x.value} {x.name}"


class P(Flag):
    A = auto()
    B = auto()


print(show(P.A | P.B), show(P.A))

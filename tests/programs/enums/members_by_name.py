"""`__members__` has the names of all members."""

import sys
from enum import Enum, Flag, StrEnum


class Color(Enum):
    RED = 1
    BLUE = 2
    CRIMSON = 1

    @classmethod
    def names(cls) -> list[str]:
        return [name.lower() for name in cls.__members__]

    @classmethod
    def parse(cls, text: str) -> "Color":
        if text.upper() in cls.__members__:
            return cls.__members__[text.upper()]
        raise ValueError(f"{text!r} is none of {', '.join(cls.__members__)}")


class Bits(Flag):
    R = 1
    W = 2
    RW = 3


class Kind(StrEnum):
    A = "a"


class Base(Enum):
    @classmethod
    def all(cls) -> dict[str, object]:
        return {name: member.value for name, member in cls.__members__.items()}


class One(Base):
    X = 1.5
    Y = "y"


for k, v in Color.__members__.items():
    print(k, v)
for k in Bits.__members__:
    print(k)
for name, bit in Bits.__members__.items():
    print(name, bit, bit.value)
d = dict(Color.__members__)
d["NEW"] = Color.RED
print(d, dict(Kind.__members__), {**Color.__members__}, len(Color.__members__))
print(Color.names(), Color.parse("blue"), One.all(), Base.all())
print(Color.__members__, str(Bits.__members__), f"{Kind.__members__}")
try:
    Color.parse(sys.argv[0][:0] + "x")
except ValueError as error:
    print(error)

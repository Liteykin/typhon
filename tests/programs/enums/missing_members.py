"""An enum can say itself what an unknown value stands for."""

import sys
from enum import Enum, IntEnum, StrEnum


class Color(StrEnum):
    RED = "red"
    BLUE = "blue"

    @classmethod
    def _missing_(cls, value: object) -> "Color | None":
        if isinstance(value, str):
            for member in cls:
                if member.value == value.lower():
                    return member
        return None


class Status(IntEnum):
    OK = 200
    UNKNOWN = -1

    @classmethod
    def _missing_(cls, value: object) -> "Status":
        print("asked for", value)
        return cls.UNKNOWN


class Strict(Enum):
    A = 1
    B = "two"

    @classmethod
    def _missing_(cls, value: object) -> "Strict":
        raise KeyError(f"no {value!r} here")


class Lower(StrEnum):
    @classmethod
    def _missing_(cls, value: object) -> Lower | None:
        return next((m for m in cls if m.value == str(value).lower()), None)


class Mode(Lower):
    READ = "read"
    WRITE = "write"


class Upper(Lower):
    READ = "read"


print(Color("RED"), Color("blue"), Mode("WRITE"), Upper("rEaD"), Status(200), Status(404 + len(sys.argv)))
for text in ["Red", "green"]:
    try:
        print(repr(Color(text)))
    except ValueError as error:
        print(type(error).__name__, error)
try:
    print(Mode("x"))
except ValueError as error:
    print(error)
try:
    print(Strict(3))
except KeyError as error:
    print("key", error)
print(Strict("two"), Strict(1))
print(list(map(Color, ["RED", "BLUE"])))

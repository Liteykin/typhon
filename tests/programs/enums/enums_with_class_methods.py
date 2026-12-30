"""Class methods of enums."""
import sys
from enum import Enum, IntEnum, Flag

class C(Enum):
    RED = 1
    BLUE = 2

    @classmethod
    def first(cls) -> "C":
        return cls.RED

    @classmethod
    def all(cls) -> "list[C]":
        return [c for c in cls]

    @classmethod
    def of(cls, n: int, m: str) -> "C":
        return cls(n) if n > 0 else cls[m]

    @classmethod
    def names(cls) -> str:
        def inner(c: C) -> bool:
            return c in cls
        return f"{cls.__name__} {len(cls)} {list(cls)} {[c.name for c in cls if inner(c)]} {cls.first()}"

    @classmethod
    def seek(cls, name: str) -> "C | None":
        for member in cls:
            if member.name == name:
                return member
        return None

class Other:
    RED = 5

    @classmethod
    def red(cls) -> int:
        return cls.RED

print(C.first(), C.all(), C.of(len(sys.argv), ""), C.of(0, "BLUE"), C.names(), C.RED.names(), C.seek("BLUE"), C.seek("X"), Other.red())
print(C, repr(C), str(C), len(C), max([len(member.name) for member in C]))

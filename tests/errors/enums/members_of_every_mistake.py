"""Members with names, values and methods that an enum can't have here."""

from enum import Enum, IntEnum, StrEnum, auto


class Named(Enum):
    __size__ = 5
    A = 1


class Shown(str, Enum):
    A = "a"
    B = auto()


class Asked(Enum):
    A = 1

    @classmethod
    def _missing_(cls, value: object) -> "Asked":
        return super()._missing_(value)


class Read(IntEnum):
    A = 1

    @staticmethod
    def nothing() -> int:
        return self.A


print(getattr(Read.A, "other"))
print(Read.__members__.pop("A"))
del Read.__members__["A"]

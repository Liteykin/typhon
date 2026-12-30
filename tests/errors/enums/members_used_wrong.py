"""Members and `__members__` in ways that an enum doesn't allow."""

from enum import Enum, IntEnum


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

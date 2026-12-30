"""`_missing_` with other types."""

from enum import Enum


class Color(Enum):
    RED = 1

    @classmethod
    def _missing_(cls, value: object) -> str:
        return "red"


class Text(Enum):
    A = "a"

    @classmethod
    def _missing_(cls, value: str) -> "Text | None":
        return cls.A if value.lower() == "a" else None


print(Color(2), Text(3), Text("A"))

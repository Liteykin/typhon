"""`_generate_next_value_` with sums, texts and numbers below zero."""

from enum import Enum, IntEnum, auto


class Below(IntEnum):
    @staticmethod
    def _generate_next_value_(name: str, start: int, count: int, last_values: list[int]) -> int:
        """Counts down."""
        return 0 - 2**count - start

    A = auto()
    B = auto()


class Said(Enum):
    @staticmethod
    def _generate_next_value_(name: str, start: int, count: int, last_values: list[str]) -> str:
        return "say: " + name.replace("_", " ").title() + str(count) + f"{count}{name}."

    HELLO_YOU = auto()
    BYE = auto()


class After(Enum):
    A = -5
    B = auto()
    C = "text"
    D = -7


class Same(Enum):
    A = auto()
    B = A
    C = auto()


print([(each.name, each.value) for each in Below], [(each.name, each.value) for each in Said])
print([(each.name, each.value) for each in After], [(each.name, each.value) for each in Same])

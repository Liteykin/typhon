"""Values that a `_generate_next_value_` only knows once it runs."""

from enum import Enum, auto


class Nothing(Enum):
    def _generate_next_value_(name: str, start: int, count: int, last_values: list[str]) -> None:
        pass

    A = auto()


class Printed(Enum):
    @staticmethod
    def _generate_next_value_(name: str, start: int, count: int, last_values: list[str]) -> str:
        return name.center(count)

    A = auto()


class Named(Enum):
    @staticmethod
    def _generate_next_value_(name: str, start: int, count: int, last_values: list[str]) -> str:
        return name.replace("a", count=1, new="b")

    A = auto()


class Large(Enum):
    @staticmethod
    def _generate_next_value_(name: str, start: int, count: int, last_values: list[int]) -> int:
        return 10 ** (count + 30)

    A = auto()


class Halves(Enum):
    @staticmethod
    def _generate_next_value_(name: str, start: int, count: int, last_values: list[float]) -> float:
        return count / 2

    A = auto()

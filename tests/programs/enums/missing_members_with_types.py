"""`_missing_` with every kind of type for its result."""

from enum import Enum
from typing import Any, Self, Optional


class A(Enum):
    X = 1

    @classmethod
    def _missing_(cls, value: object) -> Self:
        return cls.X


class B(Enum):
    X = 1

    @classmethod
    def _missing_(cls, value: object) -> Optional["B"]:
        return None


class C(Enum):
    X = 1

    @classmethod
    def _missing_(cls, value: Any) -> Any:
        return cls.X if value else 5


class D(Enum):
    X = 1

    @classmethod
    def _missing_(cls, value: int) -> "D | int":
        return cls.X if value else 5


class E(Enum):
    X = 1

    @classmethod
    def _missing_(cls, value: object) -> None:
        print("no", value)


print(A(5), C(5), D(5))
try:
    print(B(0))
except ValueError as e:
    print(e)
try:
    print(C(0))
except TypeError as e:
    print(e)
try:
    print(D(0))
except TypeError as e:
    print(e)
try:
    print(E(0))
except ValueError as e:
    print(e)

"""`doctest` finds nothing in what data classes, enums, protocols and named tuples add by themselves."""

import doctest, enum
from dataclasses import dataclass
from typing import NamedTuple, TypedDict, Protocol
import sys

LATER: int = 3
if len(sys.argv) > 5:
    more: int = 4


@dataclass
class D:
    x: int
    y: str = "a"

    def __hidden(self) -> int:
        "Doc"
        return 3

    @property
    def prop(self) -> int:
        "Doc"
        return 3


@dataclass(frozen=True)
class Fr:
    x: int


@dataclass(order=True, eq=True)
class O:
    x: int


@dataclass(slots=True)
class Sl:
    x: int


@dataclass(eq=False)
class Ne:
    x: int


@dataclass(frozen=True, order=True)
class Fo:
    x: int


class N(NamedTuple):
    x: int


class T(TypedDict):
    x: int


class E(enum.Enum):
    A = 1


class P(Protocol):
    def __f(self) -> int: ...


class _Q:
    z: int

    def __init__(self) -> None:
        self.z: int = 3

    def __f(self) -> int:
        return 3


class __R:
    def __f(self) -> int:
        return 3


def f() -> None:
    q: int = 3


doctest.testmod(verbose=True)

"""Data classes that can change, below those that can't, and the other way round."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Fixed:
    a: int


@dataclass
class Open(Fixed):
    b: int


@dataclass
class Free:
    a: int


@dataclass(frozen=True)
class Closed(Free):
    b: int


print(Open(1, 2), Closed(1, 2))

"""A `NamedTuple` and data classes with type parameters, made with and without saying the types."""

from dataclasses import dataclass
from typing import NamedTuple


class Pair[T](NamedTuple):
    first: T
    second: T

    def turned(self) -> "Pair[T]":
        return Pair(self.second, self.first)


@dataclass
class Box[T]:
    value: T

    def again(self) -> "Box[T]":
        return Box(self.value)


@dataclass
class Deep[T](Box[list[T]]):
    other: T


print(Pair(1, 2).turned(), Pair[str]("a", "b"), Pair(first=2.5, second=1.5).second)
print(Box("a").again(), Deep([1], 2).again(), Deep[int](value=[], other=1))

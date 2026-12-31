"""An object of a class based on a built-in type, or the member of a `StrEnum`, has its own class as its type."""

from enum import Enum, IntEnum, StrEnum
from typing import Any, NamedTuple


class Word(StrEnum):
    SMALL = "small"


class Old(str, Enum):
    SMALL = "small"


class Size(IntEnum):
    ONE = 1


class Pair(NamedTuple):
    left: int
    right: int


class Number(int):
    pass


class Row(list[int]):
    pass


class Map(dict[str, int]):
    pass


class Line(tuple[int, ...]):
    pass


def text(value: str | Word | Old) -> None:
    print(isinstance(value, str), type(value) is str, type(value) == str, type(value) is not str, type(value) is Word)


def number(value: int | bool | Size | Number) -> None:
    print(isinstance(value, int), type(value) is int, type(value) is bool, type(value) is Size)


def pair(value: tuple[int, int] | Pair) -> None:
    print(isinstance(value, tuple), type(value) is tuple, type(value) is Pair)


def rows(value: list[int] | Row | dict[str, int] | Map) -> None:
    print(isinstance(value, (list, dict)), type(value) is list, type(value) is dict, type(value) is Row)


def anything(value: Any) -> None:
    print(type(value) is str, type(value) is int, type(value) is tuple, type(value) is list, type(value) is dict)


text("small")
text(Word.SMALL)
text(Old.SMALL)
number(1)
number(True)
number(Size.ONE)
number(Number(1))
pair((1, 2))
pair(Pair(1, 2))
rows([1])
rows(Row([1]))
rows({"a": 1})
rows(Map(a=1))
values: list[Any] = ["a", Word.SMALL, 1, Size.ONE, Number(1), (1, 2), Pair(1, 2), Line((1, 2)), [1], Row([1]), Map(a=1)]
for value in values:
    anything(value)

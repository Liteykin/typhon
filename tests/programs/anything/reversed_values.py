"""`reversed` with values that are an `Any`: all that have a way back, and errors for the others."""

from collections import OrderedDict, deque
from collections.abc import Iterator
from dataclasses import dataclass
from enum import Enum
from typing import Any, NamedTuple


class Point(NamedTuple):
    x: int
    y: str


class ByPlace:
    def __len__(self) -> int:
        return 3

    def __getitem__(self, at: int) -> int:
        return at * 10


class OnlyForwards:
    def __iter__(self) -> Iterator[int]:
        return iter([1])


class Names(list[str]):
    pass


@dataclass
class Data:
    x: int


class Color(Enum):
    RED = 1


def show(x: Any) -> None:
    try:
        print(type(x).__name__, end=" ")
        for item in reversed(x):
            print(item, end=" ")
        print(list(reversed(x)), [item for item in reversed(x)])
    except TypeError as error:
        print(error)


def first(x: Any) -> Any:
    return next(iter(reversed(x)))


def pairs(x: Any) -> None:
    print(list(enumerate(reversed(x))), list(zip(reversed(x), x)))


xs: list[Any] = [
    [1, "a", None], (1, 2), "abc", {"a": 1, "b": 2}, range(5), range(9, 0, -2), OrderedDict([("x", 1), ("y", 2)]),
    deque([1, 2, 3]), Point(1, "p"), ByPlace(), OnlyForwards(), Names(["n", "m"]), Data(1), Color.RED, 5, 2.5, None,
    True, {1, 2}, frozenset([1]), {"k": 3}.keys(), {"k": 3, "l": 4}.values(), {"k": 3, "l": 4}.items(), [], (), "", {},
    range(0),
]
for x in xs:
    show(x)
print(first([1, 2]), first(range(3)), first("xy"))
pairs([1, 2])
pairs(range(3))

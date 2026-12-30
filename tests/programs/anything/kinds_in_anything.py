"""An `Any` that gets functions, named tuples and the parts of tuples."""

import sys
from typing import Any, NamedTuple


class Point:
    def __repr__(self) -> str:
        return "Point"


class Key(NamedTuple):
    owner: Any
    number: int


def number_of(point: Point) -> int:
    return len(repr(point))


def is_empty(value: Any) -> bool:
    return value is None


def show(first: Any, second: Any = None) -> None:
    print(first, second)


def show_all(*items: Any) -> None:
    print(items)


def pair() -> tuple[bytes, float]:
    return b"a", 1.5


def perhaps(count: int) -> tuple[bytearray | None, set[int]]:
    return bytearray(b"q") if count else None, {count}


def is_tuple(value: Any) -> bool:
    return isinstance(value, tuple)


def is_pair(value: Point | Key | int) -> bool:
    return isinstance(value, tuple)


print(is_empty(Point()), is_empty(number_of), is_empty(None))
show(*pair())
show(Point())
show(*perhaps(len(sys.argv)))
show(*perhaps(0))
show_all(*pair())
show_all(*[True, False], 3)
print(is_tuple(Key(Point(), 1)), is_tuple(("a", 2)), is_tuple([1]), is_tuple(Point()))
print(is_pair(Key(1, 2)), is_pair(Point()), is_pair(5))

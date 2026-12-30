"""A function that promises a value needs one for every case."""

from enum import Enum


class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3
    PINK = 4
    GRAY = 5
    BLACK = 6


def number(color: Color) -> int:
    match color:
        case Color.RED:
            return 1


def either(color: Color) -> int:
    match color:
        case Color.RED | Color.GREEN:
            return 1


def size(value: int | str) -> int:
    if isinstance(value, int):
        return 1
    elif isinstance(value, str):
        print("a text")


def all_kinds(value: int | str | list[int]) -> int:
    if isinstance(value, int):
        return 1
    elif isinstance(value, str):
        return 2
    elif isinstance(value, list):
        return 3

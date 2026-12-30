"""Functions that return for some members of an enum only."""

from enum import Enum


class Color(Enum):
    RED = 1
    BLUE = 2


def with_guards(color: Color) -> int:
    match color:
        case Color.RED if color.value > 5:
            return 1
        case Color.BLUE if color.value > 5:
            return 1


def with_if(color: Color) -> int:
    if color is Color.RED:
        return 1


def with_match(color: Color) -> int:
    match color:
        case Color.RED:
            return 1

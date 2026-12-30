"""What `assert_never` still gets, if that is a lot."""

from enum import Enum
from typing import Literal, assert_never


class Day(Enum):
    MONDAY = 1
    TUESDAY = 2
    WEDNESDAY = 3
    THURSDAY = 4
    FRIDAY = 5
    SATURDAY = 6
    SUNDAY = 7


def number(x: Literal[1, 2, 3, 4, 5, 6, 7]) -> int:
    if x == 1:
        return 5
    assert_never(x)


def text(day: Day) -> str:
    match day:
        case Day.MONDAY:
            return "no"
    assert_never(day)


def size(x: int | str | list[int] | dict[str, int] | set[int] | bytes) -> int:
    if isinstance(x, int):
        return x
    assert_never(x)


def is_free(day: Day) -> bool:
    match day:
        case Day.SATURDAY:
            return True


def none(x: int | None) -> int:
    if x == 5:
        return 5
    assert_never(x)


print(number(1), text(Day.MONDAY), size(1), is_free(Day.SUNDAY), none(5))

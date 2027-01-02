"""A `Flag` with computed or imported values alongside `Enum`/`Flag` used as types."""

import enum
import stat
from enum import Enum, Flag


def describe(item: Enum) -> str:
    return f"{item.name}:{item.value}"


def is_flag(item: object) -> bool:
    return isinstance(item, Flag)


class Rights(Flag, boundary=enum.FlagBoundary.CONFORM):
    USER = stat.S_IRUSR | 0
    GROUP = stat.S_IRGRP
    SPECIAL = 1
    ALL = USER | GROUP | SPECIAL


print(describe(Rights.USER), describe(Rights.SPECIAL), is_flag(Rights.ALL), Rights.GROUP in Rights.ALL)

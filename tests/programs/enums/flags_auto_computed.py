"""Flag auto values follow the highest bit of earlier members, each computed once."""

import enum
import os
import stat
from enum import Flag, IntFlag, auto


def initial() -> int:
    print("first value")
    return 40


class Bits(Flag):
    HIGH = initial()
    ALSO = 2
    NEXT = auto()
    LAST = auto()


class Access(IntFlag):
    READ = os.O_CREAT
    WRITE = auto()


class Rights(Flag, boundary=enum.FlagBoundary.CONFORM):
    USER = stat.S_IRUSR | 0
    GROUP = stat.S_IRGRP
    SPECIAL = enum.auto()
    ALL = USER | GROUP | SPECIAL


class Empty(IntFlag):
    NONE = len([])
    FIRST = auto()


print(Bits.HIGH.value, Bits.NEXT.value, Bits.LAST.value)
print(Access.READ.value, Access.WRITE.value, Empty.FIRST.value)
print(Rights.USER.value, Rights.SPECIAL.value, Rights.ALL.value, Rights.GROUP in Rights.ALL)

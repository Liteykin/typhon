"""Members of flags whose values come from others."""

import enum


class Right(enum.Flag):
    READ = 1
    WRITE = 2
    BOTH = READ ^ 3
    RUN = 9 % 5


class Mode(enum.IntFlag):
    FIRST = enum.auto()
    NONE = not FIRST
    SECOND = 3 - 1


print(Right.BOTH, Right.RUN, Right.READ ^ Right.WRITE, Right.RUN | Right.READ)
print(Mode.FIRST, Mode.NONE, Mode.SECOND, Mode.FIRST | Mode.SECOND)

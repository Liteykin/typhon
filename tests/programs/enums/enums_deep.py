"""A member that stands for its value where nothing is put in place of calls any more."""

from enum import IntEnum


class Level(IntEnum):
    LOW = 1
    HIGH = 2


def f0(level: Level) -> int:
    return level + 1


def f1(level: Level) -> int:
    return f0(level) * 2


def f2(level: Level) -> int:
    return f1(level) * 2


def f3(level: Level) -> int:
    return f2(level) * 2


def f4(level: Level) -> int:
    return f3(level) * 2


def f5(level: Level) -> int:
    return f4(level) * 2


def f6(level: Level) -> int:
    return f5(level) * 2


def f7(level: Level) -> int:
    return f6(level) * 2


def f8(level: Level) -> int:
    return f7(level) * 2


def f9(level: Level) -> int:
    return f8(level) * 2


def f10(level: Level) -> int:
    return f9(level) * 2


def f11(level: Level) -> int:
    return f10(level) * 2


print(f11(Level.LOW), f11(Level.HIGH))

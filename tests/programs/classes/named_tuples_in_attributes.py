"""Items and slices of a `NamedTuple` that is an attribute, or that could be `None`."""

import sys
from enum import StrEnum
from typing import NamedTuple


class Version(NamedTuple):
    major: int
    minor: int
    level: str


class Name(StrEnum):
    FIRST = "first"


class Program:
    def __init__(self, count: int) -> None:
        self.version = Version(3, count, "final")
        self.before: Version | None = None if count > 5 else Version(2, 7, "old")
        self.name = Name.FIRST


def show(program: Program) -> None:
    print(program.version[0], program.version[-1], program.version[:2], program.version[1:])
    print(program.name[0], program.name[1:3])
    if program.before is not None:
        print(program.before[0], program.before[:2])
    before = program.before
    if before is not None:
        print(before[1], before[::2])
    if program.version[:2] >= (3, 1) and program.version[0] < 4:
        print("new", "%d.%d" % program.version[:2])


for count in (len(sys.argv), 6):
    show(Program(count))

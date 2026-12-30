"""Flags in functions, classes and collections, with values that have to be computed."""

import enum
import operator
import os
import stat
import sys
from dataclasses import dataclass, field
from enum import Flag, IntFlag
from functools import reduce
from typing import Any

SHIFT = len(sys.argv) + 3


class Mode(IntFlag):
    READ = os.O_RDONLY
    WRITE = os.O_WRONLY
    CREATE = os.O_CREAT
    BOTH = WRITE | CREATE
    MORE = 1 << (SHIFT + 30)


class Rights(enum.Flag, boundary=enum.FlagBoundary.CONFORM):
    USER = stat.S_IRUSR | 0
    GROUP = stat.S_IRGRP
    SPECIAL = 1
    ALL = USER | GROUP | SPECIAL


class Named:
    def label(self) -> str:
        return f"<<{self}>>"


class Style(Named, Flag):
    BOLD = enum.auto()
    ITALIC = enum.auto()

    def __str__(self) -> str:
        return "+".join(part.name.lower() for part in self if part.name) or "plain"

    @classmethod
    def everything(cls) -> "Style":
        return cls.BOLD | cls.ITALIC

    @staticmethod
    def parse(text: str) -> "Style":
        found = Style(0)
        for word in text.split():
            found |= Style[word.upper()]
        return found


@dataclass
class Text:
    content: str
    style: Style = Style.BOLD
    modes: list[Mode] = field(default_factory=list)
    rights: Rights | None = None

    class Side(Flag):
        LEFT = 1
        RIGHT = 2
        BOTH = LEFT | RIGHT

    side: Side = Side.LEFT


def join(flags: list[Style]) -> Style:
    return reduce(operator.or_, flags, Style(0))


def merged[T](a: T, b: T) -> bool:
    return a == b


def anything(value: Any) -> str:
    return f"{value!r} {bool(value)}"


print([repr(mode) for mode in Mode], repr(Mode.BOTH), repr(Mode(Mode.WRITE | 1 << 60)), Mode.BOTH.name, ~Mode.WRITE & 3)
print(repr(Mode.MORE), len(Mode), Mode["CREATE"] == os.O_CREAT, Mode.WRITE in Mode.BOTH, repr(Mode(0)))
print(list(Rights), Rights.ALL, Rights(-1), ~Rights.USER, Rights(4096 | 1), Rights.USER | Rights.GROUP)
print(Style.BOLD.label(), Style.everything().label(), Style.parse("bold italic"), join([Style.ITALIC, Style.BOLD]))
print(repr(join([])), join([]), Style.parse("italic") | Style.BOLD == Style.everything())
text = Text("a", Style.BOLD | Style.ITALIC, [Mode.WRITE, Mode.CREATE | Mode.WRITE])
text.style &= Style.ITALIC
text.modes[0] |= 2
text.side |= Text.Side.RIGHT
print(text, text.side is Text.Side.BOTH, text.rights is None)
text.rights = Rights.GROUP
if text.rights and Rights.GROUP in text.rights:
    print(text.rights.name, merged(text.style, Style.ITALIC))
print(anything(Style.BOLD), anything(Style(0)), anything(Mode.WRITE | Mode.CREATE))
print(sorted(Mode, reverse=True)[0].name, sorted(Style, key=lambda style: -style.value), sorted([Mode.CREATE, Mode.WRITE]))
print(isinstance(text.style, Style), isinstance(text.modes[0], int), any(style in text.style for style in Style))
table: dict[Style, list[str]] = {style: [style.name or ""] for style in Style}
table.setdefault(Style.everything(), []).append("all")
print(table[Style.BOLD | Style.ITALIC], [style.value for style in table], *Style, sep=" / ")
values: list[Any] = [Mode.WRITE, Style.BOLD, 3]
print(values, values[0] | values[2], values[0] | Mode.CREATE, values[1] | Style.ITALIC, values[0] + 1, 2 | values[0])
print(~values[0] & 7, ~values[1], len(values[1]), Style.BOLD in values, values[0] == 1)
print(Mode, Rights, repr(Style), str(Text.Side), "kinds: " + str(Style))

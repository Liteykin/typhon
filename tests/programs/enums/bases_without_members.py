"""Enums without members, as a base and as a type."""

import json
import sys
from dataclasses import dataclass
from enum import Enum, Flag, IntEnum, StrEnum
from typing import Protocol, Self


class Described(Enum):
    def describe(self) -> str:
        return f"{self.name.title()} is {self.value!r}"

    def same(self, other: Enum) -> bool:
        return self is other

    @property
    def short(self) -> str:
        return self.name[0]

    @classmethod
    def first(cls) -> Self:
        return next(iter(cls))

    @classmethod
    def count(cls) -> int:
        return len(cls)

    @staticmethod
    def note() -> str:
        return "note"

    def letters(self) -> list[str]:
        return sorted({c for c in self.name.lower() if (lambda x: x.isalpha())(c)})


class Color(Described):
    RED = 1
    GREEN = 2


class Planet(Described):
    EARTH = "earth"
    MARS = "mars"

    @property
    def short(self) -> str:
        return super().short.lower() + "!"


class Access(Flag):
    READ = 1
    WRITE = 2


def kind(value: object) -> str:
    match value:
        case Color.RED:
            return "red"
        case Color():
            return "color"
        case Described():
            return "described"
        case Enum():
            return "enum"
        case _:
            return "other"


class HasName(Protocol):
    @property
    def name(self) -> str: ...


def named(x: HasName) -> str:
    return x.name


@dataclass
class Row:
    what: Described
    more: Enum | None = None


def show(items: list[Described]) -> str:
    return ", ".join(item.describe() for item in items)


rows = [Row(Color.RED), Row(Planet.MARS, Access.READ)]
print(rows, rows[0] == Row(Color.RED), rows[1].what.short, rows[0].more)
print(show([Color.RED, Planet.EARTH]), show(list(Planet)), show([*Color, *Planet]))
print([kind(x) for x in [Color.RED, Color.GREEN, Planet.MARS, Access.READ, 5]])
print(Color.first(), Planet.first(), Color.count(), Described.count(), Color.note(), Planet.MARS.note())
print(Color.RED.same(Color.RED), Color.RED.same(Planet.MARS), Color.RED.letters())
both: dict[Described, int] = {Color.RED: 1, Planet.MARS: 2}
print(both, both[Planet.MARS], Color.RED in both, Color.GREEN in both, {Color.RED, Planet.MARS} == {Planet.MARS, Color.RED})


def value_of(item: Enum) -> str:
    value = item.value
    if isinstance(value, int):
        return "int " + str(value + 1)
    return "str " + str(value)


print([value_of(x) for x in (Color.GREEN, Planet.MARS)])
n = len(sys.argv)
one: Described = Color(n) if n == 1 else Planet.MARS
print(one, one.name, one.value, isinstance(one, Color), isinstance(one, Planet), one is Color.RED, one == Color.RED, one != Planet.MARS)
if isinstance(one, Color):
    print(one.value + 1)
print(named(Color.RED), type(one).__name__, type(one) is Color)
print(json.dumps({"a": one.value, "b": Planet.MARS.value}))


def nothing(x: Described | None = None) -> str:
    return "none" if x is None else x.name


print(nothing(), nothing(Color.RED), one or None)

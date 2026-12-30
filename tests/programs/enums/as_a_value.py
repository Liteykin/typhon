"""What a program does with an enum that is the value of a variable."""

import sys
from collections.abc import Iterator
from enum import Enum, Flag, StrEnum


class Color(Enum):
    RED = 1
    GREEN = 2
    ROUGE = 1


class Mode(Flag):
    READ = 1
    WRITE = 2


class Word(StrEnum):
    A = "a"
    B = "b"


class Shop:
    def __init__(self, kind: type[Color]) -> None:
        self.kind = kind

    def all(self) -> list[Color]:
        return [*self.kind]

    def find(self, name: str) -> Color:
        return self.kind[name]

    def first(self) -> Color:
        return self.kind.RED


def show(kinds: type[Color], name: str) -> None:
    for kind in kinds:
        print(kind, kind.name)
    print(len(kinds), Color.RED in kinds, [k.value for k in kinds], list(kinds), tuple(kinds), sorted(kinds, key=lambda k: -k.value))
    print(kinds[name], kinds(2), kinds.ROUGE, kinds.RED.name, kinds["GREEN"].value, kinds.__name__)
    first, *rest = kinds
    print(first, rest, {*kinds} == {Color.RED, Color.GREEN}, dict.fromkeys(kinds, 0), max(kinds, key=lambda k: k.value))
    print(list(enumerate(kinds)), list(zip(kinds, "ab")), {k.name: k for k in kinds}, next(iter(kinds)), list(reversed(kinds)))
    a, b = kinds
    print(a, b, list(map(lambda k: k.value, kinds)), any(kinds), set(kinds) == set(Color))
    try:
        print(kinds[name + "x"])
    except KeyError as error:
        print("no", error)
    try:
        print(kinds(len(sys.argv) + 4))
    except ValueError as error:
        print(error)


def modes(kinds: type[Mode]) -> None:
    print(list(kinds), kinds.READ | kinds["WRITE"], kinds(3), len(kinds), Mode.READ in kinds, Mode.READ | Mode.WRITE not in kinds)


def words(kinds: type[Word]) -> str:
    return ", ".join(kinds) + "".join(w.upper() for w in kinds) + kinds.A


def pick(n: int) -> type[Color]:
    print("pick", n)
    return Color


def other(color: Color) -> None:
    print(len(type(color)), [c for c in type(color)], type(color)["RED"], type(color)(2), type(color).GREEN)


def each(kinds: type[Color]) -> Iterator[Color]:
    yield from kinds


show(Color, "GREEN")
modes(Mode)
print(words(Word))
shop = Shop(Color)
print(shop.all(), shop.find("ROUGE"), shop.first(), list(shop.kind), len(shop.kind))
print(list(pick(1)), len(pick(2)), [c for c in pick(3)])
other(Color.RED)
print(list(each(Color)))

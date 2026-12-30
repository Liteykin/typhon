"""Descriptors in several classes, below others and next to methods."""

import sys
from typing import Any


class Loud:
    def __init__(self, text: str) -> None:
        self.text = text

    def __get__(self, obj: Any, owner: type) -> str:
        if obj is None:
            return self.text + "?"
        return self.text + "!"

    def shout(self) -> str:
        return self.text.upper()


class Keeper:
    """Counts what somebody does with it."""

    def __init__(self) -> None:
        self.count = 0
        self.values: dict[int, int] = {}

    def __get__(self, obj: "Base | None", owner: type) -> int:
        self.count += 1
        if obj is None:
            raise AttributeError("only objects have it")
        return self.values[obj.number]

    def __set__(self, obj: "Base", value: int) -> None:
        self.count += 1
        self.values[obj.number] = value

    def __delete__(self, obj: "Base") -> None:
        self.values.pop(obj.number)


class Base:
    word = Loud("base")
    kept = Keeper()

    def __init__(self, number: int) -> None:
        self.number = number
        self.kept = number * 2

    def both(self) -> str:
        return self.word + str(self.kept)

    @classmethod
    def of_class(cls) -> str:
        return cls.word


class Below(Base):
    word = Loud("below")


class Other:
    word = Loud("other")


class Plain:
    word = "plain"


class Field:
    def __init__(self) -> None:
        self.word = "field"


def show(thing: Base | Other | Plain | Field) -> str:
    return thing.word


def anything(thing: Any) -> Any:
    return thing.word


one, two = Base(len(sys.argv)), Below(2**70)
print(one.both(), two.both(), Base.of_class(), Below.of_class())
print([show(thing) for thing in [one, two, Other(), Plain(), Field()]])
print([anything(thing) for thing in [one, two, Other(), Plain(), Field()]])
one.kept -= 1
print(one.kept, one.word.upper(), Base.word.upper())
del one.kept
try:
    print(one.kept)
except KeyError as error:
    print("missing", error)
try:
    print(Base.kept)
except AttributeError as error:
    print(error)
print(hasattr(Base, "kept"), hasattr(Base, "word"), getattr(Base, "kept", -1))
things: list[Base] = [one, two]
for thing in things:
    print(thing.word, thing.__class__.__name__)

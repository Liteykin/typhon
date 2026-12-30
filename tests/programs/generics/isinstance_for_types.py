"""`isinstance` in generic functions, for enums, named tuples, protocols and exceptions."""

from enum import IntEnum, StrEnum
from typing import NamedTuple, Protocol, overload, runtime_checkable


class Color(IntEnum):
    RED = 1


class Word(StrEnum):
    A = "a"


class Pair(NamedTuple):
    a: int
    b: int


@runtime_checkable
class Loud(Protocol):
    def shout(self) -> str: ...


class Dog:
    def shout(self) -> str:
        return "WUFF"


class Failure(ValueError, KeyError):
    pass


def kind[T: (int, str, Color, Word, Pair, tuple[int, int], Dog, bool)](x: T) -> str:
    found: list[str] = []
    if isinstance(x, int):
        found.append("int")
    if isinstance(x, str):
        found.append("str")
    if isinstance(x, tuple):
        found.append("tuple")
    if isinstance(x, bool):
        found.append("bool")
    if isinstance(x, Loud):
        found.append("loud")
    if isinstance(x, Color):
        found.append("color")
    if isinstance(x, (float, Word)):
        found.append("word")
    return " ".join(found)


def error[E: Exception](error: E) -> str:
    if isinstance(error, KeyError):
        return "key"
    return "other"


print(kind(1), "|", kind("a"), "|", kind(True), "|", kind(Dog()), "|", kind((1, 2)))
print(kind(Color.RED), "|", kind(Word.A), "|", kind(Pair(1, 2)))
wrong: ValueError = Failure("x")
print(error(ValueError("a")), error(wrong), error(KeyError("a")), error(Failure("a")))

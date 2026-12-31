"""`isinstance` with `Hashable` takes members of enums too, also in an `__eq__` that gets one."""

from collections.abc import Hashable, Iterable, Sized
from dataclasses import dataclass
from enum import Enum, Flag, IntEnum, StrEnum


class Color(Enum):
    RED = 1


class Level(IntEnum):
    LOW = 1


class Word(StrEnum):
    YES = "yes"


class Right(Flag):
    READ = 1


class Unhashable(Enum):
    ONE = 1

    def __eq__(self, other: object) -> bool:
        return other is not None


class Hashed(Enum):
    ONE = 1

    def __eq__(self, other: object) -> bool:
        return other is not None

    def __hash__(self) -> int:
        return 1


class Plain:
    pass


class Equal:
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Hashable)


@dataclass
class Point:
    x: int


@dataclass(frozen=True)
class Fixed:
    x: int


type Some = Color | Level | Word | Right | Unhashable | Hashed | Plain | Equal | Point | Fixed | None


def test_anything(value: object) -> None:
    print(isinstance(value, Hashable), isinstance(value, Sized), isinstance(value, Iterable))


def test_some(value: Some) -> None:
    print(isinstance(value, Hashable), not isinstance(value, (Hashable, Sized)))


some: list[Some] = [Color.RED, Level.LOW, Word.YES, Right.READ, Unhashable.ONE, Hashed.ONE, Plain(), Equal(), Point(1)]
for value in [*some, Fixed(1), None]:
    test_some(value)
    test_anything(value)
    print(Equal() == value, [Equal()] == [value], [value].count(Equal()))
for other in [1, "a", [1], (1, 2)]:
    test_anything(other)
print(isinstance(Color.RED, Hashable), isinstance(Unhashable.ONE, Hashable))
